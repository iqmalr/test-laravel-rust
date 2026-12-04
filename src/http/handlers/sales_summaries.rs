use std::collections::{BTreeMap, HashMap};

use laravel::db;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::User;

// `Query<T>` answers 400 for missing fields; the API contract is 422, so every field is optional and checked by hand.
#[laravel::query]
pub struct SalesSummaryFilters {
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub category_ids: Option<Vec<i32>>,
    pub region_ids: Option<Vec<i32>>,
}

#[derive(db::FromRow)]
struct DailySale {
    day: Date,
    region_id: i32,
    product_id: u64,
    category_id: i32,
    revenue: f64,
}

#[derive(db::FromRow)]
struct CategoryRevenue {
    category_id: i32,
    revenue: f64,
}

#[derive(Serialize)]
pub struct SalesSummary {
    categories: Vec<CategorySummary>,
    regions: Vec<RegionSummary>,
    daily: Vec<DailySummary>,
}

#[derive(Serialize)]
struct CategorySummary {
    category_id: i32,
    revenue: f64,
    growth_percent: Option<f64>,
}

#[derive(Serialize)]
struct RegionSummary {
    region_id: i32,
    top_products: Vec<ProductRevenue>,
}

#[derive(Serialize)]
struct ProductRevenue {
    product_id: u64,
    revenue: f64,
}

#[derive(Serialize)]
struct DailySummary {
    day: Date,
    revenue: f64,
    moving_average_7d: f64,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<SalesSummaryFilters>,
) -> laravel::Result<Json<SalesSummary>> {
    if !matches!(user.role.as_str(), "admin" | "manager") {
        return Err(laravel::abort(403));
    }

    let (Some(date_from), Some(date_to)) = (filters.date_from, filters.date_to) else {
        return invalid!(date_from => "The date from and date to fields are required.");
    };
    if date_to < date_from {
        return invalid!(date_to => "The date to field must be a date after or equal to date from.");
    }
    let Some(category_ids) = filters.category_ids.filter(|ids| !ids.is_empty()) else {
        return invalid!(category_ids => "The category ids field is required.");
    };
    let Some(region_ids) = filters.region_ids.filter(|ids| !ids.is_empty()) else {
        return invalid!(region_ids => "The region ids field is required.");
    };

    let span = date_from.until(date_to)?.get_days() + 1;
    let previous_to = date_from.yesterday()?;
    let previous_from = previous_to.checked_sub(laravel::time::Span::new().days(span - 1))?;

    let sales = db::query!(
        "SELECT o.ordered_on AS day, o.region_id, oi.product_id, p.category_id,
                CAST(SUM(oi.quantity * oi.unit_price) AS DOUBLE) AS revenue
         FROM orders o
         JOIN order_items oi ON oi.order_id = o.id
         JOIN products p ON p.id = oi.product_id
         WHERE o.ordered_on BETWEEN {date_from} AND {date_to}
           AND p.category_id IN ({...category_ids})
           AND o.region_id IN ({...region_ids})
         GROUP BY o.ordered_on, o.region_id, oi.product_id, p.category_id"
    )
    .select_as::<DailySale>()
    .await?;

    let previous = db::query!(
        "SELECT p.category_id, CAST(SUM(oi.quantity * oi.unit_price) AS DOUBLE) AS revenue
         FROM orders o
         JOIN order_items oi ON oi.order_id = o.id
         JOIN products p ON p.id = oi.product_id
         WHERE o.ordered_on BETWEEN {previous_from} AND {previous_to}
           AND p.category_id IN ({...category_ids})
           AND o.region_id IN ({...region_ids})
         GROUP BY p.category_id"
    )
    .select_as::<CategoryRevenue>()
    .await?;

    Ok(Json(summarize(sales, previous)))
}

fn summarize(sales: Vec<DailySale>, previous: Vec<CategoryRevenue>) -> SalesSummary {
    let mut by_category: BTreeMap<i32, f64> = BTreeMap::new();
    let mut by_region: BTreeMap<i32, HashMap<u64, f64>> = BTreeMap::new();
    let mut by_day: BTreeMap<Date, f64> = BTreeMap::new();

    for sale in &sales {
        *by_category.entry(sale.category_id).or_default() += sale.revenue;
        *by_region
            .entry(sale.region_id)
            .or_default()
            .entry(sale.product_id)
            .or_default() += sale.revenue;
        *by_day.entry(sale.day).or_default() += sale.revenue;
    }

    let previous: HashMap<i32, f64> = previous.into_iter().map(|row| (row.category_id, row.revenue)).collect();

    let categories = by_category
        .into_iter()
        .map(|(category_id, revenue)| CategorySummary {
            category_id,
            revenue,
            growth_percent: previous
                .get(&category_id)
                .filter(|before| **before > 0.0)
                .map(|before| (revenue - before) / before * 100.0),
        })
        .collect();

    let regions = by_region
        .into_iter()
        .map(|(region_id, products)| {
            let mut top_products: Vec<ProductRevenue> = products
                .into_iter()
                .map(|(product_id, revenue)| ProductRevenue { product_id, revenue })
                .collect();

            top_products.sort_by(|a, b| b.revenue.total_cmp(&a.revenue).then(a.product_id.cmp(&b.product_id)));
            top_products.truncate(5);

            RegionSummary {
                region_id,
                top_products,
            }
        })
        .collect();

    let totals: Vec<(Date, f64)> = by_day.into_iter().collect();
    let daily = totals
        .iter()
        .enumerate()
        .map(|(index, (day, revenue))| {
            let window = &totals[index.saturating_sub(6)..=index];

            DailySummary {
                day: *day,
                revenue: *revenue,
                moving_average_7d: window.iter().map(|(_, value)| value).sum::<f64>() / window.len() as f64,
            }
        })
        .collect();

    SalesSummary {
        categories,
        regions,
        daily,
    }
}

use laravel::pagination::CursorPaginator;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::Product;

// `Query<T>` silently falls back to the default on a bad value; the API contract is 422, so take the raw text and check by hand.
#[laravel::query]
pub struct Listing {
    pub per_page: Option<String>,
}

pub async fn index(Query(listing): Query<Listing>) -> laravel::Result<Json<CursorPaginator<Product>>> {
    let per_page = match listing.per_page {
        None => 20,
        Some(raw) => match raw.parse::<u64>() {
            Ok(n) if (1..=100).contains(&n) => n,
            _ => return invalid!(per_page => "The per page field must be an integer between 1 and 100."),
        },
    };

    let products = Product::query().order_by(Product::id).cursor_paginate(per_page).await?;

    Ok(Json(products))
}

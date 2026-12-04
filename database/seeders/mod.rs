use laravel::db::sqlx::MySql;
use laravel::db::{self, seeder};
use laravel::model::create;

use crate::models::User;

const DIGITS: &str = "(SELECT 0 n UNION SELECT 1 UNION SELECT 2 UNION SELECT 3 UNION SELECT 4 \
    UNION SELECT 5 UNION SELECT 6 UNION SELECT 7 UNION SELECT 8 UNION SELECT 9)";

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Admin",
        email: "admin@example.com",
        role: "admin",
    })
    .await?;

    seed_products().await?;
    seed_orders().await?;

    Ok(())
}

// 100k products: five digit places, then 500k orders and 1M items from six...
fn numbers(places: u32) -> String {
    let tables: Vec<String> = (0..places).map(|i| format!("{DIGITS} d{i}")).collect();
    let value: Vec<String> = (0..places).map(|i| format!("d{i}.n * {}", 10u64.pow(i))).collect();

    format!("SELECT {} + 1 AS id FROM {}", value.join(" + "), tables.join(", "))
}

async fn seed_products() -> laravel::Result<()> {
    let sql = format!(
        "INSERT INTO products (id, name, category_id, price, created_at, updated_at)
         SELECT id, CONCAT('Product ', id), 1 + id % 10, 5 + (id % 500) / 10, NOW(), NOW()
         FROM ({}) n",
        numbers(5)
    );

    db::default_connection_for::<MySql>()?
        .query(db::sqlx::AssertSqlSafe(sql))
        .update()
        .await?;

    Ok(())
}

async fn seed_orders() -> laravel::Result<()> {
    let orders = format!(
        "INSERT INTO orders (id, region_id, ordered_on, created_at, updated_at)
         SELECT id, 1 + id % 8, DATE_ADD('2026-01-01', INTERVAL id % 330 DAY), NOW(), NOW()
         FROM ({}) n WHERE id <= 500000",
        numbers(6)
    );

    db::default_connection_for::<MySql>()?
        .query(db::sqlx::AssertSqlSafe(orders))
        .update()
        .await?;

    db::query!(
        "INSERT INTO order_items (order_id, product_id, quantity, unit_price)
         SELECT o.id, 1 + (o.id * 7 + k.n * 13) % 100000, 1 + (o.id + k.n) % 5, 5 + (o.id % 500) / 10
         FROM orders o, (SELECT 0 n UNION SELECT 1) k"
    )
    .insert()
    .await?;

    Ok(())
}

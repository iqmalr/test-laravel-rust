use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub category_id: i32,
    pub price: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

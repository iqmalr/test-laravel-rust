use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name");
            table.integer("category_id").index();
            table.decimal("price", 10, 2);
            table.timestamps();
        })
        .await
}

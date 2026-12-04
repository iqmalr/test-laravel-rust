use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.integer("region_id");
            table.date("ordered_on");
            table.timestamps();

            table.index(["ordered_on", "region_id"]);
        })
        .await
}

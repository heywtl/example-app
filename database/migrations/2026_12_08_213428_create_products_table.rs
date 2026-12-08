use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("sku").unique();
            table.string("name");
            table.decimal("price", 10, 2);
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}

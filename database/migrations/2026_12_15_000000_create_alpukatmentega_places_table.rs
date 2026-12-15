use laravel::db::Transaction;

/// Create the place tree table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("alpukatmentega_places", |table| {
            table.id();
            table.big_integer("parent_id").default(0);
            table.string("kind").length(100);
            table.string("key").length(150);
            table.string("name");
            table.big_integer("number").nullable();
            table.big_integer("sort").default(0);
            table.boolean("active").default(true);
            table.timestamps();

            table.unique(["parent_id", "key"]);
            table.unique(["parent_id", "kind", "number"]);
            table.index(["parent_id", "kind", "sort"]);
        })
        .await
}

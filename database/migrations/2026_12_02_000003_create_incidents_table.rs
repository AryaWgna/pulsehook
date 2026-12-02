use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("incidents", |table| {
            table.id();
            table.foreign_id("monitor_id").constrained().cascade_on_delete();
            table.string("title");
            table.text("cause").nullable();
            table.integer("status_code").nullable();
            table.timestamp("started_at");
            table.timestamp("resolved_at").nullable();
            table.integer("duration_seconds").nullable();
            table.timestamps();

            table.index(["monitor_id", "resolved_at"]);
        })
        .await
}

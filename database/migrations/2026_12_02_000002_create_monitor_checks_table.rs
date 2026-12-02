use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("monitor_checks", |table| {
            table.id();
            table.foreign_id("monitor_id").constrained().cascade_on_delete();
            table.string("status").length(16);
            table.integer("status_code").nullable();
            table.integer("response_ms");
            table.text("error_message").nullable();
            table.timestamp("checked_at");

            table.index(["monitor_id", "checked_at"]);
        })
        .await
}

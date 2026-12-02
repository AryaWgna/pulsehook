use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("alert_channels", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("provider").length(32);
            table.string("webhook_url").length(2048);
            table.boolean("is_active").default(true);
            table.boolean("notify_on_down").default(true);
            table.boolean("notify_on_recovery").default(true);
            table.timestamp("last_sent_at").nullable();
            table.text("last_error").nullable();
            table.timestamps();

            table.index(["user_id", "is_active"]);
        })
        .await
}

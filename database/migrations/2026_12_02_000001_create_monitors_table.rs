use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("monitors", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("slug").unique();
            table.string("url").length(2048);
            table.string("method").length(16).default("GET");
            table.integer("expected_status").default(200);
            table.integer("interval_seconds").default(60);
            table.integer("timeout_ms").default(10000);
            table.boolean("is_active").default(true);
            table.boolean("is_public").default(true);
            table.string("status").length(16).default("pending");
            table.integer("last_status_code").nullable();
            table.integer("last_response_ms").nullable();
            table.text("last_error").nullable();
            table.timestamp("last_checked_at").nullable();
            table.integer("consecutive_failures").default(0);
            table.timestamps();

            table.index(["user_id", "is_active"]);
            table.index(["is_public", "status"]);
        })
        .await
}

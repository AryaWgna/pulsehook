use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("webhook_endpoints", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("token").length(64).unique();
            table.text("description").nullable();
            table.string("target_url").length(2048).nullable();
            table.string("secret").length(255).nullable();
            table.integer("response_status").default(200);
            table.boolean("is_active").default(true);
            table.integer("request_count").default(0);
            table.timestamp("last_received_at").nullable();
            table.timestamps();

            table.index(["user_id", "is_active"]);
        })
        .await?;

    tx.schema()
        .create("webhook_requests", |table| {
            table.id();
            table
                .foreign_id("webhook_endpoint_id")
                .constrained()
                .cascade_on_delete();
            table.string("method").length(16);
            table.string("path").length(1024);
            table.text("query_string").nullable();
            table.json("headers");
            table.long_text("body").nullable();
            table.string("content_type").nullable();
            table.integer("body_size").default(0);
            table.string("source_ip").length(64).nullable();
            table.boolean("signature_valid").nullable();
            table.timestamp("replayed_at").nullable();
            table.integer("replay_status_code").nullable();
            table.integer("replay_response_ms").nullable();
            table.text("replay_error").nullable();
            table.timestamp("received_at");

            table.index(["webhook_endpoint_id", "received_at"]);
        })
        .await
}

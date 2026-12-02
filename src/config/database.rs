use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    let url = env
        .get::<String>("DATABASE_URL")
        .unwrap_or_else(|| "sqlite://storage/app/database.sqlite?mode=rwc".to_owned());

    database
        .add_connection("sqlite", ConnectionConfig::new(url))
        .apply_env(env);

    database
}

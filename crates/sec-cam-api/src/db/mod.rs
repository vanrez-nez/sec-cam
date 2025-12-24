pub mod models;
pub mod queries;

use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    SqlitePool,
};
use std::path::Path;
use std::str::FromStr;
use tracing::{info, warn};

/// Initialize database connection pool and run migrations
pub async fn init_database(database_url: &str) -> anyhow::Result<SqlitePool> {
    info!("Initializing database at: {}", database_url);

    // Create database file if it doesn't exist
    let db_path = database_url
        .strip_prefix("sqlite://")
        .or_else(|| database_url.strip_prefix("sqlite:"))
        .unwrap_or(database_url);

    if !Path::new(db_path).exists() {
        warn!("Database file does not exist, will be created: {}", db_path);
        // Ensure parent directory exists
        if let Some(parent) = Path::new(db_path).parent() {
            std::fs::create_dir_all(parent)?;
        }
    }

    // Create connection options with create_if_missing
    let connect_options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true);

    // Create connection pool
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(connect_options)
        .await?;

    info!("Database connection pool created");

    // Run migrations
    run_migrations(&pool).await?;

    Ok(pool)
}

/// Run database migrations
async fn run_migrations(pool: &SqlitePool) -> anyhow::Result<()> {
    info!("Running database migrations");

    // List of migrations to run
    let migrations = vec![
        ("001_initial.sql", include_str!("../../migrations/001_initial.sql")),
        ("002_export_jobs.sql", include_str!("../../migrations/002_export_jobs.sql")),
        ("003_users_auth.sql", include_str!("../../migrations/003_users_auth.sql")),
        ("004_camera_ping_status.sql", include_str!("../../migrations/004_camera_ping_status.sql")),
    ];

    for (name, migration_sql) in migrations {
        // Check if this migration needs to run by checking for a table it creates
        let should_run = match name {
            "001_initial.sql" => {
                let count: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='recordings'",
                )
                .fetch_one(pool)
                .await?;
                count == 0
            }
            "002_export_jobs.sql" => {
                let count: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='export_jobs'",
                )
                .fetch_one(pool)
                .await?;
                count == 0
            }
            "003_users_auth.sql" => {
                let count: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='users'",
                )
                .fetch_one(pool)
                .await?;
                count == 0
            }
            "004_camera_ping_status.sql" => {
                // Check if connection_status column exists in camera_status table
                let count: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM pragma_table_info('camera_status') WHERE name='connection_status'",
                )
                .fetch_one(pool)
                .await?;
                count == 0
            }
            _ => false,
        };

        if !should_run {
            info!("Migration {} already applied, skipping", name);
            continue;
        }

        info!("Running migration: {}", name);

        // Execute all statements in a transaction
        let mut tx = pool.begin().await?;

        // Parse SQL statements properly
        // Remove comments and split on semicolons
        let cleaned_sql: String = migration_sql
            .lines()
            .filter(|line| !line.trim().starts_with("--") && !line.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n");

        let statements: Vec<&str> = cleaned_sql
            .split(';')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

        for (idx, statement) in statements.iter().enumerate() {
            info!(
                "Executing migration {} statement {} of {}",
                name,
                idx + 1,
                statements.len()
            );
            sqlx::query(statement).execute(&mut *tx).await?;
        }

        tx.commit().await?;

        info!("Migration {} completed successfully", name);
    }

    info!("All migrations completed");

    Ok(())
}

/// Check if database is properly initialized
pub async fn health_check(pool: &SqlitePool) -> anyhow::Result<()> {
    // Try a simple query
    sqlx::query("SELECT COUNT(*) FROM recordings")
        .fetch_one(pool)
        .await?;

    Ok(())
}

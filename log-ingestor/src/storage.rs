use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct LogRecord {
    pub id: Uuid,
    pub received_at: i64,
    pub timestamp: Option<i64>,
    pub level: String,
    pub service: String,
    pub message: String,
    pub fields: serde_json::Value,
}

impl LogRecord {
    pub fn test_fixture() -> Self {
        Self {
            id: Uuid::new_v4(),
            received_at: OffsetDateTime::now_utc().unix_timestamp(),
            timestamp: None,
            level: "info".to_string(),
            service: "test".to_string(),
            message: "fixture".to_string(),
            fields: json!({"source": "fixture"}),
        }
    }
}

pub async fn init_db(db_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let (db_url, max_connections) = if db_url == ":memory:" {
        ("sqlite::memory:?cache=shared".to_string(), 1)
    } else if db_url.starts_with("sqlite:") {
        (db_url.to_string(), 5)
    } else {
        (format!("sqlite://{}", db_url), 5)
    };
    let pool = SqlitePoolOptions::new()
        .max_connections(max_connections)
        .connect(&db_url)
        .await?;

    let migration = include_str!("../migrations/001_create_logs.sql");
    for statement in migration.split(';') {
        let statement = statement.trim();
        if statement.is_empty() {
            continue;
        }
        sqlx::query(statement).execute(&pool).await?;
    }

    Ok(pool)
}

pub async fn insert_batch(
    pool: &SqlitePool,
    records: &[LogRecord],
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    for record in records {
        sqlx::query(
            "\
            INSERT INTO logs (id, received_at, timestamp, level, service, message, fields)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ",
        )
        .bind(record.id.to_string())
        .bind(record.received_at)
        .bind(record.timestamp)
        .bind(&record.level)
        .bind(&record.service)
        .bind(&record.message)
        .bind(record.fields.to_string())
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

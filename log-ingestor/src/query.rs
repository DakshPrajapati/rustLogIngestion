use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use serde::Deserialize;
use sqlx::QueryBuilder;

#[derive(Clone)]
struct AppState {
    pool: sqlx::SqlitePool,
}

#[derive(Debug, Deserialize)]
pub struct LogsQuery {
    pub service: Option<String>,
    pub level: Option<String>,
    pub since: Option<i64>,
    pub until: Option<i64>,
    pub cursor: Option<i64>,
    pub limit: Option<u32>,
}

#[derive(Debug, serde::Serialize, sqlx::FromRow)]
struct LogRow {
    id: String,
    received_at: i64,
    timestamp: Option<i64>,
    level: String,
    service: String,
    message: String,
    fields: String,
}

#[derive(Debug, serde::Serialize)]
struct LogEntry {
    id: String,
    received_at: i64,
    timestamp: Option<i64>,
    level: String,
    service: String,
    message: String,
    fields: serde_json::Value,
}

pub fn router(pool: sqlx::SqlitePool) -> Router {
    Router::new()
        .route("/logs", get(query_logs))
        .with_state(AppState { pool })
}

async fn query_logs(
    State(state): State<AppState>,
    Query(params): Query<LogsQuery>,
) -> Result<Json<Vec<LogEntry>>, StatusCode> {
    let mut qb: QueryBuilder<sqlx::Sqlite> = QueryBuilder::new(
        "SELECT id, received_at, timestamp, level, service, message, fields FROM logs",
    );

    let mut has_where = false;
    if let Some(service) = params.service {
        qb.push(if has_where { " AND " } else { " WHERE " });
        has_where = true;
        qb.push("service = ").push_bind(service);
    }

    if let Some(level) = params.level {
        qb.push(if has_where { " AND " } else { " WHERE " });
        has_where = true;
        qb.push("level = ").push_bind(level);
    }

    if let Some(since) = params.since {
        qb.push(if has_where { " AND " } else { " WHERE " });
        has_where = true;
        qb.push("received_at >= ").push_bind(since);
    }

    if let Some(until) = params.until {
        qb.push(if has_where { " AND " } else { " WHERE " });
        has_where = true;
        qb.push("received_at <= ").push_bind(until);
    }

    if let Some(cursor) = params.cursor {
        qb.push(if has_where { " AND " } else { " WHERE " });
        has_where = true;
        qb.push("received_at < ").push_bind(cursor);
    }

    qb.push(" ORDER BY received_at DESC");

    let limit = params.limit.unwrap_or(100).clamp(1, 1000);
    qb.push(" LIMIT ").push_bind(limit as i64);

    let rows: Vec<LogRow> = qb
        .build_query_as()
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let entries = rows
        .into_iter()
        .map(|row| LogEntry {
            id: row.id,
            received_at: row.received_at,
            timestamp: row.timestamp,
            level: row.level,
            service: row.service,
            message: row.message,
            fields: serde_json::from_str(&row.fields).unwrap_or(serde_json::Value::Null),
        })
        .collect();

    Ok(Json(entries))
}

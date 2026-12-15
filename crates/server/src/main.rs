use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use redis::aio::ConnectionManager;
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::env;

#[derive(Clone)]
struct AppState {
    db: PgPool,
    redis: ConnectionManager,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let db_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://ride_user:ride_pass@localhost:5432/ride_db".into());
    let redis_url = env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://localhost:6379".into());

    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    let redis_client = redis::Client::open(redis_url).expect("Invalid Redis URL");
    let redis = redis_client
        .get_connection_manager()
        .await
        .expect("Failed to connect to Redis");

    let state = AppState { db, redis };

    let app = Router::new()
        .route("/health", get(health_check))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("Failed to bind port 8080");

    tracing::info!("Server listening on http://0.0.0.0:8080");
    axum::serve(listener, app).await.unwrap();
}

async fn health_check(State(mut state): State<AppState>) -> (StatusCode, Json<Value>) {
    let pg_ok = sqlx::query("SELECT 1").execute(&state.db).await.is_ok();
    let redis_ok = redis::cmd("PING")
        .query_async::<String>(&mut state.redis)
        .await
        .map(|res| res == "PONG")
        .unwrap_or(false);

    let status = if pg_ok && redis_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    (
        status,
        Json(json!({
            "status": if pg_ok && redis_ok { "ok" } else { "degraded" },
            "postgres": if pg_ok { "connected" } else { "error" },
            "redis": if redis_ok { "connected" } else { "error" }
        })),
    )
}

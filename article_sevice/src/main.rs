use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, put},
    Json, Router,
};
use dotenvy::dotenv;
use redis::aio::ConnectionManager;
use redis::AsyncCommands;
use redis::Client;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use sqlx::types::chrono::{DateTime, Utc};
use std::{env, sync::Arc, time::Duration};
use tokio::time::sleep;
use hyper::Server;

const CACHE_KEY: &str = "articles:all:v1";

#[derive(Clone)]
struct AppState {
    db: PgPool,
    redis: Arc<ConnectionManager>,
}

#[derive(Serialize, sqlx::FromRow)]
struct Article {
    id: i32,
    heading: String,
    description: String,
    image_url: String,
    status: String,
    created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
struct CreateArticle {
    heading: String,
    description: String,
    image_url: String,
    status: String,
}

#[derive(Deserialize)]
struct UpdateArticle {
    heading: Option<String>,
    description: Option<String>,
    image_url: Option<String>,
    status: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();

    // Postgres pool
    let db_url = env::var("DATABASE_URL")?;
    let db = PgPool::connect(&db_url).await?;

    // Redis async connection
    let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1/".into());
    let client = Client::open(redis_url)?;
    let manager = ConnectionManager::new(client).await?;
    let state = AppState {
        db,
        redis: Arc::new(manager),
    };

    let app = Router::new()
        .route("/articles", get(get_articles).post(create_article))
        .route("/articles/:id", put(update_article))
        .route("/cache/articles/invalidate", post(invalidate_cache))
        .with_state(state);

    Server::bind(&"127.0.0.1:3000".parse()?)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}

async fn get_articles(State(state): State<AppState>) -> impl IntoResponse {
    // try cache
    if let Ok(txt): Result<Option<String>, _> = state.redis.as_ref().get(CACHE_KEY).await {
        if let Some(txt) = txt {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&txt) {
                return (StatusCode::OK, Json(json)).into_response();
            }
        }
    }

    // cold path (fixed 350ms)
    sleep(Duration::from_millis(350)).await;

    let rows = match sqlx::query_as::<_, Article>(
        "SELECT id, heading, description, image_url, status, created_at FROM articles ORDER BY id LIMIT 10",
    )
    .fetch_all(&state.db)
    .await
    {
        Ok(r) => r,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB error").into_response(),
    };

    if let Ok(serialized) = serde_json::to_string(&rows) {
        let _ = state.redis.as_ref().set::<_, _, ()>(CACHE_KEY, serialized).await;
    }

    (StatusCode::OK, Json(rows)).into_response()
}

async fn create_article(State(state): State<AppState>, Json(p): Json<CreateArticle>) -> impl IntoResponse {
    if p.status != "publish" && p.status != "draft" {
        return (StatusCode::BAD_REQUEST, "invalid status").into_response();
    }

    let rec = match sqlx::query!(
        "INSERT INTO articles (heading, description, image_url, status) VALUES ($1,$2,$3,$4) RETURNING id, heading, description, image_url, status, created_at",
        p.heading, p.description, p.image_url, p.status
    )
    .fetch_one(&state.db)
    .await
    {
        Ok(r) => r,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "insert failed").into_response(),
    };

    let _ = state.redis.as_ref().del::<_, ()>(CACHE_KEY).await;

    let art = Article {
        id: rec.id,
        heading: rec.heading,
        description: rec.description,
        image_url: rec.image_url,
        status: rec.status,
        created_at: rec.created_at,
    };

    (StatusCode::CREATED, Json(art)).into_response()
}

async fn update_article(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(p): Json<UpdateArticle>,
) -> impl IntoResponse {
    let existing = match sqlx::query_as::<_, Article>(
        "SELECT id, heading, description, image_url, status, created_at FROM articles WHERE id=$1"
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    {
        Ok(r) => r,
        Err(sqlx::Error::RowNotFound) => return (StatusCode::NOT_FOUND, "not found").into_response(),
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "db error").into_response(),
    };

    let heading = p.heading.clone().unwrap_or(existing.heading);
    let description = p.description.clone().unwrap_or(existing.description);
    let image_url = p.image_url.clone().unwrap_or(existing.image_url);
    let status = p.status.clone().unwrap_or(existing.status);

    if status != "publish" && status != "draft" {
        return (StatusCode::BAD_REQUEST, "invalid status").into_response();
    }

    let upd = match sqlx::query!(
        "UPDATE articles SET heading=$1, description=$2, image_url=$3, status=$4 WHERE id=$5 RETURNING id, heading, description, image_url, status, created_at",
        heading, description, image_url, status, id
    )
    .fetch_one(&state.db)
    .await
    {
        Ok(r) => r,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "update failed").into_response(),
    };

    let _ = state.redis.as_ref().del::<_, ()>(CACHE_KEY).await;

    let art = Article {
        id: upd.id,
        heading: upd.heading,
        description: upd.description,
        image_url: upd.image_url,
        status: upd.status,
        created_at: upd.created_at,
    };

    (StatusCode::OK, Json(art)).into_response()
}

async fn invalidate_cache(State(state): State<AppState>) -> impl IntoResponse {
    match state.redis.as_ref().del::<_, ()>(CACHE_KEY).await {
        Ok(_) => (StatusCode::OK, "invalidated").into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "redis err").into_response(),
    }
}

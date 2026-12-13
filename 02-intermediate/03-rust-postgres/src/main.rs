use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, FromRow, PgPool};

#[derive(Serialize, FromRow)]
struct Note {
    id: i32,
    title: String,
}

#[derive(Deserialize)]
struct NewNote {
    title: String,
}

type ApiError = (StatusCode, String);

#[tokio::main]
async fn main() {
    // DATABASE_URL diisi dari compose, host-nya = nama service "postgres"
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL wajib di-set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .expect("gagal konek ke database");

    sqlx::query("CREATE TABLE IF NOT EXISTS notes (id SERIAL PRIMARY KEY, title TEXT NOT NULL)")
        .execute(&pool)
        .await
        .expect("gagal membuat tabel");

    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/notes", get(list_notes).post(create_note))
        .with_state(pool);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .unwrap();
    println!("Rust API jalan di port {port}");
    axum::serve(listener, app).await.unwrap();
}

async fn list_notes(State(pool): State<PgPool>) -> Result<Json<Vec<Note>>, ApiError> {
    sqlx::query_as::<_, Note>("SELECT id, title FROM notes ORDER BY id")
        .fetch_all(&pool)
        .await
        .map(Json)
        .map_err(internal)
}

async fn create_note(
    State(pool): State<PgPool>,
    Json(input): Json<NewNote>,
) -> Result<(StatusCode, Json<Note>), ApiError> {
    sqlx::query_as::<_, Note>("INSERT INTO notes (title) VALUES ($1) RETURNING id, title")
        .bind(input.title)
        .fetch_one(&pool)
        .await
        .map(|note| (StatusCode::CREATED, Json(note)))
        .map_err(internal)
}

fn internal(e: sqlx::Error) -> ApiError {
    (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

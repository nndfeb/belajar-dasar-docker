use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, FromRow, PgPool};
use std::time::Duration;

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

fn port() -> String {
    std::env::var("PORT").unwrap_or_else(|_| "8080".into())
}

#[tokio::main]
async fn main() {
    // Image distroless tidak punya shell/curl, jadi binary ini sendiri
    // menyediakan subcommand `healthcheck` untuk HEALTHCHECK Docker.
    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        let ok = std::net::TcpStream::connect_timeout(
            &format!("127.0.0.1:{}", port()).parse().unwrap(),
            Duration::from_secs(2),
        )
        .is_ok();
        std::process::exit(if ok { 0 } else { 1 });
    }

    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL wajib di-set");
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&url)
        .await
        .expect("gagal konek ke database");

    sqlx::query("CREATE TABLE IF NOT EXISTS notes (id SERIAL PRIMARY KEY, title TEXT NOT NULL)")
        .execute(&pool)
        .await
        .expect("gagal membuat tabel");

    let app = Router::new()
        .route("/health", get(health))
        .route("/notes", get(list_notes).post(create_note))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port()))
        .await
        .unwrap();
    println!("Rust API (production) di port {}", port());

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn health(State(pool): State<PgPool>) -> Result<&'static str, ApiError> {
    sqlx::query("SELECT 1").execute(&pool).await.map_err(internal)?;
    Ok("ok")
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
    eprintln!("database error: {e}");
    (StatusCode::INTERNAL_SERVER_ERROR, "internal error".into())
}

/// Tangani SIGTERM (dari `docker stop`) & Ctrl+C agar request berjalan selesai dulu
async fn shutdown_signal() {
    use tokio::signal::unix::{signal, SignalKind};
    let mut term = signal(SignalKind::terminate()).expect("gagal pasang handler SIGTERM");
    tokio::select! {
        _ = term.recv() => {},
        _ = tokio::signal::ctrl_c() => {},
    }
    println!("sinyal shutdown diterima");
}

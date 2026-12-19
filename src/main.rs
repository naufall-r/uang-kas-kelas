mod handlers;
mod models;
mod storage;

use axum::{
    routing::{get, post},
    Router,
};
use models::Transaksi;
use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};

#[derive(Clone)]
pub struct AppState {
    pub data: Arc<Mutex<Vec<Transaksi>>>,
}

#[tokio::main]
async fn main() {
    let state = AppState {
        data: Arc::new(Mutex::new(storage::load_data())),
    };

    let app = Router::new()
        .route("/", get(handlers::index_handler))
        .route("/login", get(handlers::login_page).post(handlers::login_action))
        .route("/logout", post(handlers::logout_action))
        .route("/tambah", post(handlers::tambah_handler))
        .route("/edit/:id", post(handlers::edit_handler))
        .route("/hapus/:id", post(handlers::hapus_handler))
        .route("/export", get(handlers::export_csv_handler))
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Server Kas Kelas berjalan di http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

mod handlers;
mod models;
mod storage;

use axum::{
    routing::{get, post},
    Router,
};
use handlers::AppState;
use std::{
    env,
    sync::{Arc, Mutex},
};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();

    let app_name = env::var("APP_NAME").unwrap_or_else(|_| "Kas Kelas".to_string());
    let host = env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("APP_PORT").unwrap_or_else(|_| "8080".to_string());
    let bendahara_nama = env::var("BENDAHARA_NAMA").unwrap_or_else(|_| "sipa".to_string());
    let bendahara_password =
        env::var("BENDAHARA_PASSWORD").unwrap_or_else(|_| "sipa 123".to_string());
    let session_secret = env::var("SESSION_SECRET")
        .unwrap_or_else(|_| "default-secret-kas-kelas".to_string());

    let addr = format!("{}:{}", host, port);

    let data_awal = storage::muat_data();
    let state = AppState {
        app_name,
        bendahara_nama,
        bendahara_password,
        session_secret,
        daftar_kas: Arc::new(Mutex::new(data_awal)),
    };

    let app = Router::new()
        .route("/", get(handlers::halaman_utama))
        .route("/login", get(handlers::halaman_login).post(handlers::proses_login))
        .route("/logout", post(handlers::proses_logout))
        .route("/tambah", post(handlers::tambah_transaksi))
        .route("/hapus/{id}", post(handlers::hapus_transaksi))
        .with_state(state);

    let listener = TcpListener::bind(&addr)
        .await
        .expect("Gagal membuka port server");

    println!("Website Kas Kelas aktif di http://{}", addr);

    axum::serve(listener, app)
        .await
        .expect("Server berhenti karena error");
}

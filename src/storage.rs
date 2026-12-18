use crate::models::Transaksi;
use std::fs;
use std::path::Path;

const FILE_PATH: &str = "data/kas.json";

pub fn muat_data() -> Vec<Transaksi> {
    if !Path::new(FILE_PATH).exists() {
        return Vec::new();
    }
    let isi = fs::read_to_string(FILE_PATH).unwrap_or_else(|_| "[]".to_string());
    serde_json::from_str(&isi).unwrap_or_default()
}

pub fn simpan_data(data: &[Transaksi]) {
    let _ = fs::create_dir_all("data");
    if let Ok(json) = serde_json::to_string_pretty(data) {
        let _ = fs::write(FILE_PATH, json);
    }
}

use crate::models::{FilterQuery, Transaksi};
use std::{fs, path::PathBuf};

pub const DATA_FILE: &str = "data/kas.json";

pub fn load_data() -> Vec<Transaksi> {
    let path = PathBuf::from(DATA_FILE);
    if !path.exists() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&path, "[]");
        return Vec::new();
    }
    let content = fs::read_to_string(&path).unwrap_or_else(|_| "[]".to_string());
    serde_json::from_str(&content).unwrap_or_default()
}

pub fn save_data(items: &[Transaksi]) {
    let path = PathBuf::from(DATA_FILE);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(items) {
        let _ = fs::write(path, json);
    }
}

pub fn filter_items<'a>(items: &'a [Transaksi], query: &FilterQuery) -> Vec<&'a Transaksi> {
    let q = query.q.as_deref().unwrap_or("").trim().to_lowercase();
    let jenis = query.jenis.as_deref().unwrap_or("").trim();
    let metode = query.metode.as_deref().unwrap_or("").trim();

    items
        .iter()
        .filter(|t| {
            let match_q = q.is_empty()
                || t.nama.to_lowercase().contains(&q)
                || t.keterangan.to_lowercase().contains(&q)
                || t.tanggal.to_lowercase().contains(&q);
            let match_jenis = jenis.is_empty() || t.jenis.eq_ignore_ascii_case(jenis);
            let match_metode = metode.is_empty() || t.metode.eq_ignore_ascii_case(metode);
            match_q && match_jenis && match_metode
        })
        .collect()
}

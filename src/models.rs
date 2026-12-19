use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaksi {
    pub id: u64,
    pub tanggal: String,
    pub nama: String,
    pub jenis: String,  // "Pemasukan" atau "Pengeluaran"
    pub metode: String, // "Tunai" atau "Transfer"
    pub nominal: u64,
    pub keterangan: String,
}

#[derive(Deserialize)]
pub struct LoginForm {
    pub nama: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct TransaksiForm {
    pub tanggal: String,
    pub nama: String,
    pub jenis: String,
    pub metode: String,
    pub nominal: u64,
    pub keterangan: String,
}

#[derive(Deserialize, Default)]
pub struct FilterQuery {
    pub q: Option<String>,
    pub jenis: Option<String>,
    pub metode: Option<String>,
}

pub fn format_rupiah(angka: u64) -> String {
    let s = angka.to_string();
    let mut hasil = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            hasil.push('.');
        }
        hasil.push(ch);
    }
    hasil.chars().rev().collect()
}

pub fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

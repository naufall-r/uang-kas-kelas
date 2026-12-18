use serde::{Deserialize, Serialize};

fn default_metode() -> String {
    "Tunai".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaksi {
    pub id: u64,
    pub nama_siswa: String,
    pub jenis: String, // "masuk" atau "keluar"
    #[serde(default = "default_metode")]
    pub metode: String, // "Tunai", "QRIS", "Transfer Bank", "E-Wallet"
    pub nominal: i64,
    pub keterangan: String,
    pub tanggal: String,
}

#[derive(Debug, Deserialize)]
pub struct FormTransaksi {
    pub nama_siswa: String,
    pub jenis: String,
    pub metode: String,
    pub nominal: i64,
    pub keterangan: String,
    pub tanggal: String,
}

#[derive(Debug, Deserialize)]
pub struct FormLogin {
    pub nama: String,
    pub password: String,
}

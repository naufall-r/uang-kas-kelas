use axum::{
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::sync::{Arc, Mutex};

use crate::models::{FormLogin, FormTransaksi, Transaksi};
use crate::storage;

type HmacSha256 = Hmac<Sha256>;

const COOKIE_NAME: &str = "kas_bendahara_session";

#[derive(Clone)]
pub struct AppState {
    pub app_name: String,
    pub bendahara_nama: String,
    pub bendahara_password: String,
    pub session_secret: String,
    pub daftar_kas: Arc<Mutex<Vec<Transaksi>>>,
}

fn buat_token_sesi(nama: &str, secret: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC key valid");
    mac.update(nama.as_bytes());
    let sig = hex::encode(mac.finalize().into_bytes());
    format!("{}|{}", nama, sig)
}

fn verifikasi_sesi(headers: &HeaderMap, state: &AppState) -> Option<String> {
    let cookie_header = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in cookie_header.split(';') {
        let trimmed = part.trim();
        if let Some(val) = trimmed.strip_prefix(&format!("{}=", COOKIE_NAME)) {
            let mut pieces = val.splitn(2, '|');
            let nama = pieces.next()?.trim();
            let sig = pieces.next()?.trim();
            if nama.is_empty() || sig.is_empty() {
                return None;
            }
            let expected = buat_token_sesi(nama, &state.session_secret);
            if val == expected && nama == state.bendahara_nama {
                return Some(nama.to_string());
            }
        }
    }
    None
}

fn format_rupiah(angka: i64) -> String {
    let negatif = angka < 0;
    let s = angka.abs().to_string();
    let mut hasil = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            hasil.push('.');
        }
        hasil.push(c);
    }
    let terformat: String = hasil.chars().rev().collect();
    if negatif {
        format!("-Rp {}", terformat)
    } else {
        format!("Rp {}", terformat)
    }
}

fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn normalisasi_metode(metode: &str) -> String {
    match metode {
        "QRIS" => "QRIS".to_string(),
        "Transfer Bank" => "Transfer Bank".to_string(),
        "E-Wallet" => "E-Wallet".to_string(),
        _ => "Tunai".to_string(),
    }
}

pub async fn halaman_utama(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Html<String> {
    let bendahara_aktif = verifikasi_sesi(&headers, &state);
    let is_bendahara = bendahara_aktif.is_some();

    let data = state.daftar_kas.lock().unwrap();

    let mut total_masuk: i64 = 0;
    let mut total_keluar: i64 = 0;

    for item in data.iter() {
        if item.jenis == "masuk" {
            total_masuk += item.nominal;
        } else {
            total_keluar += item.nominal;
        }
    }
    let saldo = total_masuk - total_keluar;

    let mut baris_tabel = String::new();
    if data.is_empty() {
        baris_tabel.push_str(
            r#"<tr><td colspan="8" class="py-8 text-center text-slate-400">Belum ada catatan transaksi kas kelas.</td></tr>"#,
        );
    } else {
        for (idx, item) in data.iter().rev().enumerate() {
            let badge = if item.jenis == "masuk" {
                r#"<span class="px-2.5 py-1 text-xs font-semibold rounded-full bg-emerald-100 text-emerald-700">Pemasukan</span>"#
            } else {
                r#"<span class="px-2.5 py-1 text-xs font-semibold rounded-full bg-rose-100 text-rose-700">Pengeluaran</span>"#
            };

            let warna_nominal = if item.jenis == "masuk" {
                "text-emerald-600 font-semibold"
            } else {
                "text-rose-600 font-semibold"
            };

            let tanda = if item.jenis == "masuk" { "+" } else { "-" };

            let kolom_aksi = if is_bendahara {
                format!(
                    r#"<form method="post" action="/hapus/{}" onsubmit="return confirm('Hapus catatan ini?')">
                        <button type="submit" class="text-xs px-2.5 py-1 rounded bg-slate-200 hover:bg-rose-600 hover:text-white text-slate-700 transition">Hapus</button>
                    </form>"#,
                    item.id
                )
            } else {
                r#"<span class="text-xs text-slate-400">Terkunci</span>"#.to_string()
            };

            baris_tabel.push_str(&format!(
                r#"
                <tr class="border-b border-slate-100 hover:bg-slate-50">
                    <td class="py-3 px-4 text-sm text-slate-600">{}</td>
                    <td class="py-3 px-4 text-sm text-slate-700">{}</td>
                    <td class="py-3 px-4 text-sm font-medium text-slate-900">{}</td>
                    <td class="py-3 px-4 text-sm">{}</td>
                    <td class="py-3 px-4 text-sm"><span class="px-2.5 py-1 text-xs font-medium rounded-md bg-slate-100 text-slate-700 border border-slate-200">{}</span></td>
                    <td class="py-3 px-4 text-sm text-slate-600">{}</td>
                    <td class="py-3 px-4 text-sm text-right {}">{} {}</td>
                    <td class="py-3 px-4 text-center">{}</td>
                </tr>
                "#,
                idx + 1,
                escape_html(&item.tanggal),
                escape_html(&item.nama_siswa),
                badge,
                escape_html(&item.metode),
                escape_html(&item.keterangan),
                warna_nominal,
                tanda,
                format_rupiah(item.nominal),
                kolom_aksi
            ));
        }
    }

    let status_header = if let Some(ref nama) = bendahara_aktif {
        format!(
            r#"<div class="flex items-center gap-3">
                <span class="text-xs bg-emerald-400/20 border border-emerald-300/40 text-white px-3 py-1 rounded-full font-medium">Bendahara: {}</span>
                <form method="post" action="/logout">
                    <button type="submit" class="text-xs bg-white/15 hover:bg-white/25 text-white px-3 py-1.5 rounded-lg font-medium transition">Logout</button>
                </form>
            </div>"#,
            escape_html(nama)
        )
    } else {
        r#"<a href="/login" class="text-xs bg-white text-indigo-700 hover:bg-indigo-50 px-3.5 py-1.5 rounded-lg font-semibold transition shadow-sm">Login Bendahara</a>"#.to_string()
    };

    let bagian_form = if is_bendahara {
        r#"<div class="bg-white p-6 rounded-xl shadow-sm border border-slate-200">
            <h2 class="text-lg font-semibold mb-4">Catat Transaksi Baru</h2>
            <form method="post" action="/tambah" class="grid grid-cols-1 md:grid-cols-6 gap-4">
                <div>
                    <label class="block text-xs font-medium text-slate-600 mb-1">Tanggal</label>
                    <input type="date" name="tanggal" id="tanggal" required
                        class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-500">
                </div>
                <div>
                    <label id="label-nama" class="block text-xs font-medium text-slate-600 mb-1">Nama Siswa</label>
                    <input type="text" name="nama_siswa" id="nama_siswa" placeholder="Contoh: Naufal" required
                        class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-500">
                </div>
                <div>
                    <label class="block text-xs font-medium text-slate-600 mb-1">Jenis</label>
                    <select name="jenis" id="jenis"
                        class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-500">
                        <option value="masuk">Pemasukan (Bayar Kas)</option>
                        <option value="keluar">Pengeluaran (Beli Kebutuhan)</option>
                    </select>
                </div>
                <div>
                    <label class="block text-xs font-medium text-slate-600 mb-1">Metode Pembayaran</label>
                    <select name="metode"
                        class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-500">
                        <option value="Tunai">Tunai</option>
                        <option value="QRIS">QRIS</option>
                        <option value="Transfer Bank">Transfer Bank</option>
                        <option value="E-Wallet">E-Wallet</option>
                    </select>
                </div>
                <div>
                    <label class="block text-xs font-medium text-slate-600 mb-1">Nominal (Rp)</label>
                    <input type="number" name="nominal" min="500" step="500" placeholder="5000" required
                        class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-500">
                </div>
                <div>
                    <label id="label-keterangan" class="block text-xs font-medium text-slate-600 mb-1">Keterangan</label>
                    <input type="text" name="keterangan" id="keterangan" placeholder="Contoh: Kas minggu ke-1"
                        class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-500">
                </div>
                <div class="md:col-span-6 flex justify-end">
                    <button type="submit"
                        class="bg-indigo-600 hover:bg-indigo-700 text-white font-medium text-sm px-5 py-2.5 rounded-lg transition">
                        + Simpan Catatan
                    </button>
                </div>
            </form>
        </div>"#.to_string()
    } else {
        r#"<div class="bg-amber-50 border border-amber-200 rounded-xl p-5 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
            <div>
                <h2 class="text-sm font-semibold text-amber-900">Mode Lihat Riwayat Kas</h2>
                <p class="text-xs text-amber-700 mt-0.5">Login menggunakan nama bendahara untuk mencatat atau menghapus transaksi kas.</p>
            </div>
            <a href="/login" class="inline-flex justify-center items-center bg-indigo-600 hover:bg-indigo-700 text-white text-sm font-medium px-4 py-2 rounded-lg transition">
                Login Bendahara
            </a>
        </div>"#.to_string()
    };

    let template = include_str!("../templates/index.html");
    let html = template
        .replace("{{APP_NAME}}", &escape_html(&state.app_name))
        .replace("{{STATUS_HEADER}}", &status_header)
        .replace("{{TOTAL_SALDO}}", &format_rupiah(saldo))
        .replace("{{TOTAL_MASUK}}", &format_rupiah(total_masuk))
        .replace("{{TOTAL_KELUAR}}", &format_rupiah(total_keluar))
        .replace("{{BAGIAN_FORM}}", &bagian_form)
        .replace("{{BARIS_TABEL}}", &baris_tabel);

    Html(html)
}

pub async fn halaman_login(State(state): State<AppState>) -> Html<String> {
    let template = include_str!("../templates/login.html");
    let html = template
        .replace("{{APP_NAME}}", &escape_html(&state.app_name))
        .replace("{{PESAN_ERROR}}", "");
    Html(html)
}

pub async fn proses_login(
    State(state): State<AppState>,
    Form(form): Form<FormLogin>,
) -> Response {
    let nama_input = form.nama.trim();
    if nama_input == state.bendahara_nama && form.password == state.bendahara_password {
        let token = buat_token_sesi(nama_input, &state.session_secret);
        let cookie_val = format!(
            "{}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age=86400",
            COOKIE_NAME, token
        );

        return (
            StatusCode::SEE_OTHER,
            [(header::SET_COOKIE, cookie_val)],
            Redirect::to("/"),
        )
            .into_response();
    }

    let template = include_str!("../templates/login.html");
    let error_box = r#"<div class="mb-4 rounded-lg bg-rose-50 border border-rose-200 px-4 py-3 text-sm text-rose-700">
        Nama bendahara atau password salah. Silakan coba lagi.
    </div>"#;

    let html = template
        .replace("{{APP_NAME}}", &escape_html(&state.app_name))
        .replace("{{PESAN_ERROR}}", error_box);

    (StatusCode::UNAUTHORIZED, Html(html)).into_response()
}

pub async fn proses_logout() -> Response {
    let cookie_clear = format!(
        "{}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0",
        COOKIE_NAME
    );

    (
        StatusCode::SEE_OTHER,
        [(header::SET_COOKIE, cookie_clear)],
        Redirect::to("/"),
    )
        .into_response()
}

pub async fn tambah_transaksi(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<FormTransaksi>,
) -> Response {
    if verifikasi_sesi(&headers, &state).is_none() {
        return Redirect::to("/login").into_response();
    }

    let jenis_bersih = if form.jenis == "keluar" {
        "keluar".to_string()
    } else {
        "masuk".to_string()
    };
    let keterangan_bersih = form.keterangan.trim();
    let valid_keterangan = jenis_bersih == "masuk" || !keterangan_bersih.is_empty();

    if form.nominal > 0 && !form.nama_siswa.trim().is_empty() && valid_keterangan {
        let mut data = state.daftar_kas.lock().unwrap();
        let next_id = data.iter().map(|t| t.id).max().unwrap_or(0) + 1;

        data.push(Transaksi {
            id: next_id,
            nama_siswa: form.nama_siswa.trim().to_string(),
            jenis: jenis_bersih,
            metode: normalisasi_metode(form.metode.trim()),
            nominal: form.nominal,
            keterangan: if keterangan_bersih.is_empty() {
                "-".to_string()
            } else {
                keterangan_bersih.to_string()
            },
            tanggal: form.tanggal,
        });

        storage::simpan_data(&data);
    }

    Redirect::to("/").into_response()
}

pub async fn hapus_transaksi(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u64>,
) -> Response {
    if verifikasi_sesi(&headers, &state).is_none() {
        return Redirect::to("/login").into_response();
    }

    let mut data = state.daftar_kas.lock().unwrap();
    data.retain(|item| item.id != id);
    storage::simpan_data(&data);

    Redirect::to("/").into_response()
}

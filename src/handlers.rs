use crate::{
    models::{escape_html, format_rupiah, FilterQuery, LoginForm, Transaksi, TransaksiForm},
    storage::{filter_items, save_data},
    AppState,
};
use axum::{
    extract::{Form, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
};

const LOGIN_HTML: &str = include_str!("../templates/login.html");
const INDEX_HTML: &str = include_str!("../templates/index.html");
const BENDAHARA_USER: &str = "sipa";
const DEFAULT_BENDAHARA_PASS: &str = "sipa123";

fn get_logged_in_user(headers: &HeaderMap) -> Option<String> {
    let cookie_header = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in cookie_header.split(';') {
        let trimmed = part.trim();
        if let Some(val) = trimmed.strip_prefix("bendahara=") {
            if !val.is_empty() {
                return Some(val.replace("%20", " "));
            }
        }
    }
    None
}

pub async fn login_page(headers: HeaderMap) -> Response {
    if get_logged_in_user(&headers).is_some() {
        return Redirect::to("/").into_response();
    }
    Html(LOGIN_HTML.replace("{{ERROR_MSG}}", "")).into_response()
}

pub async fn login_action(Form(form): Form<LoginForm>) -> Response {
    let valid_pass =
        std::env::var("BENDAHARA_PASSWORD").unwrap_or_else(|_| DEFAULT_BENDAHARA_PASS.to_string());
    let nama = form.nama.trim();
    let password = form.password.trim();

    if !nama.eq_ignore_ascii_case(BENDAHARA_USER) || password != valid_pass {
        let html = LOGIN_HTML.replace(
            "{{ERROR_MSG}}",
            "<div class='error'>Nama atau password bendahara salah!</div>",
        );
        return (StatusCode::UNAUTHORIZED, Html(html)).into_response();
    }

    let cookie_val = format!(
        "bendahara={}; Path=/; HttpOnly; SameSite=Lax",
        BENDAHARA_USER
    );
    let mut res = Redirect::to("/").into_response();
    res.headers_mut()
        .insert(header::SET_COOKIE, cookie_val.parse().unwrap());
    res
}

pub async fn logout_action() -> Response {
    let mut res = Redirect::to("/login").into_response();
    res.headers_mut().insert(
        header::SET_COOKIE,
        "bendahara=; Path=/; Max-Age=0; HttpOnly".parse().unwrap(),
    );
    res
}

pub async fn index_handler(
    headers: HeaderMap,
    Query(query): Query<FilterQuery>,
    State(state): State<AppState>,
) -> Response {
    let Some(user) = get_logged_in_user(&headers) else {
        return Redirect::to("/login").into_response();
    };

    let items = state.data.lock().unwrap();

    let total_masuk: u64 = items
        .iter()
        .filter(|t| t.jenis == "Pemasukan")
        .map(|t| t.nominal)
        .sum();
    let total_keluar: u64 = items
        .iter()
        .filter(|t| t.jenis == "Pengeluaran")
        .map(|t| t.nominal)
        .sum();
    let saldo_str = if total_masuk >= total_keluar {
        format!("Rp {}", format_rupiah(total_masuk - total_keluar))
    } else {
        format!("- Rp {}", format_rupiah(total_keluar - total_masuk))
    };

    let filtered = filter_items(&items, &query);
    let mut rows_html = String::new();

    if filtered.is_empty() {
        rows_html.push_str(
            "<tr><td colspan='8' style='text-align:center;color:#64748b;padding:24px;'>Tidak ada data transaksi yang cocok.</td></tr>",
        );
    } else {
        for (idx, t) in filtered.iter().enumerate() {
            let badge_class = if t.jenis == "Pemasukan" {
                "badge-masuk"
            } else {
                "badge-keluar"
            };
            let nominal_class = if t.jenis == "Pemasukan" {
                "nom-masuk"
            } else {
                "nom-keluar"
            };
            let sign = if t.jenis == "Pemasukan" { "+" } else { "-" };

            let nama_esc = escape_html(&t.nama);
            let ket_esc = escape_html(&t.keterangan);
            let tgl_esc = escape_html(&t.tanggal);
            let jenis_esc = escape_html(&t.jenis);
            let metode_esc = escape_html(&t.metode);

            rows_html.push_str(&format!(
                r#"<tr>
                    <td>{no}</td>
                    <td>{tgl}</td>
                    <td><strong>{nama}</strong></td>
                    <td><span class="badge {badge_class}">{jenis}</span></td>
                    <td><span class="badge-metode">{metode}</span></td>
                    <td>{ket}</td>
                    <td class="{nominal_class}">{sign} Rp {nom_fmt}</td>
                    <td>
                        <div class="aksi-group">
                            <button type="button" class="btn-edit"
                                data-id="{id}"
                                data-tanggal="{tgl}"
                                data-nama="{nama}"
                                data-jenis="{jenis}"
                                data-metode="{metode}"
                                data-nominal="{nom_raw}"
                                data-keterangan="{ket}"
                                onclick="openEditModal(this)">Edit</button>
                            <form action="/hapus/{id}" method="POST" onsubmit="return confirm('Yakin hapus catatan ini?');" style="margin:0;">
                                <button type="submit" class="btn-hapus">Hapus</button>
                            </form>
                        </div>
                    </td>
                </tr>"#,
                no = idx + 1,
                id = t.id,
                tgl = tgl_esc,
                nama = nama_esc,
                jenis = jenis_esc,
                metode = metode_esc,
                ket = ket_esc,
                badge_class = badge_class,
                nominal_class = nominal_class,
                sign = sign,
                nom_fmt = format_rupiah(t.nominal),
                nom_raw = t.nominal
            ));
        }
    }

    let q_val = escape_html(query.q.as_deref().unwrap_or(""));
    let jenis_val = query.jenis.as_deref().unwrap_or("");
    let metode_val = query.metode.as_deref().unwrap_or("");

    let html = INDEX_HTML
        .replace("{{USER}}", &escape_html(&user))
        .replace("{{SALDO}}", &saldo_str)
        .replace("{{TOTAL_MASUK}}", &format!("Rp {}", format_rupiah(total_masuk)))
        .replace("{{TOTAL_KELUAR}}", &format!("Rp {}", format_rupiah(total_keluar)))
        .replace("{{ROWS}}", &rows_html)
        .replace("{{FILTER_Q}}", &q_val)
        .replace("{{SEL_JENIS_ALL}}", if jenis_val.is_empty() { "selected" } else { "" })
        .replace("{{SEL_JENIS_MASUK}}", if jenis_val == "Pemasukan" { "selected" } else { "" })
        .replace("{{SEL_JENIS_KELUAR}}", if jenis_val == "Pengeluaran" { "selected" } else { "" })
        .replace("{{SEL_METODE_ALL}}", if metode_val.is_empty() { "selected" } else { "" })
        .replace("{{SEL_METODE_TUNAI}}", if metode_val == "Tunai" { "selected" } else { "" })
        .replace("{{SEL_METODE_TRANSFER}}", if metode_val == "Transfer" { "selected" } else { "" });

    Html(html).into_response()
}

pub async fn tambah_handler(
    headers: HeaderMap,
    State(state): State<AppState>,
    Form(form): Form<TransaksiForm>,
) -> Response {
    if get_logged_in_user(&headers).is_none() {
        return Redirect::to("/login").into_response();
    }

    let mut items = state.data.lock().unwrap();
    let next_id = items.iter().map(|t| t.id).max().unwrap_or(0) + 1;

    items.push(Transaksi {
        id: next_id,
        tanggal: form.tanggal,
        nama: form.nama.trim().to_string(),
        jenis: form.jenis,
        metode: form.metode,
        nominal: form.nominal,
        keterangan: form.keterangan.trim().to_string(),
    });
    save_data(&items);

    Redirect::to("/").into_response()
}

pub async fn edit_handler(
    headers: HeaderMap,
    Path(id): Path<u64>,
    State(state): State<AppState>,
    Form(form): Form<TransaksiForm>,
) -> Response {
    if get_logged_in_user(&headers).is_none() {
        return Redirect::to("/login").into_response();
    }

    let mut items = state.data.lock().unwrap();
    if let Some(item) = items.iter_mut().find(|t| t.id == id) {
        item.tanggal = form.tanggal;
        item.nama = form.nama.trim().to_string();
        item.jenis = form.jenis;
        item.metode = form.metode;
        item.nominal = form.nominal;
        item.keterangan = form.keterangan.trim().to_string();
        save_data(&items);
    }

    Redirect::to("/").into_response()
}

pub async fn hapus_handler(
    headers: HeaderMap,
    Path(id): Path<u64>,
    State(state): State<AppState>,
) -> Response {
    if get_logged_in_user(&headers).is_none() {
        return Redirect::to("/login").into_response();
    }

    let mut items = state.data.lock().unwrap();
    items.retain(|t| t.id != id);
    save_data(&items);

    Redirect::to("/").into_response()
}

pub async fn export_csv_handler(headers: HeaderMap, State(state): State<AppState>) -> Response {
    if get_logged_in_user(&headers).is_none() {
        return Redirect::to("/login").into_response();
    }

    let items = state.data.lock().unwrap();
    let mut csv = String::from("No,Tanggal,Nama,Jenis,Metode,Keterangan,Nominal\n");

    for (idx, t) in items.iter().enumerate() {
        let nama = t.nama.replace('"', "\"\"");
        let ket = t.keterangan.replace('"', "\"\"");
        csv.push_str(&format!(
            "{},{},\"{}\",{},{},\"{}\",{}\n",
            idx + 1,
            t.tanggal,
            nama,
            t.jenis,
            t.metode,
            ket,
            t.nominal
        ));
    }

    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"laporan-uang-kas.csv\"",
            ),
        ],
        csv,
    )
        .into_response()
}

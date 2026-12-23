mod db;
mod models;
mod issues;
mod matching;
mod commands;

use db::init_db;
use db::Db;
use models::ExportRequest;
use std::sync::Arc;
use axum::response::IntoResponse;
use axum::{
    routing::{get, post, delete},
    Router,
    extract::{State, Path, Query, Multipart},
    Json,
    http::StatusCode,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;


async fn export_xlsx_handler(
    State(db): State<Arc<Db>>,
    Json(req): Json<ExportRequest>,
) -> impl axum::response::IntoResponse {
    match commands::export_xlsx(State(db), Json(req)).await {
        Ok(bytes) => {
            let mut resp = (axum::http::StatusCode::OK, bytes).into_response();
            resp.headers_mut().insert("content-type", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".parse().unwrap());
            resp.headers_mut().insert("content-disposition", "attachment; filename=\"export.xlsx\"".parse().unwrap());
            resp
        }
        Err((status, msg)) => (status, msg).into_response(),
    }
}

async fn export_csv_handler(
    State(db): State<Arc<Db>>,
    Json(req): Json<ExportRequest>,
) -> impl axum::response::IntoResponse {
    match commands::export_csv(State(db), Json(req)).await {
        Ok(bytes) => {
            let mut resp = (axum::http::StatusCode::OK, bytes).into_response();
            resp.headers_mut().insert("content-type", "text/csv; charset=utf-8".parse().unwrap());
            resp.headers_mut().insert("content-disposition", "attachment; filename=\"export.csv\"".parse().unwrap());
            resp
        }
        Err((status, msg)) => (status, msg).into_response(),
    }
}

async fn import_handler(
    State(db): State<Arc<Db>>,
    mut multipart: Multipart,
) -> Result<Json<models::ImportResult>, (StatusCode, String)> {
    use calamine::Reader;
    // read first file field
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut file_name = String::from("upload.xlsx");
    while let Some(field) = multipart.next_field().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))? {
        if field.name() == Some("file") {
            file_name = field.file_name().unwrap_or("upload.xlsx").to_string();
            let data = field.bytes().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
            file_bytes = Some(data.to_vec());
        }
    }
    let bytes = file_bytes.ok_or((StatusCode::BAD_REQUEST, "File tidak ditemukan".to_string()))?;

    // parse with calamine from bytes
    let cursor = std::io::Cursor::new(bytes);
    let mut wb = calamine::open_workbook_auto_from_rs(cursor).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let sheet_name = if wb.sheet_names().iter().any(|s| s == "Terpilih") {
        "Terpilih".to_string()
    } else {
        wb.sheet_names().first().cloned().unwrap_or_default()
    };
    let range = wb.worksheet_range(&sheet_name).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let mut rows_iter = range.rows();
    let header_row = rows_iter.next().ok_or((StatusCode::BAD_REQUEST, "Lembar kosong".to_string()))?;
    let headers: Vec<String> = header_row.iter().map(|c| commands::norm_col(&c.to_string())).collect();
    let required = ["NAMA LENGKAP", "NIP", "STATUS PEGAWAI"];
    for r in required {
        if !headers.iter().any(|h| h == r) {
            return Err((StatusCode::BAD_REQUEST, format!("Kolom wajib tidak ditemukan: {}", r)));
        }
    }

    // build raw rows
    let mut raw_rows: Vec<std::collections::HashMap<String, String>> = Vec::new();
    let mut duplicate_nips: Vec<String> = Vec::new();
    let mut seen_nips: std::collections::HashSet<String> = std::collections::HashSet::new();
    for row in rows_iter {
        let mut obj = std::collections::HashMap::new();
        for (i, cell) in row.iter().enumerate() {
            if i < headers.len() {
                let h = &headers[i];
                let v = cell.to_string();
                if h == "NIP" {
                    let n = v.replace(".0", "").trim().to_string();
                    if !n.is_empty() && seen_nips.contains(&n) && !duplicate_nips.contains(&n) {
                        duplicate_nips.push(n.clone());
                    }
                    seen_nips.insert(n.clone());
                    obj.insert(h.clone(), n);
                } else if h == "DESKRIPSI GOLONGAN" {
                    let v = v.trim().to_string();
                    obj.insert(h.clone(), if v == "-" { String::new() } else { v });
                } else {
                    obj.insert(h.clone(), v.trim().to_string());
                }
            }
        }
        if obj.values().all(|v| v.is_empty()) { continue; }
        raw_rows.push(obj);
    }
    if raw_rows.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Lembar kerja tidak berisi data.".to_string()));
    }

    // parse to EmployeeInput and insert
    let mut inputs: Vec<models::EmployeeInput> = Vec::new();
    for (ri, r) in raw_rows.iter().enumerate() {
        let get = |k: &str| r.get(k).cloned().unwrap_or_default();
        let parse_i64 = |s: &str| -> Option<i64> { s.trim().parse::<i64>().ok() };
        inputs.push(models::EmployeeInput {
            row_index: (ri + 1) as i64,
            nama_lengkap: get("NAMA LENGKAP"),
            nip: get("NIP"),
            status_pegawai: get("STATUS PEGAWAI"),
            golongan: get("GOLONGAN"),
            deskripsi_golongan: get("DESKRIPSI GOLONGAN"),
            nama_jabatan: get("NAMA JABATAN"),
            unit_organisasi: get("UNIT ORGANISASI"),
            unit_kerja: get("UNIT KERJA / SATUAN KERJA"),
            eselon: get("ESELON"),
            mkg: get("MKG"),
            bidang_studi: get("BIDANG STUDI"),
            jurusan: get("JURUSAN"),
            kelompok_jafung: get("KELOMPOK JAFUNG"),
            kelas_jabatan: parse_i64(&get("KELAS JABATAN")),
            jenis_kelamin: get("JENIS KELAMIN"),
            urutan_unker: parse_i64(&get("URUTAN UNKER / SATKER PS")),
            provinsi: get("PROVINSI"),
            teknik_ps: get("TEKNIK PS"),
            jenis_jabatan: get("JENIS JABATAN"),
            kategori: get("KATEGORI"),
        });
    }

    let mut conn = db.0.lock().unwrap();
    let tx = conn.transaction().map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let now = chrono::Utc::now().to_rfc3339();
    tx.execute("INSERT INTO import_batches (file_name, imported_at, row_count) VALUES (?1,?2,?3)",
        rusqlite::params![file_name, now, inputs.len() as i64])
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let batch_id = tx.last_insert_rowid();
    for ei in &inputs {
        tx.execute(
            "INSERT INTO employees (batch_id,row_index,nama_lengkap,nip,status_pegawai,golongan,deskripsi_golongan,nama_jabatan,unit_organisasi,unit_kerja,eselon,mkg,bidang_studi,jurusan,kelompok_jafung,kelas_jabatan,jenis_kelamin,urutan_unker,provinsi,teknik_ps,jenis_jabatan,kategori) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
            rusqlite::params![batch_id, ei.row_index, ei.nama_lengkap, ei.nip, ei.status_pegawai, ei.golongan, ei.deskripsi_golongan, ei.nama_jabatan, ei.unit_organisasi, ei.unit_kerja, ei.eselon, ei.mkg, ei.bidang_studi, ei.jurusan, ei.kelompok_jafung, ei.kelas_jabatan, ei.jenis_kelamin, ei.urutan_unker, ei.provinsi, ei.teknik_ps, ei.jenis_jabatan, ei.kategori],
        ).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    }
    tx.commit().map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let emps = commands::load_employees(&conn);
    let flagged = emps.iter().filter(|e| !e.issues.is_empty()).count() as i64;

    Ok(Json(models::ImportResult {
        batch_id,
        file_name,
        row_count: inputs.len() as i64,
        flagged_count: flagged,
        duplicate_nips,
    }))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let db = init_db(std::path::Path::new("./data")).expect("init db");
    let state = Arc::new(db);

    // expose helpers
    let api = Router::new()
        .route("/source", get(commands::get_source_info))
        .route("/import", post(import_handler))
        .route("/reset", post(commands::reset_to_simulation))
        .route("/employees", get(commands::list_employees))
        .route("/employees/:nip", get(commands::get_employee))
        .route("/employees/:nip/matched", get(commands::get_matched_programs))
        .route("/unique/:column", get(commands::unique_values))
        .route("/exclusions", get(commands::get_exclusions))
        .route("/exclusions/toggle", post(commands::toggle_exclusion))
        .route("/exclusions/reset", post(commands::reset_exclusions))
        .route("/programs", get(commands::list_programs).post(commands::save_program))
        .route("/programs/:id", delete(commands::delete_program))
        .route("/preview", post(commands::preview_match))
        .route("/active-count", get(commands::get_active_count))
        .route("/candidates/:program_id", get(commands::list_candidates))
        .route("/export/xlsx", post(export_xlsx_handler))
        .route("/export/csv", post(export_csv_handler))
        .route("/presets", get(commands::list_presets).post(commands::save_preset))
        .route("/presets/:id", delete(commands::delete_preset))
        .with_state(state);

    let app = Router::new()
        .nest("/api", api)
        .fallback_service(ServeDir::new("../frontend/dist"))
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any));

    let addr = "0.0.0.0:3000";
    println!("Server running on http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
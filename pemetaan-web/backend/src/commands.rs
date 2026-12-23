use crate::db::Db;
use axum::{extract::{State, Query, Path}, Json, http::StatusCode};
use std::sync::Arc;
use crate::issues;
use crate::matching;
use crate::models::*;
use crate::models;
use rusqlite::{params, Row};
use std::collections::{HashMap, HashSet};

fn row_to_employee(row: &Row) -> rusqlite::Result<Employee> {
    let mut e = Employee {
        id: row.get(0)?,
        batch_id: row.get(1)?,
        row_index: row.get(2)?,
        nama_lengkap: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
        nip: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
        status_pegawai: row.get::<_, Option<String>>(5)?.unwrap_or_default(),
        golongan: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
        deskripsi_golongan: row.get::<_, Option<String>>(7)?.unwrap_or_default(),
        nama_jabatan: row.get::<_, Option<String>>(8)?.unwrap_or_default(),
        unit_organisasi: row.get::<_, Option<String>>(9)?.unwrap_or_default(),
        unit_kerja: row.get::<_, Option<String>>(10)?.unwrap_or_default(),
        eselon: row.get::<_, Option<String>>(11)?.unwrap_or_default(),
        mkg: row.get::<_, Option<String>>(12)?.unwrap_or_default(),
        bidang_studi: row.get::<_, Option<String>>(13)?.unwrap_or_default(),
        jurusan: row.get::<_, Option<String>>(14)?.unwrap_or_default(),
        kelompok_jafung: row.get::<_, Option<String>>(15)?.unwrap_or_default(),
        kelas_jabatan: row.get(16)?,
        jenis_kelamin: row.get::<_, Option<String>>(17)?.unwrap_or_default(),
        urutan_unker: row.get(18)?,
        provinsi: row.get::<_, Option<String>>(19)?.unwrap_or_default(),
        teknik_ps: row.get::<_, Option<String>>(20)?.unwrap_or_default(),
        jenis_jabatan: row.get::<_, Option<String>>(21)?.unwrap_or_default(),
        kategori: row.get::<_, Option<String>>(22)?.unwrap_or_default(),
        issues: vec![],
    };
    e.issues = issues::detect_issues(&e);
    Ok(e)
}

const EMP_COLS: &str = "id,batch_id,row_index,nama_lengkap,nip,status_pegawai,golongan,deskripsi_golongan,nama_jabatan,unit_organisasi,unit_kerja,eselon,mkg,bidang_studi,jurusan,kelompok_jafung,kelas_jabatan,jenis_kelamin,urutan_unker,provinsi,teknik_ps,jenis_jabatan,kategori";

fn active_batch_id(conn: &rusqlite::Connection) -> Option<i64> {
    conn.query_row("SELECT id FROM import_batches ORDER BY id DESC LIMIT 1", [], |r| r.get(0)).ok()
}

pub fn load_employees(conn: &rusqlite::Connection) -> Vec<Employee> {
    let Some(bid) = active_batch_id(conn) else { return vec![]; };
    let sql = format!("SELECT {} FROM employees WHERE batch_id=?1 ORDER BY row_index", EMP_COLS);
    let mut stmt = match conn.prepare(&sql) { Ok(s) => s, Err(_) => return vec![] };
    let rows = stmt.query_map(params![bid], row_to_employee);
    match rows {
        Ok(iter) => iter.filter_map(|r| r.ok()).collect(),
        Err(_) => vec![],
    }
}

fn excluded_set(conn: &rusqlite::Connection) -> HashSet<String> {
    let mut set = HashSet::new();
    if let Ok(mut stmt) = conn.prepare("SELECT issue_id FROM exclusions WHERE excluded=1") {
        if let Ok(iter) = stmt.query_map([], |r| r.get::<_, String>(0)) {
            for id in iter.flatten() {
                set.insert(id);
            }
        }
    }
    set
}

fn is_excluded(emp: &Employee, excl: &HashSet<String>) -> bool {
    emp.issues.iter().any(|i| excl.contains(i))
}

fn basename(p: &str) -> String {
    p.rsplit(['\\', '/']).next().unwrap_or(p).to_string()
}

pub fn norm_col(k: &str) -> String {
    let mut s = k.trim().to_uppercase();
    if s == "PROPINSI2" { s = "PROVINSI".to_string(); }
    if s == "JENIS JABATAN2" { s = "JENIS JABATAN".to_string(); }
    s
}

// ---------- commands ----------

pub async fn get_source_info(State(db): State<Arc<Db>>) -> Result<Json<(String, i64)>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    let name: String = conn.query_row(
        "SELECT file_name FROM import_batches ORDER BY id DESC LIMIT 1",
        [], |r| r.get(0)).unwrap_or_else(|_| "Data Simulasi".to_string());
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM employees WHERE batch_id=(SELECT id FROM import_batches ORDER BY id DESC LIMIT 1)",
        [], |r| r.get(0)).unwrap_or(0);
    let ty = if name == "Data Simulasi" { "simulation" } else { "file" };
    Ok(Json((format!("{}|{}", ty, name), count)))
}

pub async fn import_excel(State(db): State<Arc<Db>>, file_path: String) -> Result<Json<ImportResult>, (StatusCode, String)> {
    use calamine::Reader;
    let mut wb = calamine::open_workbook_auto(&file_path).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let sheet_name = if wb.sheet_names().iter().any(|s| s == "Terpilih") {
        "Terpilih".to_string()
    } else {
        wb.sheet_names().first().cloned().unwrap_or_default()
    };
    let range = wb.worksheet_range(&sheet_name).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let mut rows_iter = range.rows();
    let header_row = rows_iter.next().ok_or((StatusCode::BAD_REQUEST, "Lembar kosong".to_string()))?;
    let headers: Vec<String> = header_row.iter().map(|c| norm_col(&c.to_string())).collect();
    let required = ["NAMA LENGKAP", "NIP", "STATUS PEGAWAI"];
    for r in required {
        if !headers.iter().any(|h| h == r) {
            return Err((StatusCode::BAD_REQUEST, format!("Kolom wajib tidak ditemukan: {}", r)));
        }
    }
    let idx = |name: &str| headers.iter().position(|h| h == name);

    let mut raw_rows: Vec<HashMap<String, String>> = Vec::new();
    let mut duplicate_nips: Vec<String> = Vec::new();
    let mut seen_nips: HashSet<String> = HashSet::new();

    for row in rows_iter {
        let mut obj: HashMap<String, String> = HashMap::new();
        for (i, cell) in row.iter().enumerate() {
            if i < headers.len() {
                let h = &headers[i];
                let v = cell.to_string();
                if h == "NIP" {
                    let n = v.replace(".0", "").trim().to_string();
                    if !n.is_empty() && seen_nips.contains(&n) {
                        if !duplicate_nips.contains(&n) { duplicate_nips.push(n.clone()); }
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
        // skip fully empty rows
        if obj.values().all(|v| v.is_empty()) { continue; }
        raw_rows.push(obj);
    }
    if raw_rows.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Lembar kerja tidak berisi data.".to_string()));
    }

    // parse to EmployeeInput
    let mut inputs: Vec<EmployeeInput> = Vec::new();
    for (ri, r) in raw_rows.iter().enumerate() {
        let get = |k: &str| r.get(k).cloned().unwrap_or_default();
        let parse_i64 = |s: &str| -> Option<i64> { s.trim().parse::<i64>().ok() };
        let ei = EmployeeInput {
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
        };
        inputs.push(ei);
    }

    let mut conn = db.0.lock().unwrap();
    let tx = conn.transaction().map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    // new batch
    let now = chrono::Utc::now().to_rfc3339();
    tx.execute("INSERT INTO import_batches (file_name, imported_at, row_count) VALUES (?1,?2,?3)",
        params![basename(&file_path), now, inputs.len() as i64])
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let batch_id = tx.last_insert_rowid();

    for ei in &inputs {
        tx.execute(
            "INSERT INTO employees (batch_id,row_index,nama_lengkap,nip,status_pegawai,golongan,deskripsi_golongan,nama_jabatan,unit_organisasi,unit_kerja,eselon,mkg,bidang_studi,jurusan,kelompok_jafung,kelas_jabatan,jenis_kelamin,urutan_unker,provinsi,teknik_ps,jenis_jabatan,kategori) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
            params![batch_id, ei.row_index, ei.nama_lengkap, ei.nip, ei.status_pegawai, ei.golongan, ei.deskripsi_golongan, ei.nama_jabatan, ei.unit_organisasi, ei.unit_kerja, ei.eselon, ei.mkg, ei.bidang_studi, ei.jurusan, ei.kelompok_jafung, ei.kelas_jabatan, ei.jenis_kelamin, ei.urutan_unker, ei.provinsi, ei.teknik_ps, ei.jenis_jabatan, ei.kategori],
        ).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    }
    tx.commit().map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    // flagged count
    let emps = load_employees(&conn);
    let flagged = emps.iter().filter(|e| !e.issues.is_empty()).count() as i64;

    let file_name = basename(&file_path);
    Ok(Json(ImportResult {
        batch_id,
        file_name,
        row_count: inputs.len() as i64,
        flagged_count: flagged,
        duplicate_nips,
    }))
}

pub async fn reset_to_simulation(State(db): State<Arc<Db>>) -> Result<Json<()>, (StatusCode, String)> {
    // remove all batches -> employees cascade
    let conn = db.0.lock().unwrap();
    conn.execute("DELETE FROM import_batches", []).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    // insert simulation? We'll just clear; frontend can show empty. For parity, load SIMULATION not stored. Keep simple: clear.
    Ok(Json(()))
}

pub async fn list_employees(State(db): State<Arc<Db>>, Query(filter): Query<EmployeeFilter>) -> Result<Json<Page<Employee>>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    let excl = excluded_set(&conn);
    let all = load_employees(&conn);
    let q = filter.search.clone().unwrap_or_default().to_lowercase();
    let mut filtered: Vec<Employee> = all.into_iter().filter(|e| {
        if !q.is_empty() {
            let hay = format!("{} {}", e.nama_lengkap, e.nip).to_lowercase();
            if !hay.contains(&q) { return false; }
        }
        if let Some(v) = &filter.unit { if !v.is_empty() && e.unit_kerja != *v { return false; } }
        if let Some(v) = &filter.provinsi { if !v.is_empty() && e.provinsi != *v { return false; } }
        if let Some(v) = &filter.status { if !v.is_empty() && e.status_pegawai != *v { return false; } }
        if let Some(v) = &filter.jenis_jabatan { if !v.is_empty() && e.jenis_jabatan != *v { return false; } }
        if let Some(v) = &filter.kategori { if !v.is_empty() && e.kategori != *v { return false; } }
        if let Some(v) = &filter.kelompok_jafung { if !v.is_empty() && e.kelompok_jafung != *v { return false; } }
        true
    }).collect();

    // apply exclusions? For data-pegawai page we show all (incl excluded) with status. Keep all.
    let total = filtered.len() as i64;
    let page = filter.page.unwrap_or(1).max(1);
    let ps = filter.page_size.unwrap_or(25).max(1);
    let start = ((page - 1) * ps) as usize;
    let end = (start + ps as usize).min(filtered.len());
    let items = if start < filtered.len() { filtered[start..end].to_vec() } else { vec![] };
    // attach excluded flag via issues? We'll let frontend compute using issues+exclusions separately; but exclusions not in Page. Add a parallel? Keep simple: frontend fetches exclusions.
    Ok(Json(Page { items, total, page, page_size: ps }))
}

pub async fn get_employee(State(db): State<Arc<Db>>, Path(nip): Path<String>) -> Result<Json<Option<Employee>>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    let all = load_employees(&conn);
    Ok(Json(all.into_iter().find(|e| e.nip == nip)))
}

pub async fn unique_values(State(db): State<Arc<Db>>, Path(column): Path<String>) -> Result<Json<Vec<String>>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    let all = load_employees(&conn);
    let mut set: HashSet<String> = HashSet::new();
    for e in &all {
        let v = match column.as_str() {
            "UNIT KERJA / SATUAN KERJA" | "unit_kerja" => e.unit_kerja.clone(),
            "PROVINSI" | "provinsi" => e.provinsi.clone(),
            "STATUS PEGAWAI" | "status_pegawai" => e.status_pegawai.clone(),
            "JENIS JABATAN" | "jenis_jabatan" => e.jenis_jabatan.clone(),
            "KATEGORI" | "kategori" => e.kategori.clone(),
            "KELOMPOK JAFUNG" | "kelompok_jafung" => e.kelompok_jafung.clone(),
            "ESELON" | "eselon" => e.eselon.clone(),
            "BIDANG STUDI" | "bidang_studi" => e.bidang_studi.clone(),
            _ => String::new(),
        };
        let v = v.trim().to_string();
        if !v.is_empty() { set.insert(v); }
    }
    let mut v: Vec<String> = set.into_iter().collect();
    v.sort();
    Ok(Json(v))
}

pub async fn get_exclusions(State(db): State<Arc<Db>>) -> Result<Json<Vec<(String, bool)>>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    let mut stmt = conn.prepare("SELECT issue_id, excluded FROM exclusions").map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let iter = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? == 1))).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(iter.flatten().collect()))
}

pub async fn toggle_exclusion(State(db): State<Arc<Db>>, Json(req): Json<models::ToggleExclusionRequest>) -> Result<Json<()>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    conn.execute(
        "INSERT INTO exclusions (issue_id, excluded) VALUES (?1,?2) ON CONFLICT(issue_id) DO UPDATE SET excluded=excluded",
        params![req.issue_id, if req.excluded { 1 } else { 0 }],
    ).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(()))
}

pub async fn reset_exclusions(State(db): State<Arc<Db>>) -> Result<Json<()>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    conn.execute("DELETE FROM exclusions", []).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(()))
}

pub async fn list_programs(State(db): State<Arc<Db>>) -> Result<Json<Vec<Program>>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    let mut stmt = conn.prepare("SELECT id,kategori,nama,metode,jp,catatan FROM training_programs ORDER BY kategori,nama").map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let programs: Vec<(String,String,String,Option<String>,Option<i64>,Option<String>)> = stmt.query_map([], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
    }).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?.flatten().collect();

    let mut out = Vec::new();
    for (id, kat, nama, metode, jp, catatan) in programs {
        // load rules
        let mut rstmt = conn.prepare("SELECT rule_key, value FROM training_rules WHERE program_id=?1").unwrap();
        let mut rules: HashMap<String, Vec<String>> = HashMap::new();
        if let Ok(iter) = rstmt.query_map(params![id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
            for (k, v) in iter.flatten() {
                rules.entry(k).or_default().push(v);
            }
        }
        out.push(Program {
            id,
            kategori: kat,
            nama,
            metode: metode.unwrap_or_default(),
            jp,
            catatan: catatan.unwrap_or_default(),
            rules,
        });
    }
    Ok(Json(out))
}

pub async fn save_program(State(db): State<Arc<Db>>, Json(req): Json<models::SaveProgramRequest>) -> Result<Json<String>, (StatusCode, String)> {
    let mut conn = db.0.lock().unwrap();
    let tx = conn.transaction().map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let pid = req.id.clone().unwrap_or_else(|| format!("prg_{}", uuid::Uuid::new_v4()));
    // upsert
    tx.execute(
        "INSERT INTO training_programs (id,kategori,nama,metode,jp,catatan) VALUES (?1,?2,?3,?4,?5,?6) ON CONFLICT(id) DO UPDATE SET kategori=excluded.kategori, nama=excluded.nama, metode=excluded.metode, jp=excluded.jp, catatan=excluded.catatan",
        params![pid, req.kategori, req.nama, req.metode, req.jp, req.catatan],
    ).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    // reset rules
    tx.execute("DELETE FROM training_rules WHERE program_id=?1", params![pid]).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    for (k, vals) in &req.rules {
        for v in vals {
            tx.execute("INSERT OR IGNORE INTO training_rules (program_id,rule_key,value) VALUES (?1,?2,?3)",
                params![pid, k, v]).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
        }
    }
    tx.commit().map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(pid))
}

pub async fn delete_program(State(db): State<Arc<Db>>, id: String) -> Result<Json<()>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    conn.execute("DELETE FROM training_programs WHERE id=?1", params![id]).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(()))
}

pub async fn preview_match(State(db): State<Arc<Db>>, Json(req): Json<models::PreviewRequest>) -> Result<Json<i64>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    let excl = excluded_set(&conn);
    let emps = load_employees(&conn);
    let active: Vec<&Employee> = emps.iter().filter(|e| !is_excluded(e, &excl)).collect();
    let cnt = active.iter().filter(|e| matching::evaluate_match(e, &req.rules).0).count();
    Ok(Json(cnt as i64))
}

pub async fn get_active_count(State(db): State<Arc<Db>>) -> Result<Json<i64>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    let excl = excluded_set(&conn);
    let emps = load_employees(&conn);
    Ok(Json(emps.iter().filter(|e| !is_excluded(e, &excl)).count() as i64))
}

pub async fn list_candidates(State(db): State<Arc<Db>>, Path(program_id): Path<String>, Query(filter): Query<EmployeeFilter>) -> Result<Json<Page<Employee>>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    // find program rules
    let mut stmt = conn.prepare("SELECT rule_key, value FROM training_rules WHERE program_id=?1").map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let mut rules: HashMap<String, Vec<String>> = HashMap::new();
    if let Ok(iter) = stmt.query_map(params![program_id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
        for (k, v) in iter.flatten() {
            rules.entry(k).or_default().push(v);
        }
    }
    let excl = excluded_set(&conn);
    let all = load_employees(&conn);
    let q = filter.search.clone().unwrap_or_default().to_lowercase();
    let f_unit = filter.unit.clone().unwrap_or_default();
    let f_prov = filter.provinsi.clone().unwrap_or_default();
    let mut filtered: Vec<Employee> = all.into_iter()
        .filter(|e| !is_excluded(e, &excl))
        .filter(|e| matching::evaluate_match(e, &rules).0)
        .filter(|e| {
            if !q.is_empty() {
                let hay = format!("{} {}", e.nama_lengkap, e.nip).to_lowercase();
                if !hay.contains(&q) { return false; }
            }
            if !f_unit.is_empty() && e.unit_kerja != f_unit { return false; }
            if !f_prov.is_empty() && e.provinsi != f_prov { return false; }
            true
        }).collect();

    let total = filtered.len() as i64;
    let page = filter.page.unwrap_or(1).max(1);
    let ps = filter.page_size.unwrap_or(25).max(1);
    let start = ((page - 1) * ps) as usize;
    let end = (start + ps as usize).min(filtered.len());
    let items = if start < filtered.len() { filtered[start..end].to_vec() } else { vec![] };
    Ok(Json(Page { items, total, page, page_size: ps }))
}

pub async fn export_xlsx(State(db): State<Arc<Db>>, Json(req): Json<models::ExportRequest>) -> Result<Json<String>, (StatusCode, String)> {
    use rust_xlsxwriter::*;
    let conn = db.0.lock().unwrap();
    let all = load_employees(&conn);
    let map: HashMap<String, &Employee> = all.iter().map(|e| (e.nip.clone(), e)).collect();
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name(&req.sheet_name).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    let headers = ["NAMA LENGKAP","NIP","STATUS PEGAWAI","GOLONGAN","DESKRIPSI GOLONGAN","NAMA JABATAN","UNIT ORGANISASI","UNIT KERJA / SATUAN KERJA","ESELON","MKG","BIDANG STUDI","JURUSAN","KELOMPOK JAFUNG","KELAS JABATAN","JENIS KELAMIN","URUTAN UNKER / SATKER PS","PROVINSI","TEKNIK PS","JENIS JABATAN","KATEGORI"];
    for (i, h) in headers.iter().enumerate() {
        worksheet.write_string(0, i as u16, *h).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    }
    let mut r = 1u32;
    for nip in &req.rows_nip {
        if let Some(e) = map.get(nip) {
            let vals: Vec<String> = vec![
                e.nama_lengkap.clone(), e.nip.clone(), e.status_pegawai.clone(), e.golongan.clone(),
                e.deskripsi_golongan.clone(), e.nama_jabatan.clone(), e.unit_organisasi.clone(),
                e.unit_kerja.clone(), e.eselon.clone(), e.mkg.clone(), e.bidang_studi.clone(),
                e.jurusan.clone(), e.kelompok_jafung.clone(),
                e.kelas_jabatan.map(|x| x.to_string()).unwrap_or_default(),
                e.jenis_kelamin.clone(), e.urutan_unker.map(|x| x.to_string()).unwrap_or_default(),
                e.provinsi.clone(), e.teknik_ps.clone(), e.jenis_jabatan.clone(), e.kategori.clone(),
            ];
            for (i, v) in vals.iter().enumerate() {
                if i == 1 {
                    worksheet.write_string_with_format(r, i as u16, v, &Format::new().set_num_format("@")).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                } else {
                    worksheet.write_string(r, i as u16, v).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                }
            }
            r += 1;
        }
    }
    let file_path = "./exports/export.xlsx".to_string();
    std::fs::create_dir_all("./exports").ok();
    workbook.save(&file_path).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(file_path))
}

pub async fn export_csv(State(db): State<Arc<Db>>, Json(req): Json<models::ExportRequest>) -> Result<Json<String>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    let all = load_employees(&conn);
    let map: HashMap<String, &Employee> = all.iter().map(|e| (e.nip.clone(), e)).collect();
    let headers = ["NAMA LENGKAP","NIP","STATUS PEGAWAI","GOLONGAN","DESKRIPSI GOLONGAN","NAMA JABATAN","UNIT ORGANISASI","UNIT KERJA / SATUAN KERJA","ESELON","MKG","BIDANG STUDI","JURUSAN","KELOMPOK JAFUNG","KELAS JABATAN","JENIS KELAMIN","URUTAN UNKER / SATKER PS","PROVINSI","TEKNIK PS","JENIS JABATAN","KATEGORI"];
    let mut lines = vec![headers.join(",")];
    let esc = |s: &str| {
        if s.contains(',') || s.contains('"') || s.contains('\n') {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else { s.to_string() }
    };
    for nip in &req.rows_nip {
        if let Some(e) = map.get(nip) {
            let vals = [
                e.nama_lengkap.as_str(), e.nip.as_str(), e.status_pegawai.as_str(), e.golongan.as_str(),
                e.deskripsi_golongan.as_str(), e.nama_jabatan.as_str(), e.unit_organisasi.as_str(),
                e.unit_kerja.as_str(), e.eselon.as_str(), e.mkg.as_str(), e.bidang_studi.as_str(),
                e.jurusan.as_str(), e.kelompok_jafung.as_str(),
            ];
            // simpler: build full row
            let row = vec![
                esc(&e.nama_lengkap), esc(&e.nip), esc(&e.status_pegawai), esc(&e.golongan),
                esc(&e.deskripsi_golongan), esc(&e.nama_jabatan), esc(&e.unit_organisasi),
                esc(&e.unit_kerja), esc(&e.eselon), esc(&e.mkg), esc(&e.bidang_studi),
                esc(&e.jurusan), esc(&e.kelompok_jafung),
                esc(&e.kelas_jabatan.map(|x| x.to_string()).unwrap_or_default()),
                esc(&e.jenis_kelamin),
                esc(&e.urutan_unker.map(|x| x.to_string()).unwrap_or_default()),
                esc(&e.provinsi), esc(&e.teknik_ps), esc(&e.jenis_jabatan), esc(&e.kategori),
            ];
            lines.push(row.join(","));
        }
    }
    let file_path = "./exports/export.csv".to_string();
    std::fs::create_dir_all("./exports").ok();
    std::fs::write(&file_path, lines.join("\r\n")).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(file_path))
}

pub async fn list_presets(State(db): State<Arc<Db>>) -> Result<Json<Vec<(i64, String, String)>>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    let mut stmt = conn.prepare("SELECT id,name,page FROM filter_presets ORDER BY id").map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let iter = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(iter.flatten().collect()))
}

pub async fn save_preset(State(db): State<Arc<Db>>, Json(req): Json<models::SavePresetRequest>) -> Result<Json<i64>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    conn.execute("INSERT INTO filter_presets (name,page,filters_json) VALUES (?1,?2,?3)",
        params![req.name, req.page, req.filters_json]).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(conn.last_insert_rowid()))
}

pub async fn delete_preset(State(db): State<Arc<Db>>, Path(id): Path<i64>) -> Result<Json<()>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    conn.execute("DELETE FROM filter_presets WHERE id=?1", params![id]).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(()))
}

pub async fn get_matched_programs(State(db): State<Arc<Db>>, Path(nip): Path<String>) -> Result<Json<Vec<models::MatchedProgram>>, (StatusCode, String)> {
    let conn = db.0.lock().unwrap();
    let emps = load_employees(&conn);
    let emp = emps.into_iter().find(|e| e.nip == nip).ok_or((StatusCode::NOT_FOUND, "Pegawai tidak ditemukan".to_string()))?;
    let mut stmt = conn.prepare("SELECT id,kategori,nama,metode,jp,catatan FROM training_programs ORDER BY kategori,nama").map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let progs: Vec<(String,String,String,Option<String>,Option<i64>,Option<String>)> = stmt.query_map([], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
    }).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?.flatten().collect();
    let mut programs = Vec::new();
    for (id, kat, nama, metode, jp, catatan) in progs {
        let mut rstmt = conn.prepare("SELECT rule_key, value FROM training_rules WHERE program_id=?1").unwrap();
        let mut rules: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
        if let Ok(iter) = rstmt.query_map(rusqlite::params![id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
            for (k, v) in iter.flatten() {
                rules.entry(k).or_default().push(v);
            }
        }
        programs.push(models::Program { id, kategori: kat, nama, metode: metode.unwrap_or_default(), jp, catatan: catatan.unwrap_or_default(), rules });
    }
    let mut out = Vec::new();
    for p in programs {
        let (m, reasons) = matching::evaluate_match(&emp, &p.rules);
        if m {
            out.push(models::MatchedProgram { program: p, reasons });
        }
    }
    Ok(Json(out))
}

use rusqlite::{Connection, Result};
use std::sync::{Arc, Mutex};

pub struct Db(pub Mutex<Connection>);

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Db>,
}

pub const MIGRATIONS: &str = r#"
CREATE TABLE IF NOT EXISTS import_batches (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  file_name TEXT NOT NULL,
  imported_at TEXT NOT NULL,
  row_count INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS employees (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  batch_id INTEGER NOT NULL REFERENCES import_batches(id) ON DELETE CASCADE,
  row_index INTEGER NOT NULL,
  nama_lengkap TEXT,
  nip TEXT,
  status_pegawai TEXT,
  golongan TEXT,
  deskripsi_golongan TEXT,
  nama_jabatan TEXT,
  unit_organisasi TEXT,
  unit_kerja TEXT,
  eselon TEXT,
  mkg TEXT,
  bidang_studi TEXT,
  jurusan TEXT,
  kelompok_jafung TEXT,
  kelas_jabatan INTEGER,
  jenis_kelamin TEXT,
  urutan_unker INTEGER,
  provinsi TEXT,
  teknik_ps TEXT,
  jenis_jabatan TEXT,
  kategori TEXT
);
CREATE INDEX IF NOT EXISTS idx_emp_nip ON employees(nip);
CREATE INDEX IF NOT EXISTS idx_emp_unit ON employees(unit_kerja);
CREATE INDEX IF NOT EXISTS idx_emp_prov ON employees(provinsi);
CREATE INDEX IF NOT EXISTS idx_emp_status ON employees(status_pegawai);

CREATE TABLE IF NOT EXISTS training_programs (
  id TEXT PRIMARY KEY,
  kategori TEXT NOT NULL,
  nama TEXT NOT NULL UNIQUE,
  metode TEXT,
  jp INTEGER,
  catatan TEXT
);

CREATE TABLE IF NOT EXISTS training_rules (
  program_id TEXT NOT NULL REFERENCES training_programs(id) ON DELETE CASCADE,
  rule_key TEXT NOT NULL,
  value TEXT NOT NULL,
  PRIMARY KEY (program_id, rule_key, value)
);

CREATE TABLE IF NOT EXISTS exclusions (
  issue_id TEXT PRIMARY KEY,
  excluded INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS filter_presets (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  page TEXT NOT NULL,
  filters_json TEXT NOT NULL
);
"#;

pub fn open_and_migrate(path: &std::path::Path) -> Result<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    conn.execute_batch(MIGRATIONS)?;
    Ok(conn)
}

pub fn init_db(app_data_dir: &std::path::Path) -> Result<Db> {
    let path = app_data_dir.join("pemetaan.db");
    let conn = open_and_migrate(&path)?;
    Ok(Db(Mutex::new(conn)))
}
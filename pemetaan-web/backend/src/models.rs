use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Employee {
    pub id: i64,
    pub batch_id: i64,
    pub row_index: i64,
    pub nama_lengkap: String,
    pub nip: String,
    pub status_pegawai: String,
    pub golongan: String,
    pub deskripsi_golongan: String,
    pub nama_jabatan: String,
    pub unit_organisasi: String,
    pub unit_kerja: String,
    pub eselon: String,
    pub mkg: String,
    pub bidang_studi: String,
    pub jurusan: String,
    pub kelompok_jafung: String,
    pub kelas_jabatan: Option<i64>,
    pub jenis_kelamin: String,
    pub urutan_unker: Option<i64>,
    pub provinsi: String,
    pub teknik_ps: String,
    pub jenis_jabatan: String,
    pub kategori: String,
    #[serde(default)]
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmployeeInput {
    pub row_index: i64,
    pub nama_lengkap: String,
    pub nip: String,
    pub status_pegawai: String,
    pub golongan: String,
    pub deskripsi_golongan: String,
    pub nama_jabatan: String,
    pub unit_organisasi: String,
    pub unit_kerja: String,
    pub eselon: String,
    pub mkg: String,
    pub bidang_studi: String,
    pub jurusan: String,
    pub kelompok_jafung: String,
    pub kelas_jabatan: Option<i64>,
    pub jenis_kelamin: String,
    pub urutan_unker: Option<i64>,
    pub provinsi: String,
    pub teknik_ps: String,
    pub jenis_jabatan: String,
    pub kategori: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmployeeFilter {
    pub search: Option<String>,
    pub unit: Option<String>,
    pub provinsi: Option<String>,
    pub status: Option<String>,
    pub jenis_jabatan: Option<String>,
    pub kategori: Option<String>,
    pub kelompok_jafung: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub batch_id: i64,
    pub file_name: String,
    pub row_count: i64,
    pub flagged_count: i64,
    pub duplicate_nips: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Program {
    pub id: String,
    pub kategori: String,
    pub nama: String,
    pub metode: String,
    pub jp: Option<i64>,
    pub catatan: String,
    pub rules: std::collections::HashMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToggleExclusionRequest {
    pub issue_id: String,
    pub excluded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveProgramRequest {
    pub id: Option<String>,
    pub kategori: String,
    pub nama: String,
    pub metode: Option<String>,
    pub jp: Option<i64>,
    pub catatan: Option<String>,
    pub rules: std::collections::HashMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewRequest {
    pub rules: std::collections::HashMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavePresetRequest {
    pub name: String,
    pub page: String,
    pub filters_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportRequest {
    pub rows_nip: Vec<String>,
    pub sheet_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchedProgram {
    pub program: Program,
    pub reasons: Vec<String>,
}
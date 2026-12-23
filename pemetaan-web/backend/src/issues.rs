use crate::models::Employee;

pub const ISSUE_DEFS: &[(&str, &str)] = &[
    ("golongan_kosong", "Golongan / Deskripsi Golongan kosong"),
    ("bidang_kosong", "Bidang Studi kosong"),
    ("eselon_non_struktural", "Eselon tidak sesuai Jenis Jabatan"),
    ("perumahan_non_pu", "Penata Kelola Perumahan di JF Bidang Non PU"),
    ("mismatch_bidang_teknik", "Ketidaksesuaian Bidang Studi vs Teknik PS"),
];

pub fn detect_issues(e: &Employee) -> Vec<String> {
    let mut issues = Vec::new();
    let gol = e.golongan.trim();
    let desk = e.deskripsi_golongan.trim();
    let bidang = e.bidang_studi.trim();
    let eselon = e.eselon.trim();
    let jenis = e.jenis_jabatan.trim().to_uppercase();
    let jafung = e.kelompok_jafung.trim().to_uppercase();
    let kategori = e.kategori.trim().to_uppercase();
    let teknik = e.teknik_ps.trim().to_lowercase();

    if gol.is_empty() || desk.is_empty() || desk == "-" {
        issues.push("golongan_kosong".to_string());
    }
    if bidang.is_empty() {
        issues.push("bidang_kosong".to_string());
    }
    if !eselon.is_empty() && jenis != "JABATAN STRUKTURAL" {
        issues.push("eselon_non_struktural".to_string());
    }
    if jafung == "PENATA KELOLA PERUMAHAN" && kategori == "JF BIDANG NON PU" {
        issues.push("perumahan_non_pu".to_string());
    }
    let bidang_l = bidang.to_lowercase();
    if (bidang_l == "teknik" && teknik == "tidak")
        || (bidang_l == "non teknik" && teknik == "ya")
        || (bidang.is_empty() && teknik == "ya")
    {
        issues.push("mismatch_bidang_teknik".to_string());
    }
    issues
}

pub fn is_excluded_issues(issues: &[String], exclusions: &std::collections::HashSet<String>) -> bool {
    issues.iter().any(|i| exclusions.contains(i))
}

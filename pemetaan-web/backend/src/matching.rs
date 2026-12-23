use crate::models::{Employee, Program};
use std::collections::HashMap;

pub const RULE_LABELS: &[(&str, &str)] = &[
    ("statusPegawai", "Status"),
    ("eselon", "Eselon"),
    ("jenisJabatan", "Jenis Jabatan"),
    ("kategori", "Kategori"),
    ("bidangStudi", "Bidang Studi"),
    ("teknikPs", "Teknik PS"),
    ("kelompokJafung", "Kelompok Jafung"),
];

pub fn emp_field_value(emp: &Employee, key: &str) -> String {
    match key {
        "statusPegawai" => emp.status_pegawai.trim().to_uppercase(),
        "eselon" => {
            let v = emp.eselon.trim();
            if v.is_empty() { "(Kosong)".to_string() } else { v.to_string() }
        }
        "jenisJabatan" => emp.jenis_jabatan.trim().to_uppercase(),
        "kategori" => emp.kategori.trim().to_uppercase(),
        "bidangStudi" => {
            let v = emp.bidang_studi.trim();
            if v.is_empty() { "(Kosong)".to_string() } else { v.to_string() }
        }
        "teknikPs" => emp.teknik_ps.trim().to_lowercase(),
        "kelompokJafung" => emp.kelompok_jafung.trim().to_uppercase(),
        _ => String::new(),
    }
}

pub fn evaluate_match(emp: &Employee, rules: &HashMap<String, Vec<String>>) -> (bool, Vec<String>) {
    let mut reasons = Vec::new();
    for (key, _) in RULE_LABELS {
        let allowed = match rules.get(*key) {
            Some(v) if !v.is_empty() => v,
            _ => continue,
        };
        let val = emp_field_value(emp, key);
        let ok = allowed.iter().any(|a| {
            let a = a.trim();
            if *key == "teknikPs" {
                val == a.to_lowercase()
            } else if *key == "eselon" || *key == "bidangStudi" {
                val == a
            } else {
                val == a.to_uppercase()
            }
        });
        if !ok {
            return (false, vec![]);
        }
        reasons.push(format!("{}: {}", label(key), val));
    }
    if reasons.is_empty() {
        reasons.push("Semua Pegawai".to_string());
    }
    (true, reasons)
}

fn label(key: &str) -> &str {
    RULE_LABELS.iter().find(|(k, _)| *k == key).map(|(_, v)| *v).unwrap_or(key)
}

pub fn matched_programs<'a>(emp: &Employee, programs: &'a [Program]) -> Vec<(&'a Program, Vec<String>)> {
    let mut out = Vec::new();
    for p in programs {
        let (m, r) = evaluate_match(emp, &p.rules);
        if m {
            out.push((p, r));
        }
    }
    out
}

pub fn rule_chips(rules: &HashMap<String, Vec<String>>) -> Vec<String> {
    let mut chips = Vec::new();
    for (key, _) in RULE_LABELS {
        if let Some(arr) = rules.get(*key) {
            if !arr.is_empty() {
                if arr.len() <= 2 {
                    chips.push(format!("{}: {}", label(key), arr.join(" / ")));
                } else {
                    chips.push(format!("{}: {} nilai", label(key), arr.len()));
                }
            }
        }
    }
    if chips.is_empty() {
        chips.push("Semua Pegawai".to_string());
    }
    chips
}

# Proposal Implementasi — Aplikasi Pemetaan Pelatihan Pegawai (DJPS)

> Penggunaan pribadi, offline-first, web. Stack: **TypeScript (frontend React/Vite) + Rust (backend Axum) + SQLite (storage)**.

## Struktur Proyek

```
pemetaan-web/
├── backend/          # Rust Axum API server
│   ├── src/
│   │   ├── main.rs   # router + multipart import handler
│   │   ├── db.rs     # SQLite init & migrasi
│   │   ├── models.rs # struct data
│   │   ├── issues.rs # deteksi isu data
│   │   ├── matching.rs # evaluateMatch
│   │   └── commands.rs # handler Axum
│   └── Cargo.toml
├── frontend/         # React + Vite + TypeScript
│   ├── src/
│   │   ├── App.tsx  # 6 halaman
│   │   ├── App.css  # CSS prototype (design tokens + responsive)
│   │   ├── api.ts   # fetch helpers
│   │   └── index.css # reset minimal
│   └── package.json
└── (prototype HTML, PDF, xlsx sebagai referensi)
```

## Cara Menjalankan

1. Backend: `cd pemetaan-web/backend && cargo run` (http://127.0.0.1:3000)
2. Frontend: `cd pemetaan-web/frontend && npm run dev` (http://localhost:5173)

## Status Implementasi

- Fase 1 (Fondasi): ✅ selesai — impor Excel, list/get pegawai, DB
- Fase 2 (Katalog & Pemetaan): ✅ selesai — CRUD program, evaluateMatch, ekspor XLSX/CSV, catatan data
- Fase 3 (Dashboard & Catatan Data): ✅ selesai — Beranda, Catatan Data modal detail
- Fase 4 (Poles): ✅ selesai — loading spinner, pagination, active filter chips, responsivitas

## Catatan

Folder `pemetaan-pelatihan/` (versi desktop Tauri) telah dihapus karena digantikan oleh `pemetaan-web/`. File `scratch.txt` (hasil ekstraksi PDF sementara) juga dihapus.
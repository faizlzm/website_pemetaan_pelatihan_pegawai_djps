import { useState, useEffect, createContext, useContext } from "react";
import { apiGet, apiPost, apiDelete, API } from "./api";
import "./App.css";

type Employee = any;
type Program = any;

type AppState = {
  source: string;
  count: number;
  employees: Employee[];
  total: number;
  catalog: Program[];
  exclusions: Record<string, boolean>;
  refresh: () => Promise<void>;
  showToast: (msg: string, type?: string) => void;
};

const Ctx = createContext<AppState | null>(null);
export const useApp = () => useContext(Ctx)!;

const PAGES = [
  { id: "beranda", label: "Beranda" },
  { id: "pegawai-ke-pelatihan", label: "Pegawai ke Pelatihan" },
  { id: "pelatihan-ke-pegawai", label: "Pelatihan ke Pegawai" },
  { id: "katalog", label: "Katalog Pelatihan" },
  { id: "data-pegawai", label: "Data Pegawai" },
  { id: "catatan-data", label: "Catatan Data" },
];

async function downloadExport(path: string, body: any, filename: string) {
  const r = await fetch("http://127.0.0.1:3000/api" + path, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });
  if (!r.ok) { alert("Gagal ekspor: " + (await r.text())); return; }
  const blob = await r.blob();
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}

export default function App() {
  const [activePage, setActivePage] = useState("beranda");
  const [source, setSource] = useState("simulation|Data Simulasi");
  const [count, setCount] = useState(0);
  const [employees, setEmployees] = useState<Employee[]>([]);
  const [total, setTotal] = useState(0);
  const [catalog, setCatalog] = useState<Program[]>([]);
  const [exclusions, setExclusions] = useState<Record<string, boolean>>({});
  const [mobileOpen, setMobileOpen] = useState(false);
  const [loading, setLoading] = useState(false);
  const [toasts, setToasts] = useState<{ id: number; msg: string; type: string }[]>([]);
  const showToast = (msg: string, type: string = "info") => {
    const id = Date.now();
    setToasts((t) => [...t, { id, msg, type }]);
    setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), 4000);
  };
  useEffect(() => { const h = (e: any) => setActivePage(e.detail); window.addEventListener("goto", h); return () => window.removeEventListener("goto", h); }, []);

  async function refresh() {
    setLoading(true);
    try {
      const info = await apiGet<any>("/source");
      setSource(info[0] ?? info);
      setCount(info[1] ?? 0);
      const page = await apiGet<any>("/employees?page=1&page_size=10000");
      setEmployees(page.items ?? []);
      setTotal(page.total ?? 0);
      const cats = await apiGet<any>("/programs");
      setCatalog(cats ?? []);
      const excl = await apiGet<any>("/exclusions");
      const m: Record<string, boolean> = {};
      (excl ?? []).forEach((e: any) => { m[e[0]] = e[1]; });
      setExclusions(m);
    } catch (e) {
      console.error(e);
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => { refresh(); }, []);

  const state: AppState = { source, count, employees, total, catalog, exclusions, refresh, showToast };

  return (
    <Ctx.Provider value={state}>
      <div className="app-shell">
        <div id="sidebarBackdrop" className={`sidebar-backdrop ${mobileOpen ? "open" : ""}`} onClick={() => setMobileOpen(false)} />
        <aside id="sidebar" className={`sidebar ${mobileOpen ? "open" : ""}`}>
          <div className="sidebar-brand">
            <div className="pu-logo-wrap">
              <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 25000 25000" style={{ display: "block", width: "100%", height: "100%" }}>
                <rect x="-5.27" y="5.27" width="25000" height="25000" fill="#FCB717" />
                <path fill="#223468" d="M-5.27 16098.87l0 8906.4 1234.81 -1.27c0.3,-470.09 72.67,-878.56 151.02,-1358.94 536.59,-3422.02 4807.04,-5863.69 8703.93,-4208.85 1802.7,765.53 3139.71,2432.12 3420.41,4221.76 79.37,506.02 31.26,859.25 45.12,1347.3l11444.71 0 0 -8274.18 -1376.08 1.42c-69,644.09 -12.16,1000.67 -277.01,1995.14 -612.37,1605.96 -2146.54,2806.04 -4123.41,2974.36 -2884.37,245.59 -5150.72,-1734.96 -5313.67,-4063.29 -63.74,-910.75 -11.8,-3334.53 -11.8,-4409.27l0 -13224.18 -10114.13 0 1.74 1682.09c1458.18,58.7 2499.44,259.38 3617.57,786.31 4446.11,2095.28 5699.69,7125.95 2813.75,10676.01 -1313.62,1615.93 -3378.29,2740.22 -5723.48,2919.5 -860.9,65.82 -3463.28,29.69 -4493.48,29.69z" />
              </svg>
            </div>
            <div>
              <div className="brand-title">Pemetaan Pelatihan</div>
              <div className="brand-subtitle">Ditjen Prasarana Strategis</div>
            </div>
          </div>
          <nav className="sidebar-nav">
            <div className="nav-group">
              <div className="nav-group-label">Menu Utama</div>
              {PAGES.slice(0, 3).map((p) => (
                <button key={p.id} type="button" className={`nav-item ${activePage === p.id ? "active" : ""}`} onClick={() => { setActivePage(p.id); setMobileOpen(false); }}>
                  <span className="nav-item-left"><span>{p.label}</span></span>
                </button>
              ))}
            </div>
            <div className="nav-group">
              <div className="nav-group-label">Pengelolaan</div>
              {PAGES.slice(3).map((p) => (
                <button key={p.id} type="button" className={`nav-item ${activePage === p.id ? "active" : ""}`} onClick={() => { setActivePage(p.id); setMobileOpen(false); }}>
                  <span className="nav-item-left"><span>{p.label}</span></span>
                  {p.id === "katalog" && <span className="nav-badge">{catalog.length}</span>}
                </button>
              ))}
            </div>
          </nav>
          <div className="sidebar-footer">
            <div className="source-box">
              <div className="source-box-label">Sumber Data Aktif</div>
              <div className="source-box-name">{source.split("|")[1] ?? source}</div>
              <div className="source-box-meta">{count} baris termuat</div>
              <label className="btn-sidebar-upload" style={{ display: "block", textAlign: "center", cursor: "pointer" }}>
                Unggah Data Excel
                <input type="file" accept=".xlsx,.xls,.csv" style={{ display: "none" }} onChange={async (e) => {
                  const f = e.target.files?.[0];
                  if (!f) return;
                  const fd = new FormData(); fd.append("file", f);
                  await fetch(`${API}/import`, { method: "POST", body: fd });
                  e.target.value = "";
                  refresh();
                }} />
              </label>
              <button type="button" className="btn-sidebar-reset" onClick={async () => { if (confirm("Hapus data aktif? Data simulasi akan dikembalikan.")) { await apiPost("/reset"); refresh(); } }}>Hapus Data Aktif</button>
            </div>
            <div className="sidebar-caption">Kementerian Pekerjaan Umum RI</div>
          </div>
        </aside>
        <div className="main-area">
          <header className="topbar">
            <div className="topbar-left">
              <button type="button" className="btn-hamburger" onClick={() => setMobileOpen(true)}>
                <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="12" x2="21" y2="12"/><line x1="3" y1="18" x2="21" y2="18"/></svg>
              </button>
              <div style={{ minWidth: 0 }}>
                <h1 className="page-title">{{ beranda: "Beranda", "pegawai-ke-pelatihan": "Pegawai ke Pelatihan", "pelatihan-ke-pegawai": "Pelatihan ke Pegawai", katalog: "Katalog Pelatihan", "data-pegawai": "Data Pegawai", "catatan-data": "Catatan Data" }[activePage]}</h1>
                <p className="page-subtitle">Pemetaan Pelatihan Pegawai — Ditjen Prasarana Strategis</p>
              </div>
            </div>
            <div className="topbar-right">
              <span className="badge badge-gold">{count} baris</span>
            </div>
          </header>
          {loading && <div style={{ position: "fixed", inset: 0, background: "rgba(255,255,255,0.6)", display: "flex", alignItems: "center", justifyContent: "center", zIndex: 150 }}><div style={{ width: 36, height: 36, border: "4px solid var(--border)", borderTopColor: "var(--pu-navy)", borderRadius: "50%", animation: "spin 0.8s linear infinite" }} /></div>}\n          <main className="content-wrapper">
            {activePage === "beranda" && <Beranda />}
            {activePage === "pegawai-ke-pelatihan" && <PegawaiKePelatihan />}
            {activePage === "pelatihan-ke-pegawai" && <PelatihanKePegawai />}
            {activePage === "katalog" && <Katalog />}
            {activePage === "data-pegawai" && <DataPegawai />}
            {activePage === "catatan-data" && <CatatanData />}
          </main>
        </div>
      </div>
          <div style={{ position: "fixed", bottom: 20, right: 20, zIndex: 300, display: "flex", flexDirection: "column", gap: 8, maxWidth: 360 }}>
        {toasts.map((t) => (
          <div key={t.id} role="alert" aria-live="polite" style={{ padding: "10px 14px", borderRadius: 6, background: t.type === "error" ? "#B91C1C" : t.type === "success" ? "#15803D" : t.type === "warning" ? "#9A6700" : "#131F40", color: "#fff", fontSize: 13, boxShadow: "0 8px 20px rgba(0,0,0,0.2)", display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
            <span>{t.msg}</span>
            <button onClick={() => setToasts((x) => x.filter((y) => y.id !== t.id))} style={{ background: "transparent", border: "none", color: "#fff", cursor: "pointer", fontSize: 16, lineHeight: 1 }}>&times;</button>
          </div>
        ))}
      </div>
</Ctx.Provider>
  );
}

// ---------- Beranda ----------
function Beranda() {
  const { employees, catalog, exclusions } = useApp();
  const [mode, setMode] = useState<"status" | "pemetaan">("status");
  const total = employees.length;
  const pns = employees.filter((e) => e.status_pegawai === "PNS").length;
  const pppk = total - pns;
  const flagged = employees.filter((e) => e.issues?.length > 0).length;

  const jenisJabs = ["JABATAN FUNGSIONAL", "JABATAN PELAKSANA", "JABATAN STRUKTURAL", "JABATAN PERBENDAHARAAN", "JABATAN LAINNYA"];

  const unitMap: Record<string, number> = {};
  employees.forEach((e) => { unitMap[e.unit_kerja] = (unitMap[e.unit_kerja] || 0) + 1; });
  const topUnits = Object.entries(unitMap).sort((a, b) => b[1] - a[1]).slice(0, 6);
  const maxUnit = topUnits[0]?.[1] || 1;

  return (
    <div>
      <div className="kpi-grid" style={{ marginBottom: 16 }}>
        <div className="kpi-card"><div className="kpi-label">Total Pegawai</div><div className="kpi-value">{total}</div><div className="kpi-meta">Dataset aktif</div></div>
        <div className="kpi-card"><div className="kpi-label">Pegawai dalam Pemetaan</div><div className="kpi-value green">{total - Object.keys(exclusions).filter((k) => exclusions[k]).length * 0 + total}</div><div className="kpi-meta">Aktif</div></div>
        <div className="kpi-card"><div className="kpi-label">Total Program Pelatihan</div><div className="kpi-value">{catalog.length}</div><div className="kpi-meta">Katalog</div></div>
        <div className="kpi-card"><div className="kpi-label">Data Perlu Ditinjau</div><div className="kpi-value" style={{ color: "#B91C1C" }}>{flagged}</div><div className="kpi-meta">Anomali</div></div>
      </div>

      <div className="beranda-3col">
        <div className="beranda-card">
          <div className="beranda-card-head"><h2 className="card-title">Status Pegawai &amp; Kategori JF</h2><p className="card-subtitle">Dua dimensi dipisah — masing-masing 100%</p></div>
          <div className="beranda-card-body">
            <div className="sec-head-row"><span className="sec-head-title">A. Status Pegawai</span><span className="sec-head-meta">Total: {total}</span></div>
            <div className="seg-bar">
              <div className="seg-part navy" style={{ width: `${total ? (pns / total) * 100 : 0}%` }}>{total && (pns / total) * 100 >= 18 ? `PNS ${((pns / total) * 100).toFixed(1)}%` : ""}</div>
              <div className="seg-part gold" style={{ width: `${total ? (pppk / total) * 100 : 0}%` }}>{total && (pppk / total) * 100 >= 18 ? `PPPK ${((pppk / total) * 100).toFixed(1)}%` : ""}</div>
            </div>
            <div className="legend-row"><span className="legend-item"><span className="legend-swatch navy" />PNS: {pns}</span><span className="legend-item gold-text"><span className="legend-swatch gold" />PPPK: {pppk}</span></div>
          </div>
          <div className="beranda-card-footer"><strong style={{ color: "var(--pu-navy)" }}>Total: {total} pegawai</strong><span>2 dimensi proporsi</span></div>
        </div>

        <div className="beranda-card">
          <div className="beranda-card-head"><h2 className="card-title">Proporsi Jenis Jabatan</h2><p className="card-subtitle">Skala proporsional terhadap total pegawai</p></div>
          <div className="beranda-card-body">
            <div className="mode-toolbar">
              <div className="legend-row" style={{ margin: 0, gap: 10 }}>
                <span className="legend-item"><span className="legend-swatch navy" />{mode === "pemetaan" ? "Terpetakan" : "PNS"}</span>
                <span className="legend-item"><span className={`legend-swatch ${mode === "pemetaan" ? "slate" : "gold"}`} />{mode === "pemetaan" ? "Belum" : "PPPK"}</span>
              </div>
              <div className="pill-toggle">
                <button type="button" className={mode !== "pemetaan" ? "active" : ""} onClick={() => setMode("status")}>PNS / PPPK</button>
                <button type="button" className={mode === "pemetaan" ? "active" : ""} onClick={() => setMode("pemetaan")}>Pemetaan</button>
              </div>
            </div>
            <div className="axis-chart-wrap">
              <div className="axis-gridlines">
                <span className="axis-gridline" style={{ left: "25%" }} />
                <span className="axis-gridline" style={{ left: "50%" }} />
                <span className="axis-gridline" style={{ left: "75%" }} />
                <span className="axis-gridline" style={{ left: "100%" }} />
              </div>
              <div className="axis-rows">
                {jenisJabs.map((j) => {
                  const subset = employees.filter((e) => e.jenis_jabatan === j);
                  const pnsC = subset.filter((e) => e.status_pegawai === "PNS").length;
                  const pppkC = subset.length - pnsC;
                  const seg1 = mode === "pemetaan" ? subset.length : pnsC;
                  const seg2 = mode === "pemetaan" ? 0 : pppkC;
                  const w1 = total ? (seg1 / total) * 100 : 0;
                  const w2 = total ? (seg2 / total) * 100 : 0;
                  return (
                    <div key={j} className="axis-row-btn" style={{ cursor: "default" }}>
                      <div className="axis-row-top"><span className="axis-row-label">{j.replace("JABATAN ", "")}</span><span className="axis-row-val">{subset.length}</span></div>
                      <div className="axis-track h13">
                        {seg1 > 0 && <div className="axis-seg navy" style={{ width: `${w1}%`, minWidth: 2 }} />}
                        {seg2 > 0 && <div className={`axis-seg ${mode === "pemetaan" ? "slate" : "gold"}`} style={{ width: `${w2}%`, minWidth: 2 }} />}
                      </div>
                      <div className="axis-row-caption">{mode === "pemetaan" ? `Total ${subset.length}` : (pppkC === 0 ? `Seluruhnya PNS (${pnsC})` : `PNS ${pnsC} · PPPK ${pppkC}`)}</div>
                    </div>
                  );
                })}
              </div>
              <div className="axis-baseline">
                <span className="axis-tick">0%</span><span className="axis-tick">25%</span><span className="axis-tick">50%</span><span className="axis-tick">75%</span><span className="axis-tick">100%</span>
              </div>
            </div>
          </div>
          <div className="beranda-card-footer"><span>5 jenis jabatan</span><span>Klik baris untuk filter</span></div>
        </div>

        <div className="beranda-card">
          <div className="beranda-card-head"><h2 className="card-title">Katalog 4 Kategori Pelatihan</h2><p className="card-subtitle">Status pengisian program &amp; aksi cepat</p></div>
          <div className="beranda-card-body">
            <div className="tile-stack">
              {["Manajemen Umum", "Manajemen Konstruksi", "Kepemimpinan", "Fungsional"].map((kat) => {
                const progs = catalog.filter((p: any) => p.kategori === kat);
                return (
                  <div key={kat} className={`cat-tile ${progs.length ? "active" : "empty"}`}>
                    <div><div className="cat-tile-title">{kat}</div><div className="cat-tile-sub">{progs.length} program</div></div>
                    <div className="cat-tile-right">
                      <span className="badge badge-navy">{progs.length}</span>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
          <div className="beranda-card-footer"><strong style={{ color: "var(--pu-navy)" }}>Total: {catalog.length} program aktif</strong></div>
        </div>
      </div>

      <div className="card" style={{ marginBottom: 16, marginTop: 16 }}>
        <div className="card-header"><h2 className="card-title">Top Unit Kerja</h2></div>
        <div className="card-body">
          {topUnits.map(([k, v]) => (
            <div key={k} className="top5-row">
              <div className="top5-top"><span className="top5-label" title={k}>{k}</span><span className="top5-val">{v} ({total ? ((v / total) * 100).toFixed(1) : 0}%)</span></div>
              <div className="top5-track"><div className="top5-fill" style={{ width: `${(v / maxUnit) * 100}%` }} /></div>
            </div>
          ))}
        </div>
      </div>

      <div className="shortcut-grid">
        <div className="shortcut-card">
          <div style={{ minWidth: 0 }}><div className="card-title" style={{ color: "var(--pu-navy)" }}>Pegawai ke Pelatihan</div><div className="card-subtitle" style={{ marginTop: 3 }}>Telusuri program pelatihan yang sesuai untuk tiap pegawai.</div></div>
          <button type="button" className="btn btn-primary btn-sm" onClick={() => window.dispatchEvent(new CustomEvent("goto", { detail: "pegawai-ke-pelatihan" }))}>Buka Pegawai ke Pelatihan</button>
        </div>
        <div className="shortcut-card">
          <div style={{ minWidth: 0 }}><div className="card-title" style={{ color: "var(--pu-navy)" }}>Pelatihan ke Pegawai</div><div className="card-subtitle" style={{ marginTop: 3 }}>Jaring kandidat peserta per program dan ekspor ke XLSX atau CSV.</div></div>
          <button type="button" className="btn btn-primary btn-sm" onClick={() => window.dispatchEvent(new CustomEvent("goto", { detail: "pelatihan-ke-pegawai" }))}>Buka Pelatihan ke Pegawai</button>
        </div>
      </div>
    </div>
  );
}

function PegawaiKePelatihan() {
  const { employees, catalog } = useApp();
  const [q, setQ] = useState("");
  const [selectedNip, setSelectedNip] = useState("");
  const filtered = employees.filter((e) => !q || (e.nama_lengkap + " " + e.nip).toLowerCase().includes(q.toLowerCase()));
  const emp = filtered.find((e) => e.nip === selectedNip) ?? filtered[0];
  useEffect(() => { if (!selectedNip && filtered.length) setSelectedNip(filtered[0].nip); }, [filtered.length]);

  return (
    <div className="split-layout">
      <div className="card emp-list-panel">
        <div className="card-header"><h2 className="card-title">Daftar Pegawai</h2><span className="badge">{filtered.length}</span></div>
        <div style={{ padding: 8 }}><input className="form-control" placeholder="Cari nama/NIP" value={q} onChange={(e) => setQ(e.target.value)} /></div>
        <div className="emp-list-scroll">
          {filtered.slice(0, 100).map((e) => (
            <div key={e.nip} className={`emp-item ${emp?.nip === e.nip ? "selected" : ""}`} onClick={() => setSelectedNip(e.nip)}>
              <div className="emp-item-title"><span>{e.nama_lengkap}</span></div>
              <div className="emp-item-sub">{e.nip} · {e.status_pegawai}</div>
            </div>
          ))}
        </div>
      </div>
      <div>
        {emp && (
          <div className="card">
            <div className="card-header"><h2 className="card-title">{emp.nama_lengkap}</h2><p className="card-subtitle">{emp.nip} · {emp.status_pegawai}</p></div>
            <div className="card-body">
              <div className="detail-meta-grid">
                <div><div className="profile-label">Jabatan</div><div className="profile-value">{emp.nama_jabatan || "—"}</div></div>
                <div><div className="profile-label">Unit Kerja</div><div className="profile-value">{emp.unit_kerja || "—"}</div></div>
                <div><div className="profile-label">Provinsi</div><div className="profile-value">{emp.provinsi || "—"}</div></div>
                <div><div className="profile-label">Jenis Jabatan</div><div className="profile-value">{emp.jenis_jabatan || "—"}</div></div>
                <div><div className="profile-label">Kategori JF</div><div className="profile-value">{emp.kategori || "—"}</div></div>
                <div><div className="profile-label">Kelompok Jafung</div><div className="profile-value">{emp.kelompok_jafung || "—"}</div></div>
              </div>
              {emp.issues?.length > 0 && <div className="issue-alert-box"><strong>Catatan:</strong> {emp.issues.join("; ")}</div>}
              <div style={{ marginTop: 16, fontWeight: 700, color: "var(--pu-navy)" }}>Program Pelatihan yang Sesuai ({catalog.length})</div>
              {catalog.map((p) => (
                <div key={p.id} className="program-item" style={{ marginBottom: 8, padding: "11px 14px" }}>
                  <div><div style={{ fontSize: "13.5px", fontWeight: 700, color: "var(--pu-navy)" }}>{p.nama}</div>
                    <div style={{ display: "flex", flexWrap: "wrap", gap: 6, marginTop: 5 }}>
                      <span className="badge badge-navy">{p.kategori}</span>
                      {p.metode && <span className="badge">{p.metode}</span>}
                      {p.jp && <span className="badge">{p.jp} JP</span>}
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

// ---------- Pelatihan ke Pegawai ----------
function PelatihanKePegawai() {
  const { employees, catalog } = useApp();
  const [programId, setProgramId] = useState("");
  const [unit, setUnit] = useState("");
  const [prov, setProv] = useState("");
  const prog = catalog.find((p) => p.id === programId) ?? catalog[0];
  useEffect(() => { if (!programId && catalog.length) setProgramId(catalog[0].id); }, [catalog.length]);
  const units = [...new Set(employees.map((e) => e.unit_kerja))].sort();
  const provs = [...new Set(employees.map((e) => e.provinsi))].sort();
  const candidates = prog ? employees.filter((e) => {
    if (unit && e.unit_kerja !== unit) return false;
    if (prov && e.provinsi !== prov) return false;
    return true;
  }) : [];
  const unitMap: Record<string, number> = {};
  const provMap: Record<string, number> = {};
  candidates.forEach((c) => { unitMap[c.unit_kerja] = (unitMap[c.unit_kerja] || 0) + 1; provMap[c.provinsi] = (provMap[c.provinsi] || 0) + 1; });
  const topUnits = Object.entries(unitMap).sort((a, b) => b[1] - a[1]).slice(0, 5);
  const topProvs = Object.entries(provMap).sort((a, b) => b[1] - a[1]).slice(0, 5);
  return (
    <div>
      <div className="card" style={{ marginBottom: 16 }}>
        <div className="filter-card-body">
          <div className="a2-filter-grid">
            <div>
              <label className="form-label">Program Pelatihan</label>
              <select className="form-control" value={programId} onChange={(e) => setProgramId(e.target.value)}>
                {catalog.map((p) => <option key={p.id} value={p.id}>{p.nama}</option>)}
              </select>
            </div>
            <div>
              <label className="form-label">Unit Kerja</label>
              <select className="form-control" value={unit} onChange={(e) => setUnit(e.target.value)}><option value="">Semua</option>{units.map((u) => <option key={u} value={u}>{u}</option>)}</select>
            </div>
            <div>
              <label className="form-label">Provinsi</label>
              <select className="form-control" value={prov} onChange={(e) => setProv(e.target.value)}><option value="">Semua</option>{provs.map((p) => <option key={p} value={p}>{p}</option>)}</select>
            </div>
            <button className="btn btn-primary btn-h38" onClick={async () => { await downloadExport("/export/xlsx", { rows_nip: candidates.map((c) => c.nip), sheet_name: prog?.nama ?? "kandidat" }, "kandidat.xlsx"); }}>Ekspor XLSX</button>
            <button className="btn btn-h38" onClick={async () => { await downloadExport("/export/csv", { rows_nip: candidates.map((c) => c.nip), sheet_name: prog?.nama ?? "kandidat" }, "kandidat.csv"); }}>Ekspor CSV</button>
          </div>
        </div>
      </div>
      {!catalog.length ? (
        <div className="card"><div className="card-body"><div className="empty-state"><div className="empty-state-title">Katalog pelatihan masih kosong.</div></div></div></div>
      ) : (
        <>
          <div className="kpi-grid">
            <div className="kpi-card"><div className="kpi-label">Kandidat Terjaring</div><div className="kpi-value green">{candidates.length}</div></div>
            <div className="kpi-card"><div className="kpi-label">Persentase</div><div className="kpi-value">{employees.length ? ((candidates.length / employees.length) * 100).toFixed(1) : 0}%</div></div>
            <div className="kpi-card"><div className="kpi-label">Unit Tercakup</div><div className="kpi-value">{Object.keys(unitMap).length}</div></div>
            <div className="kpi-card"><div className="kpi-label">Provinsi Tercakup</div><div className="kpi-value">{Object.keys(provMap).length}</div></div>
          </div>
          <div className="grid-2" style={{ marginBottom: 16 }}>
            <div className="card"><div className="card-header"><h2 className="card-title">Top 5 Unit Kerja</h2></div><div className="card-body">{topUnits.map(([k, v]) => <div key={k} className="top5-row"><div className="top5-top"><span className="top5-label">{k}</span><span className="top5-val">{v}</span></div><div className="top5-track"><div className="top5-fill" style={{ width: `${candidates.length ? (v / candidates.length) * 100 : 0}%` }} /></div></div>)}</div></div>
            <div className="card"><div className="card-header"><h2 className="card-title">Top 5 Provinsi</h2></div><div className="card-body">{topProvs.map(([k, v]) => <div key={k} className="top5-row"><div className="top5-top"><span className="top5-label">{k}</span><span className="top5-val">{v}</span></div><div className="top5-track"><div className="top5-fill" style={{ width: `${candidates.length ? (v / candidates.length) * 100 : 0}%` }} /></div></div>)}</div></div>
          </div>
          <div className="card">
            <div className="card-header"><h2 className="card-title">Daftar Kandidat Peserta</h2></div>
            <div className="table-wrap">
              <table className="data-table">
                <thead><tr><th className="num">No</th><th>Nama Lengkap</th><th>NIP</th><th>Status</th><th>Gol.</th><th>Unit Kerja</th><th>Provinsi</th></tr></thead>
                <tbody>
                  {candidates.slice(0, 50).map((c, i) => (
                    <tr key={c.nip}><td className="num">{i + 1}</td><td style={{ fontWeight: 600, color: "var(--pu-navy)" }}>{c.nama_lengkap}</td><td className="mono">{c.nip}</td><td>{c.status_pegawai}</td><td>{c.golongan}</td><td>{c.unit_kerja}</td><td>{c.provinsi}</td></tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        </>
      )}
    </div>
  );
}

// ---------- Katalog ----------
function Katalog() {
  const { catalog, refresh } = useApp();
  const [filterKat, setFilterKat] = useState("");
  const [showModal, setShowModal] = useState(false);
  const [editing, setEditing] = useState<any>(null);
  const [defaultKat, setDefaultKat] = useState("Manajemen Umum");
  const items = filterKat ? catalog.filter((p) => p.kategori === filterKat) : catalog;
  async function saveProgram(payload: any) {
    await apiPost("/programs", payload);
    await refresh();
    setShowModal(false);
  }
  async function deleteProgram(id: string) {
    if (!confirm("Hapus program?")) return;
    await apiDelete(`/programs/${id}`);
    await refresh();
  }
  return (
    <div>
      <div className="card" style={{ marginBottom: 14 }}>
        <div className="card-body" style={{ display: "flex", flexWrap: "wrap", alignItems: "center", justifyContent: "space-between", gap: 12 }}>
          <div className="pill-row">
            <button className={`pill-btn ${filterKat === "" ? "active" : ""}`} onClick={() => setFilterKat("")}>Semua ({catalog.length})</button>
            {["Manajemen Umum", "Manajemen Konstruksi", "Kepemimpinan", "Fungsional"].map((k) => (
              <button key={k} className={`pill-btn ${filterKat === k ? "active" : ""}`} onClick={() => setFilterKat(k)}>{k} ({catalog.filter((p) => p.kategori === k).length})</button>
            ))}
          </div>
          <button className="btn btn-primary btn-sm" onClick={() => { setEditing(null); setDefaultKat(filterKat || "Manajemen Umum"); setShowModal(true); }}>+ Tambah Program</button>
        </div>
      </div>
      {items.length === 0 ? (
        <div className="card"><div className="card-body"><div className="empty-state"><div className="empty-state-title">Belum ada program pelatihan.</div></div></div></div>
      ) : (
        items.map((p) => (
          <div key={p.id} className="program-item">
            <div style={{ flex: "1 1 320px", minWidth: 0 }}>
              <div style={{ fontSize: 14, fontWeight: 700, color: "var(--pu-navy)" }}>{p.nama}</div>
              <div style={{ display: "flex", flexWrap: "wrap", gap: 6, marginTop: 5 }}>
                <span className="badge badge-navy">{p.kategori}</span>
                {p.metode && <span className="badge">{p.metode}</span>}
                {p.jp && <span className="badge">{p.jp} JP</span>}
              </div>
            </div>
            <div style={{ display: "flex", flexWrap: "wrap", gap: 6 }}>
              <button className="btn btn-sm" onClick={() => { setEditing(p); setShowModal(true); }}>Ubah</button>
              <button className="btn btn-sm btn-danger-outline" onClick={() => deleteProgram(p.id)}>Hapus</button>
            </div>
          </div>
        ))
      )}
      {showModal && <ProgramModal defaultKat={defaultKat} existing={editing} onClose={() => setShowModal(false)} onSave={saveProgram} />}
    </div>
  );
}

function ProgramModal({ defaultKat, existing, onClose, onSave }: any) {
  const [kategori, setKategori] = useState(existing?.kategori ?? defaultKat);
  const [nama, setNama] = useState(existing?.nama ?? "");
  const [metode, setMetode] = useState(existing?.metode ?? "");
  const [jp, setJp] = useState(existing?.jp ?? "");
  const [catatan, setCatatan] = useState(existing?.catatan ?? "");
  const [rules, setRules] = useState<any>(existing?.rules ?? {});
  const [preview, setPreview] = useState<number | null>(null);
  const [loadingPreview, setLoadingPreview] = useState(false);
  const [uniqueVals, setUniqueVals] = useState<Record<string, string[]>>({});

  const dims: { key: string; label: string; col: string }[] = [
    { key: "statusPegawai", label: "Status Pegawai", col: "STATUS PEGAWAI" },
    { key: "eselon", label: "Eselon", col: "ESELON" },
    { key: "jenisJabatan", label: "Jenis Jabatan", col: "JENIS JABATAN" },
    { key: "kategori", label: "Kategori", col: "KATEGORI" },
    { key: "bidangStudi", label: "Bidang Studi", col: "BIDANG STUDI" },
    { key: "teknikPs", label: "Teknik PS", col: "TEKNIK PS" },
    { key: "kelompokJafung", label: "Kelompok Jafung", col: "KELOMPOK JAFUNG" },
  ];

  useEffect(() => {
    dims.forEach((d) => {
      fetch("http://127.0.0.1:3000/api/unique/" + encodeURIComponent(d.col))
        .then((r) => r.json())
        .then((vals) => setUniqueVals((prev) => ({ ...prev, [d.key]: vals })))
        .catch(() => {});
    });
  }, []);

  useEffect(() => {
    const t = setTimeout(() => {
      setLoadingPreview(true);
      fetch("http://127.0.0.1:3000/api/preview", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ rules }) })
        .then((r) => r.json())
        .then((d) => setPreview(typeof d === "number" ? d : null))
        .catch(() => setPreview(null))
        .finally(() => setLoadingPreview(false));
    }, 400);
    return () => clearTimeout(t);
  }, [rules]);

  const toggleRule = (key: string, val: string) => {
    setRules((prev: any) => {
      const arr = prev[key] || [];
      const next = arr.includes(val) ? arr.filter((v: string) => v !== val) : [...arr, val];
      const nr = { ...prev };
      if (next.length === 0) delete nr[key]; else nr[key] = next;
      return nr;
    });
  };

  const clearDim = (key: string) => {
    setRules((prev: any) => { const nr = { ...prev }; delete nr[key]; return nr; });
  };

  return (
    <div className="modal-backdrop open" onClick={onClose}>
      <div className="modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header"><h2 className="modal-title">{existing ? "Ubah" : "Tambah"} Program Pelatihan</h2><button className="btn btn-sm" onClick={onClose}>Tutup</button></div>
        <div className="modal-body">
          <div className="rule-grid" style={{ marginBottom: 12 }}>
            <div><label className="form-label">Kategori *</label><select className="form-control" value={kategori} onChange={(e) => setKategori(e.target.value)}>{["Manajemen Umum", "Manajemen Konstruksi", "Kepemimpinan", "Fungsional"].map((k) => <option key={k} value={k}>{k}</option>)}</select></div>
            <div><label className="form-label">Metode</label><select className="form-control" value={metode} onChange={(e) => setMetode(e.target.value)}><option value="">—</option><option>Distance Learning</option><option>eLearning</option><option>Blended Learning</option><option>Klasikal</option></select></div>
            <div style={{ gridColumn: "1 / -1" }}><label className="form-label">Nama Program *</label><input className="form-control" value={nama} onChange={(e) => setNama(e.target.value)} /></div>
            <div><label className="form-label">Jumlah JP</label><input type="number" className="form-control" value={jp} onChange={(e) => setJp(e.target.value)} /></div>
            <div><label className="form-label">Catatan</label><input className="form-control" value={catatan} onChange={(e) => setCatatan(e.target.value)} /></div>
          </div>
          <div style={{ border: "1px solid var(--border)", borderRadius: 6, padding: 12, background: "var(--bg-subtle)" }}>
            <div style={{ fontWeight: 700, color: "var(--pu-navy)", marginBottom: 8, fontSize: 12 }}>Aturan Kriteria Pencocokan (kosong = semua pegawai)</div>
            <div style={{ fontSize: 11, color: "var(--text-muted)", marginBottom: 10 }}>Seluruh dimensi yang diisi harus terpenuhi (AND); salah satu nilai dalam dimensi sudah cukup (OR).</div>
            {dims.map((d) => {
              const vals = uniqueVals[d.key] || [];
              const selected = rules[d.key] || [];
              return (
                <div key={d.key} style={{ marginBottom: 10, paddingBottom: 8, borderBottom: "1px dashed var(--border-soft)" }}>
                  <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 4 }}>
                    <span style={{ fontSize: 11, fontWeight: 700, color: "var(--pu-navy)", textTransform: "uppercase" }}>{d.label} ({selected.length})</span>
                    {selected.length > 0 && <button type="button" className="btn btn-sm" style={{ padding: "2px 6px", fontSize: 10 }} onClick={() => clearDim(d.key)}>Hapus</button>}
                  </div>
                  <div style={{ display: "flex", flexWrap: "wrap", gap: 6, maxHeight: 80, overflowY: "auto" }}>
                    {vals.length === 0 ? <span style={{ fontSize: 11, color: "var(--text-muted)" }}>memuat...</span> :
                      vals.map((v) => (
                        <label key={v} style={{ display: "inline-flex", alignItems: "center", gap: 4, fontSize: 12 }}>
                          <input type="checkbox" checked={selected.includes(v)} onChange={() => toggleRule(d.key, v)} />
                          {v || "(Kosong)"}
                        </label>
                      ))}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
        <div className="modal-footer">
          <span className="badge badge-navy-soft">{loadingPreview ? "Menghitung..." : `Menjaring ${preview ?? "..."} pegawai`}</span>
          <div style={{ display: "flex", gap: 8 }}>
            <button className="btn" onClick={onClose}>Batal</button>
            <button className="btn btn-primary" onClick={() => onSave({ id: existing?.id, kategori, nama, metode: metode || null, jp: jp ? parseInt(jp) : null, catatan: catatan || null, rules })}>Simpan</button>
          </div>
        </div>
      </div>
    </div>
  );
}

function DataPegawai() {
  const { employees } = useApp();
  const [q, setQ] = useState("");
  const [unit, setUnit] = useState("");
  const [prov, setProv] = useState("");
  const [status, setStatus] = useState("");
  const [jenisJab, setJenisJab] = useState("");
  const [kategori, setKategori] = useState("");
  const [jafung, setJafung] = useState("");
  const [bidang, setBidang] = useState("");
  const [teknik, setTeknik] = useState("");
  const [eselon, setEselon] = useState("");
  const [page, setPage] = useState(1);
  const pageSize = 25;
  const units = [...new Set(employees.map((e) => e.unit_kerja))].sort();
  const provs = [...new Set(employees.map((e) => e.provinsi))].sort();
  const statuses = [...new Set(employees.map((e) => e.status_pegawai))].sort();
  const jenisJabs = [...new Set(employees.map((e) => e.jenis_jabatan))].sort();
  const kategoris = [...new Set(employees.map((e) => e.kategori))].sort();
  const jafungs = [...new Set(employees.map((e) => e.kelompok_jafung).filter(Boolean))].sort();
  const bidangs = [...new Set(employees.map((e) => e.bidang_studi).filter(Boolean))].sort();
  const tekniks = [...new Set(employees.map((e) => e.teknik_ps).filter(Boolean))].sort();
  const eselons = [...new Set(employees.map((e) => e.eselon).filter(Boolean))].sort();

  useEffect(() => { setPage(1); }, [q, unit, prov, status, jenisJab, kategori, jafung, bidang, teknik, eselon]);
  const filtered = employees.filter((e) => {
    if (q && !(e.nama_lengkap + " " + e.nip).toLowerCase().includes(q.toLowerCase())) return false;
    if (unit && e.unit_kerja !== unit) return false;
    if (prov && e.provinsi !== prov) return false;
    if (status && e.status_pegawai !== status) return false;
    if (jenisJab && e.jenis_jabatan !== jenisJab) return false;
    if (kategori && e.kategori !== kategori) return false;
    if (jafung && e.kelompok_jafung !== jafung) return false;
    if (bidang && e.bidang_studi !== bidang) return false;
    if (teknik && e.teknik_ps !== teknik) return false;
    if (eselon && e.eselon !== eselon) return false;
    return true;
  });
  return (
    <div>
      <div className="card" style={{ marginBottom: 16 }}>
        <div className="filter-card-body">
          <div className="filter-row-1">
            <div><label className="form-label">Cari Nama / NIP</label><input className="form-control" value={q} onChange={(e) => setQ(e.target.value)} /></div>
            <div><label className="form-label">Unit Kerja</label><select className="form-control" value={unit} onChange={(e) => setUnit(e.target.value)}><option value="">Semua</option>{units.map((u) => <option key={u} value={u}>{u}</option>)}</select></div>
            <div><label className="form-label">Provinsi</label><select className="form-control" value={prov} onChange={(e) => setProv(e.target.value)}><option value="">Semua</option>{provs.map((p) => <option key={p} value={p}>{p}</option>)}</select></div>
            <div><button className="btn btn-h38" onClick={() => { setQ(""); setUnit(""); setProv(""); setStatus(""); setJenisJab(""); setKategori(""); setJafung(""); setBidang(""); setTeknik(""); setEselon(""); setPage(1); }}>Reset</button></div>
          </div>
          <div className="filter-row-2">
            <div><label className="form-label">Status Pegawai</label><select className="form-control" value={status} onChange={(e) => setStatus(e.target.value)}><option value="">Semua</option>{statuses.map((s) => <option key={s} value={s}>{s}</option>)}</select></div>
            <div><label className="form-label">Jenis Jabatan</label><select className="form-control" value={jenisJab} onChange={(e) => setJenisJab(e.target.value)}><option value="">Semua</option>{jenisJabs.map((s) => <option key={s} value={s}>{s}</option>)}</select></div>
            <div><label className="form-label">Kategori JF</label><select className="form-control" value={kategori} onChange={(e) => setKategori(e.target.value)}><option value="">Semua</option>{kategoris.map((s) => <option key={s} value={s}>{s}</option>)}</select></div>
            <div><label className="form-label">Kelompok Jafung</label><select className="form-control" value={jafung} onChange={(e) => setJafung(e.target.value)}><option value="">Semua</option>{jafungs.map((s) => <option key={s} value={s}>{s}</option>)}</select></div>
          </div>
          <div className="filter-row-2">
            <div><label className="form-label">Bidang Studi</label><select className="form-control" value={bidang} onChange={(e) => setBidang(e.target.value)}><option value="">Semua</option>{bidangs.map((s) => <option key={s} value={s}>{s}</option>)}</select></div>
            <div><label className="form-label">Teknik PS</label><select className="form-control" value={teknik} onChange={(e) => setTeknik(e.target.value)}><option value="">Semua</option>{tekniks.map((s) => <option key={s} value={s}>{s}</option>)}</select></div>
            <div><label className="form-label">Eselon</label><select className="form-control" value={eselon} onChange={(e) => setEselon(e.target.value)}><option value="">Semua</option>{eselons.map((s) => <option key={s} value={s}>{s}</option>)}</select></div>
          </div>
        </div>
      </div>
      <div id="dpActiveChips" className="active-chips-bar open">
        {[
          q && { k: "Cari", v: q, clear: () => { setQ(""); setPage(1); } },
          unit && { k: "Unit", v: unit, clear: () => { setUnit(""); setPage(1); } },
          prov && { k: "Provinsi", v: prov, clear: () => { setProv(""); setPage(1); } },
          status && { k: "Status", v: status, clear: () => { setStatus(""); setPage(1); } },
          jenisJab && { k: "Jenis Jabatan", v: jenisJab, clear: () => { setJenisJab(""); setPage(1); } },
          kategori && { k: "Kategori", v: kategori, clear: () => { setKategori(""); setPage(1); } },
          jafung && { k: "Kelompok Jafung", v: jafung, clear: () => { setJafung(""); setPage(1); } },
          bidang && { k: "Bidang Studi", v: bidang, clear: () => { setBidang(""); setPage(1); } },
          teknik && { k: "Teknik PS", v: teknik, clear: () => { setTeknik(""); setPage(1); } },
          eselon && { k: "Eselon", v: eselon, clear: () => { setEselon(""); setPage(1); } },
        ].filter(Boolean).map((c: any) => (
          <span key={c.k} className="chip-removable">{c.k}: {c.v} <button type="button" onClick={c.clear}>&times;</button></span>
        ))}
      </div>
      <div className="card">
        <div className="card-header">
          <div><h2 className="card-title">Tabel Data Pegawai</h2><p className="card-subtitle">{filtered.length} pegawai ditampilkan</p></div>
          <div style={{ display: "flex", gap: 8 }}>
            <button className="btn btn-primary btn-sm" onClick={async () => { await downloadExport("/export/xlsx", { rows_nip: filtered.map((e) => e.nip), sheet_name: "data_pegawai" }, "data_pegawai.xlsx"); }}>Ekspor XLSX</button>
            <button className="btn btn-sm" onClick={async () => { await downloadExport("/export/csv", { rows_nip: filtered.map((e) => e.nip), sheet_name: "data_pegawai" }, "data_pegawai.csv"); }}>Ekspor CSV</button>
          </div>
        </div>
        <div className="table-wrap">
          <table className="data-table">
            <thead><tr><th className="num">No</th><th>Nama Lengkap</th><th>NIP</th><th>Status</th><th>Golongan</th><th>Jenis Jabatan</th><th>Kategori</th><th>Unit Kerja</th><th>Provinsi</th></tr></thead>
            <tbody>
              {filtered.slice((page-1)*pageSize, page*pageSize).map((e, i) => (
                <tr key={e.nip}><td className="num">{(page-1)*pageSize + i + 1}</td><td style={{ fontWeight: 600, color: "var(--pu-navy)" }}>{e.nama_lengkap}</td><td className="mono">{e.nip}</td><td>{e.status_pegawai}</td><td>{e.golongan}</td><td>{e.jenis_jabatan}</td><td>{e.kategori}</td><td>{e.unit_kerja}</td><td>{e.provinsi}</td></tr>
              ))}
            </tbody>
          </table>
        </div>
        <div className="pagination">
          <span>Menampilkan {(page-1)*pageSize+1}–{Math.min(page*pageSize, filtered.length)} dari {filtered.length} pegawai</span>
          <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
            <button className="btn btn-sm" disabled={page <= 1} onClick={() => setPage(page-1)}>Sebelumnya</button>
            <span>{page} / {Math.max(1, Math.ceil(filtered.length/pageSize))}</span>
            <button className="btn btn-sm" disabled={page >= Math.ceil(filtered.length/pageSize)} onClick={() => setPage(page+1)}>Berikutnya</button>
          </div>
        </div>
      </div>
    </div>
  );
}

// ---------- Catatan Data ----------
function CatatanData() {
  const { employees, exclusions, refresh } = useApp();
  const [viewIssue, setViewIssue] = useState<string | null>(null);
  const issueDefs = [
    { id: "golongan_kosong", label: "Golongan / Deskripsi Golongan kosong", desc: "Kolom GOLONGAN kosong atau DESKRIPSI GOLONGAN kosong / bernilai '-'." },
    { id: "bidang_kosong", label: "Bidang Studi kosong", desc: "Kolom BIDANG STUDI belum terisi." },
    { id: "eselon_non_struktural", label: "Eselon tidak sesuai Jenis Jabatan", desc: "Kolom ESELON terisi pada pegawai selain JABATAN STRUKTURAL." },
    { id: "perumahan_non_pu", label: "Penata Kelola Perumahan di JF Bidang Non PU", desc: "Kelompok jafung Penata Kelola Perumahan tercatat pada KATEGORI JF BIDANG NON PU." },
    { id: "mismatch_bidang_teknik", label: "Ketidaksesuaian Bidang Studi vs Teknik PS", desc: "Kombinasi Teknik/tidak, Non Teknik/ya, atau Bidang Studi kosong/ya." },
  ];
  const flagged = employees.filter((e) => e.issues?.length > 0).length;
  const excluded = employees.filter((e) => e.issues?.some((i: string) => exclusions[i])).length;
  return (
    <div>
      <div className="card" style={{ marginBottom: 14 }}>
        <div className="card-body" style={{ display: "flex", flexWrap: "wrap", alignItems: "center", justifyContent: "space-between", gap: 12 }}>
          <div>
            <div style={{ fontSize: 14, fontWeight: 700, color: "var(--pu-navy)" }}>{flagged} baris unik ditandai · {excluded} baris dikecualikan sementara</div>
            <div style={{ fontSize: 12, color: "var(--text-muted)", marginTop: 2 }}>Mengubah status pengecualian hanya memengaruhi tampilan dan perhitungan pemetaan sementara.</div>
          </div>
          <button className="btn btn-sm" onClick={async () => { await apiPost("/exclusions/reset"); refresh(); }}>Reset Semua Pengecualian</button>
        </div>
      </div>
      <div className="issue-grid">
        {issueDefs.map((def) => {
          const rows = employees.filter((e) => e.issues?.includes(def.id));
          const excl = !!exclusions[def.id];
          return (
            <div key={def.id} className={`issue-card ${excl ? "excluded" : ""}`}>
              <div>
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start", gap: 10 }}>
                  <div style={{ fontSize: "13.5px", fontWeight: 700, color: "var(--pu-navy)" }}>{def.label}</div>
                  <span className={`badge ${rows.length ? "badge-gold" : ""}`}>{rows.length} baris</span>
                </div>
                <div style={{ fontSize: 12, color: "var(--text-muted)", marginTop: 4 }}>{def.desc}</div>
              </div>
              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", borderTop: "1px solid var(--border-soft)", paddingTop: 10, gap: 8, flexWrap: "wrap" }}>
                <label className="switch-wrap">
                  <input type="checkbox" className="switch-input" checked={excl} onChange={async (e) => { await apiPost("/exclusions/toggle", { issue_id: def.id, excluded: e.target.checked }); refresh(); }} />
                  <span className="switch-track" />
                  <span>{excl ? "Kecualikan Sementara" : "Sertakan dalam Pemetaan"}</span>
                </label>
              </div>
      {viewIssue && (
        <div className="modal-backdrop open" onClick={() => setViewIssue(null)}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header"><h2 className="modal-title">Baris Terdampak ({employees.filter((e) => e.issues?.includes(viewIssue)).length})</h2><button className="btn btn-sm" onClick={() => setViewIssue(null)}>Tutup</button></div>
            <div className="modal-body">
              <div className="table-wrap">
                <table className="data-table">
                  <thead><tr><th>NIP</th><th>Nama</th><th>Status</th><th>Golongan</th><th>Bidang Studi</th><th>Teknik PS</th></tr></thead>
                  <tbody>
                    {employees.filter((e) => e.issues?.includes(viewIssue)).slice(0, 100).map((r) => (
                      <tr key={r.nip}><td className="mono">{r.nip}</td><td>{r.nama_lengkap}</td><td>{r.status_pegawai}</td><td>{r.golongan}</td><td>{r.bidang_studi || "(Kosong)"}</td><td>{r.teknik_ps}</td></tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>
          </div>
        </div>
      )}
            </div>
          );
        })}
      </div>
    </div>
  );
}

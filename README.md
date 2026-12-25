# Flavour Logs PWA (v2.8.0)

Offline-first Progressive Web App (PWA) for managing dynamic liquor flavour concentrates (default 4 SKUs: `GR-635743`, `RI-369456`, `HO-819319`, `MA-329592` — fully customizable via Admin Control Center) across **โรงงานสุรากระทิงแดง** (Set A) and **โรงงานสุรากาญจนสิงขร** (Set B).

## Core Capabilities
- **Admin Dynamic Flavour Catalog (Add / Edit / Delete)**: Manage Flavour SKUs, short codes, PO memo labels, 8 theme-aware color badges, Set A/B rates, and standard Lot quantities in Admin Control Center — automatically propagates across formulas, Dashboard, Lot/PO intake, PO Memo dropdowns, Blending FEFO, Samples, and A4 PDF Reports (with automatic SKU rename migration).
- **Rust / WebAssembly Compute Core (`490B` embedded `.wasm`)**: Instant FEFO inventory deduction, bottleneck pair capacity across all active Flavours, decoupled Set B returned container pool (`emptySetBReady`) + Max Set A calculation, drums (`25 kg`), boxes (`20 sets/box`), and alcohol volume (`30,000 L/pair`).
- **Real-Time Multi-Device Firebase Cloud Sync & Visible Sync Status (v2.8)**: Live Firestore `onSnapshot` listeners propagate Staff mobile entries to Admin devices automatically; isolated per-document delta sync prevents one bad record from blocking others; visible Cloud Sync Status pills (Topbar, Sidebar, Profile, and per-row `Cloud แล้ว` / `กำลังซิงก์...` / `ซิงก์ไม่ผ่าน` / `เฉพาะเครื่อง`) with diagnostics & retry modal; Demo Mode stays local-only with 1-click return to live Cloud data.
- **Flexible Lot / PO Intake, Mat NO., Per-Flavour Delivery Date, Auto-EXP (+1 Year) & Staff/Admin Edit-Delete**: No Order No. or PO Order Date field; only **Lot No. (`*`)** and **Flow Path Stage (`*`)** are required; optional deferred PO No. (`+ ใส่ PO`); dynamic `+ เพิ่ม Flavour` rows (0–20 items) with per-Flavour **`Mat NO.`**, `Batch`, `kg`, **individual delivery date**, `MFG`, and **`EXP` auto-filled to `MFG + 1 year`** (with quick `+6ด.` / `+1ปี` buttons and full manual editing); instant one-click stage advancement; both `admin` and `staff` can edit and delete Lot/PO and Packaging Return records directly in tables and sync to Firestore.
- **Process Tracking Timeline Modal**: Split-panel courier-style vertical timeline in Liquid Glass system theme showing start-to-finish status progression (Stage 1 → 6), real timestamps (`statusHistory`), active stage highlight, per-Flavour `Mat NO.`, individual delivery dates, batch MFG/EXP details, QC sample progress, and quick PO/stage controls.
- **Responsive Mobile PO Memo (A4), Blue-Ink Signature & Dynamic Item Picker**: Mobile tab switcher (`แก้ไขข้อมูล` / `ตัวอย่าง A4`), smooth horizontal A4 scrolling plus fit-to-screen toggle, crisp blue ballpoint handwritten signature above `( นางสาวพัชรี นิปัทธหัตถพงศ์ )` (toggleable, embedded offline-safe PNG for print & PDF), and `+ เพิ่มรายการ` dropdown listing all Admin Flavours (auto-filling editable standard quantity) plus `อื่นๆ (กรอกรายการเอง)` for custom items/enzymes.
- **Unified Thai Table Date Format (`28 มิ.ย. 69`)**: Standardized `DD เดือนย่อ พ.ศ. 2 หลัก` formatting across every operational table, bottle label, timeline, and A4 PDF report with pixel-aligned `th.td-num`/`td.td-num` headers.
- **6-Stage Flow Path (`ผัง Flow Path`) PO-to-Delivery Pipeline**: Tracks every Lot from Draft → PO Issued → Mfg/Batch → 90-day Lead Time Transit → Delivery Trigger (persistent Bell Badge until user clears) → QC & FEFO Ready, plus standalone interactive Flow Path diagram (`archify-diagram.html`).
- **Dynamic Blending Flavour Picker & Two-Way Editable Scale Loss Tracking**: Remove unused Flavours or add any Admin-configured Flavour per blending round; formula quantities auto-fill in both `ปริมาณใช้จริง (kg)` and `คงเหลือจริงหลังปรุง (kg)` with real-time two-way user override, FEFO deduction, loss/variance (`±kg`, `±%`), per-Lot automatic A4 report summary, and interactive per-SKU round-history dashboard.
- **Retention Samples & Bottle Labels**: Per-Lot / per-batch sample logging (carrying each Flavour's own MFG/EXP) with printable 2-column 6-up A4 bottle labels and inline SVG barcodes.
- **RBAC Login, Admin Offline Backup & Firebase Spark Quota Monitor**: Role-gated access (`staff` vs `admin`) with Salted SHA-256 offline fallback + live Firebase Auth & bidirectional Firestore sync, secret-free JSON Backup/Import, and 8-card **Firebase Spark Plan** free-tier quota monitor.
- **Responsive Green/Blue iOS Liquid Glass UI**: Desktop glass shell + Mobile Home 4×2 shortcut grid, Profile view, and Radial Arc Press-Drag-Release `+` FAB speed-dial.
- **Activity Calendar & Full-Page A4 PDF Export**: Daily/Weekly/Monthly/Yearly filtered A4 reports via `html2pdf.js` and high-DPI `@media print`.

## Security & Deployment
- Zero secrets committed in Git (`.gitignore` blocks `firebase-config.js`, `.env*`, and service accounts).
- GitHub Actions (`.github/workflows/deploy.yml`) injects `FIREBASE_WEB_CONFIG_JSON` from GitHub Repository Secrets at build time.
- Strict `firestore.rules` (`rules_version = '2'`) supporting dynamic SKU catalog (`<= 30`), optional `poNo`/`orderDate`/`deliveryDate`/`items` (`0..20`), per-item `matNo`/`deliveryDate`/`mfgDate`/`expDate`, `samples.matNo`, `po_memos.showSignature`, `statusHistory`, and explicit default deny.

## Documentation
- [System Design v2.8](docs/SYSTEM_DESIGN.md)
- [User Manual v2.8 (Thai)](docs/USER_MANUAL.md)
- [Security & Deployment Guide](docs/SECURITY_AND_DEPLOY.md)
- [Rust Core](rust-core/README.md)

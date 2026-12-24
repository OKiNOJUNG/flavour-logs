# Flavour Logs PWA

Offline-first Progressive Web App (PWA) for managing 4 liquor flavour concentrates (`GR-635743`, `RI-369456`, `HO-819319`, `MA-329592`) across **โรงงานสุรากระทิงแดง** (Set A) and **โรงงานสุรากาญจนสิงขร** (Set B).

## Core Capabilities
- **Rust / WebAssembly Compute Core (`490B` embedded `.wasm`)**: Instant FEFO inventory deduction, bottleneck pair capacity, decoupled Set B returned container pool (`emptySetBReady`) + Max Set A calculation (`calc_max_set_a_after_b`), drums (`25 kg`), boxes (`20 sets/box`), and alcohol volume (`30,000 L/pair`).
- **6-Stage Flow Path (ผัง Flow Path) PO-to-Delivery Pipeline**: Tracks every Lot from Draft → PO/Order → Mfg/Batch → 90-day Lead Time Transit → Delivery Trigger (persistent Bell Badge until user clears) → QC & FEFO Ready, plus standalone interactive Flow Path diagram (`archify-diagram.html`).
- **Remaining-Weight Scale Loss Tracking & Interactive Loss Dashboard**: Enter post-blend remaining weight per Flavour to auto-compute actual usage, loss/variance (`±kg`, `±%` over/under formula), per-Lot automatic A4 report summary, and interactive per-SKU round-history dashboard.
- **Retention Samples & Bottle Labels**: Per-Lot sample logging with printable multi-size bottle labels (`90×55mm`, `105×68mm`, `145×92mm`) and inline SVG barcodes.
- **RBAC Login & Admin Live Formula Engine**: Role-gated access (`staff` vs `admin`) with Salted SHA-256 offline fallback + live Firebase Auth & bidirectional Firestore sync, live recipe/volume auto-apply, and 8-card **Firebase Spark Plan** daily/monthly free-tier quota monitor.
- **Responsive Green/Blue iOS Liquid Glass UI**: Desktop glass shell + Mobile Home 4×2 shortcut grid, Profile view, and Radial Arc Press-Drag-Release `+` FAB speed-dial.
- **Activity Calendar & Full-Page A4 PDF Export**: Daily/Weekly/Monthly/Yearly filtered A4 reports via `html2pdf.js` and high-DPI `@media print`.

## Security & Deployment
- Zero secrets committed in Git (`.gitignore` blocks `firebase-config.js`, `.env*`, and service accounts).
- GitHub Actions (`.github/workflows/deploy.yml`) injects `FIREBASE_WEB_CONFIG_JSON` from GitHub Repository Secrets at build time.
- Strict `firestore.rules` (`rules_version = '2'`) with role-based field-level protection and explicit default deny.

## Documentation
- [System Design v2.0](docs/SYSTEM_DESIGN.md)
- [User Manual v2.0 (Thai)](docs/USER_MANUAL.md)
- [Security & Deployment Guide](docs/SECURITY_AND_DEPLOY.md)
- [Rust Core](rust-core/README.md)

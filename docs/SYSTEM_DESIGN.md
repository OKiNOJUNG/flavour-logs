# เอกสารออกแบบระบบ (System Design Document) — Flavour Logs PWA

**เวอร์ชัน:** 2.8.0  
**ขอบเขตโรงงาน:** โรงงานสุรากระทิงแดง (ชุดใหญ่ A) และ โรงงานสุรากาญจนสิงขร (ชุดเล็ก B)  
**สถาปัตยกรรม:** Offline-first Progressive Web App (PWA) + Dynamic Flavour Catalog Engine + Rust/WebAssembly Compute Core (490B) + Firebase Cloud Auth & Firestore Bidirectional Sync + RBAC (`staff` / `admin`) + GitHub Pages CI/CD  
**URL Production เป้าหมาย:** `https://okinojung.github.io/flavour-logs/`  
**ชื่อโปรเจกต์ Firebase:** `Flavour Logs`

---

## 1. เป้าหมายและข้อกำหนดเชิงธุรกิจ (Business & Domain Specifications)

### 1.1 รายการ Flavour (Dynamic Catalog ในศูนย์ควบคุม Admin — ค่ามาตรฐานเริ่มต้น 4 ชนิด)
- **จัดการ Flavour อิสระ (v2.5)**: Admin สามารถ **เพิ่ม, แก้ไข (รวมถึงเปลี่ยนรหัส SKU พร้อม Migrate ประวัติอัตโนมัติ) และลบ** รายการ Flavour ได้ในหน้า **ตั้งค่า & Admin** (รองรับสูงสุด 30 ชนิด พร้อมชุดสี 8 โทน WCAG AA Light/Dark) โดยเชื่อมโยงทุกหน้าจอ สูตรผสม ฟอร์มรับเข้า ใบขอซื้อ PO การปรุง FEFO ตัวอย่าง และรายงาน PDF A4 อัตโนมัติ
- น้ำหนักบรรจุมาตรฐาน: **25 kg / ถัง** *(ปรับแก้ได้จากหน้า Admin และมีผลอัตโนมัติทั้งระบบ)*
- ระยะเวลาจัดส่ง (Lead Time): **ประมาณ 3 เดือน (90 วัน)**
- รูปแบบวันที่มาตรฐานทุกตาราง (v2.6): **`DD เดือนย่อ พ.ศ. 2 หลัก`** เช่น **`28 มิ.ย. 69`** เพื่อความกระชับ อ่านง่าย และจัดแนวหัวคอลัมน์ตรงกับข้อมูลทุกแถว (`table.data-table th.td-num` + `tabular-nums`)
- กฎการแจ้งเตือนสั่งซื้อ (Trigger-on-Delivery): เมื่อ Lot ล่าสุดที่สั่งซื้อไว้เข้าส่งถึงโรงงานสุรากระทิงแดง (ขั้นที่ 5) ระบบจะขึ้นตัวเลข Badge บนไอคอนกระดิ่งทันทีเพื่อแจ้งให้เริ่มทำหนังสือสั่งซื้อ (PO) ของ Lot ถัดไป โดยตัวเลข Badge **จะคงค้างตลอดจนกว่าผู้ใช้จะกดเคลียร์ด้วยตนเอง**

| รหัส Flavour | ปริมาณสั่งต่อ 1 Lot | จำนวนถัง (25 kg) | สูตรชุดใหญ่ (ชุด A) | สูตรชุดเล็ก (ชุด B) | รวมต่อ 1 คู่ (A+B) | จำนวนคู่สูงสุด/Lot |
|---|---:|---:|---:|---:|---:|---:|
| `GR-635743` | 2,000 kg | 80 ถัง | 6.15 kg | 0.15 kg | 6.30 kg | 317 คู่ |
| `RI-369456` | 2,000 kg | 80 ถัง | 6.15 kg | 0.15 kg | 6.30 kg | 317 คู่ |
| `HO-819319` | 2,000 kg | 80 ถัง | 6.15 kg | 0.15 kg | 6.30 kg | 317 คู่ |
| `MA-329592` | 1,000 kg | 40 ถัง | 3.00 kg | 0.15 kg | 3.15 kg | 317 คู่ |
| **รวมทั้งหมด** | **7,000 kg** | **280 ถัง** | **21.45 kg** | **0.60 kg** | **22.05 kg** | **317 คู่ (~315 คู่ใช้งานจริง)** |

### 1.2 ความสัมพันธ์ของการผลิตสุราและวงจรบรรจุภัณฑ์แบบแยกชุด A / ชุด B
- **1 คู่มาตรฐาน (ชุดใหญ่ 1 ชุด + ชุดเล็ก 1 ชุด)** = ปรุงสุราได้ **30,000 ลิตร** *(Admin ปรับปริมาตรลิตรต่อคู่ได้ทันที)*
  - **ชุดใหญ่ (ชุด A)**: เติมที่ **โรงงานสุรากระทิงแดง**
  - **ชุดเล็ก (ชุด B)**: บรรจุใส่กล่อง **20 ชุด / กล่อง** ส่งไปเติมที่ **โรงงานสุรากาญจนสิงขร**
- **การปรุงแบบแยกจำนวนชุดและเลือก Flavour อิสระต่อรอบ (Decoupled & Dynamic Blending — v2.6)**:
  - **เลือก Flavour ที่ผสมจริงในรอบนั้น**: ผู้ใช้สามารถกด **`×`** เพื่อนำ Flavour ที่ไม่ได้นำมาผสมในรอบนั้นออก หรือกด **`+ เพิ่ม Flavour`** เลือกตัวอื่นที่ตั้งค่าในศูนย์ควบคุม Admin (หรือกด **"คืนค่าครบทุกตัว"**) โดยระบบคำนวณคอขวดชุด A Max เฉพาะรายการที่เลือกใช้จริง
  - **เติมค่าตามสูตรอัตโนมัติแบบแก้ไขได้ 2 ทาง**: ระบบเติมทั้งช่อง **`ปริมาณใช้จริง (kg)`** (ตามสูตร) และ **`คงเหลือจริงหลังปรุง (kg)`** (`ก่อนปรุง - สูตร`) ให้อัตโนมัติ แต่ผู้ใช้สามารถแก้ไขตัวเลขช่องใดก็ได้ตามหน้างานจริง ระบบจะเชื่อมคำนวณอีกช่องและ `% สูญเสีย` ทันที
  - **ชุดเล็ก (ชุด B)** ทำเท่ากับจำนวนถัง/บรรจุภัณฑ์เปล่าที่โรงงานสุรากาญจนสิงขรส่งกลับมาและอยู่ในสภาพพร้อมใช้งาน (`emptySetBReady`)
  - **ชุดใหญ่ (ชุด A)** คำนวณจำนวนสูงสุดที่ผลิตได้ (`calc_max_set_a_after_b` ใน Rust/WASM) หลังจากหัก Flavour สำหรับชุด B รอบนั้นแล้ว โดยรองรับทั้งโหมด **เต็มสต๊อกทั้งหมด** และโหมด **เคลียร์ Batch FEFO ใกล้หมดอายุ**
  - เมื่อบันทึกปรุง ระบบจะตัดสต๊อก Flavour แบบ FEFO และลดยอด `emptySetBReady` อัตโนมัติ และหากกด **"คืนสต๊อก (Undo)"** ระบบจะคืนทั้งน้ำหนัก Flavour กลับเข้า Lot เดิมตาม `deductionDetails` คืนยอดถังเปล่าชุด B และลบเอกสาร `blends/{blendId}` บน Firestore ควบคู่กัน
- **การเก็บตัวอย่าง Flavour และระบบพิมพ์ฉลากขวดตัวอย่าง (Retention Sample Bottle Labels)**:
  - บันทึกข้อมูลครบทุกฟิลด์: `Sample ID`, `Flavour SKU`, `Lot No.`, `PO No.`, `Mat NO.`, `Batch No.`, `วันที่รับเข้า` (แยกรายตัว), `MFG` (รายตัว), `EXP` (รายตัว), `วันที่เก็บ`, `กำหนดเก็บถึง (EXP + 3 เดือน)`, `ปริมาณ/ภาชนะ`, `ตำแหน่งตู้เก็บ`, `ผู้เก็บ/ผู้ตรวจ QC`, `ผล QC`, `หมายเหตุ` และสร้าง **SVG Barcode** ในตัว (ตัดฟิลด์ `Order No.` และวันที่ออก PO ออกทั้งระบบ)
  - พิมพ์ฉลากติดขวดได้ทั้งรายขวดและยกทั้ง Lot แบบ 2 คอลัมน์ สูงสุด 6 ใบต่อ 1 หน้า A4 (รองรับทั้งพิมพ์ตรงและส่งออก PDF) ผ่านโหมดพิมพ์เฉพาะ `body.print-mode-labels` ที่ซ่อนหน้าเว็บหลักและจัดขอบสติกเกอร์แม่นยำ

---

## 2. สถาปัตยกรรมระบบระดับสูง (High-Level Architecture v2.8)

```mermaid
flowchart TD
    USER["ผู้ใช้งาน (Desktop & Mobile PWA)<br/>Login Gate (staff / admin)"]
    UI["PWA Shell (index.html)<br/>Green/Blue Liquid Glass 60-30-10<br/>Mobile Home + Radial Arc FAB"]
    SW["Service Worker (sw.js v2.8.0)<br/>Offline Shell Cache (Bypass Firebase APIs)"]
    WASM["Compute Core (Rust -> WebAssembly)<br/>490B Inline .wasm + JS Parity Fallback"]
    DASH["Interlinked Insights Dashboard<br/>FEFO · PO ETA · Set B Pool · Expiry · QC"]
    ARCH["ผัง Flow Path PO-to-Delivery Pipeline<br/>6-Stage Typed JSON IR + archify-diagram.html"]
    PRINT["Print & Export Engine<br/>A4 PDF Report (html2pdf.js) + Bottle Labels"]
    ADAPTER["Dual Storage & Auth Adapter"]
    LOCAL["LocalStorage + Salted SHA-256 Auth<br/>(Offline-First Fallback)"]
    FB["Firebase Project: Flavour Logs<br/>Auth (Email/Pass) + Cloud Firestore + Rules"]
    QUOTA["Spark Plan Quota Telemetry<br/>Daily / Monthly Limits & Threshold Alerts"]
    GHP["GitHub Pages CI/CD (.github/workflows/deploy.yml)<br/>Runtime Inject FIREBASE_WEB_CONFIG_JSON Secret"]

    USER --> UI
    UI <--> SW
    UI <--> WASM
    UI <--> DASH
    UI <--> ARCH
    UI --> PRINT
    UI <--> ADAPTER
    ADAPTER <--> LOCAL
    ADAPTER <--> FB
    ADAPTER --> QUOTA
    GHP -. Deploys Static PWA + Runtime Config .-> UI
```

### 2.1 ชั้นการคำนวณ Rust / WebAssembly (`rust-core/`)
- ซอร์สโค้ด Rust อยู่ที่ `rust-core/src/lib.rs` (พร้อม `Cargo.toml`, `build.ps1`, และ unit tests ตรวจสอบ `317 pairs`, `9,450,000 L`, `calc_max_set_a_after_b`, `16 boxes`, `280 drums`)
- ไฟล์ `index.html` ฝังไบนารี WebAssembly 1.0 ขนาดเพียง **490 bytes** (`WASM_INLINE_B64`) พร้อมไฟล์ไบนารี `rust-core/pkg/flavour_core_bg.wasm` ทำให้รันฟังก์ชันคำนวณหลักด้วย Native WASM speed ได้แม้เปิดใช้งานออฟไลน์
- Wrapper แบบ Config-Aware (`calcDrums`, `calcBoxes`, `calcLiters`, `getLotOrderKg`) เชื่อมต่อกับค่าตั้งต้นของหน้า **Admin** โดยอัตโนมัติ: เมื่อค่าตรงกับมาตรฐานโรงงาน (`25 kg/ถัง`, `20 ชุด/กล่อง`, `30,000 ลิตร/คู่`) จะเรียกใช้ WASM โดยตรง และเมื่อ Admin ปรับค่าใหม่จะคำนวณตามสูตรใหม่ทันทีทุกหน้าจอ (Dashboard, ปรุงหัวเชื้อ, รับเข้า Lot, บรรจุภัณฑ์, ปฏิทิน และรายงาน PDF A4)

### 2.2 ระบบเชื่อมต่อข้อมูล Interlinked Insights Dashboard
หน้าแรก (Dashboard) แสดงความสัมพันธ์ข้ามโมดูลแบบเรียลไทม์ 4 มิติ (`#linkedInsightsGrid`):
1. **สมดุลสต๊อก & การผลิต (Stock ↔ Blending)**: กำลังผลิตคู่สูงสุด (คอขวด), ปริมาตรสุราเทียบเท่า, และความต่างระหว่างชุด A ที่ปรุงกับชุด B ที่ส่งไปกาญจนสิงขร
2. **วงจรบรรจุภัณฑ์ & แผนปรุงรอบถัดไป (Packaging ↔ Floor Blending)**: ยอดถังชุดเล็กที่ส่งคืนมาพร้อมผสม (`emptySetBReady`) คู่กับจำนวนชุดใหญ่ (A) Max ที่ทำได้หลังกัน Flavour ให้ชุด B แล้ว
3. **ผัง Flow Path จัดซื้อ & ความเสี่ยงขาดสต๊อก (PO Flow ↔ Lead Time 90 วัน)**: เทียบวันคงเหลือของสต๊อกปัจจุบันกับวันกำหนดส่ง (ETA รายตัว) ของ PO ที่อยู่ระหว่างทาง
4. **คุณภาพ & การหมดอายุ (FEFO Expiry ↔ Retention QC)**: เตือน Batch ที่ใกล้หมดอายุที่สุดพร้อมสถานะการเก็บตัวอย่างครบทั้ง 4 ชนิดของ Lot ล่าสุด

### 2.3 ผัง Flow Path จัดซื้อ PO-to-Delivery (6 ขั้นตอน) & หน้าต่างติดตามสถานะ (Process Tracking Timeline)
อ้างอิง Typed JSON IR ใน `.archify/flavour-logs-procurement/candidate.json` และแผนผังโต้ตอบ `archify-diagram.html` (ตัดฟิลด์เลขที่ Order ออกทุกจุด):
1. **Stage 1 — ร่างขออนุมัติสั่งซื้อ (Draft)**
2. **Stage 2 — ออกใบ PO** *(ใส่เลขที่ PO เพิ่มเติมภายหลังได้)*
3. **Stage 3 — ผู้ผลิตปรุง & บรรจุถัง 25 kg** *(ออกเลข `Mat NO.` / Batch / MFG / EXP แยกตามแต่ละชนิด Flavour)*
4. **Stage 4 — ขนส่งทางเรือ & ศุลกากร** *(Lead Time ~90 วัน · แยกวันที่จัดส่ง Flavour รายตัว)*
5. **Stage 5 — จัดส่งถึง รง.สุรากระทิงแดง (Milestone)**: เปิดยอดสต๊อกเข้าคลังตามรายการที่จัดส่ง + ยิง Trigger แจ้งเตือนสั่ง Lot ถัดไปบนกระดิ่ง
6. **Stage 6 — ตรวจ QC เก็บตัวอย่าง & พร้อมจ่าย FEFO**

**Process Tracking Timeline Modal (`#trackModalBackdrop`)**:
- เมื่อคลิกที่แถวรายการใดก็ได้ในตาราง Lot/PO หรือกดปุ่ม **"ติดตามสถานะ"** / **"ดูไทม์ไลน์ติดตามสถานะ"** ระบบจะเปิดหน้าต่างติดตามสถานะแบบ 2 คอลัมน์ (Responsive 1 คอลัมน์บนมือถือ)
- **คอลัมน์ซ้าย**: สรุป Lot, เลขที่ PO (พร้อมปุ่ม `+ ใส่เลข PO`), ช่วงวันที่จัดส่ง/รับเข้า, รายการ Flavour / `Mat NO.` / Batch / วันที่จัดส่ง / MFG / EXP / คงเหลือรายตัว, ปุ่มเลื่อนขั้นทันที, ปุ่มแก้ไขและลบ Lot (ใช้ได้ทั้ง `staff` และ `admin` · ปุ่มย้อนขั้นเฉพาะ `admin`)
- **คอลัมน์ขวา**: ไทม์ไลน์แนวตั้งไล่ตั้งแต่ขั้นที่ 1 จนถึงขั้นที่ 6 แสดงวันเวลาจริงจาก `statusHistory`, ไอคอนวงกลมสถานะ (`ผ่านแล้ว` / `สถานะปัจจุบัน` / `ขั้นถัดไป`), รายละเอียดตามกระบวนการจริงของแต่ละขั้น และความคืบหน้า % รวม

---

## 3. ระบบยืนยันตัวตน (Authentication) และสิทธิ์การใช้งาน (RBAC)

### 3.1 บัญชีผู้ใช้และการแมปสิทธิ์
ระบบป้องกันการเข้าใช้งานด้วยหน้า **Login Gate** ก่อนเข้าสู่ข้อมูลโรงงานทุกครั้ง และไม่มีการเก็บรหัสผ่านแบบ Plaintext ในซอร์สโค้ด (ใช้ Salted SHA-256 Digest สำหรับโหมดออฟไลน์ และ Firebase Authentication Email/Password เมื่อออนไลน์):

| บทบาท (Role) | รหัสเข้าใช้ในแอป (ID) | Firebase Auth Email | สิทธิ์การใช้งานในแอปและ Firestore |
|---|---|---|---|
| **Staff** (ฝ่ายปฏิบัติการ) | `staff` | `staff@flavourlogs.local` | ดู Dashboard, รับเข้า/แก้ไข/ลบ Lot & เลื่อนขั้นทีละขั้น (+1), ปรุงหัวเชื้อตัดสต๊อก FEFO / Undo, บันทึก/แก้ไข/ลบรับคืนบรรจุภัณฑ์ & อัปเดต `emptySetBReady`, เก็บตัวอย่าง & พิมพ์ Label, ปฏิทิน, Export PDF A4, เคลียร์แจ้งเตือน (`cleared: true`). **ไม่เห็นและไม่สามารถเข้าหน้าตั้งค่าสูตร/Admin หรือย้อนสถานะ PO ได้** |
| **Admin** (ผู้ดูแลระบบ) | `admin` | `admin@flavourlogs.local` | สิทธิ์ครบทุกโมดูล + หน้า **ตั้งค่า & Admin**: แก้ไขสูตรชุด A/B, ปริมาณสั่งต่อ 1 Lot, น้ำหนักต่อถัง, ชุดต่อกล่อง, ลิตรสุราต่อคู่, Lead Time, ดูสถิติ **Firebase Spark Plan Quota Monitor**, ตั้งค่า/ซิงก์ Firebase Cloud, สำรอง/นำเข้า JSON, และล้างข้อมูลทั้งหมดเพื่อเริ่มงานจริง |

### 3.2 สถาปัตยกรรม Real-Time Bidirectional Sync & Per-Document Delta Write (`FirebaseCloudAdapter` v2.8)
- **เมื่อออนไลน์ (HTTPS + `firebase-config.js`)**:
  1. `loginForm` รอ `loadRuntimeFirebaseConfig()` ให้เสร็จก่อนเรียก `Cloud.signIn()` เสมอ เพื่อกัน Race Condition บนมือถือ และหาก Firebase Auth ล้มเหลวจะแจ้งเตือนชัดเจน (ไม่เงียบเข้าโหมด Local)
  2. `pullFromCloud()` ดึงข้อมูลล่าสุดทั้งหมดจาก Cloud (`config/recipes`, `config/system`, `lots`, `blends`, `packaging_returns`, `samples`, `notifications`, `po_memos`, `quota_telemetry`) โดยยึด Cloud เป็น Source of Truth (ล้างข้อมูลสาธิตเก่าที่ค้างบนเครื่องออกอัตโนมัติ และรักษาข้อมูลที่กรอกขณะออฟไลน์ไว้ส่งต่อ)
  3. **`startRealtimeListeners()` (`onSnapshot`)**: เปิดการรับฟังการเปลี่ยนแปลงแบบ Real-time ทุกคอลเลกชัน เมื่อ `staff` บันทึกหรือแก้ไขบนมือถือ เครื่องของ `admin` (และเครื่องอื่นทุกเครื่อง) จะอัปเดตข้อมูลจริงทันทีโดยไม่ต้องรีเฟรช
  4. **`syncSnapshot()` แบบ Per-Document Isolated Delta Write + Queue Lock**: เปรียบเทียบ Hash เฉพาะเอกสารที่เพิ่มหรือเปลี่ยนแปลงจริง, เขียนแยกรายเอกสาร (หาก 1 เอกสารติดปัญหาจะไม่บล็อกรายการอื่น และเก็บข้อความ Error จริงไว้แสดงที่ปุ่มสถานะ Cloud), ล็อกคิวกันการกดซ้อน และไม่เขียนทับ Cloud เมื่ออยู่ในโหมดข้อมูลสาธิต (`state.isDemo === true`)
  5. **UI แสดงสถานะการบันทึกขึ้นฐานข้อมูลสำหรับทั้ง `staff` และ `admin`**: ปุ่มแคปซูล `#btnCloudSyncPill` บน Topbar, ชิป `#sidebarCloudChip` ที่ Sidebar, แถวสถานะในหน้า Profile และป้ายรายแถว (**`Cloud แล้ว` / `กำลังซิงก์...` / `ซิงก์ไม่ผ่าน` / `เฉพาะเครื่อง` / `สาธิต`**) ในตาราง Lot, ปรุงหัวเชื้อ, บรรจุภัณฑ์ และตัวอย่าง — กดเพื่อดูรายละเอียดการเชื่อมต่อ/Error หรือกดซิงก์ใหม่ได้ทันที
  6. `sw.js` (v2.8.0) กำหนด Bypass list สำหรับ `firebase-config.js`, `googleapis.com`, `firebaseio.com`, `firebaseapp.com`, `securetoken.google.com`, `identitytoolkit.googleapis.com` เพื่อให้ทราฟฟิก Auth และ Firestore วิ่งตรงไม่ติด Cache เก่า

---

## 4. โครงสร้างข้อมูล Firestore & มาตรการความปลอดภัย (`firestore.rules`)

### 4.1 Schema และเมทริกซ์สิทธิ์ระดับคอลเลกชัน (`firestore.rules`, `rules_version = '2'` · v2.8.0)
ไฟล์กฎความปลอดภัยอยู่ที่ `firestore.rules` (Zero open `if true`, Default Deny ท้ายไฟล์, ใช้ Compact Boundary Validation คุม Expression Budget ต่ำกว่า 200/1,000 ของ Firestore เพื่อไม่ให้ชนลิมิต 1,000 expressions ที่รันไทม์) พร้อม Composite Indexes 15 ชุดใน `firestore.indexes.json`:

| Collection | Document ID | Read | Create | Update | Delete | ข้อกำหนด Schema & Security สำคัญ |
|---|---|---|---|---|---|---|
| `users` | `{uid}` | Owner / Admin | Admin | Owner (เฉพาะ `theme`, `sound`, `displayName`, `updatedAt`) / Admin | Admin (ห้ามลบตัวเอง) | ป้องกัน Self-escalation (`role` ล็อกแก้ได้เฉพาะ Admin) |
| `config/recipes` | `recipes` | Staff / Admin | Admin | Admin | Admin | รองรับ `flavours` catalog (1–30 ชนิด, exact 7 ฟิลด์) + Dynamic SKU maps (`ratesA`, `ratesB`, `lotOrderKg` ขนาด 1–30 keys) |
| `config/system` | `system` | Staff / Admin | Admin | Admin หรือ Staff **เฉพาะฟิลด์ `emptySetBReady`, `updatedAt`, `updatedBy`** | Admin | ป้องกัน Staff แก้ `isDemo`, `maintenanceMode`, หรือ Quota limits |
| `lots` | `{lotId}` | Staff / Admin | Staff / Admin | Staff (`stage` คงเดิมหรือ +1 เท่านั้น) / Admin | Staff / Admin | บังคับเฉพาะ `lotNo` และ `stage`; `poNo`/`orderDate`/`deliveryDate` optional; `items` 0–20 รายการพร้อม `matNo`, `batchNo`, `deliveryDate`, `mfgDate`/`expDate` แยกรายตัว (`expDate > mfgDate` เมื่อระบุทั้งคู่), และ `statusHistory` (0–20 รายการ), ล็อก `createdByUid` |
| `blends` | `{blendId}` | Staff / Admin | Staff / Admin | Admin | Staff / Admin (รองรับ Undo) | `setA + setB > 0`, รองรับ Dynamic SKU maps (<=30 keys) สำหรับ `stockBeforeKg`, `measuredRemKg`, `used`, `stdUsed`, `varianceKg`, `variancePct`, `allocations` (<=20), `deductionDetails` (<=20) |
| `packaging_returns` | `{pkgId}` | Staff / Admin | Staff / Admin | Staff / Admin | Staff / Admin | `sets` 1..10,000, ล็อก `id`/`createdAt`/`createdBy`/`createdByUid`, คำนวณ `emptySetBReady` ใหม่อัตโนมัติเมื่อแก้หรือลบ |
| `samples` | `{sampleId}` | Staff / Admin | Staff / Admin | Staff / Admin | Admin | รองรับ Dynamic `isValidSku` (1..60 chars), `matNo` optional (0..80), วันที่ ISO รายตัว, ล็อก `createdByUid` |
| `notifications` | `{notifId}` | Staff / Admin | Staff / Admin | Staff (เปลี่ยนเป็น `cleared: true` เท่านั้น) / Admin | Admin | ป้องกัน Staff แก้ข้อความแจ้งเตือนหรือปลดเคลียร์ย้อนกลับ |
| `quota_telemetry` | `{YYYY-MM-DD}` | Staff / Admin | Staff / Admin | Staff (ตัวเลขเพิ่มขึ้นเท่านั้น / Monotonic) / Admin | Admin | ป้องกันลดตัวนับ Quota ปลอม |
| `po_memos` | `{memoId}` | Staff / Admin | Staff / Admin | Staff / Admin | Admin | บันทึกข้อความขอซื้อ PO (ขนาด A4) พร้อม `showSignature` (bool สำหรับลายเซ็นต์ปากกาสีน้ำเงินนางสาวพัชรี), รายการ `items` 1–20 แถว, ล็อก `createdByUid` |
| `/{document=**}` | ทั้งหมด | **Deny** | **Deny** | **Deny** | **Deny** | Explicit Default Deny Fallback |

### 4.2 การป้องกัน API Key รั่วไหลและลดการแจ้งเตือนความปลอดภัยจาก Google
รายละเอียดเต็มและขั้นตอนตั้งค่าอยู่ใน `docs/SECURITY_AND_DEPLOY.md`:
1. **Zero Secrets in Git**: ไฟล์ `.gitignore` บล็อก `firebase-config.js`, `.env*`, `*serviceAccount*.json` ไม่ให้ถูก Commit ขึ้น GitHub เด็ดขาด มีเฉพาะ `firebase-config.example.js` เป็นแม่แบบ
2. **GitHub Secrets Runtime Injection**: เวิร์กโฟลว์ `.github/workflows/deploy.yml` ดึงค่า `FIREBASE_WEB_CONFIG_JSON` จาก GitHub Repository Secrets มาสร้างไฟล์ `firebase-config.js` เฉพาะตอน Build ขึ้น GitHub Pages
3. **Browser API Key Restriction (Google Cloud Console)**:
   - จำกัด **HTTP Referrers** เฉพาะ `https://okinojung.github.io/*`, `https://<projectId>.web.app/*`, `https://<projectId>.firebaseapp.com/*`, `http://localhost:*/*`
   - จำกัด **API Restrictions** เฉพาะ `Identity Toolkit API`, `Cloud Firestore API`, `Firebase Installations API`
4. **Firebase Authorized Domains & Budget Guard**: เพิ่ม `okinojung.github.io` ใน Authorized Domains, ปิด Anonymous Auth / Public Sign-up (มีเฉพาะบัญชีที่ Admin สร้าง), และติดตามโควตา Spark Plan ฟรีรายวัน/รายเดือนจากหน้า Admin เพื่อป้องกันการหยุดชะงักหรือแจ้งเตือนผิดปกติทางอีเมล

---

## 5. ตัวติดตามโควตาฐานข้อมูล Firebase Spark Plan ฟรี (Admin Quota Monitor)

หน้า **ตั้งค่า & Admin** แสดงการ์ดวิเคราะห์โควตา 8 มิติแบบเรียลไทม์ (พร้อมแถบสีและสถานะปกติ / ใกล้เต็ม >70% / วิกฤต >90%):

| ทรัพยากร Spark Plan (ฟรี) | เพดานฟรีรายวัน / รายเดือน | หน่วยที่ระบบติดตาม |
|---|---|---|
| Firestore Reads (รายวัน) | **50,000 reads / วัน** | นับจำนวน Reads จริงวันนี้ + คงเหลือวันนี้ + ประมาณการรายเดือน |
| Firestore Writes (รายวัน) | **20,000 writes / วัน** | นับจำนวน Writes จริงวันนี้ + คงเหลือวันนี้ + ประมาณการรายเดือน |
| Firestore Deletes (รายวัน) | **20,000 deletes / วัน** | นับจำนวน Deletes จริงวันนี้ + คงเหลือวันนี้ |
| Firestore Storage | **1 GiB (1,024 MiB)** | คำนวณขนาด Payload จริงของฐานข้อมูลและสัดส่วนคงเหลือ |
| Network Egress (รายเดือน) | **10 GiB / เดือน** | สะสมขนาดข้อมูลรับ-ส่งรายเดือน + คงเหลือในรอบเดือน |
| Firebase Auth MAU | **50,000 MAU / เดือน** | แสดงจำนวนบัญชีปฏิบัติการที่ใช้งาน (2 บัญชี: `staff`, `admin`) |
| Daily Peak & Forecast | วิเคราะห์อัตราใช้/วัน | ประเมินความเสี่ยงใกล้เต็มเพดาน Spark Plan ฟรีล่วงหน้า |

---

## 6. ระบบ UI/UX, สีเขียว/ฟ้า 60-30-10 และ Mobile Design

### 6.1 ทฤษฎีสี 60-30-10 โทนเขียว/ฟ้า (Green / Sky Blue Liquid Glass)
- **60% Dominant Surface**: พื้นหลัง Liquid Glass โทนเขียว-ฟ้าสว่างสบายตา (`#ECF6F8` → `#E0F1F6` ใน Light Mode / `#08151D` ใน Dark Mode) พร้อม Ambient Aurora Mesh ที่รันบน GPU
- **30% Frosted Liquid Glass Surfaces**: แผงกระจกฝ้า (`rgba(255,255,255,0.78)` + `backdrop-filter: blur(20px) saturate(165%)` + specular border ด้านบน) และแถบนำทางด้านซ้าย `#E8F7F9`
- **10% Primary Green/Blue Brand Gradient & WCAG AA SKU Accents**:
  - Primary Brand: Teal-to-Cerulean Gradient (`#0B7A75` → `#0369A1`), Primary Text Accent `#036094` (Contrast >= 5.3:1)
  - Analogous & Complementary SKUs: `GR-635743` (`#065F46` Emerald), `RI-369456` (`#0369A1` Cerulean), `HO-819319` (`#3730A3` Ocean Indigo), `MA-329592` (`#92400E` Copper Amber)

### 6.2 การออกแบบ Mobile Device (อ้างอิงภาพแนบที่ 1 และที่ 2)
- **Mobile Home (`<= 768px`)**:
  - การ์ดทักทายผู้ใช้ + ปุ่มกระดิ่งแจ้งเตือนด้านบน
  - **Green/Blue Gradient Hero Card**: แสดงกำลังผลิตคงเหลือ (คู่/ลิตร), ถังชุด B พร้อมผสม และสถานะสต๊อก
  - **ตารางเมนูลัด 4×2 (8 Tiles)**: เข้าถึงทุกหน้าหลัก (รับเข้า Lot, ปรุงหัวเชื้อ, บรรจุภัณฑ์, เก็บตัวอย่าง, ปฏิทิน, รายงาน PDF, ตั้งค่า Admin, แจ้งเตือน) ได้ใน 1 แตะ
  - **Mobile Bottom Glass Dock 5 ช่อง** พร้อมปุ่ม **`+` FAB ทรงกลมยกนูนตรงกลาง**
  - **หน้าโปรไฟล์ (`#view-profile`)**: แสดงบทบาท, โหมดซิงก์, สลับธีม/เสียง, สำรองข้อมูล และปุ่มออกจากระบบ (เว้น `padding-bottom: 118px` ไม่ให้ FAB บัง)
- **Radial Arc Speed-Dial Overlay (อ้างอิงภาพแนบที่ 2)**:
  - รองรับทั้ง **กดค้างที่ปุ่ม `+` แล้วลากนิ้วไปที่ปุ่มทางลัด 4 ปุ่มแบบโค้ง (Press-Drag-Release)** และ **แตะเปิดแล้วแตะเลือก** ได้แก่: *รับเข้า Lot*, *ปรุงหัวเชื้อ*, *คืนบรรจุภัณฑ์*, และ *เก็บตัวอย่าง* พร้อมข้อความแนะนำ *"ลากนิ้วไปที่ปุ่มแล้วปล่อย"* และ Haptic feedback

### 6.3 การนำ Component Pattern มาใช้งานจริง
| Component / Library | ตำแหน่งใช้งานจริงใน Flavour Logs |
|---|---|
| **React Bits** | พื้นหลัง Aurora Liquid Glass, การ์ด Spotlight สะท้อนแสงตามเมาส์ (RAF-throttled บน Desktop) |
| **affectUI** | การ์ด Trace & Approval ในลิ้นชักแจ้งเตือน, แผงพรีวิว FEFO Batch Provenance, แผงเหตุการณ์รายวัน |
| **BoardUI** | แถบกำลังผลิตคอขวด, การ์ด Interlinked Insights, ตารางตัวเลข `tabular-nums`, แถบ Quota Monitor |
| **beUI** | Spring Toast Stack (มุมขวาล่าง ไม่บังลิ้นชักแจ้งเตือน), Active Navigation Pill, Mobile Dock & Radial Arc |
| **Bencho** | Dynamic Island Status Pill + Web Audio API Sound Synth & Vibration Haptics |
| **SweetAlert2 (v11)** | หน้าต่างยืนยันรายการสำคัญสไตล์ Liquid Glass (ความทึบ 96% อ่านชัดไม่ทะลุพื้นหลัง) |
| **GreenSock GSAP (`npm install gsap`)** | แอนิเมชันลื่นระดับ GPU (`vendor/gsap.min.js`): Login Card spring entrance & error shake, View Switching card cascade, Dashboard KPI count-up & diverging loss chart bars, Modal pop-in (Label / PO Memo), Notification Drawer stagger, Mobile Radial Arc FAB fan-out, Toast & Dynamic Island pulse (รองรับ `prefers-reduced-motion`) |

---

## 7. สรุปผลการตรวจสอบ Codebase Audit & การอัปเกรด v2.1 – v2.8

| รายการที่ตรวจพบ / ปรับปรุง | ระดับความสำคัญ | การแก้ไขที่ดำเนินการแล้ว |
|---|---|---|
| **v2.8.0**: แก้ต้นเหตุหลักที่ `staff` บันทึกขึ้น Firestore ไม่เข้า (`firestore.rules` ชนลิมิต 1,000 expressions ของ Firestore จากตัวตรวจ unrolled 20–30 รอบ + `writeBatch` รวมทุกตารางล้มทั้งหมดแบบเงียบ + ไม่มี Real-time `onSnapshot` + โหมดสาธิตค้างบนเครื่อง Admin), เพิ่มจุดแสดงสถานะการซิงก์ Cloud สำหรับทั้ง `staff` และ `admin` (Topbar, Sidebar, Profile และป้ายรายแถว `Cloud แล้ว`/`ซิงก์ไม่ผ่าน`), และตั้งวันหมดอายุ (`EXP`) ขึ้นอัตโนมัติ `+1 ปี` หลังใส่วันผลิต (`MFG`) พร้อมปุ่มลัด `+6ด.`/`+1ปี` | **Critical Fix + Feature v2.8** | ปรับ `firestore.rules` (v2.8.0 ผ่าน `firestore-rules-author`) ลด expression budget ต่ำกว่า 200/1,000 พร้อมทดสอบจริงใน Firebase Rules Playground, เขียน `FirebaseCloudAdapter` ใหม่แบบ Real-time `onSnapshot` + Isolated Per-Doc Delta Sync + Diagnostics Modal, แยกโหมดสาธิตเป็น Local Preview ไม่ทับ Cloud, และเพิ่ม MFG→EXP auto-fill +1 ปีใน `#lotForm` และ `editLotMetadata` |
| **v2.7.0**: ลายเซ็นต์ปากกาสีน้ำเงินเหนือชื่อนางสาวพัชรี นิปัทธหัตถพงศ์ ในบันทึกข้อความขอซื้อ PO (A4), ฟอร์ม Lot/PO เอาช่องวันที่ออก PO ออก + แยกวันจัดส่ง Flavour รายตัว + เพิ่มฟิลด์ `Mat NO.` รายตัว + ฟิลด์บังคับ (`*`) เฉพาะเลขที่ Lot และสถานะบนผัง Flow Path, ข้อมูลสาธิตครอบคลุมทุกฟีเจอร์ใหม่, ปรับ Backup/Import + `firestore.rules` + ผัง Flow Path และปรับคำเรียกสถานะจัดซื้อให้ใช้คำว่าผัง Flow Path ทั้งระบบ | **Feature v2.7** | ฝังลายเซ็นต์ PNG พื้นโปร่งใสคมชัด (offline/PDF-safe), อัปเดต `index.html`, `archify-diagram.html`, `candidate.json`, `firestore.rules` (ผ่าน `firestore-rules-author`), `sw.js` (`v2.7.0`), `package.json` และเอกสารทุกไฟล์ครบชุด |
| **v2.6.0**: เพิ่มสิทธิ์แก้ไข/ลบรายการประวัติรับคืนบรรจุภัณฑ์และตาราง Lot/PO ให้ทั้ง `admin` และ `staff`, แก้หัวคอลัมน์ตาราง `th.td-num` ตรงกับข้อมูลทุกแถว, หน้าปรุงหัวเชื้อเลือกนำ Flavour ออก/เพิ่มจาก Admin พร้อมเติมค่าตามสูตรที่แก้ไขได้ 2 ทาง, และปรับวันที่ทุกตารางเป็น `28 มิ.ย. 69` | **Feature v2.6** | อัปเดต `index.html`, `firestore.rules` (ผ่าน `firestore-rules-author`), `sw.js` (`v2.6.0`), `package.json` และเอกสารทั้งหมดครบชุด |
| **v2.5.0**: รูปแบบวันที่มาตรฐานทุกตาราง, Dynamic Flavour Catalog (Admin เพิ่ม/แก้/ลบเชื่อมทั้งระบบ), Process Tracking Timeline Modal, Mobile PO Memo เลื่อนซ้าย-ขวาได้ + Dropdown Admin & อื่นๆ, ลบ `Order No.` ทุกจุด, `PO No.` ใส่ภายหลังได้, `+ เพิ่ม Flavour` แยก MFG/EXP รายตัว และปุ่มเลื่อนขั้น 1 คลิกในตาราง | **Feature v2.5** | ปรับ `index.html`, `archify-diagram.html`, `candidate.json`, `firestore.rules` (ผ่าน `firestore-rules-author`), `sw.js` และ `package.json` ครบทุกจุด พร้อมแก้บั๊ก `dark-glow`, `.fit-mobile` ช่วง Export PDF, `#a4PrintContainer` scroll บนมือถือ, `undoBlendRecord` หลาย Batch SKU เดียวกัน, `toast-stack` z-index และ `statusHistory.slice(-20)` |
| บันทึกข้อความขอซื้อ PO ตามแบบฟอร์มทางการของโรงงาน (แก้ไขได้ทุกส่วน + บันทึก + พิมพ์/PDF A4) | **Feature v2.1** | เพิ่ม Modal บันทึกข้อความ (`#poMemoModalBackdrop`) ฟอนต์ Sarabun ขนาด A4 ตรงแบบฟอร์มแนบ แก้ไขได้ทุกฟิลด์ + เชื่อม `po_memos` ใน Firestore + ปุ่มเปิดจากแจ้งเตือนกระดิ่ง, Dashboard และหน้า Lots |
| ระบบสรุปยอดสูญเสียจากการชั่งวัดคงเหลือหลังปรุง & Dashboard ประวัติการสูญเสียรายตัว (Interactive) + Admin Offline Backup/Import + เปลี่ยนชื่อเป็น ผัง Flow Path | **Feature v2.3** | ชั่งวัดคงเหลือหลังปรุง (`measuredRemKg`) เทียบก่อนปรุง (`stockBeforeKg`) คำนวณ `ใช้จริง = ก่อนปรุง - คงเหลือจริง` และ `% สูญเสียเทียบสูตร` อัตโนมัติ, แสดง Interactive Loss History Dashboard รายตัว (แท็บ 4 SKU, Sparkline, กราฟแท่ง +/- รายรอบ, Round Inspector, กรองตาม Lot), เพิ่มปุ่ม Backup/Import Offline (.json แบบไม่ติด API Key) ในศูนย์ควบคุม Admin, และเปลี่ยนคำว่า Archify ทุกจุดเป็น "ผัง Flow Path" |
| ปุ่ม "ข้ามไปยังเนื้อหาหลัก" (`.skip-link`) โผล่ในหน้าพิมพ์ Label และ Report + ฉลากเรียงไม่ครบ 6 ใบ/A4 | **High** | ซ่อน `.skip-link` ใน `@media print` ทุกโหมด, แบ่งฉลากขวดเป็นหน้า `.label-a4-page` แบบ 2 คอลัมน์ สูงสุด 6 ใบ/หน้า A4 (ทั้งสติกเกอร์และขวดใหญ่) + ปุ่มบันทึก PDF Label โดยตรง |
| การ์ดสรุป 4 ใบในรายงาน A4 ซ้อนแถวในบางความกว้าง + ปฏิทิน Desktop เล็กเกินไป | **Medium** | ล็อก `.a4-summary-strip` เป็น `repeat(4, minmax(0, 1fr))` แถวเดียวเสมอ, ขยายช่องปฏิทิน Desktop (`min-height: 124px`, แสดงได้ 4 ชิป/วัน) + ปุ่มขยายปฏิทิน และเพิ่มปุ่มขยายเต็มหน้าจอ (Fullscreen) ที่ Topbar |
| ข้อมูลสาธิตติดมากับค่าเริ่มต้น & กล่องสถานะ WASM Core/DB ทำให้ Staff สับสน | **Medium** | เปลี่ยนค่าเริ่มต้นเป็นฐานข้อมูลว่างพร้อมใช้งานจริง (`createEmptyState()`), ล้าง Demo เก่าอัตโนมัติ, ซ่อนกล่อง `WASM Core / Local PWA` ด้วย `data-admin-only="true"` เฉพาะ Admin |
|---|---|---|
| `FirebaseCloudAdapter.syncSnapshot()` เขียนทับเอกสารเดิมทุก Collection ทำให้ `staff` ติด `PERMISSION_DENIED` บน `blends`/`packaging_returns`/`notifications` | **Critical** | เปลี่ยนเป็น RBAC-aware Delta Sync (`knownIds`), Staff สร้างเฉพาะเอกสารใหม่ใน `blends`/`packaging_returns`, อัปเดต `lots`/`samples` โดยไม่แตะ `createdByUid`, เคลียร์แจ้งเตือนเฉพาะ `cleared: true`, และอัปเดต `config/system` เฉพาะ `emptySetBReady` |
| การกดคืนสต๊อก (Undo Blend) และการล้างข้อมูลเพื่อเริ่มงานจริงยังไม่ลบเอกสารบน Firestore | **High** | เพิ่มเมธอด `deleteBlend(blendId)` และ `clearAllCollections()` ให้ซิงก์การลบขึ้น Firestore ตรงกัน |
| `quota_telemetry` อาจปฏิเสธการอัปเดตของ Staff หากขนาด `bytesApprox` ลดลงหลังลบรายการ | **High** | เก็บค่า `quotaHighWater` แบบ Monotonic และแยกเขียน Telemetry ใน `try/catch` เพื่อไม่ให้บล็อกการบันทึกงานจริง |
| Service Worker Cache อาจดักจับทราฟฟิก Firebase Auth / Firestore / `firebase-config.js` | **High** | อัปเกรด `sw.js` เป็น `v2.0.0` พร้อม Network-only Bypass list สำหรับโดเมน Google/Firebase และ `firebase-config.js` |
| `firestore.rules` ขาดฟิลด์ `lotOrderKg` ใน `config/recipes` และสิทธิ์ Staff อัปเดต `emptySetBReady` | **High** | อัปเดตผ่าน `firestore-rules-author` พร้อม Validation 4-SKU Map และ Field-level allowlist สำหรับ Staff |
| สูตรคำนวณบางจุด (จำนวนถัง/กล่อง/ลิตร) ยังเรียกค่าคงที่เดิมหลัง Admin แก้สูตร | **Medium** | เปลี่ยนทุกจุดเป็น Wrapper `calcDrums`, `calcBoxes`, `calcLiters`, `getLotOrderKg` + อัปเดตป้ายสูตร Dashboard อัตโนมัติ |
| รีโหลดหน้าเมื่อเปิด Session ค้างไว้ยังไม่ดึงข้อมูลล่าสุดจาก Firestore | **Medium** | รอ `authStateReady()` ใน `connect()` และเรียก `pullFromCloud()` อัตโนมัติหลังรีโหลด |
| เงา CSS มีโทนสีเจือปน (ตรวจพบ 1 warning จาก `impeccable detect`) และปุ่ม Logout มือถือใกล้ FAB | **Low** | ปรับเงาเป็น Neutral `rgba(0,0,0,...)`, เปลี่ยน `.status-dot` ใช้ `outline`, และเพิ่ม `padding-bottom: 118px` บน Mobile |

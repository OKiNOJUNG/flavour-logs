# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

PWA single-entry `index.html` (installable offline-first Web App with `manifest.webmanifest` + `sw.js`, embedded WebAssembly compute binary with seamless JS parity fallback), companion Rust/WASM source crate (`rust-core/` for `wasm-pack` compilation when `rustc` is installed), SweetAlert2 (>= v11), client-side A4 PDF export, Archify interactive workflow/architecture diagram, and a pluggable Storage Adapter layer (`LocalStorage`/`IndexedDB` active now; `FirebaseFirestoreAdapter` stub ready for future Firebase connection).

## Users

1. **เจ้าหน้าที่คลังและห้องผสมหัวเชื้อ (โรงงานสุรากระทิงแดง)**: ใช้งานทุกวันบน Desktop/Tablet ในห้องผสมและมือถือขณะตรวจรับถัง Flavour (25 kg/ถัง) เพื่อบันทึกรับ Lot/Batch, ตัดสต๊อกการปรุงหัวเชื้อชุดใหญ่ (ชุด A) และชุดเล็ก (ชุด B), บันทึกการส่งคืนบรรจุภัณฑ์จากโรงงานสุรากาญจนสิงขร และบันทึกการเก็บตัวอย่าง (Retention Samples) ของแต่ละ Lot
2. **ฝ่ายจัดซื้อและวางแผนการผลิต**: ใช้งานบน Desktop เพื่อติดตามสถานะการสั่งซื้อตั้งแต่ PO จนถึงของเข้าโรงงาน (Lead time ~3 เดือน), รับแจ้งเตือนเมื่อถึงรอบสั่งซื้อ Lot ถัดไป และส่งออกรายงาน PDF ขนาด A4 (รายวัน/รายสัปดาห์/รายเดือน/รายปี) สำหรับผู้บริหาร

## Product Purpose

**Flavour Logs** เป็นระบบบันทึก ติดตาม แจ้งเตือน และรายงานการบริหารจัดการหัวเชื้อกลิ่น (Flavour) 4 ชนิด (`GR-635743`, `RI-369456`, `HO-819319`, `MA-329592`) เพื่อคุมสต๊อกคงเหลือแม่นยำ ตัดยอดอัตโนมัติตามสูตรผลิตจริง วางแผนสั่งซื้อล่วงหน้า 3 เดือนได้ทันเวลา และตรวจสอบย้อนกลับได้ครบทั้ง Lot/Batch, วันผลิต-วันหมดอายุ, ตัวอย่างเก็บ (Sample Retention) และการหมุนเวียนบรรจุภัณฑ์ระหว่าง 2 โรงงาน

ความสำเร็จของระบบวัดจาก:
- บันทึกรับเข้า/จ่ายผสม/รับคืนบรรจุภัณฑ์ได้ไวด้วย Smart Defaults และลดความผิดพลาดในการคำนวณสูตร
- มองเห็นทันทีว่ายอดคงเหลือผลิตได้อีกกี่ชุด (ชุด A / ชุด B / สุรากี่ลิตร) และถึงเวลาต้องเปิด PO Lot ถัดไปหรือยัง
- ส่งออกรายงาน A4 PDF ครบถ้วนพร้อมยื่นผู้บริหารได้ในคลิกเดียว

## Positioning

ระบบเฉพาะทางสำหรับสายการผลิตสุรา 2 โรงงาน (รง.สุรากระทิงแดง + รง.สุรากาญจนสิงขร) ที่ผูกสูตรผสมแบบจับคู่ชุดใหญ่-ชุดเล็ก (1 คู่ = 30,000 ลิตร) เข้ากับรอบการสั่งซื้อ Lead Time 90 วันแบบ Trigger-on-Delivery (เมื่อ Lot ล่าสุดเข้าส่ง ต้องเริ่มเปิด PO Lot ถัดไปทันที) พร้อมระบบคำนวณ WASM ความเร็วสูงและผังสถานะ PO-to-Delivery แบบโต้ตอบได้

## Operating Context

- **4 Flavour SKUs** (บรรจุ 25 kg/ถัง):
  - `GR-635743` — สั่ง 1 Lot = 2,000 kg (80 ถัง)
  - `RI-369456` — สั่ง 1 Lot = 2,000 kg (80 ถัง)
  - `HO-819319` — สั่ง 1 Lot = 2,000 kg (80 ถัง)
  - `MA-329592` — สั่ง 1 Lot = 1,000 kg (40 ถัง)
  - รวม 1 Lot = 7,000 kg (280 ถัง) ใช้งานได้ประมาณ 3 เดือน (~315 ชุดใหญ่ + 315 ชุดเล็ก)
- **สูตรผสมหัวเชื้อ (ยืนยันโดยผู้ใช้)**:
  - **ชุดใหญ่ (ชุด A — รง.สุรากระทิงแดง)**: `GR-635743` = 6.15 kg, `RI-369456` = 6.15 kg, `HO-819319` = 6.15 kg, `MA-329592` = 3.00 kg (รวม 21.45 kg/ชุด)
  - **ชุดเล็ก (ชุด B — รง.สุรากาญจนสิงขร / กาญจนบุรี)**: `GR-635743` = 0.15 kg, `RI-369456` = 0.15 kg, `HO-819319` = 0.15 kg, `MA-329592` = 0.15 kg (รวม 0.60 kg/ชุด)
  - **1 คู่ (ชุด A + ชุด B)** = ใช้ Flavour รวม 22.05 kg (`GR 6.30, RI 6.30, HO 6.30, MA 3.15 kg`) = ปรุงสุราได้ **30,000 ลิตร**
  - **การบรรจุจัดส่งชุดเล็ก**: 20 ชุด/กล่อง (พร้อมบันทึกการส่งคืนบรรจุภัณฑ์จาก รง.สุรากาญจนสิงขร กลับมายัง รง.สุรากระทิงแดง)
- **รอบการสั่งซื้อ (Procurement Cycle)**: Lead time ~3 เดือน (90 วัน) — ทันทีที่ Lot ล่าสุดมาส่งถึงโรงงาน ระบบจะแจ้งเตือนให้เริ่มทำหนังสือสั่งซื้อ (PO) Lot ถัดไป พร้อม Badge แจ้งเตือนบนไอคอนกระดิ่งที่ผู้ใช้เลือกเคลียร์เองได้
- **ข้อมูลประจำ Lot/Batch**: เลขที่ Lot, เลขที่ Order + เลข PO, วันที่จัดส่งถึงโรงงาน, Batch ของ Flavour, วันที่ผลิต (MFG), วันหมดอายุ (EXP) และบันทึกการเก็บตัวอย่าง (Retention Sample) ของแต่ละ Lot
- **ปฏิทินเหตุการณ์**: แสดงตารางปฏิทินรายเดือนระบุเหตุการณ์ในแต่ละวัน (รับเข้า Flavour, จ่ายผสมผลิตสุรา, รับคืนบรรจุภัณฑ์, เก็บตัวอย่าง, สถานะ PO)

## Capabilities and Constraints

- ทำงานแบบ Offline-first PWA เปิดใช้งานได้ทันทีจาก `index.html` และรองรับการย้ายข้อมูลสู่ Firebase Firestore ในอนาคตผ่าน Storage Adapter layer
- คำนวณสต๊อก ตัดยอด FEFO/FIFO และประมาณการวันหมดด้วย WASM Core (พร้อมซอร์สโค้ด Rust `rust-core/` สำหรับคอมไพล์ด้วย `wasm-pack`)
- ใช้ SweetAlert2 (>= v2.0 / v11+) สำหรับ Confirmation/Alert ที่ต้องการความชัดเจน
- Export PDF ขนาด A4 เต็มหน้ากระดาษ เลือกกรองช่วงเวลา รายวัน / รายสัปดาห์ / รายเดือน / รายปี และประเภทรายการได้ก่อนส่งออก
- รองรับการแสดงผล Responsive ทุกขนาดหน้าจอ (Desktop, Tablet, Mobile) ไม่หน่วงหรือกระตุก
- แสดงสายพานจุดเชื่อมโยงกระบวนการจัดซื้อตั้งแต่เปิด PO จนถึงของส่งถึงโรงงานสุรากระทิงแดงด้วยแนวทาง Archify
- ยังไม่ได้เชื่อมต่อ Firebase จริงในเวอร์ชันนี้ (เตรียม config และ adapter พร้อมใช้งานเมื่อ UX/UI นิ่งแล้ว)

## Brand Commitments

- **ชื่อผลิตภัณฑ์**: `Flavour Logs`
- **แนวทางภาพที่ผู้ใช้กำหนด**: iOS Liquid Glass aesthetic, ระบบสีทฤษฎี 60-30-10 (เสริม analogous/complementary ตามความจำเป็น), มุมโค้งมน (rounded corners), Hierarchy ชัดเจน, Leading อ่านง่าย, Active/Hover icons + Badge ชัดเจน, Error messaging แยกตามบริบท (Toast / Popup / Inline), Multimodal feedback (ภาพ + เสียงสังเคราะห์เบาๆ + Haptic vibration บนอุปกรณ์ที่รองรับ), รูปแบบ Component แรงบันดาลใจจาก React Bits, affectUI, BoardUI, beUI และ Bencho

## Evidence on Hand

- สูตรผสม Flavour ชุด A และ ชุด B, ขนาดสั่งซื้อ 1 Lot, น้ำหนักถัง (25 kg), กฎการบรรจุชุดเล็ก (20 ชุด/กล่อง), ปริมาตรสุราต่อคู่ (30,000 ลิตร) และ Lead time (3 เดือน) ยืนยันโดยผู้ใช้ครบถ้วน
- ข้อมูลตัวอย่าง Lot/Batch เริ่มต้นในระบบจะเป็นข้อมูลสาธิตที่สมจริง (Labeled as Synthetic Demo Data) พร้อมปุ่มล้าง/รีเซ็ตเพื่อเริ่มบันทึกข้อมูลโรงงานจริงได้ทันที

## Product Principles

1. **Zero-Math-Error Operations**: พนักงานเลือกแค่ "จำนวนชุด" หรือ "ชนิดการทำรายการ" ระบบคำนวณน้ำหนัก kg, จำนวนถัง 25 kg, จำนวนกล่อง 20 ชุด และตัดสต๊อก FEFO ให้อัตโนมัติ
2. **Proactive 90-Day Supply Safety**: เห็นสถานะ PO-to-Delivery และคอขวดสต๊อกตั้งแต่วินาทีแรกที่เปิดแอป ไม่รอให้ของขาดหน้างาน
3. **Context-Right Feedback**: Error เล็กใช้ Inline, การบันทึกสำเร็จใช้ Toast stack, การตัดสต๊อก/เคลียร์แจ้งเตือนสำคัญใช้ SweetAlert2 Popup พร้อมเสียงและ Haptic feedback ที่ปิดเปิดได้
4. **Traceability-First Recordkeeping**: ทุกการจ่ายผสมเชื่อมย้อนกลับถึง Lot/Batch, MFG/EXP, และตัวอย่างเก็บ (Sample) เพื่อออกรายงาน A4 PDF พร้อมตรวจสอบได้ทันที
5. **Firebase-Ready Architecture**: แยก Domain Engine (Rust/WASM), Storage Adapter และ UI State ออกจากกันชัดเจน เพื่อให้เชื่อมต่อ Firebase ในอนาคตโดยไม่กระทบ UX

## Accessibility & Inclusion

- รองรับการอ่านชัดเจนในห้องผสมและคลังสินค้าที่มีแสงจ้า (Contrast >= 4.5:1 สำหรับข้อความหลัก, ตัวเลขแบบ Tabular Numerals `font-variant-numeric: tabular-nums`)
- รองรับคีย์บอร์ด (Focus ring ชัดเจน, Tab order เป็นลำดับ, Escape ปิด Popover/Drawer) และ `prefers-reduced-motion`
- ขนาดพื้นที่กด (Touch targets) >= 44x44px บน Tablet/Mobile สำหรับเจ้าหน้าที่หน้างาน

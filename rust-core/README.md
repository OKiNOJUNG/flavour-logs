# Flavour Logs — Rust/WASM Core (`flavour-core`)

โมดูลคำนวณหลักของระบบ **Flavour Logs** เขียนด้วยภาษา Rust (`edition = 2021`) สำหรับคอมไพล์เป็น WebAssembly (`wasm32-unknown-unknown`) ด้วย `wasm-pack`

## ฟังก์ชันที่ Export (WASM ABI)
| Function | Signature | หน้าที่ |
|---|---|---|
| `calc_needed_kg` | `(set_a, set_b, rate_a, rate_b) -> f64` | คำนวณน้ำหนัก Flavour (kg) ที่ต้องใช้ตามจำนวนชุด A/B |
| `calc_max_sets` | `(stock_kg, rate_per_set) -> i32` | คำนวณจำนวนชุดสูงสุดที่ผลิตได้จากยอดคงเหลือ |
| `calc_bottleneck_pairs` | `(gr, ri, ho, ma, gr_p, ri_p, ho_p, ma_p) -> i32` | หาจำนวนคู่ชุด A+B สูงสุดที่ผลิตได้จริง (ยึดตัวคอขวด) |
| `calc_alcohol_liters` | `(completed_pairs) -> f64` | แปลงคู่ชุด A+B เป็นปริมาตรสุรา (30,000 ลิตร/คู่) |
| `calc_drums` | `(kg) -> f64` | แปลงน้ำหนัก kg เป็นจำนวนถัง (25 kg/ถัง) |
| `calc_boxes_ceil` | `(set_b_count) -> i32` | คำนวณจำนวนกล่องบรรจุชุดเล็ก (20 ชุด/กล่อง ปัดขึ้น) |
| `calc_days_remaining` | `(bottleneck_pairs, daily_rate) -> i32` | ประมาณการจำนวนวันที่สต๊อกพอใช้ |
| `allocate_fefo_js` | `(batches, sku, required_kg) -> Allocation[]` | ตัดสต๊อกแบบ FEFO (หมดอายุก่อนจ่ายก่อน) |

## การคอมไพล์ใหม่จากซอร์สโค้ด Rust
```powershell
winget install Rustlang.Rustup
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
.\build.ps1
```

> หมายเหตุ: ไฟล์ `index.html` ฝังไบนารี WebAssembly ที่ตรงกับ ABI นี้ไว้ภายในตัวแล้ว (`WASM_INLINE_B64`) จึงทำงานที่ความเร็ว WebAssembly ได้ทันทีโดยไม่ต้องเปิดเซิร์ฟเวอร์หรือคอมไพล์ก่อน และจะสลับไปโหลด `rust-core/pkg/flavour_core_bg.wasm` อัตโนมัติหากรันบน HTTP/HTTPS

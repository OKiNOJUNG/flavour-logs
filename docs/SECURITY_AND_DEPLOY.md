# คู่มือ Deploy ขึ้น GitHub + เชื่อมต่อ Firebase ("Flavour Logs") และมาตรการป้องกัน API รั่วไหล

เอกสารนี้รวบรวมขั้นตอนตั้งค่า production จริงให้ระบบทำงานบน **GitHub Pages + Cloud Firestore + Firebase Auth** อย่างปลอดภัย โดย **ไม่มีอีเมลแจ้งเตือนช่องโหว่จาก Google** และ **ไม่มี API Key หลุดใน Git History**

---

## 1. สถาปัตยกรรมความปลอดภัย (Anti-Leak & Zero Google Alert Design)

### 1.1 ป้องกัน API Key รั่วไหลบน GitHub (Zero Secrets in Git)
- `.gitignore` บล็อกไฟล์ `firebase-config.js`, `.env*`, `*serviceAccount*.json` ไม่ให้ถูก `git commit` เด็ดขาด
- โค้ด `index.html` ไม่มี `AIzaSy...` ฝังอยู่ในซอร์สโค้ด
- GitHub Actions (`.github/workflows/deploy.yml`) จะอ่าน JSON Config จาก **GitHub Repository Secret** (`FIREBASE_WEB_CONFIG_JSON`) และสร้างไฟล์ `_site/firebase-config.js` เฉพาะตอน Build Deploy เท่านั้น

### 1.2 ป้องกัน Google Cloud / Firebase แจ้งเตือนความปลอดภัยทางอีเมล
สาเหตุหลักที่ Google ส่งอีเมลเตือนความปลอดภัย และวิธีที่ระบบนี้ปิดช่องโหว่ไว้แล้ว:

| ประเภทอีเมลแจ้งเตือนจาก Google | มาตรการที่ตั้งค่าป้องกันไว้ใน Flavour Logs |
|---|---|
| **"Your Cloud Firestore database has insecure rules"** | ใช้ `firestore.rules` ที่บังคับยืนยันตัวตน (`request.auth != null`), แยกสิทธิ์ `staff` กับ `admin` ไม่ให้ `staff` แก้สูตร/เลื่อนสิทธิ์ตัวเอง, ตรวจชนิดและขอบเขตข้อมูลทุก Collection และปิด Default Deny (`allow read, write: if false`) |
| **"Unrestricted API Key / Exposed API Key"** | 1) ไม่เก็บ Key ใน Git Repo<br/>2) จำกัด **HTTP Referrer Restriction** ใน Google Cloud Console ให้รับเฉพาะโดเมน GitHub Pages (`https://<user>.github.io/*`), Firebase Hosting (`https://<project>.web.app/*`) และ `http://localhost:*/*`<br/>3) จำกัด **API Restrictions** ให้ใช้ได้เฉพาะ *Identity Toolkit API*, *Cloud Firestore API*, *Firebase Installations API*, *Token Service API* |
| **"Unauthorized Quota Drain / Bot Abuse"** | เปิดใช้งาน **Firebase App Check (reCAPTCHA v3)** ใน Firebase Console และปิดการสมัครสมาชิกสาธารณะ (สร้างเฉพาะบัญชี `staff` และ `admin`) |
| **"Unexpected Usage / Quota Limit Approaching"** | หน้า **Admin Panel** มี **Firebase Spark Plan Monitor** แสดงยอด Reads/Writes/Deletes/Storage/Egress รายวัน-รายเดือนแบบเรียลไทม์ พร้อมแนะนำเปิด **Google Cloud Billing / Quota Alert** ที่ 50%, 80%, 95% |

---

## 2. ขั้นตอนติดตั้งเครื่องมือและ Deploy อัตโนมัติ (1 คำสั่ง)

เนื่องจากเครื่องปัจจุบันยังไม่มี `git`, `gh` (GitHub CLI) และ `node` (สำหรับ `firebase-tools`) ติดตั้งอยู่ ให้ติดตั้งครั้งเดียวแล้วรันสคริปต์:

```powershell
# 1) ติดตั้ง Git, GitHub CLI และ Node.js LTS
winget install Git.Git GitHub.cli OpenJS.NodeJS.LTS

# 2) ปิดแล้วเปิด PowerShell ใหม่ จากนั้นล็อกอิน GitHub
gh auth login

# 3) รันสคริปต์ Deploy อัตโนมัติ (สร้าง Repo, สร้าง Firebase Project "Flavour Logs", Deploy Rules + Hosting)
cd c:\Users\i1020025\Desktop\Flavour
powershell -ExecutionPolicy Bypass -File .\scripts\deploy-setup.ps1 -GithubRepo "flavour-logs" -FirebaseProjectId "flavour-logs"
```

> หมายเหตุ: หากชื่อ Project ID `flavour-logs` ถูกใช้งานแล้วบน Google Cloud ให้ต่อท้ายด้วยรหัสเฉพาะ เช่น `-FirebaseProjectId "flavour-logs-ktd01"` (ชื่อแสดงผล Display Name ยังคงเป็น **"Flavour Logs"**)

---

## 3. การสร้างบัญชีผู้ใช้ `staff` และ `admin` บน Firebase Auth

ระบบ Login ใน `index.html` แปลงชื่อสั้นให้เป็นอีเมล Firebase Auth อัตโนมัติเพื่อให้ผู้ใช้พิมพ์แค่ ID สั้นๆ:
- พิมพ์ `staff` → ระบบใช้ `staff@flavourlogs.local` (รหัสผ่านเริ่มต้น `staff123`)
- พิมพ์ `admin` → ระบบใช้ `admin@flavourlogs.local` (รหัสผ่านเริ่มต้น `admin321`)

### ขั้นตอนใน Firebase Console:
1. ไปที่ **Authentication → Sign-in method** เปิดเฉพาะ **Email/Password** (ปิด Email link และปิด Anonymous)
2. ไปที่ **Authentication → Users → Add user**:
   - เพิ่ม `staff@flavourlogs.local` รหัสผ่าน `staff123` (คัดลอก `UID_STAFF`)
   - เพิ่ม `admin@flavourlogs.local` รหัสผ่าน `admin321` (คัดลอก `UID_ADMIN`)
3. ไปที่ **Firestore Database → Data** สร้าง Collection ชื่อ `users` เพิ่ม 2 Document:
   - Document ID = `UID_STAFF`: `{ "username": "staff", "role": "staff", "displayName": "เจ้าหน้าที่คลัง/ห้องผสม" }`
   - Document ID = `UID_ADMIN`: `{ "username": "admin", "role": "admin", "displayName": "ผู้ดูแลระบบ Flavour Logs" }`
4. ไปที่ **Authentication → Settings → Authorized domains** เพิ่มโดเมน GitHub Pages ของคุณ (`<username>.github.io`)

---

## 4. ขีดจำกัด Firebase Spark Plan (ฟรี) ที่ระบบติดตามให้ในหน้า Admin

| ทรัพยากร (Spark Plan Free) | โควตาฟรี | การคำนวณในหน้า Admin |
|---|---|---|
| Cloud Firestore Reads | **50,000 ครั้ง / วัน** (~1.5M / เดือน) | นับจริงทุกครั้งที่โหลด/ซิงก์ Collection พร้อมแถบสถานะคงเหลือ |
| Cloud Firestore Writes | **20,000 ครั้ง / วัน** (~600k / เดือน) | นับจริงทุกครั้งที่บันทึก Lot, ปรุงหัวเชื้อ, คืนบรรจุภัณฑ์, ตัวอย่าง |
| Cloud Firestore Deletes | **20,000 ครั้ง / วัน** (~600k / เดือน) | นับจริงทุกครั้งที่ยกเลิก/คืนสต๊อก |
| Cloud Firestore Storage | **1 GiB (1,024 MiB)** รวมทั้งหมด | วัดขนาดข้อมูลจริงเป็น KB/MB และประมาณจำนวนปีก่อนเต็ม |
| Network Egress | **10 GiB / เดือน** | ประมาณปริมาณข้อมูลรับ-ส่งรายเดือน |
| Firebase Authentication | **50,000 MAU / เดือน** | แสดงสถานะบัญชีผู้ใช้งานระบบ |

> ด้วยปริมาณธุรกรรมโรงงานจริง (~10–50 รายการ/วัน) แอป Flavour Logs ใช้โควตาต่ำกว่า **1% ของ Spark Plan ฟรี** ใช้งานได้ฟรีอย่างยั่งยืนโดยไม่เกินลิมิต

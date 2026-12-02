# Kasora — System & Frontend Architecture

## 1. Gaya Arsitektur

Kasora dibangun sebagai **modular monolith** di atas **Laravel for Rust (`laravel-rust 0.1.4`)** dengan frontend **React 19 + Inertia.js v3 + TypeScript (strict) + Tailwind CSS v4**. Pendekatan ini menjaga kecepatan pengembangan, konsistensi transaksi database ACID, dan kesederhanaan deployment tanpa kompleksitas *microservices* prematur.

### Batasan Tanggung Jawab (Layering)

| Layer | Lokasi | Tanggung Jawab |
| --- | --- | --- |
| **Routing & Middleware** | `src/routes/`, `src/http/middleware/` | Pemetaan URL, proteksi auth, resolusi workspace aktif, pemeriksaan izin dasar, dan shared props Inertia (`HandleInertiaRequests`). |
| **Resource Handlers** | `src/http/handlers/` | Handler tipis berbasis aksi CRUD standar (`index`, `create`, `store`, `show`, `edit`, `update`, `destroy`) atau sub-resource khusus (mis. `published_transactions`, `transaction_reversals`, `workspace_switches`). |
| **Input & Query Validation** | Inline di handler atau `src/rules/` | Struct `Valid<T>` (`#[laravel::input]`) dan `Query<T>` (`#[laravel::query]`), validasi tipe, batas nilai, dan otorisasi awal. |
| **Domain Actions / Services** | `src/actions/`, `src/services/` | Logika bisnis kompleks: posting transaksi atomik, pembuatan jurnal double-entry, rekonsiliasi saldo, kalkulasi anggaran, ekspor CSV, dan audit logging. |
| **Models & Policies** | `src/models/` | Model database, relasi, scope tenant, `#[policy]`, dan factory dalam satu file per domain model (sesuai konvensi `AGENTS.md`). |
| **Background & Scheduled** | `src/jobs/`, `src/events/`, `src/listeners/`, `src/console/` | Pengiriman email undangan/verifikasi, ekspor besar asinkron, dan notifikasi batas anggaran. |
| **Frontend (Inertia + React)** | `resources/js/pages/`, `resources/js/components/`, `resources/js/layouts/` | Antarmuka responsif mobile-first, komponen UI reusable berbasis shadcn/ui, chart Recharts, dan format tampilan `Intl`. |

## 2. Arsitektur Multi-Tenant & Isolasi Data

Kasora menggunakan model **shared-database, tenant-scoped** dengan `business_id` sebagai kunci isolasi utama pada seluruh entitas bisnis.

1. **Resolusi Workspace Aktif:**
   - Workspace aktif disimpan pada sesi terautentikasi (atau dipilih eksplisit melalui rute terotorisasi `workspace_switches`).
   - Setiap request terautentikasi memverifikasi keanggotaan `user_id` pada `business_members` dengan status aktif di server.
2. **Aturan Tanpa Kepercayaan Klien (*Zero Client Trust*):**
   - Server tidak pernah mempercayai `business_id` dari body/query request tanpa memverifikasi keanggotaan dan izin peran pengguna pada workspace tersebut.
   - Seluruh query akun, transaksi, kategori, kontak, jurnal, anggaran, lampiran, dan laporan **wajib** memfilter `business_id = active_business.id`.
3. **Lampiran Privat:**
   - File bukti transaksi disimpan di storage privat (`FILESYSTEM_DISK=local` atau S3-compatible privat di produksi) dan hanya disajikan melalui handler terotorisasi yang memverifikasi kepemilikan tenant.

## 3. Arsitektur Ledger & Integritas Keuangan

- **Ledger sebagai Sumber Kebenaran Tunggal:** Setiap transaksi berstatus `posted` menghasilkan satu `journal_entry` seimbang (`SUM(debit_minor) == SUM(credit_minor)`).
- **Saldo Akun:** Dihitung dari entri jurnal yang telah diposting atau dipelihara melalui proyeksi saldo transaksional di dalam transaksi database yang sama dengan penguncian baris (`SELECT ... FOR UPDATE`) untuk mencegah *race condition*.
- **Immutability & Reversal:** Jurnal yang sudah diposting bersifat *immutable*. Koreksi dilakukan melalui mekanisme *reversal* (jurnal pembalik yang mereferensikan `reversed_entry_id`) dan entri pengganti baru.
- **Idempotensi:** Operasi posting menggunakan `idempotency_key` / referensi unik per tenant untuk mencegah *double-submit*.
- **Representasi Moneter:** Seluruh nominal disimpan sebagai bilangan bulat satuan terkecil (`BIGINT` / `i64` di Rust), misalnya Rupiah tanpa desimal atau sen sesuai konfigurasi mata uang workspace (`minor_unit_scale`), tanpa `f32`/`f64`.

## 4. Arsitektur Frontend & Desain Responsif

- **Kontrak Visual:** Mengacu penuh pada `DESIGN.md` (disinkronkan dari `docs/desain.md`) dengan token semantik CSS variables (`canvas`, `surface`, `surface-muted`, `foreground`, `muted-foreground`, `border`, `primary`, `income`, `expense`, `warning`, `focus`) untuk mode terang, gelap, dan sistem.
- **App Shell Adaptif:**
  - **Mobile (`320px–767px`):** Top bar ringkas (switcher workspace + aksi kontekstual), konten satu kolom, daftar transaksi ringkas, form/sheet layar penuh, serta bottom navigation (`Ringkasan`, `Transaksi`, `Tambah`, `Anggaran`, `Lainnya`) yang menghormati `safe-area-inset-bottom` dan peran read-only.
  - **Tablet (`768px–1023px`):** Rail/drawer ringkas, KPI 2 kolom, tabel adaptif.
  - **Desktop (`1024px+`):** Sidebar tetap/collapsible (`248px` / `72px`), header kontekstual dengan breadcrumb dan theme switcher, serta grid KPI hingga 4 kolom.
- **Aksesibilitas & Performa:** Target WCAG 2.2 AA, fokus terlihat, `tabular-nums` untuk nominal dan tanggal, `prefers-reduced-motion`, dan tanpa *horizontal overflow* mulai `320px`.

# Kasora — Business Rules & Compliance

Dokumen ini mendefinisikan aturan bisnis yang tidak boleh dilanggar di backend maupun frontend.

## 1. Aturan Moneter, Mata Uang & Lokalisasi

- **Satuan Terkecil (`BIGINT` / `i64`):** Semua perhitungan dan penyimpanan uang dilakukan dalam bilangan bulat satuan terkecil (IDR tanpa pecahan sen dalam tampilan default, atau sesuai skala mata uang workspace). Dilarang menggunakan `f32`, `f64`, atau `number` JS untuk aritmetika moneter otoritatif.
- **Format Tampilan:** Gunakan `Intl.NumberFormat('id-ID', { style: 'currency', currency: workspace.currency })` dan `Intl.DateTimeFormat('id-ID', { timeZone: workspace.timezone })` hanya untuk tampilan.
- **Satu Mata Uang per Workspace (MVP):** Setiap transaksi dan akun dalam satu workspace menggunakan mata uang yang sama dengan konfigurasi `businesses.currency` (default `IDR`).

## 2. Aturan Double-Entry Bookkeeping

1. **Keseimbangan Jurnal:** Setiap `journal_entry` wajib memiliki minimal 2 `journal_lines` dan memenuhi:
   $$\sum \text{debit\_minor} = \sum \text{credit\_minor}$$
2. **Pemetaan Jurnal Standar:**
   - **Income (`income`):** Debit akun Kas/Bank (`Asset`), Kredit akun Pendapatan kategori (`Revenue`).
   - **Expense (`expense`):** Debit akun Beban kategori (`Expense`), Kredit akun Kas/Bank (`Asset`).
   - **Transfer (`transfer`):** Debit akun Kas/Bank tujuan (`Asset`), Kredit akun Kas/Bank sumber (`Asset`). Tidak menyentuh `Revenue` maupun `Expense`.
   - **Opening Balance:** Jika `opening_balance_minor > 0`, buat jurnal pembuka: Debit akun Kas/Bank (`Asset`), Kredit akun Ekuitas Saldo Awal (`Equity`).
3. **Immutability & Koreksi:**
   - Entri jurnal berstatus `posted` tidak boleh diubah atau dihapus.
   - Pembatalan transaksi `posted` dilakukan dengan membuat jurnal pembalik (`source_type = 'reversal'`, menukar debit/kredit) dan menandai transaksi asli sebagai `reversed`.

## 3. Aturan Transaksi & Integritas Operasional

- **Lifecycle Status:** `draft` -> `posted` -> `reversed`. Hanya transaksi `draft` yang boleh diedit atau dihapus.
- **Transfer Antar Akun:** `destination_account_id` wajib ada dan tidak boleh sama dengan `account_id`. Transfer tidak boleh dihitung sebagai pemasukan atau pengeluaran pada KPI maupun laporan laba/rugi.
- **Atomic Posting & Concurrency:** Proses posting transaksi, pembuatan `journal_entry`/`journal_lines`, pembaruan `current_balance_minor`, dan pencatatan `audit_logs` harus berada dalam satu transaksi database (`DB::transaction`) dengan proteksi `idempotency_key` untuk mencegah duplikasi akibat klik ganda atau retry jaringan.
- **Arsip Akun:** Akun yang sudah memiliki transaksi atau jurnal tidak boleh dihapus permanen; gunakan status `archived`.

## 4. Aturan Anggaran (Budgets)

- **Kalkulasi Aktual:** `actual_spending_minor` dihitung secara eksklusif dari transaksi bertipe `expense` berstatus `posted` pada kategori terkait dalam rentang `[start_date, end_date]` (tidak termasuk `draft`, `reversed`, atau `transfer`).
- **Metrik Turunan:**
  - `remaining_minor = planned_amount_minor - actual_spending_minor`
  - `utilization_pct = (actual_spending_minor / planned_amount_minor) * 100` (tangani `planned_amount_minor == 0` dengan aman).
  - Status & peringatan: Normal (`< 80%`), Mendekati Batas (`80%–100%`), Melebihi Anggaran (`> 100%`).

## 5. Aturan Laporan Keuangan

- **Sumber Tunggal:** Seluruh angka laporan harus dapat direkonsiliasi dengan `journal_lines` / transaksi `posted`.
- **Kejelasan Istilah:** Pisahkan secara eksplisit antara **Arus Kas Bersih (*Net Cash Flow*)** dan **Laba/Rugi Akuntansi (*Net Profit*)**. Jangan pernah melabeli arus kas bersih sebagai laba bersih.
- **Ekspor CSV:** Hanya pengguna dengan izin ekspor pada workspace aktif yang boleh mengunduh CSV, dan data ekspor wajib terisolasi ke `business_id` aktif.

## 6. Peran & Hak Akses (RBAC)

| Peran | Cakupan Izin Utama |
| --- | --- |
| **Owner** | Kontrol penuh workspace, manajemen tim & peran, penghapusan/arsip bisnis. Pemilik terakhir tidak boleh menurunkan peran dirinya sendiri tanpa mentransfer kepemilikan terlebih dahulu. |
| **Admin** | Manajemen operasional workspace, anggota (selain Owner), akun, transaksi, kategori, kontak, anggaran, laporan, ekspor. |
| **Accountant** | Kelola akun, chart of accounts, transaksi (buat/edit/post/reverse), kategori, kontak, anggaran, laporan, dan ekspor CSV. |
| **Staff** | Buat & edit draft transaksi, lihat akun/kategori/kontak (tanpa izin post/reverse atau ubah pengaturan bisnis, kecuali diizinkan). |
| **Viewer** | Akses baca (*read-only*) terhadap ringkasan, transaksi, dan laporan yang diizinkan; tombol aksi tulis (`Tambah`) disembunyikan di UI dan ditolak di server. |

*Penegakan izin wajib dilakukan di server (`#[policy]` / middleware / guard) pada setiap endpoint. Menyembunyikan tombol di frontend hanyalah UX, bukan mekanisme keamanan.*

# Kasora — Implementation Roadmap

Setiap fitur diimplementasikan sebagai **vertical slice** yang utuh (migrasi database + model/policy + handler/validasi + UI mobile/desktop + automated test `#[laravel::test]`).

## Fase 1 — Foundation & Application Shell
1. **Desain Sistem & Token Frontend**
   - Konfigurasi token warna (`canvas`, `surface`, `primary #047857`, dll.), light/dark/system theme tanpa flash, tipografi `Inter`/`Geist` dengan `tabular-nums`, dan aset logo/favicon dari `/asset/`.
2. **Autentikasi, Profil & Onboarding Bisnis**
   - Sign in, register, sign out, email verification, forgot/reset password, profil pengguna.
   - Alur onboarding bisnis pertama (`businesses`) + pembuatan `chart_of_accounts` default Indonesia & kategori default.
3. **Multi-Tenant Workspace & RBAC**
   - Pembuatan `roles`, `permissions`, `business_members`, switcher workspace aktif, undangan tim, serta proteksi last-owner dan uji isolasi tenant.
4. **App Shell Responsif (`DESIGN.md`)**
   - Desktop sidebar (`248px` / `72px`) + header kontekstual.
   - Mobile top bar + bottom navigation (`Ringkasan`, `Transaksi`, `Tambah`, `Anggaran`, `Lainnya`) dengan proteksi peran read-only dan `safe-area-inset`.

## Fase 2 — Financial Core & Double-Entry Ledger
1. **Chart of Accounts & Financial Accounts (`accounts`)**
   - CRUD akun (Kas, Bank, E-Wallet, Lainnya), jurnal saldo awal otomatis, dan mekanisme arsip akun.
2. **Categories & Contacts**
   - Manajemen kategori pemasukan/pengeluaran (terhubung ke CoA) dan kontak (pelanggan, pemasok, lainnya) beserta riwayat transaksi per kontak.
3. **Transactions & Ledger Engine**
   - Buat draft, edit draft, post transaksi (income, expense, transfer) secara atomik dengan `idempotency_key`, pembuatan `journal_entries` & `journal_lines`, serta `audit_logs`.
   - Mekanisme *reversal* untuk transaksi `posted`, unggah bukti lampiran privat, filter/pencarian/paginasi, dan ekspor CSV.

## Fase 3 — MVP Completion (Dashboard, Budgets, Reports, Landing)
1. **Dashboard Real-Time**
   - KPI (Total Saldo Likuid, Arus Masuk, Arus Keluar, Arus Kas Bersih), chart Recharts (arus kas bulanan, tren, breakdown kategori), progres anggaran, transaksi terbaru, serta state loading/empty/error.
2. **Budget Management**
   - Anggaran bulanan & kustom per kategori, kalkulasi aktual dari transaksi `posted`, progress bar, dan indikator peringatan (`80%` / `>100%`).
3. **Financial Reports & Print/CSV**
   - Cash flow summary, income & expense, expense/income by category, account balance, transaction history, budget vs actual, perbandingan periode sebelumnya, dan layout siap cetak.
4. **Public Landing Page & Lokalisasi (`id-ID` / `en`)**
   - Halaman marketing jujur (*product-led hero*, preview produk berlabel demo, fitur, use case, FAQ, CTA) dengan aset `/asset/brand/kasora-logo-horizontal.png`, plus pengisian seeder *Kasora Creative Studio* khusus dev.
5. **Release Gate QA**
   - Pengujian lintas viewport (`320px` s/d `1920px`), light/dark, keyboard-only, `cargo test`, `cargo clippy`, `npm run types:check`, `npm run check`, `npm run build`.

## Fase 4 — Business Expansion *(Pasca-MVP)*
- Invoice & item tagihan (AR), Supplier Bills (AP), transaksi berulang, laporan akuntansi formal (Laba Rugi, Neraca, Neraca Saldo, Buku Besar), penutupan periode, dan alur persetujuan.

## Fase 5 — SaaS Expansion *(Pasca-MVP)*
- Paket langganan & billing, integrasi mutasi bank, analitik lanjutan, dan *AI-assisted financial insights*.

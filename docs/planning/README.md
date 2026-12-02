# Kasora — Planning & Architecture Index

Dokumen di dalam `docs/planning/` adalah cetak biru teknis dan operasional untuk pengembangan **Kasora** (*Business Financial Management SaaS* untuk UMKM Indonesia), disusun berdasarkan kontrak produk pada [plan.md](../plan.md), kontrak desain pada [desain.md](../desain.md), skill UI/UX pada [skill.md](../skill.md), dan audit skill lokal pada [ui-skill-audit.md](../ui-skill-audit.md).

## Daftar Dokumen Perencanaan

| Dokumen | Fokus |
| --- | --- |
| [architecture.md](./architecture.md) | Arsitektur modular monolith di Laravel for Rust (`0.1.4`), isolasi multi-tenant, engine akuntansi double-entry, dan arsitektur frontend Inertia + React + Tailwind v4. |
| [database.md](./database.md) | Skema PostgreSQL ternormalisasi untuk 16 entitas inti, tipe moneter `BIGINT` (minor units), constraint integritas tenant, indeks, dan strategi migrasi forward-only. |
| [business-rules.md](./business-rules.md) | Aturan domain keuangan (double-entry, transfer, reversal, anggaran, laporan kas vs akrual), RBAC 5 peran, keamanan, dan lokalisasi `id-ID` / `IDR`. |
| [roadmap.md](./roadmap.md) | Peta jalan implementasi berbasis *vertical slice* (Fase 1–5) lengkap dengan cakupan DB, backend, frontend, dan kriteria penerimaan pengujian. |
| [progress.md](./progress.md) | Pelacak status milestone, inventaris aset, hasil audit skill/paket lokal, dan daftar tugas berikutnya. |

## Baseline Repositori Saat Ini

- **Backend:** `laravel-rust = "0.1"` (`0.1.4` terpasang dengan fitur `database-postgres`, `redis`, `sqs`), `tokio`, `serde`, `thiserror`, `tracing`.
- **Frontend:** `react@19.3.0`, `@inertiajs/react@^3.8.0`, `tailwindcss@4.3.3`, `typescript@^5.9.3`, `vite-plus@1.8.0`.
- **Status Implementasi Awal:** Starter kit Laravel for Rust (`User` model, `welcome` handler, migrasi dasar `users`, `cache`, `jobs`). Belum ada modul bisnis Kasora yang diimplementasikan.
- **Konfigurasi Lokal:** `APP_URL=http://localhost:8001`, `SERVER_PORT=8001`, PostgreSQL (`kasora`), `INERTIA_SSR=false`.

## Inventaris Aset Merek (`public/asset/`)

Aset visual Kasora telah dirapikan ke dalam tiga folder terstruktur di `public/asset/`:

| Path Publik | Dimensi | Format / Alpha | Kegunaan |
| --- | --- | --- | --- |
| `/asset/brand/kasora-icon.png` | 575×575 | PNG (transparan) | App icon utama dengan gradasi emerald halus. |
| `/asset/brand/kasora-icon-flat.png` | 1254×1254 | PNG (transparan) | App icon vektor flat untuk UI kecil, badge, dan sumber favicon. |
| `/asset/brand/kasora-logo-full.png` | 2172×724 | PNG (transparan) | Logo lengkap dengan tagline (*Manage cash. Grow smarter.*) dan margin aman. |
| `/asset/brand/kasora-logo-full-tight.png` | 1985×570 | PNG (transparan) | Varian logo lengkap cropped rapat. |
| `/asset/brand/kasora-logo-horizontal.png` | 2000×570 | PNG (transparan) | Logo horizontal (icon + wordmark) untuk navbar/sidebar/auth. |
| `/asset/brand/kasora-wordmark.png` | 1380×320 | PNG (transparan) | Wordmark `kasora.` untuk header minimal. |
| `/asset/icons/favicon-16.png`, `favicon-32.png` | 16×16, 32×32 | PNG (transparan) | Favicon browser standar. |
| `/asset/icons/apple-touch-icon.png` | 180×180 | PNG (transparan) | Ikon home screen iOS. |
| `/asset/icons/icon-192.png`, `icon-512.png` | 192×192, 512×512 | PNG (transparan) | Ikon web manifest / PWA. |
| `/asset/archive/*` | Beragam | PNG (non-transparan) | Konsep awal (`concept-*.png`) dan slide presentasi (`brand-presentation.png`). |

## Ringkasan Audit Skill & Paket UI Lokal

| Item | Status | Bukti Lokal |
| --- | --- | --- |
| `ui-ux-pro-max` | FOUND | `~/.agents/skills/ui-ux-pro-max/SKILL.md` & `~/.gemini/config/skills/ui-ux-pro-max/SKILL.md` |
| `gemini-frontend-design` | FOUND | `~/.agents/skills/gemini-frontend-design/SKILL.md` |
| `impeccable` | FOUND | `~/.agents/skills/impeccable/SKILL.md` & `~/.gemini/config/skills/impeccable/SKILL.md` |
| `baseline-ui` | FOUND | `~/.agents/skills/baseline-ui/SKILL.md` & `~/.gemini/config/skills/baseline-ui/SKILL.md` |
| `antislop` (+ sub-skills) | FOUND | `~/.agents/skills/antislop/SKILL.md` & `~/.gemini/config/skills/antislop/SKILL.md` |
| `framer-motion` (skill) | FOUND | `~/.gemini/config/skills/framer-motion/SKILL.md` |
| `shadcn` (skill) | FOUND | `~/.agents/skills/shadcn/SKILL.md` |
| `kasora-ui-ux` | FOUND (disinkronkan) | `.agents/skills/kasora-ui-ux/SKILL.md` (disalin dari `docs/skill.md`) |
| `lucide-react`, `recharts`, `motion`, `shadcn/ui` (npm) | MISSING (belum diinstal) | Belum tercantum di `package.json`; diinstal saat implementasi UI Fase 1/3 sesuai persetujuan. |

# Kasora — Database Schema & Migration Plan

Semua migrasi dikelola secara *forward-only* di `database/migrations/` menggunakan PostgreSQL. Seluruh nilai uang disimpan sebagai `BIGINT` (`i64`) dalam satuan terkecil (*minor units*), dan seluruh tabel milik tenant menyertakan `business_id` dengan indeks komposit dan batasan integritas.

## 1. Konvensi Skema Global

- **Primary Key:** `BIGINT GENERATED ALWAYS AS IDENTITY` (atau UUIDv7 sesuai konvensi model `laravel-rust` yang terverifikasi pada starter kit).
- **Timestamps:** `TIMESTAMPTZ` (`created_at`, `updated_at`) dalam UTC; konversi tampilan ke `Asia/Jakarta` (atau timezone bisnis) dilakukan di layer presentasi.
- **Soft Archive:** Entitas dengan riwayat keuangan (`accounts`, `categories`, `contacts`, `businesses`) menggunakan `archived_at TIMESTAMPTZ NULL`, bukan penghapusan fisik.
- **Uang:** Kolom `*_minor BIGINT NOT NULL` dengan `CHECK` constraint non-negatif bila relevan.

## 2. Entitas Inti (16 Tabel MVP + Pivot RBAC)

### A. Identitas, Workspace & RBAC

1. **`users`** *(sudah ada di migrasi dasar, diperluas bila perlu)*
   - `id`, `name`, `email` (unique), `email_verified_at`, `password`, `remember_token`, `locale` (default `'id-ID'`), `timestamps`.
2. **`businesses`**
   - `id`, `name`, `slug` (unique), `business_type`, `industry`, `currency` (default `'IDR'`), `timezone` (default `'Asia/Jakarta'`), `logo_path` (nullable), `owner_id` (FK -> `users.id`), `archived_at`, `timestamps`.
3. **`roles`**
   - `id`, `business_id` (nullable untuk peran sistem default), `name` (`owner`, `admin`, `accountant`, `staff`, `viewer`), `label`, `is_system` (`BOOLEAN`), `timestamps`.
   - Unique: `(business_id, name)`.
4. **`permissions`**
   - `id`, `key` (unique, mis. `transactions.create`, `transactions.post`, `reports.export`), `description`, `timestamps`.
5. **`role_permissions`**
   - `role_id` (FK -> `roles.id`), `permission_id` (FK -> `permissions.id`), PK `(role_id, permission_id)`.
6. **`business_members`**
   - `id`, `business_id` (FK -> `businesses.id`), `user_id` (FK -> `users.id`, nullable saat undangan pending via email), `invited_email` (nullable), `role_id` (FK -> `roles.id`), `status` (`invited`, `active`, `suspended`), `invitation_token` (hashed, nullable), `joined_at`, `timestamps`.
   - Unique: `(business_id, user_id)` (partial where `user_id IS NOT NULL`).

### B. Akuntansi & Keuangan Inti

7. **`chart_of_accounts`**
   - `id`, `business_id` (FK -> `businesses.id`), `code` (mis. `1101`, `4100`, `5100`), `name`, `classification` (`asset`, `liability`, `equity`, `revenue`, `expense`), `is_system` (`BOOLEAN`), `archived_at`, `timestamps`.
   - Unique: `(business_id, code)`.
8. **`accounts`** *(Akun Kas, Bank, E-Wallet)*
   - `id`, `business_id` (FK -> `businesses.id`), `chart_of_account_id` (FK -> `chart_of_accounts.id`), `name`, `account_type` (`cash`, `bank`, `ewallet`, `other`), `currency` (default `'IDR'`), `opening_balance_minor` (`BIGINT`), `opening_balance_date` (`DATE`), `current_balance_minor` (`BIGINT`, proyeksi rekonsiliasi dari ledger), `account_number` (nullable), `institution_name` (nullable), `description` (nullable), `status` (`active`, `archived`), `archived_at`, `timestamps`.
   - Index: `(business_id, status)`.
9. **`categories`**
   - `id`, `business_id` (FK -> `businesses.id`), `chart_of_account_id` (FK -> `chart_of_accounts.id`), `name`, `kind` (`income`, `expense`), `icon` (nullable), `color` (nullable), `is_default` (`BOOLEAN`), `archived_at`, `timestamps`.
   - Unique: `(business_id, kind, name)`.
10. **`contacts`**
    - `id`, `business_id` (FK -> `businesses.id`), `contact_type` (`customer`, `supplier`, `other`), `name`, `email` (nullable), `phone` (nullable), `company` (nullable), `address` (nullable), `notes` (nullable), `archived_at`, `timestamps`.
    - Index: `(business_id, contact_type, name)`.

### C. Transaksi & Buku Besar (Double-Entry)

11. **`transactions`**
    - `id`, `business_id` (FK -> `businesses.id`), `reference` (unique per `business_id`), `transaction_type` (`income`, `expense`, `transfer`), `account_id` (FK -> `accounts.id`), `destination_account_id` (FK -> `accounts.id`, nullable, wajib jika `transfer`), `category_id` (FK -> `categories.id`, nullable untuk transfer), `contact_id` (FK -> `contacts.id`, nullable), `amount_minor` (`BIGINT NOT NULL CHECK (amount_minor > 0)`), `currency` (CHAR(3)), `transaction_date` (`DATE NOT NULL`), `description`, `notes` (nullable), `status` (`draft`, `posted`, `reversed`), `idempotency_key` (nullable), `posted_at` (nullable), `reversed_at` (nullable), `created_by` (FK -> `users.id`), `updated_by` (FK -> `users.id`), `timestamps`.
    - Unique: `(business_id, reference)`, `(business_id, idempotency_key)` (partial where not null).
    - Index: `(business_id, transaction_date DESC, status)`.
12. **`journal_entries`**
    - `id`, `business_id` (FK -> `businesses.id`), `entry_number` (unique per `business_id`), `source_type` (`opening_balance`, `transaction`, `reversal`, `adjustment`), `source_id` (nullable), `reversed_entry_id` (FK -> `journal_entries.id`, nullable), `posting_date` (`DATE NOT NULL`), `description`, `status` (`posted`, `reversed`), `created_by` (FK -> `users.id`), `created_at` (`TIMESTAMPTZ`).
    - Index: `(business_id, posting_date DESC)`.
13. **`journal_lines`**
    - `id`, `business_id` (FK -> `businesses.id`), `journal_entry_id` (FK -> `journal_entries.id`), `chart_of_account_id` (FK -> `chart_of_accounts.id`), `account_id` (FK -> `accounts.id`, nullable), `debit_minor` (`BIGINT NOT NULL DEFAULT 0 CHECK (debit_minor >= 0)`), `credit_minor` (`BIGINT NOT NULL DEFAULT 0 CHECK (credit_minor >= 0)`), `memo` (nullable), `created_at` (`TIMESTAMPTZ`).
    - Constraint: `(debit_minor > 0 AND credit_minor = 0) OR (credit_minor > 0 AND debit_minor = 0)`.
    - Index: `(business_id, journal_entry_id)`, `(business_id, chart_of_account_id)`.

### D. Anggaran, Lampiran & Audit

14. **`budgets`**
    - `id`, `business_id` (FK -> `businesses.id`), `name`, `period_type` (`monthly`, `custom`), `start_date` (`DATE`), `end_date` (`DATE`), `status` (`active`, `archived`), `created_by` (FK -> `users.id`), `timestamps`.
    - Constraint: `end_date >= start_date`.
15. **`budget_items`**
    - `id`, `business_id` (FK -> `businesses.id`), `budget_id` (FK -> `budgets.id` ON DELETE CASCADE), `category_id` (FK -> `categories.id`), `planned_amount_minor` (`BIGINT NOT NULL CHECK (planned_amount_minor >= 0)`), `timestamps`.
    - Unique: `(budget_id, category_id)`.
16. **`attachments`**
    - `id`, `business_id` (FK -> `businesses.id`), `attachable_type` (mis. `'transaction'`), `attachable_id` (`BIGINT`), `disk`, `storage_path`, `original_filename`, `mime_type`, `size_bytes` (`BIGINT`), `uploaded_by` (FK -> `users.id`), `created_at` (`TIMESTAMPTZ`).
    - Index: `(business_id, attachable_type, attachable_id)`.
17. **`audit_logs`**
    - `id`, `business_id` (FK -> `businesses.id`), `actor_id` (FK -> `users.id`, nullable), `action` (mis. `transaction.posted`, `transaction.reversed`, `member.role_updated`), `subject_type`, `subject_id`, `metadata` (`JSONB`), `ip_address` (nullable), `created_at` (`TIMESTAMPTZ`).
    - Index: `(business_id, created_at DESC)`.

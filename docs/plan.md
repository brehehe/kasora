# KASORA — Business Financial Management SaaS

## 1. Role and Objective

Act as a senior Rust software architect, full-stack engineer, database architect, financial systems engineer, security engineer, and professional UI/UX designer.

Build a modern, secure, scalable, and maintainable financial management SaaS application named **Kasora**.

Kasora is an all-in-one digital financial management platform that helps businesses record transactions, manage financial accounts, control cash flow, manage budgets, and understand their financial performance through actionable reports and analytics.

The application targets small and medium businesses, freelancers, startups, digital agencies, online stores, and professional service businesses.

Product name: Kasora

Tagline: Take Control of Your Business Finances.

## 2. Mandatory Technology Stack

Use the following technology stack:

- Latest official Laravel Rust framework compatible with the installed project.
- Rust stable, meeting the framework's minimum version requirement.
- React.
- Inertia.js.
- TypeScript with strict mode.
- Tailwind CSS.
- shadcn/ui.
- Lucide React.
- Recharts.
- PostgreSQL.
- Vite Plus.
- Redis or Valkey when required.
- Laravel Rust native authentication, authorization, validation, database, queues, and testing features whenever supported.

Official framework documentation:

https://laravel.com/rust/docs/installation

https://laravel.com/rust/docs

### Critical Framework Requirements

Laravel Rust is not Laravel PHP.

Do not generate PHP code, Blade templates, PHP Artisan commands, Composer packages, or assume Laravel PHP APIs exist in Laravel Rust.

Before writing implementation code:

- Inspect the existing repository.
- Read Cargo.toml, Cargo.lock, package.json, README.md, AGENTS.md, and existing agent skills when available.
- Understand the installed Laravel Rust version and project conventions.
- Read relevant official Laravel Rust documentation.
- Inspect actual framework APIs and signatures.
- Preserve existing framework conventions and directory structure.
- Never hallucinate framework methods, macros, packages, or command-line commands.
- Verify third-party dependency compatibility.
- Pin and lock dependencies because the framework is currently in beta.
- Reuse existing starter-kit functionality rather than unnecessarily replacing it.

If a required framework feature is unavailable, implement a small, well-tested Rust-compatible alternative and document the decision.

## 3. Application Architecture

Use a modular monolith architecture with clear domain boundaries.

Separate the following responsibilities:

- HTTP routing and handlers.
- Request validation.
- Authentication and authorization.
- Domain models.
- Business logic and application services.
- Database queries and persistence.
- Financial calculations.
- Background jobs.
- Events and notifications.
- Presentation and reusable frontend components.

Use repositories only when they provide meaningful abstraction. Avoid unnecessary enterprise patterns, excessive abstraction, and premature microservices.

Keep request handlers lightweight and move complex financial operations into dedicated services.

## 4. Multi-Tenant Business Workspace

Implement shared-database multi-tenancy with strict business-level data isolation.

A user can:

- Create a business workspace.
- Join multiple business workspaces.
- Switch between workspaces.
- Invite team members.
- Manage workspace information.
- Assign roles and permissions.
- Configure business currency and timezone.

Every tenant-owned operation must verify workspace membership and permissions on the server.

Never trust a client-provided business identifier without authorization.

Prevent cross-tenant reads, writes, exports, search results, file access, and background job execution.

Include automated tenant isolation tests.

## 5. Authentication and Onboarding

Implement:

- Sign in.
- Registration.
- Sign out.
- Email verification.
- Forgot password.
- Reset password.
- Secure session management.
- User profile.
- Password management.
- Business onboarding.
- Workspace selection.
- Team invitation acceptance.

After registration, guide the user through creating their first business.

Business onboarding fields:

- Business name.
- Business type.
- Industry.
- Currency.
- Timezone.
- Optional business logo.

Default currency: IDR.

Default locale: id-ID.

Default timezone: Asia/Jakarta.

Support Bahasa Indonesia and English using a maintainable localization system.

## 6. Dashboard Module

Create a professional financial dashboard displaying real data from the database.

Key performance indicators:

- Total liquid account balance.
- Total cash inflow.
- Total cash outflow.
- Net cash flow.
- Income and expenses comparison.
- Budget utilization.
- Recent transactions.

Dashboard visualizations:

- Monthly cash flow bar chart.
- Income and expense trend chart.
- Expense breakdown by category.
- Financial account balance distribution.
- Budget progress indicators.

Provide date range filters, comparison with previous periods, quick actions, loading states, empty states, and error states.

Never use hardcoded production dashboard metrics.

## 7. Financial Accounts Module

Allow users to manage:

- Cash accounts.
- Bank accounts.
- Digital wallets.
- Other financial accounts.

Each account should support:

- Account name.
- Account type.
- Currency.
- Opening balance.
- Opening balance date.
- Optional account number.
- Institution name.
- Description.
- Status.
- Associated chart of accounts entry.

Account balances must be calculated from valid posted ledger entries or a transactionally maintained and reconcilable balance projection.

Archive accounts with financial history instead of deleting them.

## 8. Transactions Module

Support:

- Income.
- Expense.
- Transfer between financial accounts.

Transaction fields:

- Business ID.
- Transaction reference.
- Transaction type.
- Account.
- Destination account when transferring.
- Category.
- Contact.
- Amount.
- Currency.
- Transaction date.
- Description.
- Notes.
- Attachment.
- Status.
- Created by.
- Updated by.
- Timestamps.

Implement:

- Create transactions.
- View transaction details.
- Edit draft transactions.
- Post transactions.
- Reverse posted transactions.
- Search and filtering.
- Date range filtering.
- Pagination.
- Sorting.
- CSV export.
- Receipt attachment.
- Confirmation dialogs.

Account transfers must not increase reported business income or expenses.

All posting operations must be atomic and protected against duplicate submissions and concurrent balance inconsistencies.

## 9. Accounting Foundation

Implement a reliable double-entry bookkeeping foundation from the beginning.

Include:

- Chart of accounts.
- Journal entries.
- Journal lines.
- Debit and credit amounts.
- Posting dates.
- Source transaction references.
- Reversal references.
- Financial period handling.

Support standard account classifications:

- Assets.
- Liabilities.
- Equity.
- Revenue.
- Expenses.

Every posted journal must balance.

Every journal line must belong to the correct tenant.

Opening balances must be represented by valid journal entries.

Posted journal entries must be immutable. Corrections must use reversal and replacement or explicit adjustment journals.

Use the accounting ledger as the canonical financial source of truth. Avoid independent mutable transaction and ledger records that can become inconsistent.

Distinguish cash flow from accounting profit. Never label net cash flow as net profit.

## 10. Categories and Contacts

Create transaction category management with:

- Income categories.
- Expense categories.
- Default business categories.
- Custom categories.
- Category icons and colors.
- Active and archived status.
- Appropriate ledger account mappings.

Create contact management supporting:

- Customers.
- Suppliers.
- Other business contacts.

Contact fields should include name, email, phone number, company, address, notes, and contact type.

Display relevant transaction history for each contact.

## 11. Budget Management

Implement monthly and custom-period budgets.

Features:

- Budget name.
- Start date and end date.
- Category allocation.
- Planned amount.
- Actual spending.
- Remaining budget.
- Utilization percentage.
- Budget status.
- Overspending alerts.

Calculate budget utilization using valid posted expenses associated with the selected categories and budget period.

Support budget progress bars, category breakdowns, and budget versus actual reports.

## 12. Financial Reports

Implement the following MVP reports:

- Cash flow summary.
- Income and expense report.
- Expense by category.
- Income by category.
- Account balance report.
- Transaction history.
- Budget versus actual report.

Include:

- Date range filters.
- Account filters.
- Category filters.
- Previous-period comparisons.
- CSV export.
- Print-friendly layouts.

Ensure all financial reports reconcile with posted ledger entries.

Add formal profit and loss statements, balance sheets, trial balance, and general ledger views in the next development phase.

Clearly distinguish cash-basis summaries from accrual-basis accounting reports.

## 13. Roles and Permissions

Implement role-based access control.

Default roles:

- Owner.
- Admin.
- Accountant.
- Staff.
- Viewer.

Enforce permissions at the server level for every relevant action.

Hiding frontend buttons is not sufficient authorization.

Ensure the last workspace owner cannot accidentally remove their own ownership without transferring it.

## 14. Future Modules

Prepare extensible architecture for:

- Invoices and invoice items.
- Partial and full invoice payments.
- Accounts receivable.
- Supplier bills.
- Accounts payable.
- Recurring transactions.
- Financial goals.
- Financial period closing.
- Approval workflows.
- Bank reconciliation.
- Subscription billing.
- AI financial insights.
- Bank integrations.

Do not implement unfinished or fake versions of these modules in the MVP.

Do not expose non-functional navigation items.

## 15. Database Requirements

Design normalized PostgreSQL schemas for the required domains.

Core entities:

- users
- businesses
- business_members
- roles
- permissions
- accounts
- categories
- contacts
- transactions
- chart_of_accounts
- journal_entries
- journal_lines
- budgets
- budget_items
- attachments
- audit_logs

Add future module tables only when implementing their corresponding functionality.

Use appropriate:

- Primary keys.
- Foreign keys.
- Tenant-scoped unique constraints.
- Composite tenant-aware relationships.
- Database indexes.
- Check constraints.
- Migration files.
- Timestamps.
- Archive mechanisms.
- Transaction boundaries.

Use integer minor-unit amounts or fixed-precision decimal values for money.

Never use f32, f64, or JavaScript floating-point arithmetic as the authoritative representation of money.

Use one currency per workspace in the MVP. Design future currency extensions without prematurely implementing foreign exchange.

## 16. UI/UX Design System

Create a premium, modern, minimalist financial SaaS experience.

Visual direction:

- Clean and professional.
- Enterprise-ready.
- Minimal decoration.
- Consistent spacing.
- Excellent typography.
- Accessible interactions.
- High-quality data visualization.
- Responsive desktop, tablet, and mobile layouts.

Color palette:

- Primary: #047857.
- Primary dark: #064E3B.
- Main text: #0F172A.
- Muted text: #64748B.
- Light background: #F8FAFC.
- Success: #10B981.
- Warning: #F59E0B.
- Danger: #EF4444.

Use Inter or Geist typography.

Use design tokens and CSS variables instead of scattering hardcoded colors across components.

Support light mode, dark mode, and system theme.

Avoid excessive gradients, oversized headings, unnecessary animations, and generic AI-generated dashboard styling.

## 17. Application Layout

Create a consistent authenticated application shell.

Sidebar navigation:

- Overview
- Transactions
- Accounts
- Categories
- Contacts
- Budgets
- Reports
- Settings

Settings navigation:

- My profile.
- Business profile.
- Team members.
- Roles and permissions.
- Preferences.
- Security.

Header:

- Workspace switcher.
- Breadcrumb navigation.
- Global quick actions.
- Notification dropdown when functional.
- User profile dropdown.
- Theme switcher.

Create reusable components for:

- Page headers.
- KPI cards.
- Data tables.
- Data table filters.
- Currency inputs.
- Date pickers.
- Status badges.
- Form fields.
- Dialogs.
- Dropdown menus.
- Empty states.
- Skeleton loaders.
- Confirmation dialogs.
- Toast notifications.
- Financial charts.
- Pagination.

Use accessible labels, keyboard navigation, visible focus states, appropriate contrast, and semantic HTML.

## 18. Public Landing Page

Build a professional Kasora marketing website containing:

- Navigation.
- Hero section.
- Product value proposition.
- Dashboard product preview.
- Feature overview.
- Target business use cases.
- Pricing section.
- Frequently asked questions.
- Call to action.
- Footer.
- Sign-in and registration links.

Suggested marketing headline:

"Your business finances, beautifully organized."

Indonesian version:

"Kelola keuangan bisnis dengan lebih mudah, terarah, dan terintegrasi."

Pricing is initially configurable marketing content. Do not pretend paid subscriptions are operational until billing integration is implemented and tested.

## 19. Security Requirements

Implement security by default.

Requirements:

- Secure password hashing.
- CSRF protection.
- Session security.
- Server-side input validation.
- Tenant-aware authorization.
- Rate limiting.
- Safe parameterized database queries.
- Secure private file uploads.
- Attachment size and content validation.
- Protection against unauthorized object access.
- Audit logging for critical operations.
- Idempotent financial posting.
- Safe error handling.
- Environment-based configuration.
- Secret management.

Do not expose passwords, session tokens, database credentials, or sensitive financial information in logs or frontend responses.

Do not disable security mechanisms to make development easier.

## 20. Testing and Quality Assurance

Write automated tests for:

- Authentication.
- Business onboarding.
- Workspace membership.
- Tenant isolation.
- Role permissions.
- Account management.
- Income transactions.
- Expense transactions.
- Account transfers.
- Journal balancing.
- Duplicate transaction prevention.
- Concurrent financial operations.
- Transaction rollback.
- Journal reversals.
- Budget calculations.
- Financial report calculations.
- CSV export authorization.

Use the actual installed Laravel Rust testing tools.

Run Rust formatting, compilation checks, appropriate lint checks, automated tests, frontend type checking, and production frontend builds.

Do not claim implementation is complete if critical tests fail.

## 21. Development Data

Provide realistic Indonesian business seed data.

Example workspace:

- Name: Kasora Creative Studio.
- Industry: Digital Agency.
- Currency: IDR.

Include realistic financial accounts, income categories, expense categories, clients, suppliers, transactions, journal entries, and budgets.

Seed data must reconcile correctly with account balances and financial reports.

Never automatically seed demo data into production.

## 22. Implementation Roadmap

Phase 1 — Foundation:

- Inspect repository and documentation.
- Establish project structure.
- Configure database.
- Build authentication and onboarding.
- Implement workspace isolation and role permissions.
- Build application layout and reusable UI components.

Phase 2 — Financial Core:

- Financial accounts.
- Chart of accounts.
- Accounting ledger.
- Categories.
- Contacts.
- Transactions.
- Financial validation.
- Audit logs.

Phase 3 — MVP Completion:

- Dashboard.
- Budgets.
- Financial reports.
- CSV exports.
- Settings.
- Public landing page.
- Localization.
- Responsive design.
- Integration testing.

Phase 4 — Business Expansion:

- Invoices.
- Bills.
- Recurring transactions.
- Advanced accounting reports.
- Approval workflows.

Phase 5 — SaaS Expansion:

- Subscription plans and billing.
- Bank integrations.
- Advanced analytics.
- AI-assisted financial insights.

## 23. Coding Agent Workflow

Do not only provide explanations or code snippets.

Work directly in the existing repository when repository access is available.

Before implementation:

1. Inspect the current project and framework.
2. Identify existing functionality and constraints.
3. Create a concise implementation plan.
4. Document architectural decisions.
5. Define acceptance criteria.
6. Start implementing Phase 1.

Create and maintain:

- README.md.
- AGENTS.md, without overwriting existing framework guidance.
- docs/architecture.md.
- docs/database.md.
- docs/business-rules.md.
- docs/roadmap.md.
- docs/progress.md.

Preserve existing working functionality.

Avoid unrelated changes.

Implement one complete, testable vertical slice at a time.

Each implemented feature must include its database changes, backend logic, authorization, frontend interface, validation, and automated tests.

After each milestone, report:

- Completed functionality.
- Modified files.
- Database migrations.
- Tests executed and their actual results.
- Known limitations.
- Remaining tasks.

Do not invent successful test results.

Do not use mock data as a replacement for working backend functionality.

## 24. Final Acceptance Criteria

Kasora MVP is considered complete when a user can:

1. Register and authenticate securely.
2. Create and switch business workspaces.
3. Invite and manage authorized team members.
4. Create financial accounts.
5. Manage transaction categories and contacts.
6. Record income, expenses, and transfers.
7. View accurate account balances.
8. Create and monitor budgets.
9. View meaningful financial dashboards.
10. Generate and export financial reports.
11. Access the application on desktop and mobile.
12. Use the application without cross-tenant data exposure.

All financial operations must be accurate, consistent, auditable, and tested.

Begin by inspecting the repository and official Laravel Rust documentation. Then implement the Kasora foundation following the roadmap above.
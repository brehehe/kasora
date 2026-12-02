# Kasora — UI/UX Design Standard

Version 1.0 · 2026-12-02 · Product design contract

## 1. Direction
Kasora is a business finance workspace for Indonesian SMEs. Design for clarity, trust and speed. Premium means precise alignment, excellent typography, restrained color, thoughtful density and reliable interactions, not gold decoration or visual effects. Use a quiet editorial hierarchy for marketing and a compact operational hierarchy for the application. Preserve the established emerald brand. One clear primary action per screen. Never invent financial figures, testimonials, bank connections or subscription functionality.

## 2. Design tokens
Map these semantic tokens into the existing Tailwind/shadcn theme and CSS variables; do not introduce a second theme system. Values are starting defaults; verify contrast on rendered combinations.

| Token | Light | Dark |
|---|---|---|
| canvas | #F7F8F6 | #101614 |
| surface | #FFFFFF | #17201C |
| surface-muted | #EEF2EF | #202B25 |
| foreground | #15231C | #ECF3EE |
| muted-foreground | #53635A | #A7B8AD |
| border | #DDE5DF | #34453B |
| primary | #047857 | #6EE7B7 |
| primary-foreground | #FFFFFF | #10251B |
| income | #047857 | #6EE7B7 |
| expense | #B42318 | #FDA29B |
| warning | #92400E | #FCD34D |
| focus | #047857 | #6EE7B7 |

Use borders for structure, not every grouping. Interactive boundaries and focus indicators must meet contrast requirements independently of decorative borders. Avoid gradients, purple accents, excessive shadows, glassmorphism and gratuitous pills. Use neutral surfaces and sparing emerald emphasis. Light/dark/system themes with no flash where supported.

Typography: Geist or Inter (prefer existing installed font), system fallback, self-host if available and licensed. Body 14–16px, mobile form input >=16px, labels 13–14px, page title 24–32px, hero 36–64px fluid, KPI 24–36px fluid. Line-height 1.4–1.6 for body. Use tabular lining numerals for amounts, balances and dates. Do not truncate critical monetary values; wrap or adjust layout. Use Intl.NumberFormat and Intl.DateTimeFormat for display only; authoritative money calculations stay server-side. Indonesian default locale, IDR, Asia/Jakarta subject to workspace settings.

Spacing: 4, 8, 12, 16, 20, 24, 32, 40, 48, 64px. Radius: 6px small, 10px controls, 12px panels, 16px sheets. Pills reserved for genuine statuses. Subtle shadow for elevated overlays only. Lucide icons 18–20px, consistent stroke; icon-only controls require accessible names.

## 3. Responsive architecture (mobile first)
Breakpoints are layout guidance; use content-driven adjustments and existing Tailwind configuration. Base 320–639px; 640–767 large phone; 768–1023 tablet; 1024–1279 laptop; 1280+ desktop; 1536+ wide. Never assume device type from user agent.

| Width | Navigation | Content |
|---|---|---|
| 320–639 | compact top bar + bottom nav | one column, list rows, full-width forms |
| 640–767 | bottom nav | one or two columns when content fits |
| 768–1023 | compact rail or drawer | two-column KPIs, adaptive tables |
| 1024–1279 | collapsible sidebar 224–248px | 2–4 KPI columns; detail panels as space permits |
| 1280+ | sidebar 248px / collapsed 72px | 4 KPI columns, main chart + secondary summary |
| 1536+ | desktop shell | constrain reading widths; use space for relevant data, not decoration |

Mobile gutters 16px (12px if needed at 320px), tablet 24px, desktop 24–32px. Use min-width:0 for flex/grid children, responsive grids and fluid sizing. No document-level horizontal scroll. Dense tables may scroll inside a labelled region only when necessary; prefer task-oriented mobile list presentation. Use 100dvh with fallback where needed, safe-area insets and appropriate viewport metadata (never disable zoom). Bottom navigation must not cover content; account for its actual height plus safe area. Sticky form actions must remain usable with the keyboard open; avoid competing fixed bars. Support landscape, zoom and touch without hover. Touch targets aim for 44x44 CSS px or larger. Keep essential functionality and permissions consistent across all widths.

## 4. Mobile app shell
Top bar: Kasora/workspace switcher, current page title where appropriate, profile or contextual action. Bottom navigation: Ringkasan, Transaksi, Tambah, Anggaran, Lainnya. Tambah opens an accessible sheet for income/expense/transfer; hide or replace with a permitted destination for read-only roles. Lainnya links to accounts, categories, contacts, reports and settings. Navigation labels stay visible; mark active page using aria-current where applicable. Desktop uses sidebar and contextual page header, not mobile bottom nav. No duplicated visible navigation at breakpoint boundaries.

Mobile dashboard first viewport prioritizes total balance, period context, income/outflow summary and transaction CTA. Follow with cash-flow trend, budget alerts and recent transactions. Use a compact list with merchant/contact, category/date and right-aligned signed amount; tapping opens details. Use full-screen form or accessible sheet for complex entry. Keep primary submit visible or easily reached, preserve entered values after validation, and show a confirmation for irreversible posting or reversal. Optional hide-balances control masks amounts consistently within its documented scope.

## 5. Screen contracts
| Screen | Desktop | Mobile |
|---|---|---|
| Dashboard | KPI row, cash-flow chart, budget summary, transactions | balance hero, compact KPI stack, readable chart, recent list |
| Transactions | searchable/filterable table, detail panel | list, search, filter sheet, full-screen detail |
| Add transaction | structured form with conditional fields | full-screen form or sheet, numeric keyboard, clear account selector |
| Accounts | balances and account list/grid | stacked account rows, balance + type |
| Categories / Contacts | searchable table | searchable list and accessible detail |
| Budgets | category allocation and actual vs plan | progress rows, explicit amount and remaining |
| Reports | period/filter controls, charts, table, export | stacked reports, filter sheet, same export permissions |
| Settings / Team | section navigation and forms | grouped settings list, dedicated detail pages |
| Auth / Onboarding | focused form, optional restrained brand panel | single-column form, no unnecessary decoration |
| Landing | product-led hero, truthful product preview, features, CTA | short hero, responsive preview, readable sections, menu |

Do not show unavailable modules as working navigation. Use actual backend data, explicit demo labelling in previews, and server-authorized actions. Distinguish account balance, cash inflow/outflow, net cash flow and profit. Never count transfers as income or expense. Use localized readable text, full amount in details, signed amounts plus labels/icons, not color alone.

## 6. Components and states
Reuse existing accessible primitives (Radix/Base UI/React Aria as already installed; do not mix unnecessarily). Shared components: AppShell, WorkspaceSwitcher, PageHeader, MoneyAmount, KpiSummary, TransactionList/Table, FilterSheet, CurrencyInput, DateRange, ChartContainer, BudgetProgress, EmptyState, ErrorState, Skeleton, ConfirmDialog. Names are suggestions, not mandated paths. Keep business logic out of purely visual components. Use one source of responsive data and avoid duplicate network requests.

Each screen supports loading, empty (with useful next action), filtered-empty (clear filters), error (retry when safe), permission denied, submitting and success states. Avoid optimistic posting of money unless backed by a correct reconciliation strategy; guard double submissions. Forms have visible labels, inline errors, error summary when helpful, required indicators, preserved data and appropriate autocomplete/inputmode. Dialogs trap focus, close appropriately, restore focus and support Escape when safe. Destructive or irreversible actions use explicit confirmation. Toasts supplement, never replace, inline state. Skeleton dimensions match content. No fake links or dead CTAs.

## 7. Charts and motion
Use existing Recharts or equivalent installed library. Chart width adapts to container; simplify ticks on small widths, retain units and zero baseline for bars, disclose data period, avoid 3D, provide accessible textual summary or table. Do not depend on hover-only tooltips; support touch/keyboard. Use emerald for inflows and a distinguishable neutral or expense tone for outflows with clear legend.

Use CSS for simple transitions and the installed Motion package only when it adds value. Feedback 100–180ms, entrances 180–240ms, sheets up to 280ms; no delayed essential feedback. Prefer opacity/transform, no endless animations, bouncing KPIs or animated money counters. Respect prefers-reduced-motion and remove nonessential motion. No animation may delay a transaction or obscure state. Never install both motion and framer-motion just for consistency.

## 8. Accessibility and performance
Target WCAG 2.2 AA: normal text contrast >=4.5:1, large text >=3:1, relevant UI boundaries/focus >=3:1, keyboard navigation, visible focus, semantic headings/landmarks, skip link, screen-reader labels and announcements, no color-only meaning. Test reflow at 320 CSS px and 200% text zoom; test 400% browser zoom where practical. Use accessible form errors and non-obscured focus. Respect reduced motion. Use responsive images, lazy-load below-fold marketing media, split heavy charts where justified, avoid unnecessary dependencies and layout shifts. Measure rather than claim performance; target LCP <=2.5s, INP <=200ms, CLS <=0.1 at p75 when field data exists. Use lab measurements as preliminary evidence, not field results.

## 9. Anti-slop and release gate
Reject decorative icon tiles on every card, nested card grids, generic gradient heroes, invented metrics, redundant badges, vague copy, excessive centered text, inconsistent padding, unnecessary separators and giant rounded panels. Every section must serve a real user task. Use plain, specific Indonesian copy (e.g. “Catat pengeluaran”, not “Unlock your potential”).

Test actual rendered pages at 320, 360, 375, 390, 430, 640, 768, 1024, 1280, 1440 and 1920 CSS px; test representative mobile landscape, keyboard-open forms, long Indonesian strings and large IDR values. Test light/dark, reduced motion, keyboard-only, empty/error/loading states, restricted roles. Use available browser automation (Playwright if present), screenshots and accessibility checks. Test Chromium and other available engines; real iOS/Android devices when available. Verify no horizontal document overflow, overlaps, clipped values, hidden actions or broken links. Run existing lint/typecheck/build/test commands. Report PASS/FAIL/NOT RUN per test with evidence; do not claim all-device compatibility without testing.

## 10. References
These are complementary references, not substitutes for this product contract: https://uupm.cc/ ; https://www.skills.sh/google-gemini/demolab/gemini-frontend-design ; https://impeccable.style/ ; https://www.ui-skills.com/skills/ibelick/baseline-ui ; https://github.com/miqdadbadjuber/anti-slop ; https://motion.dev/docs/react-installation ; https://motion.dev/docs/react-use-reduced-motion ; https://www.npmjs.com/package/framer-motion ; https://laravel.com/rust/docs/installation .

import { Link, router, usePage } from '@inertiajs/react';
import {
    ArrowLeftRight,
    BarChart3,
    BookOpen,
    Building2,
    ChevronsLeft,
    ChevronsRight,
    Contact,
    CreditCard,
    FileSpreadsheet,
    FileText,
    GitCompareArrows,
    LayoutDashboard,
    LogOut,
    Menu,
    PiggyBank,
    Plus,
    Repeat,
    Sparkles,
    Tags,
    UserCog,
    Users,
    Wallet,
    X,
} from 'lucide-react';
import * as React from 'react';
import { useState } from 'react';
import { AlertBanner } from '@/components/ui/alert';
import { ThemeToggle } from '@/components/ui/theme-toggle';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface AppShellProps {
    title: string;
    subtitle?: string;
    actions?: React.ReactNode;
    children: React.ReactNode;
}

export function AppShell({ title, subtitle, actions, children }: AppShellProps) {
    const { auth, status, error } = usePage<SharedProps>().props;
    const currentUrl = usePage().url;
    const [collapsed, setCollapsed] = useState(false);
    const [moreOpen, setMoreOpen] = useState(false);

    const workspace = auth.workspace;
    const activeBusiness = workspace?.active_business;
    const businesses = workspace?.businesses ?? [];
    const canCreateTx = workspace?.permissions.includes('transactions.create') ?? false;

    const primaryNav = [
        { label: 'Ringkasan', href: '/dashboard', icon: LayoutDashboard },
        { label: 'Transaksi', href: '/transactions', icon: ArrowLeftRight },
        { label: 'Akun', href: '/accounts', icon: Wallet },
        { label: 'Kategori', href: '/categories', icon: Tags },
        { label: 'Kontak', href: '/contacts', icon: Contact },
        { label: 'Anggaran', href: '/budgets', icon: PiggyBank },
        { label: 'Laporan', href: '/reports', icon: BarChart3 },
        { label: 'Faktur (AR)', href: '/invoices', icon: FileText },
        { label: 'Tagihan (AP)', href: '/bills', icon: FileSpreadsheet },
        { label: 'Berulang', href: '/recurring', icon: Repeat },
        { label: 'Akuntansi', href: '/accounting', icon: BookOpen },
        { label: 'Rekonsiliasi', href: '/reconciliation', icon: GitCompareArrows },
        { label: 'Analitik', href: '/insights', icon: Sparkles },
    ];

    const settingsNav = [
        { label: 'Profil Bisnis', href: '/settings/business', icon: Building2 },
        { label: 'Tim & Peran', href: '/settings/team', icon: Users },
        { label: 'Paket & Billing', href: '/settings/billing', icon: CreditCard },
        { label: 'Profil Saya', href: '/settings/profile', icon: UserCog },
    ];

    const isActive = (href: string) =>
        currentUrl === href || currentUrl.startsWith(`${href}/`) || currentUrl.startsWith(`${href}?`);

    const handleSwitchWorkspace = (businessId: number) => {
        if (!activeBusiness || businessId === activeBusiness.id) return;
        router.post('/workspace-switches', { business_id: businessId });
    };

    const handleLogout = () => {
        router.post('/logout');
    };

    return (
        <div className="min-h-dvh bg-canvas text-foreground flex flex-col lg:flex-row">
            <a
                href="#main-content"
                className="sr-only focus:not-sr-only focus:fixed focus:top-3 focus:left-3 focus:z-50 focus:rounded-[10px] focus:bg-primary focus:px-4 focus:py-2 focus:text-sm focus:font-medium focus:text-primary-foreground"
            >
                Lewati ke konten utama
            </a>

            {/* Desktop Sidebar */}
            <aside
                aria-label="Navigasi utama"
                className={cn(
                    'hidden lg:flex lg:flex-col lg:shrink-0 border-r border-border bg-surface transition-[width] duration-200 print:hidden',
                    collapsed ? 'lg:w-[72px]' : 'lg:w-[248px]',
                )}
            >
                <div className="flex h-16 items-center justify-between border-b border-border px-4">
                    <Link href="/dashboard" className="flex items-center gap-2.5 min-w-0">
                        <img
                            src={
                                collapsed
                                    ? '/asset/brand/kasora-icon-flat.png'
                                    : '/asset/brand/kasora-logo-horizontal.png'
                            }
                            alt="Kasora"
                            className={cn('object-contain shrink-0', collapsed ? 'h-8 w-8' : 'h-7 w-auto')}
                        />
                    </Link>
                    <button
                        type="button"
                        onClick={() => setCollapsed((v) => !v)}
                        aria-label={collapsed ? 'Perluas sidebar' : 'Ciutkan sidebar'}
                        className="inline-flex h-9 w-9 items-center justify-center rounded-[8px] text-muted-foreground hover:bg-surface-muted hover:text-foreground cursor-pointer"
                    >
                        {collapsed ? <ChevronsRight className="h-4 w-4" /> : <ChevronsLeft className="h-4 w-4" />}
                    </button>
                </div>

                {activeBusiness && !collapsed && (
                    <div className="border-b border-border p-3">
                        <label htmlFor="desktop-workspace-select" className="sr-only">
                            Pilih workspace bisnis
                        </label>
                        <select
                            id="desktop-workspace-select"
                            value={activeBusiness.id}
                            onChange={(e) => handleSwitchWorkspace(Number(e.target.value))}
                            className="w-full min-h-[40px] rounded-[10px] border border-border bg-surface-muted px-3 py-1.5 text-sm font-medium text-foreground"
                        >
                            {businesses.map((biz) => (
                                <option key={biz.id} value={biz.id}>
                                    {biz.name}
                                </option>
                            ))}
                        </select>
                        <div className="mt-2 flex items-center justify-between px-1 text-xs text-muted-foreground">
                            <span className="truncate">{activeBusiness.role_label}</span>
                            <Link
                                href="/onboarding?new=1"
                                className="inline-flex items-center gap-1 font-medium text-primary hover:underline shrink-0"
                            >
                                <Plus className="h-3.5 w-3.5" />
                                Baru
                            </Link>
                        </div>
                    </div>
                )}

                <nav className="flex-1 space-y-4 overflow-y-auto p-3">
                    <div className="space-y-1">
                        {primaryNav.map((item) => {
                            const Icon = item.icon;
                            const active = isActive(item.href);
                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    aria-current={active ? 'page' : undefined}
                                    title={collapsed ? item.label : undefined}
                                    className={cn(
                                        'flex min-h-[44px] items-center gap-3 rounded-[10px] px-3 text-sm font-medium transition-colors',
                                        active
                                            ? 'bg-primary/10 text-primary'
                                            : 'text-muted-foreground hover:bg-surface-muted hover:text-foreground',
                                        collapsed && 'justify-center px-0',
                                    )}
                                >
                                    <Icon className="h-[18px] w-[18px] shrink-0" aria-hidden="true" />
                                    {!collapsed && <span className="truncate">{item.label}</span>}
                                </Link>
                            );
                        })}
                    </div>

                    <div className="border-t border-border pt-3 space-y-1">
                        {!collapsed && (
                            <p className="px-3 pb-1 text-[11px] font-medium uppercase tracking-wider text-muted-foreground">
                                Pengaturan
                            </p>
                        )}
                        {settingsNav.map((item) => {
                            const Icon = item.icon;
                            const active = isActive(item.href);
                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    aria-current={active ? 'page' : undefined}
                                    title={collapsed ? item.label : undefined}
                                    className={cn(
                                        'flex min-h-[44px] items-center gap-3 rounded-[10px] px-3 text-sm font-medium transition-colors',
                                        active
                                            ? 'bg-primary/10 text-primary'
                                            : 'text-muted-foreground hover:bg-surface-muted hover:text-foreground',
                                        collapsed && 'justify-center px-0',
                                    )}
                                >
                                    <Icon className="h-[18px] w-[18px] shrink-0" aria-hidden="true" />
                                    {!collapsed && <span className="truncate">{item.label}</span>}
                                </Link>
                            );
                        })}
                    </div>
                </nav>

                <div className="border-t border-border p-3">
                    {!collapsed && auth.user && (
                        <div className="mb-2 px-2">
                            <p className="truncate text-sm font-medium text-foreground">{auth.user.name}</p>
                            <p className="truncate text-xs text-muted-foreground">{auth.user.email}</p>
                        </div>
                    )}
                    <button
                        type="button"
                        onClick={handleLogout}
                        className={cn(
                            'flex min-h-[44px] w-full items-center gap-3 rounded-[10px] px-3 text-sm font-medium text-muted-foreground hover:bg-surface-muted hover:text-expense transition-colors cursor-pointer',
                            collapsed && 'justify-center px-0',
                        )}
                    >
                        <LogOut className="h-[18px] w-[18px] shrink-0" aria-hidden="true" />
                        {!collapsed && <span>Keluar</span>}
                    </button>
                </div>
            </aside>

            {/* Main column */}
            <div className="flex flex-1 flex-col min-w-0">
                {/* Mobile Top Bar */}
                <header className="sticky top-0 z-30 flex h-14 items-center justify-between gap-2 border-b border-border bg-surface/95 px-4 backdrop-blur-sm lg:hidden print:hidden">
                    <div className="flex items-center gap-2.5 min-w-0 flex-1">
                        <Link href="/dashboard" className="shrink-0">
                            <img
                                src="/asset/brand/kasora-icon-flat.png"
                                alt="Kasora"
                                className="h-8 w-8 object-contain"
                            />
                        </Link>
                        {activeBusiness ? (
                            <div className="min-w-0 flex-1">
                                <label htmlFor="mobile-workspace-select" className="sr-only">
                                    Workspace aktif
                                </label>
                                <select
                                    id="mobile-workspace-select"
                                    value={activeBusiness.id}
                                    onChange={(e) => handleSwitchWorkspace(Number(e.target.value))}
                                    className="w-full max-w-[200px] min-h-[36px] truncate rounded-[8px] border border-border bg-surface-muted px-2.5 text-sm font-medium text-foreground"
                                >
                                    {businesses.map((biz) => (
                                        <option key={biz.id} value={biz.id}>
                                            {biz.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        ) : (
                            <span className="truncate text-sm font-semibold">{title}</span>
                        )}
                    </div>
                    <div className="flex items-center gap-1.5 shrink-0">
                        <ThemeToggle compact />
                        <button
                            type="button"
                            onClick={handleLogout}
                            aria-label="Keluar dari akun"
                            className="inline-flex h-11 w-11 items-center justify-center rounded-[10px] border border-border bg-surface text-muted-foreground hover:text-expense cursor-pointer"
                        >
                            <LogOut className="h-[18px] w-[18px]" aria-hidden="true" />
                        </button>
                    </div>
                </header>

                {/* Desktop Contextual Header */}
                <header className="hidden lg:flex h-16 items-center justify-between gap-4 border-b border-border bg-surface px-8 print:hidden">
                    <div className="min-w-0">
                        <h1 className="truncate text-xl font-semibold tracking-tight text-foreground">{title}</h1>
                        {subtitle && <p className="truncate text-sm text-muted-foreground">{subtitle}</p>}
                    </div>
                    <div className="flex items-center gap-3 shrink-0">
                        {actions}
                        <ThemeToggle />
                    </div>
                </header>

                {/* Page Content */}
                <main id="main-content" className="flex-1 px-4 py-5 pb-24 sm:px-6 lg:px-8 lg:py-6 lg:pb-10 print:p-0">
                    <div className="mx-auto max-w-6xl space-y-5">
                        <div className="flex flex-wrap items-start justify-between gap-3 lg:hidden print:hidden">
                            <div className="min-w-0">
                                <h1 className="text-2xl font-semibold tracking-tight text-foreground">{title}</h1>
                                {subtitle && <p className="mt-0.5 text-sm text-muted-foreground">{subtitle}</p>}
                            </div>
                            {actions && <div className="shrink-0">{actions}</div>}
                        </div>

                        {status && <AlertBanner variant="success" message={status} />}
                        {error && <AlertBanner variant="error" message={error} />}

                        {children}
                    </div>
                </main>
            </div>

            {/* Mobile "Lainnya" Sheet */}
            {moreOpen && (
                <div
                    className="fixed inset-0 z-50 lg:hidden print:hidden"
                    role="dialog"
                    aria-modal="true"
                    aria-label="Menu lainnya"
                >
                    <div className="fixed inset-0 bg-black/40" onClick={() => setMoreOpen(false)} />
                    <div className="fixed inset-x-0 bottom-0 rounded-t-[16px] border-t border-border bg-surface p-5 pb-[calc(1.5rem+env(safe-area-inset-bottom))]">
                        <div className="mb-4 flex items-center justify-between">
                            <h2 className="text-base font-semibold">Menu Lainnya</h2>
                            <button
                                type="button"
                                onClick={() => setMoreOpen(false)}
                                aria-label="Tutup menu"
                                className="inline-flex h-10 w-10 items-center justify-center rounded-[10px] text-muted-foreground hover:bg-surface-muted"
                            >
                                <X className="h-5 w-5" />
                            </button>
                        </div>
                        <div className="grid grid-cols-2 gap-2.5">
                            {[...primaryNav.slice(2), ...settingsNav]
                                .filter((i) => i.href !== '/budgets')
                                .map((item) => {
                                    const Icon = item.icon;
                                    return (
                                        <Link
                                            key={item.href}
                                            href={item.href}
                                            onClick={() => setMoreOpen(false)}
                                            className="flex min-h-[48px] items-center gap-2.5 rounded-[10px] border border-border px-3.5 text-sm font-medium hover:bg-surface-muted"
                                        >
                                            <Icon className="h-4 w-4 text-primary shrink-0" aria-hidden="true" />
                                            <span className="truncate">{item.label}</span>
                                        </Link>
                                    );
                                })}
                        </div>
                    </div>
                </div>
            )}

            {/* Mobile Bottom Navigation */}
            <nav
                aria-label="Navigasi bawah"
                className="fixed inset-x-0 bottom-0 z-40 border-t border-border bg-surface/95 backdrop-blur-sm pb-[env(safe-area-inset-bottom)] lg:hidden print:hidden"
            >
                <div className="grid grid-cols-5 gap-1 px-2 py-1.5">
                    <Link
                        href="/dashboard"
                        aria-current={isActive('/dashboard') ? 'page' : undefined}
                        className={cn(
                            'flex min-h-[44px] flex-col items-center justify-center gap-0.5 rounded-[8px] px-1 py-1 text-[11px] font-medium',
                            isActive('/dashboard') ? 'text-primary' : 'text-muted-foreground',
                        )}
                    >
                        <LayoutDashboard className="h-[18px] w-[18px]" aria-hidden="true" />
                        <span>Ringkasan</span>
                    </Link>

                    <Link
                        href="/transactions"
                        aria-current={isActive('/transactions') ? 'page' : undefined}
                        className={cn(
                            'flex min-h-[44px] flex-col items-center justify-center gap-0.5 rounded-[8px] px-1 py-1 text-[11px] font-medium',
                            isActive('/transactions') ? 'text-primary' : 'text-muted-foreground',
                        )}
                    >
                        <ArrowLeftRight className="h-[18px] w-[18px]" aria-hidden="true" />
                        <span>Transaksi</span>
                    </Link>

                    {canCreateTx ? (
                        <Link
                            href="/transactions?new=1"
                            className="flex min-h-[44px] flex-col items-center justify-center gap-0.5 rounded-[10px] bg-primary px-1 py-1 text-[11px] font-medium text-primary-foreground"
                        >
                            <Plus className="h-[18px] w-[18px]" aria-hidden="true" />
                            <span>Tambah</span>
                        </Link>
                    ) : (
                        <Link
                            href="/accounts"
                            aria-current={isActive('/accounts') ? 'page' : undefined}
                            className={cn(
                                'flex min-h-[44px] flex-col items-center justify-center gap-0.5 rounded-[8px] px-1 py-1 text-[11px] font-medium',
                                isActive('/accounts') ? 'text-primary' : 'text-muted-foreground',
                            )}
                        >
                            <Wallet className="h-[18px] w-[18px]" aria-hidden="true" />
                            <span>Akun</span>
                        </Link>
                    )}

                    <Link
                        href="/budgets"
                        aria-current={isActive('/budgets') ? 'page' : undefined}
                        className={cn(
                            'flex min-h-[44px] flex-col items-center justify-center gap-0.5 rounded-[8px] px-1 py-1 text-[11px] font-medium',
                            isActive('/budgets') ? 'text-primary' : 'text-muted-foreground',
                        )}
                    >
                        <PiggyBank className="h-[18px] w-[18px]" aria-hidden="true" />
                        <span>Anggaran</span>
                    </Link>

                    <button
                        type="button"
                        onClick={() => setMoreOpen(true)}
                        className="flex min-h-[44px] flex-col items-center justify-center gap-0.5 rounded-[8px] px-1 py-1 text-[11px] font-medium text-muted-foreground cursor-pointer"
                    >
                        <Menu className="h-[18px] w-[18px]" aria-hidden="true" />
                        <span>Lainnya</span>
                    </button>
                </div>
            </nav>
        </div>
    );
}

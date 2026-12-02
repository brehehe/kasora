import { Head, router, usePage } from '@inertiajs/react';
import { Download, Printer } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { AppShell } from '@/layouts/AppShell';
import { cn, formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface ReportPayload {
    total_liquid_balance_minor: number;
    total_inflow_minor: number;
    total_outflow_minor: number;
    net_cash_flow_minor: number;
    prev_inflow_minor: number;
    prev_outflow_minor: number;
    income_breakdown: Array<{ category_id: number; category_name: string; total_minor: number }>;
    expense_breakdown: Array<{ category_id: number; category_name: string; total_minor: number }>;
    account_balances: Array<{
        id: number;
        name: string;
        account_type: string;
        currency: string;
        current_balance_minor: number;
    }>;
    budgets: Array<{
        id: number;
        name: string;
        total_planned_minor: number;
        total_actual_minor: number;
        total_remaining_minor: number;
        utilization_pct: number;
    }>;
}

interface SelectItem {
    id: number;
    name: string;
}

interface ReportFilters {
    start_date: string;
    end_date: string;
    account_id: number | null;
    category_id: number | null;
}

export default function ReportsIndex({
    report,
    accounts,
    categories,
    filters,
}: {
    report: ReportPayload;
    accounts: SelectItem[];
    categories: SelectItem[];
    filters: ReportFilters;
}) {
    const { auth } = usePage<SharedProps>().props;
    const currency = auth.workspace?.active_business.currency ?? 'IDR';
    const canExport = auth.workspace?.permissions.includes('reports.export') ?? false;

    const [startDate, setStartDate] = useState(filters.start_date);
    const [endDate, setEndDate] = useState(filters.end_date);
    const [accountId, setAccountId] = useState(filters.account_id ? String(filters.account_id) : '');
    const [categoryId, setCategoryId] = useState(filters.category_id ? String(filters.category_id) : '');

    const applyFilters = (e: FormEvent) => {
        e.preventDefault();
        router.get(
            '/reports',
            {
                start_date: startDate || undefined,
                end_date: endDate || undefined,
                account_id: accountId ? Number(accountId) : undefined,
                category_id: categoryId ? Number(categoryId) : undefined,
            },
            { preserveState: true, replace: true },
        );
    };

    const exportUrl = `/reports/export?${new URLSearchParams(
        Object.entries({
            start_date: startDate,
            end_date: endDate,
            account_id: accountId,
            category_id: categoryId,
        }).filter(([, v]) => Boolean(v)),
    ).toString()}`;

    return (
        <AppShell
            title="Laporan Keuangan"
            subtitle="Ringkasan arus kas (basis kas) dan rekonsiliasi saldo akun"
            actions={
                <div className="flex items-center gap-2 print:hidden">
                    <Button variant="outline" onClick={() => window.print()}>
                        <Printer className="h-4 w-4" aria-hidden="true" />
                        Cetak
                    </Button>
                    {canExport && (
                        <a
                            href={exportUrl}
                            className="inline-flex min-h-[44px] items-center gap-2 rounded-[10px] bg-primary px-4 text-sm font-medium text-primary-foreground hover:opacity-90"
                        >
                            <Download className="h-4 w-4" aria-hidden="true" />
                            Ekspor CSV
                        </a>
                    )}
                </div>
            }
        >
            <Head title="Laporan — Kasora" />

            <form
                onSubmit={applyFilters}
                className="grid grid-cols-1 gap-2.5 sm:grid-cols-2 lg:grid-cols-[auto_auto_1fr_1fr_auto] lg:items-end print:hidden"
            >
                <div>
                    <label htmlFor="rep-start" className="block text-xs text-muted-foreground mb-1">
                        Dari Tanggal
                    </label>
                    <Input
                        id="rep-start"
                        type="date"
                        value={startDate}
                        onChange={(e) => setStartDate(e.target.value)}
                    />
                </div>
                <div>
                    <label htmlFor="rep-end" className="block text-xs text-muted-foreground mb-1">
                        Sampai Tanggal
                    </label>
                    <Input id="rep-end" type="date" value={endDate} onChange={(e) => setEndDate(e.target.value)} />
                </div>
                <div>
                    <label htmlFor="rep-acc" className="block text-xs text-muted-foreground mb-1">
                        Akun
                    </label>
                    <select
                        id="rep-acc"
                        value={accountId}
                        onChange={(e) => setAccountId(e.target.value)}
                        className="min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-sm"
                    >
                        <option value="">Semua Akun</option>
                        {accounts.map((a) => (
                            <option key={a.id} value={a.id}>
                                {a.name}
                            </option>
                        ))}
                    </select>
                </div>
                <div>
                    <label htmlFor="rep-cat" className="block text-xs text-muted-foreground mb-1">
                        Kategori
                    </label>
                    <select
                        id="rep-cat"
                        value={categoryId}
                        onChange={(e) => setCategoryId(e.target.value)}
                        className="min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-sm"
                    >
                        <option value="">Semua Kategori</option>
                        {categories.map((c) => (
                            <option key={c.id} value={c.id}>
                                {c.name}
                            </option>
                        ))}
                    </select>
                </div>
                <Button type="submit" variant="secondary">
                    Terapkan
                </Button>
            </form>

            {/* Cash Flow Summary */}
            <Card>
                <CardHeader>
                    <CardTitle>Ringkasan Arus Kas (Basis Kas)</CardTitle>
                    <CardDescription>
                        Menghitung transaksi berstatus diposting; transfer antar akun tidak memengaruhi total
                        masuk/keluar.
                    </CardDescription>
                </CardHeader>
                <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <div className="rounded-[10px] border border-border p-4">
                        <p className="text-xs text-muted-foreground">Total Arus Masuk</p>
                        <p className="mt-1 text-xl font-semibold text-income tabular-nums">
                            {formatCurrency(report.total_inflow_minor, currency)}
                        </p>
                        {startDate && endDate && (
                            <p className="mt-1 text-xs text-muted-foreground tabular-nums">
                                Periode sebelumnya: {formatCurrency(report.prev_inflow_minor, currency)}
                            </p>
                        )}
                    </div>

                    <div className="rounded-[10px] border border-border p-4">
                        <p className="text-xs text-muted-foreground">Total Arus Keluar</p>
                        <p className="mt-1 text-xl font-semibold text-expense tabular-nums">
                            {formatCurrency(report.total_outflow_minor, currency)}
                        </p>
                        {startDate && endDate && (
                            <p className="mt-1 text-xs text-muted-foreground tabular-nums">
                                Periode sebelumnya: {formatCurrency(report.prev_outflow_minor, currency)}
                            </p>
                        )}
                    </div>

                    <div className="rounded-[10px] border border-border p-4">
                        <p className="text-xs text-muted-foreground">Arus Kas Bersih</p>
                        <p
                            className={cn(
                                'mt-1 text-xl font-semibold tabular-nums',
                                report.net_cash_flow_minor >= 0 ? 'text-income' : 'text-expense',
                            )}
                        >
                            {formatCurrency(report.net_cash_flow_minor, currency)}
                        </p>
                    </div>
                </CardContent>
            </Card>

            {/* Income & Expense Breakdown */}
            <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                <Card>
                    <CardHeader>
                        <CardTitle>Pemasukan per Kategori</CardTitle>
                    </CardHeader>
                    <CardContent className="divide-y divide-border p-0">
                        {report.income_breakdown.length === 0 ? (
                            <p className="p-5 text-sm text-muted-foreground">Tidak ada pemasukan pada periode ini.</p>
                        ) : (
                            report.income_breakdown.map((row) => (
                                <div key={row.category_id} className="flex justify-between px-5 py-3 text-sm">
                                    <span>{row.category_name}</span>
                                    <span className="font-medium text-income tabular-nums">
                                        {formatCurrency(row.total_minor, currency)}
                                    </span>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Pengeluaran per Kategori</CardTitle>
                    </CardHeader>
                    <CardContent className="divide-y divide-border p-0">
                        {report.expense_breakdown.length === 0 ? (
                            <p className="p-5 text-sm text-muted-foreground">Tidak ada pengeluaran pada periode ini.</p>
                        ) : (
                            report.expense_breakdown.map((row) => (
                                <div key={row.category_id} className="flex justify-between px-5 py-3 text-sm">
                                    <span>{row.category_name}</span>
                                    <span className="font-medium text-expense tabular-nums">
                                        {formatCurrency(row.total_minor, currency)}
                                    </span>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>
            </div>

            {/* Account Balances & Budget vs Actual */}
            <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                <Card>
                    <CardHeader>
                        <CardTitle>Saldo Akun</CardTitle>
                    </CardHeader>
                    <CardContent className="divide-y divide-border p-0">
                        {report.account_balances.map((acc) => (
                            <div key={acc.id} className="flex justify-between px-5 py-3 text-sm">
                                <span>{acc.name}</span>
                                <span className="font-semibold tabular-nums">
                                    {formatCurrency(acc.current_balance_minor, acc.currency)}
                                </span>
                            </div>
                        ))}
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Anggaran vs Realisasi</CardTitle>
                    </CardHeader>
                    <CardContent className="divide-y divide-border p-0">
                        {report.budgets.length === 0 ? (
                            <p className="p-5 text-sm text-muted-foreground">Belum ada anggaran aktif.</p>
                        ) : (
                            report.budgets.map((b) => (
                                <div key={b.id} className="flex justify-between gap-3 px-5 py-3 text-sm">
                                    <span className="truncate font-medium">{b.name}</span>
                                    <span className="tabular-nums text-muted-foreground shrink-0">
                                        {formatCurrency(b.total_actual_minor, currency)} /{' '}
                                        {formatCurrency(b.total_planned_minor, currency)} ({b.utilization_pct}%)
                                    </span>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>
            </div>
        </AppShell>
    );
}

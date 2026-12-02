import { Head, Link, router, usePage } from '@inertiajs/react';
import { ArrowDownLeft, ArrowUpRight, Plus, Wallet } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import { Bar, BarChart, CartesianGrid, Legend, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { AppShell } from '@/layouts/AppShell';
import { cn, formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface DashboardPayload {
    total_liquid_balance_minor: number;
    total_inflow_minor: number;
    total_outflow_minor: number;
    net_cash_flow_minor: number;
    monthly_series: Array<{
        month: string;
        inflow_minor: number;
        outflow_minor: number;
        net_minor: number;
    }>;
    expense_breakdown: Array<{
        category_id: number;
        category_name: string;
        total_minor: number;
    }>;
    account_balances: Array<{
        id: number;
        name: string;
        account_type: string;
        currency: string;
        current_balance_minor: number;
    }>;
    recent_transactions: Array<{
        id: number;
        reference: string;
        transaction_type: 'income' | 'expense' | 'transfer';
        description: string;
        category_name: string | null;
        account_name: string;
        transaction_date: string;
        amount_minor: number;
        currency: string;
    }>;
    budgets: Array<{
        id: number;
        name: string;
        total_planned_minor: number;
        total_actual_minor: number;
        utilization_pct: number;
        alert_level: string;
    }>;
}

export default function Dashboard({
    dashboard,
    filters,
}: {
    dashboard: DashboardPayload;
    filters: { start_date: string; end_date: string };
}) {
    const { auth } = usePage<SharedProps>().props;
    const business = auth.workspace?.active_business;
    const currency = business?.currency ?? 'IDR';
    const canCreateTx = auth.workspace?.permissions.includes('transactions.create') ?? false;

    const [startDate, setStartDate] = useState(filters.start_date);
    const [endDate, setEndDate] = useState(filters.end_date);

    const applyRange = (e: FormEvent) => {
        e.preventDefault();
        router.get(
            '/dashboard',
            {
                start_date: startDate || undefined,
                end_date: endDate || undefined,
            },
            { preserveState: true, replace: true },
        );
    };

    return (
        <AppShell
            title="Ringkasan Keuangan"
            subtitle={business ? `${business.name} · ${currency}` : undefined}
            actions={
                canCreateTx ? (
                    <Link
                        href="/transactions?new=1"
                        className="inline-flex min-h-[44px] items-center gap-2 rounded-[10px] bg-primary px-4 text-sm font-medium text-primary-foreground hover:opacity-90"
                    >
                        <Plus className="h-4 w-4" aria-hidden="true" />
                        Catat Transaksi
                    </Link>
                ) : undefined
            }
        >
            <Head title="Ringkasan — Kasora" />

            {/* Period Filter */}
            <form onSubmit={applyRange} className="flex flex-wrap items-end gap-2.5">
                <div>
                    <label htmlFor="dash-start" className="block text-xs text-muted-foreground mb-1">
                        Dari Tanggal
                    </label>
                    <Input
                        id="dash-start"
                        type="date"
                        value={startDate}
                        onChange={(e) => setStartDate(e.target.value)}
                        className="w-auto"
                    />
                </div>
                <div>
                    <label htmlFor="dash-end" className="block text-xs text-muted-foreground mb-1">
                        Sampai Tanggal
                    </label>
                    <Input
                        id="dash-end"
                        type="date"
                        value={endDate}
                        onChange={(e) => setEndDate(e.target.value)}
                        className="w-auto"
                    />
                </div>
                <Button type="submit" variant="secondary">
                    Filter Periode
                </Button>
            </form>

            {/* KPI Row */}
            <section
                aria-label="Indikator keuangan utama"
                className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4"
            >
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription className="flex items-center justify-between">
                            <span>Total Saldo Likuid</span>
                            <Wallet className="h-4 w-4 text-primary" aria-hidden="true" />
                        </CardDescription>
                        <CardTitle className="text-2xl tabular-nums">
                            {formatCurrency(dashboard.total_liquid_balance_minor, currency)}
                        </CardTitle>
                    </CardHeader>
                    <CardContent>
                        <p className="text-xs text-muted-foreground">{dashboard.account_balances.length} akun aktif</p>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription className="flex items-center justify-between">
                            <span>Arus Masuk</span>
                            <ArrowDownLeft className="h-4 w-4 text-income" aria-hidden="true" />
                        </CardDescription>
                        <CardTitle className="text-2xl text-income tabular-nums">
                            {formatCurrency(dashboard.total_inflow_minor, currency)}
                        </CardTitle>
                    </CardHeader>
                    <CardContent>
                        <p className="text-xs text-muted-foreground">Pemasukan berstatus diposting</p>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription className="flex items-center justify-between">
                            <span>Arus Keluar</span>
                            <ArrowUpRight className="h-4 w-4 text-expense" aria-hidden="true" />
                        </CardDescription>
                        <CardTitle className="text-2xl text-expense tabular-nums">
                            {formatCurrency(dashboard.total_outflow_minor, currency)}
                        </CardTitle>
                    </CardHeader>
                    <CardContent>
                        <p className="text-xs text-muted-foreground">Pengeluaran berstatus diposting</p>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Arus Kas Bersih</CardDescription>
                        <CardTitle
                            className={cn(
                                'text-2xl tabular-nums',
                                dashboard.net_cash_flow_minor >= 0 ? 'text-income' : 'text-expense',
                            )}
                        >
                            {formatCurrency(dashboard.net_cash_flow_minor, currency)}
                        </CardTitle>
                    </CardHeader>
                    <CardContent>
                        <p className="text-xs text-muted-foreground">Selisih arus masuk dan keluar (basis kas)</p>
                    </CardContent>
                </Card>
            </section>

            {/* Main Chart & Category Breakdown */}
            <section className="grid grid-cols-1 gap-4 lg:grid-cols-3">
                <Card className="lg:col-span-2">
                    <CardHeader>
                        <CardTitle>Arus Kas Bulanan</CardTitle>
                        <CardDescription>
                            Perbandingan arus masuk (hijau) dan arus keluar (merah) dari transaksi diposting
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        {dashboard.monthly_series.length === 0 ? (
                            <div className="flex h-64 items-center justify-center text-sm text-muted-foreground">
                                Belum ada transaksi diposting untuk ditampilkan pada grafik.
                            </div>
                        ) : (
                            <div className="h-64 w-full" role="img" aria-label="Grafik arus kas bulanan">
                                <ResponsiveContainer width="100%" height="100%">
                                    <BarChart data={dashboard.monthly_series}>
                                        <CartesianGrid strokeDasharray="3 3" stroke="var(--border)" vertical={false} />
                                        <XAxis dataKey="month" stroke="var(--muted-foreground)" fontSize={12} />
                                        <YAxis stroke="var(--muted-foreground)" fontSize={12} width={68} />
                                        <Tooltip formatter={(value) => formatCurrency(Number(value ?? 0), currency)} />
                                        <Legend />
                                        <Bar
                                            dataKey="inflow_minor"
                                            name="Arus Masuk"
                                            fill="#047857"
                                            radius={[4, 4, 0, 0]}
                                        />
                                        <Bar
                                            dataKey="outflow_minor"
                                            name="Arus Keluar"
                                            fill="#B42318"
                                            radius={[4, 4, 0, 0]}
                                        />
                                    </BarChart>
                                </ResponsiveContainer>
                            </div>
                        )}
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Pengeluaran per Kategori</CardTitle>
                        <CardDescription>Distribusi biaya pada periode terpilih</CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-3">
                        {dashboard.expense_breakdown.length === 0 ? (
                            <p className="text-sm text-muted-foreground">Belum ada pengeluaran tercatat.</p>
                        ) : (
                            dashboard.expense_breakdown.slice(0, 6).map((row) => (
                                <div key={row.category_id} className="flex items-center justify-between gap-2 text-sm">
                                    <span className="truncate text-foreground">{row.category_name}</span>
                                    <span className="font-medium tabular-nums shrink-0">
                                        {formatCurrency(row.total_minor, currency)}
                                    </span>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>
            </section>

            {/* Budget Progress & Recent Transactions */}
            <section className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                <Card>
                    <CardHeader className="flex flex-row items-center justify-between">
                        <div>
                            <CardTitle>Progres Anggaran</CardTitle>
                            <CardDescription>Realisasi belanja terhadap rencana</CardDescription>
                        </div>
                        <Link href="/budgets" className="text-xs font-medium text-primary hover:underline">
                            Kelola
                        </Link>
                    </CardHeader>
                    <CardContent className="space-y-4">
                        {dashboard.budgets.length === 0 ? (
                            <p className="text-sm text-muted-foreground">
                                Belum ada anggaran aktif.{' '}
                                <Link href="/budgets" className="font-medium text-primary hover:underline">
                                    Buat anggaran
                                </Link>
                            </p>
                        ) : (
                            dashboard.budgets.slice(0, 4).map((b) => (
                                <div key={b.id} className="space-y-1.5">
                                    <div className="flex items-center justify-between text-sm">
                                        <span className="font-medium truncate">{b.name}</span>
                                        <span className="tabular-nums text-xs text-muted-foreground">
                                            {b.utilization_pct}% · {formatCurrency(b.total_actual_minor, currency)} /{' '}
                                            {formatCurrency(b.total_planned_minor, currency)}
                                        </span>
                                    </div>
                                    <div className="h-2 w-full overflow-hidden rounded-full bg-surface-muted">
                                        <div
                                            className={cn(
                                                'h-full rounded-full transition-all',
                                                b.alert_level === 'exceeded'
                                                    ? 'bg-expense'
                                                    : b.alert_level === 'warning'
                                                      ? 'bg-warning'
                                                      : 'bg-primary',
                                            )}
                                            style={{ width: `${Math.min(100, b.utilization_pct)}%` }}
                                        />
                                    </div>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader className="flex flex-row items-center justify-between">
                        <div>
                            <CardTitle>Transaksi Terbaru</CardTitle>
                            <CardDescription>Aktivitas kas yang sudah diposting</CardDescription>
                        </div>
                        <Link href="/transactions" className="text-xs font-medium text-primary hover:underline">
                            Lihat Semua
                        </Link>
                    </CardHeader>
                    <CardContent className="divide-y divide-border p-0">
                        {dashboard.recent_transactions.length === 0 ? (
                            <p className="p-5 text-sm text-muted-foreground">Belum ada transaksi diposting.</p>
                        ) : (
                            dashboard.recent_transactions.map((tx) => (
                                <Link
                                    key={tx.id}
                                    href={`/transactions/${tx.id}`}
                                    className="flex items-center justify-between gap-3 px-5 py-3 hover:bg-surface-muted transition-colors"
                                >
                                    <div className="min-w-0">
                                        <p className="truncate text-sm font-medium">{tx.description}</p>
                                        <p className="truncate text-xs text-muted-foreground tabular-nums">
                                            {tx.transaction_date} · {tx.account_name}
                                            {tx.category_name ? ` · ${tx.category_name}` : ''}
                                        </p>
                                    </div>
                                    <span
                                        className={cn(
                                            'text-sm font-semibold tabular-nums shrink-0',
                                            tx.transaction_type === 'income'
                                                ? 'text-income'
                                                : tx.transaction_type === 'expense'
                                                  ? 'text-expense'
                                                  : 'text-foreground',
                                        )}
                                    >
                                        {tx.transaction_type === 'income'
                                            ? '+'
                                            : tx.transaction_type === 'expense'
                                              ? '-'
                                              : ''}
                                        {formatCurrency(tx.amount_minor, tx.currency)}
                                    </span>
                                </Link>
                            ))
                        )}
                    </CardContent>
                </Card>
            </section>
        </AppShell>
    );
}

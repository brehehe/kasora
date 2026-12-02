import { Head, router, useForm, usePage } from '@inertiajs/react';
import { AlertTriangle, Archive, PiggyBank, Plus } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import { cn, formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface BudgetItemSummary {
    id: number;
    category_id: number;
    category_name: string;
    planned_amount_minor: number;
    actual_spending_minor: number;
    remaining_minor: number;
    utilization_pct: number;
    alert_level: 'normal' | 'warning' | 'exceeded';
}

interface BudgetSummary {
    id: number;
    name: string;
    period_type: string;
    start_date: string;
    end_date: string;
    total_planned_minor: number;
    total_actual_minor: number;
    total_remaining_minor: number;
    utilization_pct: number;
    alert_level: 'normal' | 'warning' | 'exceeded';
    items: BudgetItemSummary[];
}

interface ExpenseCategory {
    id: number;
    name: string;
}

export default function BudgetsIndex({
    budgets,
    expense_categories,
}: {
    budgets: BudgetSummary[];
    expense_categories: ExpenseCategory[];
}) {
    const { auth } = usePage<SharedProps>().props;
    const canWrite = auth.workspace?.permissions.includes('budgets.write') ?? false;
    const currency = auth.workspace?.active_business.currency ?? 'IDR';
    const [showForm, setShowForm] = useState(false);

    const today = new Date();
    const firstDay = new Date(today.getFullYear(), today.getMonth(), 1).toISOString().slice(0, 10);
    const lastDay = new Date(today.getFullYear(), today.getMonth() + 1, 0).toISOString().slice(0, 10);

    const form = useForm({
        name: `Anggaran ${today.toLocaleDateString('id-ID', { month: 'long', year: 'numeric' })}`,
        period_type: 'monthly',
        start_date: firstDay,
        end_date: lastDay,
        allocations: expense_categories.slice(0, 3).map((c) => ({
            category_id: c.id,
            planned_amount_minor: 0,
        })),
    });

    const updateAllocation = (categoryId: number, amount: number) => {
        const exists = form.data.allocations.some((a) => a.category_id === categoryId);
        const next = exists
            ? form.data.allocations.map((a) =>
                  a.category_id === categoryId ? { ...a, planned_amount_minor: amount } : a,
              )
            : [...form.data.allocations, { category_id: categoryId, planned_amount_minor: amount }];
        form.setData('allocations', next);
    };

    const submit = (e: FormEvent) => {
        e.preventDefault();
        form.transform((data) => ({
            ...data,
            allocations: data.allocations.filter((a) => a.planned_amount_minor > 0),
        }));
        form.post('/budgets', {
            onSuccess: () => setShowForm(false),
        });
    };

    const handleArchive = (b: BudgetSummary) => {
        if (!window.confirm(`Arsipkan anggaran "${b.name}"?`)) return;
        router.delete(`/budgets/${b.id}`);
    };

    return (
        <AppShell
            title="Anggaran"
            subtitle="Pantau batas pengeluaran per kategori dan periode"
            actions={
                canWrite ? (
                    <Button onClick={() => setShowForm((v) => !v)}>
                        <Plus className="h-4 w-4" aria-hidden="true" />
                        Buat Anggaran
                    </Button>
                ) : undefined
            }
        >
            <Head title="Anggaran — Kasora" />

            {showForm && canWrite && (
                <Card>
                    <CardHeader>
                        <CardTitle>Buat Anggaran Baru</CardTitle>
                        <CardDescription>
                            Realisasi anggaran dihitung otomatis dari transaksi pengeluaran yang sudah diposting.
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submit} className="space-y-4">
                            <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                                <div className="space-y-1.5">
                                    <Label htmlFor="b-name" required>
                                        Nama Anggaran
                                    </Label>
                                    <Input
                                        id="b-name"
                                        value={form.data.name}
                                        onChange={(e) => form.setData('name', e.target.value)}
                                        required
                                    />
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="b-start" required>
                                        Tanggal Mulai
                                    </Label>
                                    <Input
                                        id="b-start"
                                        type="date"
                                        value={form.data.start_date}
                                        onChange={(e) => form.setData('start_date', e.target.value)}
                                        required
                                    />
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="b-end" required>
                                        Tanggal Selesai
                                    </Label>
                                    <Input
                                        id="b-end"
                                        type="date"
                                        value={form.data.end_date}
                                        onChange={(e) => form.setData('end_date', e.target.value)}
                                        required
                                    />
                                </div>
                            </div>

                            <div className="space-y-2.5">
                                <Label>Alokasi per Kategori Pengeluaran ({currency})</Label>
                                <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                                    {expense_categories.map((cat) => {
                                        const current =
                                            form.data.allocations.find((a) => a.category_id === cat.id)
                                                ?.planned_amount_minor ?? 0;
                                        return (
                                            <div
                                                key={cat.id}
                                                className="flex items-center justify-between gap-3 rounded-[10px] border border-border p-3"
                                            >
                                                <span className="text-sm font-medium truncate">{cat.name}</span>
                                                <Input
                                                    type="number"
                                                    min={0}
                                                    inputMode="numeric"
                                                    aria-label={`Anggaran ${cat.name}`}
                                                    value={current || ''}
                                                    onChange={(e) =>
                                                        updateAllocation(cat.id, Number(e.target.value) || 0)
                                                    }
                                                    placeholder="0"
                                                    className="w-36 text-right tabular-nums"
                                                />
                                            </div>
                                        );
                                    })}
                                </div>
                            </div>

                            <div className="flex gap-2">
                                <Button type="submit" disabled={form.processing}>
                                    Simpan Anggaran
                                </Button>
                                <Button variant="outline" onClick={() => setShowForm(false)}>
                                    Batal
                                </Button>
                            </div>
                        </form>
                    </CardContent>
                </Card>
            )}

            {budgets.length === 0 ? (
                <Card>
                    <CardContent className="flex flex-col items-center justify-center py-12 text-center">
                        <PiggyBank className="h-8 w-8 text-muted-foreground mb-3" aria-hidden="true" />
                        <p className="font-medium">Belum ada anggaran aktif</p>
                        <p className="mt-1 text-sm text-muted-foreground">
                            Buat anggaran bulanan atau kustom untuk mengontrol pengeluaran bisnis Anda.
                        </p>
                    </CardContent>
                </Card>
            ) : (
                <div className="space-y-4">
                    {budgets.map((budget) => (
                        <Card key={budget.id}>
                            <CardHeader>
                                <div className="flex items-start justify-between gap-3">
                                    <div>
                                        <CardTitle className="flex items-center gap-2">
                                            <span>{budget.name}</span>
                                            {budget.alert_level !== 'normal' && (
                                                <span
                                                    className={cn(
                                                        'inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-xs font-medium',
                                                        budget.alert_level === 'exceeded'
                                                            ? 'bg-expense/10 text-expense'
                                                            : 'bg-warning/15 text-warning',
                                                    )}
                                                >
                                                    <AlertTriangle className="h-3.5 w-3.5" aria-hidden="true" />
                                                    {budget.alert_level === 'exceeded'
                                                        ? 'Melebihi Batas'
                                                        : 'Mendekati Batas'}
                                                </span>
                                            )}
                                        </CardTitle>
                                        <CardDescription className="tabular-nums">
                                            {budget.start_date} s/d {budget.end_date} · Terpakai{' '}
                                            {formatCurrency(budget.total_actual_minor, currency)} dari{' '}
                                            {formatCurrency(budget.total_planned_minor, currency)} (
                                            {budget.utilization_pct}
                                            %)
                                        </CardDescription>
                                    </div>
                                    {canWrite && (
                                        <Button
                                            variant="ghost"
                                            size="icon"
                                            aria-label={`Arsipkan ${budget.name}`}
                                            onClick={() => handleArchive(budget)}
                                        >
                                            <Archive className="h-4 w-4" aria-hidden="true" />
                                        </Button>
                                    )}
                                </div>
                            </CardHeader>
                            <CardContent className="space-y-3">
                                {budget.items.map((item) => (
                                    <div key={item.id} className="space-y-1.5">
                                        <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
                                            <span className="font-medium">{item.category_name}</span>
                                            <span className="tabular-nums text-xs text-muted-foreground">
                                                Aktual: {formatCurrency(item.actual_spending_minor, currency)} · Sisa:{' '}
                                                {formatCurrency(item.remaining_minor, currency)} ({item.utilization_pct}
                                                %)
                                            </span>
                                        </div>
                                        <div className="h-2 w-full overflow-hidden rounded-full bg-surface-muted">
                                            <div
                                                className={cn(
                                                    'h-full rounded-full transition-all',
                                                    item.alert_level === 'exceeded'
                                                        ? 'bg-expense'
                                                        : item.alert_level === 'warning'
                                                          ? 'bg-warning'
                                                          : 'bg-primary',
                                                )}
                                                style={{ width: `${Math.min(100, item.utilization_pct)}%` }}
                                            />
                                        </div>
                                    </div>
                                ))}
                            </CardContent>
                        </Card>
                    ))}
                </div>
            )}
        </AppShell>
    );
}

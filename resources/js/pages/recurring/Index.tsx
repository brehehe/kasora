import { Head, router, useForm, usePage } from '@inertiajs/react';
import { Pause, Play, Plus, Repeat } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import { formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface RecurringRow {
    id: number;
    transaction_type: string;
    account_name: string;
    category_name: string | null;
    amount_minor: number;
    description: string;
    frequency: string;
    next_run_date: string;
    status: string;
}

interface SelectItem {
    id: number;
    name: string;
    kind?: string;
}

export default function RecurringIndex({
    items,
    accounts,
    categories,
}: {
    items: RecurringRow[];
    accounts: SelectItem[];
    categories: SelectItem[];
}) {
    const { auth } = usePage<SharedProps>().props;
    const canCreate = auth.workspace?.permissions.includes('transactions.create') ?? false;
    const canPost = auth.workspace?.permissions.includes('transactions.post') ?? false;
    const currency = auth.workspace?.active_business.currency ?? 'IDR';
    const [showForm, setShowForm] = useState(false);

    const form = useForm({
        transaction_type: 'expense' as 'income' | 'expense',
        account_id: accounts[0]?.id ?? 0,
        category_id: categories.find((c) => c.kind === 'expense')?.id ?? '',
        amount_minor: 0,
        description: '',
        frequency: 'monthly',
        next_run_date: new Date().toISOString().slice(0, 10),
    });

    const filteredCats = categories.filter((c) => c.kind === form.data.transaction_type);

    const submit = (e: FormEvent) => {
        e.preventDefault();
        form.transform((d) => ({
            ...d,
            category_id: d.category_id ? Number(d.category_id) : null,
        }));
        form.post('/recurring', {
            onSuccess: () => {
                form.reset('amount_minor', 'description');
                setShowForm(false);
            },
        });
    };

    return (
        <AppShell
            title="Transaksi Berulang"
            subtitle="Otomatisasi sewa, gaji, atau langganan rutin"
            actions={
                canCreate ? (
                    <Button onClick={() => setShowForm((v) => !v)}>
                        <Plus className="h-4 w-4" aria-hidden="true" />
                        Buat Jadwal
                    </Button>
                ) : undefined
            }
        >
            <Head title="Transaksi Berulang — Kasora" />

            {showForm && canCreate && (
                <Card>
                    <CardHeader>
                        <CardTitle>Jadwal Transaksi Berulang</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submit} className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                            <div className="space-y-1.5">
                                <Label htmlFor="rec-type">Tipe</Label>
                                <select
                                    id="rec-type"
                                    value={form.data.transaction_type}
                                    onChange={(e) => {
                                        const t = e.target.value as 'income' | 'expense';
                                        const firstCat = categories.find((c) => c.kind === t);
                                        form.setData({
                                            ...form.data,
                                            transaction_type: t,
                                            category_id: firstCat?.id ?? '',
                                        });
                                    }}
                                    className="min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-sm"
                                >
                                    <option value="expense">Pengeluaran</option>
                                    <option value="income">Pemasukan</option>
                                </select>
                            </div>
                            <div className="space-y-1.5">
                                <Label htmlFor="rec-acc">Akun</Label>
                                <select
                                    id="rec-acc"
                                    value={form.data.account_id}
                                    onChange={(e) => form.setData('account_id', Number(e.target.value))}
                                    className="min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-sm"
                                >
                                    {accounts.map((a) => (
                                        <option key={a.id} value={a.id}>
                                            {a.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="space-y-1.5">
                                <Label htmlFor="rec-cat">Kategori</Label>
                                <select
                                    id="rec-cat"
                                    value={form.data.category_id}
                                    onChange={(e) => form.setData('category_id', Number(e.target.value))}
                                    className="min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-sm"
                                >
                                    {filteredCats.map((c) => (
                                        <option key={c.id} value={c.id}>
                                            {c.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="space-y-1.5">
                                <Label htmlFor="rec-freq">Frekuensi</Label>
                                <select
                                    id="rec-freq"
                                    value={form.data.frequency}
                                    onChange={(e) => form.setData('frequency', e.target.value)}
                                    className="min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-sm"
                                >
                                    <option value="weekly">Mingguan</option>
                                    <option value="monthly">Bulanan</option>
                                    <option value="yearly">Tahunan</option>
                                </select>
                            </div>
                            <div className="space-y-1.5">
                                <Label htmlFor="rec-amt" required>
                                    Nominal ({currency})
                                </Label>
                                <Input
                                    id="rec-amt"
                                    type="number"
                                    min={1}
                                    value={form.data.amount_minor || ''}
                                    onChange={(e) => form.setData('amount_minor', Number(e.target.value) || 0)}
                                    required
                                />
                            </div>
                            <div className="space-y-1.5">
                                <Label htmlFor="rec-date" required>
                                    Jadwal Berikutnya
                                </Label>
                                <Input
                                    id="rec-date"
                                    type="date"
                                    value={form.data.next_run_date}
                                    onChange={(e) => form.setData('next_run_date', e.target.value)}
                                    required
                                />
                            </div>
                            <div className="space-y-1.5 sm:col-span-2">
                                <Label htmlFor="rec-desc" required>
                                    Deskripsi
                                </Label>
                                <Input
                                    id="rec-desc"
                                    value={form.data.description}
                                    onChange={(e) => form.setData('description', e.target.value)}
                                    placeholder="Sewa Kantor Bulanan"
                                    required
                                />
                            </div>
                            <div className="flex gap-2 sm:col-span-2">
                                <Button type="submit" disabled={form.processing}>
                                    Simpan Jadwal
                                </Button>
                                <Button variant="outline" onClick={() => setShowForm(false)}>
                                    Batal
                                </Button>
                            </div>
                        </form>
                    </CardContent>
                </Card>
            )}

            {items.length === 0 ? (
                <Card>
                    <CardContent className="flex flex-col items-center justify-center py-12 text-center">
                        <Repeat className="h-8 w-8 text-muted-foreground mb-3" aria-hidden="true" />
                        <p className="font-medium">Belum ada jadwal transaksi berulang</p>
                    </CardContent>
                </Card>
            ) : (
                <Card>
                    <CardContent className="divide-y divide-border p-0">
                        {items.map((item) => (
                            <div
                                key={item.id}
                                className="flex flex-col gap-3 px-5 py-4 sm:flex-row sm:items-center sm:justify-between"
                            >
                                <div className="min-w-0">
                                    <p className="font-medium">{item.description}</p>
                                    <p className="text-xs text-muted-foreground tabular-nums">
                                        {item.account_name} · {item.frequency} · Berikutnya: {item.next_run_date} ·{' '}
                                        {item.status}
                                    </p>
                                </div>
                                <div className="flex items-center gap-2 shrink-0">
                                    <span className="font-semibold tabular-nums mr-2">
                                        {formatCurrency(item.amount_minor, currency)}
                                    </span>
                                    {item.status === 'active' && canPost && (
                                        <Button size="sm" onClick={() => router.post(`/recurring/${item.id}/run`)}>
                                            <Play className="h-3.5 w-3.5" aria-hidden="true" />
                                            Jalankan
                                        </Button>
                                    )}
                                    {canCreate && (
                                        <Button
                                            size="sm"
                                            variant="outline"
                                            onClick={() => router.post(`/recurring/${item.id}/toggle`)}
                                        >
                                            <Pause className="h-3.5 w-3.5" aria-hidden="true" />
                                            {item.status === 'active' ? 'Jeda' : 'Aktifkan'}
                                        </Button>
                                    )}
                                </div>
                            </div>
                        ))}
                    </CardContent>
                </Card>
            )}
        </AppShell>
    );
}

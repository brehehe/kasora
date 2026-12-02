import { Head, router, useForm, usePage } from '@inertiajs/react';
import { Archive, Plus } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import type { SharedProps } from '@/types';

interface CategoryItem {
    id: number;
    name: string;
    kind: 'income' | 'expense';
    chart_of_account_id: number;
    is_default: boolean;
}

interface CoaItem {
    id: number;
    code: string;
    name: string;
    classification: string;
}

export default function CategoriesIndex({ categories, coas }: { categories: CategoryItem[]; coas: CoaItem[] }) {
    const { auth } = usePage<SharedProps>().props;
    const canWrite = auth.workspace?.permissions.includes('accounts.write') ?? false;
    const [showForm, setShowForm] = useState(false);

    const form = useForm({
        name: '',
        kind: 'expense' as 'income' | 'expense',
        chart_of_account_id: coas.find((c) => c.classification === 'expense')?.id ?? coas[0]?.id ?? 0,
    });

    const filteredCoas = coas.filter((c) =>
        form.data.kind === 'income' ? c.classification === 'revenue' : c.classification === 'expense',
    );

    const submit = (e: FormEvent) => {
        e.preventDefault();
        form.post('/categories', {
            onSuccess: () => {
                form.reset('name');
                setShowForm(false);
            },
        });
    };

    const handleArchive = (cat: CategoryItem) => {
        if (!window.confirm(`Arsipkan kategori "${cat.name}"?`)) return;
        router.delete(`/categories/${cat.id}`);
    };

    const incomeCats = categories.filter((c) => c.kind === 'income');
    const expenseCats = categories.filter((c) => c.kind === 'expense');

    return (
        <AppShell
            title="Kategori Transaksi"
            subtitle="Pemetaan kategori pemasukan dan pengeluaran ke buku besar"
            actions={
                canWrite ? (
                    <Button onClick={() => setShowForm((v) => !v)}>
                        <Plus className="h-4 w-4" aria-hidden="true" />
                        Tambah Kategori
                    </Button>
                ) : undefined
            }
        >
            <Head title="Kategori — Kasora" />

            {showForm && canWrite && (
                <Card>
                    <CardHeader>
                        <CardTitle>Tambah Kategori</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submit} className="grid grid-cols-1 gap-4 sm:grid-cols-3 sm:items-end">
                            <div className="space-y-1.5">
                                <Label htmlFor="cat-kind" required>
                                    Jenis
                                </Label>
                                <select
                                    id="cat-kind"
                                    value={form.data.kind}
                                    onChange={(e) => {
                                        const kind = e.target.value as 'income' | 'expense';
                                        const firstCoa = coas.find((c) =>
                                            kind === 'income'
                                                ? c.classification === 'revenue'
                                                : c.classification === 'expense',
                                        );
                                        form.setData({
                                            ...form.data,
                                            kind,
                                            chart_of_account_id: firstCoa?.id ?? form.data.chart_of_account_id,
                                        });
                                    }}
                                    className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm"
                                >
                                    <option value="income">Pemasukan</option>
                                    <option value="expense">Pengeluaran</option>
                                </select>
                            </div>

                            <div className="space-y-1.5">
                                <Label htmlFor="cat-name" required>
                                    Nama Kategori
                                </Label>
                                <Input
                                    id="cat-name"
                                    value={form.data.name}
                                    onChange={(e) => form.setData('name', e.target.value)}
                                    placeholder="Langganan Software"
                                    required
                                />
                            </div>

                            <div className="space-y-1.5">
                                <Label htmlFor="cat-coa" required>
                                    Akun Buku Besar
                                </Label>
                                <select
                                    id="cat-coa"
                                    value={form.data.chart_of_account_id}
                                    onChange={(e) => form.setData('chart_of_account_id', Number(e.target.value))}
                                    className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm"
                                >
                                    {filteredCoas.map((c) => (
                                        <option key={c.id} value={c.id}>
                                            {c.code} — {c.name}
                                        </option>
                                    ))}
                                </select>
                            </div>

                            <div className="flex gap-2 sm:col-span-3">
                                <Button type="submit" disabled={form.processing}>
                                    Simpan Kategori
                                </Button>
                                <Button variant="outline" onClick={() => setShowForm(false)}>
                                    Batal
                                </Button>
                            </div>
                        </form>
                    </CardContent>
                </Card>
            )}

            <div className="grid grid-cols-1 gap-5 lg:grid-cols-2">
                <Card>
                    <CardHeader>
                        <CardTitle className="text-income">Pemasukan ({incomeCats.length})</CardTitle>
                        <CardDescription>Kategori pendapatan yang terhubung ke akun Revenue</CardDescription>
                    </CardHeader>
                    <CardContent className="divide-y divide-border p-0">
                        {incomeCats.map((cat) => (
                            <div key={cat.id} className="flex items-center justify-between px-5 py-3">
                                <span className="text-sm font-medium">{cat.name}</span>
                                {canWrite && !cat.is_default && (
                                    <Button
                                        variant="ghost"
                                        size="icon"
                                        aria-label={`Arsipkan ${cat.name}`}
                                        onClick={() => handleArchive(cat)}
                                    >
                                        <Archive className="h-4 w-4" />
                                    </Button>
                                )}
                            </div>
                        ))}
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle className="text-expense">Pengeluaran ({expenseCats.length})</CardTitle>
                        <CardDescription>Kategori biaya yang terhubung ke akun Expense</CardDescription>
                    </CardHeader>
                    <CardContent className="divide-y divide-border p-0">
                        {expenseCats.map((cat) => (
                            <div key={cat.id} className="flex items-center justify-between px-5 py-3">
                                <span className="text-sm font-medium">{cat.name}</span>
                                {canWrite && !cat.is_default && (
                                    <Button
                                        variant="ghost"
                                        size="icon"
                                        aria-label={`Arsipkan ${cat.name}`}
                                        onClick={() => handleArchive(cat)}
                                    >
                                        <Archive className="h-4 w-4" />
                                    </Button>
                                )}
                            </div>
                        ))}
                    </CardContent>
                </Card>
            </div>
        </AppShell>
    );
}

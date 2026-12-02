import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { ArrowDownLeft, ArrowLeftRight, ArrowUpRight, Download, Plus, Search } from 'lucide-react';
import { type FormEvent, useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import { cn, formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface TransactionRow {
    id: number;
    reference: string;
    transaction_type: 'income' | 'expense' | 'transfer';
    account_id: number;
    account_name: string;
    destination_account_name: string | null;
    category_name: string | null;
    contact_name: string | null;
    amount_minor: number;
    currency: string;
    transaction_date: string;
    description: string;
    status: 'draft' | 'posted' | 'reversed';
}

interface SelectOption {
    id: number;
    name: string;
    kind?: string;
}

interface Filters {
    search: string;
    transaction_type: string;
    status: string;
    account_id: number | null;
}

const statusLabel: Record<string, string> = {
    draft: 'Draft',
    pending_approval: 'Menunggu Persetujuan',
    posted: 'Diposting',
    reversed: 'Dibalik',
};

export default function TransactionsIndex({
    transactions,
    accounts,
    categories,
    contacts,
    filters,
}: {
    transactions: TransactionRow[];
    accounts: SelectOption[];
    categories: SelectOption[];
    contacts: SelectOption[];
    filters: Filters;
}) {
    const { auth } = usePage<SharedProps>().props;
    const url = usePage().url;
    const canCreate = auth.workspace?.permissions.includes('transactions.create') ?? false;
    const canPost = auth.workspace?.permissions.includes('transactions.post') ?? false;
    const canExport = auth.workspace?.permissions.includes('reports.export') ?? false;
    const currency = auth.workspace?.active_business.currency ?? 'IDR';

    const [showForm, setShowForm] = useState(url.includes('new=1'));
    const [search, setSearch] = useState(filters.search);
    const [txTypeFilter, setTxTypeFilter] = useState(filters.transaction_type);
    const [statusFilter, setStatusFilter] = useState(filters.status);

    useEffect(() => {
        if (url.includes('new=1') && canCreate) {
            setShowForm(true);
        }
    }, [url, canCreate]);

    const form = useForm({
        transaction_type: 'expense' as 'income' | 'expense' | 'transfer',
        account_id: accounts[0]?.id ?? 0,
        destination_account_id: accounts[1]?.id ?? '',
        category_id: categories.find((c) => c.kind === 'expense')?.id ?? '',
        contact_id: '',
        amount_minor: 0,
        transaction_date: new Date().toISOString().slice(0, 10),
        description: '',
        notes: '',
        idempotency_key: `tx_${Date.now()}`,
        post_now: canPost,
    });

    const filteredCategories = categories.filter((c) => c.kind === form.data.transaction_type);

    const submitTransaction = (e: FormEvent) => {
        e.preventDefault();
        form.transform((data) => ({
            ...data,
            destination_account_id:
                data.transaction_type === 'transfer' && data.destination_account_id
                    ? Number(data.destination_account_id)
                    : null,
            category_id: data.transaction_type !== 'transfer' && data.category_id ? Number(data.category_id) : null,
            contact_id: data.contact_id ? Number(data.contact_id) : null,
        }));
        form.post('/transactions', {
            onSuccess: () => {
                setShowForm(false);
                form.setData({
                    ...form.data,
                    amount_minor: 0,
                    description: '',
                    notes: '',
                    idempotency_key: `tx_${Date.now()}`,
                });
            },
        });
    };

    const applyFilters = (e: FormEvent) => {
        e.preventDefault();
        router.get(
            '/transactions',
            {
                search: search || undefined,
                transaction_type: txTypeFilter || undefined,
                status: statusFilter || undefined,
            },
            { preserveState: true, replace: true },
        );
    };

    return (
        <AppShell
            title="Transaksi"
            subtitle="Catat pemasukan, pengeluaran, dan transfer antar akun"
            actions={
                <div className="flex items-center gap-2">
                    {canExport && (
                        <a
                            href="/transactions/export"
                            className="inline-flex min-h-[44px] items-center gap-2 rounded-[10px] border border-border bg-surface px-3.5 text-sm font-medium hover:bg-surface-muted"
                        >
                            <Download className="h-4 w-4" aria-hidden="true" />
                            <span className="hidden sm:inline">Ekspor CSV</span>
                        </a>
                    )}
                    {canCreate && (
                        <Button onClick={() => setShowForm((v) => !v)}>
                            <Plus className="h-4 w-4" aria-hidden="true" />
                            Catat Transaksi
                        </Button>
                    )}
                </div>
            }
        >
            <Head title="Transaksi — Kasora" />

            {showForm && canCreate && (
                <Card>
                    <CardHeader>
                        <CardTitle>Catat Transaksi Baru</CardTitle>
                        <CardDescription>
                            {accounts.length === 0
                                ? 'Buat akun keuangan terlebih dahulu sebelum mencatat transaksi.'
                                : 'Transfer antar akun memindahkan saldo tanpa menambah pemasukan atau pengeluaran.'}
                        </CardDescription>
                    </CardHeader>
                    {accounts.length > 0 && (
                        <CardContent>
                            <form onSubmit={submitTransaction} className="space-y-4">
                                <div className="grid grid-cols-3 gap-2">
                                    {(['income', 'expense', 'transfer'] as const).map((t) => (
                                        <button
                                            key={t}
                                            type="button"
                                            onClick={() => {
                                                const firstCat = categories.find((c) => c.kind === t);
                                                form.setData({
                                                    ...form.data,
                                                    transaction_type: t,
                                                    category_id: firstCat?.id ?? '',
                                                });
                                            }}
                                            className={cn(
                                                'min-h-[44px] rounded-[10px] border px-3 text-sm font-medium transition-colors cursor-pointer',
                                                form.data.transaction_type === t
                                                    ? 'border-primary bg-primary/10 text-primary'
                                                    : 'border-border bg-surface text-muted-foreground hover:text-foreground',
                                            )}
                                        >
                                            {t === 'income'
                                                ? 'Pemasukan'
                                                : t === 'expense'
                                                  ? 'Pengeluaran'
                                                  : 'Transfer'}
                                        </button>
                                    ))}
                                </div>

                                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                    <div className="space-y-1.5">
                                        <Label htmlFor="tx-account" required>
                                            {form.data.transaction_type === 'transfer' ? 'Dari Akun' : 'Akun'}
                                        </Label>
                                        <select
                                            id="tx-account"
                                            value={form.data.account_id}
                                            onChange={(e) => form.setData('account_id', Number(e.target.value))}
                                            className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm"
                                        >
                                            {accounts.map((a) => (
                                                <option key={a.id} value={a.id}>
                                                    {a.name}
                                                </option>
                                            ))}
                                        </select>
                                    </div>

                                    {form.data.transaction_type === 'transfer' ? (
                                        <div className="space-y-1.5">
                                            <Label htmlFor="tx-dest" required>
                                                Ke Akun Tujuan
                                            </Label>
                                            <select
                                                id="tx-dest"
                                                value={form.data.destination_account_id}
                                                onChange={(e) =>
                                                    form.setData('destination_account_id', Number(e.target.value))
                                                }
                                                className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm"
                                                required
                                            >
                                                <option value="">Pilih akun tujuan</option>
                                                {accounts
                                                    .filter((a) => a.id !== form.data.account_id)
                                                    .map((a) => (
                                                        <option key={a.id} value={a.id}>
                                                            {a.name}
                                                        </option>
                                                    ))}
                                            </select>
                                        </div>
                                    ) : (
                                        <div className="space-y-1.5">
                                            <Label htmlFor="tx-category" required>
                                                Kategori
                                            </Label>
                                            <select
                                                id="tx-category"
                                                value={form.data.category_id}
                                                onChange={(e) => form.setData('category_id', Number(e.target.value))}
                                                className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm"
                                                required
                                            >
                                                {filteredCategories.map((c) => (
                                                    <option key={c.id} value={c.id}>
                                                        {c.name}
                                                    </option>
                                                ))}
                                            </select>
                                        </div>
                                    )}

                                    <div className="space-y-1.5">
                                        <Label htmlFor="tx-amount" required>
                                            Nominal ({currency})
                                        </Label>
                                        <Input
                                            id="tx-amount"
                                            type="number"
                                            min={1}
                                            inputMode="numeric"
                                            value={form.data.amount_minor || ''}
                                            onChange={(e) => form.setData('amount_minor', Number(e.target.value) || 0)}
                                            placeholder="150000"
                                            required
                                        />
                                        {form.errors.amount_minor && (
                                            <p className="text-xs text-expense">{form.errors.amount_minor}</p>
                                        )}
                                    </div>

                                    <div className="space-y-1.5">
                                        <Label htmlFor="tx-date" required>
                                            Tanggal
                                        </Label>
                                        <Input
                                            id="tx-date"
                                            type="date"
                                            value={form.data.transaction_date}
                                            onChange={(e) => form.setData('transaction_date', e.target.value)}
                                            required
                                        />
                                    </div>

                                    <div className="space-y-1.5">
                                        <Label htmlFor="tx-desc" required>
                                            Deskripsi
                                        </Label>
                                        <Input
                                            id="tx-desc"
                                            value={form.data.description}
                                            onChange={(e) => form.setData('description', e.target.value)}
                                            placeholder="Pembayaran invoice #012"
                                            required
                                        />
                                    </div>

                                    <div className="space-y-1.5">
                                        <Label htmlFor="tx-contact">Kontak (Opsional)</Label>
                                        <select
                                            id="tx-contact"
                                            value={form.data.contact_id}
                                            onChange={(e) => form.setData('contact_id', e.target.value)}
                                            className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm"
                                        >
                                            <option value="">Tanpa kontak</option>
                                            {contacts.map((c) => (
                                                <option key={c.id} value={c.id}>
                                                    {c.name}
                                                </option>
                                            ))}
                                        </select>
                                    </div>
                                </div>

                                {canPost && (
                                    <label className="flex items-center gap-2 text-sm cursor-pointer">
                                        <input
                                            type="checkbox"
                                            checked={form.data.post_now}
                                            onChange={(e) => form.setData('post_now', e.target.checked)}
                                            className="h-4 w-4 accent-primary"
                                        />
                                        Langsung posting ke buku besar dan perbarui saldo akun
                                    </label>
                                )}

                                <div className="flex gap-2">
                                    <Button type="submit" disabled={form.processing}>
                                        {form.processing
                                            ? 'Menyimpan...'
                                            : form.data.post_now
                                              ? 'Simpan & Posting'
                                              : 'Simpan Draft'}
                                    </Button>
                                    <Button variant="outline" onClick={() => setShowForm(false)}>
                                        Batal
                                    </Button>
                                </div>
                            </form>
                        </CardContent>
                    )}
                </Card>
            )}

            {/* Search & Filters */}
            <form onSubmit={applyFilters} className="grid grid-cols-1 gap-2.5 sm:grid-cols-[1fr_160px_150px_auto]">
                <div className="relative">
                    <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
                    <Input
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                        placeholder="Cari deskripsi atau referensi..."
                        className="pl-9"
                    />
                </div>
                <select
                    value={txTypeFilter}
                    onChange={(e) => setTxTypeFilter(e.target.value)}
                    aria-label="Filter tipe transaksi"
                    className="min-h-[44px] rounded-[10px] border border-border bg-surface px-3 text-sm"
                >
                    <option value="">Semua Tipe</option>
                    <option value="income">Pemasukan</option>
                    <option value="expense">Pengeluaran</option>
                    <option value="transfer">Transfer</option>
                </select>
                <select
                    value={statusFilter}
                    onChange={(e) => setStatusFilter(e.target.value)}
                    aria-label="Filter status transaksi"
                    className="min-h-[44px] rounded-[10px] border border-border bg-surface px-3 text-sm"
                >
                    <option value="">Semua Status</option>
                    <option value="draft">Draft</option>
                    <option value="pending_approval">Menunggu Persetujuan</option>
                    <option value="posted">Diposting</option>
                    <option value="reversed">Dibalik</option>
                </select>
                <Button type="submit" variant="secondary">
                    Terapkan
                </Button>
            </form>

            {/* Responsive Transactions List / Table */}
            {transactions.length === 0 ? (
                <Card>
                    <CardContent className="py-12 text-center">
                        <p className="font-medium">Belum ada transaksi</p>
                        <p className="mt-1 text-sm text-muted-foreground">
                            Catat transaksi pertama Anda atau ubah filter pencarian.
                        </p>
                    </CardContent>
                </Card>
            ) : (
                <Card>
                    <CardContent className="divide-y divide-border p-0">
                        {transactions.map((tx) => {
                            const Icon =
                                tx.transaction_type === 'income'
                                    ? ArrowDownLeft
                                    : tx.transaction_type === 'expense'
                                      ? ArrowUpRight
                                      : ArrowLeftRight;
                            const sign =
                                tx.transaction_type === 'income' ? '+' : tx.transaction_type === 'expense' ? '-' : '';
                            const amountColor =
                                tx.transaction_type === 'income'
                                    ? 'text-income'
                                    : tx.transaction_type === 'expense'
                                      ? 'text-expense'
                                      : 'text-foreground';

                            return (
                                <Link
                                    key={tx.id}
                                    href={`/transactions/${tx.id}`}
                                    className="flex items-center justify-between gap-3 px-4 py-3.5 hover:bg-surface-muted transition-colors sm:px-6"
                                >
                                    <div className="flex items-center gap-3 min-w-0">
                                        <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-[10px] bg-surface-muted">
                                            <Icon className={cn('h-4 w-4', amountColor)} aria-hidden="true" />
                                        </div>
                                        <div className="min-w-0">
                                            <p className="truncate font-medium text-foreground">{tx.description}</p>
                                            <p className="truncate text-xs text-muted-foreground tabular-nums">
                                                {tx.transaction_date} · {tx.account_name}
                                                {tx.destination_account_name ? ` → ${tx.destination_account_name}` : ''}
                                                {tx.category_name ? ` · ${tx.category_name}` : ''}
                                            </p>
                                        </div>
                                    </div>

                                    <div className="text-right shrink-0">
                                        <p className={cn('font-semibold tabular-nums', amountColor)}>
                                            {sign}
                                            {formatCurrency(tx.amount_minor, tx.currency)}
                                        </p>
                                        <span className="inline-block rounded-full bg-surface-muted px-2 py-0.5 text-[11px] font-medium text-muted-foreground">
                                            {statusLabel[tx.status] ?? tx.status}
                                        </span>
                                    </div>
                                </Link>
                            );
                        })}
                    </CardContent>
                </Card>
            )}
        </AppShell>
    );
}

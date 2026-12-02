import { Head, router, useForm, usePage } from '@inertiajs/react';
import { CheckCircle2, FileText, Plus } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import { formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface InvoiceRow {
    id: number;
    invoice_number: string;
    contact_name: string;
    issue_date: string;
    due_date: string;
    status: string;
    currency: string;
    total_minor: number;
    paid_minor: number;
}

interface SelectItem {
    id: number;
    name: string;
}

export default function InvoicesIndex({
    invoices,
    contacts,
    accounts,
    income_categories,
}: {
    invoices: InvoiceRow[];
    contacts: SelectItem[];
    accounts: SelectItem[];
    income_categories: SelectItem[];
}) {
    const { auth } = usePage<SharedProps>().props;
    const canCreate = auth.workspace?.permissions.includes('transactions.create') ?? false;
    const canPost = auth.workspace?.permissions.includes('transactions.post') ?? false;
    const currency = auth.workspace?.active_business.currency ?? 'IDR';
    const [showForm, setShowForm] = useState(false);

    const today = new Date().toISOString().slice(0, 10);
    const form = useForm({
        contact_id: contacts[0]?.id ?? 0,
        issue_date: today,
        due_date: today,
        description: '',
        category_id: income_categories[0]?.id ?? '',
        quantity: 1,
        unit_price_minor: 0,
        notes: '',
    });

    const submit = (e: FormEvent) => {
        e.preventDefault();
        form.transform((d) => ({
            ...d,
            category_id: d.category_id ? Number(d.category_id) : null,
        }));
        form.post('/invoices', {
            onSuccess: () => {
                form.reset('description', 'unit_price_minor', 'notes');
                setShowForm(false);
            },
        });
    };

    const payFull = (inv: InvoiceRow) => {
        if (accounts.length === 0) return;
        const remaining = inv.total_minor - inv.paid_minor;
        if (
            !window.confirm(
                `Catat pelunasan ${inv.invoice_number} sebesar ${formatCurrency(remaining, inv.currency)} ke ${accounts[0].name}?`,
            )
        )
            return;
        router.post(`/invoices/${inv.id}/pay`, {
            account_id: accounts[0].id,
            amount_minor: remaining,
            payment_date: today,
        });
    };

    return (
        <AppShell
            title="Faktur Penjualan (AR)"
            subtitle="Kelola tagihan ke pelanggan dan pelunasan piutang"
            actions={
                canCreate ? (
                    <Button onClick={() => setShowForm((v) => !v)}>
                        <Plus className="h-4 w-4" aria-hidden="true" />
                        Buat Faktur
                    </Button>
                ) : undefined
            }
        >
            <Head title="Faktur Penjualan — Kasora" />

            {showForm && canCreate && (
                <Card>
                    <CardHeader>
                        <CardTitle>Buat Faktur Baru</CardTitle>
                        <CardDescription>
                            {contacts.length === 0
                                ? 'Tambahkan kontak pelanggan terlebih dahulu.'
                                : 'Pelunasan faktur otomatis mencatat pemasukan ke buku besar.'}
                        </CardDescription>
                    </CardHeader>
                    {contacts.length > 0 && (
                        <CardContent>
                            <form onSubmit={submit} className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                <div className="space-y-1.5">
                                    <Label htmlFor="inv-contact" required>
                                        Pelanggan
                                    </Label>
                                    <select
                                        id="inv-contact"
                                        value={form.data.contact_id}
                                        onChange={(e) => form.setData('contact_id', Number(e.target.value))}
                                        className="min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-sm"
                                    >
                                        {contacts.map((c) => (
                                            <option key={c.id} value={c.id}>
                                                {c.name}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="inv-cat">Kategori Pendapatan</Label>
                                    <select
                                        id="inv-cat"
                                        value={form.data.category_id}
                                        onChange={(e) => form.setData('category_id', Number(e.target.value))}
                                        className="min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-sm"
                                    >
                                        {income_categories.map((c) => (
                                            <option key={c.id} value={c.id}>
                                                {c.name}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="inv-issue" required>
                                        Tanggal Terbit
                                    </Label>
                                    <Input
                                        id="inv-issue"
                                        type="date"
                                        value={form.data.issue_date}
                                        onChange={(e) => form.setData('issue_date', e.target.value)}
                                        required
                                    />
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="inv-due" required>
                                        Jatuh Tempo
                                    </Label>
                                    <Input
                                        id="inv-due"
                                        type="date"
                                        value={form.data.due_date}
                                        onChange={(e) => form.setData('due_date', e.target.value)}
                                        required
                                    />
                                </div>
                                <div className="space-y-1.5 sm:col-span-2">
                                    <Label htmlFor="inv-desc" required>
                                        Deskripsi Item
                                    </Label>
                                    <Input
                                        id="inv-desc"
                                        value={form.data.description}
                                        onChange={(e) => form.setData('description', e.target.value)}
                                        placeholder="Jasa Pembuatan Website"
                                        required
                                    />
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="inv-qty" required>
                                        Kuantitas
                                    </Label>
                                    <Input
                                        id="inv-qty"
                                        type="number"
                                        min={1}
                                        value={form.data.quantity}
                                        onChange={(e) => form.setData('quantity', Number(e.target.value) || 1)}
                                        required
                                    />
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="inv-price" required>
                                        Harga Satuan ({currency})
                                    </Label>
                                    <Input
                                        id="inv-price"
                                        type="number"
                                        min={1}
                                        value={form.data.unit_price_minor || ''}
                                        onChange={(e) => form.setData('unit_price_minor', Number(e.target.value) || 0)}
                                        required
                                    />
                                </div>
                                <div className="flex gap-2 sm:col-span-2">
                                    <Button type="submit" disabled={form.processing}>
                                        Simpan Faktur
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

            {invoices.length === 0 ? (
                <Card>
                    <CardContent className="flex flex-col items-center justify-center py-12 text-center">
                        <FileText className="h-8 w-8 text-muted-foreground mb-3" aria-hidden="true" />
                        <p className="font-medium">Belum ada faktur penjualan</p>
                    </CardContent>
                </Card>
            ) : (
                <Card>
                    <CardContent className="divide-y divide-border p-0">
                        {invoices.map((inv) => {
                            const remaining = inv.total_minor - inv.paid_minor;
                            return (
                                <div
                                    key={inv.id}
                                    className="flex flex-col gap-3 px-5 py-4 sm:flex-row sm:items-center sm:justify-between"
                                >
                                    <div className="min-w-0">
                                        <p className="font-medium">
                                            {inv.invoice_number} · {inv.contact_name}
                                        </p>
                                        <p className="text-xs text-muted-foreground tabular-nums">
                                            Terbit: {inv.issue_date} · Jatuh tempo: {inv.due_date} · Status:{' '}
                                            {inv.status}
                                        </p>
                                    </div>
                                    <div className="flex items-center gap-3 shrink-0">
                                        <div className="text-right">
                                            <p className="font-semibold tabular-nums">
                                                {formatCurrency(inv.total_minor, inv.currency)}
                                            </p>
                                            <p className="text-xs text-muted-foreground tabular-nums">
                                                Terbayar: {formatCurrency(inv.paid_minor, inv.currency)}
                                            </p>
                                        </div>
                                        {remaining > 0 && canPost && accounts.length > 0 && (
                                            <Button size="sm" onClick={() => payFull(inv)}>
                                                <CheckCircle2 className="h-4 w-4" aria-hidden="true" />
                                                Lunasi
                                            </Button>
                                        )}
                                    </div>
                                </div>
                            );
                        })}
                    </CardContent>
                </Card>
            )}
        </AppShell>
    );
}

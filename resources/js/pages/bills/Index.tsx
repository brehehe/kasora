import { Head, router, useForm, usePage } from '@inertiajs/react';
import { CheckCircle2, FileSpreadsheet, Plus } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import { formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface BillRow {
    id: number;
    bill_number: string;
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

export default function BillsIndex({
    bills,
    contacts,
    accounts,
    expense_categories,
}: {
    bills: BillRow[];
    contacts: SelectItem[];
    accounts: SelectItem[];
    expense_categories: SelectItem[];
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
        category_id: expense_categories[0]?.id ?? '',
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
        form.post('/bills', {
            onSuccess: () => {
                form.reset('description', 'unit_price_minor', 'notes');
                setShowForm(false);
            },
        });
    };

    const payFull = (bill: BillRow) => {
        if (accounts.length === 0) return;
        const remaining = bill.total_minor - bill.paid_minor;
        if (
            !window.confirm(
                `Bayar tagihan ${bill.bill_number} sebesar ${formatCurrency(remaining, bill.currency)} dari ${accounts[0].name}?`,
            )
        )
            return;
        router.post(`/bills/${bill.id}/pay`, {
            account_id: accounts[0].id,
            amount_minor: remaining,
            payment_date: today,
        });
    };

    return (
        <AppShell
            title="Tagihan Pemasok (AP)"
            subtitle="Catat tagihan dari pemasok dan jadwal pembayaran utang"
            actions={
                canCreate ? (
                    <Button onClick={() => setShowForm((v) => !v)}>
                        <Plus className="h-4 w-4" aria-hidden="true" />
                        Catat Tagihan
                    </Button>
                ) : undefined
            }
        >
            <Head title="Tagihan Pemasok — Kasora" />

            {showForm && canCreate && (
                <Card>
                    <CardHeader>
                        <CardTitle>Catat Tagihan Pemasok</CardTitle>
                        <CardDescription>
                            {contacts.length === 0
                                ? 'Tambahkan kontak pemasok terlebih dahulu.'
                                : 'Pembayaran tagihan otomatis mencatat pengeluaran ke buku besar.'}
                        </CardDescription>
                    </CardHeader>
                    {contacts.length > 0 && (
                        <CardContent>
                            <form onSubmit={submit} className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                <div className="space-y-1.5">
                                    <Label htmlFor="bill-contact" required>
                                        Pemasok
                                    </Label>
                                    <select
                                        id="bill-contact"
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
                                    <Label htmlFor="bill-cat">Kategori Beban</Label>
                                    <select
                                        id="bill-cat"
                                        value={form.data.category_id}
                                        onChange={(e) => form.setData('category_id', Number(e.target.value))}
                                        className="min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-sm"
                                    >
                                        {expense_categories.map((c) => (
                                            <option key={c.id} value={c.id}>
                                                {c.name}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="bill-issue" required>
                                        Tanggal Tagihan
                                    </Label>
                                    <Input
                                        id="bill-issue"
                                        type="date"
                                        value={form.data.issue_date}
                                        onChange={(e) => form.setData('issue_date', e.target.value)}
                                        required
                                    />
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="bill-due" required>
                                        Jatuh Tempo
                                    </Label>
                                    <Input
                                        id="bill-due"
                                        type="date"
                                        value={form.data.due_date}
                                        onChange={(e) => form.setData('due_date', e.target.value)}
                                        required
                                    />
                                </div>
                                <div className="space-y-1.5 sm:col-span-2">
                                    <Label htmlFor="bill-desc" required>
                                        Deskripsi
                                    </Label>
                                    <Input
                                        id="bill-desc"
                                        value={form.data.description}
                                        onChange={(e) => form.setData('description', e.target.value)}
                                        placeholder="Langganan Cloud Server"
                                        required
                                    />
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="bill-qty" required>
                                        Kuantitas
                                    </Label>
                                    <Input
                                        id="bill-qty"
                                        type="number"
                                        min={1}
                                        value={form.data.quantity}
                                        onChange={(e) => form.setData('quantity', Number(e.target.value) || 1)}
                                        required
                                    />
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="bill-price" required>
                                        Harga Satuan ({currency})
                                    </Label>
                                    <Input
                                        id="bill-price"
                                        type="number"
                                        min={1}
                                        value={form.data.unit_price_minor || ''}
                                        onChange={(e) => form.setData('unit_price_minor', Number(e.target.value) || 0)}
                                        required
                                    />
                                </div>
                                <div className="flex gap-2 sm:col-span-2">
                                    <Button type="submit" disabled={form.processing}>
                                        Simpan Tagihan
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

            {bills.length === 0 ? (
                <Card>
                    <CardContent className="flex flex-col items-center justify-center py-12 text-center">
                        <FileSpreadsheet className="h-8 w-8 text-muted-foreground mb-3" aria-hidden="true" />
                        <p className="font-medium">Belum ada tagihan pemasok</p>
                    </CardContent>
                </Card>
            ) : (
                <Card>
                    <CardContent className="divide-y divide-border p-0">
                        {bills.map((bill) => {
                            const remaining = bill.total_minor - bill.paid_minor;
                            return (
                                <div
                                    key={bill.id}
                                    className="flex flex-col gap-3 px-5 py-4 sm:flex-row sm:items-center sm:justify-between"
                                >
                                    <div className="min-w-0">
                                        <p className="font-medium">
                                            {bill.bill_number} · {bill.contact_name}
                                        </p>
                                        <p className="text-xs text-muted-foreground tabular-nums">
                                            Terbit: {bill.issue_date} · Jatuh tempo: {bill.due_date} · Status:{' '}
                                            {bill.status}
                                        </p>
                                    </div>
                                    <div className="flex items-center gap-3 shrink-0">
                                        <div className="text-right">
                                            <p className="font-semibold tabular-nums">
                                                {formatCurrency(bill.total_minor, bill.currency)}
                                            </p>
                                            <p className="text-xs text-muted-foreground tabular-nums">
                                                Terbayar: {formatCurrency(bill.paid_minor, bill.currency)}
                                            </p>
                                        </div>
                                        {remaining > 0 && canPost && accounts.length > 0 && (
                                            <Button size="sm" onClick={() => payFull(bill)}>
                                                <CheckCircle2 className="h-4 w-4" aria-hidden="true" />
                                                Bayar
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

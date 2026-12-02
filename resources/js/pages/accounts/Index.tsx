import { Head, router, useForm, usePage } from '@inertiajs/react';
import { Archive, Plus, Wallet } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import { formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface AccountItem {
    id: number;
    name: string;
    account_type: string;
    currency: string;
    opening_balance_minor: number;
    current_balance_minor: number;
    institution_name: string | null;
    account_number: string | null;
    status: string;
}

interface CoaOption {
    id: number;
    code: string;
    name: string;
}

const typeLabel: Record<string, string> = {
    cash: 'Kas Tunai',
    bank: 'Rekening Bank',
    ewallet: 'Dompet Digital',
    other: 'Lainnya',
};

export default function AccountsIndex({ accounts, asset_coas }: { accounts: AccountItem[]; asset_coas: CoaOption[] }) {
    const { auth } = usePage<SharedProps>().props;
    const canWrite = auth.workspace?.permissions.includes('accounts.write') ?? false;
    const [showForm, setShowForm] = useState(false);

    const form = useForm({
        name: '',
        account_type: 'bank',
        chart_of_account_id: asset_coas[0]?.id ?? 0,
        opening_balance_minor: 0,
        opening_balance_date: new Date().toISOString().slice(0, 10),
        institution_name: '',
        account_number: '',
        description: '',
    });

    const submit = (e: FormEvent) => {
        e.preventDefault();
        form.post('/accounts', {
            onSuccess: () => {
                form.reset('name', 'opening_balance_minor', 'institution_name', 'account_number', 'description');
                setShowForm(false);
            },
        });
    };

    const handleArchive = (acc: AccountItem) => {
        if (!window.confirm(`Arsipkan akun "${acc.name}"? Riwayat transaksi tetap terjaga.`)) return;
        router.delete(`/accounts/${acc.id}`);
    };

    const activeAccounts = accounts.filter((a) => a.status === 'active');
    const totalBalance = activeAccounts.reduce((sum, a) => sum + a.current_balance_minor, 0);
    const currency = auth.workspace?.active_business.currency ?? 'IDR';

    return (
        <AppShell
            title="Akun Keuangan"
            subtitle="Kas, rekening bank, dan dompet digital workspace"
            actions={
                canWrite ? (
                    <Button onClick={() => setShowForm((v) => !v)}>
                        <Plus className="h-4 w-4" aria-hidden="true" />
                        Tambah Akun
                    </Button>
                ) : undefined
            }
        >
            <Head title="Akun Keuangan — Kasora" />

            <Card>
                <CardHeader className="pb-3">
                    <CardDescription>Total Saldo Akun Aktif</CardDescription>
                    <CardTitle className="text-2xl sm:text-3xl tabular-nums">
                        {formatCurrency(totalBalance, currency)}
                    </CardTitle>
                </CardHeader>
            </Card>

            {showForm && canWrite && (
                <Card>
                    <CardHeader>
                        <CardTitle>Tambah Akun Baru</CardTitle>
                        <CardDescription>
                            Saldo awal di atas 0 otomatis mencatat jurnal saldo awal yang seimbang.
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submit} className="space-y-4">
                            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                <div className="space-y-1.5">
                                    <Label htmlFor="acc-name" required>
                                        Nama Akun
                                    </Label>
                                    <Input
                                        id="acc-name"
                                        value={form.data.name}
                                        onChange={(e) => form.setData('name', e.target.value)}
                                        placeholder="BCA Operasional"
                                        required
                                    />
                                    {form.errors.name && <p className="text-xs text-expense">{form.errors.name}</p>}
                                </div>

                                <div className="space-y-1.5">
                                    <Label htmlFor="acc-type" required>
                                        Tipe Akun
                                    </Label>
                                    <select
                                        id="acc-type"
                                        value={form.data.account_type}
                                        onChange={(e) => form.setData('account_type', e.target.value)}
                                        className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm"
                                    >
                                        <option value="bank">Rekening Bank</option>
                                        <option value="cash">Kas Tunai</option>
                                        <option value="ewallet">Dompet Digital</option>
                                        <option value="other">Lainnya</option>
                                    </select>
                                </div>

                                <div className="space-y-1.5">
                                    <Label htmlFor="acc-coa" required>
                                        Akun Buku Besar (Aset)
                                    </Label>
                                    <select
                                        id="acc-coa"
                                        value={form.data.chart_of_account_id}
                                        onChange={(e) => form.setData('chart_of_account_id', Number(e.target.value))}
                                        className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm"
                                    >
                                        {asset_coas.map((c) => (
                                            <option key={c.id} value={c.id}>
                                                {c.code} — {c.name}
                                            </option>
                                        ))}
                                    </select>
                                </div>

                                <div className="space-y-1.5">
                                    <Label htmlFor="acc-opening">Saldo Awal ({currency})</Label>
                                    <Input
                                        id="acc-opening"
                                        type="number"
                                        min={0}
                                        inputMode="numeric"
                                        value={form.data.opening_balance_minor}
                                        onChange={(e) =>
                                            form.setData('opening_balance_minor', Number(e.target.value) || 0)
                                        }
                                    />
                                </div>

                                <div className="space-y-1.5">
                                    <Label htmlFor="acc-inst">Nama Bank / Institusi</Label>
                                    <Input
                                        id="acc-inst"
                                        value={form.data.institution_name}
                                        onChange={(e) => form.setData('institution_name', e.target.value)}
                                        placeholder="Bank Central Asia"
                                    />
                                </div>

                                <div className="space-y-1.5">
                                    <Label htmlFor="acc-num">Nomor Rekening</Label>
                                    <Input
                                        id="acc-num"
                                        value={form.data.account_number}
                                        onChange={(e) => form.setData('account_number', e.target.value)}
                                        placeholder="1234567890"
                                    />
                                </div>
                            </div>

                            <div className="flex items-center gap-2">
                                <Button type="submit" disabled={form.processing}>
                                    {form.processing ? 'Menyimpan...' : 'Simpan Akun'}
                                </Button>
                                <Button variant="outline" onClick={() => setShowForm(false)}>
                                    Batal
                                </Button>
                            </div>
                        </form>
                    </CardContent>
                </Card>
            )}

            {accounts.length === 0 ? (
                <Card>
                    <CardContent className="flex flex-col items-center justify-center py-12 text-center">
                        <Wallet className="h-8 w-8 text-muted-foreground mb-3" aria-hidden="true" />
                        <p className="font-medium">Belum ada akun keuangan</p>
                        <p className="mt-1 text-sm text-muted-foreground">
                            Tambahkan akun kas atau rekening bank untuk mulai mencatat transaksi.
                        </p>
                    </CardContent>
                </Card>
            ) : (
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
                    {accounts.map((acc) => (
                        <Card key={acc.id} className={acc.status === 'archived' ? 'opacity-60' : undefined}>
                            <CardHeader className="pb-2">
                                <div className="flex items-start justify-between gap-2">
                                    <div className="min-w-0">
                                        <CardDescription>
                                            {typeLabel[acc.account_type] ?? acc.account_type}
                                        </CardDescription>
                                        <CardTitle className="truncate">{acc.name}</CardTitle>
                                    </div>
                                    {acc.status === 'active' && canWrite && (
                                        <Button
                                            variant="ghost"
                                            size="icon"
                                            aria-label={`Arsipkan ${acc.name}`}
                                            onClick={() => handleArchive(acc)}
                                        >
                                            <Archive className="h-4 w-4" aria-hidden="true" />
                                        </Button>
                                    )}
                                </div>
                            </CardHeader>
                            <CardContent>
                                <p className="text-xl font-semibold tabular-nums">
                                    {formatCurrency(acc.current_balance_minor, acc.currency)}
                                </p>
                                {(acc.institution_name || acc.account_number) && (
                                    <p className="mt-1 truncate text-xs text-muted-foreground">
                                        {[acc.institution_name, acc.account_number].filter(Boolean).join(' · ')}
                                    </p>
                                )}
                                {acc.status === 'archived' && (
                                    <span className="mt-2 inline-block rounded-full bg-surface-muted px-2 py-0.5 text-xs text-muted-foreground">
                                        Diarsipkan
                                    </span>
                                )}
                            </CardContent>
                        </Card>
                    ))}
                </div>
            )}
        </AppShell>
    );
}

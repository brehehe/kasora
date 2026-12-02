import { Head, useForm, usePage } from '@inertiajs/react';
import { Lock } from 'lucide-react';
import type { FormEvent } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import { formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface AccountingPayload {
    trial_balance: Array<{
        coa_id: number;
        code: string;
        name: string;
        classification: string;
        debit_minor: number;
        credit_minor: number;
    }>;
    trial_total_debit_minor: number;
    trial_total_credit_minor: number;
    total_revenue_minor: number;
    total_expense_minor: number;
    net_profit_minor: number;
    total_assets_minor: number;
    total_liabilities_minor: number;
    total_equity_minor: number;
    general_ledger: Array<{
        entry_number: string;
        posting_date: string;
        entry_description: string;
        coa_code: string;
        coa_name: string;
        debit_minor: number;
        credit_minor: number;
    }>;
}

interface PeriodItem {
    id: number;
    name: string;
    start_date: string;
    end_date: string;
    status: string;
}

export default function AccountingIndex({
    accounting,
    periods,
}: {
    accounting: AccountingPayload;
    periods: PeriodItem[];
}) {
    const { auth } = usePage<SharedProps>().props;
    const currency = auth.workspace?.active_business.currency ?? 'IDR';
    const canManage = auth.workspace?.permissions.includes('workspace.manage') ?? false;

    const form = useForm({
        name: '',
        start_date: '',
        end_date: '',
    });

    const submitClose = (e: FormEvent) => {
        e.preventDefault();
        if (!window.confirm('Tutup periode ini? Transaksi baru tidak dapat diposting pada rentang tanggal tersebut.'))
            return;
        form.post('/accounting/periods/close', {
            onSuccess: () => form.reset(),
        });
    };

    return (
        <AppShell
            title="Akuntansi Formal & Penutupan Periode"
            subtitle="Laba Rugi, Neraca, Neraca Saldo, dan Buku Besar dari jurnal terposting"
        >
            <Head title="Akuntansi — Kasora" />

            {/* P&L & Balance Sheet Summary */}
            <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                <Card>
                    <CardHeader>
                        <CardTitle>Laba Rugi (Akuntansi)</CardTitle>
                        <CardDescription>Pendapatan dikurangi beban berdasarkan buku besar</CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-2.5 text-sm">
                        <div className="flex justify-between">
                            <span className="text-muted-foreground">Total Pendapatan</span>
                            <span className="font-medium text-income tabular-nums">
                                {formatCurrency(accounting.total_revenue_minor, currency)}
                            </span>
                        </div>
                        <div className="flex justify-between">
                            <span className="text-muted-foreground">Total Beban</span>
                            <span className="font-medium text-expense tabular-nums">
                                {formatCurrency(accounting.total_expense_minor, currency)}
                            </span>
                        </div>
                        <div className="flex justify-between border-t border-border pt-2 font-semibold">
                            <span>Laba / (Rugi) Bersih</span>
                            <span className="tabular-nums">
                                {formatCurrency(accounting.net_profit_minor, currency)}
                            </span>
                        </div>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Neraca Ringkas</CardTitle>
                        <CardDescription>Posisi Aset, Liabilitas, dan Ekuitas</CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-2.5 text-sm">
                        <div className="flex justify-between">
                            <span className="text-muted-foreground">Total Aset</span>
                            <span className="font-medium tabular-nums">
                                {formatCurrency(accounting.total_assets_minor, currency)}
                            </span>
                        </div>
                        <div className="flex justify-between">
                            <span className="text-muted-foreground">Total Liabilitas</span>
                            <span className="font-medium tabular-nums">
                                {formatCurrency(accounting.total_liabilities_minor, currency)}
                            </span>
                        </div>
                        <div className="flex justify-between">
                            <span className="text-muted-foreground">Total Ekuitas (termasuk Laba Berjalan)</span>
                            <span className="font-medium tabular-nums">
                                {formatCurrency(accounting.total_equity_minor + accounting.net_profit_minor, currency)}
                            </span>
                        </div>
                    </CardContent>
                </Card>
            </div>

            {/* Trial Balance */}
            <Card>
                <CardHeader>
                    <CardTitle>Neraca Saldo (Trial Balance)</CardTitle>
                </CardHeader>
                <CardContent className="overflow-x-auto p-0">
                    <table className="w-full text-left text-sm">
                        <thead className="border-y border-border bg-surface-muted text-xs text-muted-foreground">
                            <tr>
                                <th className="px-5 py-2.5 font-medium">Kode & Akun</th>
                                <th className="px-5 py-2.5 text-right font-medium">Debit</th>
                                <th className="px-5 py-2.5 text-right font-medium">Kredit</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-border">
                            {accounting.trial_balance.map((row) => (
                                <tr key={row.coa_id}>
                                    <td className="px-5 py-2.5">
                                        {row.code} — {row.name}
                                    </td>
                                    <td className="px-5 py-2.5 text-right tabular-nums">
                                        {formatCurrency(row.debit_minor, currency)}
                                    </td>
                                    <td className="px-5 py-2.5 text-right tabular-nums">
                                        {formatCurrency(row.credit_minor, currency)}
                                    </td>
                                </tr>
                            ))}
                            <tr className="bg-surface-muted font-semibold">
                                <td className="px-5 py-2.5">Total</td>
                                <td className="px-5 py-2.5 text-right tabular-nums">
                                    {formatCurrency(accounting.trial_total_debit_minor, currency)}
                                </td>
                                <td className="px-5 py-2.5 text-right tabular-nums">
                                    {formatCurrency(accounting.trial_total_credit_minor, currency)}
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </CardContent>
            </Card>

            {/* Period Closing */}
            {canManage && (
                <Card>
                    <CardHeader>
                        <CardTitle className="flex items-center gap-2">
                            <Lock className="h-4 w-4 text-primary" aria-hidden="true" />
                            Penutupan Periode Akuntansi
                        </CardTitle>
                        <CardDescription>
                            Periode yang ditutup mencegah posting atau pembalikan transaksi pada rentang tanggal
                            tersebut.
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-4">
                        <form onSubmit={submitClose} className="grid grid-cols-1 gap-3 sm:grid-cols-4 sm:items-end">
                            <div className="space-y-1.5">
                                <Label htmlFor="p-name" required>
                                    Nama Periode
                                </Label>
                                <Input
                                    id="p-name"
                                    value={form.data.name}
                                    onChange={(e) => form.setData('name', e.target.value)}
                                    placeholder="Desember 2026"
                                    required
                                />
                            </div>
                            <div className="space-y-1.5">
                                <Label htmlFor="p-start" required>
                                    Mulai
                                </Label>
                                <Input
                                    id="p-start"
                                    type="date"
                                    value={form.data.start_date}
                                    onChange={(e) => form.setData('start_date', e.target.value)}
                                    required
                                />
                            </div>
                            <div className="space-y-1.5">
                                <Label htmlFor="p-end" required>
                                    Selesai
                                </Label>
                                <Input
                                    id="p-end"
                                    type="date"
                                    value={form.data.end_date}
                                    onChange={(e) => form.setData('end_date', e.target.value)}
                                    required
                                />
                            </div>
                            <Button type="submit" disabled={form.processing}>
                                Tutup Periode
                            </Button>
                        </form>

                        {periods.length > 0 && (
                            <div className="divide-y divide-border rounded-[10px] border border-border">
                                {periods.map((p) => (
                                    <div key={p.id} className="flex items-center justify-between px-4 py-2.5 text-sm">
                                        <span className="font-medium">{p.name}</span>
                                        <span className="text-xs text-muted-foreground tabular-nums">
                                            {p.start_date} s/d {p.end_date} · {p.status}
                                        </span>
                                    </div>
                                ))}
                            </div>
                        )}
                    </CardContent>
                </Card>
            )}
        </AppShell>
    );
}

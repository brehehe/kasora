import { Head, router, useForm, usePage } from '@inertiajs/react';
import { GitCompareArrows, Upload } from 'lucide-react';
import type { FormEvent } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import { cn, formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface AccountItem {
    id: number;
    name: string;
}

interface StatementLine {
    id: number;
    account_id: number;
    statement_date: string;
    description: string;
    amount_minor: number;
    status: string;
    matched_transaction_id: number | null;
}

export default function ReconciliationIndex({
    accounts,
    statements,
}: {
    accounts: AccountItem[];
    statements: StatementLine[];
}) {
    const { auth } = usePage<SharedProps>().props;
    const canWrite = auth.workspace?.permissions.includes('accounts.write') ?? false;
    const currency = auth.workspace?.active_business.currency ?? 'IDR';

    const form = useForm({
        account_id: accounts[0]?.id ?? 0,
        csv_content: '2026-12-02,Pembayaran Klien,5000000\n2026-12-02,Biaya Server,-1500000',
    });

    const submitImport = (e: FormEvent) => {
        e.preventDefault();
        form.post('/reconciliation/import');
    };

    const runAutoMatch = () => {
        if (!form.data.account_id) return;
        router.post('/reconciliation/match', { account_id: form.data.account_id });
    };

    return (
        <AppShell
            title="Rekonsiliasi Mutasi Bank"
            subtitle="Impor mutasi CSV dan cocokkan otomatis dengan transaksi buku besar"
            actions={
                canWrite && accounts.length > 0 ? (
                    <Button onClick={runAutoMatch}>
                        <GitCompareArrows className="h-4 w-4" aria-hidden="true" />
                        Cocokkan Otomatis
                    </Button>
                ) : undefined
            }
        >
            <Head title="Rekonsiliasi Bank — Kasora" />

            {canWrite && accounts.length > 0 && (
                <Card>
                    <CardHeader>
                        <CardTitle>Impor Mutasi Bank (CSV)</CardTitle>
                        <CardDescription>
                            Format per baris: <code>YYYY-MM-DD,Deskripsi,NominalBertanda</code> (positif untuk
                            kredit/masuk, negatif untuk debit/keluar).
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submitImport} className="space-y-4">
                            <div className="space-y-1.5 max-w-sm">
                                <Label htmlFor="rec-acc">Akun Bank</Label>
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
                                <Label htmlFor="rec-csv">Data Mutasi CSV</Label>
                                <textarea
                                    id="rec-csv"
                                    rows={4}
                                    value={form.data.csv_content}
                                    onChange={(e) => form.setData('csv_content', e.target.value)}
                                    className="w-full rounded-[10px] border border-border bg-surface p-3 text-sm font-mono"
                                    required
                                />
                            </div>
                            <Button type="submit" disabled={form.processing}>
                                <Upload className="h-4 w-4" aria-hidden="true" />
                                Impor Mutasi
                            </Button>
                        </form>
                    </CardContent>
                </Card>
            )}

            <Card>
                <CardHeader>
                    <CardTitle>Daftar Mutasi Terimpor ({statements.length})</CardTitle>
                </CardHeader>
                <CardContent className="divide-y divide-border p-0">
                    {statements.length === 0 ? (
                        <p className="p-5 text-sm text-muted-foreground">Belum ada mutasi bank diimpor.</p>
                    ) : (
                        statements.map((s) => (
                            <div key={s.id} className="flex items-center justify-between gap-3 px-5 py-3.5 text-sm">
                                <div className="min-w-0">
                                    <p className="truncate font-medium">{s.description}</p>
                                    <p className="text-xs text-muted-foreground tabular-nums">
                                        {s.statement_date} ·{' '}
                                        {s.status === 'matched'
                                            ? `Cocok (#${s.matched_transaction_id})`
                                            : 'Belum cocok'}
                                    </p>
                                </div>
                                <span
                                    className={cn(
                                        'font-semibold tabular-nums shrink-0',
                                        s.amount_minor >= 0 ? 'text-income' : 'text-expense',
                                    )}
                                >
                                    {formatCurrency(s.amount_minor, currency)}
                                </span>
                            </div>
                        ))
                    )}
                </CardContent>
            </Card>
        </AppShell>
    );
}

import { Head, Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { AppShell } from '@/layouts/AppShell';
import { formatCurrency } from '@/lib/utils';

interface ContactDetail {
    id: number;
    contact_type: string;
    name: string;
    email: string | null;
    phone: string | null;
    company: string | null;
    address: string | null;
    notes: string | null;
}

interface TransactionSummary {
    id: number;
    reference: string;
    transaction_type: string;
    amount_minor: number;
    currency: string;
    transaction_date: string;
    description: string;
    status: string;
}

export default function ContactShow({
    contact,
    transactions,
}: {
    contact: ContactDetail;
    transactions: TransactionSummary[];
}) {
    return (
        <AppShell
            title={contact.name}
            subtitle={contact.company ?? contact.contact_type}
            actions={
                <Link
                    href="/contacts"
                    className="inline-flex min-h-[44px] items-center gap-2 rounded-[10px] border border-border bg-surface px-3.5 text-sm font-medium hover:bg-surface-muted"
                >
                    <ArrowLeft className="h-4 w-4" aria-hidden="true" />
                    Kembali
                </Link>
            }
        >
            <Head title={`${contact.name} — Kasora`} />

            <Card>
                <CardHeader>
                    <CardTitle>Informasi Kontak</CardTitle>
                    <CardDescription>Detail kontak dan riwayat transaksi terkait</CardDescription>
                </CardHeader>
                <CardContent className="grid grid-cols-1 gap-3 text-sm sm:grid-cols-2">
                    <div>
                        <span className="text-muted-foreground">Email: </span>
                        <span>{contact.email ?? '—'}</span>
                    </div>
                    <div>
                        <span className="text-muted-foreground">Telepon: </span>
                        <span>{contact.phone ?? '—'}</span>
                    </div>
                    <div className="sm:col-span-2">
                        <span className="text-muted-foreground">Alamat: </span>
                        <span>{contact.address ?? '—'}</span>
                    </div>
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle>Riwayat Transaksi ({transactions.length})</CardTitle>
                </CardHeader>
                <CardContent className="divide-y divide-border p-0">
                    {transactions.length === 0 ? (
                        <p className="p-5 text-sm text-muted-foreground">Belum ada transaksi dengan kontak ini.</p>
                    ) : (
                        transactions.map((tx) => (
                            <Link
                                key={tx.id}
                                href={`/transactions/${tx.id}`}
                                className="flex items-center justify-between gap-3 px-5 py-3.5 hover:bg-surface-muted"
                            >
                                <div className="min-w-0">
                                    <p className="truncate font-medium">{tx.description}</p>
                                    <p className="text-xs text-muted-foreground tabular-nums">
                                        {tx.reference} · {tx.transaction_date} · {tx.status}
                                    </p>
                                </div>
                                <span className="font-semibold tabular-nums shrink-0">
                                    {formatCurrency(tx.amount_minor, tx.currency)}
                                </span>
                            </Link>
                        ))
                    )}
                </CardContent>
            </Card>
        </AppShell>
    );
}

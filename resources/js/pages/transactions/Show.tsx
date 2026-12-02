import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { ArrowLeft, CheckCircle2, Download, Paperclip, RotateCcw, Trash2, Upload } from 'lucide-react';
import type { FormEvent } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { AppShell } from '@/layouts/AppShell';
import { formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface TransactionDetail {
    id: number;
    reference: string;
    transaction_type: 'income' | 'expense' | 'transfer';
    account_name: string;
    destination_account_name: string | null;
    category_name: string | null;
    contact_name: string | null;
    amount_minor: number;
    currency: string;
    transaction_date: string;
    description: string;
    notes: string | null;
    status: 'draft' | 'pending_approval' | 'posted' | 'reversed';
}

interface JournalLineRow {
    id: number;
    coa_code: string;
    coa_name: string;
    debit_minor: number;
    credit_minor: number;
    memo: string | null;
}

interface AttachmentRow {
    id: number;
    original_filename: string;
    mime_type: string;
    size_bytes: number;
}

export default function TransactionShow({
    transaction,
    journal_lines,
    attachments,
}: {
    transaction: TransactionDetail;
    journal_lines: JournalLineRow[];
    attachments: AttachmentRow[];
}) {
    const { auth } = usePage<SharedProps>().props;
    const canCreate = auth.workspace?.permissions.includes('transactions.create') ?? false;
    const canPost = auth.workspace?.permissions.includes('transactions.post') ?? false;
    const canReverse = auth.workspace?.permissions.includes('transactions.reverse') ?? false;

    const uploadForm = useForm<{ file: File | null }>({
        file: null,
    });

    const handlePost = () => {
        if (!window.confirm('Posting transaksi ini ke buku besar? Saldo akun akan diperbarui.')) return;
        router.post(`/transactions/${transaction.id}/post`);
    };

    const handleReverse = () => {
        if (
            !window.confirm(
                'Balikkan (reverse) transaksi ini? Jurnal pembalik akan dibuat dan saldo akun akan dikembalikan.',
            )
        ) {
            return;
        }
        router.post(`/transactions/${transaction.id}/reverse`);
    };

    const submitUpload = (e: FormEvent) => {
        e.preventDefault();
        if (!uploadForm.data.file) return;
        uploadForm.post(`/transactions/${transaction.id}/attachments`, {
            forceFormData: true,
            onSuccess: () => uploadForm.reset('file'),
        });
    };

    return (
        <AppShell
            title={transaction.reference}
            subtitle={transaction.description}
            actions={
                <div className="flex items-center gap-2">
                    <Link
                        href="/transactions"
                        className="inline-flex min-h-[44px] items-center gap-2 rounded-[10px] border border-border bg-surface px-3.5 text-sm font-medium hover:bg-surface-muted"
                    >
                        <ArrowLeft className="h-4 w-4" aria-hidden="true" />
                        Kembali
                    </Link>
                    {transaction.status === 'draft' && canCreate && !canPost && (
                        <Button
                            variant="secondary"
                            onClick={() => router.post(`/transactions/${transaction.id}/submit`)}
                        >
                            Ajukan Persetujuan
                        </Button>
                    )}
                    {transaction.status === 'draft' && canPost && (
                        <Button onClick={handlePost}>
                            <CheckCircle2 className="h-4 w-4" aria-hidden="true" />
                            Posting
                        </Button>
                    )}
                    {transaction.status === 'pending_approval' && canPost && (
                        <>
                            <Button onClick={() => router.post(`/transactions/${transaction.id}/approve`)}>
                                <CheckCircle2 className="h-4 w-4" aria-hidden="true" />
                                Setujui & Posting
                            </Button>
                            <Button
                                variant="outline"
                                onClick={() => router.post(`/transactions/${transaction.id}/reject`)}
                            >
                                Tolak
                            </Button>
                        </>
                    )}
                    {transaction.status === 'posted' && canReverse && (
                        <Button variant="danger" onClick={handleReverse}>
                            <RotateCcw className="h-4 w-4" aria-hidden="true" />
                            Balikkan (Reverse)
                        </Button>
                    )}
                </div>
            }
        >
            <Head title={`${transaction.reference} — Kasora`} />

            <Card>
                <CardHeader>
                    <CardDescription>Nominal Transaksi</CardDescription>
                    <CardTitle className="text-2xl sm:text-3xl tabular-nums">
                        {formatCurrency(transaction.amount_minor, transaction.currency)}
                    </CardTitle>
                </CardHeader>
                <CardContent className="grid grid-cols-1 gap-3 text-sm sm:grid-cols-2">
                    <div>
                        <span className="text-muted-foreground">Status: </span>
                        <span className="font-medium capitalize">{transaction.status}</span>
                    </div>
                    <div>
                        <span className="text-muted-foreground">Tanggal: </span>
                        <span className="tabular-nums">{transaction.transaction_date}</span>
                    </div>
                    <div>
                        <span className="text-muted-foreground">Akun: </span>
                        <span>{transaction.account_name}</span>
                    </div>
                    {transaction.destination_account_name && (
                        <div>
                            <span className="text-muted-foreground">Akun Tujuan: </span>
                            <span>{transaction.destination_account_name}</span>
                        </div>
                    )}
                    {transaction.category_name && (
                        <div>
                            <span className="text-muted-foreground">Kategori: </span>
                            <span>{transaction.category_name}</span>
                        </div>
                    )}
                    {transaction.contact_name && (
                        <div>
                            <span className="text-muted-foreground">Kontak: </span>
                            <span>{transaction.contact_name}</span>
                        </div>
                    )}
                </CardContent>
            </Card>

            {/* Attachments */}
            <Card>
                <CardHeader>
                    <CardTitle className="flex items-center gap-2">
                        <Paperclip className="h-4 w-4 text-primary" aria-hidden="true" />
                        Bukti Transaksi ({attachments.length})
                    </CardTitle>
                    <CardDescription>
                        Simpan struk atau bukti transfer privat (PNG, JPG, WebP, atau PDF maks. 5 MB).
                    </CardDescription>
                </CardHeader>
                <CardContent className="space-y-4">
                    {canCreate && (
                        <form onSubmit={submitUpload} className="flex flex-wrap items-center gap-3">
                            <input
                                type="file"
                                accept=".png,.jpg,.jpeg,.webp,.pdf"
                                onChange={(e) => uploadForm.setData('file', e.target.files?.[0] ?? null)}
                                className="text-sm file:mr-3 file:rounded-[8px] file:border file:border-border file:bg-surface-muted file:px-3 file:py-2 file:text-sm file:font-medium"
                            />
                            <Button type="submit" disabled={uploadForm.processing || !uploadForm.data.file}>
                                <Upload className="h-4 w-4" aria-hidden="true" />
                                Unggah
                            </Button>
                            {uploadForm.errors.file && (
                                <p className="w-full text-xs text-expense">{uploadForm.errors.file}</p>
                            )}
                        </form>
                    )}

                    {attachments.length > 0 && (
                        <div className="divide-y divide-border rounded-[10px] border border-border">
                            {attachments.map((att) => (
                                <div key={att.id} className="flex items-center justify-between gap-3 px-4 py-3 text-sm">
                                    <div className="min-w-0">
                                        <p className="truncate font-medium">{att.original_filename}</p>
                                        <p className="text-xs text-muted-foreground tabular-nums">
                                            {Math.max(1, Math.round(att.size_bytes / 1024))} KB
                                        </p>
                                    </div>
                                    <div className="flex items-center gap-1.5 shrink-0">
                                        <a
                                            href={`/attachments/${att.id}`}
                                            className="inline-flex h-10 w-10 items-center justify-center rounded-[8px] border border-border hover:bg-surface-muted"
                                            aria-label={`Unduh ${att.original_filename}`}
                                        >
                                            <Download className="h-4 w-4" aria-hidden="true" />
                                        </a>
                                        {canCreate && (
                                            <Button
                                                variant="ghost"
                                                size="icon"
                                                aria-label={`Hapus ${att.original_filename}`}
                                                onClick={() => router.delete(`/attachments/${att.id}`)}
                                            >
                                                <Trash2 className="h-4 w-4 text-expense" aria-hidden="true" />
                                            </Button>
                                        )}
                                    </div>
                                </div>
                            ))}
                        </div>
                    )}
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle>Entri Buku Besar (Double-Entry)</CardTitle>
                    <CardDescription>
                        {journal_lines.length === 0
                            ? 'Transaksi masih berstatus draft dan belum diposting ke buku besar.'
                            : 'Setiap jurnal yang diposting bersifat immutable dan selalu seimbang (Debit = Kredit).'}
                    </CardDescription>
                </CardHeader>
                {journal_lines.length > 0 && (
                    <CardContent className="overflow-x-auto p-0">
                        <table className="w-full text-left text-sm">
                            <thead className="border-y border-border bg-surface-muted text-xs text-muted-foreground">
                                <tr>
                                    <th className="px-5 py-2.5 font-medium">Akun Buku Besar</th>
                                    <th className="px-5 py-2.5 text-right font-medium">Debit</th>
                                    <th className="px-5 py-2.5 text-right font-medium">Kredit</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-border">
                                {journal_lines.map((line) => (
                                    <tr key={line.id}>
                                        <td className="px-5 py-3">
                                            <span className="font-medium">
                                                {line.coa_code} — {line.coa_name}
                                            </span>
                                            {line.memo && <p className="text-xs text-muted-foreground">{line.memo}</p>}
                                        </td>
                                        <td className="px-5 py-3 text-right tabular-nums">
                                            {line.debit_minor > 0
                                                ? formatCurrency(line.debit_minor, transaction.currency)
                                                : '—'}
                                        </td>
                                        <td className="px-5 py-3 text-right tabular-nums">
                                            {line.credit_minor > 0
                                                ? formatCurrency(line.credit_minor, transaction.currency)
                                                : '—'}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </CardContent>
                )}
            </Card>
        </AppShell>
    );
}

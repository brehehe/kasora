import { Head, Link, useForm, usePage } from '@inertiajs/react';
import { Contact as ContactIcon, Plus } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import type { SharedProps } from '@/types';

interface ContactItem {
    id: number;
    contact_type: string;
    name: string;
    email: string | null;
    phone: string | null;
    company: string | null;
}

const contactTypeLabel: Record<string, string> = {
    customer: 'Pelanggan',
    supplier: 'Pemasok',
    other: 'Lainnya',
};

export default function ContactsIndex({ contacts }: { contacts: ContactItem[] }) {
    const { auth } = usePage<SharedProps>().props;
    const canCreate = auth.workspace?.permissions.includes('transactions.create') ?? false;
    const [showForm, setShowForm] = useState(false);

    const form = useForm({
        contact_type: 'customer',
        name: '',
        company: '',
        email: '',
        phone: '',
        address: '',
        notes: '',
    });

    const submit = (e: FormEvent) => {
        e.preventDefault();
        form.post('/contacts', {
            onSuccess: () => {
                form.reset();
                setShowForm(false);
            },
        });
    };

    return (
        <AppShell
            title="Kontak Bisnis"
            subtitle="Pelanggan, pemasok, dan mitra usaha"
            actions={
                canCreate ? (
                    <Button onClick={() => setShowForm((v) => !v)}>
                        <Plus className="h-4 w-4" aria-hidden="true" />
                        Tambah Kontak
                    </Button>
                ) : undefined
            }
        >
            <Head title="Kontak — Kasora" />

            {showForm && canCreate && (
                <Card>
                    <CardHeader>
                        <CardTitle>Tambah Kontak Baru</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submit} className="space-y-4">
                            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                <div className="space-y-1.5">
                                    <Label htmlFor="c-type" required>
                                        Jenis Kontak
                                    </Label>
                                    <select
                                        id="c-type"
                                        value={form.data.contact_type}
                                        onChange={(e) => form.setData('contact_type', e.target.value)}
                                        className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm"
                                    >
                                        <option value="customer">Pelanggan</option>
                                        <option value="supplier">Pemasok</option>
                                        <option value="other">Lainnya</option>
                                    </select>
                                </div>

                                <div className="space-y-1.5">
                                    <Label htmlFor="c-name" required>
                                        Nama
                                    </Label>
                                    <Input
                                        id="c-name"
                                        value={form.data.name}
                                        onChange={(e) => form.setData('name', e.target.value)}
                                        placeholder="PT Nusantara Digital"
                                        required
                                    />
                                </div>

                                <div className="space-y-1.5">
                                    <Label htmlFor="c-email">Email</Label>
                                    <Input
                                        id="c-email"
                                        type="email"
                                        value={form.data.email}
                                        onChange={(e) => form.setData('email', e.target.value)}
                                    />
                                </div>

                                <div className="space-y-1.5">
                                    <Label htmlFor="c-phone">Nomor Telepon</Label>
                                    <Input
                                        id="c-phone"
                                        value={form.data.phone}
                                        onChange={(e) => form.setData('phone', e.target.value)}
                                    />
                                </div>
                            </div>

                            <div className="flex gap-2">
                                <Button type="submit" disabled={form.processing}>
                                    Simpan Kontak
                                </Button>
                                <Button variant="outline" onClick={() => setShowForm(false)}>
                                    Batal
                                </Button>
                            </div>
                        </form>
                    </CardContent>
                </Card>
            )}

            {contacts.length === 0 ? (
                <Card>
                    <CardContent className="flex flex-col items-center justify-center py-12 text-center">
                        <ContactIcon className="h-8 w-8 text-muted-foreground mb-3" aria-hidden="true" />
                        <p className="font-medium">Belum ada kontak bisnis</p>
                        <p className="mt-1 text-sm text-muted-foreground">
                            Simpan data pelanggan dan pemasok untuk melacak riwayat transaksi mereka.
                        </p>
                    </CardContent>
                </Card>
            ) : (
                <Card>
                    <CardContent className="divide-y divide-border p-0">
                        {contacts.map((contact) => (
                            <Link
                                key={contact.id}
                                href={`/contacts/${contact.id}`}
                                className="flex items-center justify-between gap-3 px-5 py-3.5 hover:bg-surface-muted transition-colors"
                            >
                                <div className="min-w-0">
                                    <p className="truncate font-medium text-foreground">{contact.name}</p>
                                    <p className="truncate text-xs text-muted-foreground">
                                        {contactTypeLabel[contact.contact_type] ?? contact.contact_type}
                                        {contact.email ? ` · ${contact.email}` : ''}
                                        {contact.phone ? ` · ${contact.phone}` : ''}
                                    </p>
                                </div>
                                <span className="text-xs font-medium text-primary shrink-0">Detail</span>
                            </Link>
                        ))}
                    </CardContent>
                </Card>
            )}
        </AppShell>
    );
}

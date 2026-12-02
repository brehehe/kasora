import { Head, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import type { SharedProps } from '@/types';

export default function BusinessSettings() {
    const { auth } = usePage<SharedProps>().props;
    const business = auth.workspace?.active_business;
    const canManage = auth.workspace?.permissions.includes('workspace.manage') ?? false;

    const { data, setData, patch, processing, errors } = useForm({
        name: business?.name ?? '',
        business_type: business?.business_type ?? '',
        industry: business?.industry ?? '',
        timezone: business?.timezone ?? 'Asia/Jakarta',
    });

    const submit = (e: FormEvent) => {
        e.preventDefault();
        if (!canManage) return;
        patch('/settings/business');
    };

    return (
        <AppShell title="Profil Bisnis" subtitle="Identitas workspace dan preferensi regional">
            <Head title="Profil Bisnis — Kasora" />

            <Card className="max-w-2xl">
                <CardHeader>
                    <CardTitle>{business?.name}</CardTitle>
                    <CardDescription>
                        {canManage
                            ? 'Perbarui detail workspace bisnis Anda.'
                            : 'Anda memiliki akses baca untuk pengaturan workspace ini.'}
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <form onSubmit={submit} className="space-y-4">
                        <div className="space-y-1.5">
                            <Label htmlFor="biz-name" required>
                                Nama Bisnis
                            </Label>
                            <Input
                                id="biz-name"
                                value={data.name}
                                onChange={(e) => setData('name', e.target.value)}
                                disabled={!canManage}
                                required
                            />
                            {errors.name && <p className="text-xs text-expense">{errors.name}</p>}
                        </div>

                        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                            <div className="space-y-1.5">
                                <Label htmlFor="biz-type" required>
                                    Bentuk Usaha
                                </Label>
                                <Input
                                    id="biz-type"
                                    value={data.business_type}
                                    onChange={(e) => setData('business_type', e.target.value)}
                                    disabled={!canManage}
                                    required
                                />
                                {errors.business_type && <p className="text-xs text-expense">{errors.business_type}</p>}
                            </div>

                            <div className="space-y-1.5">
                                <Label htmlFor="biz-industry" required>
                                    Industri
                                </Label>
                                <Input
                                    id="biz-industry"
                                    value={data.industry}
                                    onChange={(e) => setData('industry', e.target.value)}
                                    disabled={!canManage}
                                    required
                                />
                                {errors.industry && <p className="text-xs text-expense">{errors.industry}</p>}
                            </div>
                        </div>

                        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                            <div className="space-y-1.5">
                                <Label htmlFor="biz-currency">Mata Uang</Label>
                                <Input id="biz-currency" value={business?.currency ?? 'IDR'} disabled />
                            </div>

                            <div className="space-y-1.5">
                                <Label htmlFor="biz-timezone" required>
                                    Zona Waktu
                                </Label>
                                <select
                                    id="biz-timezone"
                                    value={data.timezone}
                                    onChange={(e) => setData('timezone', e.target.value)}
                                    disabled={!canManage}
                                    className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm text-foreground disabled:opacity-50"
                                >
                                    <option value="Asia/Jakarta">Asia/Jakarta (WIB)</option>
                                    <option value="Asia/Makassar">Asia/Makassar (WITA)</option>
                                    <option value="Asia/Jayapura">Asia/Jayapura (WIT)</option>
                                </select>
                            </div>
                        </div>

                        {canManage && (
                            <Button type="submit" disabled={processing}>
                                {processing ? 'Menyimpan...' : 'Simpan Perubahan'}
                            </Button>
                        )}
                    </form>
                </CardContent>
            </Card>
        </AppShell>
    );
}

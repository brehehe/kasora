import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { ThemeToggle } from '@/components/ui/theme-toggle';

export default function BusinessSetup({ has_existing_workspace }: { has_existing_workspace: boolean }) {
    const { data, setData, post, processing, errors } = useForm({
        name: '',
        business_type: 'PT / CV',
        industry: 'Jasa & Agensi Digital',
        currency: 'IDR',
        timezone: 'Asia/Jakarta',
    });

    const submit = (e: FormEvent) => {
        e.preventDefault();
        post('/onboarding');
    };

    return (
        <div className="min-h-dvh bg-canvas text-foreground flex flex-col">
            <Head title="Setup Workspace Bisnis — Kasora" />

            <header className="flex h-16 items-center justify-between px-4 sm:px-8">
                <Link href={has_existing_workspace ? '/dashboard' : '/'} className="inline-flex items-center">
                    <img src="/asset/brand/kasora-logo-horizontal.png" alt="Kasora" className="h-7 w-auto" />
                </Link>
                <div className="flex items-center gap-2">
                    {has_existing_workspace && (
                        <Link
                            href="/dashboard"
                            className="inline-flex min-h-[44px] items-center rounded-[10px] border border-border bg-surface px-3.5 text-sm font-medium hover:bg-surface-muted"
                        >
                            Kembali ke Ringkasan
                        </Link>
                    )}
                    <ThemeToggle compact />
                </div>
            </header>

            <main className="flex flex-1 items-center justify-center px-4 py-8">
                <Card className="w-full max-w-lg">
                    <CardHeader>
                        <CardTitle className="text-2xl">Buat Workspace Bisnis</CardTitle>
                        <CardDescription>
                            Siapkan ruang kerja keuangan Anda. Bagan akun dan kategori bawaan akan otomatis disiapkan.
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submit} className="space-y-4">
                            <div className="space-y-1.5">
                                <Label htmlFor="name" required>
                                    Nama Bisnis
                                </Label>
                                <Input
                                    id="name"
                                    value={data.name}
                                    onChange={(e) => setData('name', e.target.value)}
                                    placeholder="Kasora Creative Studio"
                                    required
                                />
                                {errors.name && <p className="text-xs text-expense">{errors.name}</p>}
                            </div>

                            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                <div className="space-y-1.5">
                                    <Label htmlFor="business_type" required>
                                        Bentuk Usaha
                                    </Label>
                                    <select
                                        id="business_type"
                                        value={data.business_type}
                                        onChange={(e) => setData('business_type', e.target.value)}
                                        className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm text-foreground"
                                    >
                                        <option value="PT / CV">PT / CV</option>
                                        <option value="UMKM / Perorangan">UMKM / Perorangan</option>
                                        <option value="Freelancer">Freelancer</option>
                                        <option value="Toko Online">Toko Online</option>
                                    </select>
                                    {errors.business_type && (
                                        <p className="text-xs text-expense">{errors.business_type}</p>
                                    )}
                                </div>

                                <div className="space-y-1.5">
                                    <Label htmlFor="industry" required>
                                        Industri
                                    </Label>
                                    <Input
                                        id="industry"
                                        value={data.industry}
                                        onChange={(e) => setData('industry', e.target.value)}
                                        placeholder="Jasa Digital, Ritel, F&B..."
                                        required
                                    />
                                    {errors.industry && <p className="text-xs text-expense">{errors.industry}</p>}
                                </div>
                            </div>

                            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                <div className="space-y-1.5">
                                    <Label htmlFor="currency" required>
                                        Mata Uang Utama
                                    </Label>
                                    <select
                                        id="currency"
                                        value={data.currency}
                                        onChange={(e) => setData('currency', e.target.value)}
                                        className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm text-foreground"
                                    >
                                        <option value="IDR">IDR — Rupiah Indonesia</option>
                                        <option value="USD">USD — US Dollar</option>
                                    </select>
                                    {errors.currency && <p className="text-xs text-expense">{errors.currency}</p>}
                                </div>

                                <div className="space-y-1.5">
                                    <Label htmlFor="timezone" required>
                                        Zona Waktu
                                    </Label>
                                    <select
                                        id="timezone"
                                        value={data.timezone}
                                        onChange={(e) => setData('timezone', e.target.value)}
                                        className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm text-foreground"
                                    >
                                        <option value="Asia/Jakarta">Asia/Jakarta (WIB)</option>
                                        <option value="Asia/Makassar">Asia/Makassar (WITA)</option>
                                        <option value="Asia/Jayapura">Asia/Jayapura (WIT)</option>
                                    </select>
                                    {errors.timezone && <p className="text-xs text-expense">{errors.timezone}</p>}
                                </div>
                            </div>

                            <Button type="submit" className="w-full" disabled={processing}>
                                {processing ? 'Menyiapkan Workspace...' : 'Simpan & Buka Workspace'}
                            </Button>
                        </form>
                    </CardContent>
                </Card>
            </main>
        </div>
    );
}

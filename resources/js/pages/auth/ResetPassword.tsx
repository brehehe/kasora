import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { ThemeToggle } from '@/components/ui/theme-toggle';

export default function ResetPassword({ token, email }: { token: string; email: string }) {
    const { data, setData, post, processing, errors } = useForm({
        token,
        email,
        password: '',
        password_confirmation: '',
    });

    const submit = (e: FormEvent) => {
        e.preventDefault();
        post('/reset-password');
    };

    return (
        <div className="min-h-dvh bg-canvas text-foreground flex flex-col">
            <Head title="Atur Ulang Kata Sandi — Kasora" />

            <header className="flex h-16 items-center justify-between px-4 sm:px-8">
                <Link href="/" className="inline-flex items-center">
                    <img src="/asset/brand/kasora-logo-horizontal.png" alt="Kasora" className="h-7 w-auto" />
                </Link>
                <ThemeToggle compact />
            </header>

            <main className="flex flex-1 items-center justify-center px-4 py-8">
                <Card className="w-full max-w-md">
                    <CardHeader>
                        <CardTitle className="text-2xl">Buat Kata Sandi Baru</CardTitle>
                        <CardDescription>Masukkan kata sandi baru untuk akun Anda.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submit} className="space-y-4">
                            <div className="space-y-1.5">
                                <Label htmlFor="rp-email">Email</Label>
                                <Input id="rp-email" type="email" autoComplete="username" value={data.email} readOnly />
                                {errors.email && <p className="text-xs text-expense">{errors.email}</p>}
                            </div>
                            <div className="space-y-1.5">
                                <Label htmlFor="rp-pass" required>
                                    Kata Sandi Baru
                                </Label>
                                <Input
                                    id="rp-pass"
                                    type="password"
                                    autoComplete="new-password"
                                    value={data.password}
                                    onChange={(e) => setData('password', e.target.value)}
                                    required
                                />
                                {errors.password && <p className="text-xs text-expense">{errors.password}</p>}
                            </div>
                            <div className="space-y-1.5">
                                <Label htmlFor="rp-pass-conf" required>
                                    Konfirmasi Kata Sandi
                                </Label>
                                <Input
                                    id="rp-pass-conf"
                                    type="password"
                                    autoComplete="new-password"
                                    value={data.password_confirmation}
                                    onChange={(e) => setData('password_confirmation', e.target.value)}
                                    required
                                />
                            </div>
                            <Button type="submit" className="w-full" disabled={processing}>
                                {processing ? 'Menyimpan...' : 'Simpan Kata Sandi Baru'}
                            </Button>
                        </form>
                    </CardContent>
                </Card>
            </main>
        </div>
    );
}

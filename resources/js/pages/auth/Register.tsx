import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { ThemeToggle } from '@/components/ui/theme-toggle';

export default function Register() {
    const { data, setData, post, processing, errors } = useForm({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    const submit = (e: FormEvent) => {
        e.preventDefault();
        post('/register');
    };

    return (
        <div className="min-h-dvh bg-canvas text-foreground flex flex-col">
            <Head title="Daftar — Kasora" />

            <header className="flex h-16 items-center justify-between px-4 sm:px-8">
                <Link href="/" className="inline-flex items-center">
                    <img src="/asset/brand/kasora-logo-horizontal.png" alt="Kasora" className="h-7 w-auto" />
                </Link>
                <ThemeToggle compact />
            </header>

            <main className="flex flex-1 items-center justify-center px-4 py-8">
                <Card className="w-full max-w-md">
                    <CardHeader>
                        <CardTitle className="text-2xl">Buat Akun Kasora</CardTitle>
                        <CardDescription>Mulai catat keuangan bisnis Anda dengan rapi dan terstruktur.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submit} className="space-y-4">
                            <div className="space-y-1.5">
                                <Label htmlFor="name" required>
                                    Nama Lengkap
                                </Label>
                                <Input
                                    id="name"
                                    autoComplete="name"
                                    value={data.name}
                                    onChange={(e) => setData('name', e.target.value)}
                                    placeholder="Budi Santoso"
                                    required
                                />
                                {errors.name && <p className="text-xs text-expense">{errors.name}</p>}
                            </div>

                            <div className="space-y-1.5">
                                <Label htmlFor="email" required>
                                    Email Bisnis
                                </Label>
                                <Input
                                    id="email"
                                    type="email"
                                    autoComplete="email"
                                    value={data.email}
                                    onChange={(e) => setData('email', e.target.value)}
                                    placeholder="budi@studio.id"
                                    required
                                />
                                {errors.email && <p className="text-xs text-expense">{errors.email}</p>}
                            </div>

                            <div className="space-y-1.5">
                                <Label htmlFor="password" required>
                                    Kata Sandi
                                </Label>
                                <Input
                                    id="password"
                                    type="password"
                                    autoComplete="new-password"
                                    value={data.password}
                                    onChange={(e) => setData('password', e.target.value)}
                                    required
                                />
                                {errors.password && <p className="text-xs text-expense">{errors.password}</p>}
                            </div>

                            <div className="space-y-1.5">
                                <Label htmlFor="password_confirmation" required>
                                    Konfirmasi Kata Sandi
                                </Label>
                                <Input
                                    id="password_confirmation"
                                    type="password"
                                    autoComplete="new-password"
                                    value={data.password_confirmation}
                                    onChange={(e) => setData('password_confirmation', e.target.value)}
                                    required
                                />
                            </div>

                            <Button type="submit" className="w-full" disabled={processing}>
                                {processing ? 'Mendaftarkan...' : 'Daftar & Lanjutkan'}
                            </Button>
                        </form>

                        <p className="mt-5 text-center text-sm text-muted-foreground">
                            Sudah memiliki akun?{' '}
                            <Link href="/login" className="font-medium text-primary hover:underline">
                                Masuk di sini
                            </Link>
                        </p>
                    </CardContent>
                </Card>
            </main>
        </div>
    );
}

import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { AlertBanner } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { ThemeToggle } from '@/components/ui/theme-toggle';

export default function Login() {
    const { data, setData, post, processing, errors } = useForm({
        email: '',
        password: '',
        remember: false,
    });

    const submit = (e: FormEvent) => {
        e.preventDefault();
        post('/login');
    };

    return (
        <div className="min-h-dvh bg-canvas text-foreground flex flex-col">
            <Head title="Masuk — Kasora" />

            <header className="flex h-16 items-center justify-between px-4 sm:px-8">
                <Link href="/" className="inline-flex items-center">
                    <img src="/asset/brand/kasora-logo-horizontal.png" alt="Kasora" className="h-7 w-auto" />
                </Link>
                <ThemeToggle compact />
            </header>

            <main className="flex flex-1 items-center justify-center px-4 py-8">
                <Card className="w-full max-w-md">
                    <CardHeader>
                        <CardTitle className="text-2xl">Masuk ke Kasora</CardTitle>
                        <CardDescription>Kelola keuangan bisnis dan arus kas workspace Anda.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submit} className="space-y-4">
                            {errors.email && <AlertBanner variant="error" message={errors.email} />}

                            <div className="space-y-1.5">
                                <Label htmlFor="email" required>
                                    Email
                                </Label>
                                <Input
                                    id="email"
                                    type="email"
                                    autoComplete="email"
                                    value={data.email}
                                    onChange={(e) => setData('email', e.target.value)}
                                    placeholder="nama@bisnis.id"
                                    required
                                />
                            </div>

                            <div className="space-y-1.5">
                                <div className="flex items-center justify-between">
                                    <Label htmlFor="password" required>
                                        Kata Sandi
                                    </Label>
                                    <Link
                                        href="/forgot-password"
                                        className="text-xs font-medium text-primary hover:underline"
                                    >
                                        Lupa kata sandi?
                                    </Link>
                                </div>
                                <Input
                                    id="password"
                                    type="password"
                                    autoComplete="current-password"
                                    value={data.password}
                                    onChange={(e) => setData('password', e.target.value)}
                                    required
                                />
                                {errors.password && <p className="text-xs text-expense">{errors.password}</p>}
                            </div>

                            <label className="flex items-center gap-2 text-sm text-muted-foreground cursor-pointer">
                                <input
                                    type="checkbox"
                                    checked={data.remember}
                                    onChange={(e) => setData('remember', e.target.checked)}
                                    className="h-4 w-4 rounded border-border accent-primary"
                                />
                                Ingat saya di perangkat ini
                            </label>

                            <Button type="submit" className="w-full" disabled={processing}>
                                {processing ? 'Memproses...' : 'Masuk'}
                            </Button>
                        </form>

                        <p className="mt-5 text-center text-sm text-muted-foreground">
                            Belum punya akun?{' '}
                            <Link href="/register" className="font-medium text-primary hover:underline">
                                Daftar sekarang
                            </Link>
                        </p>
                    </CardContent>
                </Card>
            </main>
        </div>
    );
}

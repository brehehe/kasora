import { Head, Link, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { AlertBanner } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { ThemeToggle } from '@/components/ui/theme-toggle';
import type { SharedProps } from '@/types';

export default function ForgotPassword() {
    const { status } = usePage<SharedProps>().props;
    const { data, setData, post, processing, errors } = useForm({
        email: '',
    });

    const submit = (e: FormEvent) => {
        e.preventDefault();
        post('/forgot-password');
    };

    return (
        <div className="min-h-dvh bg-canvas text-foreground flex flex-col">
            <Head title="Lupa Kata Sandi — Kasora" />

            <header className="flex h-16 items-center justify-between px-4 sm:px-8">
                <Link href="/" className="inline-flex items-center">
                    <img src="/asset/brand/kasora-logo-horizontal.png" alt="Kasora" className="h-7 w-auto" />
                </Link>
                <ThemeToggle compact />
            </header>

            <main className="flex flex-1 items-center justify-center px-4 py-8">
                <Card className="w-full max-w-md">
                    <CardHeader>
                        <CardTitle className="text-2xl">Reset Kata Sandi</CardTitle>
                        <CardDescription>
                            Masukkan email akun Anda. Kami akan mengirimkan tautan untuk mengatur ulang kata sandi.
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-4">
                        {status && <AlertBanner variant="success" message={status} />}
                        <form onSubmit={submit} className="space-y-4">
                            <div className="space-y-1.5">
                                <Label htmlFor="fp-email" required>
                                    Email
                                </Label>
                                <Input
                                    id="fp-email"
                                    type="email"
                                    autoComplete="email"
                                    value={data.email}
                                    onChange={(e) => setData('email', e.target.value)}
                                    required
                                />
                                {errors.email && <p className="text-xs text-expense">{errors.email}</p>}
                            </div>
                            <Button type="submit" className="w-full" disabled={processing}>
                                {processing ? 'Mengirim...' : 'Kirim Tautan Reset'}
                            </Button>
                        </form>
                        <p className="text-center text-sm text-muted-foreground">
                            <Link href="/login" className="font-medium text-primary hover:underline">
                                Kembali ke halaman masuk
                            </Link>
                        </p>
                    </CardContent>
                </Card>
            </main>
        </div>
    );
}

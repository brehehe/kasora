import { Head, router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { AlertBanner } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { ThemeToggle } from '@/components/ui/theme-toggle';
import type { SharedProps } from '@/types';

export default function VerifyEmail({ email }: { email: string }) {
    const { status } = usePage<SharedProps>().props;
    const { post, processing } = useForm({});

    const resend = (e: FormEvent) => {
        e.preventDefault();
        post('/verify-email');
    };

    return (
        <div className="min-h-dvh bg-canvas text-foreground flex flex-col">
            <Head title="Verifikasi Email — Kasora" />

            <header className="flex h-16 items-center justify-between px-4 sm:px-8">
                <img src="/asset/brand/kasora-logo-horizontal.png" alt="Kasora" className="h-7 w-auto" />
                <ThemeToggle compact />
            </header>

            <main className="flex flex-1 items-center justify-center px-4 py-8">
                <Card className="w-full max-w-md">
                    <CardHeader>
                        <CardTitle className="text-2xl">Verifikasi Alamat Email</CardTitle>
                        <CardDescription>
                            Kami telah mengirimkan tautan verifikasi ke <strong>{email}</strong>. Silakan periksa kotak
                            masuk Anda.
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-4">
                        {status && <AlertBanner variant="success" message={status} />}
                        <form onSubmit={resend} className="space-y-3">
                            <Button type="submit" className="w-full" disabled={processing}>
                                {processing ? 'Mengirim ulang...' : 'Kirim Ulang Email Verifikasi'}
                            </Button>
                            <Button
                                type="button"
                                variant="outline"
                                className="w-full"
                                onClick={() => router.post('/logout')}
                            >
                                Keluar
                            </Button>
                        </form>
                    </CardContent>
                </Card>
            </main>
        </div>
    );
}

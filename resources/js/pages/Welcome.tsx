import { Head, Link } from '@inertiajs/react';
import { ArrowRight, BookCheck, Check, ShieldCheck, Users } from 'lucide-react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { ThemeToggle } from '@/components/ui/theme-toggle';

const plans = [
    {
        name: 'Starter',
        price: 'Gratis',
        desc: 'Untuk freelancer dan usaha rintisan yang baru merapikan pembukuan.',
        features: ['Pencatatan kas, bank & e-wallet', 'Laporan arus kas dasar', 'Hingga 3 anggota tim'],
    },
    {
        name: 'Growth',
        price: 'Rp 199.000 / bln',
        desc: 'Untuk UMKM bertumbuh yang butuh kontrol anggaran dan tagihan.',
        features: [
            'Faktur penjualan (AR) & tagihan pemasok (AP)',
            'Anggaran & transaksi berulang',
            'Laporan akuntansi formal',
        ],
    },
    {
        name: 'Scale',
        price: 'Rp 499.000 / bln',
        desc: 'Untuk agensi dan bisnis multi-unit dengan kebutuhan rekonsiliasi.',
        features: [
            'Kapasitas tim & akun lebih besar',
            'Rekonsiliasi mutasi bank CSV',
            'Analitik ketahanan kas & insights',
        ],
    },
];

const faqs = [
    {
        q: 'Apakah transfer antar rekening dihitung sebagai pemasukan atau pengeluaran?',
        a: 'Tidak. Kasora memisahkan transfer antar akun aset sehingga laporan arus kas dan laba rugi Anda tetap akurat.',
    },
    {
        q: 'Bisakah saya mengelola lebih dari satu bisnis dalam satu akun?',
        a: 'Ya. Anda dapat membuat beberapa workspace bisnis dan berpindah workspace dengan isolasi data yang ketat.',
    },
    {
        q: 'Bagaimana keamanan data dan hak akses anggota tim?',
        a: 'Setiap aksi diverifikasi di server menggunakan peran Owner, Admin, Akuntan, Staf, dan Peninjau (Viewer).',
    },
];

export default function Welcome({ authenticated }: { authenticated: boolean }) {
    return (
        <div className="min-h-dvh bg-canvas text-foreground flex flex-col">
            <Head title="Kasora — Kelola Keuangan Bisnis" />

            <header className="sticky top-0 z-30 border-b border-border bg-surface/95 backdrop-blur-sm">
                <div className="mx-auto flex h-16 max-w-6xl items-center justify-between gap-4 px-4 sm:px-6 lg:px-8">
                    <Link href="/" className="inline-flex items-center">
                        <img src="/asset/brand/kasora-logo-horizontal.png" alt="Kasora" className="h-7 w-auto sm:h-8" />
                    </Link>

                    <div className="flex items-center gap-2 sm:gap-3">
                        <ThemeToggle compact />
                        {authenticated ? (
                            <Link
                                href="/dashboard"
                                className="inline-flex min-h-[44px] items-center gap-2 rounded-[10px] bg-primary px-4 text-sm font-medium text-primary-foreground hover:opacity-90"
                            >
                                Buka Workspace
                                <ArrowRight className="h-4 w-4" aria-hidden="true" />
                            </Link>
                        ) : (
                            <>
                                <Link
                                    href="/login"
                                    className="inline-flex min-h-[44px] items-center rounded-[10px] border border-border bg-surface px-4 text-sm font-medium text-foreground hover:bg-surface-muted"
                                >
                                    Masuk
                                </Link>
                                <Link
                                    href="/register"
                                    className="inline-flex min-h-[44px] items-center rounded-[10px] bg-primary px-4 text-sm font-medium text-primary-foreground hover:opacity-90"
                                >
                                    Daftar
                                </Link>
                            </>
                        )}
                    </div>
                </div>
            </header>

            <main className="flex-1">
                {/* Hero */}
                <section className="mx-auto max-w-6xl px-4 py-12 sm:px-6 sm:py-20 lg:px-8">
                    <div className="max-w-3xl space-y-5">
                        <p className="text-sm font-medium text-primary">Platform Keuangan UMKM Indonesia</p>
                        <h1 className="text-3xl font-semibold tracking-tight text-foreground sm:text-5xl leading-[1.15]">
                            Kelola keuangan bisnis dengan lebih mudah, terarah, dan terintegrasi.
                        </h1>
                        <p className="text-base sm:text-lg text-muted-foreground leading-relaxed">
                            Kasora membantu UMKM, agensi, dan bisnis jasa mencatat arus kas, mengontrol anggaran,
                            menerbitkan faktur, dan menjaga pembukuan double-entry yang akurat.
                        </p>
                        <div className="flex flex-wrap items-center gap-3 pt-2">
                            <Link
                                href={authenticated ? '/dashboard' : '/register'}
                                className="inline-flex min-h-[48px] items-center gap-2 rounded-[10px] bg-primary px-5 text-base font-medium text-primary-foreground hover:opacity-90"
                            >
                                {authenticated ? 'Masuk ke Ringkasan' : 'Mulai Gratis Sekarang'}
                                <ArrowRight className="h-4 w-4" aria-hidden="true" />
                            </Link>
                            {!authenticated && (
                                <Link
                                    href="/login"
                                    className="inline-flex min-h-[48px] items-center rounded-[10px] border border-border bg-surface px-5 text-base font-medium text-foreground hover:bg-surface-muted"
                                >
                                    Sudah punya akun
                                </Link>
                            )}
                        </div>
                    </div>

                    {/* Explicitly labelled Demo Product Preview */}
                    <div className="mt-12 rounded-[16px] border border-border bg-surface p-5 sm:p-6">
                        <div className="mb-4 flex items-center justify-between gap-2 border-b border-border pb-3">
                            <div>
                                <p className="text-sm font-semibold">Kasora Creative Studio</p>
                                <p className="text-xs text-muted-foreground">Contoh Tampilan Ringkasan (Data Demo)</p>
                            </div>
                            <span className="rounded-full bg-surface-muted px-2.5 py-0.5 text-xs font-medium text-muted-foreground">
                                Preview Demo
                            </span>
                        </div>
                        <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                            <div className="rounded-[10px] border border-border p-4">
                                <p className="text-xs text-muted-foreground">Total Saldo Likuid</p>
                                <p className="mt-1 text-xl font-semibold tabular-nums">Rp 39.000.000</p>
                            </div>
                            <div className="rounded-[10px] border border-border p-4">
                                <p className="text-xs text-muted-foreground">Arus Masuk</p>
                                <p className="mt-1 text-xl font-semibold text-income tabular-nums">Rp 15.000.000</p>
                            </div>
                            <div className="rounded-[10px] border border-border p-4">
                                <p className="text-xs text-muted-foreground">Arus Keluar</p>
                                <p className="mt-1 text-xl font-semibold text-expense tabular-nums">Rp 3.500.000</p>
                            </div>
                        </div>
                    </div>

                    {/* Features */}
                    <div className="mt-10 grid grid-cols-1 gap-4 sm:grid-cols-3">
                        <Card>
                            <CardHeader>
                                <ShieldCheck className="h-5 w-5 text-primary mb-1" aria-hidden="true" />
                                <CardTitle>Isolasi Multi-Workspace</CardTitle>
                                <CardDescription>
                                    Kelola beberapa unit usaha dalam satu akun dengan pemisahan data yang ketat.
                                </CardDescription>
                            </CardHeader>
                        </Card>

                        <Card>
                            <CardHeader>
                                <Users className="h-5 w-5 text-primary mb-1" aria-hidden="true" />
                                <CardTitle>Peran & Persetujuan Tim</CardTitle>
                                <CardDescription>
                                    Atur hak akses Owner, Admin, Akuntan, Staf, dan Peninjau beserta alur persetujuan.
                                </CardDescription>
                            </CardHeader>
                        </Card>

                        <Card>
                            <CardHeader>
                                <BookCheck className="h-5 w-5 text-primary mb-1" aria-hidden="true" />
                                <CardTitle>Pembukuan Double-Entry</CardTitle>
                                <CardDescription>
                                    Setiap transaksi terposting menghasilkan jurnal seimbang yang dapat diaudit.
                                </CardDescription>
                            </CardHeader>
                        </Card>
                    </div>
                </section>

                {/* Pricing */}
                <section className="border-t border-border bg-surface py-14">
                    <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
                        <div className="max-w-2xl mb-8">
                            <h2 className="text-2xl font-semibold tracking-tight sm:text-3xl">
                                Pilihan Paket Workspace
                            </h2>
                            <p className="mt-2 text-sm sm:text-base text-muted-foreground">
                                Mulai gratis dan tingkatkan kapasitas sesuai pertumbuhan tim dan transaksi bisnis Anda.
                            </p>
                        </div>
                        <div className="grid grid-cols-1 gap-4 lg:grid-cols-3">
                            {plans.map((p) => (
                                <Card key={p.name}>
                                    <CardHeader>
                                        <CardTitle>{p.name}</CardTitle>
                                        <p className="text-xl font-semibold tabular-nums">{p.price}</p>
                                        <CardDescription>{p.desc}</CardDescription>
                                    </CardHeader>
                                    <CardContent>
                                        <ul className="space-y-2 text-sm text-muted-foreground">
                                            {p.features.map((f) => (
                                                <li key={f} className="flex items-center gap-2">
                                                    <Check
                                                        className="h-4 w-4 text-primary shrink-0"
                                                        aria-hidden="true"
                                                    />
                                                    <span>{f}</span>
                                                </li>
                                            ))}
                                        </ul>
                                    </CardContent>
                                </Card>
                            ))}
                        </div>
                    </div>
                </section>

                {/* FAQ */}
                <section className="mx-auto max-w-6xl px-4 py-14 sm:px-6 lg:px-8">
                    <h2 className="text-2xl font-semibold tracking-tight mb-6">Pertanyaan Umum</h2>
                    <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
                        {faqs.map((item) => (
                            <Card key={item.q}>
                                <CardHeader>
                                    <CardTitle className="text-base">{item.q}</CardTitle>
                                    <CardDescription>{item.a}</CardDescription>
                                </CardHeader>
                            </Card>
                        ))}
                    </div>
                </section>
            </main>

            <footer className="border-t border-border bg-surface">
                <div className="mx-auto flex max-w-6xl flex-col gap-2 px-4 py-6 text-sm text-muted-foreground sm:flex-row sm:items-center sm:justify-between sm:px-6 lg:px-8">
                    <span>© {new Date().getFullYear()} Kasora.</span>
                    <span>Take Control of Your Business Finances.</span>
                </div>
            </footer>
        </div>
    );
}

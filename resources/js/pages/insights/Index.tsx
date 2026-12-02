import { Head, Link, usePage } from '@inertiajs/react';
import { AlertTriangle, ArrowRight, Info, Sparkles } from 'lucide-react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { AppShell } from '@/layouts/AppShell';
import { cn, formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface AnalyticsPayload {
    liquid_balance_minor: number;
    total_inflow_minor: number;
    total_outflow_minor: number;
    avg_monthly_burn_minor: number;
    runway_months: number | null;
    ar_outstanding_minor: number;
    ap_outstanding_minor: number;
    insights: Array<{
        severity: 'info' | 'warning' | 'critical';
        title: string;
        detail: string;
        action_href: string;
    }>;
}

export default function InsightsIndex({ analytics }: { analytics: AnalyticsPayload }) {
    const { auth } = usePage<SharedProps>().props;
    const currency = auth.workspace?.active_business.currency ?? 'IDR';

    return (
        <AppShell
            title="Analitik Lanjutan & Insights"
            subtitle="Metrik ketahanan kas, piutang/utang, dan rekomendasi berbasis data buku besar"
        >
            <Head title="Analitik & Insights — Kasora" />

            <section className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Estimasi Burn Rate / Bulan</CardDescription>
                        <CardTitle className="text-2xl tabular-nums">
                            {formatCurrency(analytics.avg_monthly_burn_minor, currency)}
                        </CardTitle>
                    </CardHeader>
                </Card>

                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Ketahanan Kas (Runway)</CardDescription>
                        <CardTitle className="text-2xl tabular-nums">
                            {analytics.runway_months !== null ? `${analytics.runway_months} Bulan` : '—'}
                        </CardTitle>
                    </CardHeader>
                </Card>

                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Piutang Belum Tertagih (AR)</CardDescription>
                        <CardTitle className="text-2xl text-income tabular-nums">
                            {formatCurrency(analytics.ar_outstanding_minor, currency)}
                        </CardTitle>
                    </CardHeader>
                </Card>

                <Card>
                    <CardHeader className="pb-2">
                        <CardDescription>Utang Pemasok (AP)</CardDescription>
                        <CardTitle className="text-2xl text-expense tabular-nums">
                            {formatCurrency(analytics.ap_outstanding_minor, currency)}
                        </CardTitle>
                    </CardHeader>
                </Card>
            </section>

            <Card>
                <CardHeader>
                    <CardTitle className="flex items-center gap-2">
                        <Sparkles className="h-5 w-5 text-primary" aria-hidden="true" />
                        Financial Insights
                    </CardTitle>
                    <CardDescription>
                        Dihitung langsung dari saldo likuid, anggaran aktif, faktur, dan tagihan workspace Anda.
                    </CardDescription>
                </CardHeader>
                <CardContent className="space-y-3">
                    {analytics.insights.map((item, idx) => {
                        const isCrit = item.severity === 'critical';
                        const isWarn = item.severity === 'warning';
                        const Icon = isCrit || isWarn ? AlertTriangle : Info;
                        return (
                            <div
                                key={`${item.title}-${idx}`}
                                className={cn(
                                    'flex flex-col gap-3 rounded-[10px] border p-4 sm:flex-row sm:items-center sm:justify-between',
                                    isCrit
                                        ? 'border-expense/40 bg-expense/5'
                                        : isWarn
                                          ? 'border-warning/40 bg-warning/5'
                                          : 'border-border bg-surface-muted/40',
                                )}
                            >
                                <div className="flex items-start gap-3">
                                    <Icon
                                        className={cn(
                                            'mt-0.5 h-5 w-5 shrink-0',
                                            isCrit ? 'text-expense' : isWarn ? 'text-warning' : 'text-primary',
                                        )}
                                        aria-hidden="true"
                                    />
                                    <div>
                                        <p className="font-medium text-foreground">{item.title}</p>
                                        <p className="text-sm text-muted-foreground">{item.detail}</p>
                                    </div>
                                </div>
                                <Link
                                    href={item.action_href}
                                    className="inline-flex min-h-[40px] items-center gap-1.5 text-sm font-medium text-primary hover:underline shrink-0"
                                >
                                    Tinjau
                                    <ArrowRight className="h-4 w-4" aria-hidden="true" />
                                </Link>
                            </div>
                        );
                    })}
                </CardContent>
            </Card>
        </AppShell>
    );
}

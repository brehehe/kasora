import { Head, router, usePage } from '@inertiajs/react';
import { Check } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { AppShell } from '@/layouts/AppShell';
import { cn, formatCurrency } from '@/lib/utils';
import type { SharedProps } from '@/types';

interface PlanItem {
    id: number;
    code: string;
    name: string;
    monthly_price_minor: number;
    max_members: number;
    max_accounts: number;
    features_json: string;
}

interface WorkspaceSubscription {
    id: number;
    plan_id: number;
    status: string;
    billing_cycle: string;
    current_period_start: string;
    current_period_end: string;
}

export default function BillingSettings({
    plans,
    subscription,
}: {
    plans: PlanItem[];
    subscription: WorkspaceSubscription;
}) {
    const { auth } = usePage<SharedProps>().props;
    const canManage = auth.workspace?.permissions.includes('workspace.manage') ?? false;

    const selectPlan = (code: string) => {
        if (!canManage) return;
        router.post('/settings/billing/plan', { plan_code: code });
    };

    return (
        <AppShell title="Paket & Billing Workspace" subtitle="Kelola paket langganan dan kapasitas workspace Anda">
            <Head title="Paket & Billing — Kasora" />

            <div className="grid grid-cols-1 gap-4 lg:grid-cols-3">
                {plans.map((plan) => {
                    const isCurrent = plan.id === subscription.plan_id;
                    let features: string[] = [];
                    try {
                        features = JSON.parse(plan.features_json) as string[];
                    } catch {
                        features = [];
                    }

                    return (
                        <Card key={plan.id} className={cn(isCurrent && 'border-primary')}>
                            <CardHeader>
                                <CardTitle className="flex items-center justify-between">
                                    <span>{plan.name}</span>
                                    {isCurrent && (
                                        <span className="rounded-full bg-primary/10 px-2.5 py-0.5 text-xs font-medium text-primary">
                                            Aktif
                                        </span>
                                    )}
                                </CardTitle>
                                <CardDescription className="text-xl font-semibold text-foreground tabular-nums">
                                    {plan.monthly_price_minor === 0
                                        ? 'Gratis'
                                        : `${formatCurrency(plan.monthly_price_minor, 'IDR')} / bln`}
                                </CardDescription>
                            </CardHeader>
                            <CardContent className="space-y-4">
                                <ul className="space-y-2 text-sm text-muted-foreground">
                                    {features.map((f) => (
                                        <li key={f} className="flex items-center gap-2">
                                            <Check className="h-4 w-4 text-primary shrink-0" aria-hidden="true" />
                                            <span>{f}</span>
                                        </li>
                                    ))}
                                </ul>
                                {canManage && (
                                    <Button
                                        variant={isCurrent ? 'outline' : 'primary'}
                                        className="w-full"
                                        disabled={isCurrent}
                                        onClick={() => selectPlan(plan.code)}
                                    >
                                        {isCurrent ? 'Paket Saat Ini' : 'Pilih Paket'}
                                    </Button>
                                )}
                            </CardContent>
                        </Card>
                    );
                })}
            </div>
        </AppShell>
    );
}

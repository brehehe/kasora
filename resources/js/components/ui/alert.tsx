import { AlertCircle, CheckCircle2 } from 'lucide-react';
import { cn } from '@/lib/utils';

interface AlertBannerProps {
    variant: 'success' | 'error';
    message: string;
    className?: string;
}

export function AlertBanner({ variant, message, className }: AlertBannerProps) {
    const isError = variant === 'error';
    return (
        <div
            role={isError ? 'alert' : 'status'}
            className={cn(
                'flex items-start gap-2.5 rounded-[10px] border px-3.5 py-2.5 text-sm',
                isError
                    ? 'border-expense/30 bg-expense/10 text-expense'
                    : 'border-primary/30 bg-primary/10 text-primary',
                className,
            )}
        >
            {isError ? (
                <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
            ) : (
                <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
            )}
            <span>{message}</span>
        </div>
    );
}

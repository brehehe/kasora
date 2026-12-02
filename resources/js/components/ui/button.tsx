import * as React from 'react';
import { cn } from '@/lib/utils';

export interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
    variant?: 'primary' | 'secondary' | 'outline' | 'ghost' | 'danger';
    size?: 'sm' | 'md' | 'lg' | 'icon';
}

const variantClasses: Record<NonNullable<ButtonProps['variant']>, string> = {
    primary: 'bg-primary text-primary-foreground hover:opacity-90',
    secondary: 'bg-surface-muted text-foreground hover:bg-border/60',
    outline: 'border border-border bg-surface text-foreground hover:bg-surface-muted',
    ghost: 'text-muted-foreground hover:bg-surface-muted hover:text-foreground',
    danger: 'bg-expense text-white hover:opacity-90',
};

const sizeClasses: Record<NonNullable<ButtonProps['size']>, string> = {
    sm: 'min-h-[36px] px-3 text-xs rounded-[8px]',
    md: 'min-h-[44px] px-4 text-sm rounded-[10px]',
    lg: 'min-h-[48px] px-5 text-base rounded-[10px]',
    icon: 'h-11 w-11 rounded-[10px] p-0',
};

export const Button = React.forwardRef<HTMLButtonElement, ButtonProps>(
    ({ className, variant = 'primary', size = 'md', type = 'button', ...props }, ref) => (
        <button
            ref={ref}
            type={type}
            className={cn(
                'inline-flex items-center justify-center gap-2 font-medium transition-colors duration-150 disabled:pointer-events-none disabled:opacity-50 cursor-pointer',
                variantClasses[variant],
                sizeClasses[size],
                className,
            )}
            {...props}
        />
    ),
);

Button.displayName = 'Button';

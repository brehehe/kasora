import * as React from 'react';
import { cn } from '@/lib/utils';

export interface LabelProps extends React.LabelHTMLAttributes<HTMLLabelElement> {
    required?: boolean;
}

export const Label = React.forwardRef<HTMLLabelElement, LabelProps>(
    ({ className, children, required, ...props }, ref) => (
        <label
            ref={ref}
            className={cn('block text-[13px] sm:text-sm font-medium text-foreground', className)}
            {...props}
        >
            {children}
            {required && (
                <span className="ml-1 text-expense" aria-hidden="true">
                    *
                </span>
            )}
        </label>
    ),
);

Label.displayName = 'Label';

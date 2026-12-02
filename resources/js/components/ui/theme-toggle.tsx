import { Monitor, Moon, Sun } from 'lucide-react';
import { useEffect, useState } from 'react';
import { cn } from '@/lib/utils';

type ThemeMode = 'light' | 'dark' | 'system';

function applyTheme(mode: ThemeMode) {
    const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    const isDark = mode === 'dark' || (mode === 'system' && prefersDark);
    document.documentElement.classList.toggle('dark', isDark);
    document.documentElement.dataset.theme = mode;
    localStorage.setItem('kasora-theme', mode);
}

export function ThemeToggle({ compact = false }: { compact?: boolean }) {
    const [mode, setMode] = useState<ThemeMode>('system');

    useEffect(() => {
        const stored = (localStorage.getItem('kasora-theme') as ThemeMode | null) ?? 'system';
        setMode(stored);
    }, []);

    const cycle = () => {
        const order: ThemeMode[] = ['light', 'dark', 'system'];
        const next = order[(order.indexOf(mode) + 1) % order.length];
        setMode(next);
        applyTheme(next);
    };

    const Icon = mode === 'dark' ? Moon : mode === 'light' ? Sun : Monitor;
    const label = mode === 'dark' ? 'Gelap' : mode === 'light' ? 'Terang' : 'Sistem';

    return (
        <button
            type="button"
            onClick={cycle}
            aria-label={`Tema tampilan: ${label}. Klik untuk mengganti.`}
            className={cn(
                'inline-flex min-h-[44px] items-center justify-center gap-2 rounded-[10px] border border-border bg-surface text-sm text-foreground transition-colors hover:bg-surface-muted cursor-pointer',
                compact ? 'w-11 px-0' : 'px-3',
            )}
        >
            <Icon className="h-[18px] w-[18px]" aria-hidden="true" />
            {!compact && <span className="hidden sm:inline text-xs font-medium">{label}</span>}
        </button>
    );
}

import type { MonitorCheck } from '@/types/pulsehook';

interface Props {
    checks: MonitorCheck[];
    slots?: number;
    heightClass?: string;
}

export function HeartbeatBar({ checks, slots = 24, heightClass = 'h-7' }: Props) {
    const padded: (MonitorCheck | null)[] = [
        ...Array.from({ length: Math.max(0, slots - checks.length) }, () => null),
        ...checks.slice(-slots),
    ];

    return (
        <div className={`flex items-end gap-0.5 ${heightClass}`} role="img" aria-label="Uptime heartbeat history">
            {padded.map((check, index) => {
                if (!check) {
                    return (
                        <div
                            key={`empty-${index}`}
                            className="h-full flex-1 rounded-xs bg-zinc-200/70 dark:bg-zinc-800"
                            title="No check data"
                        />
                    );
                }

                const color =
                    check.status === 'up'
                        ? 'bg-emerald-500 hover:bg-emerald-400'
                        : check.status === 'degraded'
                          ? 'bg-amber-400 hover:bg-amber-300'
                          : 'bg-red-500 hover:bg-red-400';

                const label = `${check.status.toUpperCase()} · HTTP ${check.status_code ?? 'ERR'} · ${check.response_ms}ms · ${new Date(check.checked_at).toLocaleString()}`;

                return (
                    <div
                        key={check.id}
                        className={`h-full flex-1 rounded-xs transition-colors ${color}`}
                        title={label}
                    />
                );
            })}
        </div>
    );
}

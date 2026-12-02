import { Badge } from '@fluxui-dev/react';

import type { MonitorStatus } from '@/types/pulsehook';

const STATUS_META: Record<MonitorStatus, { label: string; color: 'emerald' | 'amber' | 'red' | 'zinc'; dot: string }> =
    {
        up: { label: 'Operational', color: 'emerald', dot: 'bg-emerald-500' },
        degraded: { label: 'Degraded', color: 'amber', dot: 'bg-amber-500' },
        down: { label: 'Down', color: 'red', dot: 'bg-red-500' },
        pending: { label: 'Pending', color: 'zinc', dot: 'bg-zinc-400' },
    };

export function StatusBadge({ status }: { status: MonitorStatus }) {
    const meta = STATUS_META[status] ?? STATUS_META.pending;

    return (
        <Badge color={meta.color} size="sm" rounded>
            <span className={`inline-block size-1.5 rounded-full ${meta.dot}`} />
            {meta.label}
        </Badge>
    );
}

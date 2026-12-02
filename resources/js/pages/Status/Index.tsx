import { Badge, Button, Card, Heading, Link, Separator, Text } from '@fluxui-dev/react';
import { ArrowUpRightIcon, CheckCircleIcon, ClockIcon, ExclamationTriangleIcon } from '@fluxui-dev/react/icons';
import { Head, usePoll } from '@inertiajs/react';

import { HeartbeatBar } from '@/components/HeartbeatBar';
import { StatusBadge } from '@/components/StatusBadge';
import { formatDuration, formatRelativeTime, type MonitorCheck, type MonitorStatus } from '@/types/pulsehook';

interface PublicMonitor {
    id: number;
    name: string;
    slug: string;
    url: string;
    status: MonitorStatus;
    last_status_code: number | null;
    last_response_ms: number | null;
    last_checked_at: string | null;
    uptime_pct: number;
    checks: MonitorCheck[];
}

interface PublicIncident {
    id: number;
    monitor_name: string;
    monitor_slug: string;
    title: string;
    cause: string | null;
    status_code: number | null;
    started_at: string;
    resolved_at: string | null;
    duration_seconds: number | null;
}

interface Props {
    overallStatus: 'operational' | 'degraded' | 'partial_outage' | 'major_outage';
    monitors: PublicMonitor[];
    incidents: PublicIncident[];
    generatedAt: string;
}

const BANNER_META = {
    operational: {
        title: 'All Systems Operational',
        subtitle: 'Every monitored public service is healthy and responding normally.',
        classes:
            'border-emerald-200 bg-emerald-50 text-emerald-950 dark:border-emerald-900/60 dark:bg-emerald-950/40 dark:text-emerald-100',
        dot: 'bg-emerald-500',
        ok: true,
    },
    degraded: {
        title: 'Degraded Performance',
        subtitle: 'Some endpoints are experiencing elevated response times.',
        classes:
            'border-amber-200 bg-amber-50 text-amber-950 dark:border-amber-900/60 dark:bg-amber-950/40 dark:text-amber-100',
        dot: 'bg-amber-500',
        ok: false,
    },
    partial_outage: {
        title: 'Partial System Outage',
        subtitle: 'One or more monitored endpoints are currently unreachable.',
        classes: 'border-red-200 bg-red-50 text-red-950 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-100',
        dot: 'bg-red-500',
        ok: false,
    },
    major_outage: {
        title: 'Major System Outage',
        subtitle: 'All monitored endpoints are currently reporting downtime.',
        classes: 'border-red-300 bg-red-100 text-red-950 dark:border-red-900 dark:bg-red-950/70 dark:text-red-100',
        dot: 'bg-red-600',
        ok: false,
    },
};

export default function StatusIndex({ overallStatus, monitors, incidents, generatedAt }: Props) {
    usePoll(30_000);
    const banner = BANNER_META[overallStatus] ?? BANNER_META.operational;

    return (
        <div className="min-h-dvh bg-zinc-50 text-zinc-900 dark:bg-zinc-950 dark:text-zinc-100">
            <Head title="System Status — PulseHook" />

            <header className="mx-auto flex w-full max-w-4xl items-center justify-between px-6 py-6">
                <Link href="/" className="flex items-center gap-2.5 font-semibold tracking-tight">
                    <span className="flex size-7 items-center justify-center rounded-lg bg-zinc-900 dark:bg-zinc-800">
                        <span className="size-2 rounded-full bg-emerald-400 shadow-[0_0_8px_#34d399]" />
                    </span>
                    <span>PulseHook Status</span>
                </Link>

                <div className="flex items-center gap-2">
                    <Button
                        href="/api/status"
                        target="_blank"
                        size="xs"
                        variant="ghost"
                        iconTrailing={ArrowUpRightIcon}
                    >
                        JSON API
                    </Button>
                    <Button href="/dashboard" size="xs" variant="outline">
                        Dashboard
                    </Button>
                </div>
            </header>

            <main className="mx-auto w-full max-w-4xl px-6 pb-16">
                <div className={`rounded-xl border p-6 ${banner.classes}`}>
                    <div className="flex items-center gap-3">
                        {banner.ok ? (
                            <CheckCircleIcon className="size-7 shrink-0 text-emerald-600 dark:text-emerald-400" />
                        ) : (
                            <ExclamationTriangleIcon className="size-7 shrink-0 text-red-600 dark:text-red-400" />
                        )}
                        <div>
                            <h1 className="text-xl font-semibold">{banner.title}</h1>
                            <p className="mt-0.5 text-sm opacity-85">{banner.subtitle}</p>
                        </div>
                    </div>
                </div>

                <section className="mt-8">
                    <div className="mb-3 flex items-center justify-between">
                        <Heading size="lg" level={2}>
                            Monitored Services
                        </Heading>
                        <Text size="sm" variant="subtle">
                            Last updated {formatRelativeTime(generatedAt)}
                        </Text>
                    </div>

                    {monitors.length === 0 ? (
                        <Card className="py-10 text-center">
                            <Text variant="subtle">No public monitors are configured yet.</Text>
                        </Card>
                    ) : (
                        <div className="flex flex-col gap-4">
                            {monitors.map((monitor) => (
                                <Card key={monitor.id}>
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <div>
                                            <div className="flex items-center gap-2.5">
                                                <Heading>{monitor.name}</Heading>
                                                <StatusBadge status={monitor.status} />
                                            </div>
                                            <div className="mt-0.5 font-mono text-xs text-zinc-500">{monitor.url}</div>
                                        </div>

                                        <div className="flex items-center gap-4 text-sm">
                                            <div className="text-right">
                                                <div className="font-semibold tabular-nums">
                                                    {monitor.uptime_pct.toFixed(2)}%
                                                </div>
                                                <div className="text-xs text-zinc-500">uptime</div>
                                            </div>
                                            <div className="text-right">
                                                <div className="font-semibold tabular-nums">
                                                    {monitor.last_response_ms != null
                                                        ? `${monitor.last_response_ms}ms`
                                                        : '—'}
                                                </div>
                                                <div className="text-xs text-zinc-500">latency</div>
                                            </div>
                                        </div>
                                    </div>

                                    <div className="mt-4">
                                        <HeartbeatBar checks={monitor.checks} slots={30} heightClass="h-7" />
                                        <div className="mt-1.5 flex items-center justify-between text-xs text-zinc-500">
                                            <span>30 recent checks</span>
                                            <span>Last probe: {formatRelativeTime(monitor.last_checked_at)}</span>
                                        </div>
                                    </div>
                                </Card>
                            ))}
                        </div>
                    )}
                </section>

                <Separator variant="subtle" className="my-10" />

                <section>
                    <Heading size="lg" level={2} className="mb-3">
                        Recent Incidents
                    </Heading>

                    {incidents.length === 0 ? (
                        <Card className="py-8 text-center">
                            <Text variant="subtle">No incidents recorded across public services.</Text>
                        </Card>
                    ) : (
                        <div className="flex flex-col gap-3">
                            {incidents.map((incident) => (
                                <Card key={incident.id}>
                                    <div className="flex flex-wrap items-start justify-between gap-2">
                                        <div>
                                            <div className="flex flex-wrap items-center gap-2">
                                                <span className="font-medium">{incident.title}</span>
                                                <Badge
                                                    color={incident.resolved_at ? 'emerald' : 'red'}
                                                    size="sm"
                                                    rounded
                                                >
                                                    {incident.resolved_at ? 'Resolved' : 'Ongoing'}
                                                </Badge>
                                            </div>
                                            {incident.cause && (
                                                <Text size="sm" variant="subtle" className="mt-1">
                                                    {incident.cause}
                                                </Text>
                                            )}
                                        </div>

                                        <div className="flex items-center gap-1.5 text-xs text-zinc-500">
                                            <ClockIcon className="size-3.5" />
                                            <span>Duration: {formatDuration(incident.duration_seconds)}</span>
                                        </div>
                                    </div>
                                    <div className="mt-2 text-xs text-zinc-500">
                                        Started {new Date(incident.started_at).toLocaleString()}
                                        {incident.resolved_at &&
                                            ` · Resolved ${new Date(incident.resolved_at).toLocaleString()}`}
                                    </div>
                                </Card>
                            ))}
                        </div>
                    )}
                </section>

                <footer className="mt-12 flex flex-wrap items-center justify-between gap-2 border-t border-zinc-200/80 pt-6 text-xs text-zinc-500 dark:border-zinc-800">
                    <span>
                        Powered by <strong>PulseHook</strong> (Laravel for Rust)
                    </span>
                    <Link href="https://arya-wiguna.my.id" external>
                        Built by Arya Wiguna · arya-wiguna.my.id
                    </Link>
                </footer>
            </main>
        </div>
    );
}

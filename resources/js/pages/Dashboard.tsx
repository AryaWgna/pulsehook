import { Badge, Button, Callout, Card, Heading, Link, Separator, Text } from '@fluxui-dev/react';
import {
    BellAlertIcon,
    BoltIcon,
    ExclamationTriangleIcon,
    GlobeAltIcon,
    PlayIcon,
    PlusIcon,
    ServerStackIcon,
} from '@fluxui-dev/react/icons';
import { Form, Head, usePoll } from '@inertiajs/react';

import { FlashBanner } from '@/components/FlashBanner';
import { HeartbeatBar } from '@/components/HeartbeatBar';
import { StatusBadge } from '@/components/StatusBadge';
import AppLayout from '@/layouts/AppLayout';
import { formatRelativeTime, type Incident, type MonitorSummary } from '@/types/pulsehook';

interface RecentWebhook {
    id: number;
    endpoint_id: number;
    endpoint_name: string;
    method: string;
    path: string;
    body_size: number;
    signature_valid: boolean | null;
    replay_status_code: number | null;
    received_at: string;
}

interface Props {
    summary: {
        totalMonitors: number;
        upCount: number;
        degradedCount: number;
        downCount: number;
        overallUptime: number;
        avgLatencyMs: number;
        openIncidents: number;
        webhookEndpoints: number;
        totalWebhookRequests: number;
        activeAlertChannels: number;
    };
    monitors: MonitorSummary[];
    openIncidents: Incident[];
    recentWebhooks: RecentWebhook[];
}

export default function Dashboard({ summary, monitors, openIncidents, recentWebhooks }: Props) {
    usePoll(30_000);

    return (
        <AppLayout>
            <Head title="Dashboard — PulseHook" />

            <div className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <Heading size="xl" level={1}>
                        Operations Telemetry
                    </Heading>
                    <Text className="mt-1">Real-time HTTP uptime probes, webhook deliveries, and alerting status.</Text>
                </div>

                <div className="flex flex-wrap items-center gap-2">
                    <Button href="/status" target="_blank" size="sm" variant="ghost" icon={GlobeAltIcon}>
                        Status Page
                    </Button>
                    <Button href="/webhooks/create" size="sm" variant="outline" icon={BoltIcon}>
                        New Webhook
                    </Button>
                    <Button href="/monitors/create" size="sm" variant="primary" icon={PlusIcon}>
                        New Monitor
                    </Button>
                </div>
            </div>

            <div className="mt-6">
                <FlashBanner />
            </div>

            {openIncidents.length > 0 && (
                <Callout
                    variant="danger"
                    icon={ExclamationTriangleIcon}
                    heading={`${openIncidents.length} active incident${openIncidents.length > 1 ? 's' : ''} detected`}
                    className="mb-6"
                >
                    <div className="mt-1 flex flex-col gap-1 text-sm">
                        {openIncidents.slice(0, 3).map((inc) => (
                            <div key={inc.id} className="flex flex-wrap items-center gap-2">
                                <span className="font-medium">{inc.title}</span>
                                <span className="text-xs opacity-80">
                                    ({inc.cause ?? 'Probe failure'} · started {formatRelativeTime(inc.started_at)})
                                </span>
                            </div>
                        ))}
                    </div>
                </Callout>
            )}

            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <Card>
                    <Text size="sm" variant="subtle">
                        Overall Uptime
                    </Text>
                    <div className="mt-2 flex items-baseline justify-between">
                        <span className="text-3xl font-semibold tabular-nums">{summary.overallUptime.toFixed(2)}%</span>
                        <Badge color={summary.downCount > 0 ? 'red' : 'emerald'} size="sm" rounded>
                            {summary.upCount}/{summary.totalMonitors} Up
                        </Badge>
                    </div>
                </Card>

                <Card>
                    <Text size="sm" variant="subtle">
                        Average Latency
                    </Text>
                    <div className="mt-2 flex items-baseline justify-between">
                        <span className="text-3xl font-semibold tabular-nums">{summary.avgLatencyMs}ms</span>
                        <Text size="sm" variant="subtle">
                            HTTP probe RTT
                        </Text>
                    </div>
                </Card>

                <Card>
                    <Text size="sm" variant="subtle">
                        Webhooks Captured
                    </Text>
                    <div className="mt-2 flex items-baseline justify-between">
                        <span className="text-3xl font-semibold tabular-nums">{summary.totalWebhookRequests}</span>
                        <Text size="sm" variant="subtle">
                            across {summary.webhookEndpoints} endpoints
                        </Text>
                    </div>
                </Card>

                <Card>
                    <Text size="sm" variant="subtle">
                        Alert Channels
                    </Text>
                    <div className="mt-2 flex items-baseline justify-between">
                        <span className="text-3xl font-semibold tabular-nums">{summary.activeAlertChannels}</span>
                        <Link href="/alerts" className="text-xs">
                            Manage
                        </Link>
                    </div>
                </Card>
            </div>

            <div className="mt-8 grid gap-6 lg:grid-cols-3">
                <Card className="lg:col-span-2">
                    <div className="mb-4 flex items-center justify-between gap-2">
                        <div className="flex items-center gap-2">
                            <ServerStackIcon className="size-4 text-zinc-500" />
                            <Heading>Uptime Monitors</Heading>
                        </div>
                        <Link href="/monitors" className="text-sm">
                            View all
                        </Link>
                    </div>

                    {monitors.length === 0 ? (
                        <div className="flex flex-col items-center justify-center gap-3 py-10 text-center">
                            <Text variant="subtle">No uptime monitors yet. Add your first HTTP endpoint.</Text>
                            <Button href="/monitors/create" size="sm" variant="primary" icon={PlusIcon}>
                                Add Monitor
                            </Button>
                        </div>
                    ) : (
                        <div className="flex flex-col gap-4">
                            {monitors.slice(0, 6).map(({ monitor, uptime_pct, recent_checks }) => (
                                <div
                                    key={monitor.id}
                                    className="rounded-lg border border-zinc-200/80 p-4 dark:border-zinc-800"
                                >
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <div className="min-w-0">
                                            <div className="flex flex-wrap items-center gap-2">
                                                <Link
                                                    href={`/monitors/${monitor.id}`}
                                                    className="font-medium hover:underline"
                                                >
                                                    {monitor.name}
                                                </Link>
                                                <StatusBadge status={monitor.status} />
                                            </div>
                                            <div className="mt-0.5 truncate font-mono text-xs text-zinc-500">
                                                {monitor.method} {monitor.url}
                                            </div>
                                        </div>

                                        <div className="flex items-center gap-3">
                                            <div className="text-right text-xs">
                                                <div className="font-semibold tabular-nums">
                                                    {uptime_pct.toFixed(1)}%
                                                </div>
                                                <div className="text-zinc-500 tabular-nums">
                                                    {monitor.last_response_ms != null
                                                        ? `${monitor.last_response_ms}ms`
                                                        : '—'}
                                                </div>
                                            </div>
                                            <Form action={`/monitors/${monitor.id}/checks`} method="post">
                                                <Button type="submit" size="xs" variant="outline" icon={PlayIcon}>
                                                    Check
                                                </Button>
                                            </Form>
                                        </div>
                                    </div>

                                    <div className="mt-3">
                                        <HeartbeatBar checks={recent_checks} slots={24} heightClass="h-5" />
                                    </div>
                                </div>
                            ))}
                        </div>
                    )}
                </Card>

                <Card>
                    <div className="mb-4 flex items-center justify-between gap-2">
                        <div className="flex items-center gap-2">
                            <BoltIcon className="size-4 text-zinc-500" />
                            <Heading>Recent Webhooks</Heading>
                        </div>
                        <Link href="/webhooks" className="text-sm">
                            Inspector
                        </Link>
                    </div>

                    {recentWebhooks.length === 0 ? (
                        <div className="flex flex-col items-center justify-center gap-3 py-10 text-center">
                            <Text variant="subtle">No captured webhook deliveries yet.</Text>
                            <Button href="/webhooks/create" size="sm" variant="outline" icon={PlusIcon}>
                                Create Catcher
                            </Button>
                        </div>
                    ) : (
                        <div className="flex flex-col divide-y divide-zinc-200/70 dark:divide-zinc-800">
                            {recentWebhooks.map((hook) => (
                                <div key={hook.id} className="flex items-center justify-between gap-2 py-3 first:pt-0">
                                    <div className="min-w-0">
                                        <div className="flex items-center gap-2">
                                            <Badge color="sky" size="sm">
                                                {hook.method}
                                            </Badge>
                                            <Link
                                                href={`/webhooks/${hook.endpoint_id}`}
                                                className="truncate text-sm font-medium hover:underline"
                                            >
                                                {hook.endpoint_name}
                                            </Link>
                                        </div>
                                        <div className="mt-1 flex items-center gap-2 text-xs text-zinc-500">
                                            <span>{hook.body_size} B</span>
                                            <span>·</span>
                                            <span>{formatRelativeTime(hook.received_at)}</span>
                                            {hook.signature_valid === true && (
                                                <Badge color="emerald" size="sm">
                                                    HMAC OK
                                                </Badge>
                                            )}
                                            {hook.signature_valid === false && (
                                                <Badge color="red" size="sm">
                                                    Bad Sig
                                                </Badge>
                                            )}
                                        </div>
                                    </div>

                                    {hook.replay_status_code != null && (
                                        <Badge color="zinc" size="sm">
                                            Replay {hook.replay_status_code}
                                        </Badge>
                                    )}
                                </div>
                            ))}
                        </div>
                    )}

                    <Separator variant="subtle" className="my-4" />

                    <div className="flex items-center justify-between text-xs text-zinc-500">
                        <span className="flex items-center gap-1.5">
                            <BellAlertIcon className="size-3.5" />
                            Auto-refreshing every 30s
                        </span>
                        <Link href="/alerts">Alerts →</Link>
                    </div>
                </Card>
            </div>
        </AppLayout>
    );
}

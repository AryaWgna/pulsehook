import { Badge, Button, Card, Heading, Link, Separator, Table, Text } from '@fluxui-dev/react';
import { ArrowLeftIcon, PencilSquareIcon, PlayIcon, TrashIcon } from '@fluxui-dev/react/icons';
import { Form, Head } from '@inertiajs/react';

import { FlashBanner } from '@/components/FlashBanner';
import { HeartbeatBar } from '@/components/HeartbeatBar';
import { StatusBadge } from '@/components/StatusBadge';
import AppLayout from '@/layouts/AppLayout';
import { formatDuration, formatRelativeTime, type Incident, type Monitor, type MonitorCheck } from '@/types/pulsehook';

interface Props {
    monitor: Monitor;
    uptimePct: number;
    avgLatencyMs: number;
    maxLatencyMs: number;
    timeline: MonitorCheck[];
    checks: MonitorCheck[];
    incidents: Incident[];
}

export default function MonitorsShow({
    monitor,
    uptimePct,
    avgLatencyMs,
    maxLatencyMs,
    timeline,
    checks,
    incidents,
}: Props) {
    const chartMax = Math.max(maxLatencyMs, 200);

    return (
        <AppLayout>
            <Head title={`${monitor.name} — PulseHook`} />

            <div className="mb-4">
                <Button href="/monitors" size="xs" variant="ghost" icon={ArrowLeftIcon}>
                    All Monitors
                </Button>
            </div>

            <div className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <div className="flex flex-wrap items-center gap-2.5">
                        <Heading size="xl" level={1}>
                            {monitor.name}
                        </Heading>
                        <StatusBadge status={monitor.status} />
                        {monitor.is_public && (
                            <Badge color="sky" size="sm">
                                Public Status
                            </Badge>
                        )}
                    </div>
                    <div className="mt-1 flex flex-wrap items-center gap-2 font-mono text-xs text-zinc-500">
                        <span>{monitor.method}</span>
                        <Link href={monitor.url} external>
                            {monitor.url}
                        </Link>
                        <span>· expects HTTP {monitor.expected_status}</span>
                        <span>· every {monitor.interval_seconds}s</span>
                    </div>
                </div>

                <div className="flex flex-wrap items-center gap-2">
                    <Form action={`/monitors/${monitor.id}/checks`} method="post">
                        <Button type="submit" size="sm" variant="primary" icon={PlayIcon}>
                            Check Now
                        </Button>
                    </Form>
                    <Button href={`/monitors/${monitor.id}/edit`} size="sm" variant="outline" icon={PencilSquareIcon}>
                        Edit
                    </Button>
                    <Form action={`/monitors/${monitor.id}`} method="delete">
                        <Button type="submit" size="sm" variant="danger" icon={TrashIcon}>
                            Delete
                        </Button>
                    </Form>
                </div>
            </div>

            <div className="mt-6">
                <FlashBanner />
            </div>

            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <Card>
                    <Text size="sm" variant="subtle">
                        Uptime Ratio
                    </Text>
                    <div className="mt-2 text-2xl font-semibold tabular-nums">{uptimePct.toFixed(2)}%</div>
                </Card>
                <Card>
                    <Text size="sm" variant="subtle">
                        Average Latency
                    </Text>
                    <div className="mt-2 text-2xl font-semibold tabular-nums">{avgLatencyMs}ms</div>
                </Card>
                <Card>
                    <Text size="sm" variant="subtle">
                        Peak Latency
                    </Text>
                    <div className="mt-2 text-2xl font-semibold tabular-nums">{maxLatencyMs}ms</div>
                </Card>
                <Card>
                    <Text size="sm" variant="subtle">
                        Last Probe
                    </Text>
                    <div className="mt-2 text-2xl font-semibold tabular-nums">
                        {monitor.last_status_code ? `HTTP ${monitor.last_status_code}` : '—'}
                    </div>
                    <Text size="sm" variant="subtle">
                        {formatRelativeTime(monitor.last_checked_at)}
                    </Text>
                </Card>
            </div>

            <Card className="mt-6">
                <div className="mb-3 flex items-center justify-between">
                    <Heading>Heartbeat &amp; Response Time</Heading>
                    <Text size="sm" variant="subtle">
                        Latest {timeline.length} checks
                    </Text>
                </div>

                <HeartbeatBar checks={timeline} slots={40} heightClass="h-8" />

                {timeline.length > 0 && (
                    <>
                        <Separator variant="subtle" className="my-5" />
                        <Text size="sm" variant="subtle" className="mb-2">
                            Response Latency Sparkbars (max {chartMax}ms)
                        </Text>
                        <div className="flex h-24 items-end gap-1 pt-2">
                            {timeline.slice(-40).map((check) => {
                                const heightPct = Math.max(8, Math.round((check.response_ms / chartMax) * 100));
                                const barColor =
                                    check.status === 'down'
                                        ? 'bg-red-500'
                                        : check.status === 'degraded'
                                          ? 'bg-amber-400'
                                          : 'bg-sky-500';
                                return (
                                    <div
                                        key={check.id}
                                        style={{ height: `${heightPct}%` }}
                                        className={`flex-1 rounded-t-xs ${barColor}`}
                                        title={`${check.response_ms}ms · HTTP ${check.status_code ?? 'ERR'} · ${new Date(check.checked_at).toLocaleString()}`}
                                    />
                                );
                            })}
                        </div>
                    </>
                )}
            </Card>

            <div className="mt-6 grid gap-6 lg:grid-cols-3">
                <Card className="lg:col-span-2">
                    <Heading className="mb-4">Recent Check Logs</Heading>
                    {checks.length === 0 ? (
                        <Text variant="subtle">No probe records yet. Click &quot;Check Now&quot; to run one.</Text>
                    ) : (
                        <Table bleed>
                            <Table.Columns>
                                <Table.Column>Status</Table.Column>
                                <Table.Column>HTTP Code</Table.Column>
                                <Table.Column align="end">Latency</Table.Column>
                                <Table.Column>Message</Table.Column>
                                <Table.Column align="end">Checked</Table.Column>
                            </Table.Columns>
                            <Table.Rows>
                                {checks.map((check) => (
                                    <Table.Row key={check.id}>
                                        <Table.Cell>
                                            <StatusBadge status={check.status} />
                                        </Table.Cell>
                                        <Table.Cell className="font-mono text-xs">
                                            {check.status_code ?? 'ERR'}
                                        </Table.Cell>
                                        <Table.Cell align="end" className="tabular-nums">
                                            {check.response_ms}ms
                                        </Table.Cell>
                                        <Table.Cell className="max-w-xs truncate text-xs text-zinc-500">
                                            {check.error_message ?? 'OK'}
                                        </Table.Cell>
                                        <Table.Cell align="end" className="text-xs text-zinc-500">
                                            {formatRelativeTime(check.checked_at)}
                                        </Table.Cell>
                                    </Table.Row>
                                ))}
                            </Table.Rows>
                        </Table>
                    )}
                </Card>

                <Card>
                    <Heading className="mb-4">Incident History</Heading>
                    {incidents.length === 0 ? (
                        <Text variant="subtle">Zero incidents recorded for this monitor.</Text>
                    ) : (
                        <div className="flex flex-col gap-3">
                            {incidents.map((incident) => (
                                <div
                                    key={incident.id}
                                    className="rounded-lg border border-zinc-200/80 p-3 dark:border-zinc-800"
                                >
                                    <div className="flex items-center justify-between gap-2">
                                        <span className="text-sm font-medium">{incident.title}</span>
                                        <Badge color={incident.resolved_at ? 'emerald' : 'red'} size="sm" rounded>
                                            {incident.resolved_at ? 'Resolved' : 'Active'}
                                        </Badge>
                                    </div>
                                    {incident.cause && (
                                        <Text size="sm" variant="subtle" className="mt-1">
                                            {incident.cause}
                                        </Text>
                                    )}
                                    <div className="mt-2 text-xs text-zinc-500">
                                        Duration: {formatDuration(incident.duration_seconds)} ·{' '}
                                        {formatRelativeTime(incident.started_at)}
                                    </div>
                                </div>
                            ))}
                        </div>
                    )}
                </Card>
            </div>
        </AppLayout>
    );
}

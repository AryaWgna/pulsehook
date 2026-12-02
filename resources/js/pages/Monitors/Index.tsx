import { Badge, Button, Card, Heading, Link, Table, Text } from '@fluxui-dev/react';
import { GlobeAltIcon, PencilSquareIcon, PlayIcon, PlusIcon } from '@fluxui-dev/react/icons';
import { Form, Head } from '@inertiajs/react';
import { useState } from 'react';

import { FlashBanner } from '@/components/FlashBanner';
import { HeartbeatBar } from '@/components/HeartbeatBar';
import { StatusBadge } from '@/components/StatusBadge';
import AppLayout from '@/layouts/AppLayout';
import { formatRelativeTime, type MonitorStatus, type MonitorSummary } from '@/types/pulsehook';

interface Props {
    monitors: MonitorSummary[];
}

export default function MonitorsIndex({ monitors }: Props) {
    const [filter, setFilter] = useState<'all' | MonitorStatus>('all');

    const filtered = filter === 'all' ? monitors : monitors.filter((m) => m.monitor.status === filter);

    return (
        <AppLayout>
            <Head title="Uptime Monitors — PulseHook" />

            <div className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <Heading size="xl" level={1}>
                        Uptime Monitors
                    </Heading>
                    <Text className="mt-1">
                        Track HTTP availability, latency budgets, and incident lifecycles across your endpoints.
                    </Text>
                </div>

                <div className="flex items-center gap-2">
                    <Button href="/status" target="_blank" size="sm" variant="ghost" icon={GlobeAltIcon}>
                        Public Status
                    </Button>
                    <Button href="/monitors/create" size="sm" variant="primary" icon={PlusIcon}>
                        New Monitor
                    </Button>
                </div>
            </div>

            <div className="mt-6">
                <FlashBanner />
            </div>

            <div className="mb-4 flex flex-wrap items-center gap-2">
                {(['all', 'up', 'degraded', 'down', 'pending'] as const).map((status) => (
                    <Button
                        key={status}
                        type="button"
                        size="xs"
                        variant={filter === status ? 'primary' : 'outline'}
                        onClick={() => setFilter(status)}
                    >
                        {status === 'all' ? `All (${monitors.length})` : status.toUpperCase()}
                    </Button>
                ))}
            </div>

            {filtered.length === 0 ? (
                <Card className="flex flex-col items-center justify-center gap-3 py-14 text-center">
                    <Heading>No monitors found</Heading>
                    <Text variant="subtle">Create your first HTTP monitor to begin tracking uptime and latency.</Text>
                    <Button href="/monitors/create" size="sm" variant="primary" icon={PlusIcon}>
                        Create Monitor
                    </Button>
                </Card>
            ) : (
                <Card>
                    <Table bleed>
                        <Table.Columns>
                            <Table.Column>Service</Table.Column>
                            <Table.Column>Status</Table.Column>
                            <Table.Column>Heartbeat (30 checks)</Table.Column>
                            <Table.Column align="end">Uptime</Table.Column>
                            <Table.Column align="end">Latency</Table.Column>
                            <Table.Column align="end">Actions</Table.Column>
                        </Table.Columns>
                        <Table.Rows>
                            {filtered.map(({ monitor, uptime_pct, recent_checks }) => (
                                <Table.Row key={monitor.id}>
                                    <Table.Cell variant="strong">
                                        <div className="flex flex-col">
                                            <div className="flex items-center gap-2">
                                                <Link href={`/monitors/${monitor.id}`} className="hover:underline">
                                                    {monitor.name}
                                                </Link>
                                                {monitor.is_public && (
                                                    <Badge color="sky" size="sm">
                                                        Public
                                                    </Badge>
                                                )}
                                                {!monitor.is_active && (
                                                    <Badge color="zinc" size="sm">
                                                        Paused
                                                    </Badge>
                                                )}
                                            </div>
                                            <span className="mt-0.5 max-w-xs truncate font-mono text-xs font-normal text-zinc-500">
                                                {monitor.method} {monitor.url}
                                            </span>
                                        </div>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <div className="flex flex-col items-start gap-1">
                                            <StatusBadge status={monitor.status} />
                                            <span className="text-xs text-zinc-500">
                                                {formatRelativeTime(monitor.last_checked_at)}
                                            </span>
                                        </div>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <div className="w-40">
                                            <HeartbeatBar checks={recent_checks} slots={24} heightClass="h-5" />
                                        </div>
                                    </Table.Cell>
                                    <Table.Cell align="end" className="tabular-nums">
                                        {uptime_pct.toFixed(2)}%
                                    </Table.Cell>
                                    <Table.Cell align="end" className="tabular-nums">
                                        {monitor.last_response_ms != null ? `${monitor.last_response_ms}ms` : '—'}
                                    </Table.Cell>
                                    <Table.Cell align="end">
                                        <div className="flex items-center justify-end gap-1.5">
                                            <Form action={`/monitors/${monitor.id}/checks`} method="post">
                                                <Button type="submit" size="xs" variant="outline" icon={PlayIcon}>
                                                    Check
                                                </Button>
                                            </Form>
                                            <Button
                                                href={`/monitors/${monitor.id}/edit`}
                                                size="xs"
                                                variant="ghost"
                                                icon={PencilSquareIcon}
                                            >
                                                Edit
                                            </Button>
                                        </div>
                                    </Table.Cell>
                                </Table.Row>
                            ))}
                        </Table.Rows>
                    </Table>
                </Card>
            )}
        </AppLayout>
    );
}

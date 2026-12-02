import { Badge, Button, Card, Checkbox, Heading, Input, Select, Text } from '@fluxui-dev/react';
import { BellAlertIcon, PaperAirplaneIcon, PlusIcon, TrashIcon } from '@fluxui-dev/react/icons';
import { Form, Head } from '@inertiajs/react';

import { FlashBanner } from '@/components/FlashBanner';
import AppLayout from '@/layouts/AppLayout';
import { formatRelativeTime, type AlertChannel, type AlertProvider } from '@/types/pulsehook';

interface Props {
    channels: AlertChannel[];
}

const PROVIDER_COLORS: Record<AlertProvider, 'indigo' | 'emerald' | 'zinc'> = {
    discord: 'indigo',
    slack: 'emerald',
    webhook: 'zinc',
};

export default function AlertsIndex({ channels }: Props) {
    return (
        <AppLayout>
            <Head title="Alert Channels — PulseHook" />

            <div>
                <Heading size="xl" level={1}>
                    Alert Channels
                </Heading>
                <Text className="mt-1">
                    Receive real-time outage and recovery alerts via Discord embeds, Slack webhooks, or custom JSON
                    endpoints.
                </Text>
            </div>

            <div className="mt-6">
                <FlashBanner />
            </div>

            <div className="grid gap-6 lg:grid-cols-12">
                <Card className="lg:col-span-5">
                    <div className="mb-4 flex items-center gap-2">
                        <PlusIcon className="size-4 text-zinc-500" />
                        <Heading>Add Alert Channel</Heading>
                    </div>

                    <Form action="/alerts" method="post" resetOnSuccess className="flex flex-col gap-4">
                        <Input name="name" label="Channel name" placeholder="Engineering Discord" required />

                        <Select name="provider" label="Provider" defaultValue="discord">
                            <Select.Option value="discord">Discord Webhook</Select.Option>
                            <Select.Option value="slack">Slack Incoming Webhook</Select.Option>
                            <Select.Option value="webhook">Generic JSON Webhook</Select.Option>
                        </Select>

                        <Input
                            name="webhook_url"
                            type="url"
                            label="Webhook URL"
                            placeholder="https://discord.com/api/webhooks/..."
                            required
                        />

                        <div className="flex flex-col gap-2.5 pt-1">
                            <Checkbox name="is_active" label="Channel enabled" defaultChecked />
                            <Checkbox name="notify_on_down" label="Notify on downtime" defaultChecked />
                            <Checkbox name="notify_on_recovery" label="Notify on recovery" defaultChecked />
                        </div>

                        <Button type="submit" variant="primary" className="mt-2">
                            Save Alert Channel
                        </Button>
                    </Form>
                </Card>

                <div className="flex flex-col gap-4 lg:col-span-7">
                    {channels.length === 0 ? (
                        <Card className="flex flex-col items-center justify-center gap-2 py-14 text-center">
                            <BellAlertIcon className="size-8 text-zinc-400" />
                            <Heading>No alert channels configured</Heading>
                            <Text variant="subtle">
                                Add a Discord, Slack, or Generic Webhook URL on the left to start receiving outage
                                alerts.
                            </Text>
                        </Card>
                    ) : (
                        channels.map((channel) => (
                            <Card key={channel.id}>
                                <div className="flex flex-wrap items-start justify-between gap-3">
                                    <div className="min-w-0">
                                        <div className="flex flex-wrap items-center gap-2">
                                            <Heading>{channel.name}</Heading>
                                            <Badge color={PROVIDER_COLORS[channel.provider]} size="sm" rounded>
                                                {channel.provider.toUpperCase()}
                                            </Badge>
                                            <Badge color={channel.is_active ? 'emerald' : 'zinc'} size="sm" rounded>
                                                {channel.is_active ? 'Active' : 'Disabled'}
                                            </Badge>
                                        </div>
                                        <div className="mt-1 truncate font-mono text-xs text-zinc-500">
                                            {channel.webhook_url}
                                        </div>
                                    </div>

                                    <div className="flex items-center gap-2">
                                        <Form action={`/alerts/${channel.id}/tests`} method="post">
                                            <Button type="submit" size="xs" variant="outline" icon={PaperAirplaneIcon}>
                                                Send Test
                                            </Button>
                                        </Form>
                                        <Form action={`/alerts/${channel.id}`} method="delete">
                                            <Button type="submit" size="xs" variant="danger" icon={TrashIcon}>
                                                Delete
                                            </Button>
                                        </Form>
                                    </div>
                                </div>

                                <div className="mt-3 flex flex-wrap items-center gap-3 text-xs text-zinc-500">
                                    <span>Down alerts: {channel.notify_on_down ? 'On' : 'Off'}</span>
                                    <span>·</span>
                                    <span>Recovery alerts: {channel.notify_on_recovery ? 'On' : 'Off'}</span>
                                    <span>·</span>
                                    <span>Last sent: {formatRelativeTime(channel.last_sent_at)}</span>
                                </div>

                                {channel.last_error && (
                                    <div className="mt-2 rounded bg-red-50 px-2.5 py-1.5 font-mono text-xs text-red-700 dark:bg-red-950/50 dark:text-red-300">
                                        Last error: {channel.last_error}
                                    </div>
                                )}
                            </Card>
                        ))
                    )}
                </div>
            </div>
        </AppLayout>
    );
}

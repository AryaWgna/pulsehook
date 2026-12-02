import { Badge, Button, Card, Heading, Link, Text } from '@fluxui-dev/react';
import { BoltIcon, PlusIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';

import { CopyButton } from '@/components/CopyButton';
import { FlashBanner } from '@/components/FlashBanner';
import AppLayout from '@/layouts/AppLayout';
import { formatRelativeTime, type WebhookEndpoint } from '@/types/pulsehook';

interface Props {
    endpoints: WebhookEndpoint[];
    appUrl: string;
}

export default function WebhooksIndex({ endpoints, appUrl }: Props) {
    return (
        <AppLayout>
            <Head title="Webhook Catcher — PulseHook" />

            <div className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <Heading size="xl" level={1}>
                        Webhook Catcher &amp; Inspector
                    </Heading>
                    <Text className="mt-1">
                        Capture incoming HTTP webhooks, inspect headers &amp; payloads, validate HMAC-SHA256 signatures,
                        and replay deliveries to any target URL.
                    </Text>
                </div>

                <Button href="/webhooks/create" size="sm" variant="primary" icon={PlusIcon}>
                    New Webhook Endpoint
                </Button>
            </div>

            <div className="mt-6">
                <FlashBanner />
            </div>

            {endpoints.length === 0 ? (
                <Card className="flex flex-col items-center justify-center gap-3 py-14 text-center">
                    <BoltIcon className="size-8 text-zinc-400" />
                    <Heading>No webhook endpoints yet</Heading>
                    <Text variant="subtle">
                        Generate a unique /hooks/&#123;token&#125; catcher URL to start capturing and replaying
                        webhooks.
                    </Text>
                    <Button href="/webhooks/create" size="sm" variant="primary" icon={PlusIcon}>
                        Create Endpoint
                    </Button>
                </Card>
            ) : (
                <div className="grid gap-4 md:grid-cols-2">
                    {endpoints.map((ep) => {
                        const ingestUrl = `${appUrl}/hooks/${ep.token}`;

                        return (
                            <Card key={ep.id} className="flex flex-col justify-between gap-4">
                                <div>
                                    <div className="flex items-start justify-between gap-2">
                                        <div>
                                            <Link
                                                href={`/webhooks/${ep.id}`}
                                                className="text-base font-semibold hover:underline"
                                            >
                                                {ep.name}
                                            </Link>
                                            {ep.description && (
                                                <Text size="sm" variant="subtle" className="mt-1">
                                                    {ep.description}
                                                </Text>
                                            )}
                                        </div>

                                        <div className="flex items-center gap-1.5">
                                            <Badge color={ep.is_active ? 'emerald' : 'zinc'} size="sm" rounded>
                                                {ep.is_active ? 'Active' : 'Paused'}
                                            </Badge>
                                            {ep.secret && (
                                                <Badge color="amber" size="sm" rounded>
                                                    HMAC
                                                </Badge>
                                            )}
                                        </div>
                                    </div>

                                    <div className="mt-4 flex items-center justify-between gap-2 rounded-lg border border-zinc-200/80 bg-zinc-50 px-3 py-2 dark:border-zinc-800 dark:bg-zinc-900">
                                        <code className="truncate font-mono text-xs text-zinc-700 dark:text-zinc-300">
                                            {ingestUrl}
                                        </code>
                                        <CopyButton value={ingestUrl} />
                                    </div>
                                </div>

                                <div className="flex items-center justify-between border-t border-zinc-200/70 pt-3 text-xs text-zinc-500 dark:border-zinc-800">
                                    <div className="flex items-center gap-3">
                                        <span className="font-medium text-zinc-700 tabular-nums dark:text-zinc-300">
                                            {ep.request_count} captured
                                        </span>
                                        <span>Last: {formatRelativeTime(ep.last_received_at)}</span>
                                    </div>

                                    <Button href={`/webhooks/${ep.id}`} size="xs" variant="outline">
                                        Inspect →
                                    </Button>
                                </div>
                            </Card>
                        );
                    })}
                </div>
            )}
        </AppLayout>
    );
}

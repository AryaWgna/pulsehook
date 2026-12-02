import { Badge, Button, Card, Checkbox, Heading, Input, Separator, Text, Textarea } from '@fluxui-dev/react';
import { ArrowLeftIcon, ArrowPathIcon, BoltIcon, PaperAirplaneIcon, TrashIcon } from '@fluxui-dev/react/icons';
import { Form, Head, usePoll } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { CopyButton } from '@/components/CopyButton';
import { FlashBanner } from '@/components/FlashBanner';
import AppLayout from '@/layouts/AppLayout';
import { formatPrettyJson, formatRelativeTime, type WebhookEndpoint, type WebhookRequest } from '@/types/pulsehook';

interface Props {
    endpoint: WebhookEndpoint;
    ingestUrl: string;
    requests: WebhookRequest[];
}

export default function WebhooksShow({ endpoint, ingestUrl, requests }: Props) {
    usePoll(15_000);

    const [selectedId, setSelectedId] = useState<number | null>(requests[0]?.id ?? null);
    const [showSettings, setShowSettings] = useState(false);

    useEffect(() => {
        if (requests.length > 0 && !requests.some((r) => r.id === selectedId)) {
            setSelectedId(requests[0].id);
        }
    }, [requests, selectedId]);

    const selected = requests.find((r) => r.id === selectedId) ?? requests[0] ?? null;

    const curlSnippet = `curl -X POST "${ingestUrl}" \\\n  -H "Content-Type: application/json" \\\n  -d '{"event":"order.paid","amount":150000,"currency":"IDR"}'`;

    return (
        <AppLayout>
            <Head title={`${endpoint.name} — Webhook Inspector`} />

            <div className="mb-4">
                <Button href="/webhooks" size="xs" variant="ghost" icon={ArrowLeftIcon}>
                    All Webhook Endpoints
                </Button>
            </div>

            <div className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <div className="flex flex-wrap items-center gap-2.5">
                        <Heading size="xl" level={1}>
                            {endpoint.name}
                        </Heading>
                        <Badge color={endpoint.is_active ? 'emerald' : 'zinc'} size="sm" rounded>
                            {endpoint.is_active ? 'Listening' : 'Paused'}
                        </Badge>
                        {endpoint.secret && (
                            <Badge color="amber" size="sm" rounded>
                                HMAC-SHA256 Active
                            </Badge>
                        )}
                    </div>
                    {endpoint.description && <Text className="mt-1">{endpoint.description}</Text>}
                </div>

                <div className="flex flex-wrap items-center gap-2">
                    <Form action={`/webhooks/${endpoint.id}/samples`} method="post">
                        <Button type="submit" size="sm" variant="primary" icon={BoltIcon}>
                            Send Sample Webhook
                        </Button>
                    </Form>
                    <Button type="button" size="sm" variant="outline" onClick={() => setShowSettings((prev) => !prev)}>
                        {showSettings ? 'Hide Settings' : 'Settings'}
                    </Button>
                    <Form action={`/webhooks/${endpoint.id}`} method="delete">
                        <Button type="submit" size="sm" variant="danger" icon={TrashIcon}>
                            Delete
                        </Button>
                    </Form>
                </div>
            </div>

            <div className="mt-6">
                <FlashBanner />
            </div>

            <Card className="mb-6">
                <div className="flex flex-wrap items-center justify-between gap-2">
                    <Text size="sm" variant="subtle">
                        Public Catcher URL (stateless, accepts any HTTP verb, responds HTTP {endpoint.response_status})
                    </Text>
                    <div className="flex items-center gap-2">
                        <CopyButton value={ingestUrl} label="Copy URL" />
                        <CopyButton value={curlSnippet} label="Copy cURL" />
                    </div>
                </div>
                <div className="mt-2 overflow-x-auto rounded-lg bg-zinc-950 px-3.5 py-2.5 font-mono text-xs text-emerald-400">
                    {ingestUrl}
                </div>
            </Card>

            {showSettings && (
                <Card className="mb-6">
                    <Heading className="mb-4">Endpoint Settings</Heading>
                    <Form action={`/webhooks/${endpoint.id}`} method="put" className="grid gap-4 md:grid-cols-2">
                        <Input name="name" label="Endpoint name" defaultValue={endpoint.name} required />
                        <Input
                            name="target_url"
                            type="url"
                            label="Default Replay Target URL"
                            defaultValue={endpoint.target_url ?? ''}
                            placeholder="https://httpbin.org/post"
                        />
                        <Input
                            name="secret"
                            label="HMAC-SHA256 Secret"
                            defaultValue={endpoint.secret ?? ''}
                            placeholder="Optional shared secret"
                        />
                        <Input
                            name="response_status"
                            type="number"
                            label="HTTP Response Status"
                            defaultValue={String(endpoint.response_status)}
                            min={200}
                            max={599}
                            required
                        />
                        <div className="md:col-span-2">
                            <Textarea
                                name="description"
                                label="Description"
                                defaultValue={endpoint.description ?? ''}
                                rows={2}
                            />
                        </div>
                        <div className="flex items-center justify-between md:col-span-2">
                            <Checkbox
                                name="is_active"
                                label="Accept incoming webhook deliveries"
                                defaultChecked={endpoint.is_active}
                            />
                            <Button type="submit" size="sm" variant="primary">
                                Save Settings
                            </Button>
                        </div>
                    </Form>
                </Card>
            )}

            <div className="grid gap-6 lg:grid-cols-12">
                <Card className="lg:col-span-4">
                    <div className="mb-3 flex items-center justify-between">
                        <Heading>Captured ({requests.length})</Heading>
                        <Text size="sm" variant="subtle">
                            Live 15s poll
                        </Text>
                    </div>

                    {requests.length === 0 ? (
                        <div className="py-10 text-center">
                            <Text variant="subtle" className="text-sm">
                                Waiting for requests. Click &quot;Send Sample Webhook&quot; or send a cURL request to
                                the URL above.
                            </Text>
                        </div>
                    ) : (
                        <div className="flex max-h-[600px] flex-col gap-2 overflow-y-auto pr-1">
                            {requests.map((req) => {
                                const active = selected?.id === req.id;

                                return (
                                    <button
                                        key={req.id}
                                        type="button"
                                        onClick={() => setSelectedId(req.id)}
                                        className={`w-full rounded-lg border p-3 text-left transition-colors ${
                                            active
                                                ? 'border-zinc-900 bg-zinc-100/80 dark:border-zinc-300 dark:bg-zinc-800/80'
                                                : 'border-zinc-200/80 hover:bg-zinc-50 dark:border-zinc-800 dark:hover:bg-zinc-900'
                                        }`}
                                    >
                                        <div className="flex items-center justify-between gap-2">
                                            <div className="flex items-center gap-1.5">
                                                <Badge color="sky" size="sm">
                                                    {req.method}
                                                </Badge>
                                                <span className="font-mono text-xs text-zinc-500">#{req.id}</span>
                                            </div>
                                            <span className="text-xs text-zinc-500">
                                                {formatRelativeTime(req.received_at)}
                                            </span>
                                        </div>

                                        <div className="mt-2 flex flex-wrap items-center gap-1.5 text-xs text-zinc-500">
                                            <span>{req.body_size} B</span>
                                            {req.source_ip && <span>· {req.source_ip}</span>}
                                            {req.signature_valid === true && (
                                                <Badge color="emerald" size="sm">
                                                    HMAC Verified
                                                </Badge>
                                            )}
                                            {req.signature_valid === false && (
                                                <Badge color="red" size="sm">
                                                    Invalid Sig
                                                </Badge>
                                            )}
                                            {req.replay_status_code != null && (
                                                <Badge color="zinc" size="sm">
                                                    Replay {req.replay_status_code}
                                                </Badge>
                                            )}
                                        </div>
                                    </button>
                                );
                            })}
                        </div>
                    )}
                </Card>

                <Card className="lg:col-span-8">
                    {!selected ? (
                        <div className="flex flex-col items-center justify-center py-16 text-center">
                            <Text variant="subtle">
                                Select a captured request to inspect headers, body &amp; replay.
                            </Text>
                        </div>
                    ) : (
                        <div className="flex flex-col gap-5">
                            <div className="flex flex-wrap items-start justify-between gap-3">
                                <div>
                                    <div className="flex flex-wrap items-center gap-2">
                                        <Badge color="sky">{selected.method}</Badge>
                                        <code className="font-mono text-sm font-medium">{selected.path}</code>
                                        {selected.signature_valid === true && (
                                            <Badge color="emerald" size="sm" rounded>
                                                HMAC-SHA256 Valid
                                            </Badge>
                                        )}
                                        {selected.signature_valid === false && (
                                            <Badge color="red" size="sm" rounded>
                                                HMAC-SHA256 Invalid
                                            </Badge>
                                        )}
                                    </div>
                                    <div className="mt-1 text-xs text-zinc-500">
                                        Received {new Date(selected.received_at).toLocaleString()} · IP{' '}
                                        {selected.source_ip ?? 'unknown'} · {selected.body_size} bytes
                                    </div>
                                </div>

                                {selected.replayed_at && (
                                    <div className="text-right text-xs">
                                        <Badge
                                            color={selected.replay_error ? 'red' : 'emerald'}
                                            size="sm"
                                            icon={ArrowPathIcon}
                                        >
                                            {selected.replay_status_code
                                                ? `Last Replay: HTTP ${selected.replay_status_code} (${selected.replay_response_ms ?? 0}ms)`
                                                : `Replay Failed: ${selected.replay_error}`}
                                        </Badge>
                                        <div className="mt-1 text-zinc-500">
                                            {formatRelativeTime(selected.replayed_at)}
                                        </div>
                                    </div>
                                )}
                            </div>

                            <div className="rounded-lg border border-zinc-200/80 bg-zinc-50 p-3.5 dark:border-zinc-800 dark:bg-zinc-900">
                                <Text size="sm" className="mb-2 font-medium">
                                    Replay Captured Request
                                </Text>
                                <Form
                                    action={`/webhooks/${endpoint.id}/requests/${selected.id}/replays`}
                                    method="post"
                                    className="flex flex-wrap items-end gap-2"
                                >
                                    <div className="min-w-60 flex-1">
                                        <Input
                                            name="target_url"
                                            type="url"
                                            placeholder="https://httpbin.org/post"
                                            defaultValue={endpoint.target_url ?? ''}
                                        />
                                    </div>
                                    <Button type="submit" variant="primary" size="sm" icon={PaperAirplaneIcon}>
                                        Replay Now
                                    </Button>
                                </Form>
                            </div>

                            {selected.query_string && (
                                <div>
                                    <Heading className="mb-1.5 text-sm">Query String</Heading>
                                    <pre className="overflow-x-auto rounded-lg bg-zinc-100 p-3 font-mono text-xs dark:bg-zinc-900">
                                        ?{selected.query_string}
                                    </pre>
                                </div>
                            )}

                            <div>
                                <div className="mb-1.5 flex items-center justify-between">
                                    <Heading className="text-sm">Request Body</Heading>
                                    {selected.body && <CopyButton value={selected.body} label="Copy JSON" />}
                                </div>
                                <pre className="max-h-80 overflow-auto rounded-lg bg-zinc-950 p-4 font-mono text-xs leading-relaxed text-zinc-100">
                                    {selected.body ? formatPrettyJson(selected.body) : '(empty body)'}
                                </pre>
                            </div>

                            <Separator variant="subtle" />

                            <div>
                                <Heading className="mb-2 text-sm">Headers</Heading>
                                <div className="overflow-x-auto rounded-lg border border-zinc-200/80 dark:border-zinc-800">
                                    <table className="w-full text-left text-xs">
                                        <tbody className="divide-y divide-zinc-200/70 dark:divide-zinc-800">
                                            {Object.entries(selected.headers ?? {}).map(([k, v]) => (
                                                <tr key={k}>
                                                    <td className="px-3 py-2 font-mono font-medium text-zinc-700 dark:text-zinc-300">
                                                        {k}
                                                    </td>
                                                    <td className="break-all px-3 py-2 font-mono text-zinc-500">
                                                        {String(v)}
                                                    </td>
                                                </tr>
                                            ))}
                                        </tbody>
                                    </table>
                                </div>
                            </div>
                        </div>
                    )}
                </Card>
            </div>
        </AppLayout>
    );
}

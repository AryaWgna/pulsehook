import { Button, Card, Checkbox, Heading, Input, Text, Textarea } from '@fluxui-dev/react';
import { ArrowLeftIcon } from '@fluxui-dev/react/icons';
import { Form, Head } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';

export default function WebhooksCreate() {
    return (
        <AppLayout>
            <Head title="New Webhook Endpoint — PulseHook" />

            <div className="mb-6">
                <Button href="/webhooks" size="xs" variant="ghost" icon={ArrowLeftIcon}>
                    Back to Webhooks
                </Button>
                <Heading size="xl" level={1} className="mt-2">
                    Create Webhook Catcher
                </Heading>
                <Text className="mt-1">
                    Generates a stateless URL that accepts GET, POST, PUT, PATCH, and DELETE webhook payloads.
                </Text>
            </div>

            <Card className="max-w-2xl">
                <Form action="/webhooks" method="post" className="flex flex-col gap-5">
                    <Input
                        name="name"
                        label="Endpoint name"
                        placeholder="GitHub CI / Payment Callback"
                        required
                        autoFocus
                    />

                    <Textarea
                        name="description"
                        label="Description (optional)"
                        placeholder="What webhook events will be sent to this URL?"
                        rows={2}
                    />

                    <Input
                        name="target_url"
                        type="url"
                        label="Default Replay Target URL (optional)"
                        placeholder="https://httpbin.org/post"
                        description="Where captured requests will be forwarded when you click Replay."
                    />

                    <div className="grid gap-4 sm:grid-cols-2">
                        <Input
                            name="secret"
                            label="HMAC-SHA256 Signing Secret (optional)"
                            placeholder="whsec_..."
                            description="Automatically verifies X-Hub-Signature-256 or X-Webhook-Signature headers."
                        />

                        <Input
                            name="response_status"
                            type="number"
                            label="HTTP Response Status"
                            defaultValue="200"
                            min={200}
                            max={599}
                            required
                        />
                    </div>

                    <Checkbox
                        name="is_active"
                        label="Accept incoming requests"
                        description="Paused endpoints return HTTP 404 to callers."
                        defaultChecked
                    />

                    <div className="flex items-center justify-end gap-2 pt-2">
                        <Button href="/webhooks" variant="ghost">
                            Cancel
                        </Button>
                        <Button type="submit" variant="primary">
                            Create Endpoint
                        </Button>
                    </div>
                </Form>
            </Card>
        </AppLayout>
    );
}

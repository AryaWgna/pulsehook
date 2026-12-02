import { Button, Card, Checkbox, Heading, Input, Select, Text } from '@fluxui-dev/react';
import { ArrowLeftIcon } from '@fluxui-dev/react/icons';
import { Form, Head } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';

export default function MonitorsCreate() {
    return (
        <AppLayout>
            <Head title="New Monitor — PulseHook" />

            <div className="mb-6">
                <Button href="/monitors" size="xs" variant="ghost" icon={ArrowLeftIcon}>
                    Back to Monitors
                </Button>
                <Heading size="xl" level={1} className="mt-2">
                    Create Uptime Monitor
                </Heading>
                <Text className="mt-1">
                    Configure an HTTP/HTTPS probe to monitor availability, latency, and incidents.
                </Text>
            </div>

            <Card className="max-w-2xl">
                <Form action="/monitors" method="post" className="flex flex-col gap-5">
                    <Input name="name" label="Monitor name" placeholder="Production API Gateway" required autoFocus />

                    <Input name="url" type="url" label="Target URL" placeholder="https://arya-wiguna.my.id" required />

                    <div className="grid gap-4 sm:grid-cols-3">
                        <Select name="method" label="HTTP Method" defaultValue="GET">
                            <Select.Option value="GET">GET</Select.Option>
                            <Select.Option value="HEAD">HEAD</Select.Option>
                            <Select.Option value="POST">POST</Select.Option>
                        </Select>

                        <Input
                            name="expected_status"
                            type="number"
                            label="Expected Status"
                            defaultValue="200"
                            min={100}
                            max={599}
                            required
                        />

                        <Select name="interval_seconds" label="Check Interval" defaultValue="60">
                            <Select.Option value="30">Every 30 seconds</Select.Option>
                            <Select.Option value="60">Every 1 minute</Select.Option>
                            <Select.Option value="300">Every 5 minutes</Select.Option>
                            <Select.Option value="600">Every 10 minutes</Select.Option>
                            <Select.Option value="1800">Every 30 minutes</Select.Option>
                        </Select>
                    </div>

                    <Input
                        name="timeout_ms"
                        type="number"
                        label="Timeout (milliseconds)"
                        defaultValue="10000"
                        min={1000}
                        max={60000}
                        required
                    />

                    <div className="flex flex-col gap-3">
                        <Checkbox
                            name="is_active"
                            label="Active monitoring"
                            description="Automatically probe this endpoint on the configured schedule."
                            defaultChecked
                        />
                        <Checkbox
                            name="is_public"
                            label="Display on Public Status Page"
                            description="Show this service and its uptime history on /status."
                            defaultChecked
                        />
                    </div>

                    <div className="flex items-center justify-end gap-2 pt-2">
                        <Button href="/monitors" variant="ghost">
                            Cancel
                        </Button>
                        <Button type="submit" variant="primary">
                            Create Monitor
                        </Button>
                    </div>
                </Form>
            </Card>
        </AppLayout>
    );
}

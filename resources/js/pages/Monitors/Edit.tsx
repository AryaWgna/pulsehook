import { Button, Card, Checkbox, Heading, Input, Select, Text } from '@fluxui-dev/react';
import { ArrowLeftIcon } from '@fluxui-dev/react/icons';
import { Form, Head } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import type { Monitor } from '@/types/pulsehook';

interface Props {
    monitor: Monitor;
}

export default function MonitorsEdit({ monitor }: Props) {
    return (
        <AppLayout>
            <Head title={`Edit ${monitor.name} — PulseHook`} />

            <div className="mb-6">
                <Button href={`/monitors/${monitor.id}`} size="xs" variant="ghost" icon={ArrowLeftIcon}>
                    Back to Monitor
                </Button>
                <Heading size="xl" level={1} className="mt-2">
                    Edit Monitor
                </Heading>
                <Text className="mt-1">Update target URL, probe interval, and public status visibility.</Text>
            </div>

            <Card className="max-w-2xl">
                <Form action={`/monitors/${monitor.id}`} method="put" className="flex flex-col gap-5">
                    <Input name="name" label="Monitor name" defaultValue={monitor.name} required />

                    <Input name="url" type="url" label="Target URL" defaultValue={monitor.url} required />

                    <div className="grid gap-4 sm:grid-cols-3">
                        <Select name="method" label="HTTP Method" defaultValue={monitor.method}>
                            <Select.Option value="GET">GET</Select.Option>
                            <Select.Option value="HEAD">HEAD</Select.Option>
                            <Select.Option value="POST">POST</Select.Option>
                        </Select>

                        <Input
                            name="expected_status"
                            type="number"
                            label="Expected Status"
                            defaultValue={String(monitor.expected_status)}
                            min={100}
                            max={599}
                            required
                        />

                        <Select
                            name="interval_seconds"
                            label="Check Interval"
                            defaultValue={String(monitor.interval_seconds)}
                        >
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
                        defaultValue={String(monitor.timeout_ms)}
                        min={1000}
                        max={60000}
                        required
                    />

                    <div className="flex flex-col gap-3">
                        <Checkbox name="is_active" label="Active monitoring" defaultChecked={monitor.is_active} />
                        <Checkbox
                            name="is_public"
                            label="Display on Public Status Page"
                            defaultChecked={monitor.is_public}
                        />
                    </div>

                    <div className="flex items-center justify-end gap-2 pt-2">
                        <Button href={`/monitors/${monitor.id}`} variant="ghost">
                            Cancel
                        </Button>
                        <Button type="submit" variant="primary">
                            Save Changes
                        </Button>
                    </div>
                </Form>
            </Card>
        </AppLayout>
    );
}

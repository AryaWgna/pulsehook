import { Badge, Button, Card, Heading, Link, Separator, Text } from '@fluxui-dev/react';
import { ArrowUpRightIcon, BellAlertIcon, BoltIcon, GlobeAltIcon, ServerStackIcon } from '@fluxui-dev/react/icons';
import { Head, usePage } from '@inertiajs/react';

interface Props {
    laravelVersion: string;
    stats: {
        publicMonitors: number;
        operationalMonitors: number;
        capturedWebhooks: number;
    };
}

const features = [
    {
        icon: ServerStackIcon,
        title: 'HTTP Uptime Telemetry',
        description:
            'Probe HTTP/HTTPS endpoints with configurable intervals, expected status codes, latency tracking, and automatic incident lifecycles.',
    },
    {
        icon: BoltIcon,
        title: 'Webhook Catcher & Replay',
        description:
            'Spin up stateless /hooks/{token} catcher URLs, inspect headers & JSON payloads, verify HMAC-SHA256 signatures, and replay in one click.',
    },
    {
        icon: BellAlertIcon,
        title: 'Discord, Slack & Webhook Alerts',
        description:
            'Queued background notifications fired immediately on outage detection and recovery so you never miss a service blip.',
    },
    {
        icon: GlobeAltIcon,
        title: 'Public Status Page & JSON API',
        description:
            'Zero-auth status page with 30-bar heartbeat timelines, incident history, and a machine-readable /api/status feed.',
    },
];

export default function Welcome({ laravelVersion, stats }: Props) {
    const { auth } = usePage().props;

    return (
        <div className="flex min-h-dvh flex-col bg-zinc-50 text-zinc-900 dark:bg-zinc-950 dark:text-zinc-100">
            <Head title="PulseHook — Self-Hosted Uptime & Webhook Monitor" />

            <header className="mx-auto flex w-full max-w-6xl items-center justify-between px-6 py-5">
                <div className="flex items-center gap-2.5">
                    <span className="flex size-8 items-center justify-center rounded-lg bg-zinc-900 dark:bg-zinc-800">
                        <span className="size-2.5 rounded-full bg-emerald-400 shadow-[0_0_8px_#34d399]" />
                    </span>
                    <span className="font-semibold tracking-tight">PulseHook</span>
                    <Badge color="emerald" size="sm" rounded>
                        Laravel Rust v{laravelVersion}
                    </Badge>
                </div>

                <div className="flex items-center gap-2">
                    <Button href="/status" size="sm" variant="ghost" icon={GlobeAltIcon}>
                        Status Page
                    </Button>
                    {auth.user ? (
                        <Button href="/dashboard" size="sm" variant="primary">
                            Open Dashboard
                        </Button>
                    ) : (
                        <>
                            <Button href="/login" size="sm" variant="ghost">
                                Log in
                            </Button>
                            <Button href="/register" size="sm" variant="primary">
                                Get Started
                            </Button>
                        </>
                    )}
                </div>
            </header>

            <main className="mx-auto flex w-full max-w-6xl flex-1 flex-col justify-center px-6 py-12">
                <div className="max-w-3xl">
                    <div className="mb-5 flex flex-wrap items-center gap-2">
                        <Badge color="zinc" rounded>
                            Self-Hosted Single Binary
                        </Badge>
                        <Badge color="sky" rounded>
                            SQLite · Zero External DB
                        </Badge>
                        <Badge color="amber" rounded>
                            Inertia v3 + React 19 + Flux UI
                        </Badge>
                    </div>

                    <Heading size="xl" level={1} className="text-4xl tracking-tight sm:text-5xl">
                        Self-Hosted Uptime &amp; Webhook Monitor built with Laravel for Rust.
                    </Heading>

                    <Text className="mt-4 max-w-2xl text-base leading-relaxed text-zinc-600 dark:text-zinc-400">
                        Monitor HTTP services, track latency &amp; incidents, publish a live status page, and capture,
                        verify, and replay webhooks — compiled into a fast, memory-safe Rust binary with Laravel&apos;s
                        expressive conventions.
                    </Text>

                    <div className="mt-8 flex flex-wrap items-center gap-3">
                        <Button href={auth.user ? '/dashboard' : '/login'} variant="primary">
                            {auth.user ? 'Go to Dashboard' : 'Launch Control Plane'}
                        </Button>
                        <Button href="/status" variant="outline" icon={GlobeAltIcon}>
                            View Public Status Page
                        </Button>
                        <Button
                            href="https://arya-wiguna.my.id"
                            target="_blank"
                            variant="ghost"
                            iconTrailing={ArrowUpRightIcon}
                        >
                            Arya Wiguna Portfolio
                        </Button>
                    </div>
                </div>

                <div className="mt-10 grid gap-4 sm:grid-cols-3">
                    <Card>
                        <Text size="sm" variant="subtle">
                            Public Monitors Operational
                        </Text>
                        <div className="mt-2 flex items-baseline gap-2">
                            <span className="text-3xl font-semibold tabular-nums">
                                {stats.operationalMonitors}/{stats.publicMonitors}
                            </span>
                            <Badge color="emerald" size="sm" rounded>
                                Live
                            </Badge>
                        </div>
                    </Card>
                    <Card>
                        <Text size="sm" variant="subtle">
                            Captured Webhooks
                        </Text>
                        <div className="mt-2 flex items-baseline gap-2">
                            <span className="text-3xl font-semibold tabular-nums">{stats.capturedWebhooks}</span>
                            <Text size="sm" variant="subtle">
                                inspected &amp; replayable
                            </Text>
                        </div>
                    </Card>
                    <Card>
                        <Text size="sm" variant="subtle">
                            Demo Credentials (Seeded)
                        </Text>
                        <div className="mt-2 font-mono text-xs text-zinc-600 dark:text-zinc-300">
                            <div>demo@arya-wiguna.my.id</div>
                            <div className="text-zinc-400">password: password</div>
                        </div>
                    </Card>
                </div>

                <Separator variant="subtle" className="my-10" />

                <div className="grid gap-4 md:grid-cols-2">
                    {features.map((item) => (
                        <Card key={item.title} className="flex flex-col gap-2">
                            <div className="flex items-center gap-2.5">
                                <span className="flex size-8 items-center justify-center rounded-lg bg-zinc-100 text-zinc-800 dark:bg-zinc-800 dark:text-zinc-200">
                                    <item.icon className="size-4" />
                                </span>
                                <Heading>{item.title}</Heading>
                            </div>
                            <Text className="text-sm leading-relaxed">{item.description}</Text>
                        </Card>
                    ))}
                </div>
            </main>

            <footer className="mx-auto flex w-full max-w-6xl flex-wrap items-center justify-between gap-3 border-t border-zinc-200/80 px-6 py-6 text-sm text-zinc-500 dark:border-zinc-800">
                <span>
                    Built by{' '}
                    <Link href="https://arya-wiguna.my.id" external>
                        Arya Wiguna
                    </Link>{' '}
                    · Portfolio Showcase
                </span>
                <div className="flex items-center gap-4">
                    <Link href="/api/status" external>
                        JSON Status Feed
                    </Link>
                    <Link href="/up" external>
                        Health Check
                    </Link>
                </div>
            </footer>
        </div>
    );
}

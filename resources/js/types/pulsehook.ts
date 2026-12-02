export type MonitorStatus = 'pending' | 'up' | 'degraded' | 'down';
export type HttpMethod = 'GET' | 'HEAD' | 'POST';
export type AlertProvider = 'discord' | 'slack' | 'webhook';

export interface Monitor {
    id: number;
    user_id: number;
    name: string;
    slug: string;
    url: string;
    method: HttpMethod;
    expected_status: number;
    interval_seconds: number;
    timeout_ms: number;
    is_active: boolean;
    is_public: boolean;
    status: MonitorStatus;
    last_status_code: number | null;
    last_response_ms: number | null;
    last_error: string | null;
    last_checked_at: string | null;
    consecutive_failures: number;
    created_at: string;
    updated_at: string;
}

export interface MonitorCheck {
    id: number;
    monitor_id: number;
    status: MonitorStatus;
    status_code: number | null;
    response_ms: number;
    error_message: string | null;
    checked_at: string;
}

export interface MonitorSummary {
    monitor: Monitor;
    uptime_pct: number;
    recent_checks: MonitorCheck[];
}

export interface Incident {
    id: number;
    monitor_id: number;
    title: string;
    cause: string | null;
    status_code: number | null;
    started_at: string;
    resolved_at: string | null;
    duration_seconds: number | null;
    created_at: string;
    updated_at: string;
}

export interface WebhookEndpoint {
    id: number;
    user_id: number;
    name: string;
    token: string;
    description: string | null;
    target_url: string | null;
    secret: string | null;
    response_status: number;
    is_active: boolean;
    request_count: number;
    last_received_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface WebhookRequest {
    id: number;
    webhook_endpoint_id: number;
    method: string;
    path: string;
    query_string: string | null;
    headers: Record<string, string>;
    body: string | null;
    content_type: string | null;
    body_size: number;
    source_ip: string | null;
    signature_valid: boolean | null;
    replayed_at: string | null;
    replay_status_code: number | null;
    replay_response_ms: number | null;
    replay_error: string | null;
    received_at: string;
}

export interface AlertChannel {
    id: number;
    user_id: number;
    name: string;
    provider: AlertProvider;
    webhook_url: string;
    is_active: boolean;
    notify_on_down: boolean;
    notify_on_recovery: boolean;
    last_sent_at: string | null;
    last_error: string | null;
    created_at: string;
    updated_at: string;
}

export function formatRelativeTime(iso: string | null): string {
    if (!iso) return 'Never';
    const date = new Date(iso);
    const diffSec = Math.floor((Date.now() - date.getTime()) / 1000);
    if (Number.isNaN(diffSec)) return iso;
    if (diffSec < 10) return 'Just now';
    if (diffSec < 60) return `${diffSec}s ago`;
    const diffMin = Math.floor(diffSec / 60);
    if (diffMin < 60) return `${diffMin}m ago`;
    const diffHr = Math.floor(diffMin / 60);
    if (diffHr < 24) return `${diffHr}h ago`;
    const diffDay = Math.floor(diffHr / 24);
    return `${diffDay}d ago`;
}

export function formatDuration(seconds: number | null): string {
    if (seconds == null) return 'Ongoing';
    if (seconds < 60) return `${seconds}s`;
    const mins = Math.floor(seconds / 60);
    const rem = seconds % 60;
    if (mins < 60) return rem > 0 ? `${mins}m ${rem}s` : `${mins}m`;
    const hrs = Math.floor(mins / 60);
    return `${hrs}h ${mins % 60}m`;
}

export function formatPrettyJson(raw: string | null): string {
    if (!raw) return '';
    try {
        return JSON.stringify(JSON.parse(raw), null, 2);
    } catch {
        return raw;
    }
}

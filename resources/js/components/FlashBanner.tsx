import { Callout } from '@fluxui-dev/react';
import { usePage } from '@inertiajs/react';

export function FlashBanner() {
    const { status } = usePage().props;

    if (!status) {
        return null;
    }

    const isError = status.toLowerCase().includes('fail');

    return <Callout variant={isError ? 'danger' : 'success'} heading={status} className="mb-6" />;
}

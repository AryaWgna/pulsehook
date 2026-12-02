import { Button } from '@fluxui-dev/react';
import { ClipboardDocumentCheckIcon, ClipboardDocumentIcon } from '@fluxui-dev/react/icons';
import { useState } from 'react';

interface Props {
    value: string;
    label?: string;
    size?: 'xs' | 'sm' | 'base';
}

export function CopyButton({ value, label = 'Copy', size = 'xs' }: Props) {
    const [copied, setCopied] = useState(false);

    async function handleCopy() {
        try {
            await navigator.clipboard.writeText(value);
            setCopied(true);
            setTimeout(() => setCopied(false), 1800);
        } catch {
            setCopied(false);
        }
    }

    return (
        <Button
            type="button"
            size={size}
            variant="ghost"
            icon={copied ? ClipboardDocumentCheckIcon : ClipboardDocumentIcon}
            onClick={() => void handleCopy()}
        >
            {copied ? 'Copied' : label}
        </Button>
    );
}

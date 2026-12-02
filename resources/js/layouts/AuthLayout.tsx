import { Brand, Card, Heading, Text } from '@fluxui-dev/react';
import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    description: string;
    footer?: ReactNode;
    children: ReactNode;
}

export default function AuthLayout({ title, description, footer, children }: Props) {
    const { name } = usePage().props;

    return (
        <div className="flex min-h-dvh flex-col items-center justify-center gap-6 bg-zinc-50 p-6 dark:bg-zinc-900">
            <Brand
                href="/"
                name={name}
                logo={<span className="size-2.5 rounded-full bg-emerald-400 shadow-[0_0_8px_#34d399]" />}
                logoClassName="bg-zinc-900 text-white dark:bg-zinc-800"
            />

            <div className="w-full max-w-sm">
                <Card size="lg">
                    <div className="mb-6 text-center">
                        <Heading size="xl" level={1}>
                            {title}
                        </Heading>
                        <Text className="mt-2">{description}</Text>
                    </div>

                    {children}
                </Card>

                {footer && <Text className="mt-6 text-center">{footer}</Text>}
            </div>
        </div>
    );
}

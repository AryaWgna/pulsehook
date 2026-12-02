import { Dropdown, Header, Main, Profile, Sidebar, Spacer } from '@fluxui-dev/react';
import {
    ArrowRightStartOnRectangleIcon,
    ArrowUpRightIcon,
    Bars2Icon,
    BellAlertIcon,
    BoltIcon,
    GlobeAltIcon,
    HomeIcon,
    MoonIcon,
    ServerStackIcon,
    SunIcon,
} from '@fluxui-dev/react/icons';
import { usePage } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';

export default function AppLayout({ children }: { children: ReactNode }) {
    const { name, auth } = usePage().props;
    const user = auth.user!;
    const [dark, setDark] = useState(false);

    useEffect(() => {
        const stored = localStorage.getItem('pulsehook-theme');
        const prefersDark = stored === 'dark' || (!stored && window.matchMedia('(prefers-color-scheme: dark)').matches);
        document.documentElement.classList.toggle('dark', prefersDark);
        setDark(prefersDark);
    }, []);

    function toggleTheme() {
        const next = !dark;
        document.documentElement.classList.toggle('dark', next);
        localStorage.setItem('pulsehook-theme', next ? 'dark' : 'light');
        setDark(next);
    }

    return (
        <div className="min-h-dvh bg-zinc-50 dark:bg-zinc-950">
            <Sidebar sticky collapsible className="bg-zinc-50 dark:bg-zinc-950">
                <Sidebar.Header>
                    <Sidebar.Brand
                        href="/dashboard"
                        name={name}
                        logo={<span className="size-2.5 rounded-full bg-emerald-400 shadow-[0_0_8px_#34d399]" />}
                        logoClassName="bg-zinc-900 text-white dark:bg-zinc-800"
                    />
                    <Sidebar.Collapse className="in-data-flux-sidebar-on-desktop:not-in-data-flux-sidebar-collapsed-desktop:-mr-2" />
                </Sidebar.Header>

                <Sidebar.Nav>
                    <Sidebar.Item icon={HomeIcon} href="/dashboard">
                        Dashboard
                    </Sidebar.Item>
                    <Sidebar.Item icon={ServerStackIcon} href="/monitors">
                        Uptime Monitors
                    </Sidebar.Item>
                    <Sidebar.Item icon={BoltIcon} href="/webhooks">
                        Webhook Catcher
                    </Sidebar.Item>
                    <Sidebar.Item icon={BellAlertIcon} href="/alerts">
                        Alert Channels
                    </Sidebar.Item>
                </Sidebar.Nav>

                <Sidebar.Spacer />

                <Sidebar.Nav>
                    <Sidebar.Item icon={GlobeAltIcon} href="/status" target="_blank">
                        Public Status Page
                    </Sidebar.Item>
                    <Sidebar.Item icon={dark ? SunIcon : MoonIcon} onClick={toggleTheme}>
                        {dark ? 'Light Mode' : 'Dark Mode'}
                    </Sidebar.Item>
                    <Sidebar.Item icon={ArrowUpRightIcon} href="https://arya-wiguna.my.id" target="_blank">
                        arya-wiguna.my.id
                    </Sidebar.Item>
                </Sidebar.Nav>

                <Dropdown position="top" align="start" className="max-lg:hidden">
                    <Dropdown.Trigger>
                        <Sidebar.Profile name={user.name} />
                    </Dropdown.Trigger>
                    <UserMenu />
                </Dropdown>
            </Sidebar>

            <Header className="bg-white lg:hidden dark:bg-zinc-900">
                <Sidebar.Toggle className="lg:hidden" icon={Bars2Icon} inset="left" />
                <Spacer />
                <Dropdown position="top" align="end">
                    <Dropdown.Trigger>
                        <Profile name={user.name} />
                    </Dropdown.Trigger>
                    <UserMenu />
                </Dropdown>
            </Header>

            <Main inset className="lg:ms-0">
                {children}
            </Main>
        </div>
    );
}

function UserMenu() {
    return (
        <Dropdown.Menu>
            <Dropdown.Item href="/logout" method="post" icon={ArrowRightStartOnRectangleIcon}>
                Log out
            </Dropdown.Item>
        </Dropdown.Menu>
    );
}

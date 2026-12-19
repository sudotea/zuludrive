import IconChartBar from '~icons/ph/chart-bar';
import { IconCloud } from '$lib/icons/cloud';
import IconKey from '~icons/ph/key';
import IconPaintBrush from '~icons/ph/paint-brush';
import IconDatabase from '~icons/ph/database';
import IconOffice from '~icons/ph/file-doc';
import IconEnvelope from '~icons/ph/envelope-simple';
import IconAt from '~icons/ph/at';
import IconWrench from '~icons/ph/wrench';
import IconGear from '~icons/ph/gear';
import IconHardDrives from '~icons/ph/hard-drives';
import IconInfo from '~icons/ph/info';
import IconList from '~icons/ph/list-bullets';
import IconPulse from '~icons/ph/pulse';
import IconSliders from '~icons/ph/sliders-horizontal';
import IconUser from '~icons/ph/user';
import IconUsers from '~icons/ph/users';
import IconUsersThree from '~icons/ph/users-three';
import IconWave from '~icons/ph/wave-sine';
import type { IconComponent } from '$lib/files/menu';

export type AdminTabId =
	| 'overview'
	| 'performance'
	| 'audit'
	| 'mail'
	| 'users'
	| 'groups'
	| 'storage'
	| 'settings'
	| 'branding'
	| 'sign_in'
	| 'storage_backend'
	| 'email'
	| 'office'
	| 'maintenance'
	| 'about';

export type AdminTab = {
	id: AdminTabId;
	label: string;
	description: string;
	icon: IconComponent;
};

export type AdminNavGroup = {
	id: string;
	label: string;
	icon: IconComponent;
	tabIds: AdminTabId[];
};

export const ADMIN_TABS: AdminTab[] = [
	{ id: 'overview', label: 'Overview', icon: IconChartBar, description: 'How the server is doing' },
	{ id: 'performance', label: 'Performance', icon: IconPulse, description: 'Server load, response times and resource use' },
	{ id: 'audit', label: 'Audit log', icon: IconList, description: 'Sign-ins, sharing and admin changes' },
	{ id: 'mail', label: 'Mail log', icon: IconEnvelope, description: 'Emails the server has sent or tried to send' },
	{ id: 'users', label: 'Users', icon: IconUser, description: 'Accounts and roles' },
	{ id: 'groups', label: 'Groups', icon: IconUsersThree, description: 'All groups and their members' },
	{ id: 'storage', label: 'Storage', icon: IconDatabase, description: 'Default quotas, who uses how much space, and their quotas' },
	{ id: 'settings', label: 'Settings', icon: IconGear, description: 'Rules that apply to everyone on this server' },
	{ id: 'branding', label: 'Branding', icon: IconPaintBrush, description: 'Site name, logo, colors and the sign-in page' },
	{ id: 'sign_in', label: 'Sign-in', icon: IconKey, description: 'Sign-in providers and password sign-in' },
	{ id: 'storage_backend', label: 'Storage backend', icon: IconCloud, description: 'Where files are stored: this disk or an S3 bucket' },
	{ id: 'email', label: 'Email', icon: IconAt, description: 'Mail server used for password resets and warnings' },
	{ id: 'office', label: 'Office editing', icon: IconOffice, description: 'Collabora Online or ONLYOFFICE for editing Word, Excel and PowerPoint files' },
	{ id: 'maintenance', label: 'Maintenance', icon: IconWrench, description: 'Storage check, backups and background tasks' },
	{ id: 'about', label: 'About', icon: IconInfo, description: 'Version and how this server is set up' }
];

export const TOP_LEVEL_TAB_IDS: AdminTabId[] = ['overview'];

export const ADMIN_NAV_GROUPS: AdminNavGroup[] = [
	{ id: 'monitoring', label: 'Monitoring', icon: IconWave, tabIds: ['performance', 'audit', 'mail'] },
	{ id: 'people', label: 'People', icon: IconUsers, tabIds: ['users', 'groups'] },
	{ id: 'content', label: 'Content', icon: IconHardDrives, tabIds: ['storage'] },
	{ id: 'configuration', label: 'Configuration', icon: IconSliders, tabIds: ['settings', 'branding', 'sign_in', 'storage_backend', 'email', 'office', 'maintenance', 'about'] }
];

export function adminTab(tabId: AdminTabId): AdminTab {
	return ADMIN_TABS.find((tab) => tab.id === tabId) ?? ADMIN_TABS[0];
}

export function adminTabFromUrl(url: URL): AdminTab {
	const requested = url.searchParams.get('tab');
	return ADMIN_TABS.find((tab) => tab.id === requested) ?? ADMIN_TABS[0];
}

export function adminTabHref(tabId: AdminTabId): string {
	return tabId === 'overview' ? '/admin' : `/admin?tab=${tabId}`;
}

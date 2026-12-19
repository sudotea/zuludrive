<script lang="ts">
	import { page } from '$app/state';
	import { adminTabFromUrl } from './admin-tabs';
	import AboutTab from './AboutTab.svelte';
	import AuditTab from './AuditTab.svelte';
	import BrandingTab from './branding/BrandingTab.svelte';
	import SignInTab from './sign-in/SignInTab.svelte';
	import StorageBackendTab from './StorageBackendTab.svelte';
	import EmailTab from './EmailTab.svelte';
	import OfficeTab from './OfficeTab.svelte';
	import MaintenanceTab from './MaintenanceTab.svelte';
	import MailLogTab from './MailLogTab.svelte';
	import PerformanceTab from './PerformanceTab.svelte';
	import GroupsTab from './GroupsTab.svelte';
	import OverviewTab from './OverviewTab.svelte';
	import SettingsTab from './SettingsTab.svelte';
	import StorageTab from './StorageTab.svelte';
	import UsersTab from './UsersTab.svelte';

	const activeTab = $derived(adminTabFromUrl(page.url));
</script>

<div class="mx-auto w-full max-w-5xl">
	{#if activeTab.id === 'overview'}
		<OverviewTab />
	{:else if activeTab.id === 'performance'}
		<PerformanceTab />
	{:else if activeTab.id === 'users'}
		<UsersTab />
	{:else if activeTab.id === 'groups'}
		<GroupsTab />
	{:else if activeTab.id === 'storage'}
		<StorageTab />
	{:else if activeTab.id === 'settings'}
		<SettingsTab />
	{:else if activeTab.id === 'branding'}
		<BrandingTab />
	{:else if activeTab.id === 'sign_in'}
		<SignInTab />
	{:else if activeTab.id === 'storage_backend'}
		<StorageBackendTab />
	{:else if activeTab.id === 'audit'}
		<AuditTab />
	{:else if activeTab.id === 'email'}
		<EmailTab />
	{:else if activeTab.id === 'office'}
		<OfficeTab />
	{:else if activeTab.id === 'maintenance'}
		<MaintenanceTab />
	{:else if activeTab.id === 'mail'}
		<MailLogTab />
	{:else}
		<AboutTab />
	{/if}
</div>

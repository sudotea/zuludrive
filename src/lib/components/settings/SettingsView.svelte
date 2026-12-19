<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import IconChartPie from '~icons/ph/chart-pie-slice';
	import IconFiles from '~icons/ph/files';
	import IconGear from '~icons/ph/gear';
	import IconGlobe from '~icons/ph/globe-simple';
	import IconLink from '~icons/ph/link-simple';
	import IconLock from '~icons/ph/lock-simple';
	import IconPalette from '~icons/ph/palette';
	import IconUser from '~icons/ph/user';
	import SectionedPage from '$lib/components/ui/SectionedPage.svelte';
	import AppearanceSection from './AppearanceSection.svelte';
	import FilesSection from './FilesSection.svelte';
	import LinksSection from './LinksSection.svelte';
	import ProfileSection from './ProfileSection.svelte';
	import RegionSection from './RegionSection.svelte';
	import SecuritySection from './SecuritySection.svelte';
	import StorageSection from './StorageSection.svelte';

	type SectionId = 'profile' | 'security' | 'appearance' | 'region' | 'files' | 'storage' | 'links';

	const sections = [
		{ id: 'profile', label: 'Profile', icon: IconUser, description: 'Your name, photo and contact details' },
		{ id: 'security', label: 'Security', icon: IconLock, description: 'Password and signed-in devices' },
		{ id: 'appearance', label: 'Appearance', icon: IconPalette, description: 'Theme, accent color and density' },
		{ id: 'region', label: 'Region', icon: IconGlobe, description: 'Language, date and time format, time zone' },
		{ id: 'files', label: 'Files', icon: IconFiles, description: 'How files are shown and handled' },
		{ id: 'storage', label: 'Storage', icon: IconChartPie, description: 'What uses your space' },
		{ id: 'links', label: 'Links', icon: IconLink, description: 'Share links you have created' }
	] satisfies { id: SectionId; label: string; icon: typeof IconUser; description: string }[];

	const activeSection = $derived.by<SectionId>(() => {
		const requested = page.url.searchParams.get('section');
		return sections.some((section) => section.id === requested) ? (requested as SectionId) : 'profile';
	});

	function selectSection(section: SectionId) {
		goto(`?section=${section}`, { replaceState: true, noScroll: true, keepFocus: true });
	}
	import PageHead from '$lib/components/PageHead.svelte';
</script>

<PageHead
	title="{sections.find((section) => section.id === activeSection)?.label ?? 'Profile'} settings"
	description="Your account, security and preferences"
/>

<SectionedPage title="Settings" icon={IconGear} {sections} activeId={activeSection} onselect={selectSection}>
	{#if activeSection === 'profile'}
		<ProfileSection />
	{:else if activeSection === 'security'}
		<SecuritySection />
	{:else if activeSection === 'appearance'}
		<AppearanceSection />
	{:else if activeSection === 'region'}
		<RegionSection />
	{:else if activeSection === 'files'}
		<FilesSection />
	{:else if activeSection === 'storage'}
		<StorageSection />
	{:else}
		<LinksSection />
	{/if}
</SectionedPage>

<script lang="ts">
	import IconCheck from '~icons/ph/check-bold';
	import IconDesktop from '~icons/ph/desktop';
	import IconMoon from '~icons/ph/moon';
	import IconSun from '~icons/ph/sun';
	import type { AccentChoice, DensityChoice, ThemeChoice } from '$lib/api/me';
	import type { IconComponent } from '$lib/files/menu';
	import { preferences } from '$lib/stores/preferences.svelte';
	import { site } from '$lib/stores/site.svelte';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';

	const themes: { value: ThemeChoice; label: string; icon: IconComponent }[] = [
		{ value: 'light', label: 'Light', icon: IconSun },
		{ value: 'dark', label: 'Dark', icon: IconMoon },
		{ value: 'system', label: 'System', icon: IconDesktop }
	];

	const ACCENT_SWATCHES: Record<string, string> = {
		indigo: '#4f46e5',
		blue: '#2563eb',
		violet: '#7c3aed',
		teal: '#0d9488',
		green: '#16a34a',
		orange: '#ea580c',
		rose: '#e11d48',
		slate: '#334155'
	};

	const accents = $derived<{ value: AccentChoice; label: string; swatch: string }[]>([
		{ value: 'site', label: `Site color (${site.brandColor})`, swatch: ACCENT_SWATCHES[site.brandColor] ?? ACCENT_SWATCHES.indigo },
		{ value: 'indigo', label: 'Indigo', swatch: '#4f46e5' },
		{ value: 'blue', label: 'Blue', swatch: '#2563eb' },
		{ value: 'violet', label: 'Violet', swatch: '#7c3aed' },
		{ value: 'teal', label: 'Teal', swatch: '#0d9488' },
		{ value: 'green', label: 'Green', swatch: '#16a34a' },
		{ value: 'orange', label: 'Orange', swatch: '#ea580c' },
		{ value: 'rose', label: 'Rose', swatch: '#e11d48' },
		{ value: 'slate', label: 'Slate', swatch: '#334155' }
	]);

	const densities: { value: DensityChoice; label: string }[] = [
		{ value: 'compact', label: 'Compact' },
		{ value: 'comfortable', label: 'Comfortable' }
	];

	const segmentClass = (isActive: boolean) =>
		`flex items-center gap-1.5 rounded-sm px-2.5 py-1 text-[13px] ${isActive ? 'bg-surface font-medium text-ink shadow-[0_1px_2px_rgb(0_0_0/0.08)]' : 'text-ink-muted hover:text-ink'}`;
</script>

<SettingsGroup title="Look and feel">
	<SettingsRow label="Theme" hint="System follows your device setting">
		<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Theme">
			{#each themes as theme (theme.value)}
				{@const isActive = preferences.current.theme === theme.value}
				<button
					type="button"
					role="radio"
					aria-checked={isActive}
					class={segmentClass(isActive)}
					onclick={() => preferences.update({ theme: theme.value })}
				>
					<theme.icon class="size-4" />
					{theme.label}
				</button>
			{/each}
		</div>
	</SettingsRow>

	<SettingsRow
		label="Accent color"
		hint={site.brandColorForEveryone ? 'Set by your admin for everyone on this server' : 'Used for buttons, selection and highlights'}
	>
		<div
			class="flex flex-wrap gap-1.5 {site.brandColorForEveryone ? 'pointer-events-none opacity-40' : ''}"
			role="radiogroup"
			aria-label="Accent color"
			aria-disabled={site.brandColorForEveryone}
		>
			{#each accents as accent (accent.value)}
				{@const isActive = preferences.current.accent === accent.value}
				<button
					type="button"
					role="radio"
					aria-checked={isActive}
					aria-label={accent.label}
					title={accent.label}
					class="flex size-6 items-center justify-center rounded-md text-white ring-offset-2 ring-offset-surface {isActive
						? 'ring-2 ring-ink'
						: 'hover:opacity-80'}"
					style="background-color: {accent.swatch}"
					onclick={() => preferences.update({ accent: accent.value })}
				>
					{#if isActive}
						<IconCheck class="size-3.5" />
					{/if}
				</button>
			{/each}
		</div>
	</SettingsRow>

	<SettingsRow label="Density" hint="Comfortable uses larger text">
		<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Density">
			{#each densities as density (density.value)}
				{@const isActive = preferences.current.density === density.value}
				<button
					type="button"
					role="radio"
					aria-checked={isActive}
					class={segmentClass(isActive)}
					onclick={() => preferences.update({ density: density.value })}
				>
					{density.label}
				</button>
			{/each}
		</div>
	</SettingsRow>
</SettingsGroup>

<script lang="ts">
	import type { DateFormatChoice, LocaleChoice, TimeFormatChoice, TimeZoneSourceChoice } from '$lib/api/me';
	import { formatDateTime } from '$lib/format';
	import { preferences } from '$lib/stores/preferences.svelte';
	import { region } from '$lib/stores/region.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';

	const locales: { value: LocaleChoice; label: string }[] = [
		{ value: 'auto', label: 'Same as browser' },
		{ value: 'en-US', label: 'English (United States)' },
		{ value: 'en-GB', label: 'English (United Kingdom)' },
		{ value: 'de-DE', label: 'Deutsch' },
		{ value: 'fr-FR', label: 'Francais' },
		{ value: 'es-ES', label: 'Espanol' },
		{ value: 'it-IT', label: 'Italiano' },
		{ value: 'nl-NL', label: 'Nederlands' },
		{ value: 'pt-BR', label: 'Portugues (Brasil)' },
		{ value: 'sv-SE', label: 'Svenska' },
		{ value: 'pl-PL', label: 'Polski' },
		{ value: 'ja-JP', label: 'Japanese' },
		{ value: 'zh-CN', label: 'Chinese (Simplified)' }
	];

	const dateFormats: { value: DateFormatChoice; label: string }[] = [
		{ value: 'medium', label: 'Written' },
		{ value: 'numeric', label: 'Numbers' },
		{ value: 'iso', label: 'ISO' }
	];

	const timeFormats: { value: TimeFormatChoice; label: string }[] = [
		{ value: 'auto', label: 'Auto' },
		{ value: 'twelve_hour', label: '12-hour' },
		{ value: 'twenty_four_hour', label: '24-hour' }
	];

	const timeZoneSources: { value: TimeZoneSourceChoice; label: string }[] = [
		{ value: 'instance', label: 'Server' },
		{ value: 'device', label: 'This device' }
	];

	const deviceTimeZone = Intl.DateTimeFormat().resolvedOptions().timeZone;

	const timeZoneHint = $derived(
		region.instanceTimeZone
			? `Server uses ${region.instanceTimeZone}, this device uses ${deviceTimeZone}`
			: `The server has no time zone set, so ${deviceTimeZone} is used`
	);

	const exampleTimestamp = Math.floor(Date.now() / 1000);

	const segmentClass = (isActive: boolean) =>
		`flex items-center gap-1.5 rounded-sm px-2.5 py-1 text-[13px] ${isActive ? 'bg-surface font-medium text-ink shadow-[0_1px_2px_rgb(0_0_0/0.08)]' : 'text-ink-muted hover:text-ink'}`;
</script>

<SettingsGroup title="Region" description="Changes how dates and times are written. Menus and labels stay in English.">
	<SettingsRow label="Language" hint="Used for month names and number style">
		<select
			value={preferences.current.locale}
			class="{INPUT_CLASS} w-auto"
			aria-label="Language"
			onchange={(event) => preferences.update({ locale: event.currentTarget.value as LocaleChoice })}
		>
			{#each locales as locale (locale.value)}
				<option value={locale.value}>{locale.label}</option>
			{/each}
		</select>
	</SettingsRow>

	<SettingsRow label="Date format">
		<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Date format">
			{#each dateFormats as format (format.value)}
				{@const isActive = preferences.current.date_format === format.value}
				<button
					type="button"
					role="radio"
					aria-checked={isActive}
					class={segmentClass(isActive)}
					onclick={() => preferences.update({ date_format: format.value })}
				>
					{format.label}
				</button>
			{/each}
		</div>
	</SettingsRow>

	<SettingsRow label="Time format" hint="Auto follows the language">
		<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Time format">
			{#each timeFormats as format (format.value)}
				{@const isActive = preferences.current.time_format === format.value}
				<button
					type="button"
					role="radio"
					aria-checked={isActive}
					class={segmentClass(isActive)}
					onclick={() => preferences.update({ time_format: format.value })}
				>
					{format.label}
				</button>
			{/each}
		</div>
	</SettingsRow>

	<SettingsRow label="Time zone" hint={timeZoneHint}>
		<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Time zone">
			{#each timeZoneSources as source (source.value)}
				{@const isActive = (region.instanceTimeZone ? preferences.current.time_zone_source : 'device') === source.value}
				<button
					type="button"
					role="radio"
					aria-checked={isActive}
					disabled={source.value === 'instance' && !region.instanceTimeZone}
					class="{segmentClass(isActive)} disabled:cursor-not-allowed disabled:opacity-40"
					onclick={() => preferences.update({ time_zone_source: source.value })}
				>
					{source.label}
				</button>
			{/each}
		</div>
	</SettingsRow>

	<SettingsRow label="Preview">
		<span class="font-mono text-[12px] text-ink-muted">{formatDateTime(exampleTimestamp)}</span>
	</SettingsRow>
</SettingsGroup>

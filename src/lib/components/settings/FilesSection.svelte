<script lang="ts">
	import IconLayoutGrid from '~icons/ph/squares-four';
	import IconList from '~icons/ph/list-bullets';
	import type { DefaultViewChoice, SortDirectionChoice, SortFieldChoice } from '$lib/api/me';
	import type { IconComponent } from '$lib/files/menu';
	import { SORT_DIRECTION_OPTIONS, SORT_FIELD_OPTIONS } from '$lib/files/sort-options';
	import { layout } from '$lib/stores/layout.svelte';
	import { preferences } from '$lib/stores/preferences.svelte';
	import { defaultDirectionFor, sorting } from '$lib/stores/sorting.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';
	import Switch from '$lib/components/ui/Switch.svelte';
	import TagsPanel from './TagsPanel.svelte';

	const views: { value: DefaultViewChoice; label: string; icon: IconComponent }[] = [
		{ value: 'grid', label: 'Grid', icon: IconLayoutGrid },
		{ value: 'list', label: 'List', icon: IconList }
	];

	function chooseView(view: DefaultViewChoice) {
		preferences.update({ default_view: view });
		layout.setViewMode(view);
	}

	function chooseSort(field: SortFieldChoice, direction: SortDirectionChoice) {
		preferences.update({ default_sort: field, default_sort_direction: direction });
		sorting.setSort(field, direction);
	}

	function handleFieldChange(event: Event) {
		const field = (event.currentTarget as HTMLSelectElement).value as SortFieldChoice;
		chooseSort(field, defaultDirectionFor(field));
	}

	const segmentClass = (isActive: boolean) =>
		`flex items-center gap-1.5 rounded-sm px-2.5 py-1 text-[13px] ${isActive ? 'bg-surface font-medium text-ink shadow-[0_1px_2px_rgb(0_0_0/0.08)]' : 'text-ink-muted hover:text-ink'}`;
</script>

<SettingsGroup title="Browsing">
	<SettingsRow label="Default view" hint="How folders open on a new device">
		<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Default view">
			{#each views as view (view.value)}
				{@const isActive = preferences.current.default_view === view.value}
				<button
					type="button"
					role="radio"
					aria-checked={isActive}
					class={segmentClass(isActive)}
					onclick={() => chooseView(view.value)}
				>
					<view.icon class="size-4" />
					{view.label}
				</button>
			{/each}
		</div>
	</SettingsRow>

	<SettingsRow label="Default sort" hint="Folders always come first">
		<div class="flex items-center gap-2">
			<select
				value={preferences.current.default_sort}
				class="{INPUT_CLASS} w-auto"
				aria-label="Sort by"
				onchange={handleFieldChange}
			>
				{#each SORT_FIELD_OPTIONS as option (option.value)}
					<option value={option.value}>{option.label}</option>
				{/each}
			</select>
			<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Sort direction">
				{#each SORT_DIRECTION_OPTIONS as option (option.value)}
					{@const isActive = preferences.current.default_sort_direction === option.value}
					<button
						type="button"
						role="radio"
						aria-checked={isActive}
						aria-label={option.label}
						title={option.label}
						class={segmentClass(isActive)}
						onclick={() => chooseSort(preferences.current.default_sort, option.value)}
					>
						<option.icon class="size-4" />
					</button>
				{/each}
			</div>
		</div>
	</SettingsRow>

	<SettingsRow label="Show hidden files" hint="Files and folders whose names start with a dot">
		<Switch
			checked={preferences.current.show_hidden_files}
			label="Show hidden files"
			onchange={() => preferences.update({ show_hidden_files: !preferences.current.show_hidden_files })}
		/>
	</SettingsRow>
</SettingsGroup>

<SettingsGroup title="Safety">
	<SettingsRow label="Ask before moving to trash" hint="Items in the trash can always be restored">
		<Switch
			checked={preferences.current.confirm_before_trash}
			label="Ask before moving to trash"
			onchange={() => preferences.update({ confirm_before_trash: !preferences.current.confirm_before_trash })}
		/>
	</SettingsRow>
</SettingsGroup>

<SettingsGroup title="My Drive">
	<SettingsRow label="Show recent files" hint="A row of files you opened or changed lately, at the top of My Drive in grid view">
		<Switch
			checked={preferences.current.show_recent_files}
			label="Show recent files in My Drive"
			onchange={() => preferences.update({ show_recent_files: !preferences.current.show_recent_files })}
		/>
	</SettingsRow>
</SettingsGroup>

<SettingsGroup title="Email notifications" description="You always see notifications under the bell. Emails need the server to have email set up.">
	<SettingsRow label="When something is shared with me" hint="Also when someone adds you to a group">
		<Switch
			checked={preferences.current.email_when_shared}
			label="Email when something is shared with me"
			onchange={() => preferences.update({ email_when_shared: !preferences.current.email_when_shared })}
		/>
	</SettingsRow>
	<SettingsRow label="When someone uploads through my share link">
		<Switch
			checked={preferences.current.email_on_link_upload}
			label="Email when someone uploads through my share link"
			onchange={() => preferences.update({ email_on_link_upload: !preferences.current.email_on_link_upload })}
		/>
	</SettingsRow>
</SettingsGroup>

<TagsPanel />

<script lang="ts">
	import { goto } from '$app/navigation';
	import { SEARCH_FILTERS, SORT_OPTIONS } from '$lib/files/search-filters';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import DateFilterField from './DateFilterField.svelte';

	type Props = {
		open: boolean;
		current: URLSearchParams;
		onclose: () => void;
	};

	let { open, current, onclose }: Props = $props();

	const FLAG_OPTIONS = SEARCH_FILTERS.find((filter) => filter.key === 'is')?.options ?? [];
	const TYPE_OPTIONS = SEARCH_FILTERS.find((filter) => filter.key === 'type')?.options ?? [];
	const datePresets = (key: string) => SEARCH_FILTERS.find((filter) => filter.key === key)?.options ?? [];

	let words = $state('');
	let exactPhrase = $state('');
	let excludedWords = $state('');
	let fileType = $state('');
	let extensions = $state('');
	let owner = $state('me');
	let folder = $state('');
	let tags = $state('');
	let modified = $state('');
	let created = $state('');
	let opened = $state('');
	let minimumMegabytes = $state('');
	let maximumMegabytes = $state('');
	let flags = $state<string[]>([]);
	let sort = $state('relevance');
	let order = $state('');

	const SIZE_RANGE_PATTERN = /^(?:(\d+(?:\.\d+)?)mb)?\.\.(?:(\d+(?:\.\d+)?)mb)?$/;

	function sizeRange(value: string): [string, string] {
		const match = value.match(SIZE_RANGE_PATTERN);
		return match ? [match[1] ?? '', match[2] ?? ''] : ['', ''];
	}

	function sizeValue(): string {
		if (!minimumMegabytes && !maximumMegabytes) return '';
		const minimum = minimumMegabytes ? `${minimumMegabytes}mb` : '';
		const maximum = maximumMegabytes ? `${maximumMegabytes}mb` : '';
		return `${minimum}..${maximum}`;
	}

	$effect.pre(() => {
		if (!open) return;
		words = current.get('q') ?? '';
		exactPhrase = '';
		excludedWords = '';
		fileType = current.get('type') ?? '';
		extensions = current.get('ext') ?? '';
		owner = current.get('owner') ?? 'me';
		folder = current.get('in') ?? '';
		tags = current.get('tag') ?? '';
		modified = current.get('modified') ?? '';
		created = current.get('created') ?? '';
		opened = current.get('opened') ?? '';
		[minimumMegabytes, maximumMegabytes] = sizeRange(current.get('size') ?? '');
		flags = (current.get('is') ?? '').split(',').filter(Boolean);
		sort = current.get('sort') ?? 'relevance';
		order = current.get('order') ?? '';
	});

	function searchText(): string {
		const parts = [words.trim()];
		if (exactPhrase.trim()) parts.push(`"${exactPhrase.trim().replaceAll('"', '')}"`);
		for (const word of excludedWords.split(/\s+/).filter(Boolean)) {
			parts.push(`-${word}`);
		}
		return parts.filter(Boolean).join(' ');
	}

	function buildParams(): URLSearchParams {
		const params = new URLSearchParams();
		const entries: [string, string][] = [
			['q', searchText()],
			['type', fileType],
			['ext', extensions.trim()],
			['owner', owner === 'me' ? '' : owner],
			['in', folder.trim()],
			['tag', tags.trim()],
			['modified', modified],
			['created', created],
			['opened', opened],
			['size', sizeValue()],
			['is', flags.join(',')],
			['sort', sort === 'relevance' ? '' : sort],
			['order', sort === 'relevance' ? '' : order]
		];
		for (const [key, value] of entries) {
			if (value) params.set(key, value);
		}
		return params;
	}

	function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		onclose();
		goto(`/search?${buildParams()}`);
	}

	function toggleFlag(value: string) {
		flags = flags.includes(value) ? flags.filter((flag) => flag !== value) : [...flags, value];
	}
</script>

<Dialog {open} title="Advanced search" size="lg" {onclose}>
	<form id="advanced-search-form" class="grid grid-cols-1 gap-3 sm:grid-cols-2" onsubmit={handleSubmit}>
		<FormField label="Has the words">
			<input bind:value={words} class={INPUT_CLASS} />
		</FormField>
		<FormField label="Exact phrase">
			<input bind:value={exactPhrase} class={INPUT_CLASS} />
		</FormField>
		<FormField label="Without the words">
			<input bind:value={excludedWords} class={INPUT_CLASS} />
		</FormField>
		<FormField label="Type">
			<select bind:value={fileType} class={INPUT_CLASS}>
				<option value="">Any type</option>
				{#each TYPE_OPTIONS as option (option.value)}
					<option value={option.value}>{option.label}</option>
				{/each}
			</select>
		</FormField>
		<FormField label="File extensions" hint="Separate with commas, for example png, jpg">
			<input bind:value={extensions} class={INPUT_CLASS} />
		</FormField>
		<FormField label="Owner">
			<select bind:value={owner} class={INPUT_CLASS}>
				<option value="me">Owned by me</option>
				<option value="anyone">Anyone (includes shared)</option>
			</select>
		</FormField>
		<FormField label="Inside folder" hint="Folder name, subfolders included">
			<input bind:value={folder} class={INPUT_CLASS} />
		</FormField>
		<FormField label="Tags" hint="Separate with commas">
			<input bind:value={tags} class={INPUT_CLASS} />
		</FormField>
		<DateFilterField label="Modified" bind:value={modified} presets={datePresets('modified')} />
		<DateFilterField label="Created" bind:value={created} presets={datePresets('modified')} />
		<DateFilterField label="Opened by me" bind:value={opened} presets={datePresets('opened')} />
		<FormField label="Size (MB)">
			<div class="grid grid-cols-2 gap-1.5">
				<input inputmode="decimal" placeholder="Min" bind:value={minimumMegabytes} aria-label="Smallest size in MB" class={INPUT_CLASS} />
				<input inputmode="decimal" placeholder="Max" bind:value={maximumMegabytes} aria-label="Largest size in MB" class={INPUT_CLASS} />
			</div>
		</FormField>
		<FormField label="Sort by">
			<div class="grid grid-cols-2 gap-1.5">
				<select bind:value={sort} class={INPUT_CLASS}>
					{#each SORT_OPTIONS as option (option.value)}
						<option value={option.value}>{option.label}</option>
					{/each}
				</select>
				<select bind:value={order} disabled={sort === 'relevance'} aria-label="Sort order" class={INPUT_CLASS}>
					<option value="">Default order</option>
					<option value="asc">Ascending</option>
					<option value="desc">Descending</option>
				</select>
			</div>
		</FormField>
		<fieldset class="flex flex-col gap-1.5 sm:col-span-2">
			<legend class="mb-1 text-xs font-medium text-ink-muted">Only items that are</legend>
			<div class="flex flex-wrap gap-x-4 gap-y-1.5">
				{#each FLAG_OPTIONS as option (option.value)}
					<label class="flex items-center gap-1.5">
						<input
							type="checkbox"
							checked={flags.includes(option.value)}
							onchange={() => toggleFlag(option.value)}
							class="accent-accent"
						/>
						{option.label}
					</label>
				{/each}
			</div>
		</fieldset>
	</form>

	{#snippet footer()}
		<Button onclick={onclose}>Cancel</Button>
		<Button type="submit" form="advanced-search-form" variant="primary">Search</Button>
	{/snippet}
</Dialog>

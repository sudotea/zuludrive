<script lang="ts">
	import IconCheck from '~icons/ph/check-bold';
	import IconPencil from '~icons/ph/pencil-simple';
	import IconX from '~icons/ph/x';
	import { bytesToGigabyteText, gigabyteTextToBytes } from '$lib/bytes';
	import { formatBytes } from '$lib/format';
	import { toasts } from '$lib/stores/toasts.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		quotaBytes: number | null;
		label: string;
		onsave: (quotaBytes: number | null) => Promise<void>;
	};

	let { quotaBytes, label, onsave }: Props = $props();

	let isEditing = $state(false);
	let draft = $state('');
	let isSaving = $state(false);

	function startEditing() {
		draft = bytesToGigabyteText(quotaBytes);
		isEditing = true;
	}

	async function save(event: SubmitEvent) {
		event.preventDefault();
		const parsed = gigabyteTextToBytes(draft);
		if (parsed === undefined) {
			toasts.show('Enter a number of gigabytes, or leave it empty for no limit', 'error');
			return;
		}
		isSaving = true;
		try {
			await onsave(parsed);
			isEditing = false;
		} finally {
			isSaving = false;
		}
	}
</script>

{#if isEditing}
	<form class="flex items-center gap-1" onsubmit={save}>
		<input
			bind:value={draft}
			inputmode="decimal"
			placeholder="No limit"
			aria-label="Quota for {label} in GB"
			class="{INPUT_CLASS} h-7 w-24 font-mono text-[12px]"
		/>
		<span class="text-[11px] text-ink-faint">GB</span>
		<button
			type="submit"
			class="rounded-sm p-1 text-success hover:bg-subtle disabled:opacity-50"
			aria-label="Save quota"
			disabled={isSaving}
		>
			<IconCheck class="size-4" />
		</button>
		<button type="button" class="rounded-sm p-1 text-ink-faint hover:bg-subtle" aria-label="Cancel" onclick={() => (isEditing = false)}>
			<IconX class="size-4" />
		</button>
	</form>
{:else}
	<button
		type="button"
		class="group flex items-center gap-1.5 rounded-sm px-1.5 py-0.5 font-mono text-[12px] tabular-nums hover:bg-subtle"
		aria-label="Edit quota for {label}"
		onclick={startEditing}
	>
		{quotaBytes === null ? 'No limit' : formatBytes(quotaBytes)}
		<IconPencil class="size-3.5 text-ink-faint group-hover:text-ink" />
	</button>
{/if}

<script lang="ts">
	import IconUser from '~icons/ph/user';
	import IconScales from '~icons/ph/scales';
	import type { UploaderNameMode } from '$lib/api/shares';
	import { formatBytes } from '$lib/format';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	const MAX_NAME_CHARACTERS = 80;

	type Props = {
		nameMode: UploaderNameMode;
		maxFileBytes: number | null;
		uploaderName: string;
	};

	let { nameMode, maxFileBytes, uploaderName = $bindable() }: Props = $props();

	let nameInput: HTMLInputElement | undefined = $state();

	export function focusName() {
		nameInput?.focus();
	}
</script>

{#if nameMode !== 'off' || maxFileBytes !== null}
	<div class="mx-3 mb-2 flex flex-wrap items-center gap-x-4 gap-y-2 rounded-md border border-line bg-surface px-3 py-2 sm:mx-4">
		{#if nameMode !== 'off'}
			<label class="flex min-w-0 flex-1 items-center gap-2 sm:max-w-sm">
				<IconUser class="size-4 shrink-0 text-ink-faint" />
				<span class="shrink-0 text-[12px] font-medium text-ink-muted">
					Your name{nameMode === 'required' ? '' : ' (optional)'}
				</span>
				<input
					bind:this={nameInput}
					bind:value={uploaderName}
					maxlength={MAX_NAME_CHARACTERS}
					autocomplete="name"
					required={nameMode === 'required'}
					placeholder="So the owner knows who sent the files"
					class={INPUT_CLASS}
				/>
			</label>
		{/if}
		{#if maxFileBytes !== null}
			<span class="flex items-center gap-1.5 text-[12px] text-ink-muted">
				<IconScales class="size-4 text-ink-faint" />
				Up to <span class="font-mono">{formatBytes(maxFileBytes)}</span> per file
			</span>
		{/if}
	</div>
{/if}

<script lang="ts">
	import { untrack } from 'svelte';
	import IconUser from '~icons/ph/user-circle';
	import type { ShareInfo } from '$lib/api/shares';
	import { readGuestName, storeGuestName } from '$lib/api/shared-editing';
	import { guestEditorBackend } from '$lib/files/editor-backend';
	import EditorWorkspace from '$lib/components/editor/EditorWorkspace.svelte';
	import Logo from '$lib/components/Logo.svelte';
	import ThemeToggle from '$lib/components/ThemeToggle.svelte';
	import GuestNameDialog from './GuestNameDialog.svelte';

	let { token, info }: { token: string; info: ShareInfo } = $props();

	let guestName = $state(readGuestName());
	let isNameDialogOpen = $state(!readGuestName());

	const backend = guestEditorBackend(untrack(() => token), () => guestName);

	function saveName(name: string) {
		guestName = name;
		storeGuestName(name);
		isNameDialogOpen = false;
	}
</script>

<div class="flex h-dvh flex-col bg-canvas">
	<div class="flex h-10 shrink-0 items-center gap-3 border-b border-line px-4">
		<Logo size="small" />
		{#if info.shared_by}
			<span class="hidden truncate text-xs text-ink-faint sm:inline">
				Shared by <span class="font-medium text-ink-muted">{info.shared_by}</span>
			</span>
		{/if}
		<div class="flex-1"></div>
		<button
			type="button"
			class="flex items-center gap-1.5 rounded-md px-2 py-1 text-xs text-ink-muted hover:bg-subtle hover:text-ink"
			title="Change your name"
			onclick={() => (isNameDialogOpen = true)}
		>
			<IconUser class="size-4" />
			<span class="max-w-32 truncate">{guestName || 'Add your name'}</span>
		</button>
		<ThemeToggle />
	</div>

	<EditorWorkspace {backend} heightClass="min-h-0 flex-1" />
</div>

<GuestNameDialog
	open={isNameDialogOpen}
	initialName={guestName}
	canEdit={info.permissions.can_edit}
	onsave={saveName}
	onclose={() => {
		if (guestName) isNameDialogOpen = false;
	}}
/>

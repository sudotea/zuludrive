<script lang="ts">
	import type { NewComment } from '$lib/api/comments';
	import type { ReviewDraft } from '$lib/files/editor-review.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import QuotedText from './QuotedText.svelte';

	type Props = {
		draft: ReviewDraft;
		onsubmit: (input: NewComment) => Promise<boolean>;
		oncancel: () => void;
	};

	let { draft, onsubmit, oncancel }: Props = $props();

	let body = $state('');
	let replacement = $state('');
	let isSending = $state(false);

	const isSuggestion = $derived(draft.kind === 'suggestion');
	const canSend = $derived(isSuggestion ? replacement !== draft.anchor.quote : body.trim().length > 0);

	$effect.pre(() => {
		replacement = draft.replacement;
	});

	function focusAtEnd(element: HTMLTextAreaElement) {
		element.focus();
		element.setSelectionRange(element.value.length, element.value.length);
	}

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		if (!canSend) return;
		isSending = true;
		const input: NewComment = isSuggestion
			? { body, anchor: draft.anchor, suggestion: replacement }
			: { body, anchor: draft.anchor };
		if (await onsubmit(input)) body = '';
		isSending = false;
	}

	function submitOnModifiedEnter(event: KeyboardEvent) {
		if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
			event.preventDefault();
			(event.currentTarget as HTMLTextAreaElement).form?.requestSubmit();
		}
		if (event.key === 'Escape') oncancel();
	}
</script>

<form class="space-y-2 rounded-md border border-accent/50 bg-surface p-2.5 shadow-menu" onsubmit={submit}>
	<p class="text-[11px] font-semibold tracking-wide text-ink-faint uppercase">
		{isSuggestion ? 'Suggest an edit' : 'New comment'}
	</p>
	{#if isSuggestion}
		{#if draft.anchor.quote}
			<QuotedText text={draft.anchor.quote} tone="removed" />
		{:else}
			<p class="text-xs text-ink-muted">Insert new text at the cursor</p>
		{/if}
		{#key draft}
			<textarea
				bind:value={replacement}
				rows="3"
				placeholder="Replace with (leave empty to delete)"
				aria-label="Suggested text"
				class="{INPUT_CLASS} h-auto py-1.5 font-mono text-[12px]"
				onkeydown={submitOnModifiedEnter}
				use:focusAtEnd
			></textarea>
		{/key}
		<input bind:value={body} placeholder="Add a note (optional)" aria-label="Note" class={INPUT_CLASS} />
	{:else}
		<QuotedText text={draft.anchor.quote} tone="comment" />
		{#key draft}
			<textarea
				bind:value={body}
				rows="3"
				placeholder="Add a comment. Mention someone with @their email"
				aria-label="Comment"
				class="{INPUT_CLASS} h-auto py-1.5"
				onkeydown={submitOnModifiedEnter}
				use:focusAtEnd
			></textarea>
		{/key}
	{/if}
	<div class="flex items-center justify-between gap-2">
		<span class="hidden text-[11px] text-ink-faint sm:inline">Ctrl+Enter to send</span>
		<div class="ml-auto flex gap-1.5">
			<Button onclick={oncancel}>Cancel</Button>
			<Button type="submit" variant="primary" disabled={isSending || !canSend}>
				{isSuggestion ? 'Suggest' : 'Comment'}
			</Button>
		</div>
	</div>
</form>

<script lang="ts">
	import IconPencil from '~icons/ph/pencil-simple';
	import IconTrash from '~icons/ph/trash';
	import { errorMessage } from '$lib/api/client';
	import { deleteComment, editComment, type CommentView } from '$lib/api/comments';
	import { formatDateTime } from '$lib/format';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import UserAvatar from '$lib/components/UserAvatar.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		comment: CommentView;
		onchanged: () => void;
	};

	let { comment, onchanged }: Props = $props();

	let isEditing = $state(false);
	let draft = $state('');
	let isSaving = $state(false);

	function startEditing() {
		draft = comment.body;
		isEditing = true;
	}

	async function save(event: SubmitEvent) {
		event.preventDefault();
		isSaving = true;
		try {
			await editComment(comment.id, draft);
			isEditing = false;
			onchanged();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isSaving = false;
		}
	}

	async function remove() {
		const confirmed = await confirmations.ask({
			title: 'Delete comment?',
			message: 'Replies to it are deleted too.',
			confirmLabel: 'Delete',
			danger: true
		});
		if (!confirmed) return;
		try {
			await deleteComment(comment.id);
			onchanged();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}
</script>

<div class="group flex items-start gap-2">
	<UserAvatar name={comment.author_name} avatarUrl={comment.author_avatar_url} />
	<div class="min-w-0 flex-1">
		<p class="flex items-baseline gap-1.5">
			<span class="truncate text-[13px] font-medium">{comment.author_name}</span>
			<span class="shrink-0 font-mono text-[10px] text-ink-faint">
				{formatDateTime(comment.created_at)}{comment.edited_at ? ', edited' : ''}
			</span>
			<span class="ml-auto flex shrink-0 gap-0.5 opacity-0 group-hover:opacity-100 focus-within:opacity-100">
				{#if comment.can_edit && !isEditing}
					<button type="button" class="rounded-sm p-0.5 text-ink-faint hover:bg-subtle hover:text-ink" aria-label="Edit comment" onclick={startEditing}>
						<IconPencil class="size-3.5" />
					</button>
				{/if}
				{#if comment.can_delete}
					<button type="button" class="rounded-sm p-0.5 text-ink-faint hover:bg-danger-soft hover:text-danger" aria-label="Delete comment" onclick={remove}>
						<IconTrash class="size-3.5" />
					</button>
				{/if}
			</span>
		</p>
		{#if isEditing}
			<form class="mt-1 space-y-1.5" onsubmit={save}>
				<textarea bind:value={draft} rows="2" required aria-label="Comment" class="{INPUT_CLASS} h-auto py-1.5"></textarea>
				<div class="flex justify-end gap-1.5">
					<Button onclick={() => (isEditing = false)}>Cancel</Button>
					<Button type="submit" variant="primary" disabled={isSaving || !draft.trim()}>Save</Button>
				</div>
			</form>
		{:else}
			<p class="text-[13px] whitespace-pre-wrap break-words text-ink-muted">{comment.body}</p>
		{/if}
	</div>
</div>

import { errorMessage } from '$lib/api/client';
import type { CommentAnchor, CommentThread, NewComment } from '$lib/api/comments';
import { toasts } from '$lib/stores/toasts.svelte';
import type { CommentSource } from './editor-backend';

export type DraftKind = 'comment' | 'suggestion';

export type ReviewDraft = {
	kind: DraftKind;
	anchor: CommentAnchor;
	replacement: string;
};

export class EditorReview {
	threads = $state<CommentThread[]>([]);
	isLoaded = $state(false);
	loadError = $state('');
	activeThreadId = $state<string | null>(null);
	draft = $state<ReviewDraft | null>(null);
	isPanelOpen = $state(false);
	showResolved = $state(false);

	openThreads = $derived(this.threads.filter((thread) => !thread.resolved_at));
	resolvedThreads = $derived(this.threads.filter((thread) => thread.resolved_at));

	readonly #source: CommentSource;

	constructor(source: CommentSource) {
		this.#source = source;
	}

	async load() {
		try {
			const list = await this.#source.list();
			this.threads = list.threads;
			this.loadError = '';
		} catch (error) {
			this.loadError = errorMessage(error);
		} finally {
			this.isLoaded = true;
		}
	}

	startDraft(kind: DraftKind, anchor: CommentAnchor, replacement = anchor.quote) {
		this.draft = { kind, anchor, replacement };
		this.activeThreadId = null;
		this.isPanelOpen = true;
	}

	cancelDraft() {
		this.draft = null;
	}

	select(threadId: string | null) {
		this.activeThreadId = threadId;
		if (threadId) this.isPanelOpen = true;
	}

	async submit(input: NewComment): Promise<boolean> {
		try {
			await this.#source.add(input);
			if (!input.thread_id) this.draft = null;
			await this.load();
			return true;
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
			return false;
		}
	}

	async setResolved(threadId: string, resolved: boolean): Promise<boolean> {
		try {
			await this.#source.resolve(threadId, resolved);
			if (resolved && this.activeThreadId === threadId) this.activeThreadId = null;
			await this.load();
			return true;
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
			return false;
		}
	}
}

<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { EditorView } from '@codemirror/view';
	import { beforeNavigate, goto } from '$app/navigation';
	import IconClockCounter from '~icons/ph/clock-counter-clockwise';
	import IconFileX from '~icons/ph/file-x-duotone';
	import { ApiError, errorMessage } from '$lib/api/client';
	import type { CommentThread } from '$lib/api/comments';
	import { createTextFile } from '$lib/api/editing';
	import { folderHref, ROOT_ID, type NodeView } from '$lib/api/nodes';
	import { locateAnchor, marksFor, type SuggestedChange } from '$lib/files/editor-annotations';
	import type { EditorBackend } from '$lib/files/editor-backend';
	import { clearDraft, readDraft, writeDraft, type EditorDraft } from '$lib/files/editor-drafts';
	import { EditorLive } from '$lib/files/editor-live.svelte';
	import { availableModes, defaultMode, type EditorLayout, type EditorMode } from '$lib/files/editor-modes';
	import { editorMenus } from '$lib/files/editor-menus';
	import { EditorReview } from '$lib/files/editor-review.svelte';
	import { downloadItems } from '$lib/files/item-actions';
	import { driveImageMarkdown } from '$lib/files/drive-images';
	import { isMarkdown } from '$lib/files/editor-setup';
	import { formatDateTime } from '$lib/format';
	import { onFolderChanged } from '$lib/stores/file-events';
	import { toasts } from '$lib/stores/toasts.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import ConflictDialog from './ConflictDialog.svelte';
	import DriveImagePicker from './DriveImagePicker.svelte';
	import EditorCommentsSidebar from './EditorCommentsSidebar.svelte';
	import EditorHeader from './EditorHeader.svelte';
	import MarkdownPreview from './MarkdownPreview.svelte';
	import MarkdownToolbar from './MarkdownToolbar.svelte';
	import TextEditor from './TextEditor.svelte';

	const DRAFT_DELAY_MS = 800;
	const AUTOSAVE_DELAY_MS = 2000;
	const MARKS_DELAY_MS = 150;
	const GUEST_REFRESH_MS = 20_000;

	type Props = {
		backend: EditorBackend;
		showBackLink?: boolean;
		heightClass?: string;
		onshare?: (file: NodeView) => void;
	};

	let { backend, showBackLink = false, heightClass = 'h-dvh', onshare }: Props = $props();

	const review = new EditorReview(untrack(() => backend.comments));
	const live = new EditorLive({
		onsaved: handleRemoteSave,
		onpeerschange: () => {
			if (isDirty) scheduleAutosave();
		}
	});

	let file = $state<NodeView | null>(null);
	let canEdit = $state(false);
	let canComment = $state(false);
	let mode = $state<EditorMode>('viewing');
	let loadError = $state('');
	let initialText = $state<string | null>(null);
	let currentText = $state('');
	let savedText = $state('');
	let versionId = $state<string | null>(null);
	let isSaving = $state(false);
	let lastSavedAt = $state<number | null>(null);
	let pendingDraft = $state<EditorDraft | null>(null);
	let isConflictOpen = $state(false);
	let layout = $state<EditorLayout>('edit');
	let editor: TextEditor | undefined = $state();
	let editorView = $state.raw<EditorView | null>(null);
	let editorRevision = $state(0);
	let zoom = $state(1);
	let isImagePickerOpen = $state(false);
	let detachedThreadIds = $state.raw<Set<string>>(new Set());
	let draftTimer: ReturnType<typeof setTimeout> | undefined;
	let autosaveTimer: ReturnType<typeof setTimeout> | undefined;

	const fileId = $derived(file?.id ?? '');
	const modes = $derived(availableModes(canEdit, canComment));
	const isDirty = $derived(initialText !== null && currentText !== savedText);
	const showsMarkdown = $derived(file !== null && isMarkdown(file.name));
	const showsToolbar = $derived(showsMarkdown && mode !== 'viewing' && layout !== 'preview');
	const wordCount = $derived(showsToolbar ? (currentText.match(/\S+/g)?.length ?? 0) : 0);
	const backHref = $derived(showBackLink && file ? folderHref(file.parent_id ?? ROOT_ID) : null);
	const selection = $derived.by(() => {
		void editorRevision;
		if (!editorView) return null;
		const { from, to } = editorView.state.selection.main;
		return { from, to, quote: editorView.state.sliceDoc(from, to) };
	});
	const canStartComment = $derived(canComment && selection !== null && selection.from < selection.to);
	const readOnlyStatus = $derived(canComment ? 'You can comment and suggest edits' : 'Read only, you can view but not save');
	const status = $derived(
		isSaving
			? 'Saving...'
			: isConflictOpen
				? 'Not saved, the file changed elsewhere'
				: isDirty
					? 'Editing...'
					: lastSavedAt
						? `Saved ${formatDateTime(lastSavedAt)}`
						: canEdit
							? 'All changes saved'
							: readOnlyStatus
	);

	async function load() {
		loadError = '';
		try {
			const loaded = await backend.load();
			const isFirstLoad = file === null;
			file = loaded.file;
			canEdit = loaded.canEdit;
			canComment = loaded.canComment;
			versionId = loaded.file.version_id ?? null;
			const startingText = await startLiveEditing(loaded.file, loaded.text);
			savedText = loaded.text;
			currentText = startingText;
			initialText = startingText;
			if (isFirstLoad) {
				layout = isMarkdown(loaded.file.name) ? 'split' : 'edit';
				mode = defaultMode(loaded.canEdit, loaded.canComment);
			}
			const draft = readDraft(loaded.file.id);
			pendingDraft = draft && draft.text !== loaded.text && loaded.canEdit ? draft : null;
			await review.load();
		} catch (error) {
			loadError = error instanceof ApiError || error instanceof Error ? error.message : errorMessage(error);
		}
	}

	async function startLiveEditing(loadedFile: NodeView, text: string): Promise<string> {
		if (backend.isGuest) return text;
		try {
			return await live.start(loadedFile.id, text, loadedFile.version_id ?? null);
		} catch {
			live.stop();
			return text;
		}
	}

	function handleRemoteSave(savedVersionId: string, text: string) {
		versionId = savedVersionId;
		savedText = text;
		lastSavedAt = Math.floor(Date.now() / 1000);
		isConflictOpen = false;
		if (file) file = { ...file, version_id: savedVersionId };
		if (currentText === text) clearDraft(fileId);
	}

	onMount(() => {
		load();
		const warnBeforeLeaving = (event: BeforeUnloadEvent) => {
			if (isDirty) event.preventDefault();
		};
		window.addEventListener('beforeunload', warnBeforeLeaving);
		const stopListening = onFolderChanged(() => review.load());
		const refreshTimer = backend.isGuest ? setInterval(() => review.load(), GUEST_REFRESH_MS) : undefined;
		return () => {
			window.removeEventListener('beforeunload', warnBeforeLeaving);
			stopListening();
			clearInterval(refreshTimer);
			live.stop();
		};
	});

	beforeNavigate(() => {
		if (isDirty && canEdit && !isConflictOpen) {
			clearTimeout(autosaveTimer);
			void save();
		}
	});

	$effect(() => {
		const text = currentText;
		const threads = review.threads;
		const activeThreadId = review.activeThreadId;
		const target = editor;
		const timer = setTimeout(() => {
			const marks = marksFor(text, threads, activeThreadId);
			const placed = new Set(marks.map((mark) => mark.threadId));
			detachedThreadIds = new Set(threads.filter((thread) => thread.anchor && !placed.has(thread.id)).map((thread) => thread.id));
			target?.setMarks(marks);
		}, MARKS_DELAY_MS);
		return () => clearTimeout(timer);
	});

	function scheduleAutosave() {
		clearTimeout(autosaveTimer);
		if (!canEdit || isConflictOpen || !live.mayAutosave()) return;
		autosaveTimer = setTimeout(() => save(), AUTOSAVE_DELAY_MS);
	}

	function handleChange(text: string) {
		currentText = text;
		scheduleAutosave();
		clearTimeout(draftTimer);
		const draftFileId = fileId;
		draftTimer = setTimeout(() => {
			if (currentText === savedText) clearDraft(draftFileId);
			else writeDraft(draftFileId, { base_version: versionId, text: currentText, saved_at: Math.floor(Date.now() / 1000) });
		}, DRAFT_DELAY_MS);
	}

	function finishSave(saved: NodeView, text: string) {
		file = saved;
		versionId = saved.version_id ?? null;
		savedText = text;
		lastSavedAt = Math.floor(Date.now() / 1000);
		if (saved.version_id) live.announceSaved(saved.version_id, text);
		if (currentText === text) clearDraft(saved.id);
		else scheduleAutosave();
	}

	async function save(expectedVersion: string | null = versionId) {
		clearTimeout(autosaveTimer);
		if (!canEdit || (!isDirty && expectedVersion === versionId)) return;
		if (isSaving) {
			scheduleAutosave();
			return;
		}
		isSaving = true;
		const text = currentText;
		try {
			const saved = await backend.save(text, expectedVersion);
			isConflictOpen = false;
			finishSave(saved, text);
		} catch (error) {
			if (error instanceof ApiError && error.status === 409) isConflictOpen = true;
			else toasts.show(errorMessage(error), 'error');
		} finally {
			isSaving = false;
		}
	}

	async function saveAsCopy() {
		if (!file) return;
		isSaving = true;
		try {
			const dot = file.name.lastIndexOf('.');
			const copyName = dot > 0 ? `${file.name.slice(0, dot)} (my copy)${file.name.slice(dot)}` : `${file.name} (my copy)`;
			const copy = await createTextFile(file.parent_id ?? ROOT_ID, copyName, currentText);
			clearDraft(file.id);
			savedText = currentText;
			isConflictOpen = false;
			toasts.show(`Saved as ${copy.name}`);
			await goto(`/edit/${copy.id}`, { replaceState: true });
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isSaving = false;
		}
	}

	async function loadLatest() {
		isConflictOpen = false;
		clearDraft(fileId);
		initialText = null;
		await load();
	}

	function restoreDraft() {
		if (!pendingDraft) return;
		editor?.replaceText(pendingDraft.text);
		pendingDraft = null;
	}

	function discardDraft() {
		clearDraft(fileId);
		pendingDraft = null;
	}

	function startComment() {
		if (!canStartComment || !selection) return;
		review.startDraft('comment', selection);
	}

	function handleSuggest(change: SuggestedChange) {
		if (canComment) review.submit({ body: '', anchor: change.anchor, suggestion: change.replacement });
	}

	function selectThread(thread: CommentThread) {
		review.select(thread.id);
		const range = thread.anchor ? locateAnchor(currentText, thread.anchor) : null;
		if (range && editorView) editorView.dispatch({ effects: EditorView.scrollIntoView(range.from, { y: 'center' }) });
	}

	async function acceptSuggestion(thread: CommentThread) {
		if (!thread.anchor || thread.suggestion === null || !editor) return;
		const range = locateAnchor(currentText, thread.anchor);
		if (!range) {
			toasts.show('The text changed, so this suggestion cannot be applied', 'error');
			return;
		}
		editor.applyChange(range.from, range.to, thread.suggestion);
		await review.setResolved(thread.id, true);
	}

	function shareFile() {
		if (file && onshare) onshare(file);
	}

	function insertDriveImage(image: NodeView) {
		isImagePickerOpen = false;
		if (!editorView) return;
		editorView.dispatch({ ...editorView.state.replaceSelection(driveImageMarkdown(image)), scrollIntoView: true, userEvent: 'input' });
		editorView.focus();
	}

	function setZoom(value: number) {
		zoom = value;
		requestAnimationFrame(() => editorView?.requestMeasure());
	}

	function menus() {
		return editorMenus({
			view: editorView,
			isMarkdown: showsMarkdown,
			canEdit,
			isDirty,
			canStartComment,
			modes,
			mode,
			layout,
			isPanelOpen: review.isPanelOpen,
			zoom,
			backHref,
			onsave: () => save(),
			onsavecopy: backend.isGuest || !canEdit ? undefined : saveAsCopy,
			ondownload: backend.isGuest || !file ? undefined : () => file && downloadItems([file]),
			onhistory: backend.isGuest || !file ? undefined : () => file && goto(`/edit/${encodeURIComponent(file.id)}/history`),
			onshare: onshare && canEdit ? shareFile : undefined,
			onback: () => backHref && goto(backHref),
			oncomment: startComment,
			oninsertdriveimage: backend.isGuest ? undefined : () => (isImagePickerOpen = true),
			onmode: (value) => (mode = value),
			onlayout: (value) => (layout = value),
			ontogglepanel: () => (review.isPanelOpen = !review.isPanelOpen),
			onzoom: setZoom,
			onerror: (message) => toasts.show(message, 'error')
		});
	}

	function handleShortcut(event: KeyboardEvent) {
		if (event.key.toLowerCase() === 'm' && event.altKey && (event.ctrlKey || event.metaKey)) {
			event.preventDefault();
			startComment();
		}
	}
</script>

<svelte:window onkeydown={handleShortcut} />

<PageHead title={file ? `${isDirty ? '* ' : ''}${file.name}` : 'Editor'} description="Edit a text file" />

<section class="flex flex-col bg-canvas {heightClass}" aria-label="Editor">
	<EditorHeader
		{file}
		{status}
		{isDirty}
		{backHref}
		{showsMarkdown}
		{modes}
		bind:mode
		bind:layout
		openThreadCount={review.openThreads.length}
		isPanelOpen={review.isPanelOpen}
		{canStartComment}
		oncomment={startComment}
		ontogglepanel={() => (review.isPanelOpen = !review.isPanelOpen)}
		onshare={onshare && canEdit ? shareFile : undefined}
		{menus}
		people={live.people}
	/>

	{#if showsToolbar && initialText !== null}
		<div class="mb-2 shrink-0 border-y border-line">
			<MarkdownToolbar
				view={editorView}
				revision={editorRevision}
				bind:zoom
				{wordCount}
				oninsertdriveimage={backend.isGuest ? undefined : () => (isImagePickerOpen = true)}
			/>
		</div>
	{/if}

	{#if pendingDraft}
		<div class="mx-3 mb-2 flex flex-wrap items-center gap-2 rounded-md bg-accent-soft px-3 py-2 text-[13px] sm:mx-4">
			<IconClockCounter class="size-4 shrink-0 text-accent" />
			<p class="min-w-0 flex-1">
				You have unsaved changes from {formatDateTime(pendingDraft.saved_at)}{pendingDraft.base_version !== versionId
					? ', made on an older version of this file'
					: ''}.
			</p>
			<Button onclick={discardDraft}>Discard</Button>
			<Button variant="primary" onclick={restoreDraft}>Restore</Button>
		</div>
	{/if}

	<div class="min-h-0 flex-1 px-2 pb-2 sm:px-3">
		{#if loadError}
			<div class="flex h-full items-center justify-center rounded-md border border-line bg-surface">
				<EmptyState icon={IconFileX} title="This file cannot be opened" description={loadError} />
			</div>
		{:else if initialText === null || !file}
			<Skeleton class="size-full rounded-md" />
		{:else}
			<div class="flex size-full gap-2">
				<div
					class="flex min-w-0 flex-1 flex-col overflow-hidden rounded-md border border-line {layout === 'preview' ? 'hidden' : ''}"
					style="--editor-font-size: {Math.round(13 * zoom)}px"
				>
					<div class="min-h-0 flex-1">
						<TextEditor
							bind:this={editor}
							{initialText}
							collaboration={live.collaboration}
							fileName={file.name}
							{mode}
							onchange={handleChange}
							onsave={() => save()}
							onsuggest={handleSuggest}
							onannotationclick={(threadId) => review.select(threadId)}
							{canComment}
							oncomment={startComment}
							onviewupdate={(view) => {
								editorView = view;
								editorRevision += 1;
							}}
						/>
					</div>
				</div>
				{#if showsMarkdown && layout !== 'edit'}
					<div class="min-w-0 flex-1 overflow-hidden rounded-md border border-line {layout === 'split' ? 'hidden md:block' : ''}">
						<MarkdownPreview text={currentText} />
					</div>
				{/if}
				{#if review.isPanelOpen}
					<div class="fixed inset-x-2 top-24 bottom-2 z-30 md:static md:z-auto md:w-80 md:shrink-0">
						<EditorCommentsSidebar
							{review}
							{canComment}
							{canEdit}
							isDetached={(thread) => detachedThreadIds.has(thread.id)}
							onaccept={acceptSuggestion}
							onselect={selectThread}
						/>
					</div>
				{/if}
			</div>
		{/if}
	</div>
</section>

<DriveImagePicker open={isImagePickerOpen} onpick={insertDriveImage} onclose={() => (isImagePickerOpen = false)} />

<ConflictDialog
	open={isConflictOpen}
	isBusy={isSaving}
	onoverwrite={() => save(null)}
	onsavecopy={backend.isGuest ? undefined : saveAsCopy}
	onloadlatest={loadLatest}
	onclose={() => (isConflictOpen = false)}
/>

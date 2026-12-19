<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import IconArrowLeft from '~icons/ph/arrow-left';
	import { IconCloudCheck, IconCloudSlash } from '$lib/icons/cloud';
	import { errorMessage } from '$lib/api/client';
	import { loadFileText, saveFileText } from '$lib/api/editing';
	import { fetchNodeDetails, folderHref, markOpened, ROOT_ID } from '$lib/api/nodes';
	import { LiveConnection, type LiveMember, type LiveMessage } from '$lib/live/connection';
	import { changedSince, rememberVersions, type SceneElement } from '$lib/drawing/scene';
	import { sendDrawingThumbnail } from '$lib/drawing/thumbnail';
	import { preferences } from '$lib/stores/preferences.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
	import UserAvatar from '$lib/components/UserAvatar.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';

	let { fileId }: { fileId: string } = $props();

	const SEND_DELAY_MS = 80;
	const POINTER_DELAY_MS = 50;
	const SAVE_DELAY_MS = 4000;
	const ASSET_PATH = '/excalidraw/';

	type DrawingApi = {
		getSceneElementsIncludingDeleted: () => readonly SceneElement[];
		getAppState: () => Record<string, unknown> & { selectedElementIds?: Record<string, boolean> };
		getFiles: () => Record<string, unknown>;
		updateScene: (scene: Record<string, unknown>) => void;
		addFiles: (files: unknown[]) => void;
	};

	type ExcalidrawModule = typeof import('@excalidraw/excalidraw');

	let container: HTMLDivElement | undefined = $state();
	let fileName = $state('Drawing');
	let backHref = $state('/');
	let canEdit = $state(false);
	let loadError = $state('');
	let isConnected = $state(false);
	let saveState = $state<'saved' | 'pending' | 'saving' | 'error'>('saved');
	let people = $state<LiveMember[]>([]);

	let me: LiveMember | null = null;
	let api: DrawingApi | null = null;
	let library: ExcalidrawModule | null = null;
	let connection: LiveConnection | null = null;
	let unmount: (() => void) | null = null;
	const knownVersions = new Map<string, number>();
	const sharedFileIds = new Set<string>();
	const collaborators = new Map<string, Record<string, unknown>>();
	let sendTimer: ReturnType<typeof setTimeout> | undefined;
	let saveTimer: ReturnType<typeof setTimeout> | undefined;
	let lastPointerSent = 0;
	let hasUnsavedChanges = false;

	function newFiles(): Record<string, unknown> {
		const files = api?.getFiles() ?? {};
		const fresh: Record<string, unknown> = {};
		for (const [id, file] of Object.entries(files)) {
			if (!sharedFileIds.has(id)) {
				fresh[id] = file;
				sharedFileIds.add(id);
			}
		}
		return fresh;
	}

	function sendChanges() {
		if (!api || !connection || !canEdit) return;
		const changed = changedSince(api.getSceneElementsIncludingDeleted(), knownVersions);
		const files = newFiles();
		if (changed.length === 0 && Object.keys(files).length === 0) return;
		rememberVersions(changed, knownVersions);
		connection.send('scene', { elements: changed, files });
	}

	function sendWholeScene() {
		if (!api || !connection || !canEdit) return;
		const elements = api.getSceneElementsIncludingDeleted();
		rememberVersions(elements, knownVersions);
		connection.send('scene', { elements, files: api.getFiles() });
	}

	async function save() {
		if (!api || !library || !canEdit || !hasUnsavedChanges) return;
		hasUnsavedChanges = false;
		saveState = 'saving';
		try {
			const text = library.serializeAsJSON(
				api.getSceneElementsIncludingDeleted() as Parameters<ExcalidrawModule['serializeAsJSON']>[0],
				api.getAppState() as Parameters<ExcalidrawModule['serializeAsJSON']>[1],
				api.getFiles() as Parameters<ExcalidrawModule['serializeAsJSON']>[2],
				'local'
			);
			await saveFileText(fileId, text, null);
			connection?.send('saved', {});
			sendDrawingThumbnail(fileId, api.getSceneElementsIncludingDeleted(), api.getAppState(), api.getFiles()).catch(() => false);
			saveState = hasUnsavedChanges ? 'pending' : 'saved';
		} catch {
			hasUnsavedChanges = true;
			saveState = 'error';
		}
	}

	function handleChange() {
		if (!api || !canEdit) return;
		const changed = changedSince(api.getSceneElementsIncludingDeleted(), knownVersions);
		if (changed.length === 0) return;
		hasUnsavedChanges = true;
		saveState = 'pending';
		clearTimeout(sendTimer);
		sendTimer = setTimeout(sendChanges, SEND_DELAY_MS);
		clearTimeout(saveTimer);
		saveTimer = setTimeout(save, SAVE_DELAY_MS);
	}

	function handlePointer(update: { pointer: { x: number; y: number }; button: string }) {
		const now = Date.now();
		if (!connection || now - lastPointerSent < POINTER_DELAY_MS) return;
		lastPointerSent = now;
		connection.send('pointer', {
			x: update.pointer.x,
			y: update.pointer.y,
			button: update.button,
			selected: api?.getAppState().selectedElementIds ?? {}
		});
	}

	function showCollaborators() {
		api?.updateScene({ collaborators: new Map(collaborators) });
	}

	function addCollaborator(member: LiveMember) {
		collaborators.set(String(member.connection_id), { username: member.name, avatarUrl: member.avatar_url ?? undefined, id: member.user_id });
		people = [...people.filter((person) => person.connection_id !== member.connection_id), member];
		showCollaborators();
	}

	function removeCollaborator(connectionId: number) {
		collaborators.delete(String(connectionId));
		people = people.filter((person) => person.connection_id !== connectionId);
		showCollaborators();
	}

	function isFirstEditor(): boolean {
		if (!me?.can_edit) return false;
		return people.filter((person) => person.can_edit).every((person) => person.connection_id > me!.connection_id);
	}

	function applyRemoteScene(data: { elements?: unknown[]; files?: Record<string, unknown> }) {
		if (!api || !library) return;
		const remote = (data.elements ?? []) as SceneElement[];
		const reconciled = library.reconcileElements(
			api.getSceneElementsIncludingDeleted() as Parameters<ExcalidrawModule['reconcileElements']>[0],
			remote as unknown as Parameters<ExcalidrawModule['reconcileElements']>[1],
			api.getAppState() as unknown as Parameters<ExcalidrawModule['reconcileElements']>[2]
		);
		rememberVersions(reconciled as unknown as SceneElement[], knownVersions);
		const files = Object.values(data.files ?? {});
		for (const id of Object.keys(data.files ?? {})) sharedFileIds.add(id);
		if (files.length > 0) api.addFiles(files);
		api.updateScene({ elements: reconciled, captureUpdate: library.CaptureUpdateAction.NEVER });
	}

	function handleMessage(message: LiveMessage) {
		switch (message.type) {
			case 'welcome':
				me = message.you;
				collaborators.clear();
				people = [];
				message.peers.forEach(addCollaborator);
				break;
			case 'joined':
				addCollaborator(message.member);
				if (isFirstEditor()) sendWholeScene();
				break;
			case 'left':
				removeCollaborator(message.from);
				break;
			case 'resync':
				sendWholeScene();
				break;
			case 'scene':
				applyRemoteScene(message.data);
				break;
			case 'pointer': {
				const existing = collaborators.get(String(message.from)) ?? {};
				collaborators.set(String(message.from), {
					...existing,
					pointer: { x: message.data.x, y: message.data.y, tool: 'pointer' },
					button: message.data.button ?? 'up',
					selectedElementIds: message.data.selected ?? {}
				});
				showCollaborators();
				break;
			}
		}
	}

	async function mountEditor(target: HTMLDivElement, initialText: string) {
		(window as unknown as { EXCALIDRAW_ASSET_PATH: string }).EXCALIDRAW_ASSET_PATH = ASSET_PATH;
		const [loadedLibrary, React, ReactDom] = await Promise.all([
			import('@excalidraw/excalidraw'),
			import('react'),
			import('react-dom/client'),
			import('@excalidraw/excalidraw/index.css')
		]);
		library = loadedLibrary;
		const restored = loadedLibrary.restore(JSON.parse(initialText || '{}'), null, null);
		rememberVersions(restored.elements as unknown as SceneElement[], knownVersions);
		for (const id of Object.keys(restored.files ?? {})) sharedFileIds.add(id);

		const root = ReactDom.createRoot(target);
		root.render(
			React.createElement(loadedLibrary.Excalidraw, {
				initialData: { elements: restored.elements, appState: { ...restored.appState, collaborators: new Map() }, files: restored.files },
				excalidrawAPI: (instance: unknown) => {
					api = instance as DrawingApi;
				},
				onChange: handleChange,
				onPointerUpdate: handlePointer as never,
				isCollaborating: true,
				viewModeEnabled: !canEdit,
				theme: preferences.isDark ? 'dark' : 'light',
				name: fileName
			})
		);
		unmount = () => root.unmount();
	}

	function warnBeforeLeaving(event: BeforeUnloadEvent) {
		if (hasUnsavedChanges) event.preventDefault();
	}

	onMount(async () => {
		try {
			const details = await fetchNodeDetails(fileId);
			if (!details.node) throw new Error('This drawing no longer exists');
			fileName = details.node.name;
			canEdit = details.can_edit;
			backHref = folderHref(details.node.parent_id ?? ROOT_ID);
			const text = await loadFileText(fileId);
			markOpened(fileId).catch(() => undefined);
			if (container) await mountEditor(container, text);
			connection = new LiveConnection(fileId, handleMessage, (connected) => (isConnected = connected));
		} catch (error) {
			loadError = errorMessage(error);
		}
	});

	onDestroy(() => {
		clearTimeout(sendTimer);
		clearTimeout(saveTimer);
		if (hasUnsavedChanges) void save();
		connection?.close();
		unmount?.();
	});
</script>

<svelte:window onbeforeunload={warnBeforeLeaving} />

<PageHead title={fileName} description="Drawing" />

<section class="flex h-dvh flex-col bg-canvas" aria-label="Drawing editor">
	<header class="flex h-10 shrink-0 items-center gap-2 border-b border-line px-2">
		<a href={backHref} class="flex items-center gap-1.5 rounded-sm px-2 py-1 text-[13px] text-ink-muted hover:bg-subtle hover:text-ink">
			<IconArrowLeft class="size-4" />
			Back
		</a>
		<span class="min-w-0 truncate text-[13px] font-medium">{fileName}</span>
		{#if !canEdit}
			<span class="rounded-sm bg-subtle px-1.5 py-0.5 font-mono text-[10px] text-ink-muted uppercase">view only</span>
		{/if}
		<div class="ml-auto flex items-center gap-3">
			<div class="flex -space-x-1.5" aria-label="People here now">
				{#each people as person (person.connection_id)}
					<span title="{person.name}{person.can_edit ? '' : ' (viewing)'}" class="rounded-full ring-2 ring-canvas">
						<UserAvatar name={person.name} avatarUrl={person.avatar_url} />
					</span>
				{/each}
			</div>
			<span class="flex items-center gap-1 text-[11px] text-ink-faint" title={isConnected ? 'Live' : 'Reconnecting'}>
				{#if isConnected && saveState !== 'error'}
					<IconCloudCheck class="size-4 {saveState === 'saved' ? 'text-success' : ''}" />
				{:else}
					<IconCloudSlash class="size-4 text-danger" />
				{/if}
				<span class="hidden sm:inline">
					{saveState === 'saving' ? 'Saving...' : saveState === 'pending' ? 'Unsaved changes' : saveState === 'error' ? 'Not saved' : 'Saved'}
				</span>
			</span>
		</div>
	</header>
	{#if loadError}
		<div class="p-4"><FormError message={loadError} /></div>
	{/if}
	<div bind:this={container} class="min-h-0 flex-1"></div>
</section>

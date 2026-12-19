<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { goto } from '$app/navigation';
	import IconArrowLeft from '~icons/ph/arrow-left';
	import IconLoader from '~icons/ph/circle-notch';
	import { errorMessage } from '$lib/api/client';
	import { fetchNodeDetails, folderHref, markOpened, ROOT_ID, type NodeView } from '$lib/api/nodes';
	import { startOfficeSession, type OfficeMode, type OfficeSession } from '$lib/api/office';
	import { preferences } from '$lib/stores/preferences.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import ShareDialog from '$lib/components/sharing/ShareDialog.svelte';

	let { fileId, mode = 'edit' }: { fileId: string; mode?: OfficeMode } = $props();

	const FRAME_NAME = 'office-editor-frame';
	const LOADING_TIMEOUT_MS = 15_000;

	type OfficeMessage = { MessageId?: string; Values?: { Status?: string } };

	let editorSession = $state<OfficeSession | null>(null);
	let loadError = $state('');
	let isDocumentLoaded = $state(false);
	let backHref = $state('/');
	let file = $state<NodeView | null>(null);
	let shareTarget = $state<NodeView | null>(null);
	let form: HTMLFormElement | undefined = $state();
	let frame: HTMLIFrameElement | undefined = $state();

	const officeOrigin = $derived(editorSession ? new URL(editorSession.editor_url).origin : null);

	function editorAddress(session: OfficeSession): string {
		const interfaceDefaults = [
			'UIMode=tabbed',
			`UITheme=${preferences.isDark ? 'dark' : 'light'}`,
			'TextSidebar=false',
			'SpreadsheetSidebar=false',
			'PresentationSidebar=false',
			'SavedUIState=false'
		].join(';');
		const address = new URL(session.editor_url);
		address.searchParams.set('ui_defaults', interfaceDefaults);
		address.searchParams.set('lang', navigator.language || 'en-US');
		address.searchParams.set('closebutton', '1');
		return address.toString();
	}

	function sendToEditor(messageId: string, values?: Record<string, unknown>) {
		if (!frame?.contentWindow || !officeOrigin) return;
		const message = { MessageId: messageId, SendTime: Date.now(), ...(values ? { Values: values } : {}) };
		frame.contentWindow.postMessage(JSON.stringify(message), officeOrigin);
	}

	function startSuggesting() {
		sendToEditor('Send_UNO_Command', {
			Command: '.uno:TrackChanges',
			Args: { TrackChanges: { type: 'boolean', value: true } }
		});
		sendToEditor('Send_UNO_Command', {
			Command: '.uno:ShowTrackedChanges',
			Args: { ShowTrackedChanges: { type: 'boolean', value: true } }
		});
	}

	function readMessage(data: unknown): OfficeMessage | null {
		if (typeof data !== 'string') return null;
		try {
			return JSON.parse(data) as OfficeMessage;
		} catch {
			return null;
		}
	}

	function handleMessage(event: MessageEvent) {
		if (!officeOrigin || event.origin !== officeOrigin) return;
		const message = readMessage(event.data);
		if (!message?.MessageId) return;
		if (message.MessageId === 'App_LoadingStatus' && message.Values?.Status === 'Frame_Ready') {
			sendToEditor('Host_PostmessageReady');
		} else if (message.MessageId === 'App_LoadingStatus' && message.Values?.Status === 'Document_Loaded') {
			isDocumentLoaded = true;
			if (editorSession?.mode === 'suggest') startSuggesting();
		} else if (message.MessageId === 'UI_Close') {
			goto(backHref);
		} else if (message.MessageId === 'UI_Share') {
			shareTarget = file;
		}
	}

	onMount(() => {
		const loadingTimer = setTimeout(() => (isDocumentLoaded = true), LOADING_TIMEOUT_MS);
		(async () => {
			try {
				const details = await fetchNodeDetails(fileId);
				file = details.node ?? null;
				backHref = folderHref(details.node?.parent_id ?? ROOT_ID);
				editorSession = await startOfficeSession(fileId, mode);
				markOpened(fileId).catch(() => undefined);
				await tick();
				form?.submit();
			} catch (error) {
				loadError = errorMessage(error);
			}
		})();
		return () => clearTimeout(loadingTimer);
	});
</script>

<svelte:window onmessage={handleMessage} />

<PageHead title={editorSession ? editorSession.file_name : 'Office editor'} description="Edit an office file" />

<main class="relative h-dvh w-full overflow-hidden bg-canvas">
	{#if loadError}
		<div class="flex h-full flex-col items-center justify-center gap-3 p-4">
			<div class="w-full max-w-md"><FormError message={loadError} /></div>
			<a href={backHref} class="flex items-center gap-1.5 text-[13px] text-accent hover:underline">
				<IconArrowLeft class="size-4" />
				Back to the folder
			</a>
		</div>
	{:else}
		{#if editorSession}
			<form bind:this={form} action={editorAddress(editorSession)} method="post" target={FRAME_NAME} class="hidden">
				<input type="hidden" name="access_token" value={editorSession.access_token} />
				<input type="hidden" name="access_token_ttl" value={String(editorSession.access_token_ttl)} />
			</form>
			<iframe
				bind:this={frame}
				name={FRAME_NAME}
				title="Office editor for {editorSession.file_name}"
				class="absolute inset-0 size-full border-0"
				allow="clipboard-read; clipboard-write; fullscreen"
			></iframe>
		{/if}
		{#if !isDocumentLoaded}
			<div class="absolute inset-0 flex flex-col items-center justify-center gap-2 bg-canvas text-ink-muted">
				<IconLoader class="size-6 animate-spin text-accent" />
				<p class="text-[13px]">Opening {editorSession?.file_name ?? 'the document'}...</p>
			</div>
		{/if}
	{/if}
</main>

<ShareDialog node={shareTarget} onclose={() => (shareTarget = null)} />

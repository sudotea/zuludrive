<script lang="ts">
	import { onMount } from 'svelte';
	import { Compartment, EditorState, type Extension } from '@codemirror/state';
	import { EditorView, keymap } from '@codemirror/view';
	import { basicSetup } from 'codemirror';
	import {
		annotationExtensions,
		programmaticChange,
		setAnnotationMarks,
		type AnnotationMark,
		type SuggestedChange
	} from '$lib/files/editor-annotations';
	import type { EditorMode } from '$lib/files/editor-modes';
	import type { Collaboration } from '$lib/live/collaboration';
	import { editorTheme, highlightStyle, isMarkdown, languageFor } from '$lib/files/editor-setup';
	import { MARKDOWN_KEYMAP } from '$lib/files/markdown-commands';
	import { editorMenuEntries } from '$lib/files/editor-context-menu';
	import { suggestionTyping } from '$lib/files/suggestion-typing';
	import type { MenuEntry } from '$lib/files/menu';
	import { toasts } from '$lib/stores/toasts.svelte';
	import ContextMenu from '$lib/components/ui/ContextMenu.svelte';

	type Props = {
		initialText: string;
		collaboration?: Collaboration | null;
		fileName: string;
		mode: EditorMode;
		onchange: (text: string) => void;
		onsave: () => void;
		onsuggest?: (change: SuggestedChange) => void;
		onannotationclick?: (threadId: string) => void;
		onviewupdate?: (view: EditorView) => void;
		canComment?: boolean;
		oncomment?: () => void;
	};

	let {
		initialText,
		collaboration = null,
		fileName,
		mode,
		onchange,
		onsave,
		onsuggest,
		onannotationclick,
		onviewupdate,
		canComment = false,
		oncomment
	}: Props = $props();

	const canStartComment = () => canComment && oncomment !== undefined;

	let host: HTMLDivElement | undefined = $state();
	let contextMenu = $state<{ x: number; y: number; entries: MenuEntry[] } | null>(null);
	let view: EditorView | null = null;
	const languageSlot = new Compartment();
	const highlightSlot = new Compartment();
	const modeSlot = new Compartment();

	function modeExtensions(currentMode: EditorMode): Extension {
		return [
			EditorState.readOnly.of(currentMode === 'viewing'),
			currentMode === 'suggesting' ? suggestionTyping((change) => onsuggest?.(change)) : []
		];
	}

	export function replaceText(text: string) {
		applyChange(0, view?.state.doc.length ?? 0, text);
	}

	export function applyChange(from: number, to: number, insert: string) {
		view?.dispatch({ changes: { from, to, insert }, annotations: programmaticChange.of(true) });
	}

	export function setMarks(marks: AnnotationMark[]) {
		view?.dispatch({ effects: setAnnotationMarks.of(marks) });
	}

	function isInsideSelection(editorView: EditorView, position: number): boolean {
		return editorView.state.selection.ranges.some((range) => !range.empty && position >= range.from && position <= range.to);
	}

	function openContextMenu(event: MouseEvent, editorView: EditorView): boolean {
		event.preventDefault();
		const position = editorView.posAtCoords({ x: event.clientX, y: event.clientY });
		if (position !== null && !isInsideSelection(editorView, position)) {
			editorView.dispatch({ selection: { anchor: position } });
		}
		contextMenu = {
			x: event.clientX,
			y: event.clientY,
			entries: editorMenuEntries(editorView, {
				isMarkdown: isMarkdown(fileName),
				oncomment: canStartComment() ? () => oncomment?.() : undefined,
				onerror: (message) => toasts.show(message, 'error')
			})
		};
		return true;
	}

	export function focus() {
		view?.focus();
	}

	$effect(() => {
		const currentMode = mode;
		view?.dispatch({ effects: modeSlot.reconfigure(modeExtensions(currentMode)) });
	});

	onMount(() => {
		if (!host) return;
		view = new EditorView({
			parent: host,
			state: EditorState.create({
				doc: collaboration ? collaboration.text() : initialText,
				extensions: [
					collaboration?.extension ?? [],
					keymap.of([
						{
							key: 'Mod-s',
							preventDefault: true,
							run: () => {
								onsave();
								return true;
							}
						}
					]),
					isMarkdown(fileName) ? keymap.of(MARKDOWN_KEYMAP) : [],
					basicSetup,
					editorTheme,
					languageSlot.of([]),
					highlightSlot.of([]),
					modeSlot.of(modeExtensions(mode)),
					annotationExtensions((threadId) => onannotationclick?.(threadId)),
					EditorView.domEventHandlers({ contextmenu: openContextMenu }),
					isMarkdown(fileName) ? EditorView.lineWrapping : [],
					EditorView.updateListener.of((update) => {
						if (update.docChanged) onchange(update.state.doc.toString());
						if (update.docChanged || update.selectionSet || update.transactions.length > 0) onviewupdate?.(update.view);
					})
				]
			})
		});

		Promise.all([languageFor(fileName), highlightStyle()]).then(([language, highlight]) => {
			view?.dispatch({
				effects: [languageSlot.reconfigure(language ?? []), highlightSlot.reconfigure(highlight)]
			});
		});
		view.focus();
		onviewupdate?.(view);

		return () => view?.destroy();
	});
</script>

<div bind:this={host} class="size-full overflow-hidden"></div>

{#if contextMenu}
	<ContextMenu x={contextMenu.x} y={contextMenu.y} entries={contextMenu.entries} onclose={() => (contextMenu = null)} />
{/if}

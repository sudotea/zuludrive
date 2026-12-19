import { EditorState, Prec, StateEffect, StateField, type Extension, type Range, type TransactionSpec } from '@codemirror/state';
import { Decoration, EditorView, WidgetType, keymap, type DecorationSet } from '@codemirror/view';
import { programmaticChange, type SuggestedChange } from './editor-annotations';

type PendingSuggestion = {
	from: number;
	to: number;
	insert: string;
};

const setPending = StateEffect.define<PendingSuggestion | null>();

class PendingInsertWidget extends WidgetType {
	constructor(readonly text: string) {
		super();
	}

	eq(other: PendingInsertWidget) {
		return other.text === this.text;
	}

	toDOM() {
		const element = document.createElement('span');
		element.className = 'cm-suggestion-insert cm-suggestion-pending';
		element.textContent = this.text;
		return element;
	}
}

const pendingField = StateField.define<PendingSuggestion | null>({
	create: () => null,
	update(pending, transaction) {
		let next = pending;
		if (next && transaction.docChanged) {
			next = { ...next, from: transaction.changes.mapPos(next.from, -1), to: transaction.changes.mapPos(next.to, 1) };
		}
		for (const effect of transaction.effects) {
			if (effect.is(setPending)) next = effect.value;
		}
		return next;
	},
	provide: (field) =>
		EditorView.decorations.from(field, (pending): DecorationSet => {
			if (!pending) return Decoration.none;
			const ranges: Range<Decoration>[] = [];
			if (pending.from < pending.to) {
				ranges.push(Decoration.mark({ class: 'cm-suggestion-delete cm-suggestion-pending' }).range(pending.from, pending.to));
			}
			if (pending.insert) {
				ranges.push(Decoration.widget({ widget: new PendingInsertWidget(pending.insert), side: -1 }).range(pending.to));
			}
			return Decoration.set(ranges, true);
		})
});

function isEmpty(pending: PendingSuggestion): boolean {
	return pending.from === pending.to && pending.insert === '';
}

function toChange(state: EditorState, pending: PendingSuggestion): SuggestedChange {
	return {
		anchor: { from: pending.from, to: pending.to, quote: state.sliceDoc(pending.from, pending.to) },
		replacement: pending.insert
	};
}

function removeLastCharacter(text: string): string {
	return Array.from(text).slice(0, -1).join('');
}

function nextAfterTyping(pending: PendingSuggestion | null, from: number, to: number, text: string): PendingSuggestion {
	if (pending && from === to && from === pending.to) {
		return { ...pending, insert: pending.insert + text };
	}
	return { from, to, insert: text };
}

export function suggestionTyping(oncommit: (change: SuggestedChange) => void): Extension {
	const commitLater = (state: EditorState, pending: PendingSuggestion | null) => {
		if (!pending || isEmpty(pending)) return;
		const change = toChange(state, pending);
		queueMicrotask(() => oncommit(change));
	};

	const replace = (state: EditorState, next: PendingSuggestion | null): TransactionSpec => {
		const current = state.field(pendingField);
		const continues = current && next && current.from === next.from;
		if (!continues) commitLater(state, current);
		return {
			effects: setPending.of(next && !isEmpty(next) ? next : null),
			selection: next ? { anchor: next.to } : undefined,
			scrollIntoView: true
		};
	};

	const update = (view: EditorView, next: PendingSuggestion | null) => {
		view.dispatch(replace(view.state, next));
		return true;
	};

	const commit = (view: EditorView) => {
		const pending = view.state.field(pendingField);
		if (!pending) return;
		view.dispatch({ effects: setPending.of(null) });
		commitLater(view.state, pending);
	};

	const backspace = (view: EditorView) => {
		const pending = view.state.field(pendingField);
		const selection = view.state.selection.main;
		if (pending && selection.empty && selection.head === pending.to) {
			if (pending.insert) return update(view, { ...pending, insert: removeLastCharacter(pending.insert) });
			if (pending.from > 0) return update(view, { ...pending, from: pending.from - 1 });
			return true;
		}
		if (!selection.empty) return update(view, { from: selection.from, to: selection.to, insert: '' });
		if (selection.head === 0) return true;
		return update(view, { from: selection.head - 1, to: selection.head, insert: '' });
	};

	const deleteForward = (view: EditorView) => {
		const pending = view.state.field(pendingField);
		const selection = view.state.selection.main;
		const length = view.state.doc.length;
		if (pending && selection.empty && selection.head === pending.to && !pending.insert) {
			return pending.to < length ? update(view, { ...pending, to: pending.to + 1 }) : true;
		}
		if (!selection.empty) return update(view, { from: selection.from, to: selection.to, insert: '' });
		if (selection.head >= length) return true;
		return update(view, { from: selection.head, to: selection.head + 1, insert: '' });
	};

	return [
		pendingField,
		Prec.highest(
			keymap.of([
				{ key: 'Backspace', run: backspace },
				{ key: 'Delete', run: deleteForward },
				{ key: 'Escape', run: (view) => (view.state.field(pendingField) ? (commit(view), true) : false) }
			])
		),
		EditorView.inputHandler.of((view, from, to, text) =>
			update(view, nextAfterTyping(view.state.field(pendingField), from, to, text))
		),
		EditorState.transactionFilter.of((transaction) => {
			if (!transaction.docChanged || transaction.annotation(programmaticChange)) return transaction;
			let span: { fromA: number; toA: number; fromB: number; toB: number } | null = null;
			transaction.changes.iterChangedRanges((fromA, toA, fromB, toB) => {
				span = span
					? { fromA: Math.min(span.fromA, fromA), toA: Math.max(span.toA, toA), fromB: Math.min(span.fromB, fromB), toB: Math.max(span.toB, toB) }
					: { fromA, toA, fromB, toB };
			});
			if (!span) return [];
			const { fromA, toA, fromB, toB } = span;
			const text = transaction.newDoc.sliceString(fromB, toB);
			const next = nextAfterTyping(transaction.startState.field(pendingField), fromA, toA, text);
			return replace(transaction.startState, next);
		}),
		EditorView.updateListener.of((viewUpdate) => {
			const pending = viewUpdate.state.field(pendingField);
			if (!pending) return;
			const movedAway = viewUpdate.selectionSet && viewUpdate.state.selection.main.head !== pending.to;
			const lostFocus = viewUpdate.focusChanged && !viewUpdate.view.hasFocus;
			if (movedAway || lostFocus) {
				const view = viewUpdate.view;
				queueMicrotask(() => commit(view));
			}
		}),
		EditorView.baseTheme({
			'.cm-suggestion-pending': {
				outline: '1px dashed color-mix(in srgb, var(--accent) 60%, transparent)'
			}
		})
	];
}

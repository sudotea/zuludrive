import { Annotation, StateEffect, StateField, type Extension, type Range } from '@codemirror/state';
import { Decoration, EditorView, WidgetType, type DecorationSet } from '@codemirror/view';
import type { CommentAnchor, CommentThread } from '$lib/api/comments';

const MAX_QUOTE_MATCHES = 500;

export type TextRange = { from: number; to: number };

export type AnnotationMark = TextRange & {
	threadId: string;
	suggestion: string | null;
	isActive: boolean;
};

export type SuggestedChange = {
	anchor: CommentAnchor;
	replacement: string;
};

export const programmaticChange = Annotation.define<boolean>();

export const setAnnotationMarks = StateEffect.define<AnnotationMark[]>();

class InsertionWidget extends WidgetType {
	constructor(
		readonly text: string,
		readonly threadId: string,
		readonly isActive: boolean
	) {
		super();
	}

	eq(other: InsertionWidget) {
		return other.text === this.text && other.threadId === this.threadId && other.isActive === this.isActive;
	}

	toDOM() {
		const element = document.createElement('span');
		element.className = `cm-suggestion-insert${this.isActive ? ' cm-annotation-active' : ''}`;
		element.dataset.threadId = this.threadId;
		element.textContent = this.text;
		return element;
	}
}

function markClass(base: string, isActive: boolean): string {
	return isActive ? `${base} cm-annotation-active` : base;
}

function decorationsFor(marks: AnnotationMark[]): DecorationSet {
	const ranges: Range<Decoration>[] = [];
	for (const mark of marks) {
		const attributes = { 'data-thread-id': mark.threadId };
		const isSuggestion = mark.suggestion !== null;
		if (mark.from < mark.to) {
			const className = markClass(isSuggestion ? 'cm-suggestion-delete' : 'cm-comment-mark', mark.isActive);
			ranges.push(Decoration.mark({ class: className, attributes }).range(mark.from, mark.to));
		}
		if (isSuggestion && mark.suggestion) {
			const widget = new InsertionWidget(mark.suggestion, mark.threadId, mark.isActive);
			ranges.push(Decoration.widget({ widget, side: 1 }).range(mark.to));
		}
	}
	return Decoration.set(ranges, true);
}

const annotationField = StateField.define<DecorationSet>({
	create: () => Decoration.none,
	update(decorations, transaction) {
		let next = decorations.map(transaction.changes);
		for (const effect of transaction.effects) {
			if (effect.is(setAnnotationMarks)) next = decorationsFor(effect.value);
		}
		return next;
	},
	provide: (field) => EditorView.decorations.from(field)
});

const annotationTheme = EditorView.baseTheme({
	'.cm-comment-mark': {
		backgroundColor: 'rgb(250 204 21 / 0.25)',
		borderBottom: '2px solid rgb(234 179 8 / 0.75)',
		cursor: 'pointer'
	},
	'.cm-suggestion-delete': {
		textDecoration: 'line-through',
		color: 'var(--danger)',
		backgroundColor: 'color-mix(in srgb, var(--danger) 10%, transparent)',
		cursor: 'pointer'
	},
	'.cm-suggestion-insert': {
		color: 'var(--success)',
		backgroundColor: 'color-mix(in srgb, var(--success) 14%, transparent)',
		textDecoration: 'underline',
		whiteSpace: 'pre-wrap',
		cursor: 'pointer'
	},
	'.cm-annotation-active': {
		boxShadow: '0 0 0 1px var(--accent)'
	}
});

export function annotationExtensions(onannotationclick: (threadId: string) => void): Extension {
	return [
		annotationField,
		annotationTheme,
		EditorView.domEventHandlers({
			click: (event) => {
				const target = (event.target as HTMLElement | null)?.closest<HTMLElement>('[data-thread-id]');
				if (!target?.dataset.threadId) return false;
				onannotationclick(target.dataset.threadId);
				return false;
			}
		})
	];
}

export function locateAnchor(text: string, anchor: CommentAnchor): TextRange | null {
	if (anchor.quote === '') {
		const position = Math.min(anchor.from, text.length);
		return { from: position, to: position };
	}
	if (text.slice(anchor.from, anchor.to) === anchor.quote) return { from: anchor.from, to: anchor.to };

	let best = -1;
	let bestDistance = Number.POSITIVE_INFINITY;
	let index = text.indexOf(anchor.quote);
	for (let matches = 0; index !== -1 && matches < MAX_QUOTE_MATCHES; matches += 1) {
		const distance = Math.abs(index - anchor.from);
		if (distance < bestDistance) {
			best = index;
			bestDistance = distance;
		}
		index = text.indexOf(anchor.quote, index + 1);
	}
	return best === -1 ? null : { from: best, to: best + anchor.quote.length };
}

export function marksFor(text: string, threads: CommentThread[], activeThreadId: string | null): AnnotationMark[] {
	const marks: AnnotationMark[] = [];
	for (const thread of threads) {
		if (!thread.anchor || thread.resolved_at) continue;
		const range = locateAnchor(text, thread.anchor);
		if (!range) continue;
		marks.push({ ...range, threadId: thread.id, suggestion: thread.suggestion, isActive: thread.id === activeThreadId });
	}
	return marks;
}

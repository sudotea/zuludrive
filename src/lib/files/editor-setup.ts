import { EditorView } from '@codemirror/view';
import type { Extension } from '@codemirror/state';

export const MAX_EDITABLE_BYTES = 5 * 1024 * 1024;

const EDITABLE_CATEGORIES = ['text', 'code'];
const EDITABLE_EXTENSIONS = ['txt', 'md', 'markdown', 'csv', 'tsv', 'log', 'ini', 'cfg', 'conf', 'env', 'svg', 'xml'];

export function isEditable(file: { name: string; category: string; size_bytes: number; kind: string }): boolean {
	if (file.kind !== 'file' || file.size_bytes > MAX_EDITABLE_BYTES) return false;
	const extension = file.name.split('.').pop()?.toLowerCase() ?? '';
	return EDITABLE_CATEGORIES.includes(file.category) || EDITABLE_EXTENSIONS.includes(extension);
}

export function isMarkdown(fileName: string): boolean {
	const extension = fileName.split('.').pop()?.toLowerCase() ?? '';
	return extension === 'md' || extension === 'markdown';
}

export async function languageFor(fileName: string): Promise<Extension | null> {
	if (isMarkdown(fileName)) {
		const [{ markdown, markdownLanguage }, { languages }] = await Promise.all([
			import('@codemirror/lang-markdown'),
			import('@codemirror/language-data')
		]);
		return markdown({ base: markdownLanguage, codeLanguages: languages });
	}
	const [{ LanguageDescription }, { languages }] = await Promise.all([
		import('@codemirror/language'),
		import('@codemirror/language-data')
	]);
	const description = LanguageDescription.matchFilename(languages, fileName);
	return description ? await description.load() : null;
}

export const editorTheme = EditorView.theme({
	'&': {
		height: '100%',
		fontSize: 'var(--editor-font-size, 13px)',
		backgroundColor: 'var(--surface)',
		color: 'var(--ink)'
	},
	'.cm-scroller': {
		fontFamily: 'var(--font-mono)',
		lineHeight: '1.6'
	},
	'.cm-content': {
		caretColor: 'var(--accent)',
		padding: '12px 0'
	},
	'.cm-gutters': {
		backgroundColor: 'var(--surface)',
		color: 'var(--ink-faint)',
		border: 'none'
	},
	'.cm-activeLine, .cm-activeLineGutter': {
		backgroundColor: 'color-mix(in srgb, var(--accent) 6%, transparent)'
	},
	'&.cm-focused .cm-selectionBackground, .cm-selectionBackground, ::selection': {
		backgroundColor: 'color-mix(in srgb, var(--accent) 22%, transparent) !important'
	},
	'.cm-cursor': {
		borderLeftColor: 'var(--accent)'
	},
	'&.cm-focused': {
		outline: 'none'
	},
	'.cm-panels': {
		backgroundColor: 'var(--surface)',
		color: 'var(--ink)'
	},
	'.cm-panels.cm-panels-bottom': {
		borderTop: '1px solid var(--line)'
	},
	'.cm-panels.cm-panels-top': {
		borderBottom: '1px solid var(--line)'
	},
	'& .cm-panel.cm-search': {
		padding: '6px 36px 6px 10px',
		fontFamily: 'var(--font-sans)',
		fontSize: '12px'
	},
	'& .cm-panel.cm-search .cm-textfield': {
		height: '26px',
		minWidth: '14rem',
		padding: '0 8px',
		border: '1px solid var(--line-strong)',
		borderRadius: '2px',
		backgroundColor: 'var(--field)',
		color: 'var(--ink)',
		fontSize: '12px',
		outline: 'none',
		verticalAlign: 'middle'
	},
	'& .cm-panel.cm-search .cm-textfield:focus': {
		borderColor: 'var(--accent)'
	},
	'& .cm-panel.cm-search .cm-textfield::placeholder': {
		color: 'var(--ink-faint)'
	},
	'& .cm-panel.cm-search .cm-button': {
		height: '26px',
		padding: '0 10px',
		border: '1px solid var(--line-strong)',
		borderRadius: '2px',
		backgroundColor: 'var(--surface)',
		backgroundImage: 'none',
		color: 'var(--ink)',
		fontSize: '12px',
		textTransform: 'capitalize',
		cursor: 'pointer',
		verticalAlign: 'middle'
	},
	'& .cm-panel.cm-search .cm-button:hover': {
		backgroundColor: 'var(--subtle)'
	},
	'& .cm-panel.cm-search .cm-button:active': {
		backgroundImage: 'none',
		backgroundColor: 'var(--accent-soft)'
	},
	'& .cm-panel.cm-search label': {
		display: 'inline-flex',
		alignItems: 'center',
		gap: '4px',
		color: 'var(--ink-muted)',
		fontSize: '12px',
		textTransform: 'capitalize',
		verticalAlign: 'middle',
		cursor: 'pointer'
	},
	'& .cm-panel.cm-search input[type=checkbox]': {
		margin: '0',
		accentColor: 'var(--accent)'
	},
	'& .cm-panel.cm-search button[name=close]': {
		top: '6px',
		right: '8px',
		width: '22px',
		height: '22px',
		borderRadius: '2px',
		color: 'var(--ink-faint)',
		fontSize: '16px',
		lineHeight: '1',
		cursor: 'pointer'
	},
	'& .cm-panel.cm-search button[name=close]:hover': {
		backgroundColor: 'var(--subtle)',
		color: 'var(--ink)'
	},
	'.cm-tooltip': {
		backgroundColor: 'var(--surface)',
		color: 'var(--ink)',
		border: '1px solid var(--line)',
		borderRadius: '4px',
		boxShadow: 'var(--shadow-menu)'
	},
	'.cm-searchMatch': {
		backgroundColor: 'color-mix(in srgb, var(--accent) 25%, transparent)',
		outline: '1px solid color-mix(in srgb, var(--accent) 45%, transparent)'
	},
	'.cm-searchMatch.cm-searchMatch-selected': {
		backgroundColor: 'color-mix(in srgb, var(--accent) 45%, transparent)'
	}
});

export async function highlightStyle(): Promise<Extension> {
	const [{ HighlightStyle, syntaxHighlighting }, { tags }] = await Promise.all([
		import('@codemirror/language'),
		import('@lezer/highlight')
	]);
	return syntaxHighlighting(
		HighlightStyle.define([
			{ tag: [tags.keyword, tags.modifier, tags.operatorKeyword], color: '#a855f7' },
			{ tag: [tags.string, tags.special(tags.string), tags.regexp], color: '#16a34a' },
			{ tag: [tags.number, tags.bool, tags.null, tags.atom], color: '#ea580c' },
			{ tag: [tags.comment, tags.lineComment, tags.blockComment], color: 'var(--ink-faint)', fontStyle: 'italic' },
			{ tag: [tags.function(tags.variableName), tags.function(tags.propertyName)], color: '#2563eb' },
			{ tag: [tags.typeName, tags.className, tags.namespace], color: '#0d9488' },
			{ tag: [tags.propertyName, tags.attributeName], color: '#0891b2' },
			{ tag: [tags.tagName], color: '#e11d48' },
			{ tag: tags.heading1, fontWeight: '700', fontSize: '1.45em', color: 'var(--ink)' },
			{ tag: tags.heading2, fontWeight: '700', fontSize: '1.3em', color: 'var(--ink)' },
			{ tag: tags.heading3, fontWeight: '700', fontSize: '1.15em', color: 'var(--ink)' },
			{ tag: [tags.heading4, tags.heading5, tags.heading6], fontWeight: '700', color: 'var(--ink)' },
			{ tag: tags.emphasis, fontStyle: 'italic', color: '#db2777' },
			{ tag: tags.strong, fontWeight: '700', color: '#c2410c' },
			{ tag: tags.strikethrough, textDecoration: 'line-through', color: 'var(--ink-muted)' },
			{ tag: tags.link, color: 'var(--accent)', textDecoration: 'underline' },
			{ tag: tags.url, color: '#0891b2' },
			{ tag: tags.monospace, color: '#0d9488', backgroundColor: 'color-mix(in srgb, var(--ink) 6%, transparent)', borderRadius: '3px' },
			{ tag: tags.quote, color: 'var(--ink-muted)', fontStyle: 'italic' },
			{ tag: tags.list, color: 'var(--accent)' },
			{ tag: tags.contentSeparator, color: 'var(--ink-faint)', fontWeight: '700' },
			{ tag: [tags.processingInstruction, tags.meta], color: 'var(--ink-faint)' },
			{ tag: tags.labelName, color: '#7c3aed' },
			{ tag: tags.invalid, color: 'var(--danger)' }
		])
	);
}

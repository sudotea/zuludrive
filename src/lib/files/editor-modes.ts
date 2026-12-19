export type EditorMode = 'editing' | 'suggesting' | 'viewing';

export type EditorLayout = 'edit' | 'split' | 'preview';

export const EDITOR_MODE_LABELS: Record<EditorMode, string> = {
	editing: 'Editing',
	suggesting: 'Suggesting',
	viewing: 'Viewing'
};

export const EDITOR_MODE_DESCRIPTIONS: Record<EditorMode, string> = {
	editing: 'Change the file directly',
	suggesting: 'Edits become suggestions the owner can accept',
	viewing: 'Read or comment without changing anything'
};

export function availableModes(canEdit: boolean, canComment: boolean): EditorMode[] {
	const modes: EditorMode[] = [];
	if (canEdit) modes.push('editing');
	if (canComment) modes.push('suggesting');
	modes.push('viewing');
	return modes;
}

export function defaultMode(canEdit: boolean, canComment: boolean): EditorMode {
	if (canEdit) return 'editing';
	return canComment ? 'suggesting' : 'viewing';
}

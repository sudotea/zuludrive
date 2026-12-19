const DRAFT_PREFIX = 'zuludrive-draft:';

export type EditorDraft = {
	base_version: string | null;
	text: string;
	saved_at: number;
};

export function readDraft(fileId: string): EditorDraft | null {
	try {
		const stored = localStorage.getItem(DRAFT_PREFIX + fileId);
		return stored ? (JSON.parse(stored) as EditorDraft) : null;
	} catch {
		return null;
	}
}

export function writeDraft(fileId: string, draft: EditorDraft) {
	try {
		localStorage.setItem(DRAFT_PREFIX + fileId, JSON.stringify(draft));
	} catch {
		return;
	}
}

export function clearDraft(fileId: string) {
	try {
		localStorage.removeItem(DRAFT_PREFIX + fileId);
	} catch {
		return;
	}
}

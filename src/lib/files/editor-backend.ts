import { fetchComments, postComment, resolveThread, type CommentList, type NewComment } from '$lib/api/comments';
import { loadFileText, saveFileText } from '$lib/api/editing';
import { fetchNodeDetails, markOpened, type NodeView } from '$lib/api/nodes';
import { fetchShareInfo } from '$lib/api/shares';
import {
	addSharedComment,
	fetchSharedComments,
	loadSharedText,
	resolveSharedThread,
	saveSharedText
} from '$lib/api/shared-editing';
import { formatBytes } from '$lib/format';
import { MAX_EDITABLE_BYTES } from './editor-setup';

export type CommentSource = {
	list: () => Promise<CommentList>;
	add: (input: NewComment) => Promise<void>;
	resolve: (threadId: string, resolved: boolean) => Promise<void>;
};

export type LoadedFile = {
	file: NodeView;
	text: string;
	canEdit: boolean;
	canComment: boolean;
};

export type EditorBackend = {
	isGuest: boolean;
	load: () => Promise<LoadedFile>;
	save: (text: string, expectedVersionId: string | null) => Promise<NodeView>;
	comments: CommentSource;
};

function ensureEditableSize(file: NodeView) {
	if (file.kind !== 'file') throw new Error('Only files can be edited');
	if (file.size_bytes > MAX_EDITABLE_BYTES) {
		throw new Error(`Files over ${formatBytes(MAX_EDITABLE_BYTES)} cannot be edited in the browser`);
	}
}

export function memberEditorBackend(fileId: string): EditorBackend {
	return {
		isGuest: false,
		async load() {
			const details = await fetchNodeDetails(fileId);
			if (!details.node) throw new Error('Only files can be edited');
			ensureEditableSize(details.node);
			const [text, comments] = await Promise.all([loadFileText(fileId), fetchComments(fileId)]);
			markOpened(fileId).catch(() => undefined);
			return { file: details.node, text, canEdit: details.can_edit, canComment: comments.can_comment };
		},
		save: (text, expectedVersionId) => saveFileText(fileId, text, expectedVersionId),
		comments: {
			list: () => fetchComments(fileId),
			add: async (input) => {
				await postComment(fileId, input);
			},
			resolve: (threadId, resolved) => resolveThread(threadId, resolved)
		}
	};
}

export function guestEditorBackend(token: string, guestName: () => string): EditorBackend {
	return {
		isGuest: true,
		async load() {
			const info = await fetchShareInfo(token);
			ensureEditableSize(info.root);
			const text = await loadSharedText(token);
			return {
				file: info.root,
				text,
				canEdit: info.permissions.can_edit,
				canComment: info.permissions.can_comment
			};
		},
		save: (text, expectedVersionId) => saveSharedText(token, guestName(), text, expectedVersionId),
		comments: {
			list: () => fetchSharedComments(token),
			add: async (input) => {
				await addSharedComment(token, guestName(), input);
			},
			resolve: (threadId, resolved) => resolveSharedThread(token, threadId, resolved)
		}
	};
}

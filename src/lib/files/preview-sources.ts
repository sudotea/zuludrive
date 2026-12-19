import {
	downloadUrl,
	fetchArchiveContents,
	markOpened,
	previewContentUrl,
	thumbnailUrl,
	type ArchiveContents,
	type NodeView,
	type PreviewSize
} from '$lib/api/nodes';
import { fetchSharedArchiveContents, sharedFileUrl, sharedThumbnailUrl } from '$lib/api/shares';

export type PreviewActions = {
	onedit?: (file: NodeView) => void;
	onshare?: (file: NodeView) => void;
	onversions?: (file: NodeView) => void;
};

export type PreviewSource = PreviewActions & {
	contentUrl: (file: NodeView, inline: boolean) => string;
	thumbnailUrl: (file: NodeView, size: PreviewSize) => string;
	archiveContents: (file: NodeView) => Promise<ArchiveContents>;
	canDownload: boolean;
	onviewed?: (file: NodeView) => void;
};

export function ownedFilesSource(actions: PreviewActions = {}): PreviewSource {
	return {
		contentUrl: (file, inline) => (inline ? previewContentUrl(file) : downloadUrl(file.id)),
		thumbnailUrl: (file, size) => thumbnailUrl(file, size),
		archiveContents: (file) => fetchArchiveContents(file.id),
		canDownload: true,
		onviewed: (file) => {
			markOpened(file.id).catch(() => undefined);
		},
		...actions
	};
}

export function sharedLinkSource(token: string, canDownload: boolean): PreviewSource {
	return {
		contentUrl: (file, inline) => sharedFileUrl(token, file.id, inline),
		thumbnailUrl: (file, size) => sharedThumbnailUrl(token, file, size),
		archiveContents: (file) => fetchSharedArchiveContents(token, file.id),
		canDownload
	};
}

export function downloadFrom(source: PreviewSource, file: NodeView) {
	const link = document.createElement('a');
	link.href = source.contentUrl(file, false);
	link.download = file.name;
	document.body.append(link);
	link.click();
	link.remove();
}

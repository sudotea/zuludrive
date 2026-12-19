export const ANY_FOLDER = '*';

type FolderChangedListener = (folderId: string) => void;

const listeners = new Set<FolderChangedListener>();

export function onFolderChanged(listener: FolderChangedListener): () => void {
	listeners.add(listener);
	return () => {
		listeners.delete(listener);
	};
}

export function notifyFolderChanged(folderId: string = ANY_FOLDER) {
	listeners.forEach((listener) => listener(folderId));
}

export type FileWithPath = {
	file: File;
	relativePath: string;
};

export type DroppedTree = {
	files: FileWithPath[];
	directories: string[];
};

function readFile(entry: FileSystemFileEntry): Promise<File> {
	return new Promise((resolve, reject) => entry.file(resolve, reject));
}

function readDirectoryBatch(reader: FileSystemDirectoryReader): Promise<FileSystemEntry[]> {
	return new Promise((resolve, reject) => reader.readEntries(resolve, reject));
}

async function walkEntry(entry: FileSystemEntry, parentPath: string, tree: DroppedTree) {
	const path = parentPath ? `${parentPath}/${entry.name}` : entry.name;

	if (entry.isFile) {
		const file = await readFile(entry as FileSystemFileEntry);
		tree.files.push({ file, relativePath: path });
		return;
	}

	if (entry.isDirectory) {
		tree.directories.push(path);
		const reader = (entry as FileSystemDirectoryEntry).createReader();
		let batch = await readDirectoryBatch(reader);
		while (batch.length > 0) {
			for (const child of batch) {
				await walkEntry(child, path, tree);
			}
			batch = await readDirectoryBatch(reader);
		}
	}
}

export async function collectDroppedTree(dataTransfer: DataTransfer): Promise<DroppedTree> {
	const entries = [...dataTransfer.items]
		.filter((item) => item.kind === 'file')
		.map((item) => item.webkitGetAsEntry())
		.filter((entry): entry is FileSystemEntry => entry !== null);
	const fallbackFiles = [...dataTransfer.files];

	const tree: DroppedTree = { files: [], directories: [] };
	if (entries.length === 0) {
		tree.files = fallbackFiles.map((file) => ({ file, relativePath: file.name }));
		return tree;
	}

	for (const entry of entries) {
		await walkEntry(entry, '', tree);
	}
	return tree;
}

export function treeFromFileList(files: FileList | File[]): DroppedTree {
	const fileList = [...files];
	return {
		files: fileList.map((file) => ({
			file,
			relativePath: file.webkitRelativePath || file.name
		})),
		directories: []
	};
}

export function hasNestedPaths(tree: DroppedTree): boolean {
	return tree.directories.length > 0 || tree.files.some((item) => item.relativePath.includes('/'));
}

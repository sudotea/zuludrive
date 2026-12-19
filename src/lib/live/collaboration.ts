import type { Extension } from '@codemirror/state';

export type Collaboration = {
	extension: Extension;
	text: () => string;
};

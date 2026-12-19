import type { PhotoFilters, PhotoKind } from '$lib/api/nodes';

const STORAGE_KEY = 'zuludrive-photo-view';

export type PhotoLayout = 'small' | 'medium' | 'large' | 'list';

type SavedView = {
	layout: PhotoLayout;
	kind: PhotoKind;
	starredOnly: boolean;
};

const DEFAULT_VIEW: SavedView = { layout: 'medium', kind: 'all', starredOnly: false };
const LAYOUTS: PhotoLayout[] = ['small', 'medium', 'large', 'list'];
const KINDS: PhotoKind[] = ['all', 'photos', 'videos'];

function readSaved(): SavedView {
	try {
		const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}') as Partial<SavedView>;
		return {
			layout: LAYOUTS.includes(saved.layout as PhotoLayout) ? (saved.layout as PhotoLayout) : DEFAULT_VIEW.layout,
			kind: KINDS.includes(saved.kind as PhotoKind) ? (saved.kind as PhotoKind) : DEFAULT_VIEW.kind,
			starredOnly: saved.starredOnly === true
		};
	} catch {
		return DEFAULT_VIEW;
	}
}

class PhotoViewStore {
	private readonly saved = readSaved();
	layout = $state<PhotoLayout>(this.saved.layout);
	kind = $state<PhotoKind>(this.saved.kind);
	starredOnly = $state(this.saved.starredOnly);

	get filters(): PhotoFilters {
		return { kind: this.kind, starredOnly: this.starredOnly };
	}

	setLayout(layout: PhotoLayout) {
		this.layout = layout;
		this.save();
	}

	setKind(kind: PhotoKind) {
		this.kind = kind;
		this.save();
	}

	toggleStarred() {
		this.starredOnly = !this.starredOnly;
		this.save();
	}

	private save() {
		try {
			localStorage.setItem(STORAGE_KEY, JSON.stringify({ layout: this.layout, kind: this.kind, starredOnly: this.starredOnly }));
		} catch {
			return;
		}
	}
}

export const photoView = new PhotoViewStore();

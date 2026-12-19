const SIDEBAR_STORAGE_KEY = 'zuludrive-sidebar-collapsed';
const VIEW_MODE_STORAGE_KEY = 'zuludrive-view-mode';

export type ViewMode = 'list' | 'grid';

function readStorage(key: string): string | null {
	try {
		return localStorage.getItem(key);
	} catch {
		return null;
	}
}

function writeStorage(key: string, value: string) {
	try {
		localStorage.setItem(key, value);
	} catch {
		return;
	}
}

class LayoutStore {
	isSidebarCollapsed = $state(readStorage(SIDEBAR_STORAGE_KEY) === 'true');
	isMobileNavOpen = $state(false);
	viewMode = $state<ViewMode>(readStorage(VIEW_MODE_STORAGE_KEY) === 'list' ? 'list' : 'grid');
	private hasChosenViewMode = readStorage(VIEW_MODE_STORAGE_KEY) !== null;

	useDefaultViewMode(mode: ViewMode) {
		if (!this.hasChosenViewMode) {
			this.viewMode = mode;
		}
	}

	toggleSidebar() {
		this.isSidebarCollapsed = !this.isSidebarCollapsed;
		writeStorage(SIDEBAR_STORAGE_KEY, String(this.isSidebarCollapsed));
	}

	setViewMode(mode: ViewMode) {
		this.viewMode = mode;
		this.hasChosenViewMode = true;
		writeStorage(VIEW_MODE_STORAGE_KEY, mode);
	}

	openMobileNav() {
		this.isMobileNavOpen = true;
	}

	closeMobileNav() {
		this.isMobileNavOpen = false;
	}
}

export const layout = new LayoutStore();

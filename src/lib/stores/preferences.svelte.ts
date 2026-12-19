import { DEFAULT_PREFERENCES, fetchPreferences, savePreferences, type UserPreferences } from '$lib/api/me';
import { layout } from './layout.svelte';
import { region } from './region.svelte';
import { sorting } from './sorting.svelte';

const CACHE_KEY = 'zuludrive-preferences';
const DARK_CLASS = 'dark';
const DARK_QUERY = '(prefers-color-scheme: dark)';

function readCache(): UserPreferences {
	try {
		const cached = localStorage.getItem(CACHE_KEY);
		return cached ? { ...DEFAULT_PREFERENCES, ...JSON.parse(cached) } : { ...DEFAULT_PREFERENCES };
	} catch {
		return { ...DEFAULT_PREFERENCES };
	}
}

function writeCache(preferences: UserPreferences) {
	try {
		localStorage.setItem(CACHE_KEY, JSON.stringify(preferences));
	} catch {
		return;
	}
}

class PreferencesStore {
	current = $state<UserPreferences>(readCache());
	private systemIsDark = $state(false);
	private isSignedIn = false;

	get isDark(): boolean {
		return this.current.theme === 'dark' || (this.current.theme === 'system' && this.systemIsDark);
	}

	init() {
		const media = window.matchMedia(DARK_QUERY);
		this.systemIsDark = media.matches;
		media.addEventListener('change', (event) => {
			this.systemIsDark = event.matches;
			this.apply();
		});
		this.apply();
	}

	async loadForUser() {
		this.isSignedIn = true;
		try {
			this.current = { ...DEFAULT_PREFERENCES, ...(await fetchPreferences()) };
			writeCache(this.current);
			layout.useDefaultViewMode(this.current.default_view);
			sorting.useDefaultSort(this.current.default_sort, this.current.default_sort_direction);
			this.apply();
		} catch {
			this.apply();
		}
	}

	signedOut() {
		this.isSignedIn = false;
	}

	async update(changes: Partial<UserPreferences>) {
		this.current = { ...this.current, ...changes };
		writeCache(this.current);
		this.apply();
		if (this.isSignedIn) {
			this.current = { ...DEFAULT_PREFERENCES, ...(await savePreferences(this.current)) };
			writeCache(this.current);
		}
	}

	toggleTheme() {
		return this.update({ theme: this.isDark ? 'light' : 'dark' });
	}

	private apply() {
		const root = document.documentElement;
		root.classList.toggle(DARK_CLASS, this.isDark);
		if (this.current.accent !== 'site') {
			root.dataset.accent = this.current.accent;
		}
		root.dataset.density = this.current.density;
		region.apply(this.current);
	}
}

export const preferences = new PreferencesStore();

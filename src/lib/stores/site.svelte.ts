import { brandingAssetUrl, fetchSiteInfo, type SiteInfo } from '$lib/api/site';
import { region } from './region.svelte';

const DEFAULT_SITE_NAME = 'ZuluDrive';
const DEFAULT_FAVICON = '/favicon.svg';

class SiteStore {
	name = $state(DEFAULT_SITE_NAME);
	timeZone = $state('');
	brandColor = $state('indigo');
	brandColorForEveryone = $state(false);
	signInMessage = $state('');
	passwordLoginEnabled = $state(true);
	logoUrl = $state<string | null>(null);
	faviconUrl = $state<string | null>(null);
	passwordResetAvailable = $state(false);
	registrationOpen = $state(false);
	passkeysAvailable = $state(false);
	officeEditingAvailable = $state(false);
	webdavEnabled = $state(false);
	driveDownloadAllowed = $state(false);
	peopleDirectoryEnabled = $state(true);
	trashRetentionDays = $state<number | null>(null);
	announcementMessage = $state('');
	announcementLevel = $state<'info' | 'warning'>('info');
	private hasLoaded = false;

	get isCustomName(): boolean {
		return this.name !== DEFAULT_SITE_NAME;
	}

	async load() {
		if (this.hasLoaded) return;
		this.hasLoaded = true;
		try {
			this.apply(await fetchSiteInfo());
		} catch {
			this.hasLoaded = false;
		}
	}

	async reload() {
		this.hasLoaded = false;
		await this.load();
	}

	apply(info: SiteInfo) {
		this.name = info.site_name || DEFAULT_SITE_NAME;
		this.setTimeZone(info.time_zone);
		this.brandColor = info.brand_color;
		this.brandColorForEveryone = info.brand_color_for_everyone;
		this.signInMessage = info.sign_in_message;
		this.passwordLoginEnabled = info.password_login_enabled;
		this.logoUrl = info.branding.logo ? brandingAssetUrl('logo', info.branding.logo) : null;
		this.faviconUrl = info.branding.favicon ? brandingAssetUrl('favicon', info.branding.favicon) : null;
		this.passwordResetAvailable = info.password_reset_available;
		this.registrationOpen = info.registration_open;
		this.passkeysAvailable = info.passkeys_available;
		this.officeEditingAvailable = info.office_editing_available;
		this.webdavEnabled = info.webdav_enabled;
		this.driveDownloadAllowed = info.drive_download_allowed;
		this.peopleDirectoryEnabled = info.people_directory_enabled;
		this.trashRetentionDays = info.trash_retention_days ?? null;
		this.announcementMessage = info.announcement_message;
		this.announcementLevel = info.announcement_level;
		this.applyFavicon();
	}

	rename(name: string) {
		this.name = name || DEFAULT_SITE_NAME;
	}

	setTimeZone(timeZone: string) {
		this.timeZone = timeZone;
		region.setInstanceTimeZone(timeZone);
	}

	private applyFavicon() {
		if (typeof document === 'undefined') return;
		let link = document.querySelector<HTMLLinkElement>('link[rel="icon"]');
		if (!link) {
			link = document.createElement('link');
			link.rel = 'icon';
			document.head.appendChild(link);
		}
		link.href = this.faviconUrl ?? DEFAULT_FAVICON;
		if (this.faviconUrl) {
			link.removeAttribute('type');
		} else {
			link.type = 'image/svg+xml';
		}
	}
}

export const site = new SiteStore();

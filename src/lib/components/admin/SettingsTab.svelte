<script lang="ts">
	import { onMount } from 'svelte';
	import { errorMessage } from '$lib/api/client';
	import { clearPreviews, fetchServerSettings, saveServerSettings, type GroupCreation, type MediaQuality, type PreviewTypes, type RegistrationMode, type ServerSettings, type TwoFactorRequirement, type VirusScanScope } from '$lib/api/admin';
	import VirusScannerStatus from './VirusScannerStatus.svelte';
	import MediaCompressionFields from './MediaCompressionFields.svelte';
	import PreviewTypeFields from './PreviewTypeFields.svelte';
	import AnnouncementFields from './AnnouncementFields.svelte';
	import BlockedFileTypesField from './BlockedFileTypesField.svelte';
	import { textToWholeNumber, wholeNumberText } from '$lib/bytes';
	import { site } from '$lib/stores/site.svelte';
	import { adminTabHref } from './admin-tabs';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import TimeZoneSelect from '$lib/components/ui/TimeZoneSelect.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	let loaded = $state<ServerSettings | null>(null);
	let timeZone = $state('');
	let groupCreation = $state<GroupCreation>('everyone');
	let retentionDays = $state('');
	let retentionCount = $state('');
	let allowPublicLinks = $state(true);
	let requireLinkPassword = $state(false);
	let maxLinkExpiry = $state('');
	let shareDownloadsPerHour = $state('300');
	let twoFactorRequirement = $state<TwoFactorRequirement>('admins');
	let registrationMode = $state<RegistrationMode>('invite_only');
	let compressImages = $state(false);
	let virusScanScope = $state<VirusScanScope>('all_uploads');
	let compressMedia = $state(false);
	let mediaQuality = $state<MediaQuality>('balanced');
	let maxMediaMegabytes = $state('4096');
	let imageQuality = $state('80');
	let previewsEnabled = $state(true);
	let contentSearchEnabled = $state(true);
	let allowDriveDownload = $state(true);
	let peopleDirectoryEnabled = $state(true);
	let previewTypes = $state<PreviewTypes>({
		photos: true,
		heif: true,
		raw: true,
		pdf: true,
		video: true,
		audio_covers: true,
		office: true
	});
	let maxPreviewSource = $state('64');
	let trashRetention = $state('30');
	let backupInterval = $state('off');
	let backupsToKeep = $state('7');
	let backupIncludesFiles = $state(false);
	let announcementMessage = $state('');
	let announcementLevel = $state<'info' | 'warning'>('info');
	let blockedFileTypes = $state('');
	let passwordMaxAge = $state('');
	let formError = $state('');
	let isSaving = $state(false);

	function fill(settings: ServerSettings) {
		loaded = settings;
		timeZone = settings.time_zone;
		groupCreation = settings.group_creation;
		retentionDays = wholeNumberText(settings.version_retention_days);
		retentionCount = wholeNumberText(settings.version_retention_count);
		allowPublicLinks = settings.allow_public_links;
		requireLinkPassword = settings.require_link_password;
		maxLinkExpiry = wholeNumberText(settings.max_link_expiry_days);
		shareDownloadsPerHour = wholeNumberText(settings.share_downloads_per_hour_per_ip);
		twoFactorRequirement = settings.two_factor_requirement;
		registrationMode = settings.registration_mode;
		compressImages = settings.compress_uploaded_images;
		virusScanScope = settings.virus_scan_scope;
		compressMedia = settings.compress_uploaded_media;
		mediaQuality = settings.media_quality;
		maxMediaMegabytes = String(settings.max_media_compress_megabytes);
		imageQuality = String(settings.image_quality_percent);
		previewsEnabled = settings.previews_enabled;
		contentSearchEnabled = settings.content_search_enabled;
		allowDriveDownload = settings.allow_drive_download;
		peopleDirectoryEnabled = settings.people_directory_enabled;
		previewTypes = { ...settings.preview_types };
		maxPreviewSource = String(settings.max_preview_source_megabytes);
		trashRetention = wholeNumberText(settings.trash_retention_days);
		backupInterval = settings.backup_interval_hours === null ? 'off' : String(settings.backup_interval_hours);
		backupsToKeep = String(settings.backups_to_keep);
		backupIncludesFiles = settings.backup_includes_files;
		announcementMessage = settings.announcement_message;
		announcementLevel = settings.announcement_level;
		blockedFileTypes = settings.blocked_file_extensions.join(', ');
		passwordMaxAge = wholeNumberText(settings.password_max_age_days);
	}

	onMount(async () => {
		try {
			fill(await fetchServerSettings());
		} catch (error) {
			formError = errorMessage(error);
		}
	});

	async function handleClearPreviews() {
		try {
			await clearPreviews();
			toasts.show('Previews are being cleared. They will be made again when files are viewed.');
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	function collect(): Partial<ServerSettings> | string {
		const days = textToWholeNumber(retentionDays);
		const count = textToWholeNumber(retentionCount);
		const expiry = textToWholeNumber(maxLinkExpiry);

		if (days === undefined || count === undefined) return 'Retention values must be whole numbers of at least 1';
		if (expiry === undefined) return 'Maximum link expiry must be a whole number of days';
		const downloadsPerHour = textToWholeNumber(shareDownloadsPerHour);
		if (downloadsPerHour === undefined) return 'Downloads per hour must be a whole number of at least 1';
		const previewLimit = textToWholeNumber(maxPreviewSource);
		if (!previewLimit) return 'Largest file to preview must be a whole number of megabytes';
		const trashDays = textToWholeNumber(trashRetention);
		if (trashDays === undefined) return 'Trash retention must be a whole number of days';
		const keepCount = textToWholeNumber(backupsToKeep);
		if (!keepCount) return 'Backups to keep must be a whole number of at least 1';
		const passwordAge = textToWholeNumber(passwordMaxAge);
		if (passwordAge === undefined) return 'Password age must be a whole number of days';
		const mediaLimit = textToWholeNumber(maxMediaMegabytes);
		if (!mediaLimit) return 'Largest video or audio file to compress must be a whole number of megabytes';

		return {
			time_zone: timeZone,
			group_creation: groupCreation,
			version_retention_days: days,
			version_retention_count: count,
			allow_public_links: allowPublicLinks,
			require_link_password: requireLinkPassword,
			max_link_expiry_days: expiry,
			share_downloads_per_hour_per_ip: downloadsPerHour,
			two_factor_requirement: twoFactorRequirement,
			previews_enabled: previewsEnabled,
			content_search_enabled: contentSearchEnabled,
			allow_drive_download: allowDriveDownload,
			people_directory_enabled: peopleDirectoryEnabled,
			preview_types: previewTypes,
			max_preview_source_megabytes: previewLimit,
			trash_retention_days: trashDays,
			backup_interval_hours: backupInterval === 'off' ? null : Number(backupInterval),
			backups_to_keep: keepCount,
			backup_includes_files: backupIncludesFiles,
			registration_mode: registrationMode,
			compress_uploaded_images: compressImages,
			virus_scan_scope: virusScanScope,
			compress_uploaded_media: compressMedia,
			media_quality: mediaQuality,
			max_media_compress_megabytes: mediaLimit,
			image_quality_percent: Number(imageQuality),
			password_max_age_days: passwordAge,
			announcement_message: announcementMessage,
			announcement_level: announcementLevel,
			blocked_file_extensions: blockedFileTypes
				.split(',')
				.map((extension) => extension.trim())
				.filter((extension) => extension !== '')
		};
	}

	async function handleSave(event: SubmitEvent) {
		event.preventDefault();
		const candidate = collect();
		if (typeof candidate === 'string') {
			formError = candidate;
			return;
		}
		isSaving = true;
		formError = '';
		try {
			const latest = await fetchServerSettings();
			const saved = await saveServerSettings({ ...latest, ...candidate });
			fill(saved);
			site.setTimeZone(saved.time_zone);
			site.reload();
			toasts.show('Settings saved');
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}
</script>

{#if !loaded && !formError}
	<div class="space-y-2">
		<Skeleton class="h-28 w-full rounded-md" />
		<Skeleton class="h-28 w-full rounded-md" />
	</div>
{:else}
	<form class="mx-auto max-w-2xl space-y-4" onsubmit={handleSave}>
		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">General</legend>
			<FormField
				label="Time zone"
				hint="Used to show dates and times, and for search filters like today. People can choose their own device time in Settings"
			>
				<TimeZoneSelect bind:value={timeZone} emptyLabel="Not set (each device uses its own)" />
			</FormField>
			<p class="text-[12px] text-ink-faint">
				Site name, logo and colors are on the
				<a href={adminTabHref('branding')} class="text-accent hover:underline">Branding</a> page. Default quotas
				and the max upload size are on the
				<a href={adminTabHref('storage')} class="text-accent hover:underline">Storage</a> page.
			</p>
		</fieldset>

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Announcement</legend>
			<AnnouncementFields bind:message={announcementMessage} bind:level={announcementLevel} />
		</fieldset>

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Security</legend>
			<FormField label="Who can create an account" hint="Admins can always add people or send invites from Users">
				<select bind:value={registrationMode} class={INPUT_CLASS}>
					<option value="invite_only">Only people with an invite</option>
					<option value="open">Anyone who can reach this server</option>
				</select>
			</FormField>
			<FormField
				label="Require two-step sign-in"
				hint="People it applies to must set up an authenticator app before they can use their files"
			>
				<select bind:value={twoFactorRequirement} class={INPUT_CLASS}>
					<option value="admins">Admins only</option>
					<option value="everyone">Everyone</option>
					<option value="nobody">Nobody (optional for all)</option>
				</select>
			</FormField>
			<FormField
				label="Passwords expire after (days)"
				hint="People must choose a new password once theirs is this old. Empty means passwords never expire. Accounts that only sign in with a provider are not affected"
			>
				<input inputmode="numeric" placeholder="Never" bind:value={passwordMaxAge} class="{INPUT_CLASS} sm:w-60" />
			</FormField>
		</fieldset>

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Uploads</legend>
			<BlockedFileTypesField bind:value={blockedFileTypes} />
		</fieldset>

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Virus scanning</legend>
			<VirusScannerStatus />
			<FormField label="Scan" hint="Uploads through share links are always scanned when a scanner is set up">
				<select bind:value={virusScanScope} class={INPUT_CLASS}>
					<option value="all_uploads">Every upload</option>
					<option value="public_links_only">Only uploads through share links</option>
				</select>
			</FormField>
		</fieldset>

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Image compression</legend>
			<label class="flex items-start gap-2">
				<input type="checkbox" bind:checked={compressImages} class="mt-0.5 accent-accent" />
				<span>
					<span class="block">Compress uploaded photos and images</span>
					<span class="block text-[11px] text-ink-faint">
						JPEG photos are saved again at the quality below and PNG images are packed more tightly. The smaller copy replaces the
						original only when it saves space.
					</span>
				</span>
			</label>
			<FormField label="JPEG quality" hint="Lower is smaller but loses more detail. 80% is hard to tell apart from the original.">
				<select bind:value={imageQuality} disabled={!compressImages} class="{INPUT_CLASS} sm:w-60">
					{#each [95, 90, 85, 80, 75, 70, 60, 50, 40] as percent (percent)}
						<option value={String(percent)}>{percent}%{percent === 80 ? ' (recommended)' : ''}</option>
					{/each}
				</select>
			</FormField>
		</fieldset>

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Video and audio compression</legend>
			<MediaCompressionFields bind:isEnabled={compressMedia} bind:quality={mediaQuality} bind:maxMegabytes={maxMediaMegabytes} />
		</fieldset>

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Previews</legend>
			<label class="flex items-center gap-2">
				<input type="checkbox" bind:checked={previewsEnabled} class="accent-accent" />
				Make thumbnails and previews on the server
			</label>
			<PreviewTypeFields bind:types={previewTypes} disabled={!previewsEnabled} />
			<div class="flex flex-wrap items-end gap-2.5">
				<FormField label="Largest file to preview (MB)" hint="Bigger files show an icon instead">
					<input inputmode="numeric" bind:value={maxPreviewSource} class="{INPUT_CLASS} w-40" />
				</FormField>
				<Button onclick={handleClearPreviews}>Clear all previews</Button>
			</div>
			<label class="flex items-start gap-2">
				<input type="checkbox" bind:checked={contentSearchEnabled} class="mt-0.5 accent-accent" />
				<span>
					<span class="block">Search the text inside files</span>
					<span class="block text-[11px] text-ink-faint">
						Reads text, PDF, Word, Excel, PowerPoint and OpenDocument files in the background. Uses more disk space.
						Rebuild the search index under Maintenance to start over.
					</span>
				</span>
			</label>
		</fieldset>

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Sharing</legend>
			<label class="flex items-start gap-2">
				<input type="checkbox" bind:checked={allowDriveDownload} class="mt-0.5 accent-accent" />
				<span>
					<span class="block">Allow people to download their whole drive</span>
					<span class="block text-[11px] text-ink-faint">Adds a "Download your drive" button to Settings, Storage. Single files and folders can always be downloaded.</span>
				</span>
			</label>
			<label class="flex items-start gap-2">
				<input type="checkbox" bind:checked={peopleDirectoryEnabled} class="mt-0.5 accent-accent" />
				<span>
					<span class="block">Show a list of people when sharing</span>
					<span class="block text-[11px] text-ink-faint">When off, people type a full email address to share and cannot see who else has an account. Admins always see the list.</span>
				</span>
			</label>
			<label class="flex items-center gap-2">
				<input type="checkbox" bind:checked={allowPublicLinks} class="accent-accent" />
				Allow public share links
			</label>
			<label class="flex items-center gap-2 {allowPublicLinks ? '' : 'opacity-50'}">
				<input type="checkbox" bind:checked={requireLinkPassword} disabled={!allowPublicLinks} class="accent-accent" />
				Require a password on every link
			</label>
			<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
				<FormField label="Maximum link expiry (days)" hint="Empty lets links last forever">
					<input inputmode="numeric" placeholder="No maximum" bind:value={maxLinkExpiry} class={INPUT_CLASS} />
				</FormField>
				<FormField label="Link downloads per hour" hint="Per visitor IP address, across all links. Empty means no limit">
					<input inputmode="numeric" placeholder="No limit" bind:value={shareDownloadsPerHour} class={INPUT_CLASS} />
				</FormField>
				<FormField label="Who can create groups">
					<select bind:value={groupCreation} class={INPUT_CLASS}>
						<option value="everyone">Everyone</option>
						<option value="admins_only">Admins only</option>
					</select>
				</FormField>
			</div>
		</fieldset>

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Version history</legend>
			<p class="text-xs text-ink-faint">
				Old versions are removed when either limit is reached. The current version and versions kept forever are never removed.
			</p>
			<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
				<FormField label="Keep versions for (days)" hint="Empty means no age limit">
					<input inputmode="numeric" placeholder="Forever" bind:value={retentionDays} class={INPUT_CLASS} />
				</FormField>
				<FormField label="Keep at most (versions per file)" hint="Empty means no count limit">
					<input inputmode="numeric" placeholder="Unlimited" bind:value={retentionCount} class={INPUT_CLASS} />
				</FormField>
			</div>
		</fieldset>

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Trash</legend>
			<FormField label="Delete items from the trash after (days)" hint="Checked every hour. Empty keeps items until people empty their trash">
				<input inputmode="numeric" placeholder="Never" bind:value={trashRetention} class="{INPUT_CLASS} sm:w-60" />
			</FormField>
		</fieldset>

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Backups</legend>
			<p class="text-xs text-ink-faint">
				Scheduled backups go to the backups folder (set with ZULUDRIVE_BACKUP_DIR). The database is also backed up automatically before every upgrade.
			</p>
			<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
				<FormField label="Back up every">
					<select bind:value={backupInterval} class={INPUT_CLASS}>
						<option value="off">Never (off)</option>
						<option value="6">6 hours</option>
						<option value="12">12 hours</option>
						<option value="24">Day</option>
						<option value="168">Week</option>
					</select>
				</FormField>
				<FormField label="Backups to keep" hint="Older ones are deleted">
					<input inputmode="numeric" bind:value={backupsToKeep} class={INPUT_CLASS} />
				</FormField>
			</div>
			<label class="flex items-center gap-2">
				<input type="checkbox" bind:checked={backupIncludesFiles} class="accent-accent" />
				Include stored files (uses as much space as all files each time)
			</label>
		</fieldset>

		{#if formError}
			<FormError message={formError} />
		{/if}

		<div class="flex justify-end gap-2">
			<Button onclick={() => loaded && fill(loaded)} disabled={isSaving}>Reset</Button>
			<Button type="submit" variant="primary" disabled={isSaving}>
				{isSaving ? 'Saving...' : 'Save settings'}
			</Button>
		</div>
	</form>
{/if}

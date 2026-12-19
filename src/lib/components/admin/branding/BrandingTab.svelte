<script lang="ts">
	import { onMount } from 'svelte';
	import { errorMessage } from '$lib/api/client';
	import { fetchServerSettings, saveServerSettings, type ServerSettings } from '$lib/api/admin';
	import { removeBrandingAsset, uploadBrandingAsset } from '$lib/api/admin-configuration';
	import type { BrandingAsset } from '$lib/api/site';
	import { site } from '$lib/stores/site.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import ColorPicker from '$lib/components/ColorPicker.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import BrandingPreview from './BrandingPreview.svelte';
	import ImageAssetField from './ImageAssetField.svelte';

	const MAX_MESSAGE_CHARACTERS = 500;

	let saved = $state<ServerSettings | null>(null);
	let siteName = $state('');
	let brandColor = $state('indigo');
	let brandColorForEveryone = $state(false);
	let signInMessage = $state('');
	let formError = $state('');
	let isSaving = $state(false);
	let busyAsset = $state<BrandingAsset | null>(null);

	function fill(settings: ServerSettings) {
		saved = settings;
		siteName = settings.site_name;
		brandColor = settings.brand_color;
		brandColorForEveryone = settings.brand_color_for_everyone;
		signInMessage = settings.sign_in_message;
	}

	onMount(async () => {
		try {
			fill(await fetchServerSettings());
		} catch (error) {
			formError = errorMessage(error);
		}
	});

	async function handleSave(event: SubmitEvent) {
		event.preventDefault();
		isSaving = true;
		formError = '';
		try {
			const latest = await fetchServerSettings();
			fill(
				await saveServerSettings({
					...latest,
					site_name: siteName,
					brand_color: brandColor,
					brand_color_for_everyone: brandColorForEveryone,
					sign_in_message: signInMessage
				})
			);
			await site.reload();
			toasts.show('Branding saved');
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}

	async function changeAsset(asset: BrandingAsset, file: File | null) {
		busyAsset = asset;
		try {
			if (file) {
				await uploadBrandingAsset(asset, file);
			} else {
				await removeBrandingAsset(asset);
			}
			await site.reload();
			toasts.show(file ? 'Image saved' : 'Image removed');
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			busyAsset = null;
		}
	}
</script>

{#if !saved && !formError}
	<div class="grid gap-4 lg:grid-cols-[minmax(0,1fr)_18rem]">
		<Skeleton class="h-96 rounded-md" />
		<Skeleton class="h-72 rounded-md" />
	</div>
{:else}
	<div class="grid items-start gap-4 lg:grid-cols-[minmax(0,1fr)_18rem]">
		<div class="space-y-4">
			<section class="space-y-3 rounded-md border border-line bg-surface p-4 sm:p-5">
				<h2 class="text-xs font-semibold">Images</h2>
				<ImageAssetField
					label="Logo"
					hint="Shown in the sidebar and on sign-in and share pages. PNG with a clear background works best"
					imageUrl={site.logoUrl}
					isBusy={busyAsset === 'logo'}
					previewClass="max-h-10 max-w-12"
					onupload={(file) => changeAsset('logo', file)}
					onremove={() => changeAsset('logo', null)}
				/>
				<ImageAssetField
					label="Favicon"
					hint="The small icon in browser tabs. A square image of at least 64 px"
					imageUrl={site.faviconUrl}
					isBusy={busyAsset === 'favicon'}
					previewClass="size-8"
					onupload={(file) => changeAsset('favicon', file)}
					onremove={() => changeAsset('favicon', null)}
				/>
			</section>

			<form class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5" onsubmit={handleSave}>
				<h2 class="text-xs font-semibold">Name and colors</h2>
				<FormField label="Site name" hint="Shown under the logo on sign-in pages and in emails">
					<input bind:value={siteName} class={INPUT_CLASS} maxlength="60" />
				</FormField>
				<div>
					<p class="mb-1.5 text-xs font-medium text-ink-muted">Brand color</p>
					<ColorPicker value={brandColor} onchange={(color) => (brandColor = color ?? 'indigo')} />
					<p class="mt-1.5 text-[11px] text-ink-faint">
						Used in emails, on the sign-in page, and as the accent color for everyone who keeps "Site color" (the default) in
						Settings, Appearance. Tick the box below to use it for everyone.
					</p>
				</div>
				<label class="flex items-start gap-2">
					<input type="checkbox" bind:checked={brandColorForEveryone} class="mt-0.5 accent-accent" />
					<span>
						Use the brand color as the accent color for everyone
						<span class="block text-[11px] text-ink-faint">People can no longer pick their own accent color in Settings</span>
					</span>
				</label>
				<FormField label="Message on the sign-in page" hint="Plain text, up to {MAX_MESSAGE_CHARACTERS} characters. Leave empty for none">
					<textarea
						bind:value={signInMessage}
						maxlength={MAX_MESSAGE_CHARACTERS}
						rows="3"
						placeholder="For example: Use your company account. Ask IT if you need help."
						class="{INPUT_CLASS} h-auto py-1.5"
					></textarea>
				</FormField>

				{#if formError}
					<FormError message={formError} />
				{/if}

				<div class="flex justify-end">
					<Button type="submit" variant="primary" disabled={isSaving}>
						{isSaving ? 'Saving...' : 'Save branding'}
					</Button>
				</div>
			</form>
		</div>

		<div class="lg:sticky lg:top-4">
			<BrandingPreview {siteName} {brandColor} logoUrl={site.logoUrl} {signInMessage} />
		</div>
	</div>
{/if}

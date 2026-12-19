<script lang="ts">
	import IconSignIn from '~icons/ph/sign-in';
	import { swatch } from '$lib/groups/appearance';
	import Logo from '$lib/components/Logo.svelte';

	type Props = {
		siteName: string;
		brandColor: string;
		logoUrl: string | null;
		signInMessage: string;
	};

	let { siteName, brandColor, logoUrl, signInMessage }: Props = $props();

	const DEFAULT_SITE_NAME = 'ZuluDrive';
	const accentHex = $derived(swatch(brandColor));
	const shownName = $derived(siteName.trim() && siteName.trim() !== DEFAULT_SITE_NAME ? siteName.trim() : '');
</script>

<div class="rounded-md border border-line bg-sidebar p-4" aria-label="Sign-in page preview">
	<p class="mb-3 text-[11px] font-medium tracking-wide text-ink-faint uppercase">Sign-in page preview</p>
	<div class="mx-auto w-full max-w-64">
		<div class="mb-3 flex flex-col items-center gap-1.5" style="--accent: {accentHex}; --color-accent: {accentHex}">
			<Logo size="medium" imageUrl={logoUrl} />
			{#if shownName}
				<p class="text-[12px] font-medium text-ink-muted">{shownName}</p>
			{/if}
		</div>
		<div class="rounded-md border border-line bg-surface p-3 shadow-menu">
			<p class="mb-2 text-[13px] font-semibold">Sign in</p>
			{#if signInMessage.trim()}
				<p class="mb-2 rounded-sm bg-subtle px-2 py-1.5 text-[11px] whitespace-pre-line text-ink-muted">{signInMessage.trim()}</p>
			{/if}
			<div class="mb-1.5 h-6 rounded-sm border border-line-strong bg-field"></div>
			<div class="mb-2 h-6 rounded-sm border border-line-strong bg-field"></div>
			<div
				class="flex h-6 items-center justify-center gap-1 rounded-sm text-[11px] font-medium text-white"
				style="background-color: {accentHex}"
			>
				<IconSignIn class="size-3.5" />
				Sign in
			</div>
		</div>
	</div>
</div>

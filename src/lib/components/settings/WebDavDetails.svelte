<script lang="ts">
	import IconCopy from '~icons/ph/copy';
	import IconGlobe from '~icons/ph/globe';

	type Props = {
		username: string;
		oncopy: (text: string, label: string) => void;
	};

	let { username, oncopy }: Props = $props();

	const address = `${window.location.origin}/dav/`;
</script>

<section aria-label="WebDAV">
	<h3 class="mb-1.5 flex items-center gap-1.5 text-xs font-semibold"><IconGlobe class="size-4 text-ink-faint" /> WebDAV</h3>
	<dl class="grid grid-cols-1 gap-x-6 gap-y-2 rounded-md bg-field p-3 sm:grid-cols-3">
		<div class="sm:col-span-2">
			<dt class="text-[11px] text-ink-faint">Address</dt>
			<dd class="flex items-center gap-2">
				<code class="min-w-0 flex-1 truncate font-mono text-[12px]">{address}</code>
				<button type="button" class="rounded-sm p-1 text-ink-faint hover:bg-subtle hover:text-ink" aria-label="Copy address" onclick={() => oncopy(address, 'Address')}>
					<IconCopy class="size-4" />
				</button>
			</dd>
		</div>
		<div>
			<dt class="text-[11px] text-ink-faint">Username</dt>
			<dd class="truncate font-mono text-[12px]">{username}</dd>
		</div>
	</dl>
	<p class="mt-1.5 text-xs text-ink-faint">
		Connect from Finder (Go, Connect to Server), Windows Explorer (Map network drive), GNOME Files or any WebDAV app. Use an app
		password when you have two-step sign-in. Deleting a file moves it to the trash.
	</p>
</section>

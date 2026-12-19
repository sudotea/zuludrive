<script lang="ts">
	import type { LiveMember } from '$lib/live/connection';
	import UserAvatar from '$lib/components/UserAvatar.svelte';

	let { people }: { people: LiveMember[] } = $props();

	const MAX_SHOWN = 4;

	const uniquePeople = $derived(
		people.filter((person, index) => people.findIndex((other) => other.user_id === person.user_id) === index)
	);
	const shown = $derived(uniquePeople.slice(0, MAX_SHOWN));
	const hiddenCount = $derived(uniquePeople.length - shown.length);
	const summary = $derived(uniquePeople.map((person) => person.name).join(', '));
</script>

{#if uniquePeople.length > 0}
	<div class="flex items-center" title="Also here: {summary}" aria-label="Also here: {summary}">
		{#each shown as person (person.user_id)}
			<span class="-ml-1.5 rounded-full ring-2 ring-canvas first:ml-0">
				<UserAvatar name={person.name} avatarUrl={person.avatar_url} size="tiny" />
			</span>
		{/each}
		{#if hiddenCount > 0}
			<span class="ml-1 font-mono text-[10px] text-ink-faint">+{hiddenCount}</span>
		{/if}
	</div>
{/if}

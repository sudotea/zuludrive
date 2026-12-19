<script lang="ts" module>
	export type ShareTarget =
		| { kind: 'user'; email: string; name: string }
		| { kind: 'group'; id: string; name: string };
</script>

<script lang="ts">
	import IconUsers from '~icons/ph/users-three';
	import { searchPeople, type Group, type Person } from '$lib/api/people';
	import { session } from '$lib/stores/session.svelte';
	import { site } from '$lib/stores/site.svelte';
	import UserAvatar from '$lib/components/UserAvatar.svelte';

	type Candidate = { key: string; target: ShareTarget; label: string; detail: string; avatarUrl: string | null };

	type Props = {
		text: string;
		groups: Group[];
		onpick: (target: ShareTarget) => void;
	};

	let { text = $bindable(), groups, onpick }: Props = $props();

	const SEARCH_DELAY_MS = 200;
	const listId = $props.id();

	let people = $state<Person[]>([]);
	let isOpen = $state(false);
	let highlighted = $state(-1);

	const query = $derived(text.trim().toLowerCase());
	const canListPeople = $derived(site.peopleDirectoryEnabled || session.user?.is_admin === true);
	const candidates = $derived.by<Candidate[]>(() => {
		const personCandidates = people.map((person) => ({
			key: `user:${person.id}`,
			target: { kind: 'user', email: person.email, name: person.name || person.email } as ShareTarget,
			label: person.name || person.email,
			detail: person.email,
			avatarUrl: person.avatar_url
		}));
		const groupCandidates = groups
			.filter((group) => !query || group.name.toLowerCase().includes(query))
			.map((group) => ({
				key: `group:${group.id}`,
				target: { kind: 'group', id: group.id, name: group.name } as ShareTarget,
				label: group.name,
				detail: `Group, ${group.member_count} ${group.member_count === 1 ? 'member' : 'members'}`,
				avatarUrl: null
			}));
		return [...personCandidates, ...groupCandidates];
	});

	$effect(() => {
		const current = query;
		highlighted = -1;
		if (!canListPeople) {
			people = [];
			return;
		}
		if (!isOpen) return;
		const timer = setTimeout(
			async () => {
				try {
					people = await searchPeople(current);
				} catch {
					people = [];
				}
			},
			current ? SEARCH_DELAY_MS : 0
		);
		return () => clearTimeout(timer);
	});

	function choose(candidate: Candidate) {
		text = candidate.target.kind === 'user' ? candidate.target.email : candidate.target.name;
		isOpen = false;
		onpick(candidate.target);
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'ArrowDown') {
			event.preventDefault();
			isOpen = true;
			highlighted = Math.min(highlighted + 1, candidates.length - 1);
		} else if (event.key === 'ArrowUp') {
			event.preventDefault();
			highlighted = Math.max(highlighted - 1, -1);
		} else if (event.key === 'Enter' && isOpen && candidates[highlighted]) {
			event.preventDefault();
			choose(candidates[highlighted]);
		} else if (event.key === 'Escape') {
			isOpen = false;
		}
	}
</script>

<div class="relative min-w-0 flex-1">
	<input
		bind:value={text}
		type="text"
		role="combobox"
		autocomplete="off"
		placeholder={canListPeople ? 'Pick a person or group, or type an email' : 'Type an email address, or pick a group'}
		aria-label="Person or group to share with"
		aria-expanded={isOpen && candidates.length > 0}
		aria-controls={listId}
		class="h-8 w-full rounded-md border border-line-strong bg-field px-2.5 text-ink outline-none placeholder:text-ink-faint focus:border-accent focus:bg-surface focus:ring-2 focus:ring-accent-soft"
		onfocus={() => (isOpen = true)}
		oninput={() => (isOpen = true)}
		onblur={() => (isOpen = false)}
		onkeydown={handleKeydown}
	/>
	{#if isOpen && candidates.length > 0}
		<ul id={listId} role="listbox" class="absolute top-full right-0 left-0 z-30 mt-1 max-h-64 overflow-y-auto rounded-md border border-line bg-surface p-1 shadow-menu">
			{#each candidates as candidate, index (candidate.key)}
				<li>
					<button
						type="button"
						role="option"
						aria-selected={index === highlighted}
						class="flex w-full items-center gap-2.5 rounded-sm px-2 py-1.5 text-left {index === highlighted ? 'bg-subtle' : 'hover:bg-subtle'}"
						onmousedown={(event) => event.preventDefault()}
						onmouseenter={() => (highlighted = index)}
						onclick={() => choose(candidate)}
					>
						{#if candidate.target.kind === 'group'}
							<span class="flex size-6 shrink-0 items-center justify-center rounded-full bg-subtle text-ink-muted">
								<IconUsers class="size-3.5" />
							</span>
						{:else}
							<UserAvatar name={candidate.label} avatarUrl={candidate.avatarUrl} />
						{/if}
						<span class="min-w-0 flex-1">
							<span class="block truncate text-[13px]">{candidate.label}</span>
							<span class="block truncate text-[11px] text-ink-faint">{candidate.detail}</span>
						</span>
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</div>

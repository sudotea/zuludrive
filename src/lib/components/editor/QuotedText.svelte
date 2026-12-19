<script lang="ts">
	type Tone = 'comment' | 'removed' | 'added';

	let { text, tone }: { text: string; tone: Tone } = $props();

	const TONE_CLASSES: Record<Tone, string> = {
		comment: 'border-yellow-500/70 bg-yellow-400/10 text-ink-muted',
		removed: 'border-danger/60 bg-danger-soft text-danger line-through',
		added: 'border-success/60 bg-success/10 text-success'
	};
</script>

<p class="line-clamp-3 border-l-2 px-2 py-0.5 font-mono text-[11px] whitespace-pre-wrap break-words {TONE_CLASSES[tone]}">
	{text}
</p>

<script lang="ts">
	let {
		onready,
		class: className = ''
	}: { onready: (frameDocument: Document) => void; class?: string } = $props();

	const BASE_STYLES = `
		body { margin: 0; padding: 16px; font: 13px/1.5 system-ui, sans-serif; color: #111827; background: #ffffff; }
		table { border-collapse: collapse; font-size: 12px; }
		td, th { border: 1px solid #e1e4ea; padding: 3px 8px; white-space: nowrap; vertical-align: top; }
		tr:first-child td { background: #f6f7f9; font-weight: 600; }
		a { pointer-events: none; color: inherit; }
	`;

	function handleLoad(event: Event) {
		const frame = event.currentTarget as HTMLIFrameElement;
		const frameDocument = frame.contentDocument;
		if (!frameDocument) return;
		const style = frameDocument.createElement('style');
		style.textContent = BASE_STYLES;
		frameDocument.head.append(style);
		onready(frameDocument);
	}
</script>

<iframe
	title="Document preview"
	sandbox="allow-same-origin"
	srcdoc="<!DOCTYPE html><html><head><meta charset='utf-8'></head><body></body></html>"
	class="size-full rounded-md bg-white {className}"
	onload={handleLoad}
></iframe>

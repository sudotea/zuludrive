<script lang="ts">
	import { resolveDriveImages } from '$lib/files/drive-images';

	let { text }: { text: string } = $props();

	const RENDER_DELAY_MS = 250;
	const PREVIEW_STYLES = `
		body { margin: 0; padding: 20px 24px; font: 15px/1.65 system-ui, sans-serif; color: #111827; background: #fff; }
		h1, h2, h3 { line-height: 1.25; margin: 1.4em 0 .5em; }
		h1 { font-size: 1.8em; } h2 { font-size: 1.4em; } h3 { font-size: 1.15em; }
		p, ul, ol, blockquote, pre, table { margin: 0 0 1em; }
		code { font-family: ui-monospace, monospace; font-size: .9em; background: #f1f3f6; padding: .1em .35em; border-radius: 3px; }
		pre { background: #f6f7f9; padding: 12px 14px; border-radius: 4px; overflow: auto; }
		pre code { background: none; padding: 0; }
		blockquote { color: #4b5563; padding-left: 12px; margin-left: 0; border-left: 3px solid #d4d8de; }
		table { border-collapse: collapse; } td, th { border: 1px solid #dfe2e8; padding: 4px 10px; }
		img { max-width: 100%; } a { color: #4f46e5; } hr { border: none; height: 1px; background: #dfe2e8; }
		math { font-size: 1.1em; } math[display="block"] { margin: 1em 0; overflow-x: auto; }
		del { color: #6b7280; } li:has(> input[type="checkbox"]) { list-style: none; margin-left: -1.2em; }
	`;

	let html = $state('');
	let renderCount = 0;
	let renderer: Promise<(source: string) => Promise<string>> | null = null;

	function loadRenderer(): Promise<(source: string) => Promise<string>> {
		renderer ??= Promise.all([import('marked'), import('marked-katex-extension'), import('dompurify')]).then(
			([{ Marked }, { default: markedKatex }, { default: DOMPurify }]) => {
				const markdown = new Marked({ gfm: true }, markedKatex({ throwOnError: false, output: 'mathml', nonStandard: true }));
				return async (source: string) =>
					DOMPurify.sanitize(await markdown.parse(source), { FORBID_TAGS: ['style', 'form', 'input', 'button'] });
			}
		);
		return renderer;
	}

	$effect(() => {
		const source = text;
		const timer = setTimeout(async () => {
			renderCount += 1;
			const thisRender = renderCount;
			const render = await loadRenderer();
			const rendered = await resolveDriveImages(await render(source));
			if (thisRender === renderCount) html = rendered;
		}, RENDER_DELAY_MS);
		return () => clearTimeout(timer);
	});

	const document = $derived(
		`<!DOCTYPE html><html><head><meta charset="utf-8"><base target="_blank"><style>${PREVIEW_STYLES}</style></head><body>${html}</body></html>`
	);
</script>

<iframe title="Markdown preview" sandbox="allow-popups allow-popups-to-escape-sandbox" srcdoc={document} class="size-full bg-white"></iframe>

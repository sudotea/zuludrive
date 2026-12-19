let renderer: Promise<(source: string) => string> | null = null;

function loadRenderer(): Promise<(source: string) => string> {
	renderer ??= Promise.all([import('marked'), import('dompurify')]).then(([{ Marked }, { default: DOMPurify }]) => {
		const markdown = new Marked({ gfm: true, breaks: true, async: false });
		return (source: string) =>
			DOMPurify.sanitize(markdown.parse(source) as string, {
				ALLOWED_TAGS: ['a', 'b', 'strong', 'i', 'em', 'code', 'br', 'p', 'ul', 'ol', 'li', 'del'],
				ALLOWED_ATTR: ['href', 'title']
			});
	});
	return renderer;
}

export async function renderShortMarkdown(source: string): Promise<string> {
	const render = await loadRenderer();
	return render(source);
}

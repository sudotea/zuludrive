const LANGUAGE_BY_EXTENSION: Record<string, string> = {
	rs: 'rust',
	js: 'javascript',
	mjs: 'javascript',
	cjs: 'javascript',
	jsx: 'jsx',
	ts: 'typescript',
	tsx: 'tsx',
	py: 'python',
	go: 'go',
	java: 'java',
	kt: 'kotlin',
	swift: 'swift',
	c: 'c',
	h: 'c',
	cpp: 'cpp',
	hpp: 'cpp',
	cs: 'csharp',
	rb: 'ruby',
	php: 'php',
	sh: 'bash',
	bash: 'bash',
	zsh: 'bash',
	ps1: 'powershell',
	svelte: 'svelte',
	vue: 'vue',
	html: 'html',
	htm: 'html',
	css: 'css',
	scss: 'scss',
	json: 'json',
	yaml: 'yaml',
	yml: 'yaml',
	toml: 'toml',
	xml: 'xml',
	sql: 'sql',
	lua: 'lua',
	dart: 'dart',
	zig: 'zig',
	md: 'markdown',
	markdown: 'markdown',
	ini: 'ini',
	conf: 'ini',
	cfg: 'ini'
};

export const MAX_HIGHLIGHT_BYTES = 200 * 1024;

export function languageForFile(fileName: string): string | null {
	const extension = fileName.split('.').pop()?.toLowerCase() ?? '';
	return LANGUAGE_BY_EXTENSION[extension] ?? null;
}

export async function highlightCode(code: string, language: string): Promise<string> {
	const { codeToHtml } = await import('shiki');
	return codeToHtml(code, {
		lang: language,
		themes: { light: 'github-light', dark: 'github-dark' },
		defaultColor: false
	});
}

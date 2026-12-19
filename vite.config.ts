import { sveltekit } from '@sveltejs/kit/vite';
import tailwindcss from '@tailwindcss/vite';
import Icons from 'unplugin-icons/vite';
import { cpSync, existsSync } from 'node:fs';
import { defineConfig, loadEnv, type Plugin } from 'vite';

const DEFAULT_BACKEND_URL = 'http://localhost:8080';
const EXCALIDRAW_FONTS_SOURCE = 'node_modules/@excalidraw/excalidraw/dist/prod/fonts';
const EXCALIDRAW_FONTS_TARGET = 'static/excalidraw/fonts';

function excalidrawFonts(): Plugin {
	return {
		name: 'zuludrive-excalidraw-fonts',
		buildStart() {
			if (existsSync(EXCALIDRAW_FONTS_SOURCE)) {
				cpSync(EXCALIDRAW_FONTS_SOURCE, EXCALIDRAW_FONTS_TARGET, { recursive: true });
			}
		}
	};
}

export default defineConfig(({ mode }) => {
	const environment = loadEnv(mode, '.', 'ZULUDRIVE_');
	const backendUrl = environment.ZULUDRIVE_BACKEND_URL || DEFAULT_BACKEND_URL;

	return {
		plugins: [excalidrawFonts(), tailwindcss(), sveltekit(), Icons({ compiler: 'svelte' })],
		server: {
			port: 5173,
			strictPort: true,
			proxy: {
				'/api': { target: backendUrl, ws: true },
				'/healthz': backendUrl
			}
		}
	};
});

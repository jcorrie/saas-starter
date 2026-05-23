import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	plugins: [sveltekit()],
	server: {
		port: 3000,
		strictPort: false,
		open: '.',
		fs: {
			allow: ['./static/custom_functions', './static/wasm', './static/commands']
		}
	},
	preview: {
		port: 3000,
		strictPort: false,
		open: '.'
	}
});

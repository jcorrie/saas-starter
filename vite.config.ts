import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';
// import mkcert from "vite-plugin-mkcert"
import * as devCerts from 'office-addin-dev-certs';

async function getHttpsOptions() {
	const httpsOptions = await devCerts.getHttpsServerOptions();
	return {
		ca: httpsOptions.ca,
		key: httpsOptions.key,
		cert: httpsOptions.cert
	};
}

export default defineConfig({
	plugins: [
		sveltekit(),
		{
			name: 'watch-wasm',
			configureServer(server) {
				server.watcher.add('./static/wasm/pkg/**');
				server.watcher.on('change', (path) => {
					if (path.includes('static/wasm/pkg')) {
						server.ws.send({ type: 'full-reload' });
					}
				});
			}
		}
	],
	server: {
		watch: {
			ignored: ['!**/pkg/**', '!**/src/lib/wasm/**']
		},
		https: await getHttpsOptions(),
		port: 3000,
		strictPort: false,
		open: '.',
		fs: {
			allow: ['./static/custom_functions', './static/wasm', './static/commands']
		}
	},
	preview: {
		https: await getHttpsOptions(),
		port: 3000,
		strictPort: false,
		open: '.'
	}
});

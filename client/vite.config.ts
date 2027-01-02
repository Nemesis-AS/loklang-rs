import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig, loadEnv } from 'vite';

export default defineConfig(({ mode }) => ({
	server: {
		proxy: {
			'/api/v1': loadEnv(mode, '.', 'LOKLANG_').LOKLANG_DEV_TARGET ?? 'http://127.0.0.1:8080'
		}
	},
	plugins: [
		sveltekit({
			adapter: adapter({
				pages: '../static',
				assets: '../static',
				fallback: 'index.html'
			})
		})
	]
}));

import { createApi } from '#lib/api/client.js';

import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent, depends }) => {
	await parent();
	depends('loklang:library');
	try {
		const tracks = await createApi(fetch).getTracks();

		return {
			success: true,
			tracks
		};
	} catch (err) {
		console.error('An error occurred while fetching tracks!\n', err);
		return {
			success: false,
			message: 'An error occurred while loading tracks...'
		};
	}
};

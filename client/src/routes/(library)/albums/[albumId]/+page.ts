import { createApi } from '#lib/api/client.js';

import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent, depends, params }) => {
	await parent();
	depends('loklang:library');
	try {
		const album = await createApi(fetch).getAlbum(params.albumId);

		if (!album) {
			return {
				success: false,
				message: 'Album not found'
			};
		}

		return {
			success: true,
			album
		};
	} catch (err) {
		console.error('An error occurred while fetching album!\n', err);
		return {
			success: false,
			message: 'An error occurred while loading album...'
		};
	}
};

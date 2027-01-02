import { createApi } from '#lib/api/client.js';

import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent, depends, params }) => {
	await parent();
	depends('loklang:library');
	try {
		const playlist = await createApi(fetch).getPlaylist(params.id);

		if (!playlist) {
			return {
				success: false,
				message: 'Playlist not found'
			};
		}

		return {
			success: true,
			playlist
		};
	} catch (err) {
		console.error('An error occurred while fetching playlist!\n', err);
		return {
			success: false,
			message: 'An error occurred while loading playlist...'
		};
	}
};

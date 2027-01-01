export const ssr = false;

import { createApi } from '#lib';
import type { LayoutLoad } from './$types';

export const load: LayoutLoad = async ({ fetch }) => {
	try {
		const playlists = await createApi(fetch).getPlaylists();

		return {
			success: true,
			playlists
		};
	} catch (error) {
		console.error('An error occurred while fetching playlists: ', error);
		return {
			success: false,
			message: 'An error occurred while fetching playlists...'
		};
	}
};

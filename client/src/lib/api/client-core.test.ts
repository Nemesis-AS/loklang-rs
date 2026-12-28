import { describe, expect, it, vi } from 'vitest';

import { ApiError, createApiWithBase } from './client-core.js';
import type { AlbumRes, ArtistRes, TrackRes } from './types.js';

const baseUrl = 'http://api.test/api/v1/';

const track: TrackRes = {
	id: 'track-1',
	isrc: 'USRC17607839',
	filepath: '/music/track.flac',
	title: 'Track One',
	duration: 183,
	rating: null,
	album_id: 'album-1',
	picture_id: 'picture-1',
	instrumental: false,
	track_number: 1,
	disc_number: 1,
	checksum: 'abc123',
	artists: ['Artist One', 'Artist Two'],
	album: 'Album One'
};

const album: AlbumRes = {
	id: 'album-1',
	title: 'Album One',
	norm_name: 'album one',
	picture_id: 'picture-1',
	total_tracks: 1,
	total_discs: 1,
	release_year: '2024',
	artists: ['Artist One'],
	tracks: [track]
};

const artist: ArtistRes = {
	id: 'artist-1',
	name: 'Artist One',
	norm_name: 'artist one',
	sort_name: null,
	albums: [album]
};

function jsonResponse(value: unknown, status = 200): Response {
	return new Response(JSON.stringify(value), {
		status,
		headers: { 'Content-Type': 'application/json' }
	});
}

function mockFetch(handler: (url: string) => Response | Promise<Response>) {
	return vi.fn(async (input: RequestInfo | URL) => handler(String(input)));
}

describe('createApiWithBase', () => {
	it('loads the list endpoints from the normalised base URL', async () => {
		const fetchMock = mockFetch((url) => {
			if (url.endsWith('/tracks')) return jsonResponse([track]);
			if (url.endsWith('/albums')) return jsonResponse([album]);
			if (url.endsWith('/artists')) return jsonResponse([artist]);
			return jsonResponse(null, 404);
		});
		const api = createApiWithBase(baseUrl, fetchMock as unknown as typeof fetch);

		await expect(api.getTracks()).resolves.toEqual([track]);
		await expect(api.getAlbums()).resolves.toEqual([album]);
		await expect(api.getArtists()).resolves.toEqual([artist]);
		expect(fetchMock.mock.calls.map(([url]) => url)).toEqual([
			`${baseUrl}tracks`,
			`${baseUrl}albums`,
			`${baseUrl}artists`
		]);
	});

	it('loads nested detail responses and preserves a null 200 response', async () => {
		const fetchMock = mockFetch((url) => {
			if (url === `${baseUrl}albums/album-1`) return jsonResponse(album);
			if (url === `${baseUrl}albums/missing`) return jsonResponse(null);
			if (url === `${baseUrl}artists/artist-1`) return jsonResponse(artist);
			if (url === `${baseUrl}artists/missing`) return jsonResponse(null);
			return jsonResponse(null, 404);
		});
		const api = createApiWithBase(baseUrl, fetchMock as unknown as typeof fetch);

		await expect(api.getAlbum('album-1')).resolves.toEqual(album);
		await expect(api.getAlbum('missing')).resolves.toBeNull();
		await expect(api.getArtist('artist-1')).resolves.toEqual(artist);
		await expect(api.getArtist('missing')).resolves.toBeNull();
	});

	it('encodes ids in picture, detail, and stream URLs', async () => {
		const fetchMock = mockFetch(() => new Response('data:image/png;base64,abc', { status: 200 }));
		const api = createApiWithBase(baseUrl, fetchMock as unknown as typeof fetch);

		await expect(api.getPicture('pic/with space')).resolves.toBe('data:image/png;base64,abc');
		expect(fetchMock).toHaveBeenCalledWith(`${baseUrl}pictures/pic%2Fwith%20space`);
		expect(api.streamUrl('track/with space')).toBe(`${baseUrl}stream/track%2Fwith%20space`);
	});

	it('throws ApiError for non-successful responses', async () => {
		const api = createApiWithBase(
			baseUrl,
			(async () => new Response('missing', { status: 404 })) as unknown as typeof fetch
		);

		const error = await api.getTracks().catch((caught: unknown) => caught);

		expect(error).toBeInstanceOf(ApiError);
		expect(error).toMatchObject({
			name: 'ApiError',
			status: 404,
			url: `${baseUrl}tracks`
		});
	});

	it('throws ApiError when the server cannot be reached', async () => {
		const api = createApiWithBase(baseUrl, (async () => {
			throw new TypeError('network unavailable');
		}) as unknown as typeof fetch);

		const error = await api.getAlbums().catch((caught: unknown) => caught);

		expect(error).toBeInstanceOf(ApiError);
		expect(error).toMatchObject({ status: 0, url: `${baseUrl}albums` });
	});

	it('throws ApiError when a JSON response is malformed', async () => {
		const api = createApiWithBase(
			baseUrl,
			(async () =>
				new Response('<html>not json</html>', { status: 200 })) as unknown as typeof fetch
		);

		await expect(api.getArtists()).rejects.toMatchObject({
			name: 'ApiError',
			status: 200,
			message: 'The server returned invalid JSON'
		});
	});
});

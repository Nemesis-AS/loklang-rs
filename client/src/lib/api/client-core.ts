import type { Album, AlbumRes, Artist, ArtistRes, TrackRes } from './types.js';

export class ApiError extends Error {
	readonly status: number;
	readonly url: string;

	constructor(message: string, status: number, url: string) {
		super(message);
		this.name = 'ApiError';
		this.status = status;
		this.url = url;
	}
}

export interface Api {
	getTracks(): Promise<TrackRes[]>;
	getAlbums(): Promise<Album[]>;
	getAlbum(albumId: string): Promise<AlbumRes | null>;
	getArtists(): Promise<Artist[]>;
	getArtist(artistId: string): Promise<ArtistRes | null>;
	/** Returns the data URL served by `/pictures/:id`. */
	getPicture(pictureId: string): Promise<string>;
	streamUrl(trackId: string): string;
}

type FetchLike = typeof fetch;

async function fetchResource(fetchFn: FetchLike, url: string): Promise<Response> {
	let response: Response;

	try {
		response = await fetchFn(url);
	} catch {
		throw new ApiError('Could not reach the server', 0, url);
	}

	if (!response.ok) {
		throw new ApiError(`Request failed with status ${response.status}`, response.status, url);
	}

	return response;
}

export function createApiWithBase(baseUrl: string, fetchFn: FetchLike = fetch): Api {
	const normalizedBaseUrl = baseUrl.replace(/\/+$/, '');
	const urlFor = (path: string) => `${normalizedBaseUrl}${path}`;

	async function getJson<T>(path: string): Promise<T> {
		const url = urlFor(path);
		const response = await fetchResource(fetchFn, url);

		try {
			return (await response.json()) as T;
		} catch {
			throw new ApiError('The server returned invalid JSON', response.status, url);
		}
	}

	return {
		getTracks: () => getJson<TrackRes[]>('/tracks'),
		getAlbums: () => getJson<Album[]>('/albums'),
		getAlbum: (albumId) => getJson<AlbumRes | null>(`/albums/${encodeURIComponent(albumId)}`),
		getArtists: () => getJson<Artist[]>('/artists'),
		getArtist: (artistId) => getJson<ArtistRes | null>(`/artists/${encodeURIComponent(artistId)}`),
		async getPicture(pictureId) {
			const url = urlFor(`/pictures/${encodeURIComponent(pictureId)}`);
			const response = await fetchResource(fetchFn, url);
			return response.text();
		},
		streamUrl: (trackId) => urlFor(`/stream/${encodeURIComponent(trackId)}`)
	};
}

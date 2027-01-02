import type {
	Album,
	AlbumRes,
	Artist,
	ArtistRes,
	CreatePlaylistRes,
	PlaylistDetail,
	PlaylistTrack,
	PlaylistRes,
	TrackRes
} from './types.js';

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

type Entry = Pick<PlaylistTrack, 'id' | 'position'>;
export interface Api {
	getTracks(): Promise<TrackRes[]>;
	getAlbums(): Promise<Album[]>;
	getAlbum(albumId: string): Promise<AlbumRes | null>;
	getArtists(): Promise<Artist[]>;
	getArtist(artistId: string): Promise<ArtistRes | null>;
	/** Returns the data URL served by `/pictures/:id`. */
	getPicture(pictureId: string): Promise<string>;
	streamUrl(trackId: string): string;
	getPlaylists(): Promise<PlaylistRes[]>;
	getPlaylist(playlistId: string): Promise<PlaylistDetail | null>;
	createPlaylist(title: string): Promise<CreatePlaylistRes>;
	renamePlaylist(id: string, title: string): Promise<void>;
	deletePlaylist(id: string): Promise<void>;
	movePlaylistTrack(id: string, source: Entry, target: Entry): Promise<void>;
	addTrackToPlaylist(playlistId: string, trackId: string): Promise<void>;
	removeTrackFromPlaylist(playlistId: string, trackId: string, position: number): Promise<void>;
}

type FetchLike = typeof fetch;

async function fetchResource(
	fetchFn: FetchLike,
	url: string,
	init?: RequestInit
): Promise<Response> {
	let response: Response;

	try {
		response = init ? await fetchFn(url, init) : await fetchFn(url);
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

	async function readJson<T>(response: Response, url: string): Promise<T> {
		try {
			return (await response.json()) as T;
		} catch {
			throw new ApiError('The server returned invalid JSON', response.status, url);
		}
	}

	async function getJson<T>(path: string): Promise<T> {
		const url = urlFor(path);
		const response = await fetchResource(fetchFn, url);
		return readJson<T>(response, url);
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
		streamUrl: (trackId) => urlFor(`/stream/${encodeURIComponent(trackId)}`),
		getPlaylists: () => getJson<PlaylistRes[]>('/playlists'),
		getPlaylist: (playlistId) =>
			getJson<PlaylistDetail | null>(`/playlists/${encodeURIComponent(playlistId)}`),
		async createPlaylist(title) {
			const url = urlFor('/playlists');
			const response = await fetchResource(fetchFn, url, {
				method: 'PUT',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ title })
			});
			return readJson<CreatePlaylistRes>(response, url);
		},
		async renamePlaylist(id, title) {
			await fetchResource(fetchFn, urlFor('/playlists/' + encodeURIComponent(id)), {
				method: 'PATCH',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ title })
			});
		},
		async deletePlaylist(id) {
			await fetchResource(fetchFn, urlFor('/playlists/' + encodeURIComponent(id)), {
				method: 'DELETE'
			});
		},
		async movePlaylistTrack(id, source, target) {
			const url = urlFor(
				'/playlists/' + encodeURIComponent(id) + '/tracks/' + encodeURIComponent(source.id)
			);
			await fetchResource(fetchFn, url, {
				method: 'PATCH',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					position: source.position,
					target_position: target.position,
					target_track_id: target.id
				})
			});
		},
		async addTrackToPlaylist(playlistId, trackId) {
			const url = urlFor(`/playlists/${encodeURIComponent(playlistId)}`);
			await fetchResource(fetchFn, url, {
				method: 'PUT',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ track_id: trackId })
			});
		},
		async removeTrackFromPlaylist(playlistId, trackId, position) {
			const url = urlFor(
				`/playlists/${encodeURIComponent(playlistId)}/tracks/${encodeURIComponent(trackId)}?position=${encodeURIComponent(position)}`
			);
			await fetchResource(fetchFn, url, { method: 'DELETE' });
		}
	};
}

import { describe, expect, it } from 'vitest';

import type { AlbumRes, ArtistRes, TrackRes } from '#lib/api/types.js';
import { tracksForArtist } from './tracks.js';

function makeTrack(id: string, title: string): TrackRes {
	return {
		id,
		title,
		isrc: null,
		filepath: `/music/${id}.flac`,
		duration: 120,
		rating: null,
		album_id: null,
		picture_id: null,
		instrumental: false,
		track_number: null,
		disc_number: null,
		checksum: id,
		artists: ['Artist'],
		artist_ids: ['artist-1'],
		album: 'Album'
	};
}

function makeAlbum(id: string, tracks: TrackRes[]): AlbumRes {
	return {
		id,
		title: `Album ${id}`,
		norm_name: `album ${id}`,
		picture_id: null,
		total_tracks: tracks.length,
		total_discs: 1,
		release_year: '2024',
		artists: ['Artist'],
		tracks
	};
}

describe('tracksForArtist', () => {
	it('flattens albums in server order without mutating the response', () => {
		const artist: ArtistRes = {
			id: 'artist-1',
			name: 'Artist',
			norm_name: 'artist',
			sort_name: null,
			albums: [
				makeAlbum('album-b', [makeTrack('b1', 'B One'), makeTrack('b2', 'B Two')]),
				makeAlbum('album-a', [makeTrack('a1', 'A One')])
			]
		};

		const tracks = tracksForArtist(artist);

		expect(tracks.map((track) => track.id)).toEqual(['b1', 'b2', 'a1']);
		expect(tracks[0]).toBe(artist.albums[0].tracks[0]);
		expect(artist.albums.map((album) => album.id)).toEqual(['album-b', 'album-a']);
	});

	it('returns an empty list for an artist without albums', () => {
		const artist: ArtistRes = {
			id: 'artist-1',
			name: 'Artist',
			norm_name: 'artist',
			sort_name: null,
			albums: []
		};

		expect(tracksForArtist(artist)).toEqual([]);
	});
});

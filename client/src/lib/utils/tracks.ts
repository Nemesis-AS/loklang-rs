import type { ArtistRes, TrackRes } from '#lib/api/types.js';

export function tracksForArtist(artist: ArtistRes): TrackRes[] {
	return artist.albums.flatMap((album) => album.tracks);
}

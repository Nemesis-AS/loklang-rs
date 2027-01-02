export interface Track {
	id: string;
	isrc: string | null;
	filepath: string;
	title: string;
	duration: number;
	rating: string | null;
	album_id: string | null;
	picture_id: string | null;
	instrumental: boolean;
	track_number: number | null;
	disc_number: number | null;
	checksum: string;
}

export interface TrackRes extends Track {
	artists: string[];
	artist_ids: string[];
	album: string;
}

export interface Album {
	id: string;
	title: string;
	norm_name: string;
	picture_id: string | null;
	total_tracks: number | null;
	total_discs: number | null;
	release_year: string | null;
	artists: string[];
}

export interface AlbumRes extends Album {
	tracks: TrackRes[];
}

export interface Artist {
	id: string;
	name: string;
	norm_name: string;
	sort_name: string | null;
}

export interface ArtistRes extends Artist {
	albums: AlbumRes[];
}

export interface Playlist {
	id: string;
	title: string;
}

export interface PlaylistRes extends Playlist {
	track_count: number;
}

export interface PlaylistTrack extends TrackRes {
	position: number;
}

export interface PlaylistDetail extends Playlist {
	tracks: PlaylistTrack[];
}

export interface CreatePlaylistRes {
	id: string;
}

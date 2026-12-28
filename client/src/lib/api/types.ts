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
}

export interface AlbumRes extends Album {
	artists: string[];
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

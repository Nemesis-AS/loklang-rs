CREATE TABLE tracks (
  id TEXT NOT NULL PRIMARY KEY,
  filepath TEXT UNIQUE NOT NULL,
  isrc TEXT,
  title TEXT NOT NULL,
  duration INTEGER NOT NULL DEFAULT(0),
  rating TEXT,
  album_id TEXT,
  picture_id TEXT,
  instrumental BOOLEAN NOT NULL DEFAULT(0),
  track_number INTEGER,
  disc_number INTEGER,
  checksum TEXT NOT NULL,

  deleted_at INTEGER DEFAULT(NULL),

  FOREIGN KEY (album_id) REFERENCES albums(id) ON DELETE SET NULL,
  FOREIGN KEY (picture_id) REFERENCES pictures(id)
);

CREATE TABLE albums (
  id TEXT NOT NULL PRIMARY KEY,
  title TEXT NOT NULL,
  norm_name TEXT NOT NULL,
  picture_id TEXT,
  total_tracks INTEGER,
  total_discs INTEGER,
  release_year TEXT,

  deleted_at INTEGER,
  
  FOREIGN KEY (picture_id) REFERENCES pictures(id)
);

CREATE TABLE artists (
  id TEXT NOT NULL PRIMARY KEY,
  artist_name TEXT NOT NULL,
  norm_name TEXT NOT NULL,
  sort_name TEXT,
  
  deleted_at INTEGER
);

CREATE TABLE track_artists (
  track_id TEXT NOT NULL,
  artist_id TEXT NOT NULL,
  FOREIGN KEY (track_id) REFERENCES tracks(id) ON DELETE CASCADE,
  FOREIGN KEY (artist_id) REFERENCES artists(id) ON DELETE CASCADE,
  PRIMARY KEY (track_id, artist_id)
);

CREATE TABLE album_artists (
  album_id TEXT NOT NULL,
  artist_id TEXT NOT NULL,
  FOREIGN KEY (album_id) REFERENCES albums(id) ON DELETE CASCADE,
  FOREIGN KEY (artist_id) REFERENCES artists(id) ON DELETE CASCADE,
  PRIMARY KEY (album_id, artist_id)
);

CREATE TABLE pictures (
  id TEXT NOT NULL PRIMARY KEY,
  mime TEXT,
  image_data BLOB NOT NULL,
  content_hash TEXT UNIQUE NOT NULL
);

CREATE TABLE lyrics (
  id TEXT NOT NULL PRIMARY KEY,
  track_id TEXT NOT NULL,
  synced BOOLEAN NOT NULL DEFAULT(0),
  lyric_data TEXT NOT NULL,

  FOREIGN KEY (track_id) REFERENCES tracks(id) ON DELETE CASCADE,
  UNIQUE (track_id, synced)
);

CREATE TABLE playlists (
  id TEXT NOT NULL PRIMARY KEY,
  title TEXT NOT NULL,

  created_at TIMESTAMP NOT NULL DEFAULT(unixepoch())
);

CREATE TABLE playlist_tracks (
  playlist_id TEXT NOT NULL,
  track_id TEXT NOT NULL,
  position INTEGER NOT NULL,

  FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE,
  FOREIGN KEY (track_id) REFERENCES tracks(id) ON DELETE CASCADE,
  PRIMARY KEY (playlist_id, track_id, position),
  UNIQUE (playlist_id, position)
);

CREATE TABLE app_state (
  key TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL,
  updated_at INTEGER NOT NULL DEFAULT(unixepoch())
);

CREATE INDEX idx_track_artists_artist
ON track_artists(artist_id);

CREATE INDEX idx_album_artists_artist
ON album_artists(artist_id);

CREATE INDEX idx_tracks_picture
ON tracks(picture_id);

CREATE INDEX idx_albums_picture
ON albums(picture_id);

CREATE INDEX idx_lyrics_track
ON lyrics(track_id);

CREATE INDEX idx_playlist_track_playlist
ON playlist_tracks(playlist_id);

CREATE INDEX idx_tracks_deleted_at 
ON tracks(deleted_at) WHERE deleted_at IS NOT NULL;

CREATE INDEX idx_tracks_album 
ON tracks(album_id);

CREATE INDEX idx_playlist_tracks_track 
ON playlist_tracks(track_id);

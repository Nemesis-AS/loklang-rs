use std::{fs::File, io::Seek, path::Path};

use lofty::{
    config::ParseOptions,
    file::AudioFile,
    flac::{FlacFile, FlacProperties},
    mpeg::MpegFile,
    ogg::{tag::VorbisComments, OggPictureStorage},
    picture::{self, PictureType},
};

use crate::scanner::{
    utils::{decode_picture_frame, decode_text_frame, hash_file},
    AudioMetadata, MetaPicture,
};

pub fn parse_flac(filepath: &Path) -> Option<AudioMetadata> {
    let mut content: File = File::open(&filepath).unwrap();

    if let Ok(file) = FlacFile::read_from(&mut content, ParseOptions::new()) {
        let comments: &VorbisComments = file.vorbis_comments()?;

        let mut meta: AudioMetadata = AudioMetadata {
            filepath: String::from(filepath.to_str().unwrap()),
            ..Default::default()
        };

        for comment in comments.items() {
            let (key, value) = comment;

            // println!("Key: {}, Value: {}", key, value);

            match key.to_lowercase().as_str() {
                "title" => meta.title = value.to_string(),
                "artist" => meta.artists.push(value.to_string()),
                "album" => meta.album = value.to_string(),
                "albumartist" => meta.album_artists.push(value.to_string()),
                "year" => meta.year = value.to_string(),
                "genre" => meta.genre.push(value.to_string()),
                "copyright" => meta.copyright = value.to_string(),
                "tracknumber" => meta.track_number = value.parse::<u32>().ok(),
                "discnumber" => meta.disc_number = value.parse::<u32>().ok(),
                "tracktotal" | "totaltracks" => meta.track_total = value.parse::<u32>().ok(),
                "disktotal" | "totaldiscs" => meta.disc_total = value.parse::<u32>().ok(),
                "date" => meta.date = value.to_string(),
                "rating" => meta.rating = Some(value.to_string()),
                "isrc" => meta.isrc = Some(value.to_string()),
                _ => (),
            }
        }

        let pictures = file.pictures();
        for item in pictures {
            let (picture, _) = item;

            // println!("Picture Type: {:?}", picture.pic_type());
            if picture.pic_type() != PictureType::CoverFront {
                continue;
            }

            let meta_pic: MetaPicture = MetaPicture {
                picture_type: picture.pic_type().as_u8(),
                mime: picture
                    .mime_type()
                    .unwrap_or(&picture::MimeType::Jpeg)
                    .to_string(),
                description: picture.description().unwrap_or("").to_string(),
                data: picture.data().to_vec(),
            };

            meta.pictures.push(meta_pic);
        }

        let props: &FlacProperties = file.properties();
        meta.duration = props.duration().as_secs();

        content
            .seek(std::io::SeekFrom::Start(0))
            .expect("[error] Failed to seek to file beginning");

        meta.checksum = hash_file(&mut content);

        Some(meta)
    } else {
        eprintln!(
            "Could not parse file metadata!\n{}",
            &filepath.to_str().unwrap()
        );
        None
    }
}

pub fn parse_mp3(filepath: &Path) -> Option<AudioMetadata> {
    let mut content: File = File::open(&filepath).unwrap();

    if let Ok(file) = MpegFile::read_from(&mut content, ParseOptions::new()) {
        let mut meta: AudioMetadata = AudioMetadata {
            filepath: filepath.to_str().unwrap_or("").to_string(),
            ..Default::default()
        };

        // ID3v1
        if let Some(v1) = file.id3v1() {
            if let Some(title) = &v1.title {
                meta.title = title.clone();
            }

            if let Some(artist) = &v1.artist {
                meta.artists.push(artist.clone());
            }

            if let Some(album) = &v1.album {
                meta.album = album.clone();
            }

            if let Some(year) = &v1.year {
                meta.year = year.to_string();
            }

            if let Some(track_number) = &v1.track_number {
                meta.track_number = Some(track_number.clone() as u32);
            }

            if let Some(genre) = &v1.genre {
                meta.genre = vec![genre.to_string()];
            }
        }

        //ID3v2
        if let Some(v2) = file.id3v2() {
            for frame in v2 {
                // println!(
                //     "Title: {:?}\n\n",
                //     frame.id_str(),
                // );

                // match frame {
                //     Frame::Text(fr) => println!("Text Frame: {}: {}", frame.id_str(), fr.value),
                //     _ => (), // println!("Unknown frame: {}", frame.id_str()),
                // }

                // @todo()! Missing Genre, Duration;
                match frame.id_str() {
                    "TIT1" | "TIT2" => meta.title = decode_text_frame(frame),
                    "TPE1" | "TPE2" => {
                        let artists = decode_text_frame(frame);
                        meta.artists = vec![artists.clone()];
                        meta.album_artists = meta.artists.clone();
                    }
                    "TRCK" => {
                        let frame_val = decode_text_frame(frame);

                        let (track_number, track_total) = frame_val
                            .split_once('/')
                            .map(|(number, total)| {
                                (number.trim().parse().ok(), total.trim().parse().ok())
                            })
                            .unwrap_or_else(|| (frame_val.trim().parse().ok(), None));

                        meta.track_number = track_number;
                        meta.track_total = track_total;
                    }
                    "TPOS" => {
                        let frame_val = decode_text_frame(frame);

                        let (disc_number, disc_total) = frame_val
                            .split_once('/')
                            .map(|(number, total)| {
                                (number.trim().parse().ok(), total.trim().parse().ok())
                            })
                            .unwrap_or_else(|| (frame_val.trim().parse().ok(), None));

                        meta.disc_number = disc_number;
                        meta.disc_total = disc_total;
                    }
                    "TALB" => meta.album = decode_text_frame(frame),
                    "TYER" | "TDOR" => meta.year = decode_text_frame(frame),
                    "TCOP" => meta.copyright = decode_text_frame(frame),
                    "TDAT" => meta.date = decode_text_frame(frame),
                    "APIC" => meta.pictures = decode_picture_frame(frame),
                    "ISRC" => meta.isrc = Some(decode_text_frame(frame)),
                    _ => (), // println!("Unknown Frame: {}", frame.id_str()),
                }
            }
        }

        // let mut file_buf: Vec<u8> = Vec::new();
        // content
        //     .read_to_end(&mut file_buf)
        //     .expect("[error] failed to read file");

        // let mut hasher = md5::Md5::new();
        // hasher.update(file_buf);
        content
            .seek(std::io::SeekFrom::Start(0))
            .expect("[error] Failed to seek to file beginning");
        meta.checksum = hash_file(&mut content);

        Some(meta)
    } else {
        eprintln!(
            "Could not parse file metadata!\n{}",
            &filepath.to_str().unwrap()
        );
        None
    }
}

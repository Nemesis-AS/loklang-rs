use std::{
    fs::File,
    io::{BufReader, Read},
};

use lofty::{id3::v2::Frame, picture::MimeType};
use xxhash_rust::xxh3::Xxh3;

use crate::scanner::MetaPicture;

pub fn decode_text_frame(frame: &Frame) -> String {
    match frame {
        Frame::Text(tif) => tif.value.to_string(),
        Frame::UserText(etf) => etf.content.to_string(),
        _ => String::new(),
    }
}

pub fn decode_picture_frame(frame: &Frame) -> Vec<MetaPicture> {
    if let Frame::Picture(img) = frame {
        let pic = &img.picture;

        vec![MetaPicture {
            picture_type: pic.pic_type().as_u8(),
            mime: pic.mime_type().unwrap_or(&MimeType::Jpeg).to_string(),
            description: String::from(pic.description().unwrap_or("")),
            data: pic.data().to_vec(),
        }]
    } else {
        vec![]
    }
}

pub fn hash_file(file: &mut File) -> std::io::Result<String> {
    let mut reader = BufReader::new(file);
    let mut hasher = Xxh3::new();
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let bytes_read = reader.read(&mut buffer)?;

        if bytes_read == 0 {
            break;
        }

        hasher.update(&buffer[..bytes_read]);
    }

    Ok(format!("{:016x}", hasher.digest()))
}

// @debug
// let total_start = Instant::now();

// let mut hasher = md5::Md5::new();
// let mut buffer = [0u8; 64 * 1024];

// let mut read_time = Duration::ZERO;
// let mut hash_time = Duration::ZERO;
// let mut total_bytes: u64 = 0;

// let mut content: File = File::open(file.path()).unwrap();

// loop {
//     let start = Instant::now();
//     let bytes_read = content.read(&mut buffer).unwrap();
//     read_time += start.elapsed();

//     if bytes_read == 0 {
//         break;
//     }

//     let start = Instant::now();
//     hasher.update(&buffer[..bytes_read]);
//     hash_time += start.elapsed();

//     total_bytes += bytes_read as u64;
// }

// let checksum = hex::encode(hasher.finalize());

// let total_time = total_start.elapsed();

// println!(
//     "Checksum: {}\nFile size: {:.2} MB\nRead time: {:.2} ms\nHash time: {:.2} ms\nTotal time: {:.2} ms",
//     checksum,
//     total_bytes as f64 / 1_048_576.0,
//     read_time.as_secs_f64() * 1000.0,
//     hash_time.as_secs_f64() * 1000.0,
//     total_time.as_secs_f64() * 1000.0,
// );

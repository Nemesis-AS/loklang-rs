use core::fmt;
use std::fmt::Display;

use crate::scanner::{AudioMetadata, MetaPicture};

impl Display for AudioMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let nas: String = String::from("N/A");

        writeln!(f, "Audio Metadata")?;
        writeln!(f, "--------------")?;

        writeln!(
            f,
            "ISRC:           {}",
            self.isrc.clone().unwrap_or(nas.clone())
        )?;
        writeln!(f, "Filepath:       {}", self.filepath)?;
        writeln!(f, "Title:          {}", self.title)?;
        writeln!(f, "Artists:        {}", display_list(&self.artists))?;
        writeln!(f, "Album:          {}", self.album)?;
        writeln!(f, "Album Artists:  {}", display_list(&self.album_artists))?;
        writeln!(f, "Year:           {}", self.year)?;
        writeln!(f, "Date:           {}", self.date)?;
        writeln!(f, "Genre:          {}", display_list(&self.genre))?;
        writeln!(f, "Copyright:      {}", self.copyright)?;
        writeln!(f, "Rating:         {}", self.rating.clone().unwrap_or(nas))?;
        writeln!(
            f,
            "Track:          {} / {}",
            self.track_number.unwrap_or(0),
            self.track_total.unwrap_or(0)
        )?;
        writeln!(
            f,
            "Disc:           {} / {}",
            self.disc_number.unwrap_or(0),
            self.disc_total.unwrap_or(0)
        )?;
        writeln!(f, "Duration:       {}", format_duration(self.duration))?;
        writeln!(f, "Checksum:       {}", self.checksum)?;

        writeln!(f, "Pictures:       {}", self.pictures.len())?;

        for (i, picture) in self.pictures.iter().enumerate() {
            writeln!(f, "\n  Picture #{}", i + 1)?;
            writeln!(f, "  {}", picture)?;
        }

        Ok(())
    }
}

impl Display for MetaPicture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Type:        {}", self.picture_type)?;
        writeln!(f, "MIME:        {}", self.mime)?;
        writeln!(f, "Description: {}", self.description)?;
        write!(f, "Size:        {} bytes", self.data.len())
    }
}

fn display_list(items: &[String]) -> String {
    if items.is_empty() {
        "N/A".to_string()
    } else {
        items.join(", ")
    }
}

fn format_duration(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;

    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

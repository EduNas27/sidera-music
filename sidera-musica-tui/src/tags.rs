// Leitura e gravação de tags e capa (lofty).
use crate::util;
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, FileType, TaggedFileExt};
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::tag::{Accessor, ItemKey, Tag};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ReplayGain {
    pub track: Option<f32>,
    pub album: Option<f32>,
    pub track_peak: Option<f32>,
    pub album_peak: Option<f32>,
}

/// O que se lê de um arquivo de música.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Info {
    pub title: String,
    pub artist: String,
    pub album_artist: String,
    pub album: String,
    pub track_no: u32,
    pub track_total: u32,
    pub disc: u32,
    pub year: Option<i32>,
    pub genre: Option<String>,
    pub composer: Option<String>,
    pub duration: f64,
    pub cover: Option<PathBuf>,
    pub rg: Option<ReplayGain>,
    pub format: String,
    pub sample_rate: Option<u32>,
    pub bit_depth: Option<u8>,
}

pub const AUDIO_EXT: &[&str] = &["mp3", "flac", "ogg", "oga", "opus", "m4a", "aac", "wav", "webm", "alac", "aiff", "aif", "mka"];

pub fn is_audio(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXT.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn format_name(ft: Option<FileType>, p: &Path) -> String {
    match ft {
        Some(FileType::Flac) => "FLAC".into(),
        Some(FileType::Mpeg) => "MP3".into(),
        Some(FileType::Vorbis) => "OGG".into(),
        Some(FileType::Opus) => "OPUS".into(),
        Some(FileType::Mp4) => "M4A".into(),
        Some(FileType::Aac) => "AAC".into(),
        Some(FileType::Wav) => "WAV".into(),
        Some(FileType::Aiff) => "AIFF".into(),
        _ => p.extension().and_then(|e| e.to_str()).unwrap_or("?").to_ascii_uppercase(),
    }
}

fn parse_db(s: &str) -> Option<f32> {
    s.trim().trim_end_matches("dB").trim_end_matches("db").trim().replace(',', ".").parse().ok()
}

/// Lê as tags. Nunca falha: sem tags, usa o nome do arquivo e da pasta.
pub fn read(path: &Path) -> Info {
    let base = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let folder = path.parent().and_then(|p| p.file_name()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut info = Info { title: base, album: folder, ..Default::default() };
    let tagged = match lofty::read_from_path(path) {
        Ok(t) => t,
        Err(_) => {
            info.format = format_name(None, path);
            info.album_artist = crate::lingua::SEM_ARTISTA.into();
            info.artist = info.album_artist.clone();
            info.cover = folder_cover(path);
            return info;
        }
    };
    let props = tagged.properties();
    info.duration = props.duration().as_secs_f64();
    info.sample_rate = props.sample_rate();
    info.bit_depth = props.bit_depth();
    info.format = format_name(Some(tagged.file_type()), path);

    let mut pic: Option<&Picture> = None;
    if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
        if let Some(t) = tag.title() {
            if !t.trim().is_empty() {
                info.title = t.trim().to_string();
            }
        }
        let artist = tag.artist().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let aa = tag.get_string(ItemKey::AlbumArtist).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        if let Some(a) = tag.album() {
            if !a.trim().is_empty() {
                info.album = a.trim().to_string();
            }
        }
        info.album_artist = aa.clone().or(artist.clone()).unwrap_or_else(|| crate::lingua::SEM_ARTISTA.into());
        info.artist = artist.unwrap_or_else(|| info.album_artist.clone());
        info.track_no = tag.track().unwrap_or(0);
        info.track_total = tag.track_total().unwrap_or(0);
        info.disc = tag.disk().unwrap_or(0);
        info.year = tag
            .date()
            .map(|d| d.year as i32)
            .or_else(|| tag.get_string(ItemKey::Year).and_then(|y| y.get(..4)?.parse().ok()));
        info.genre = tag.genre().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        info.composer = tag.get_string(ItemKey::Composer).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let rg = ReplayGain {
            track: tag.get_string(ItemKey::ReplayGainTrackGain).and_then(parse_db),
            album: tag.get_string(ItemKey::ReplayGainAlbumGain).and_then(parse_db),
            track_peak: tag.get_string(ItemKey::ReplayGainTrackPeak).and_then(parse_db),
            album_peak: tag.get_string(ItemKey::ReplayGainAlbumPeak).and_then(parse_db),
        };
        if rg.track.is_some() || rg.album.is_some() {
            info.rg = Some(rg);
        }
        pic = tag
            .pictures()
            .iter()
            .find(|p| p.pic_type() == PictureType::CoverFront)
            .or_else(|| tag.pictures().first());
    } else {
        info.album_artist = crate::lingua::SEM_ARTISTA.into();
        info.artist = info.album_artist.clone();
    }
    if pic.is_none() {
        for t in tagged.tags() {
            if let Some(p) = t.pictures().first() {
                pic = Some(p);
                break;
            }
        }
    }
    info.cover = match pic {
        Some(p) => save_cover(&info.album_artist, &info.album, p.data(), p.mime_type()),
        None => folder_cover(path),
    };
    info
}

/// A capa embutida vai para o cache, com um nome que depende da própria imagem.
fn save_cover(artist: &str, album: &str, data: &[u8], mime: Option<&MimeType>) -> Option<PathBuf> {
    if data.is_empty() {
        return None;
    }
    let head = &data[..data.len().min(4096)];
    let mut key = format!("{artist}|{album}|{}:", data.len()).into_bytes();
    key.extend_from_slice(head);
    let ext = if matches!(mime, Some(MimeType::Png)) || data.starts_with(b"\x89PNG") { "png" } else { "jpg" };
    let p = util::covers_dir().join(format!("{:016x}.{ext}", util::fnv(&key)));
    if !p.exists() {
        let _ = std::fs::create_dir_all(util::covers_dir());
        if std::fs::write(&p, data).is_err() {
            return None;
        }
    }
    Some(p)
}

pub fn folder_cover(track: &Path) -> Option<PathBuf> {
    let dir = track.parent()?;
    for n in ["cover.jpg", "folder.jpg", "Cover.jpg", "Folder.jpg", "cover.png", "folder.png", "front.jpg", "Front.jpg", "AlbumArt.jpg", "capa.jpg"] {
        let p = dir.join(n);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Campos que o editor de tags pode mudar (None = não mexe).
#[derive(Clone, Debug, Default)]
pub struct Edit {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album_artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub composer: Option<String>,
    pub year: Option<String>,
    pub track_no: Option<String>,
    pub cover: Option<PathBuf>,
}

pub fn write(path: &Path, e: &Edit) -> Result<(), String> {
    let mut tagged = lofty::read_from_path(path).map_err(|x| x.to_string())?;
    if tagged.primary_tag().is_none() {
        let tt = tagged.primary_tag_type();
        tagged.insert_tag(Tag::new(tt));
    }
    let tag = tagged.primary_tag_mut().ok_or(t!("o arquivo não aceita tags"))?;
    let set = |tag: &mut Tag, key: ItemKey, v: &Option<String>| {
        if let Some(v) = v {
            if v.trim().is_empty() {
                tag.remove_key(key);
            } else {
                tag.insert_text(key, v.trim().to_string());
            }
        }
    };
    if let Some(t) = &e.title {
        tag.set_title(t.trim().to_string());
    }
    if let Some(a) = &e.artist {
        tag.set_artist(a.trim().to_string());
    }
    set(tag, ItemKey::AlbumArtist, &e.album_artist);
    if let Some(a) = &e.album {
        tag.set_album(a.trim().to_string());
    }
    if let Some(g) = &e.genre {
        if g.trim().is_empty() {
            tag.remove_genre();
        } else {
            tag.set_genre(g.trim().to_string());
        }
    }
    set(tag, ItemKey::Composer, &e.composer);
    if let Some(y) = &e.year {
        set(tag, ItemKey::Year, &Some(y.clone()));
        if y.trim().is_empty() {
            tag.remove_key(ItemKey::RecordingDate);
        } else {
            tag.insert_text(ItemKey::RecordingDate, y.trim().to_string());
        }
    }
    if let Some(n) = &e.track_no {
        match n.trim().parse::<u32>() {
            Ok(v) if v > 0 => tag.set_track(v),
            _ => tag.remove_track(),
        }
    }
    if let Some(c) = &e.cover {
        let mut f = std::fs::File::open(c).map_err(|x| tf!("capa: {}", x))?;
        let mut pic = Picture::from_reader(&mut f).map_err(|x| tf!("capa: {}", x))?;
        pic.set_pic_type(PictureType::CoverFront);
        tag.remove_picture_type(PictureType::CoverFront);
        tag.push_picture(pic);
    }
    tagged.save_to_path(path, WriteOptions::default()).map_err(|x| x.to_string())
}

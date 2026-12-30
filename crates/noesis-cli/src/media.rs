#![forbid(unsafe_code)]

use noesis_web::{ImageAssetMeta, ImageVariant};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

const DEFAULT_HEADER_BYTES: u64 = 65_536;
const SVG_HEADER_BYTES: u64 = 262_144;
const MAX_ENCODE_WORKERS: usize = 2;

static IMAGE_ENCODER: OnceLock<Option<ImageEncoder>> = OnceLock::new();
static FFMPEG_BIN: OnceLock<Option<PathBuf>> = OnceLock::new();
static TMP_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
enum ImageEncoder {
    Ffmpeg(PathBuf),
    Magick(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaSettings {
    pub optimize_images: bool,
    pub orphan_media: String,
    pub transcode_wav: bool,
    pub webp_quality: u8,
    pub max_width: u32,
    pub inline_width: u32,
    pub cache_dir: Option<PathBuf>,
}

impl Default for MediaSettings {
    fn default() -> Self {
        Self {
            optimize_images: true,
            orphan_media: "prune".into(),
            transcode_wav: true,
            webp_quality: 84,
            max_width: 1600,
            inline_width: 800,
            cache_dir: None,
        }
    }
}

impl MediaSettings {
    pub fn resolved_cache_dir(&self, output_dir: &Path) -> PathBuf {
        self.cache_dir.clone().unwrap_or_else(|| {
            output_dir
                .parent()
                .unwrap_or(output_dir)
                .join(".noesis-media-cache")
        })
    }
}

pub struct PreparedImage {
    pub meta: ImageAssetMeta,
    pub outputs: Vec<(String, PathBuf)>,
    pub keep_original: bool,
    pub bundle_webp: Option<(String, PathBuf)>,
}

struct ImageJob {
    slug: String,
    src_path: PathBuf,
    stamp: (u64, u64),
    is_direct_raw_link: bool,
    dims: (u32, u32),
}

struct ImageJobResult {
    slug: String,
    prepared: PreparedImage,
    newly_encoded: u32,
}

fn filename_part(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn ext_lower(path: &str) -> Option<String> {
    let name = filename_part(path);
    let (_, ext) = name.rsplit_once('.')?;
    (!ext.is_empty()).then(|| ext.to_ascii_lowercase())
}

pub fn replace_ext(path: &str, new_ext: &str) -> String {
    let clean_ext = new_ext.trim_start_matches('.');
    if let Some((dir, name)) = path.rsplit_once('/') {
        let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
        format!("{dir}/{stem}.{clean_ext}")
    } else {
        let stem = path.rsplit_once('.').map_or(path, |(s, _)| s);
        format!("{stem}.{clean_ext}")
    }
}

fn variant_slug(slug: &str, width: u32) -> String {
    if let Some((dir, name)) = slug.rsplit_once('/') {
        let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
        format!("{dir}/{stem}--{width}w.webp")
    } else {
        let stem = slug.rsplit_once('.').map_or(slug, |(s, _)| s);
        format!("{stem}--{width}w.webp")
    }
}

pub fn is_junk_filename(name: &str) -> bool {
    if matches!(name, ".DS_Store" | "Thumbs.db" | ".env") || name.starts_with(".env.") {
        return true;
    }
    ext_lower(name)
        .is_some_and(|ext| matches!(ext.as_str(), "bak" | "tmp" | "swp" | "orig" | "map"))
}

pub fn is_raster_image(path: &str) -> bool {
    ext_lower(path).is_some_and(|ext| matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "bmp"))
}

pub fn is_image_ext(path: &str) -> bool {
    ext_lower(path).is_some_and(|ext| {
        matches!(
            ext.as_str(),
            "png" | "jpg" | "jpeg" | "bmp" | "webp" | "gif" | "svg" | "avif"
        )
    })
}

pub fn read_image_dimensions(path: &Path) -> Option<(u32, u32)> {
    let ext = path.extension()?.to_str()?;
    let limit = if ext.eq_ignore_ascii_case("svg") {
        SVG_HEADER_BYTES
    } else {
        DEFAULT_HEADER_BYTES
    };
    let file = File::open(path).ok()?;
    let mut buf = Vec::with_capacity(limit.min(16_384) as usize);
    file.take(limit).read_to_end(&mut buf).ok()?;
    parse_image_dimensions(ext, &buf)
}

pub fn parse_image_dimensions(ext: &str, bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return parse_png_dimensions(bytes);
    }
    if bytes.len() >= 2 && bytes[0] == 0xff && bytes[1] == 0xd8 {
        return parse_jpeg_dimensions(bytes);
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return parse_webp_dimensions(bytes);
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return parse_gif_dimensions(bytes);
    }
    if bytes.starts_with(b"BM") {
        return parse_bmp_dimensions(bytes);
    }
    match ext.to_ascii_lowercase().as_str() {
        "png" => parse_png_dimensions(bytes),
        "gif" => parse_gif_dimensions(bytes),
        "bmp" => parse_bmp_dimensions(bytes),
        "webp" => parse_webp_dimensions(bytes),
        "jpg" | "jpeg" => parse_jpeg_dimensions(bytes),
        "svg" => parse_svg_dimensions(bytes),
        _ => None,
    }
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice: [u8; 2] = bytes.get(offset..offset + 2)?.try_into().ok()?;
    Some(u16::from_le_bytes(slice))
}

fn read_u16_be(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice: [u8; 2] = bytes.get(offset..offset + 2)?.try_into().ok()?;
    Some(u16::from_be_bytes(slice))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice: [u8; 4] = bytes.get(offset..offset + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(slice))
}

fn read_u32_be(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice: [u8; 4] = bytes.get(offset..offset + 4)?.try_into().ok()?;
    Some(u32::from_be_bytes(slice))
}

fn read_i32_le(bytes: &[u8], offset: usize) -> Option<i32> {
    let slice: [u8; 4] = bytes.get(offset..offset + 4)?.try_into().ok()?;
    Some(i32::from_le_bytes(slice))
}

fn non_zero_dims(w: u32, h: u32) -> Option<(u32, u32)> {
    (w > 0 && h > 0).then_some((w, h))
}

fn parse_png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 {
        return None;
    }
    if bytes.get(0..8)? != b"\x89PNG\r\n\x1a\n" || bytes.get(12..16)? != b"IHDR" {
        return None;
    }
    non_zero_dims(read_u32_be(bytes, 16)?, read_u32_be(bytes, 20)?)
}

fn parse_gif_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 10 {
        return None;
    }
    let header = bytes.get(0..6)?;
    if header != b"GIF87a" && header != b"GIF89a" {
        return None;
    }
    non_zero_dims(
        u32::from(read_u16_le(bytes, 6)?),
        u32::from(read_u16_le(bytes, 8)?),
    )
}

fn parse_bmp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 26 || bytes.get(0..2)? != b"BM" {
        return None;
    }
    let header_size = read_u32_le(bytes, 14)?;
    if header_size == 12 {
        non_zero_dims(
            u32::from(read_u16_le(bytes, 18)?),
            u32::from(read_u16_le(bytes, 20)?),
        )
    } else if header_size >= 40 {
        let w_raw = read_i32_le(bytes, 18)?;
        if w_raw <= 0 {
            return None;
        }
        let h_raw = read_i32_le(bytes, 22)?;
        non_zero_dims(w_raw as u32, h_raw.unsigned_abs())
    } else {
        None
    }
}

fn parse_webp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 20 || bytes.get(0..4)? != b"RIFF" || bytes.get(8..12)? != b"WEBP" {
        return None;
    }
    match bytes.get(12..16)? {
        b"VP8 " => {
            if bytes.len() < 30 || bytes.get(23..26)? != [0x9d, 0x01, 0x2a] {
                return None;
            }
            let w = u32::from(read_u16_le(bytes, 26)? & 0x3fff);
            let h = u32::from(read_u16_le(bytes, 28)? & 0x3fff);
            non_zero_dims(w, h)
        }
        b"VP8L" => {
            if bytes.len() < 25 || *bytes.get(20)? != 0x2f {
                return None;
            }
            let bits = read_u32_le(bytes, 21)?;
            let w = (bits & 0x3fff) + 1;
            let h = ((bits >> 14) & 0x3fff) + 1;
            non_zero_dims(w, h)
        }
        b"VP8X" => {
            if bytes.len() < 30 {
                return None;
            }
            let w_bytes = bytes.get(24..27)?;
            let h_bytes = bytes.get(27..30)?;
            let w = u32::from_le_bytes([w_bytes[0], w_bytes[1], w_bytes[2], 0]) + 1;
            let h = u32::from_le_bytes([h_bytes[0], h_bytes[1], h_bytes[2], 0]) + 1;
            non_zero_dims(w, h)
        }
        _ => None,
    }
}

fn parse_jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 4 || bytes.get(0..2)? != [0xFF, 0xD8] {
        return None;
    }
    let mut i = 2usize;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i] != 0xFF {
            i += 1;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        let marker = *bytes.get(i)?;
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            return None;
        }
        if marker == 0x01 || (0xD0..=0xD8).contains(&marker) {
            continue;
        }
        let seg_len = usize::from(read_u16_be(bytes, i)?);
        if seg_len < 2 {
            return None;
        }
        if matches!(
            marker,
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
        ) {
            let h = u32::from(read_u16_be(bytes, i + 3)?);
            let w = u32::from(read_u16_be(bytes, i + 5)?);
            return non_zero_dims(w, h);
        }
        i = i.checked_add(seg_len)?;
    }
    None
}

fn find_svg_open_tag(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i + 4 <= bytes.len() {
        if bytes[i] == b'<'
            && bytes
                .get(i + 1..i + 4)
                .is_some_and(|s| s.eq_ignore_ascii_case(b"svg"))
            && bytes
                .get(i + 4)
                .is_some_and(|&b| b.is_ascii_whitespace() || b == b'>' || b == b'/')
        {
            let mut j = i + 4;
            let mut quote: Option<u8> = None;
            while j < bytes.len() {
                let b = bytes[j];
                match quote {
                    Some(q) if b == q => quote = None,
                    Some(_) => {}
                    None if b == b'"' || b == b'\'' => quote = Some(b),
                    None if b == b'>' => return text.get(i + 4..j),
                    None => {}
                }
                j += 1;
            }
            return None;
        }
        i += 1;
    }
    None
}

fn parse_svg_attributes(tag_body: &str) -> BTreeMap<String, String> {
    let mut attrs = BTreeMap::new();
    let bytes = tag_body.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }
        if name_start == i {
            i += 1;
            continue;
        }
        let name = tag_body[name_start..i].to_ascii_lowercase();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if bytes.get(i) != Some(&b'=') {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let value = match bytes.get(i).copied() {
            Some(q @ (b'"' | b'\'')) => {
                i += 1;
                let val_start = i;
                while i < bytes.len() && bytes[i] != q {
                    i += 1;
                }
                let v = &tag_body[val_start..i];
                if i < bytes.len() {
                    i += 1;
                }
                v
            }
            Some(_) => {
                let val_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'/' {
                    i += 1;
                }
                &tag_body[val_start..i]
            }
            None => continue,
        };
        attrs.insert(name, value.trim().to_owned());
    }
    attrs
}

fn parse_svg_len(raw: &str) -> Option<u32> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.ends_with('%') {
        return None;
    }
    let num_str = if trimmed
        .as_bytes()
        .get(trimmed.len().saturating_sub(2)..)
        .is_some_and(|tail| tail.eq_ignore_ascii_case(b"px"))
    {
        trimmed.get(..trimmed.len() - 2).unwrap_or("").trim()
    } else {
        trimmed
    };
    let val = num_str.parse::<f64>().ok()?;
    if !val.is_finite() || val <= 0.0 {
        return None;
    }
    Some(val.round().max(1.0) as u32)
}

fn parse_svg_viewbox(raw: &str) -> Option<(u32, u32)> {
    let nums: Vec<f64> = raw
        .split(|c: char| c.is_ascii_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f64>().ok())
        .collect();
    if nums.len() != 4 {
        return None;
    }
    let w = nums[2];
    let h = nums[3];
    if !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 {
        return None;
    }
    Some((w.round().max(1.0) as u32, h.round().max(1.0) as u32))
}

fn parse_svg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let text = String::from_utf8_lossy(bytes);
    let tag_body = find_svg_open_tag(&text)?;
    let attrs = parse_svg_attributes(tag_body);
    if let (Some(w_raw), Some(h_raw)) = (attrs.get("width"), attrs.get("height"))
        && let (Some(w), Some(h)) = (parse_svg_len(w_raw), parse_svg_len(h_raw))
    {
        return non_zero_dims(w, h);
    }
    attrs.get("viewbox").and_then(|vb| parse_svg_viewbox(vb))
}

fn binary_works(path: &Path) -> bool {
    path.is_file()
        && Command::new(path)
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if binary_works(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn detect_ffmpeg() -> Option<&'static Path> {
    FFMPEG_BIN
        .get_or_init(|| {
            let direct = PathBuf::from("/usr/bin/ffmpeg");
            if binary_works(&direct) {
                Some(direct)
            } else {
                find_in_path("ffmpeg")
            }
        })
        .as_deref()
}

fn detect_image_encoder() -> Option<&'static ImageEncoder> {
    IMAGE_ENCODER
        .get_or_init(|| {
            if let Some(ffmpeg) = detect_ffmpeg() {
                return Some(ImageEncoder::Ffmpeg(ffmpeg.to_path_buf()));
            }
            let direct_magick = PathBuf::from("/usr/bin/magick");
            if binary_works(&direct_magick) {
                Some(ImageEncoder::Magick(direct_magick))
            } else {
                find_in_path("magick").map(ImageEncoder::Magick)
            }
        })
        .as_ref()
}

fn unique_temp_path(dest: &Path, ext: &str) -> PathBuf {
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let stem = dest.file_stem().and_then(|s| s.to_str()).unwrap_or("media");
    dest.with_file_name(format!("{stem}.tmp.{pid}.{seq}.{ext}"))
}

fn file_size_nonzero(path: &Path) -> Option<u64> {
    let len = fs::metadata(path).ok()?.len();
    (len > 0).then_some(len)
}

fn encode_webp_file(
    encoder: &ImageEncoder,
    src: &Path,
    dest: &Path,
    target_width: Option<u32>,
    quality: u8,
) -> bool {
    if let Some(parent) = dest.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return false;
    }
    let tmp = unique_temp_path(dest, "webp");
    let q = quality.clamp(1, 100).to_string();
    let mut cmd = match encoder {
        ImageEncoder::Ffmpeg(bin) => {
            let mut c = Command::new(bin);
            c.args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                .arg(src);
            if let Some(w) = target_width {
                let capped = w.max(2);
                c.args(["-vf", &format!("scale='min({capped},iw)':-2:flags=lanczos")]);
            }
            c.args([
                "-c:v",
                "libwebp",
                "-quality",
                &q,
                "-compression_level",
                "4",
                "-frames:v",
                "1",
            ])
            .arg(&tmp);
            c
        }
        ImageEncoder::Magick(bin) => {
            let mut c = Command::new(bin);
            c.arg(src);
            if let Some(w) = target_width {
                let capped = w.max(2);
                c.args(["-resize", &format!("{capped}x>")]);
            }
            c.args(["-quality", &q]).arg(&tmp);
            c
        }
    };
    let ok = cmd
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if ok && file_size_nonzero(&tmp).is_some() && fs::rename(&tmp, dest).is_ok() {
        true
    } else {
        let _ = fs::remove_file(&tmp);
        false
    }
}

fn cache_webp_path(
    cache_dir: &Path,
    rel_slug: &str,
    stamp: (u64, u64),
    quality: u8,
    target_width: Option<u32>,
) -> PathBuf {
    let mut hasher = blake3::Hasher::new();
    hasher.update(rel_slug.as_bytes());
    hasher.update(b"\0");
    hasher.update(&stamp.0.to_le_bytes());
    hasher.update(&stamp.1.to_le_bytes());
    hasher.update(&[quality]);
    hasher.update(&target_width.unwrap_or(0).to_le_bytes());
    hasher.update(b"webp-v1");
    let hex = hasher.finalize().to_hex().to_string();
    let shard = &hex[..2];
    cache_dir
        .join("webp")
        .join(shard)
        .join(format!("{hex}.webp"))
}

fn ensure_cached_webp(
    encoder: &ImageEncoder,
    rel_slug: &str,
    src: &Path,
    stamp: (u64, u64),
    cache_dir: &Path,
    target_width: Option<u32>,
    quality: u8,
) -> Option<(PathBuf, u64, bool)> {
    let cached = cache_webp_path(cache_dir, rel_slug, stamp, quality, target_width);
    if let Some(len) = file_size_nonzero(&cached) {
        return Some((cached, len, false));
    }
    if encode_webp_file(encoder, src, &cached, target_width, quality) {
        let len = file_size_nonzero(&cached)?;
        Some((cached, len, true))
    } else {
        None
    }
}

fn process_raster_job(
    encoder: &ImageEncoder,
    job: &ImageJob,
    cache_dir: &Path,
    settings: &MediaSettings,
) -> ImageJobResult {
    let (nat_w, nat_h) = job.dims;
    let is_bmp = ext_lower(&job.slug).as_deref() == Some("bmp");
    let orig_size = job.stamp.0;
    let mut newly_encoded = 0u32;
    let mut outputs = Vec::new();
    let mut webp_variants = Vec::new();
    let mut fallback_slug = None;
    let mut lightbox_slug = None;
    let mut bundle_webp = None;

    let inline_w = settings.inline_width.max(1);
    let max_w = settings.max_width.max(inline_w);

    if nat_w > inline_w.saturating_add(160) && max_w > inline_w {
        let high_w = nat_w.min(max_w);
        let inline_target = Some(inline_w);
        let high_target = (high_w < nat_w).then_some(high_w);
        let inline_out = variant_slug(&job.slug, inline_w);
        let high_out = variant_slug(&job.slug, high_w);

        if let Some((path, size, fresh)) = ensure_cached_webp(
            encoder,
            &job.slug,
            &job.src_path,
            job.stamp,
            cache_dir,
            inline_target,
            settings.webp_quality,
        ) {
            if fresh {
                newly_encoded += 1;
            }
            if is_bmp || size < orig_size {
                webp_variants.push(ImageVariant {
                    slug: inline_out.clone(),
                    width: inline_w,
                });
                outputs.push((inline_out, path));
            }
        }

        if let Some((path, size, fresh)) = ensure_cached_webp(
            encoder,
            &job.slug,
            &job.src_path,
            job.stamp,
            cache_dir,
            high_target,
            settings.webp_quality,
        ) {
            if fresh {
                newly_encoded += 1;
            }
            if is_bmp || size < orig_size {
                bundle_webp = Some((high_out.clone(), path.clone()));
                webp_variants.push(ImageVariant {
                    slug: high_out.clone(),
                    width: high_w,
                });
                fallback_slug = Some(high_out.clone());
                lightbox_slug = Some(high_out.clone());
                outputs.push((high_out, path));
            }
        }

        if fallback_slug.is_none()
            && let Some(first) = webp_variants.first()
        {
            fallback_slug = Some(first.slug.clone());
            lightbox_slug = Some(first.slug.clone());
            if let Some(first_out) = outputs.first() {
                bundle_webp = Some(first_out.clone());
            }
        }
    } else {
        let target_w = if nat_w == 0 || nat_w > max_w {
            Some(max_w)
        } else {
            None
        };
        let webp_out = replace_ext(&job.slug, "webp");
        if let Some((path, size, fresh)) = ensure_cached_webp(
            encoder,
            &job.slug,
            &job.src_path,
            job.stamp,
            cache_dir,
            target_w,
            settings.webp_quality,
        ) {
            if fresh {
                newly_encoded += 1;
            }
            if is_bmp || size < orig_size {
                let effective_w = if nat_w > 0 { nat_w.min(max_w) } else { 0 };
                if effective_w > 0 {
                    webp_variants.push(ImageVariant {
                        slug: webp_out.clone(),
                        width: effective_w,
                    });
                }
                fallback_slug = Some(webp_out.clone());
                lightbox_slug = Some(webp_out.clone());
                bundle_webp = Some((webp_out.clone(), path.clone()));
                outputs.push((webp_out, path));
            }
        }
    }

    let keep_original = outputs.is_empty() || job.is_direct_raw_link;
    let prepared = PreparedImage {
        meta: ImageAssetMeta {
            width: nat_w,
            height: nat_h,
            webp_variants,
            fallback_slug,
            lightbox_slug,
        },
        outputs,
        keep_original,
        bundle_webp,
    };

    ImageJobResult {
        slug: job.slug.clone(),
        prepared,
        newly_encoded,
    }
}

pub type DimCache = BTreeMap<String, ((u64, u64), (u32, u32))>;

pub struct PreparedImagesOutput {
    pub image_assets: BTreeMap<String, ImageAssetMeta>,
    pub generated_outputs: Vec<(String, PathBuf)>,
    pub keep_originals: Vec<String>,
    pub newly_encoded: u32,
}

pub fn prepare_images(
    items: &[(String, PathBuf, (u64, u64), bool)],
    dim_cache: &mut DimCache,
    cache_dir: &Path,
    settings: &MediaSettings,
) -> PreparedImagesOutput {
    let mut image_assets = BTreeMap::new();
    let mut generated_outputs = Vec::new();
    let mut keep_originals = Vec::new();
    let mut jobs = Vec::new();

    let encoder = if settings.optimize_images {
        detect_image_encoder()
    } else {
        None
    };

    for (slug, src_path, stamp, is_direct_raw_link) in items {
        let dims = if let Some(&(cached_stamp, cached_dims)) = dim_cache.get(slug)
            && cached_stamp == *stamp
        {
            cached_dims
        } else if let Some(d) = read_image_dimensions(src_path) {
            dim_cache.insert(slug.clone(), (*stamp, d));
            d
        } else {
            (0, 0)
        };

        if is_raster_image(slug) && encoder.is_some() {
            jobs.push(ImageJob {
                slug: slug.clone(),
                src_path: src_path.clone(),
                stamp: *stamp,
                is_direct_raw_link: *is_direct_raw_link,
                dims,
            });
        } else {
            keep_originals.push(slug.clone());
            if dims.0 > 0 && dims.1 > 0 {
                image_assets.insert(
                    slug.clone(),
                    ImageAssetMeta {
                        width: dims.0,
                        height: dims.1,
                        webp_variants: Vec::new(),
                        fallback_slug: None,
                        lightbox_slug: None,
                    },
                );
            }
        }
    }

    let mut newly_encoded = 0u32;
    if let Some(enc) = encoder
        && !jobs.is_empty()
    {
        let results: Vec<ImageJobResult> = match rayon::ThreadPoolBuilder::new()
            .num_threads(MAX_ENCODE_WORKERS)
            .build()
        {
            Ok(pool) => pool.install(|| {
                jobs.par_iter()
                    .map(|job| process_raster_job(enc, job, cache_dir, settings))
                    .collect()
            }),
            Err(_) => jobs
                .iter()
                .map(|job| process_raster_job(enc, job, cache_dir, settings))
                .collect(),
        };

        for res in results {
            newly_encoded += res.newly_encoded;
            if res.prepared.keep_original {
                keep_originals.push(res.slug.clone());
            }
            let has_meta = res.prepared.meta.width > 0
                || res.prepared.meta.height > 0
                || res.prepared.meta.fallback_slug.is_some()
                || !res.prepared.meta.webp_variants.is_empty()
                || res.prepared.bundle_webp.is_some();
            if has_meta {
                image_assets.insert(res.slug, res.prepared.meta);
            }
            generated_outputs.extend(res.prepared.outputs);
        }
    }

    generated_outputs.sort_by(|a, b| a.0.cmp(&b.0));
    keep_originals.sort();
    PreparedImagesOutput {
        image_assets,
        generated_outputs,
        keep_originals,
        newly_encoded,
    }
}

pub fn optimize_single_for_bundle(
    slug: &str,
    src: &Path,
    stamp: (u64, u64),
    cache_dir: &Path,
    settings: &MediaSettings,
) -> Option<(String, PathBuf)> {
    if !is_raster_image(slug) {
        return None;
    }
    let encoder = detect_image_encoder()?;
    let dims = read_image_dimensions(src).unwrap_or((0, 0));
    let max_w = settings.max_width.max(1);
    let target_w = if dims.0 == 0 || dims.0 > max_w {
        Some(max_w)
    } else {
        None
    };
    let (path, size, _) = ensure_cached_webp(
        encoder,
        slug,
        src,
        stamp,
        cache_dir,
        target_w,
        settings.webp_quality,
    )?;
    let is_bmp = ext_lower(slug).as_deref() == Some("bmp");
    if is_bmp || size < stamp.0 {
        Some((replace_ext(slug, "webp"), path))
    } else {
        None
    }
}

pub fn transcode_wav_cached(
    rel_key: &str,
    src: &Path,
    stamp: (u64, u64),
    cache_dir: &Path,
) -> Option<PathBuf> {
    let ffmpeg = detect_ffmpeg()?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(rel_key.as_bytes());
    hasher.update(b"\0");
    hasher.update(&stamp.0.to_le_bytes());
    hasher.update(&stamp.1.to_le_bytes());
    hasher.update(b"opus-64k-v1");
    let hex = hasher.finalize().to_hex().to_string();
    let shard = &hex[..2];
    let cached = cache_dir
        .join("audio")
        .join(shard)
        .join(format!("{hex}.ogg"));
    if file_size_nonzero(&cached).is_some() {
        return Some(cached);
    }
    if let Some(parent) = cached.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return None;
    }
    let tmp = unique_temp_path(&cached, "ogg");
    let ok = Command::new(ffmpeg)
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(src)
        .args(["-c:a", "libopus", "-b:a", "64k", "-vbr", "on"])
        .arg(&tmp)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if ok && file_size_nonzero(&tmp).is_some() && fs::rename(&tmp, &cached).is_ok() {
        Some(cached)
    } else {
        let _ = fs::remove_file(&tmp);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_and_image_classification() {
        assert!(is_junk_filename(".DS_Store"));
        assert!(is_junk_filename("Thumbs.db"));
        assert!(is_junk_filename(".env"));
        assert!(is_junk_filename(".env.local"));
        assert!(is_junk_filename("questions.json.BAK"));
        assert!(is_junk_filename("bundle.js.map"));
        assert!(is_junk_filename("note.tmp"));
        assert!(is_junk_filename("note.swp"));
        assert!(is_junk_filename("note.orig"));
        assert!(!is_junk_filename("index.html"));
        assert!(!is_junk_filename("photo.png"));

        assert!(is_raster_image("dir/Photo.JPG"));
        assert!(is_raster_image("a.bmp"));
        assert!(!is_raster_image("a.webp"));
        assert!(!is_raster_image("a.svg"));
        assert!(is_image_ext("a.avif"));
        assert!(is_image_ext("a.SVG"));
        assert!(!is_image_ext("doc.pdf"));
    }

    #[test]
    fn parse_png_gif_bmp_dimensions() {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend_from_slice(&1920u32.to_be_bytes());
        png.extend_from_slice(&1080u32.to_be_bytes());
        assert_eq!(parse_image_dimensions("png", &png), Some((1920, 1080)));

        let mut gif = b"GIF89a".to_vec();
        gif.extend_from_slice(&640u16.to_le_bytes());
        gif.extend_from_slice(&480u16.to_le_bytes());
        assert_eq!(parse_image_dimensions("gif", &gif), Some((640, 480)));

        let mut bmp_v1 = vec![0u8; 26];
        bmp_v1[0..2].copy_from_slice(b"BM");
        bmp_v1[14..18].copy_from_slice(&12u32.to_le_bytes());
        bmp_v1[18..20].copy_from_slice(&320u16.to_le_bytes());
        bmp_v1[20..22].copy_from_slice(&200u16.to_le_bytes());
        assert_eq!(parse_image_dimensions("bmp", &bmp_v1), Some((320, 200)));

        let mut bmp_v3 = vec![0u8; 26];
        bmp_v3[0..2].copy_from_slice(b"BM");
        bmp_v3[14..18].copy_from_slice(&40u32.to_le_bytes());
        bmp_v3[18..22].copy_from_slice(&800i32.to_le_bytes());
        bmp_v3[22..26].copy_from_slice(&(-600i32).to_le_bytes());
        assert_eq!(parse_image_dimensions("bmp", &bmp_v3), Some((800, 600)));
    }

    #[test]
    fn parse_webp_variants_dimensions() {
        let mut vp8 = vec![0u8; 30];
        vp8[0..4].copy_from_slice(b"RIFF");
        vp8[8..16].copy_from_slice(b"WEBPVP8 ");
        vp8[23..26].copy_from_slice(&[0x9d, 0x01, 0x2a]);
        vp8[26..28].copy_from_slice(&1280u16.to_le_bytes());
        vp8[28..30].copy_from_slice(&720u16.to_le_bytes());
        assert_eq!(parse_image_dimensions("webp", &vp8), Some((1280, 720)));

        let mut vp8l = vec![0u8; 25];
        vp8l[0..4].copy_from_slice(b"RIFF");
        vp8l[8..16].copy_from_slice(b"WEBPVP8L");
        vp8l[20] = 0x2f;
        let bits = (512u32 - 1) | ((256u32 - 1) << 14);
        vp8l[21..25].copy_from_slice(&bits.to_le_bytes());
        assert_eq!(parse_image_dimensions("webp", &vp8l), Some((512, 256)));

        let mut vp8x = vec![0u8; 30];
        vp8x[0..4].copy_from_slice(b"RIFF");
        vp8x[8..16].copy_from_slice(b"WEBPVP8X");
        let w = (1600u32 - 1).to_le_bytes();
        let h = (900u32 - 1).to_le_bytes();
        vp8x[24..27].copy_from_slice(&w[..3]);
        vp8x[27..30].copy_from_slice(&h[..3]);
        assert_eq!(parse_image_dimensions("webp", &vp8x), Some((1600, 900)));
    }

    #[test]
    fn parse_jpeg_and_svg_dimensions() {
        let jpeg = [
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00, 0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x02,
            0x58, 0x03, 0x20, 0x01, 0x01, 0x11, 0x00, 0xFF, 0xDA,
        ];
        assert_eq!(parse_image_dimensions("jpg", &jpeg), Some((800, 600)));
        assert_eq!(parse_image_dimensions("png", &jpeg), Some((800, 600)));

        let svg_px =
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="320px" height="180"></svg>"#;
        assert_eq!(parse_image_dimensions("svg", svg_px), Some((320, 180)));

        let svg_vb = br#"<svg width="100%" height="100%" viewBox="0 0 1024 512.4"></svg>"#;
        assert_eq!(parse_image_dimensions("svg", svg_vb), Some((1024, 512)));
    }

    #[test]
    fn prepare_images_uses_dimension_cache_without_encoding() {
        let dir = std::env::temp_dir().join(format!("noesis-media-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let Ok(()) = fs::create_dir_all(&dir) else {
            return;
        };
        let png_path = dir.join("sample.png");
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend_from_slice(&1200u32.to_be_bytes());
        png.extend_from_slice(&600u32.to_be_bytes());
        let Ok(()) = fs::write(&png_path, &png) else {
            return;
        };
        let items = vec![(
            "img/sample.png".to_owned(),
            png_path,
            (png.len() as u64, 1),
            false,
        )];
        let mut dim_cache = BTreeMap::new();
        let settings = MediaSettings {
            optimize_images: false,
            ..MediaSettings::default()
        };
        let PreparedImagesOutput {
            image_assets: assets,
            generated_outputs: outputs,
            keep_originals: keep,
            newly_encoded: encoded,
        } = prepare_images(&items, &mut dim_cache, &dir, &settings);
        assert_eq!(encoded, 0);
        assert!(outputs.is_empty());
        assert_eq!(keep, vec!["img/sample.png".to_owned()]);
        assert_eq!(
            assets.get("img/sample.png").map(|m| (m.width, m.height)),
            Some((1200, 600))
        );
        assert_eq!(
            dim_cache.get("img/sample.png").copied(),
            Some(((png.len() as u64, 1), (1200, 600)))
        );
        let _ = fs::remove_dir_all(&dir);
    }
}

#![forbid(unsafe_code)]

use flate2::Compression;
use flate2::write::GzEncoder;
use std::borrow::Cow;
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::UNIX_EPOCH;
use thiserror::Error;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

const WORKER_THREADS: usize = 4;
const GZIP_MIN_BYTES: u64 = 1024;
const GZIP_MAX_BYTES: u64 = 16 * 1024 * 1024;
const GZIP_CACHE_MAX_ENTRIES: usize = 64;
const GZIP_CACHE_MAX_BYTES: usize = 16 * 1024 * 1024;
const GZIP_CACHE_MAX_ITEM_BYTES: usize = GZIP_CACHE_MAX_BYTES / 2;

#[derive(Debug, Error)]
pub enum ServeError {
    #[error("server error: {0}")]
    Bind(String),
}

struct GzipCacheState {
    map: HashMap<PathBuf, ((u64, u64), Vec<u8>)>,
    order: VecDeque<PathBuf>,
    total_bytes: usize,
}

impl GzipCacheState {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
            order: VecDeque::new(),
            total_bytes: 0,
        }
    }

    fn get(&self, path: &Path, stamp: (u64, u64)) -> Option<Vec<u8>> {
        let (cached_stamp, bytes) = self.map.get(path)?;
        (*cached_stamp == stamp).then(|| bytes.clone())
    }

    fn insert(&mut self, path: PathBuf, stamp: (u64, u64), bytes: Vec<u8>) {
        if bytes.len() > GZIP_CACHE_MAX_ITEM_BYTES {
            return;
        }
        if let Some((_, old)) = self.map.remove(&path) {
            self.total_bytes = self.total_bytes.saturating_sub(old.len());
            self.order.retain(|p| p != &path);
        }
        while self.map.len() >= GZIP_CACHE_MAX_ENTRIES
            || self.total_bytes.saturating_add(bytes.len()) > GZIP_CACHE_MAX_BYTES
        {
            let Some(evict_key) = self.order.pop_front() else {
                break;
            };
            if let Some((_, evicted)) = self.map.remove(&evict_key) {
                self.total_bytes = self.total_bytes.saturating_sub(evicted.len());
            }
        }
        self.total_bytes = self.total_bytes.saturating_add(bytes.len());
        self.order.push_back(path.clone());
        self.map.insert(path, (stamp, bytes));
    }
}

type NotFoundCache = Arc<RwLock<Option<(Option<(u64, u64)>, Vec<u8>)>>>;
type GzipCache = Arc<RwLock<GzipCacheState>>;

fn percent_decode(s: &str) -> Cow<'_, str> {
    if !s.contains('%') {
        return Cow::Borrowed(s);
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(hex) = s.get(i + 1..i + 3)
            && hex.bytes().all(|b| b.is_ascii_hexdigit())
            && let Ok(code) = u8::from_str_radix(hex, 16)
        {
            out.push(code);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    Cow::Owned(String::from_utf8_lossy(&out).into_owned())
}

fn safe_join(root: &Path, req_path: &str) -> Option<PathBuf> {
    let clean = req_path.split('?').next().unwrap_or("");
    let decoded = percent_decode(clean);
    let mut out = root.to_path_buf();
    for comp in Path::new(decoded.trim_start_matches('/')).components() {
        match comp {
            Component::Normal(seg) => out.push(seg),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(out)
}

fn resolve_file(root: &Path, root_canon: &Path, req_path: &str) -> Option<PathBuf> {
    let candidate = safe_join(root, req_path)?;
    let chosen = if candidate.is_file() {
        Some(candidate)
    } else if candidate.is_dir() {
        let idx = candidate.join("index.html");
        idx.is_file().then_some(idx)
    } else if !req_path.split('?').next().unwrap_or("").ends_with('/') {
        let mut with_html = candidate.into_os_string();
        with_html.push(".html");
        let p = PathBuf::from(with_html);
        p.is_file().then_some(p)
    } else {
        None
    }?;
    let canon = chosen.canonicalize().ok()?;
    canon.starts_with(root_canon).then_some(canon)
}

pub fn mime_for(path: &Path) -> &'static str {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return "application/octet-stream";
    };
    if ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm") {
        "text/html; charset=utf-8"
    } else if ext.eq_ignore_ascii_case("css") {
        "text/css; charset=utf-8"
    } else if ext.eq_ignore_ascii_case("js") || ext.eq_ignore_ascii_case("mjs") {
        "application/javascript; charset=utf-8"
    } else if ext.eq_ignore_ascii_case("json") {
        "application/json; charset=utf-8"
    } else if ext.eq_ignore_ascii_case("webmanifest") {
        "application/manifest+json; charset=utf-8"
    } else if ext.eq_ignore_ascii_case("xml") {
        "application/xml; charset=utf-8"
    } else if ext.eq_ignore_ascii_case("txt") {
        "text/plain; charset=utf-8"
    } else if ext.eq_ignore_ascii_case("svg") {
        "image/svg+xml"
    } else if ext.eq_ignore_ascii_case("png") {
        "image/png"
    } else if ext.eq_ignore_ascii_case("jpg") || ext.eq_ignore_ascii_case("jpeg") {
        "image/jpeg"
    } else if ext.eq_ignore_ascii_case("bmp") {
        "image/bmp"
    } else if ext.eq_ignore_ascii_case("webp") {
        "image/webp"
    } else if ext.eq_ignore_ascii_case("avif") {
        "image/avif"
    } else if ext.eq_ignore_ascii_case("gif") {
        "image/gif"
    } else if ext.eq_ignore_ascii_case("ico") {
        "image/x-icon"
    } else if ext.eq_ignore_ascii_case("pdf") {
        "application/pdf"
    } else if ext.eq_ignore_ascii_case("mp4") {
        "video/mp4"
    } else if ext.eq_ignore_ascii_case("webm") {
        "video/webm"
    } else if ext.eq_ignore_ascii_case("mkv") {
        "video/x-matroska"
    } else if ext.eq_ignore_ascii_case("mp3") {
        "audio/mpeg"
    } else if ext.eq_ignore_ascii_case("wav") {
        "audio/wav"
    } else if ext.eq_ignore_ascii_case("ogg") {
        "audio/ogg"
    } else if ext.eq_ignore_ascii_case("m4a") {
        "audio/mp4"
    } else if ext.eq_ignore_ascii_case("flac") {
        "audio/flac"
    } else if ext.eq_ignore_ascii_case("woff2") {
        "font/woff2"
    } else if ext.eq_ignore_ascii_case("woff") {
        "font/woff"
    } else if ext.eq_ignore_ascii_case("ttf") {
        "font/ttf"
    } else if ext.eq_ignore_ascii_case("wasm") {
        "application/wasm"
    } else {
        "application/octet-stream"
    }
}

fn is_compressible(mime: &str) -> bool {
    mime.starts_with("text/")
        || matches!(
            mime,
            "application/javascript; charset=utf-8"
                | "application/json; charset=utf-8"
                | "application/manifest+json; charset=utf-8"
                | "application/xml; charset=utf-8"
                | "image/svg+xml"
        )
}

fn cache_control_for(url: &str, file_path: &Path, mime: &str) -> &'static str {
    if url
        .split_once('?')
        .is_some_and(|(_, q)| q.split('&').any(|p| p.starts_with("v=")))
    {
        "public, max-age=31536000, immutable"
    } else if file_path.file_name().is_some_and(|n| n == "sw.js")
        || matches!(
            mime,
            "text/html; charset=utf-8"
                | "application/json; charset=utf-8"
                | "application/xml; charset=utf-8"
        )
    {
        "no-cache"
    } else {
        "public, max-age=86400"
    }
}

pub(crate) fn parse_byte_range(header: &str, total_len: u64) -> Result<Option<(u64, u64)>, ()> {
    let trimmed = header.trim();
    let Some(prefix) = trimmed.get(..6) else {
        return Ok(None);
    };
    if !prefix.eq_ignore_ascii_case("bytes=") {
        return Ok(None);
    }
    let spec = trimmed[6..].trim();
    if spec.is_empty() || spec.contains(',') {
        return Ok(None);
    }
    let Some((start_raw, end_raw)) = spec.split_once('-') else {
        return Ok(None);
    };
    let start_s = start_raw.trim();
    let end_s = end_raw.trim();
    if total_len == 0 {
        return Err(());
    }
    if start_s.is_empty() && end_s.is_empty() {
        return Err(());
    }
    if start_s.is_empty() {
        let Ok(suffix) = end_s.parse::<u64>() else {
            return Ok(None);
        };
        if suffix == 0 {
            return Err(());
        }
        let start = total_len.saturating_sub(suffix);
        return Ok(Some((start, total_len - 1)));
    }
    if end_s.is_empty() {
        let Ok(start) = start_s.parse::<u64>() else {
            return Ok(None);
        };
        if start >= total_len {
            return Err(());
        }
        return Ok(Some((start, total_len - 1)));
    }
    let Ok(start) = start_s.parse::<u64>() else {
        return Ok(None);
    };
    let Ok(end) = end_s.parse::<u64>() else {
        return Ok(None);
    };
    if start > end || start >= total_len {
        return Err(());
    }
    Ok(Some((start, end.min(total_len - 1))))
}

fn file_stamp(meta: &fs::Metadata) -> (u64, u64) {
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    (meta.len(), mtime)
}

fn path_stamp(path: &Path) -> Option<(u64, u64)> {
    fs::metadata(path).ok().map(|m| file_stamp(&m))
}

fn header_value<'a>(req: &'a Request, name: &'static str) -> Option<&'a str> {
    req.headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str())
}

fn accepts_gzip(req: &Request) -> bool {
    let Some(val) = header_value(req, "Accept-Encoding") else {
        return false;
    };
    val.split(',').any(|part| {
        let mut pieces = part.split(';');
        let Some(enc) = pieces.next() else {
            return false;
        };
        if !enc.trim().eq_ignore_ascii_case("gzip") {
            return false;
        }
        for param in pieces {
            if let Some((k, v)) = param.split_once('=')
                && k.trim().eq_ignore_ascii_case("q")
                && let Ok(q) = v.trim().parse::<f32>()
                && q <= 0.0
            {
                return false;
            }
        }
        true
    })
}

fn load_not_found(root_canon: &Path, cache: &NotFoundCache) -> Vec<u8> {
    let not_found = root_canon.join("404.html");
    let stamp = path_stamp(&not_found);
    if let Ok(guard) = cache.read()
        && let Some((cached_stamp, bytes)) = guard.as_ref()
        && *cached_stamp == stamp
    {
        return bytes.clone();
    }
    let bytes = fs::read(&not_found).unwrap_or_else(|_| b"404 Not Found".to_vec());
    if let Ok(mut guard) = cache.write() {
        *guard = Some((stamp, bytes.clone()));
    }
    bytes
}

fn gzip_bytes(raw: &[u8]) -> Option<Vec<u8>> {
    let mut enc = GzEncoder::new(Vec::with_capacity(raw.len() / 2), Compression::new(2));
    enc.write_all(raw).ok()?;
    let compressed = enc.finish().ok()?;
    (compressed.len() < raw.len()).then_some(compressed)
}

fn add_header<R: std::io::Read>(mut resp: Response<R>, name: &str, value: &str) -> Response<R> {
    if let Ok(hdr) = Header::from_bytes(name.as_bytes(), value.as_bytes()) {
        resp = resp.with_header(hdr);
    }
    resp
}

fn add_security_headers<R: std::io::Read>(mut resp: Response<R>) -> Response<R> {
    resp = add_header(resp, "X-Content-Type-Options", "nosniff");
    resp = add_header(resp, "X-Frame-Options", "SAMEORIGIN");
    resp = add_header(resp, "Referrer-Policy", "strict-origin-when-cross-origin");
    resp = add_header(
        resp,
        "Permissions-Policy",
        "camera=(), microphone=(), geolocation=()",
    );
    resp
}

fn lookup_gzip_cache(cache: &GzipCache, file_path: &Path, stamp: (u64, u64)) -> Option<Vec<u8>> {
    cache.read().ok()?.get(file_path, stamp)
}

fn store_gzip_cache(cache: &GzipCache, file_path: PathBuf, stamp: (u64, u64), bytes: Vec<u8>) {
    if let Ok(mut guard) = cache.write() {
        guard.insert(file_path, stamp, bytes);
    }
}

fn respond_gzip(req: Request, compressed: Vec<u8>, mime: &str, etag: &str, cache_ctl: &str) {
    let comp_len = compressed.len();
    let mut resp = Response::from_data(compressed)
        .with_status_code(StatusCode(200))
        .with_chunked_threshold(usize::MAX);
    resp = add_header(resp, "Content-Type", mime);
    resp = add_header(resp, "Content-Encoding", "gzip");
    resp = add_header(resp, "Vary", "Accept-Encoding");
    resp = add_header(resp, "Accept-Ranges", "bytes");
    resp = add_header(resp, "Content-Length", &comp_len.to_string());
    resp = add_header(resp, "ETag", etag);
    resp = add_header(resp, "Cache-Control", cache_ctl);
    resp = add_security_headers(resp);
    let _ = req.respond(resp);
}

fn handle_request(
    req: Request,
    root: &Path,
    root_canon: &Path,
    nf_cache: &NotFoundCache,
    gzip_cache: &GzipCache,
) {
    let is_head = matches!(req.method(), Method::Head);
    if !matches!(req.method(), Method::Get | Method::Head) {
        let mut resp =
            Response::from_string("Method Not Allowed").with_status_code(StatusCode(405));
        resp = add_header(resp, "Allow", "GET, HEAD");
        resp = add_security_headers(resp);
        let _ = req.respond(resp);
        return;
    }

    let url = req.url();
    if let Some(file_path) = resolve_file(root, root_canon, url)
        && let Ok(meta) = fs::metadata(&file_path)
        && meta.is_file()
    {
        let (len, mtime) = file_stamp(&meta);
        let mime = mime_for(&file_path);
        let compressible = is_compressible(mime);
        let cache_ctl = cache_control_for(url, &file_path, mime);
        let etag = format!("W/\"{len:x}-{mtime:x}\"");

        if let Some(inm) = header_value(&req, "If-None-Match")
            && inm.split(',').map(str::trim).any(|t| t == "*" || t == etag)
        {
            let mut resp = Response::empty(StatusCode(304));
            resp = add_header(resp, "ETag", &etag);
            resp = add_header(resp, "Cache-Control", cache_ctl);
            resp = add_header(resp, "Accept-Ranges", "bytes");
            if compressible {
                resp = add_header(resp, "Vary", "Accept-Encoding");
            }
            resp = add_security_headers(resp);
            let _ = req.respond(resp);
            return;
        }

        if is_head {
            let mut resp = Response::empty(StatusCode(200)).with_chunked_threshold(usize::MAX);
            resp = add_header(resp, "Content-Type", mime);
            if compressible {
                resp = add_header(resp, "Vary", "Accept-Encoding");
            }
            resp = add_header(resp, "Accept-Ranges", "bytes");
            resp = add_header(resp, "Content-Length", &len.to_string());
            resp = add_header(resp, "ETag", &etag);
            resp = add_header(resp, "Cache-Control", cache_ctl);
            resp = add_security_headers(resp);
            let _ = req.respond(resp);
            return;
        }

        if let Some(range_hdr) = header_value(&req, "Range") {
            match parse_byte_range(range_hdr, len) {
                Err(()) => {
                    let mut resp = Response::empty(StatusCode(416));
                    resp = add_header(resp, "Content-Range", &format!("bytes */{len}"));
                    resp = add_header(resp, "Accept-Ranges", "bytes");
                    resp = add_header(resp, "ETag", &etag);
                    resp = add_header(resp, "Cache-Control", cache_ctl);
                    resp = add_security_headers(resp);
                    let _ = req.respond(resp);
                    return;
                }
                Ok(Some((start, end))) => {
                    let range_len = end - start + 1;
                    if let Ok(mut file) = fs::File::open(&file_path)
                        && file.seek(SeekFrom::Start(start)).is_ok()
                    {
                        let reader = file.take(range_len);
                        let mut resp = Response::new(
                            StatusCode(206),
                            Vec::new(),
                            reader,
                            usize::try_from(range_len).ok(),
                            None,
                        )
                        .with_chunked_threshold(usize::MAX);
                        resp = add_header(resp, "Content-Type", mime);
                        resp = add_header(
                            resp,
                            "Content-Range",
                            &format!("bytes {start}-{end}/{len}"),
                        );
                        resp = add_header(resp, "Content-Length", &range_len.to_string());
                        resp = add_header(resp, "Accept-Ranges", "bytes");
                        resp = add_header(resp, "ETag", &etag);
                        resp = add_header(resp, "Cache-Control", cache_ctl);
                        resp = add_security_headers(resp);
                        let _ = req.respond(resp);
                        return;
                    }
                }
                Ok(None) => {}
            }
        }

        if compressible && len > GZIP_MIN_BYTES && len <= GZIP_MAX_BYTES && accepts_gzip(&req) {
            if let Some(compressed) = lookup_gzip_cache(gzip_cache, &file_path, (len, mtime)) {
                respond_gzip(req, compressed, mime, &etag, cache_ctl);
                return;
            }
            if let Ok(raw) = fs::read(&file_path) {
                if let Some(compressed) = gzip_bytes(&raw) {
                    store_gzip_cache(gzip_cache, file_path, (len, mtime), compressed.clone());
                    respond_gzip(req, compressed, mime, &etag, cache_ctl);
                    return;
                }
                let raw_len = raw.len();
                let mut resp = Response::from_data(raw)
                    .with_status_code(StatusCode(200))
                    .with_chunked_threshold(usize::MAX);
                resp = add_header(resp, "Content-Type", mime);
                resp = add_header(resp, "Vary", "Accept-Encoding");
                resp = add_header(resp, "Accept-Ranges", "bytes");
                resp = add_header(resp, "Content-Length", &raw_len.to_string());
                resp = add_header(resp, "ETag", &etag);
                resp = add_header(resp, "Cache-Control", cache_ctl);
                resp = add_security_headers(resp);
                let _ = req.respond(resp);
                return;
            }
        }

        if let Ok(file) = fs::File::open(&file_path) {
            let mut resp = Response::from_file(file)
                .with_status_code(StatusCode(200))
                .with_chunked_threshold(usize::MAX);
            resp = add_header(resp, "Content-Type", mime);
            if compressible {
                resp = add_header(resp, "Vary", "Accept-Encoding");
            }
            resp = add_header(resp, "Accept-Ranges", "bytes");
            resp = add_header(resp, "Content-Length", &len.to_string());
            resp = add_header(resp, "ETag", &etag);
            resp = add_header(resp, "Cache-Control", cache_ctl);
            resp = add_security_headers(resp);
            let _ = req.respond(resp);
            return;
        }
    }

    let bytes = load_not_found(root_canon, nf_cache);
    let len = bytes.len();
    let body = if is_head { Vec::new() } else { bytes };
    let mut resp = Response::from_data(body)
        .with_status_code(StatusCode(404))
        .with_chunked_threshold(usize::MAX);
    resp = add_header(resp, "Content-Type", "text/html; charset=utf-8");
    resp = add_header(resp, "Content-Length", &len.to_string());
    resp = add_header(resp, "Cache-Control", "no-cache");
    resp = add_security_headers(resp);
    let _ = req.respond(resp);
}

fn format_bind_addr(host: &str, port: u16) -> String {
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

pub fn serve_dir(root: &Path, host: &str, port: u16) -> Result<(), ServeError> {
    let root_canon = root
        .canonicalize()
        .map_err(|e| ServeError::Bind(format!("invalid serve root: {e}")))?;
    let addr = format_bind_addr(host, port);
    let server = Arc::new(Server::http(&addr).map_err(|e| ServeError::Bind(e.to_string()))?);
    let nf_cache: NotFoundCache = Arc::new(RwLock::new(None));
    let gzip_cache: GzipCache = Arc::new(RwLock::new(GzipCacheState::new()));
    println!(
        "noesis serve listening on http://{addr} -> {}",
        root_canon.display()
    );
    std::thread::scope(|scope| {
        for _ in 0..WORKER_THREADS {
            let srv = Arc::clone(&server);
            let root_ref = root.to_path_buf();
            let root_canon_ref = root_canon.clone();
            let cache_ref = Arc::clone(&nf_cache);
            let gzip_cache_ref = Arc::clone(&gzip_cache);
            scope.spawn(move || {
                for req in srv.incoming_requests() {
                    handle_request(req, &root_ref, &root_canon_ref, &cache_ref, &gzip_cache_ref);
                }
            });
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpStream;

    #[test]
    fn byte_range_parsing_cases() {
        assert_eq!(parse_byte_range("bytes=0-9", 100), Ok(Some((0, 9))));
        assert_eq!(parse_byte_range("bytes=10-500", 100), Ok(Some((10, 99))));
        assert_eq!(parse_byte_range("bytes=50-", 100), Ok(Some((50, 99))));
        assert_eq!(parse_byte_range("bytes=-10", 100), Ok(Some((90, 99))));
        assert_eq!(parse_byte_range("bytes=-500", 100), Ok(Some((0, 99))));
        assert_eq!(parse_byte_range("bytes=100-", 100), Err(()));
        assert_eq!(parse_byte_range("bytes=20-10", 100), Err(()));
        assert_eq!(parse_byte_range("bytes=-0", 100), Err(()));
        assert_eq!(parse_byte_range("bytes=0-0", 0), Err(()));
        assert_eq!(parse_byte_range("items=0-5", 100), Ok(None));
        assert_eq!(parse_byte_range("bytes=0-1, 4-5", 100), Ok(None));
    }

    #[test]
    fn cache_control_rules() {
        assert_eq!(
            cache_control_for(
                "/static/app.js?v=abc123",
                Path::new("app.js"),
                "application/javascript; charset=utf-8"
            ),
            "public, max-age=31536000, immutable"
        );
        assert_eq!(
            cache_control_for(
                "/sw.js",
                Path::new("sw.js"),
                "application/javascript; charset=utf-8"
            ),
            "no-cache"
        );
        assert_eq!(
            cache_control_for(
                "/index.html",
                Path::new("index.html"),
                "text/html; charset=utf-8"
            ),
            "no-cache"
        );
        assert_eq!(
            cache_control_for(
                "/search.json",
                Path::new("search.json"),
                "application/json; charset=utf-8"
            ),
            "no-cache"
        );
        assert_eq!(
            cache_control_for("/img/a.webp", Path::new("a.webp"), "image/webp"),
            "public, max-age=86400"
        );
    }

    #[test]
    fn gzip_cache_evicts_by_budget_and_skips_oversized() {
        let mut cache = GzipCacheState::new();
        cache.insert(
            PathBuf::from("huge.bin"),
            (1, 1),
            vec![0u8; GZIP_CACHE_MAX_ITEM_BYTES + 1],
        );
        assert!(cache.map.is_empty());

        let chunk = 5 * 1024 * 1024;
        for i in 0..4usize {
            cache.insert(
                PathBuf::from(format!("f{i}")),
                (chunk as u64, 1),
                vec![i as u8; chunk],
            );
        }
        assert!(cache.total_bytes <= GZIP_CACHE_MAX_BYTES);
        assert!(cache.map.contains_key(&PathBuf::from("f3")));
        assert!(!cache.map.contains_key(&PathBuf::from("f0")));
    }

    fn send_raw_http(port: u16, raw_req: &str) -> String {
        let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) else {
            return String::new();
        };
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
        if stream.write_all(raw_req.as_bytes()).is_err() {
            return String::new();
        }
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    }

    #[test]
    fn http_range_immutable_and_security_headers() {
        let dir = std::env::temp_dir().join(format!("noesis-srv-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let Ok(()) = fs::create_dir_all(&dir) else {
            return;
        };
        let Ok(()) = fs::write(dir.join("data.bin"), b"0123456789abcdef") else {
            return;
        };
        let Ok(()) = fs::write(dir.join("app.js"), b"console.log(1);") else {
            return;
        };
        let Ok(root_canon) = dir.canonicalize() else {
            return;
        };
        let Ok(server) = Server::http("127.0.0.1:0") else {
            return;
        };
        let Some(port) = server.server_addr().to_ip().map(|a| a.port()) else {
            return;
        };
        let nf_cache: NotFoundCache = Arc::new(RwLock::new(None));
        let gzip_cache: GzipCache = Arc::new(RwLock::new(GzipCacheState::new()));
        let srv = Arc::new(server);
        let srv_t = Arc::clone(&srv);
        let root_t = dir.clone();
        let handle = std::thread::spawn(move || {
            for _ in 0..3 {
                if let Ok(req) = srv_t.recv() {
                    handle_request(req, &root_t, &root_canon, &nf_cache, &gzip_cache);
                }
            }
        });

        let r206 = send_raw_http(
            port,
            "GET /data.bin HTTP/1.1\r\nHost: localhost\r\nRange: bytes=2-5\r\nConnection: close\r\n\r\n",
        );
        assert!(r206.starts_with("HTTP/1.1 206"), "{r206}");
        assert!(r206.contains("Content-Range: bytes 2-5/16"), "{r206}");
        assert!(r206.contains("Accept-Ranges: bytes"), "{r206}");
        assert!(r206.contains("X-Frame-Options: SAMEORIGIN"), "{r206}");
        assert!(
            r206.contains("Referrer-Policy: strict-origin-when-cross-origin"),
            "{r206}"
        );
        assert!(r206.ends_with("2345"), "{r206}");

        let r416 = send_raw_http(
            port,
            "GET /data.bin HTTP/1.1\r\nHost: localhost\r\nRange: bytes=99-120\r\nConnection: close\r\n\r\n",
        );
        assert!(r416.starts_with("HTTP/1.1 416"), "{r416}");
        assert!(r416.contains("Content-Range: bytes */16"), "{r416}");
        assert!(r416.contains("Accept-Ranges: bytes"), "{r416}");

        let rimm = send_raw_http(
            port,
            "GET /app.js?v=12345 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        );
        assert!(rimm.starts_with("HTTP/1.1 200"), "{rimm}");
        assert!(
            rimm.contains("Cache-Control: public, max-age=31536000, immutable"),
            "{rimm}"
        );
        assert!(
            rimm.contains("Permissions-Policy: camera=(), microphone=(), geolocation=()"),
            "{rimm}"
        );

        let _ = handle.join();
        let _ = fs::remove_dir_all(&dir);
    }
}

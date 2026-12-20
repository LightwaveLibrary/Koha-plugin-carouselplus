//! Amazon cover images, built the way Koha's staff record page builds them.
//!
//! Amazon answers a missing cover with a 1x1 GIF and status 200, not an error,
//! so a cover only counts when the image it returns is bigger than 1x1.

use std::io::Read;
use std::time::Duration;

use ureq::tls::{Certificate, PemItem, RootCerts, TlsConfig, parse_pem};

/// Cover sizes Koha uses: M on the record page, L when you click it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Medium,
    Large,
}

pub fn amazon_url(isbn: &str, size: Size) -> String {
    let code = match size {
        Size::Medium => "MZZZZZZZ",
        Size::Large => "LZZZZZZZ",
    };
    format!("https://images-na.ssl-images-amazon.com/images/P/{isbn}.01.{code}.jpg")
}

/// Width and height of a GIF, PNG or JPEG, read from its header.
pub fn image_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.starts_with(b"GIF8") && bytes.len() >= 10 {
        let w = u16::from_le_bytes([bytes[6], bytes[7]]) as u32;
        let h = u16::from_le_bytes([bytes[8], bytes[9]]) as u32;
        return Some((w, h));
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.len() >= 24 {
        let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
        let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
        return Some((w, h));
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        return jpeg_size(bytes);
    }
    None
}

fn jpeg_size(b: &[u8]) -> Option<(u32, u32)> {
    let mut i = 2;
    while i + 9 < b.len() {
        if b[i] != 0xFF {
            i += 1;
            continue;
        }
        let marker = b[i + 1];
        // Start-of-frame markers carry the size; C4, C8 and CC are not frames.
        if (0xC0..=0xCF).contains(&marker) && ![0xC4, 0xC8, 0xCC].contains(&marker) {
            let h = u16::from_be_bytes([b[i + 5], b[i + 6]]) as u32;
            let w = u16::from_be_bytes([b[i + 7], b[i + 8]]) as u32;
            return Some((w, h));
        }
        if marker == 0xD8 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            i += 2;
            continue;
        }
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        i += 2 + len;
    }
    None
}

/// True when the image is a real cover rather than Amazon's 1x1 placeholder.
pub fn is_real_cover(bytes: &[u8]) -> bool {
    matches!(image_size(bytes), Some((w, h)) if w > 1 && h > 1)
}

/// Checks covers over HTTP. One agent is shared by all worker threads.
pub struct Checker {
    agent: ureq::Agent,
    /// Cover checks that got no answer from Amazon (network, TLS or HTTP errors).
    unanswered: std::sync::atomic::AtomicUsize,
}

/// The server's own certificate bundle, if it has one. Using it means a server behind
/// a proxy that the system trusts also works for the builder. Without one, the
/// certificates built into the builder are used.
const SYSTEM_BUNDLES: [&str; 3] = [
    "/etc/ssl/certs/ca-certificates.crt", // Debian, Ubuntu
    "/etc/pki/tls/certs/ca-bundle.crt",   // RHEL, Rocky, Alma
    "/etc/ssl/cert.pem",                  // Alpine and others
];

fn system_roots(ca_file: Option<&str>) -> Option<RootCerts> {
    let paths: Vec<&str> = match ca_file {
        Some(f) => vec![f],
        None => SYSTEM_BUNDLES.to_vec(),
    };
    for path in paths {
        let Ok(pem) = std::fs::read(path) else { continue };
        let certs: Vec<Certificate<'static>> = parse_pem(&pem)
            .filter_map(|item| match item {
                Ok(PemItem::Certificate(c)) => Some(c),
                _ => None,
            })
            .collect();
        if !certs.is_empty() {
            return Some(RootCerts::new_with_certs(&certs));
        }
    }
    None
}

impl Checker {
    /// `ca_file`: a PEM bundle to trust instead of the system's (optional).
    pub fn new(ca_file: Option<&str>) -> Self {
        let mut tls = TlsConfig::builder();
        if let Some(roots) = system_roots(ca_file) {
            tls = tls.root_certs(roots);
        }
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(10)))
            .user_agent("CarouselPlus cover check (Koha plugin)")
            .tls_config(tls.build())
            .build();
        Self { agent: config.into(), unanswered: Default::default() }
    }

    /// Checks one cover and says why it failed, for --check-cover.
    pub fn explain(&self, isbn: &str) -> String {
        let url = amazon_url(isbn, Size::Medium);
        match self.agent.get(&url).call() {
            Err(e) => format!("{url}: request failed: {e}"),
            Ok(mut resp) => {
                let mut buf = Vec::new();
                let _ = resp.body_mut().as_reader().take(64 * 1024).read_to_end(&mut buf);
                format!("{url}: {} bytes, size {:?}, real cover: {}", buf.len(), image_size(&buf), is_real_cover(&buf))
            }
        }
    }

    /// Fetches the medium cover and reports whether it is a real image.
    /// Only the first 64 KB are read: the header is all that is needed.
    pub fn has_cover(&self, isbn: &str) -> bool {
        let url = amazon_url(isbn, Size::Medium);
        let Ok(mut resp) = self.agent.get(&url).call() else {
            self.no_answer();
            return false;
        };
        let mut buf = Vec::with_capacity(4096);
        let reader = resp.body_mut().as_reader();
        if reader.take(64 * 1024).read_to_end(&mut buf).is_err() {
            self.no_answer();
            return false;
        }
        is_real_cover(&buf)
    }

    fn no_answer(&self) {
        self.unanswered.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// How many cover checks so far got no answer from Amazon.
    pub fn unanswered(&self) -> usize {
        self.unanswered.load(std::sync::atomic::Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The 43-byte 1x1 GIF Amazon sends when it has no cover.
    const PLACEHOLDER: [u8; 43] = [
        0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x01, 0x00, 0x01, 0x00, 0x80, 0x00, 0x00, 0xFF, 0xFF,
        0xFF, 0x00, 0x00, 0x00, 0x21, 0xF9, 0x04, 0x01, 0x00, 0x00, 0x00, 0x00, 0x2C, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x02, 0x02, 0x44, 0x01, 0x00, 0x3B,
    ];

    #[test]
    fn url_matches_koha() {
        assert_eq!(
            amazon_url("0141187761", Size::Medium),
            "https://images-na.ssl-images-amazon.com/images/P/0141187761.01.MZZZZZZZ.jpg"
        );
        assert!(amazon_url("0141187761", Size::Large).ends_with(".01.LZZZZZZZ.jpg"));
    }

    #[test]
    fn placeholder_is_not_a_cover() {
        assert_eq!(image_size(&PLACEHOLDER), Some((1, 1)));
        assert!(!is_real_cover(&PLACEHOLDER));
    }

    #[test]
    fn jpeg_size_is_read() {
        // SOI, an APP0 segment, then SOF0 with height 160 and width 107.
        let jpeg = [
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00,
            0xA0, 0x00, 0x6B, 0x03, 0x00, 0x00, 0x00, 0x00,
        ];
        assert_eq!(image_size(&jpeg), Some((107, 160)));
        assert!(is_real_cover(&jpeg));
    }

    #[test]
    fn garbage_is_not_a_cover() {
        assert!(!is_real_cover(b"<html>not found</html>"));
        assert!(!is_real_cover(&[]));
    }
}

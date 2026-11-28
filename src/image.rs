//! Images: bytes in, a pixmap the painter can scale into a box.
//!
//! The engine never opens sockets: a resolver supplied by the host turns `src`
//! into PNG bytes, and the result is cached for the frame. For an extension that
//! resolver is `/ext-static`; in tests it is a closure over generated pixels.

use std::collections::HashMap;

use tiny_skia::Pixmap;

pub type Resolver = Box<dyn Fn(&str) -> Option<Vec<u8>>>;

#[derive(Default)]
pub struct Resources {
    resolver: Option<Resolver>,
    cache: HashMap<String, Option<Pixmap>>,
}

impl Resources {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_resolver(resolver: Resolver) -> Self {
        Self {
            resolver: Some(resolver),
            cache: HashMap::new(),
        }
    }

    /// Decode (once) the image behind a `src`, if any. `data:` URIs are decoded
    /// here; everything else goes to the host resolver.
    pub fn pixmap(&mut self, src: &str) -> Option<&Pixmap> {
        if !self.cache.contains_key(src) {
            let bytes = if let Some(rest) = src.strip_prefix("data:") {
                data_uri(rest)
            } else {
                self.resolver.as_ref().and_then(|resolver| resolver(src))
            };
            let decoded = bytes.and_then(|bytes| Pixmap::decode_png(&bytes).ok());
            self.cache.insert(src.to_string(), decoded);
        }
        self.cache.get(src).and_then(|entry| entry.as_ref())
    }

    /// Intrinsic size, for layout when the markup does not declare one.
    pub fn size(&mut self, src: &str) -> Option<(f32, f32)> {
        self.pixmap(src)
            .map(|pixmap| (pixmap.width() as f32, pixmap.height() as f32))
    }
}

/// image/png;base64,.... payload of a data URI.
fn data_uri(rest: &str) -> Option<Vec<u8>> {
    let payload = rest.split(",").nth(1)?;
    base64_decode(payload)
}

/// Minimal base64: the alphabet, padding, and nothing else.
/// Exposed for the probe example: the same decoder the engine uses.
pub fn debug_base64(input: &str) -> Option<Vec<u8>> {
    base64_decode(input)
}

fn base64_decode(input: &str) -> Option<Vec<u8>> {
    let mut output = Vec::with_capacity(input.len() * 3 / 4);
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for byte in input.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' | b'\t' => continue,
            _ => return None,
        } as u32;
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((buffer >> bits) as u8);
        }
    }
    Some(output)
}


#[cfg(test)]
mod tests {
    use super::*;

    /// 1x1 PNG, the smallest honest data URI.
    const ONE_PIXEL: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

    #[test]
    fn decodes_a_data_uri() {
        let mut resources = Resources::new();
        let src = format!("data:image/png;base64,{ONE_PIXEL}");
        let pixmap = resources.pixmap(&src).expect("pixmap");
        assert_eq!((pixmap.width(), pixmap.height()), (1, 1));
    }

    #[test]
    fn the_decoder_produces_a_png() {
        let bytes = base64_decode(ONE_PIXEL).expect("base64");
        assert_eq!(bytes.len(), 70, "unexpected length");
        assert_eq!(&bytes[..8], &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
        match Pixmap::decode_png(&bytes) {
            Ok(pixmap) => assert_eq!((pixmap.width(), pixmap.height()), (1, 1)),
            Err(error) => panic!("decode: {error:?}"),
        }
    }

    #[test]
    fn base64_round_trips_known_bytes() {
        // "Man" is the canonical example: TWFu
        assert_eq!(base64_decode("TWFu").unwrap(), b"Man".to_vec());
    }
}

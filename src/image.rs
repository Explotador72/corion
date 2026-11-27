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

    /// Decode (once) the image behind a `src`, if any.
    pub fn pixmap(&mut self, src: &str) -> Option<&Pixmap> {
        if !self.cache.contains_key(src) {
            let decoded = self
                .resolver
                .as_ref()
                .and_then(|resolver| resolver(src))
                .and_then(|bytes| Pixmap::decode_png(&bytes).ok());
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

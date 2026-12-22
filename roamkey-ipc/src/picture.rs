//! The scaled-down wallpaper a host shows on a computer's tile
//! (feature 003, 2026-12-22 addition).
//!
//! A [`Picture`] is a small JPEG that shows the user's real wallpaper, so
//! unlike [`crate::thumb::Thumb`] it is private: it lives in memory only,
//! never goes into the LAN advertisement, and its contents never reach a
//! log ([`Picture`]'s `Debug` prints the size and nothing else).

use std::{fmt, sync::Arc};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// Longest side of a [`Picture`], in pixels.
pub const PICTURE_MAX_SIDE: u32 = 640;
/// Largest accepted [`Picture`], in bytes.
pub const PICTURE_MAX_BYTES: usize = 512 * 1024;

/// Every JPEG starts with a start-of-image marker and another marker.
const JPEG_MARKER: [u8; 3] = [0xff, 0xd8, 0xff];
/// Length of the base64 text of [`PICTURE_MAX_BYTES`] bytes.
const MAX_TEXT: usize = PICTURE_MAX_BYTES.div_ceil(3) * 4;
/// The standard alphabet (RFC 4648 section 4), used with `=` padding.
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// A scaled-down wallpaper as JPEG bytes. Cloning shares the bytes.
#[derive(Clone)]
pub struct Picture {
    jpeg: Arc<[u8]>,
    id: u64,
}

impl Picture {
    /// `None` when `jpeg` is empty, longer than [`PICTURE_MAX_BYTES`] or
    /// does not start like a JPEG. Whether it decodes is not checked here.
    pub fn new(jpeg: Vec<u8>) -> Option<Picture> {
        if jpeg.len() > PICTURE_MAX_BYTES || !jpeg.starts_with(&JPEG_MARKER) {
            return None;
        }
        let id = content_id(&jpeg);
        Some(Picture {
            jpeg: jpeg.into(),
            id,
        })
    }

    pub fn jpeg(&self) -> &[u8] {
        &self.jpeg
    }

    /// A number standing for the contents, used to ask a computer whether
    /// its wallpaper changed. Never 0: that means "I have none".
    pub fn id(&self) -> u64 {
        self.id
    }
}

/// 64-bit FNV-1a of the bytes, with 0 mapped to 1.
fn content_id(bytes: &[u8]) -> u64 {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, b| {
        (hash ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    hash.max(1)
}

impl PartialEq for Picture {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && (Arc::ptr_eq(&self.jpeg, &other.jpeg) || self.jpeg == other.jpeg)
    }
}

impl Eq for Picture {}

impl fmt::Debug for Picture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Picture({} bytes)", self.jpeg.len())
    }
}

fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - chunk.len()));
        for k in 0..4 {
            // n bytes fill n + 1 characters; the rest is padding.
            out.push(if k <= chunk.len() {
                char::from(B64[(n >> (18 - 6 * k) & 63) as usize])
            } else {
                '='
            });
        }
    }
    out
}

fn sextet(c: u8) -> Option<u32> {
    Some(u32::from(match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    }))
}

/// Inverse of [`encode`]. Accepts nothing `encode` would not have written:
/// no line breaks, no missing padding, no stray bits before the padding.
fn decode(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let groups = text.len() / 4;
    for (k, group) in text.chunks(4).enumerate() {
        let padding = if k + 1 < groups {
            0
        } else {
            group.iter().rev().take_while(|c| **c == b'=').count()
        };
        if padding > 2 {
            return None;
        }
        let mut n = 0u32;
        for c in &group[..4 - padding] {
            n = n << 6 | sextet(*c)?;
        }
        n <<= 6 * padding;
        let bytes = &n.to_be_bytes()[1..];
        let (data, stray) = bytes.split_at(3 - padding);
        if stray.iter().any(|b| *b != 0) {
            return None;
        }
        out.extend_from_slice(data);
    }
    Some(out)
}

impl Serialize for Picture {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&encode(&self.jpeg))
    }
}

impl<'de> Deserialize<'de> for Picture {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PictureVisitor;
        impl de::Visitor<'_> for PictureVisitor {
            type Value = Picture;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a JPEG picture as base64 text")
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Picture, E> {
                // The errors never quote the text: it is the picture.
                if v.len() > MAX_TEXT {
                    return Err(E::custom("picture is too large"));
                }
                decode(v)
                    .and_then(Picture::new)
                    .ok_or_else(|| E::custom("invalid picture"))
            }
        }
        deserializer.deserialize_str(PictureVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bytes that pass for a JPEG here, `len` of them.
    fn jpeg(len: usize) -> Vec<u8> {
        let mut v = JPEG_MARKER.to_vec();
        v.extend((0..len.saturating_sub(3)).map(|k| (k * 31 % 256) as u8));
        v
    }

    #[test]
    fn new_rejects_empty_oversized_and_non_jpeg_input() {
        assert!(Picture::new(Vec::new()).is_none());
        assert!(Picture::new(vec![0xff, 0xd8]).is_none());
        assert!(Picture::new(b"\x89PNG\r\n\x1a\n".to_vec()).is_none());
        assert!(Picture::new(jpeg(PICTURE_MAX_BYTES + 1)).is_none());
        let full = Picture::new(jpeg(PICTURE_MAX_BYTES)).unwrap();
        assert_eq!(full.jpeg().len(), PICTURE_MAX_BYTES);
        assert!(Picture::new(JPEG_MARKER.to_vec()).is_some());
    }

    #[test]
    fn id_is_stable_not_zero_and_follows_the_contents() {
        // FNV-1a test vectors.
        assert_eq!(content_id(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(content_id(b"abc"), 0xe71f_a219_0541_574b);
        // A known input whose FNV-1a hash is 0.
        assert_eq!(
            content_id(&[0xd5, 0x6b, 0xb9, 0x53, 0x42, 0x87, 0x08, 0x36]),
            1
        );
        let a = Picture::new(jpeg(100)).unwrap();
        assert_eq!(a.id(), Picture::new(jpeg(100)).unwrap().id());
        assert_ne!(a.id(), Picture::new(jpeg(101)).unwrap().id());
        assert_ne!(a.id(), 0);
    }

    #[test]
    fn clones_share_the_bytes_and_equality_compares_them() {
        let a = Picture::new(jpeg(50)).unwrap();
        let b = a.clone();
        assert!(Arc::ptr_eq(&a.jpeg, &b.jpeg));
        assert_eq!(a, b);
        assert_eq!(a, Picture::new(jpeg(50)).unwrap());
        assert_ne!(a, Picture::new(jpeg(51)).unwrap());
    }

    #[test]
    fn debug_shows_the_size_only() {
        let p = Picture::new(jpeg(1234)).unwrap();
        assert_eq!(format!("{p:?}"), "Picture(1234 bytes)");
    }

    #[test]
    fn base64_matches_the_rfc_vectors() {
        for (plain, text) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(encode(plain.as_bytes()), text);
            assert_eq!(decode(text).as_deref(), Some(plain.as_bytes()));
        }
        assert_eq!(encode(&[0xfb, 0xff, 0xbf]), "+/+/");
        let every: Vec<u8> = (0..=255).collect();
        assert_eq!(decode(&encode(&every)), Some(every));
    }

    #[test]
    fn base64_rejects_anything_not_canonical() {
        for text in [
            "Zg", "Zg=", "Zg===", "=Zg=", "Z===", "====", "Zg==Zg==", "Zm9v\n", "Zm-_", "Zh==",
            "Zm9=", "Zé=",
        ] {
            assert_eq!(decode(text), None, "{text:?}");
        }
    }

    #[test]
    fn serde_round_trip_at_every_padding() {
        for len in [3, 4, 5, 6, PICTURE_MAX_BYTES] {
            let p = Picture::new(jpeg(len)).unwrap();
            let json = serde_json::to_string(&p).unwrap();
            assert!(json.len() <= MAX_TEXT + 2);
            assert_eq!(serde_json::from_str::<Picture>(&json).unwrap(), p);
        }
        assert_eq!(
            serde_json::to_string(&Picture::new(JPEG_MARKER.to_vec()).unwrap()).unwrap(),
            "\"/9j/\""
        );
    }

    #[test]
    fn serde_rejects_bad_pictures_without_quoting_them() {
        // Not base64, not a JPEG, not a text.
        assert!(serde_json::from_str::<Picture>("\"/9j\"").is_err());
        assert!(serde_json::from_str::<Picture>("\"Zm9v\"").is_err());
        assert!(serde_json::from_str::<Picture>("\"\"").is_err());
        assert!(serde_json::from_str::<Picture>("42").is_err());
        // Too long: refused for its length, before decoding (this text is
        // not even valid base64).
        let long = format!("\"{}\"", "?".repeat(MAX_TEXT + 1));
        let err = serde_json::from_str::<Picture>(&long).unwrap_err();
        assert!(err.to_string().contains("too large"), "{err}");
        let err = serde_json::from_str::<Picture>("\"U0VDUkVU\"").unwrap_err();
        assert!(!err.to_string().contains("U0VDUkVU"), "{err}");
    }
}

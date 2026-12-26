// Profile pictures. The page crops and shrinks them itself; other people's browsers open them, so the
// server only keeps what a small square PNG needs, and nothing else that came along.

use base64::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::accounts::hex;

pub const SIDE: u32 = 160;
// (noise at that size, uncompressed)
const MOST: usize = 110_000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    /// changes with the picture, so a page only asks for it once
    pub version: String,
    pub png: String,
}

impl Picture {
    pub fn read(sent: &str) -> Option<Picture> {
        let png = BASE64_STANDARD.decode(sent.trim()).ok().filter(|b| b.len() <= MOST)?;
        let png = clean(&png)?;
        Some(Picture { version: hex(&Sha256::digest(&png)[..6]), png: BASE64_STANDARD.encode(png) })
    }
}

// The PNG with only the chunks that make up the image: no text, no animation, nothing after the end
fn clean(png: &[u8]) -> Option<Vec<u8>> {
    const START: &[u8] = b"\x89PNG\r\n\x1a\n";
    let mut rest = png.strip_prefix(START)?;
    let mut out = START.to_vec();
    let mut image = false;
    loop {
        let (length, _) = rest.split_first_chunk::<4>()?;
        let length = u32::from_be_bytes(*length) as usize;
        // length, name, data, checksum
        let chunk = rest.get(..length.checked_add(12)?)?;
        let (name, data) = (&chunk[4..8], &chunk[8..8 + length]);
        let first = out.len() == START.len();
        match name {
            b"IHDR" if first && length == 13 && data[..4] == SIDE.to_be_bytes() && data[4..8] == SIDE.to_be_bytes() => out.extend(chunk),
            _ if first => return None,
            b"IHDR" => return None,
            b"PLTE" | b"tRNS" => out.extend(chunk),
            b"IDAT" => {
                image = true;
                out.extend(chunk);
            }
            b"IEND" => {
                out.extend(chunk);
                return image.then_some(out);
            }
            _ => {}
        }
        rest = &rest[chunk.len()..];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(name: &[u8; 4], data: &[u8]) -> Vec<u8> {
        [&(data.len() as u32).to_be_bytes()[..], name, data, &[0; 4]].concat()
    }

    fn png(side: u32, more: &[Vec<u8>]) -> Vec<u8> {
        let header = [&side.to_be_bytes()[..], &side.to_be_bytes(), &[8, 6, 0, 0, 0]].concat();
        [b"\x89PNG\r\n\x1a\n".to_vec(), chunk(b"IHDR", &header), more.concat(), chunk(b"IEND", &[])].concat()
    }

    #[test]
    fn only_the_image_is_kept() {
        let image = chunk(b"IDAT", b"pixels");
        let plain = png(SIDE, &[image.clone()]);
        assert_eq!(clean(&plain).as_ref(), Some(&plain));
        let mut more = png(SIDE, &[chunk(b"tEXt", b"where I live"), chunk(b"acTL", &[0; 8]), image.clone()]);
        more.extend(b"<script>");
        assert_eq!(clean(&more), Some(plain.clone()));
        // too big, empty, cut off, a header twice, and not a PNG
        for bad in [png(30_000, &[image.clone()]), png(SIDE, &[]), plain[..plain.len() - 3].to_vec(), png(SIDE, &[chunk(b"IHDR", &[0; 13]), image]), b"<svg/>".to_vec(), Vec::new()] {
            assert_eq!(clean(&bad), None);
        }
        let read = Picture::read(&BASE64_STANDARD.encode(&more)).unwrap();
        assert_eq!((read.version.len(), read.png), (12, BASE64_STANDARD.encode(plain)));
        assert!(Picture::read("not base64").is_none());
        assert!(Picture::read(&BASE64_STANDARD.encode(png(SIDE, &[chunk(b"IDAT", &[0; MOST])]))).is_none());
    }
}

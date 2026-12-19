use super::{AtomId, Image, Layout, Line, R, SharedBytes, encoder::{Encoder, Parts}, meta};
use std::sync::Arc;

fn image(texts: &[&str]) -> (Image, Vec<AtomId>) {
    let mut encoder = Encoder::new(None);
    let atoms = texts.iter().map(|text| AtomId(encoder.atom(text))).collect();
    (encoder.finish(&Parts::default(), &[]).expect("valid image"), atoms)
}

struct Aligned {
    lines: Vec<Line>,
    len: usize,
}

impl AsRef<[u8]> for Aligned {
    fn as_ref(&self) -> &[u8] {
        // SAFETY: Line is two initialized integers; its padded allocation holds at least len bytes.
        unsafe { std::slice::from_raw_parts(self.lines.as_ptr().cast(), self.len) }
    }
}

fn shared(bytes: &[u8]) -> SharedBytes {
    let lines = bytes.chunks(16).map(|chunk| {
        let mut padded = [0u8; 16];
        padded[..chunk.len()].copy_from_slice(chunk);
        Line([u64::from_ne_bytes(padded[..8].try_into().unwrap()), u64::from_ne_bytes(padded[8..].try_into().unwrap())])
    }).collect();
    Arc::new(Aligned { lines, len: bytes.len() })
}

#[test]
fn unicode_and_empty_atoms_survive_writing_owned_loading_and_shared_loading() {
    let texts = ["", "relation_name", "λ", "汉字", "🦀", "prefix_é_suffix"];
    let (written, atoms) = image(&texts);
    let loaded = Image::open(written.bytes()).expect("owned image");
    let mapped = Image::open_shared(shared(written.bytes())).expect("shared image");
    for (atom, text) in atoms.into_iter().zip(texts) {
        assert_eq!(written.text(atom), text);
        assert_eq!(loaded.text(atom), text);
        assert_eq!(mapped.text(atom), text);
    }
}

#[test]
fn copied_string_pools_drop_unused_region_bytes_before_interning() {
    let (written, _) = image(&["a"]);
    let mut layout = Layout { counts: written.regions.map(|(_, count)| count) };
    layout.counts[R::StrBytes as usize] += 1;
    let placing = layout.place();
    let regions = placing.regions;
    let mut bytes = Image::over(super::Buf::Owned(placing.buf), placing.len).bytes().to_vec();
    for (r, &(from, count)) in written.regions.iter().enumerate() {
        let to = regions[r].0;
        let len = count * super::WIDTH[r] as usize;
        bytes[to..to + len].copy_from_slice(&written.bytes()[from..from + len]);
    }
    bytes[regions[R::StrBytes as usize].0 + 1] = b'x';
    let owned = Image::open(&bytes).expect("unused region bytes are allowed");
    let mapped = Image::open_shared(shared(&bytes)).expect("shared image");
    for loaded in [owned, mapped] {
        let mut pool = loaded.strings();
        let first = pool.find("a").expect("original atom");
        assert_eq!(pool.text(first), "a");
        let added = pool.intern("é");
        assert_eq!(pool.text(added), "é");
    }
}

#[test]
fn writers_reject_every_invalid_single_byte_before_text_reads() {
    for byte in 0x80..=0xff {
        let mut layout = Layout::default();
        layout.set(R::Meta, meta::WORDS);
        layout.set(R::StrBytes, 1);
        layout.set(R::StrEnds, 1);
        let mut placing = layout.place();
        placing.u8s(R::StrBytes)[0] = byte;
        placing.u32s(R::StrEnds)[0] = 1;
        let error = placing.finish().err().expect("invalid UTF-8 is refused");
        assert!(error.contains("a string is not UTF-8"), "{byte:#x}: {error}");
    }
}

#[test]
fn writers_reject_atom_boundaries_inside_unicode_codepoints() {
    for text in ["λ", "汉", "🦀"] {
        for split in 1..text.len() {
            let mut layout = Layout::default();
            layout.set(R::Meta, meta::WORDS);
            layout.set(R::StrBytes, text.len());
            layout.set(R::StrEnds, 2);
            let mut placing = layout.place();
            placing.u8s(R::StrBytes).copy_from_slice(text.as_bytes());
            placing.u32s(R::StrEnds).copy_from_slice(&[split as u32, text.len() as u32]);
            let error = placing.finish().err().expect("split codepoint is refused");
            assert!(error.contains("a string is not UTF-8"), "{text:?} at {split}: {error}");
        }
    }
}

#[test]
fn writers_refuse_out_of_bounds_and_descending_string_ends() {
    for ends in [[1, 3], [2, 1]] {
        let mut layout = Layout::default();
        layout.set(R::Meta, meta::WORDS);
        layout.set(R::StrBytes, 2);
        layout.set(R::StrEnds, 2);
        let mut placing = layout.place();
        placing.u8s(R::StrBytes).copy_from_slice(b"ab");
        placing.u32s(R::StrEnds).copy_from_slice(&ends);
        let error = placing.finish().err().expect("bad string bounds are refused");
        assert!(error.contains("string ends"), "{ends:?}: {error}");
    }
}

#[test]
fn corrupt_utf8_is_refused_by_both_owned_and_shared_image_open() {
    let (valid, _) = image(&["safe"]);
    let (offset, _) = valid.region(R::StrBytes);
    let mut bytes = valid.bytes().to_vec();
    bytes[offset] = 0xff;
    assert!(Image::open(&bytes).err().expect("owned UTF-8 refusal").contains("a string is not UTF-8"));
    assert!(Image::open_shared(shared(&bytes)).err().expect("shared UTF-8 refusal").contains("a string is not UTF-8"));
}

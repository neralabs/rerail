//! Where rule images live (decision 0264): shipped with the engine, and a store per engine build for the rest.
//!
//! - **Shipped.** A bundle of images (`Bundle`), built once for the engine's library and packs and placed beside the
//!   engine (`rerail-library.images`, or `RERAIL_SHIPPED_IMAGES`). It is mapped from its file, not read: a run
//!   touches the pages of the images it opens. Each image is 16-byte aligned in it, as `program_image::Image` keeps
//!   its words, so a reader that holds mapped memory can read one in place.
//! - **Per build.** An image the bundle does not hold (a library file or a pack edited since it was built) is made
//!   and kept in a store every project of the engine's build shares (`store`): a second project, or the next run,
//!   reads it there. The bundle is its seed: a lookup reads the bundle first, so the store holds only what differs.
//!
//! An image's key names the engine's build, the image format and the bytes it was made from, so a bundle built by
//! another build, or for other files, is never read: its keys are not asked for.
//!
//! The bundle's layout: `RRIMAGES`, the version (u32) and the count (u32); then one entry per image, sorted by key:
//! the key's sha256 (32 bytes), the offset and the length (u64 each); then the images, each at a 16-byte boundary.

use rerail_blocks::vector::Vector;
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use crate::content_store::{ContentStore, HashKey, SourceId};

const MAGIC: &[u8; 8] = b"RRIMAGES";
const VERSION: u32 = 1;
const HEADER: usize = 16;
const ENTRY: usize = 48;
/// Ceiling on shipped rule-image bundle size (512 MiB) to bound memory before leaking into `'static`.
const MAX_BUNDLE_BYTES: u64 = 512 << 20;

/// A bundle of images, mapped from its file (`open`).
pub struct Bundle {
    bytes: &'static [u8],
    count: usize,
}

impl Bundle {
    /// The bundle in `path`, checked: its header, and every entry inside the file. `None` when there is none, or it
    /// is not a bundle of this version. Validates completely before leaking into `'static`.
    pub fn open(path: &Path) -> Option<Bundle> {
        use std::io::Read;
        let mut file = std::fs::File::open(path).ok()?;
        let file_len_u64 = file.metadata().ok()?.len();
        if file_len_u64 < HEADER as u64 || file_len_u64 > MAX_BUNDLE_BYTES {
            return None;
        }
        let len = usize::try_from(file_len_u64).ok()?;
        let mut hdr = [0u8; HEADER];
        file.read_exact(&mut hdr).ok()?;
        if &hdr[..8] != MAGIC || u32::from_le_bytes(hdr[8..12].try_into().ok()?) != VERSION {
            return None;
        }
        let count = u32::from_le_bytes(hdr[12..16].try_into().ok()?) as usize;
        let table_end = count.checked_mul(ENTRY).and_then(|n| HEADER.checked_add(n))?;
        if table_end > len {
            return None;
        }
        let mut owned = vec![0u128; len.div_ceil(16)].into_boxed_slice();
        {
            // SAFETY: `owned` holds at least `len` bytes, 16-byte aligned.
            let bytes = unsafe { std::slice::from_raw_parts_mut(owned.as_mut_ptr().cast::<u8>(), len) };
            bytes[..HEADER].copy_from_slice(&hdr);
            file.read_exact(&mut bytes[HEADER..]).ok()?;
            for k in 0..count {
                let e = &bytes[HEADER + k * ENTRY..HEADER + (k + 1) * ENTRY];
                let off = usize::try_from(u64::from_le_bytes(e[32..40].try_into().ok()?)).ok()?;
                let ilen = usize::try_from(u64::from_le_bytes(e[40..48].try_into().ok()?)).ok()?;
                if off < table_end || off.checked_add(ilen).is_none_or(|end| end > len) || !off.is_multiple_of(16) {
                    return None;
                }
            }
        }
        let leaked: &'static mut [u128] = Box::leak(owned);
        // SAFETY: `leaked` holds at least `len` initialized bytes, never freed.
        let bytes: &'static [u8] = unsafe { std::slice::from_raw_parts(leaked.as_ptr().cast::<u8>(), len) };
        Some(Bundle { bytes, count })
    }

    fn entry(&self, k: usize) -> (&[u8], usize, usize) {
        let e = &self.bytes[HEADER + k * ENTRY..HEADER + (k + 1) * ENTRY];
        let word = |at: usize| u64::from_le_bytes(e[at..at + 8].try_into().expect("eight bytes")) as usize;
        (&e[..32], word(32), word(40))
    }

    /// The image kept under `key`.
    pub fn get(&self, key: HashKey) -> Option<&'static [u8]> {
        let want = key.sha256_bytes()?;
        let (mut lo, mut hi) = (0, self.count);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let (k, off, len) = self.entry(mid);
            match k.cmp(want.as_slice()) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => return Some(&self.bytes[off..off + len]),
            }
        }
        None
    }

    /// How many images it holds.
    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
}

/// An image in the shipped bundle's bytes, held as an image's bytes are (`program_image::SharedBytes`).
struct InBundle(&'static [u8]);

impl AsRef<[u8]> for InBundle {
    fn as_ref(&self) -> &[u8] {
        self.0
    }
}

/// The image the shipped bundle keeps under `key`, read in its mapping (decision 0464): at 16 bytes, as the bundle
/// places each.
pub fn shipped_image(key: HashKey) -> Option<crate::code_rule_dsl::logic::program_image::SharedBytes> {
    shipped().and_then(|b| b.get(key)).map(|b| Arc::new(InBundle(b)) as _)
}

/// A program image `read_image` found: its bytes where they are held, and the store's source for it (`None` for one
/// shipped with the engine).
pub type ImageFound = (crate::code_rule_dsl::logic::program_image::SharedBytes, Option<SourceId>);

/// The program image under `key`, read where it is held (decision 0464): in the shipped bundle's bytes, else the
/// store's, mapped from its segment (every object is in one); never copied.
pub fn read_image(store: Option<&ContentStore>, key: HashKey) -> Option<ImageFound> {
    read_images(store, &[key]).pop().flatten()
}

/// `read_image` of many keys, in their order, in a few statements.
pub fn read_images(store: Option<&ContentStore>, keys: &[HashKey]) -> Vec<Option<ImageFound>> {
    let mut out: Vec<Option<ImageFound>> = keys.iter().map(|key| shipped_image(*key).map(|b| (b, None))).collect();
    let shipped_count = out.iter().filter(|f| f.is_some()).count();
    crate::code_rule_dsl::prof::count("rr.image_shipped", shipped_count);
    let Some(store) = store else { return out };
    let asked: Vector<usize> = (0..keys.len()).filter(|&i| out[i].is_none()).collect();
    let asked_keys: Vec<HashKey> = asked.iter().map(|&i| keys[i]).collect();
    let (Ok(ids), Ok(bytes)) = (store.sources_by_aliases(&asked_keys), store.sources_by_alias_in_place(&asked_keys)) else { return out };
    for ((&i, id), b) in asked.iter().zip(ids).zip(bytes) {
        if let (Some(id), Some(b)) = (id, b) {
            out[i] = Some((Arc::new(b) as _, Some(id)));
        }
    }
    out
}

/// The bundle shipped with the engine: `RERAIL_SHIPPED_IMAGES` (a path, or `off`), else `rerail-library.images`
/// beside the engine's executable.
pub fn shipped() -> Option<&'static Bundle> {
    static SHIPPED: OnceLock<Option<Bundle>> = OnceLock::new();
    SHIPPED
        .get_or_init(|| {
            let path = match std::env::var("RERAIL_SHIPPED_IMAGES") {
                Ok(v) if v == "off" => return None,
                Ok(v) => PathBuf::from(v),
                Err(_) => std::env::current_exe().ok()?.parent()?.join("rerail-library.images"),
            };
            let bundle = Bundle::open(&path)?;
            crate::code_rule_dsl::logic::profile::decision("shipped images (decision 0264)", || format!("{} images, from {}", bundle.len(), path.display()));
            Some(bundle)
        })
        .as_ref()
}

/// The entry kept under `key` (a group of automata, a phase 0 graph: bytes their reader decodes, not a program image,
/// which `read_image` reads in place): the shipped bundle's, else `store`'s, with its source there (for its lease).
pub fn read(store: Option<&ContentStore>, key: HashKey) -> Option<(Cow<'static, [u8]>, Option<SourceId>)> {
    if let Some(bytes) = shipped().and_then(|b| b.get(key)) {
        crate::code_rule_dsl::prof::count("rr.image_shipped", 1);
        return Some((Cow::Borrowed(bytes), None));
    }
    let store = store?;
    let id = store.source_by_alias(key).ok()??;
    let bytes = store.get_source(id).ok()?;
    Some((Cow::Owned(bytes), Some(id)))
}

/// With `RERAIL_EXPORT_IMAGES=<dir>`, `bytes` written there as `<key>.img` too: what a bundle is packed from
/// (`pack`).
pub fn export(key: HashKey, bytes: &[u8]) {
    let Some(dir) = std::env::var_os("RERAIL_EXPORT_IMAGES") else { return };
    let Some(digest) = key.sha256_bytes() else { return };
    let dir = PathBuf::from(dir);
    let _ = std::fs::create_dir_all(&dir);
    let name: String = rerail_prof::code_rule_dsl::prof::lower_hex(&digest[..]);
    let (tmp, path) = (dir.join(format!("{name}.tmp{}", std::process::id())), dir.join(format!("{name}.img")));
    if std::fs::write(&tmp, bytes).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

/// The bundle of the images exported to `dir` (`export`), written to `out`: how many it holds.
pub fn pack(dir: &Path, out: &Path) -> std::io::Result<usize> {
    let mut images: Vec<([u8; 32], Vec<u8>)> = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let Some(stem) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".img")) else { continue };
        if stem.len() != 64 {
            continue;
        }
        let mut key = [0u8; 32];
        for (i, b) in key.iter_mut().enumerate() {
            *b = u8::from_str_radix(&stem[2 * i..2 * i + 2], 16).map_err(|e| std::io::Error::other(e.to_string()))?;
        }
        images.push((key, std::fs::read(&path)?));
    }
    images.sort_by_key(|a| a.0);
    let mut head = Vec::with_capacity(HEADER + images.len() * ENTRY);
    head.extend_from_slice(MAGIC);
    head.extend_from_slice(&VERSION.to_le_bytes());
    head.extend_from_slice(&(images.len() as u32).to_le_bytes());
    let mut at = (HEADER + images.len() * ENTRY).next_multiple_of(16);
    let mut body = Vec::new();
    for (key, bytes) in &images {
        head.extend_from_slice(key);
        head.extend_from_slice(&(at as u64).to_le_bytes());
        head.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        body.extend_from_slice(bytes);
        let end = (at + bytes.len()).next_multiple_of(16);
        body.resize(body.len() + (end - at - bytes.len()), 0);
        at = end;
    }
    head.resize((HEADER + images.len() * ENTRY).next_multiple_of(16), 0);
    let tmp = out.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, [head, body].concat())?;
    std::fs::rename(&tmp, out)?;
    Ok(images.len())
}

#[cfg(test)]
mod hardening_tests {
    use super::*;

    #[test]
    fn bundle_open_rejects_bad_magic_and_oob_entry_without_leaking() {
        let dir = std::env::temp_dir().join(format!("rerail-rrimages-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // Bad magic rejected before allocation/leak.
        let bad_magic = dir.join("bad.images");
        std::fs::write(&bad_magic, b"NOTMAGIC\x01\x00\x00\x00\x00\x00\x00\x00").unwrap();
        assert!(Bundle::open(&bad_magic).is_none());

        // Entry pointing past EOF rejected cleanly.
        let oob = dir.join("oob.images");
        let mut raw = Vec::new();
        raw.extend_from_slice(MAGIC);
        raw.extend_from_slice(&VERSION.to_le_bytes());
        raw.extend_from_slice(&1u32.to_le_bytes());
        raw.extend_from_slice(&[0u8; 32]); // key
        raw.extend_from_slice(&64u64.to_le_bytes()); // off
        raw.extend_from_slice(&1024u64.to_le_bytes()); // len past EOF
        std::fs::write(&oob, &raw).unwrap();
        assert!(Bundle::open(&oob).is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }
}

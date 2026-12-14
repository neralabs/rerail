//! The reads layer of a batch's views' directory (decision 0353 step 3 on the CPU): each document's row written on
//! its document's first read through the views, beside its search layer (`made::directory`). A row names its entry
//! (`ViewDoc`), its tape, its lines and its source where they lie (its homes, `3i` to `3i + 2`) and its tape's view; the host's
//! reads (`rerail_tape_format::view_reads::Doc`) and the device's (`device_chunk::views_in_place`) read the same row.
//! Nothing here holds a view's rows: a row is read off the tape.

use super::Docs;
use crate::code_rule_dsl::facts::vtab::ZCache;
use crate::code_rule_dsl::facts::vtab::syntax::view_docs::ViewEntry;
use crate::code_rule_dsl::tape::placed;
use rerail_clif::view_reads::{ViewDir, ViewDoc, ViewHome, ViewRow};
use rerail_tape_format::view_reads::{Doc, Tape};
use std::sync::{Arc, OnceLock};

/// A document's row of the reads layer, once written.
pub struct RowReads {
    /// Its entry, in the batch's block: none for a document with no tape the views read (no nodes, and its `Loc`
    /// rows not the reads').
    pub entry: Option<ViewEntry>,
    /// Whether it has nodes (else its rows are its `Loc` views' alone).
    pub nodes: bool,
    /// Whether its `Loc` rows are the reads' (`ViewEntry::locs`, its tape read).
    pub locs: bool,
    /// Whether the device reads its tape, its lines, and its source, where they lie (each in a slab).
    pub tape_device: bool,
    pub lines_device: bool,
    pub source_device: bool,
    /// The slabs its tape, its lines and its source lie in, which a pass that reads them makes resident.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub slabs: Vec<rerail_device::device::Buffer>,
}

/// The batch's reads layer: each row's, once written (or why it could not be), and the 16z cache the rows share.
pub(super) struct Layer {
    rows: Box<[OnceLock<Result<RowReads, &'static str>>]>,
    /// The 16z documents' cache (decision 0353 step 4b, `view::cache`): the batch's (`Docs::cache`), which the host's
    /// reads of its tapes decode into, home `3n` of the directory from the first 16z row: every reader shares it.
    cache: OnceLock<Option<ZCache>>,
    /// The cache's counts when the batch began to read it (`view::cache::begin`): a cache kept from an earlier batch
    /// has that one's, and the batch reports its own (`report`).
    began: OnceLock<rerail_clif::view::cache::Counts>,
    /// The codes' directory as the device reads it (decision 0697): the binary's, wrapped in place for the device
    /// (no copy) where the device's reads are set up, home `2n + 1`'s device address.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    codes: OnceLock<Option<rerail_device::device::Buffer>>,
    /// The homes no block holds (a tape's, lines' or source's own vector, a cache of the host's words), each given a
    /// ledger, and so a descriptor (decision 0740), for the layer's life: the directory names every home by one.
    held: std::sync::Mutex<Vec<rerail_blocks::ledger::Tracked<()>>>,
}

impl Layer {
    pub(super) fn new(n: usize) -> Layer {
        Layer {
            rows: (0..n).map(|_| OnceLock::new()).collect(),
            cache: OnceLock::new(),
            began: OnceLock::new(),
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            codes: OnceLock::new(),
            held: std::sync::Mutex::new(Vec::new()),
        }
    }

    /// The home `len` bytes at host address `host` are, as a directory names it (decision 0740): the reference of the
    /// block holding them, or of a ledger of their own the layer holds where no block does.
    fn home(&self, host: u64, len: usize) -> Result<u64, &'static str> {
        // No bytes (an empty source, at a dangling address): nothing to read, no reference.
        if len == 0 {
            return Ok(0);
        }
        if let Some(r) = rerail_blocks::descriptor::of_address(host as usize) {
            return Ok(r);
        }
        let own = rerail_blocks::ledger::Tracked::new((), host as *mut u8, len);
        let r = rerail_blocks::descriptor::refer(own.ledger().descriptor(), 0).ok_or("views.refused.home")?;
        self.held.lock().unwrap_or_else(|e| e.into_inner()).push(own);
        Ok(r)
    }

    /// Its cache's counts to the profile, while it holds its bytes: what the batch counted (`began`), with its hit
    /// rate (`Counts::named`).
    fn report(&self) {
        if let Some(Some(cache)) = self.cache.get()
            && cache.cache.is_held()
        {
            let counts = cache.counts();
            let counts = self.began.get().map_or(counts, |before| counts.since(before));
            for (name, n) in counts.named() {
                crate::code_rule_dsl::prof::count(name, n as usize);
            }
        }
    }

    /// The ledger it gave the home at host address `host` (`home`), where it gave one: the home's bytes are going.
    fn let_go_of_home(&self, host: usize) {
        self.held.lock().unwrap_or_else(|e| e.into_inner()).retain(|own| own.ledger().base() != host);
    }
}

/// The cache's counts in the profile when the batch goes, where its bytes did not go before (`Docs::let_go_of_caches`).
impl Drop for Layer {
    fn drop(&mut self) {
        self.report();
    }
}

impl Docs {
    /// Lets go of the bytes of its 16z caches (`ZCache::let_go`): the batch's and its documents' own (one projected
    /// alone), each cache's counts to the profile first and the ledger the reads layer gave its home. For a batch a
    /// session holds for its next run (decision 0616), its run over, so no read of it runs: the caches are a run's
    /// working memory, and a batch held between runs keeps none (a device lease goes back to the pool once no queued
    /// work reaches it). A read in a later run has a cache's bytes again, empty.
    pub(in crate::code_rule_dsl::facts::vtab::syntax) fn let_go_of_caches(&self) {
        self.layer.report();
        let mut caches: Vec<&Arc<rerail_tape_format::f16::ZCache>> = self.context.cache.iter().collect();
        caches.extend(self.made_projections().filter_map(|p| p.cache()));
        for cache in caches {
            if cache.is_held() {
                self.layer.let_go_of_home(cache.at() as usize);
                cache.let_go();
            }
        }
    }

    /// Document `i`'s row of the reads layer, written on the first ask (its document made): `Err` with why where its
    /// views are not read through the directory (counted once, by why).
    pub fn reads(&self, i: usize) -> Result<&RowReads, &'static str> {
        self.layer.rows[i]
            .get_or_init(|| {
                let r = self.write_row(i);
                if let Err(why) = r {
                    crate::code_rule_dsl::prof::count(why, 1);
                }
                r
            })
            .as_ref()
            .map_err(|&w| w)
    }

    /// The 16z cache, where a row made it.
    pub fn zcache_made(&self) -> Option<&ZCache> {
        self.layer.cache.get().and_then(Option::as_ref)
    }

    /// The 16z cache the rows share: the batch's (`Docs::cache`, made with the batch: `syntax::batch_cache`, in the
    /// device's memory where there is a device), named by the directory (`ViewDir::cache`, home `3n`) from the first
    /// 16z row. None where the batch has none, or its entries are smaller than `entry` bytes.
    pub fn zcache(&self, entry: usize) -> Option<&ZCache> {
        self.layer
            .cache
            .get_or_init(|| {
                let cache = self.cache()?;
                // The device's buffer where the batch's cache is in the device's memory (the pool's lease).
                #[cfg(any(target_os = "macos", target_os = "linux", windows))]
                let buffer = cache.with_holder(|h| h.downcast_ref::<rerail_accel::gpu::shared::Pooled>().map(|lease| lease.device_buffer().clone()));
                let cache = ZCache {
                    cache: Arc::clone(cache),
                    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
                    buffer,
                    entry: cache.entry_size(),
                };
                // The batch begins to read it: a hit on an entry made before is carried, and what it counts from here
                // is its own (a cache kept from an earlier batch, `syntax::batch_cache`).
                // SAFETY: the cache's first byte, which it holds; its header's words are written by atomics alone.
                unsafe { rerail_clif::view::cache::begin(cache.cache.at()) };
                let _ = self.layer.began.set(cache.counts());
                // Its home, `3n`: the directory names it (`ViewDir::cache`, its number + 1), by its block's descriptor.
                let n = super::HOMES * self.len();
                let r = self.layer.home(cache.cache.at() as u64, cache.cache.bytes()).ok()?;
                let dir = self.dir().cast_mut();
                // SAFETY: the directory's home `3n` and its `cache` field, in the batch's block: the reads layer's,
                // which no reader reads before a 16z row (written after this) names it.
                unsafe {
                    ViewDir::homes_mut(dir).add(n).write(ViewHome { r });
                    (&raw mut (*dir).cache).write(n as u32 + 1);
                }
                Some(cache)
            })
            .as_ref()
            .filter(|c| c.entry >= entry)
    }

    /// The codes' directory's device buffer (`Layer::codes`), which a launch that reads the batch binds (its home is
    /// the directory's by its fixed descriptor, `made::directory`): none without a device. A device that refuses the binary's memory is an error, never a copy (decision 0353). Made where the
    /// device's reads of the batch are set up (`device_chunk::build_views`), before any of its rows is read there.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub fn codes_device(&self) -> Option<&rerail_device::device::Buffer> {
        self.layer
            .codes
            .get_or_init(|| {
                placed::device()?;
                // The binary's directory, wrapped once and held as long as the device (`Shared::wrap_static`): a wrap
                // released with this layer left the directory's pages unreadable on Metal.
                let buffer = rerail_device::shared::get()?
                    .wrap_static(rerail_tape_format::codes_dir::bytes())
                    .unwrap_or_else(|e| panic!("the device's wrap of the codes' directory: {e}"));
                Some(buffer)
            })
            .as_ref()
    }

    /// Document `i`'s row written: its entry, its tape, lines and source in their homes, its view.
    fn write_row(&self, i: usize) -> Result<RowReads, &'static str> {
        let p = &self[i];
        let b = &self.context.block;
        if !Arc::ptr_eq(p.block(), b) {
            return Err("views.refused.block");
        }
        // Its row names its entry, whatever else it reads: a file of no tape read still has its `doc` row, read in its
        // entry (`view_doc`: its key, its path's and module's atoms, which `tape_rows::derive` writes there, before or
        // after this). The entry lies in the block from the projection's making; where no tape is read, no other view
        // has a row of it, and the reads layer has no entry (`read`: None).
        let dir = self.dir().cast_mut();
        // Its offset in the block, 32 bits (decision 0740): a block's offsets fit them, as a reference's do.
        let entry = u32::try_from(b.offset_of(p.entry().0.as_ptr())).map_err(|_| "views.refused.offset_past_4g")?;
        // SAFETY: row `i`'s entry field, in the batch's block: the reads layer's, written only here (once, in the row's
        // `OnceLock`); the entry is the projection's, in the same block.
        unsafe { (&raw mut (*ViewDir::block_rows(dir).add(ViewDir::row_at(dir, i as u32) as usize)).entry).write(entry) };
        let nodes = p.len() > 0;
        // The `Loc` rows are the reads' where the positions are a file's own tree's or a placement in the block.
        let locs = p.extra.is_some() && (p.locs() == 0 || ViewEntry::locs(p).is_some());
        if !locs && p.locs() > 0 {
            let why = match p.extra.as_ref().and_then(|x| x.host.as_ref()).map(|(_, place)| place) {
                Some(crate::code_rule_dsl::facts::vtab::syntax::Placement::Copied { .. }) => "views.refused.locs.guest_copied",
                Some(crate::code_rule_dsl::facts::vtab::syntax::Placement::Mapped { .. }) => "views.refused.locs.guest_mapped",
                Some(crate::code_rule_dsl::facts::vtab::syntax::Placement::At(_)) => "views.refused.locs.guest_at",
                Some(crate::code_rule_dsl::facts::vtab::syntax::Placement::Segments(_)) => "views.refused.locs.guest_segments",
                None => "views.refused.locs",
            };
            crate::code_rule_dsl::prof::count(why, 1);
        }
        let empty = RowReads {
            entry: None,
            nodes,
            locs: false,
            tape_device: false,
            lines_device: false,
            source_device: false,
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            slabs: Vec::new(),
        };
        if !nodes && !(locs && p.locs() > 0) {
            return Ok(RowReads { locs, ..empty });
        }
        let tape = p.facts.tape.as_ref().ok_or("views.refused.no_tape");
        let in_place = tape.and_then(|t| t.in_place().map(|(bytes, view)| (t, bytes, view)).map_err(|_| "views.refused.not_in_place"));
        let (tape, bytes, mut view) = match in_place {
            Ok(t) => t,
            Err(why) if nodes => return Err(why),
            Err(why) => {
                // A document of `Loc` rows alone whose tape is not read: those are made.
                crate::code_rule_dsl::prof::count(why, 1);
                return Ok(empty);
            }
        };
        let tape_home = placed::home_of(tape.image().room(), bytes);
        // Its lines, read where they lie (its places' lines: a guest's are its host's, `Locs::place_lines`): the lines'
        // index (decision 0612), in the document's tape or in a slab's room beside it.
        let table = p.extra.as_deref().map_or(&p.facts.lines, |x| x.place_lines());
        let line_bytes = table.index();
        let lines_home = placed::home_of(table.room(), line_bytes);
        // Its own source, read where it lies (a node's text: `view_text_span`, decision 0287 §2): in a slab's room
        // where it was loaded there (0353 step 7, row 13), else a home of its own no device reads.
        let source = &p.facts.source;
        let source_home = placed::home_of(source.home().room(), source.as_bytes());
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        let on_device = |h: &placed::HomeOf| h.device.is_some();
        #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
        let on_device = |_: &placed::HomeOf| false;
        let (tape_gpu, lines_gpu, source_gpu) = (on_device(&tape_home), on_device(&lines_home), on_device(&source_home));
        // Each home by its block's descriptor (decision 0740), what every executor resolves through its own table.
        let refs = [
            self.layer.home(tape_home.host, tape_home.at as usize + bytes.len())?,
            self.layer.home(lines_home.host, lines_home.at as usize + line_bytes.len())?,
            self.layer.home(source_home.host, source_home.at as usize + source.len())?,
        ];
        // Each one's offset in its home, 32 bits (decision 0740).
        let offsets = [tape_home.at, lines_home.at, source_home.at].map(u32::try_from);
        let [Ok(t), Ok(l), Ok(o)] = offsets else { return Err("views.refused.offset_past_4g") };
        let offsets = [t, l, o];
        // A 16z tape's reads decode its blocks into the batch's cache: its entry size in the view, its reads checked
        // (shared). The view names no cache (decision 0749, step 3'd): the directory does (`ViewDir::cache`, the
        // batch's reference to it in its block's header), and every read takes the cache's first byte from there.
        if view.format == rerail_clif::view::F16Z_FORMAT {
            let cache = self.zcache(view.columns[3] as usize).ok_or("views.refused.zcache_small")?;
            (view.columns[3], view.columns[4]) = (cache.entry as u32, 1);
        }
        // A text read as text only has no dialect, and no nodes (`ViewEntry::new` reads no kind of it); a document
        // with nodes and none is refused.
        let dialect = self.context.dialects.get(p.tag());
        if dialect.is_none() && nodes {
            return Err("views.refused.no_dialect");
        }
        // Its node cells' base (decision 0724 §9): the makers' reads give a node's cell as it and its tape position
        // (`TapeView::cells`, plus one; 0 where its role's region had no room).
        view.cells = self.base(i).map_or(0, |b| b + 1);
        let entry = ViewEntry::new(b, p, dialect, self.names());
        let dir = self.dir().cast_mut();
        // SAFETY: row `i` and its homes `3i` to `3i + 2`, in the batch's block: the reads layer's fields, which only
        // this write writes (once, in the row's `OnceLock`), and the search layer's readers do not read.
        unsafe {
            let homes = ViewDir::homes_mut(dir).add(super::HOMES * i);
            for (j, r) in refs.into_iter().enumerate() {
                homes.add(j).write(ViewHome { r });
            }
            let at = ViewDir::block_rows(dir).add(ViewDir::row_at(dir, i as u32) as usize);
            debug_assert_eq!((*at).entry as usize, b.offset_of(entry.desc()), "a projection's entry is the one written above");
            (&raw mut (*at).tape).write(offsets[0]);
            (&raw mut (*at).lines).write(offsets[1]);
            (&raw mut (*at).source).write(offsets[2]);
            (&raw mut (*at).view).write(view);
            (&raw mut (*at).bytes).write(u32::try_from(bytes.len()).map_err(|_| "views.refused.tape_past_4g")?);
        }
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        let slabs: Vec<rerail_device::device::Buffer> = [&tape_home, &lines_home, &source_home].into_iter().filter_map(|h| h.device.clone()).collect();
        Ok(RowReads {
            entry: Some(entry),
            nodes,
            locs,
            tape_device: tape_gpu,
            lines_device: lines_gpu,
            source_device: source_gpu,
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            slabs,
        })
    }

    /// Document `i`'s views as the host's reads read them (`view_reads::Doc`), through its row: `None` where its row
    /// has no tape read (`reads`), or `locs` is asked and its `Loc` rows are not the reads'.
    pub fn read(&self, i: usize, locs: bool) -> Option<Doc<'_>> {
        let r = self.reads(i).ok()?;
        r.entry.as_ref()?;
        if locs && !r.locs {
            return None;
        }
        let dir = self.dir();
        // SAFETY: row `i`'s reads layer, written (its `OnceLock` is set): its entry in the batch's block, its tape and
        // lines in their homes, resolved through the host's table of descriptors (decision 0740), which its document's
        // facts hold, the 16z cache in its block, which the layer holds; all live as long as `self`.
        unsafe {
            let row: &ViewRow = &*ViewDir::block_rows(dir.cast_mut()).add(ViewDir::row_at(dir, i as u32) as usize);
            let homes = ViewDir::homes_mut(dir.cast_mut());
            let base = self.context.block.ptr::<u8>(0).cast_const();
            let entry = &*base.add(row.entry as usize).cast::<ViewDoc>();
            let host = |h: u32, at: u64| {
                let (d, off) = rerail_blocks::descriptor::split((*homes.add(h as usize)).r);
                (rerail_blocks::descriptor::host_base(d) + u64::from(off) + at) as *const u8
            };
            let tape = std::slice::from_raw_parts(host(row.homes[0], u64::from(row.tape)), row.bytes as usize);
            let lines = host(row.homes[1], u64::from(row.lines));
            // Its line index (decision 0612), its length from its head, and its word's room after it.
            let head = std::slice::from_raw_parts(lines, rerail_tape_format::newlines::HEAD);
            let lines = std::slice::from_raw_parts(lines, rerail_tape_format::newlines::len_of(head)? + 8);
            let cache = match (*dir).cache {
                0 => std::ptr::null(),
                k => host(k - 1, 0),
            };
            Some(Doc::new(entry, Tape::new(tape, &row.view, cache), lines, self[i].facts.source.as_bytes(), codes(entry)))
        }
    }
}

/// A document's language's codes' kind atoms and field atoms (decision 0697), the binary's, as its views' reads take
/// them (`view_reads::Doc::new`).
fn codes(entry: &ViewDoc) -> (&'static [u32], &'static [u32]) {
    let tag = entry.tag as u8;
    (rerail_tape_format::codes_dir::kinds(tag), rerail_tape_format::codes_dir::fields(tag))
}

//! A shape describes a tree independently of the tape writer. Uppercase letters open nodes,
//! ')' closes a node, whitespace leaves a gap in the text, and other bytes make leaves.
use rerail_tape_format::{Format, aux_index::sample::Doc, f16, newlines::Terminators, tape::Tape};

struct ModelNode {
    data: f16::Node,
    parent: Option<usize>,
    first: Option<usize>,
}

fn model(input: &[u8], numbers: &[u32]) -> Vec<ModelNode> {
    let d = Doc::from_shape(input);
    let mut open: Vec<(usize, usize)> = Vec::new();
    d.nodes
        .into_iter()
        .enumerate()
        .map(|(i, (code, start, end, tail))| {
            while open.last().is_some_and(|&(_, stop)| stop <= i) {
                open.pop();
            }
            let parent = open.last().map(|&(p, _)| p);
            let first = (tail > i + 1).then_some(i + 1);
            if first.is_some() {
                open.push((i, tail));
            }
            ModelNode {
                data: f16::Node {
                    number: numbers[code as usize],
                    start,
                    end,
                    subtree_end: tail,
                },
                parent,
                first,
            }
        })
        .collect()
}

struct Readers {
    lang: f16::Lang,
    numbers: Vec<u32>,
    jit: rerail_clif::jit::Reads,
}

impl Readers {
    fn new() -> Self {
        let table = Doc::generated(0, 1).table;
        let lang = f16::Lang::new(table.clone(), [1, 1, 1], 1).unwrap();
        let numbers = f16::numbers(&lang, &table).unwrap();
        Self {
            lang,
            numbers,
            jit: rerail_clif::jit::Reads::new(),
        }
    }

    fn compare(
        &self,
        shape: &[ModelNode],
        tape: &impl Tape,
        bytes: &[u8],
        view: &rerail_clif::view::TapeView,
        cache: *const u8,
    ) -> Result<(), String> {
        if tape.len() != shape.len() {
            return Err(format!("reader length {} != {}", tape.len(), shape.len()));
        }
        let id = |v: Option<usize>| v.map_or(u32::MAX, |n| n as u32);
        for (i, n) in shape.iter().enumerate() {
            let tail = n.data.subtree_end;
            let want = [
                n.data.number,
                n.data.start as u32,
                n.data.end as u32,
                tail as u32,
                (tail - i) as u32,
                id(n.parent),
                id(n.first),
            ];
            let end = tape.subtree_end(i);
            let rust = [
                tape.code(i),
                tape.start(i) as u32,
                tape.end(i) as u32,
                end as u32,
                end.wrapping_sub(i) as u32,
                id(tape.parent(i)),
                id(tape.first_child(i)),
            ];
            if rust != want {
                return Err(format!(
                    "Rust reader node {i}: expected {want:?}, read {rust:?}"
                ));
            }
            let got = [
                "tape_number",
                "tape_start",
                "tape_end",
                "tape_end_of",
                "tape_size",
                "tape_parent",
                "tape_first_child",
            ]
            .map(|op| self.jit.one(op, bytes, view, cache, i));
            if got != want {
                return Err(format!(
                    "Cranelift reader node {i}: expected {want:?}, read {got:?}"
                ));
            }
        }
        Ok(())
    }

    fn check(&self, input: &[u8]) -> Result<(), String> {
        let shape = model(input, &self.numbers);
        for name in ["16", "16z", "17", "17p", "17l", "17b"] {
            let format = Format::parse(name)?;
            let image = f16::write_present(
                &self.lang,
                shape.len(),
                input,
                Terminators::Lf,
                0,
                format,
                |i| shape[i].data,
            )?;
            let result = if let f16::Written::F16Z(z) = &image {
                let rust_cache = f16::ZCache::of([z]);
                let jit_cache = f16::ZCache::of([z]);
                let view = jit_cache.view_for(&z.view(&self.lang)?);
                self.compare(
                    &shape,
                    &z.reader(&self.lang, Some(&rust_cache))?,
                    z.as_bytes(),
                    &view,
                    jit_cache.at(),
                )
            } else {
                let view = f16::view_in_place(image.as_bytes(), &self.lang)?;
                self.compare(
                    &shape,
                    &image.reader(&self.lang)?,
                    image.as_bytes(),
                    &view,
                    std::ptr::null(),
                )
            };
            result.map_err(|e| format!("{name}: {e}"))?;
        }
        Ok(())
    }
}

thread_local! { static READERS: Readers = Readers::new(); }

pub(super) fn check(input: &[u8]) -> Result<(), String> {
    READERS.with(|readers| readers.check(input))
}

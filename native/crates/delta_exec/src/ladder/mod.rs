//! The delta join ladder (the design *Delta Join Ladder*): an oracle (`spec`), generators of programs and edit chains
//! (`draw`) and the invariants' checkers (`check`), over one schema of relations (`Schema`), so that every rung's tests
//! are written in one harness and run on any bench: the CPU's twins here, a device or a mixed runner in
//! `rerail-delta-device`'s tests.

pub mod check;
pub mod draw;
pub mod spec;

#[cfg(test)]
mod tests;

use crate::contract::{Bench, Port, PortSet, Ports};
use crate::sym::Atoms;
use crate::trace::Trace;
use crate::wave::Cross;
use rerail_blocks::layer::{ColType, Shape};

/// The schema's input relations and their arities: every generated program reads these.
pub const INPUTS: [(&str, usize); 4] = [("e", 2), ("f", 2), ("g", 1), ("h", 3)];
/// The schema's derived relations and their arities, each with a counts port after them (its columns and a count).
pub const OUTPUTS: [(&str, usize); 4] = [("p", 1), ("q", 2), ("r", 2), ("s", 3)];

/// A run's shape of `n` 64-bit columns, ordered by each in turn.
pub fn cols(n: usize) -> Shape {
    Shape::run(vec![ColType::I64; n], (0..n as u16).collect(), None)
}

/// The ladder's ports: `INPUTS` in; `OUTPUTS`, then their counts, out (eight: one group of the wave's outputs).
pub struct Schema;

impl PortSet for Schema {
    const INS: usize = INPUTS.len();
    const GLOBALS: usize = 0;
    const OUTS: usize = 2 * OUTPUTS.len();

    fn ports() -> Ports {
        let ins = INPUTS.iter().map(|&(name, n)| Port { name, shape: cols(n) }).collect();
        let mut outs: Vec<Port> = OUTPUTS.iter().map(|&(name, n)| Port { name, shape: cols(n) }).collect();
        const COUNTS: [&str; 4] = ["p#counts", "q#counts", "r#counts", "s#counts"];
        outs.extend(OUTPUTS.iter().zip(COUNTS).map(|(&(_, n), name)| Port { name, shape: cols(n + 1) }));
        Ports { ins, globals: Vec::new(), outs }
    }
}

/// The input shapes, in the schema's order.
pub fn input_shapes() -> Vec<Shape> {
    INPUTS.iter().map(|&(_, n)| cols(n)).collect()
}

/// A symbol no rule names: an unused port's (the counts ports' too, found by their head's entry, not by name).
const UNNAMED: u32 = u32::MAX - 1;

/// `prog` lowered on `bench` (its K-form read by L1 from its text as one module, then `chains`) as the cross-file
/// wave's operator over the schema. A refused program is an error naming the refusal.
pub fn op(bench: &mut Bench, atoms: Atoms, prog: &spec::Program) -> Result<Cross<Schema>, String> {
    let text = prog.to_string();
    let ids = crate::files::doc_of(&bench.ops, &mut bench.dir, &mut bench.blobs, &text)?;
    let place = |bench: &Bench, id: &crate::files::BlobId| bench.blobs.place_now(&bench.dir, id).and_then(|p| p.ok_or_else(|| "a blob not housed".to_string()));
    let (s, t) = (place(bench, &ids.source)?, place(bench, &ids.tape)?);
    let syms = crate::intern::intern(&bench.ops, &mut bench.dir, &mut bench.blobs, atoms, s, t, "ladder.rerail", "ladder")?;
    bench.blobs.commit(&bench.ops, &mut bench.dir)?;
    // L1's K-form of the one module, as the bootstrap reads it.
    let mut tape = Trace::new(&crate::l1::tape_shape())?.with_roll_up(crate::trace::RollUp::Never);
    let ht = crate::contract::push_layer(&bench.ops, &mut bench.dir, &mut tape, &[(crate::l1::tape_row(1, 1, 0, &ids, &syms), 1)])?;
    let g = crate::contract::Global { block: atoms.0, count: u64::from(atoms.count(&bench.dir)) };
    let rows = crate::contract::apply(&crate::l1::L1, &mut bench.cx(), &[(&tape, Some(ht))], &[g])?;
    let mut heads = [None; 8];
    for (k, rs) in rows.iter().enumerate().filter(|(_, rs)| !rs.is_empty()) {
        let mut tr = Trace::new(&crate::kform::shape(k))?;
        let pairs: Vec<(&[i64], i32)> = rs.iter().map(|r| (&r[..], 1)).collect();
        heads[k] = Some(crate::contract::push_layer(&bench.ops, &mut bench.dir, &mut tr, &pairs)?);
    }
    let chains = crate::chains::chains(&bench.ops, &mut bench.dir, &heads, atoms.0)?;
    let sym = |name: &str, k: usize| atoms.find(&bench.dir, name).map_or(UNNAMED - 1 - k as u32, |s| s as u32);
    let ins = INPUTS.iter().enumerate().map(|(k, &(name, _))| sym(name, k)).collect();
    let mut outs: Vec<u32> = OUTPUTS.iter().enumerate().map(|(k, &(name, _))| sym(name, INPUTS.len() + k)).collect();
    outs.extend([UNNAMED; 4]);
    let counts = OUTPUTS.iter().enumerate().map(|(k, &(name, _))| prog.counted(name).then_some(OUTPUTS.len() + k)).collect();
    Ok(Cross { chains, ins, outs, docs: None, counts, ports: core::marker::PhantomData })
}

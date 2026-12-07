//! Copies through a temporary: a frame variable copied from `a`, then copied on to `c` before anything writes memory,
//! is `c`'s copy of `a`; the variable, read by nothing else, is copied to no more.
//!
//! A call's structure result is copied from the callee's slot into a temporary (`ssa`'s `result_temps`), and C's
//! assignment of it copies it again into its variable: the delta library's `DT t = delta_tab(...)` (176 bytes), 908 of
//! its 1,698 copies the second of such a chain, 13.6 instructions a copy (each traced to its statement).
//!
//! Run before `weave`: a frame address then of no variable (`FrameAddr`'s `d` 0) is a call's result slot, past the
//! caller's variables, so a variable whose every address is counted is read by those uses alone.

use crate::ssa::{Func, O, V};
use std::collections::HashMap;

/// `f`'s copies through a temporary forwarded, and those to a temporary no longer read dropped: the copies dropped.
pub fn forward(f: &mut Func) -> usize {
    // Instructions that may write memory: a copy's source no longer what the temporary holds after one.
    let writes = |op: O| matches!(op, O::Store | O::Copy | O::Zero | O::Atomic | O::Call | O::Bar | O::SgBar | O::Yield);
    let mut copy1: Vec<V> = Vec::new();
    for b in 0..f.blocks.len() {
        // The last copy, if nothing wrote memory since: `(copy, to, from)`.
        let mut last: Option<(V, V, V)> = None;
        for k in 0..f.blocks[b].insts.len() {
            let x = f.blocks[b].insts[k];
            let i = *f.inst(x);
            if i.op == O::Copy {
                if let Some((y, to, from)) = last {
                    let j = *f.inst(y);
                    if i.b == to && j.m == i.m && j.c == i.c && f.inst(from).shape == f.inst(to).shape && apart(f, to, from) {
                        f.insts[x as usize].b = from;
                        copy1.push(y);
                    }
                }
                let i = *f.inst(x);
                last = Some((x, i.a, i.b));
            } else if writes(i.op) {
                last = None;
            }
        }
    }
    if copy1.is_empty() {
        return 0;
    }
    // Each value's uses, a call's and a jump's arguments too.
    let mut uses: HashMap<V, u32> = HashMap::new();
    for blk in &f.blocks {
        for &x in &blk.insts {
            let i = f.inst(x);
            for u in i.uses() {
                *uses.entry(u).or_default() += 1;
            }
            if matches!(i.op, O::Call | O::Jump) {
                for &u in f.args_of(i) {
                    *uses.entry(u).or_default() += 1;
                }
            }
        }
    }
    // Each variable's addresses' uses, and its bytes a lane (`FrameAddr`'s `d`, its offset plus 1, and `b`).
    let mut var_uses: HashMap<u32, u32> = HashMap::new();
    let mut vars: Vec<(u32, u32)> = Vec::new();
    for (x, i) in f.insts.iter().enumerate() {
        if i.op == O::FrameAddr && i.d != 0 {
            *var_uses.entry(i.d).or_default() += uses.get(&(x as V)).copied().unwrap_or(0);
            vars.push((i.d - 1, i.b.max(1)));
        }
    }
    let mut dropped = Vec::new();
    for y in copy1 {
        let to = *f.inst(f.inst(y).a);
        if to.op != O::FrameAddr || to.d == 0 || var_uses.get(&to.d) != Some(&1) {
            continue;
        }
        // No other variable over its bytes.
        let (off, size) = (to.d - 1, to.b.max(1));
        if vars.iter().any(|&(o, s)| (o, s) != (off, size) && o < off + size && off < o + s) {
            continue;
        }
        dropped.push(y);
    }
    for blk in &mut f.blocks {
        blk.insts.retain(|x| !dropped.contains(x));
    }
    dropped.len()
}

/// The frame variable or result slot address `x` is in (`FrameAddr`'s `d`: its offset plus 1, 0 a call's slot, and its
/// bytes a lane), through offsets added and casts; `None` where it is no frame place.
fn frame_root(f: &Func, mut x: V) -> Option<(u32, u32)> {
    for _ in 0..8 {
        let i = f.inst(x);
        match i.op {
            O::FrameAddr => return Some((i.d, i.b.max(1))),
            O::Bin | O::Cast => x = i.a,
            _ => return None,
        }
    }
    None
}

/// Whether the first copy's write to `to` leaves `from` as it was: the frame gives a dead variable's bytes to a later
/// one, so a temporary may lie over its own source (a structure copied into a smaller one's dead place). `from` a
/// call's result slot (past the caller's variables), a variable whose bytes do not meet `to`'s, or a place no
/// variable of `f` is (an argument's, a buffer's, a global's).
fn apart(f: &Func, to: V, from: V) -> bool {
    let Some((td, ts)) = frame_root(f, to).filter(|&(d, _)| d != 0) else { return false };
    match frame_root(f, from) {
        Some((0, _)) => true,
        Some((fd, fs)) => {
            let (t, s) = (td - 1, fd - 1);
            t + ts <= s || s + fs <= t
        }
        None => matches!(f.inst(base_of(f, from)).op, O::Arg | O::Param | O::Global | O::Shared | O::Const),
    }
}

/// The value address `x` is an offset of (through adds and casts).
fn base_of(f: &Func, mut x: V) -> V {
    for _ in 0..8 {
        let i = f.inst(x);
        if matches!(i.op, O::Bin | O::Cast) {
            x = i.a;
        } else {
            break;
        }
    }
    x
}

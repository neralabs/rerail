//! First-class zero-copy AST tape axis & transducer pattern matcher execution over shared `TapeView` blocks.
//!
//! Executes `OpPlan::TapeAxis` (scalar and expanding AST axes) and `OpPlan::AstMatch` (compiled transducer / AST
//! matcher bytecode `AstInst`) directly over `rerail_reads::view_reads::Tape` + `TapeCode`, streaming captures
//! directly into `FlatChunk` slots with zero intermediate relation materialization.

use rerail_exec::pipeline::{
    AstInst, CHUNK, ChunkBuf, FlatChunk, KeyPlan, LIVE_WORDS, TapeAxisKind, TapeCode, TapeHandle,
};
use rerail_reads::tape::NONE;
use rerail_reads::view_reads::Tape;

#[inline]
fn eval_key(c: &FlatChunk, lane: usize, k: KeyPlan) -> i64 {
    match k {
        KeyPlan::Slot(s) => c.get(s, lane),
        KeyPlan::Const(v) => v,
    }
}

/// Safe view constructed from a `TapeHandle` for the duration of a chunk/operator execution.
struct BoundTape<'a> {
    tape: Tape<'a>,
    nodes: u32,
    node_base: u32,
    codes: &'a [TapeCode],
}

impl<'a> BoundTape<'a> {
    /// # Safety
    /// Caller guarantees `handle` points to live tape bytes, `TapeView`, and optional `TapeCode` slice.
    #[inline]
    unsafe fn from_handle(handle: &TapeHandle) -> Option<Self> {
        if handle.bytes_ptr.is_null() || handle.view.is_null() {
            return None;
        }
        let bytes = unsafe { core::slice::from_raw_parts(handle.bytes_ptr, handle.bytes_len) };
        let view = unsafe { &*handle.view };
        let codes = if handle.codes_ptr.is_null() || handle.codes_len == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(handle.codes_ptr, handle.codes_len as usize) }
        };
        let tape = Tape::new(bytes, view, handle.cache);
        Some(BoundTape { tape, nodes: view.nodes, node_base: handle.node_base, codes })
    }

    #[inline]
    fn to_local(&self, global: i64) -> Option<u32> {
        let g = u32::try_from(global).ok()?;
        let local = g.checked_sub(self.node_base)?;
        (local < self.nodes).then_some(local)
    }

    #[inline]
    fn to_global(&self, local: u32) -> i64 {
        i64::from(local.wrapping_add(self.node_base))
    }

    #[inline]
    fn code_of(&self, local: u32) -> TapeCode {
        let num = self.tape.number(local) as usize;
        self.codes.get(num).copied().unwrap_or_default()
    }

    #[inline]
    fn matches_filters(&self, local: u32, kind_filter: Option<u16>, field_filter: Option<u16>, named_only: bool) -> bool {
        if kind_filter.is_none() && field_filter.is_none() && !named_only {
            return true;
        }
        let code = self.code_of(local);
        if named_only && (code.flags & 1) == 0 {
            return false;
        }
        if let Some(k) = kind_filter && code.kind != k {
            return false;
        }
        if let Some(f) = field_filter && code.field != f {
            return false;
        }
        true
    }

    #[inline]
    fn first_child(&self, local: u32, named: bool) -> u32 {
        let end = self.tape.end_of(local);
        let mut c = self.tape.first_child(local);
        if !named {
            return c;
        }
        while c != NONE {
            if (self.code_of(c).flags & 1) != 0 {
                return c;
            }
            c = self.tape.next_in(c, end);
        }
        NONE
    }

    #[inline]
    fn next_sibling(&self, local: u32, named: bool) -> u32 {
        let p = self.tape.parent(local);
        if p == NONE {
            return NONE;
        }
        let end = self.tape.end_of(p);
        let mut s = self.tape.next_in(local, end);
        if !named {
            return s;
        }
        while s != NONE {
            if (self.code_of(s).flags & 1) != 0 {
                return s;
            }
            s = self.tape.next_in(s, end);
        }
        NONE
    }
}

/// Executes an in-place scalar `OpPlan::TapeAxis` (`Parent`, `FirstChild`, `NextSibling`, `Kind`, `Field`, `Size`,
/// `Start`, `End`) directly over `chunk` without allocating a child buffer.
#[allow(clippy::too_many_arguments)]
pub fn exec_tape_axis_scalar(
    handle: &TapeHandle,
    axis: TapeAxisKind,
    node: KeyPlan,
    out: usize,
    bind: bool,
    kind_filter: Option<u16>,
    field_filter: Option<u16>,
    named_only: bool,
    chunk: &mut FlatChunk,
) {
    let Some(bt) = (unsafe { BoundTape::from_handle(handle) }) else {
        chunk.clear();
        return;
    };
    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let mut keep = 0u64;
        let base = wi * 64;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            m &= m - 1;
            let lane = base + b;
            let Some(local) = bt.to_local(eval_key(chunk, lane, node)) else {
                continue;
            };
            let val: i64 = match axis {
                TapeAxisKind::Parent => {
                    let p = bt.tape.parent(local);
                    if p == NONE || !bt.matches_filters(p, kind_filter, field_filter, named_only) {
                        continue;
                    }
                    bt.to_global(p)
                }
                TapeAxisKind::FirstChild => {
                    let c = bt.first_child(local, named_only);
                    if c == NONE || !bt.matches_filters(c, kind_filter, field_filter, false) {
                        continue;
                    }
                    bt.to_global(c)
                }
                TapeAxisKind::NextSibling => {
                    let s = bt.next_sibling(local, named_only);
                    if s == NONE || !bt.matches_filters(s, kind_filter, field_filter, false) {
                        continue;
                    }
                    bt.to_global(s)
                }
                TapeAxisKind::Kind => {
                    if !bt.matches_filters(local, kind_filter, field_filter, named_only) {
                        continue;
                    }
                    i64::from(bt.code_of(local).kind)
                }
                TapeAxisKind::Field => {
                    if !bt.matches_filters(local, kind_filter, field_filter, named_only) {
                        continue;
                    }
                    i64::from(bt.code_of(local).field)
                }
                TapeAxisKind::Size => {
                    if !bt.matches_filters(local, kind_filter, field_filter, named_only) {
                        continue;
                    }
                    i64::from(bt.tape.size(local))
                }
                TapeAxisKind::Start => {
                    if !bt.matches_filters(local, kind_filter, field_filter, named_only) {
                        continue;
                    }
                    i64::from(bt.tape.start(local))
                }
                TapeAxisKind::End => {
                    if !bt.matches_filters(local, kind_filter, field_filter, named_only) {
                        continue;
                    }
                    i64::from(bt.tape.end(local))
                }
                TapeAxisKind::Children | TapeAxisKind::Descendants | TapeAxisKind::Ancestors => {
                    unreachable!("expanding axis routed to exec_tape_axis_expand")
                }
            };
            if bind {
                chunk.set(out, lane, val);
                keep |= 1u64 << b;
            } else if chunk.get(out, lane) == val {
                keep |= 1u64 << b;
            }
        }
        chunk.live[wi] = keep;
    }
}

/// Executes an expanding `OpPlan::TapeAxis` (`Children`, `Descendants`, `Ancestors`), streaming filled child
/// `FlatChunk` batches to `on_chunk`.
#[allow(clippy::too_many_arguments)]
pub fn exec_tape_axis_expand(
    handle: &TapeHandle,
    axis: TapeAxisKind,
    node: KeyPlan,
    out: usize,
    bind: bool,
    kind_filter: Option<u16>,
    field_filter: Option<u16>,
    named_only: bool,
    chunk: &FlatChunk,
    nslots: usize,
    mut on_chunk: impl FnMut(&mut FlatChunk) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let Some(bt) = (unsafe { BoundTape::from_handle(handle) }) else {
        return Ok(());
    };
    let child_slots = (chunk.nslots as usize).max(nslots).max(out + 1);
    let mut child = ChunkBuf::new(child_slots);
    let mut out_lane = 0usize;

    let mut emit_node = |src_lane: usize, target_local: u32, child: &mut ChunkBuf, out_lane: &mut usize| -> anyhow::Result<()> {
        if !bt.matches_filters(target_local, kind_filter, field_filter, named_only) {
            return Ok(());
        }
        let val = bt.to_global(target_local);
        if !bind && chunk.get(out, src_lane) != val {
            return Ok(());
        }
        let dst = child.as_chunk_mut();
        dst.copy_lane_from(*out_lane, chunk, src_lane, nslots);
        if bind {
            dst.set(out, *out_lane, val);
        }
        *out_lane += 1;
        if *out_lane == CHUNK {
            on_chunk(child.as_chunk_mut())?;
            child.as_chunk_mut().clear();
            *out_lane = 0;
        }
        Ok(())
    };

    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let base = wi * 64;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            m &= m - 1;
            let lane = base + b;
            let Some(local) = bt.to_local(eval_key(chunk, lane, node)) else {
                continue;
            };
            match axis {
                TapeAxisKind::Children => {
                    let end = bt.tape.end_of(local);
                    let mut c = bt.tape.first_child(local);
                    while c != NONE {
                        emit_node(lane, c, &mut child, &mut out_lane)?;
                        c = bt.tape.next_in(c, end);
                    }
                }
                TapeAxisKind::Descendants => {
                    let end = bt.tape.end_of(local).min(bt.nodes);
                    let mut d = local + 1;
                    while d < end {
                        emit_node(lane, d, &mut child, &mut out_lane)?;
                        d += 1;
                    }
                }
                TapeAxisKind::Ancestors => {
                    let mut a = bt.tape.parent(local);
                    while a != NONE {
                        emit_node(lane, a, &mut child, &mut out_lane)?;
                        a = bt.tape.parent(a);
                    }
                }
                _ => unreachable!("scalar axis routed to exec_tape_axis_scalar"),
            }
        }
    }
    if out_lane > 0 {
        on_chunk(child.as_chunk_mut())?;
    }
    Ok(())
}

/// Fixed-size VM execution frame for non-deterministic `AstMatch` transducer programs.
#[derive(Clone, Copy)]
struct VmFrame {
    pc: usize,
    cur: u32,
    saved: [u32; 8],
    caps: [i64; 16],
}

/// Executes a compiled `OpPlan::AstMatch` structural bytecode program (`AstInst`) directly over a shared `TapeView`
/// block, emitting captures directly into `FlatChunk` slots and streaming batches to `on_chunk`.
#[allow(clippy::too_many_arguments)]
pub fn exec_ast_match(
    handle: &TapeHandle,
    root: KeyPlan,
    program: &[AstInst],
    captures: &[(u8, usize)],
    max_matches: u32,
    chunk: &FlatChunk,
    nslots: usize,
    mut on_chunk: impl FnMut(&mut FlatChunk) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    if program.is_empty() {
        return Ok(());
    }
    let Some(bt) = (unsafe { BoundTape::from_handle(handle) }) else {
        return Ok(());
    };
    let max_cap_slot = captures.iter().map(|&(_, s)| s + 1).max().unwrap_or(0);
    let child_slots = (chunk.nslots as usize).max(nslots).max(max_cap_slot);
    let mut child = ChunkBuf::new(child_slots);
    let mut out_lane = 0usize;
    let mut stack: Vec<VmFrame> = Vec::with_capacity(64);
    let mut tmp_nodes: Vec<u32> = Vec::with_capacity(32);

    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let base = wi * 64;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            m &= m - 1;
            let lane = base + b;
            let Some(start_local) = bt.to_local(eval_key(chunk, lane, root)) else {
                continue;
            };
            stack.clear();
            stack.push(VmFrame { pc: 0, cur: start_local, saved: [NONE; 8], caps: [-1; 16] });
            let mut emitted = 0u32;
            let mut steps = 0usize;
            const MAX_STEPS_PER_LANE: usize = 65_536;

            'vm: while let Some(mut frame) = stack.pop() {
                loop {
                    steps += 1;
                    if steps > MAX_STEPS_PER_LANE || frame.pc >= program.len() {
                        break;
                    }
                    let inst = program[frame.pc];
                    frame.pc += 1;
                    match inst {
                        AstInst::Kind(k) => {
                            if bt.code_of(frame.cur).kind != k {
                                break;
                            }
                        }
                        AstInst::Field(f) => {
                            if bt.code_of(frame.cur).field != f {
                                break;
                            }
                        }
                        AstInst::Flags { mask, want } => {
                            if (bt.code_of(frame.cur).flags & mask) != want {
                                break;
                            }
                        }
                        AstInst::MinSize(ms) => {
                            if bt.tape.size(frame.cur) < ms {
                                break;
                            }
                        }
                        AstInst::FirstChild { named } => {
                            let c = bt.first_child(frame.cur, named);
                            if c == NONE {
                                break;
                            }
                            frame.cur = c;
                        }
                        AstInst::NextSibling { named } => {
                            let s = bt.next_sibling(frame.cur, named);
                            if s == NONE {
                                break;
                            }
                            frame.cur = s;
                        }
                        AstInst::Parent => {
                            let p = bt.tape.parent(frame.cur);
                            if p == NONE {
                                break;
                            }
                            frame.cur = p;
                        }
                        AstInst::EachChild { named } => {
                            tmp_nodes.clear();
                            let end = bt.tape.end_of(frame.cur);
                            let mut c = bt.tape.first_child(frame.cur);
                            while c != NONE {
                                if !named || (bt.code_of(c).flags & 1) != 0 {
                                    tmp_nodes.push(c);
                                }
                                c = bt.tape.next_in(c, end);
                            }
                            if tmp_nodes.is_empty() {
                                break;
                            }
                            for &c in tmp_nodes[1..].iter().rev() {
                                let mut br = frame;
                                br.cur = c;
                                stack.push(br);
                            }
                            frame.cur = tmp_nodes[0];
                        }
                        AstInst::Descend { named } => {
                            tmp_nodes.clear();
                            let end = bt.tape.end_of(frame.cur).min(bt.nodes);
                            for d in (frame.cur + 1)..end {
                                if !named || (bt.code_of(d).flags & 1) != 0 {
                                    tmp_nodes.push(d);
                                }
                            }
                            if tmp_nodes.is_empty() {
                                break;
                            }
                            for &d in tmp_nodes[1..].iter().rev() {
                                let mut br = frame;
                                br.cur = d;
                                stack.push(br);
                            }
                            frame.cur = tmp_nodes[0];
                        }
                        AstInst::Following { named } => {
                            tmp_nodes.clear();
                            let p = bt.tape.parent(frame.cur);
                            if p != NONE {
                                let end = bt.tape.end_of(p);
                                let mut s = bt.tape.next_in(frame.cur, end);
                                while s != NONE {
                                    if !named || (bt.code_of(s).flags & 1) != 0 {
                                        tmp_nodes.push(s);
                                    }
                                    s = bt.tape.next_in(s, end);
                                }
                            }
                            if tmp_nodes.is_empty() {
                                break;
                            }
                            for &s in tmp_nodes[1..].iter().rev() {
                                let mut br = frame;
                                br.cur = s;
                                stack.push(br);
                            }
                            frame.cur = tmp_nodes[0];
                        }
                        AstInst::SaveCursor(reg) => {
                            if (reg as usize) < frame.saved.len() {
                                frame.saved[reg as usize] = frame.cur;
                            }
                        }
                        AstInst::RestoreCursor(reg) => {
                            if let Some(&saved) = frame.saved.get(reg as usize) && saved != NONE {
                                frame.cur = saved;
                            } else {
                                break;
                            }
                        }
                        AstInst::Capture(cap) => {
                            if (cap as usize) < frame.caps.len() {
                                frame.caps[cap as usize] = bt.to_global(frame.cur);
                            }
                        }
                        AstInst::Fork { target, greedy } => {
                            let mut alt = frame;
                            if greedy {
                                alt.pc = target as usize;
                                stack.push(alt);
                            } else {
                                stack.push(alt);
                                frame.pc = target as usize;
                            }
                        }
                        AstInst::Goto(target) => {
                            frame.pc = target as usize;
                        }
                        AstInst::Emit => {
                            let dst = child.as_chunk_mut();
                            dst.copy_lane_from(out_lane, chunk, lane, nslots);
                            for &(cap_reg, dst_slot) in captures {
                                let val = frame.caps.get(cap_reg as usize).copied().unwrap_or(-1);
                                dst.set(dst_slot, out_lane, val);
                            }
                            out_lane += 1;
                            emitted += 1;
                            if out_lane == CHUNK {
                                on_chunk(child.as_chunk_mut())?;
                                child.as_chunk_mut().clear();
                                out_lane = 0;
                            }
                            if max_matches > 0 && emitted >= max_matches {
                                break 'vm;
                            }
                            break;
                        }
                        AstInst::Stop => {
                            break;
                        }
                    }
                }
            }
        }
    }
    if out_lane > 0 {
        on_chunk(child.as_chunk_mut())?;
    }
    Ok(())
}

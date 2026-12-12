//! A walk on the CPU (decision 0139): a rounds group that is regions (`block::Walk`), made by
//! walking the block's regions left to right instead of running the rounds to a fixed point.
//!
//! Each walk is a function of its own, generated from the program and called by the block's
//! body once a block (only the hot loop is inlined). It loops over the block's regions, never
//! over its bytes. At each step it finds the next opener outside a region (a trailing-zero
//! count of the openers past the resume point), then that region's closer (a trailing-zero
//! count of the closer past the opener). A region open at the block's end is carried to the
//! next block in the walk's state (`native_cpu_block::WalkState`), as a string's state is.
//!
//! An `else` asks whether the closer comes anywhere later in the file. Past the block, the walk
//! scans the bytes for it: the closer is byte tests (`block::byte_tests`), tested eight bytes a
//! word. A scan that finds one opens the region, which runs to it. A scan that finds none sets
//! the kind's flag in the state, so the file's later openers of the kind take the `else` with
//! no scan. So the scans read each byte of the file at most once.

use crate::Error;
use crate::block::ByteTest;
use crate::block_native::{BlockInst, BlockNative};
use crate::native_cpu_shape::Step;
use cranelift_codegen::ir::{AbiParam, Block, Function, InstBuilder, MemFlags, Signature, UserFuncName, Value, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::JITModule;
use cranelift_module::Module;

/// The walks' functions of a pass: declared before the bodies are built, each built where a
/// body first calls it, and defined with the pass.
pub struct WalkCalls {
    pub(crate) ids: Vec<cranelift_module::FuncId>,
    pub(crate) signature: Signature,
    pub(crate) built: std::cell::RefCell<Vec<Option<Function>>>,
}

/// A walk's function's signature: its words' address (`layout`), the block's first byte, the
/// block's index, the stream's length.
pub fn signature(module: &JITModule) -> Signature {
    let mut signature = module.make_signature();
    for _ in 0..4 {
        signature.params.push(AbiParam::new(types::I64));
    }
    signature
}

impl WalkCalls {
    /// The walks of `native` declared in `module`, named after the pass.
    pub fn declare(module: &mut JITModule, name: &str, native: &BlockNative) -> Result<Self, Error> {
        let signature = signature(module);
        let ids = (0..native.walks.len())
            .map(|w| module.declare_function(&format!("{name}_walk{w}"), cranelift_module::Linkage::Local, &signature).map_err(|_| Error::BackendFailure))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(WalkCalls { ids, signature, built: std::cell::RefCell::new(vec![None; native.walks.len()]) })
    }
}

/// The words a walk's function reads and writes, eight bytes each: the state (in, then out),
/// each kind's opener, closer and second closer (`or`; zero without), a level's opens and
/// closes (`block::Level`), then the values it makes (`block::Walk::made`), from `made_at`.
pub fn layout(walk: &crate::block::Walk) -> usize {
    made_at(walk) + walk.made().len()
}

/// The word of the first value a walk makes (`layout`).
pub fn made_at(walk: &crate::block::Walk) -> usize {
    1 + 3 * walk.kinds.len() + 2 * usize::from(walk.level.is_some())
}

/// Value `v` of the CPU's form as byte tests, as `block::byte_tests` gives them on the program.
pub fn byte_tests(insts: &[BlockInst], v: u16) -> Option<Vec<(u8, ByteTest)>> {
    match insts[usize::from(v)] {
        BlockInst::EqByte(b) => Some(vec![(0, ByteTest::Eq(b))]),
        BlockInst::Within(d) if d <= 16 => Some(vec![(d, ByteTest::Inside)]),
        BlockInst::Prev(a, k) => {
            let inner = byte_tests(insts, a)?;
            inner.into_iter().map(|(o, t)| Some((o.checked_add(k).filter(|&o| o <= 16)?, t))).collect()
        }
        BlockInst::And(a, b) => {
            let mut out = byte_tests(insts, a)?;
            out.extend(byte_tests(insts, b)?);
            out.sort_by_key(|x| x.0);
            out.dedup();
            Some(out)
        }
        _ => None,
    }
}

/// Bits `0..n` of a word, `n` from 0 to 64.
fn low(f: &mut FunctionBuilder<'_>, n: Value) -> Value {
    let one = f.ins().iconst(types::I64, 1);
    let s = f.ins().ishl(one, n);
    let m = f.ins().iadd_imm(s, -1);
    let big = f.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, n, 64);
    let all = f.ins().iconst(types::I64, -1);
    f.ins().select(big, all, m)
}

/// Bits `n..64` of a word, `n` from 0 to 64 or more (none).
fn from(f: &mut FunctionBuilder<'_>, n: Value) -> Value {
    let all = f.ins().iconst(types::I64, -1);
    let s = f.ins().ishl(all, n);
    let big = f.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, n, 64);
    let zero = f.ins().iconst(types::I64, 0);
    f.ins().select(big, zero, s)
}

/// Bits `t + 1..64`, `t` from 0 to 63.
fn after(f: &mut FunctionBuilder<'_>, t: Value) -> Value {
    let all = f.ins().iconst(types::I64, -1);
    let s = f.ins().ishl(all, t);
    f.ins().ishl_imm(s, 1)
}

/// Each byte's top bit set where the byte is `b`: exact, with no carry between bytes.
fn eq_bytes(f: &mut FunctionBuilder<'_>, x: Value, b: u8) -> Value {
    const LOW7: i64 = 0x7f7f_7f7f_7f7f_7f7f;
    let y = f.ins().bxor_imm(x, (0x0101_0101_0101_0101u64.wrapping_mul(u64::from(b))) as i64);
    let t = f.ins().band_imm(y, LOW7);
    let t = f.ins().iadd_imm(t, LOW7);
    let t = f.ins().bor(t, y);
    let t = f.ins().bor_imm(t, LOW7);
    f.ins().bnot(t)
}

/// Walk `w`'s function (`layout`), named by its id: the block's regions, left to right, from
/// the state carried in; the values made, and the state out. Its loops are over the block's
/// regions (`Step::Region`) and a scan's words (`Step::Word`), checked so.
pub fn build_walk(native: &BlockNative, w: usize, calls: &WalkCalls) -> Result<Function, Error> {
    let walk = &native.walks[w];
    let kinds = walk.kinds.len();
    let made = walk.made();
    let scans: Vec<Option<Vec<(u8, ByteTest)>>> = walk
        .kinds
        .iter()
        .map(|k| k.empty.map(|_| byte_tests(&native.insts, k.closer).filter(|t| t.iter().any(|x| x.1 == ByteTest::Inside)).ok_or(Error::InvalidTarget(0))).transpose())
        .collect::<Result<_, _>>()?;
    let mut func = Function::with_name_signature(UserFuncName::user(0, calls.ids[w].as_u32()), calls.signature.clone());
    let mut ctx = FunctionBuilderContext::new();
    let mut heads: Vec<(Block, Step)> = Vec::new();
    {
        let mut f = FunctionBuilder::new(&mut func, &mut ctx);
        let flags = MemFlags::trusted();
        let entry = f.create_block();
        f.append_block_params_for_function_params(entry);
        f.switch_to_block(entry);
        let p = f.block_params(entry).to_vec();
        let (io, base, i, len) = (p[0], p[1], p[2], p[3]);
        let state = f.ins().load(types::I64, flags, io, 0);
        let openers: Vec<Value> = (0..kinds).map(|k| f.ins().load(types::I64, flags, io, 8 * (1 + 3 * k as i32))).collect();
        let closers: Vec<Value> = (0..kinds).map(|k| f.ins().load(types::I64, flags, io, 8 * (2 + 3 * k as i32))).collect();
        let seconds: Vec<Value> = (0..kinds).map(|k| f.ins().load(types::I64, flags, io, 8 * (3 + 3 * k as i32))).collect();
        let brackets = walk.level.map(|_| (f.ins().load(types::I64, flags, io, 8 * (1 + 3 * kinds as i32)), f.ins().load(types::I64, flags, io, 8 * (2 + 3 * kinds as i32))));
        // Each value made, by its place in `made`: its word's offset in `io`.
        let first = made_at(walk);
        let out = |v: u16| 8 * (first + made.iter().position(|&m| m == v).expect("made")) as i32;
        let zero = f.ins().iconst(types::I64, 0);
        for &v in &made[1..] {
            f.ins().store(flags, zero, io, out(v));
        }
        // OR `bits` into value `v`'s word.
        let or = |f: &mut FunctionBuilder<'_>, v: u16, bits: Value| {
            let old = f.ins().load(types::I64, flags, io, out(v));
            let new = f.ins().bor(old, bits);
            f.ins().store(flags, new, io, out(v));
        };
        // Its state's layout (`block::WalkLayout`).
        let lay = walk.layout();
        let (_fr, tk) = (i64::from(lay.frame()), i64::from(lay.tkind));
        let open = f.ins().band_imm(state, ones(lay.open));
        let skip = f.ins().ushr_imm(state, i64::from(lay.open));
        let skip = f.ins().band_imm(skip, 3);
        // The last kind with no `after` whose region closed at its second closer (a template's
        // `$`), its template's number plus one (0: none), past the kinds' flags; with a level, the
        // level above it (`block::Level`), a frame; where templates nest, the frames of the
        // templates around it above that, the nearest first (`Level::nest`).
        let last_at = i64::from(lay.last);
        let conditioned = walk.kinds.iter().any(|k| k.after != 0);
        let last0 = if conditioned {
            let l = f.ins().ushr_imm(state, last_at);
            f.ins().band_imm(l, ones(lay.frame_bits()))
        } else {
            zero
        };
        // The hidden bytes the region before hides past its block.
        let hidden = low(&mut f, skip);
        f.ins().store(flags, hidden, io, out(walk.hidden));

        // (the resume place, the last plain kind plus one)
        let head = f.create_block();
        f.append_block_param(head, types::I64);
        f.append_block_param(head, types::I64);
        let exit = f.create_block();
        // (the kind open plus one, the resume place, the last plain kind plus one)
        f.append_block_param(exit, types::I64);
        f.append_block_param(exit, types::I64);
        f.append_block_param(exit, types::I64);

        // A region open at the block's start: kind `open - 1`, to its closer's first byte.
        let cont = f.create_block();
        f.ins().brif(open, cont, &[], head, &[skip.into(), last0.into()]);
        f.switch_to_block(cont);
        for (k, kind) in walk.kinds.iter().enumerate() {
            let this = f.create_block();
            if k + 1 < kinds {
                let next = f.create_block();
                let is = f.ins().icmp_imm(IntCC::Equal, open, k as i64 + 1);
                f.ins().brif(is, this, &[], next, &[]);
                f.switch_to_block(this);
                emit_cont(&mut f, kind, (closers[k], seconds[k]), &or, walk, head, exit, k, (last0, skip));
                f.switch_to_block(next);
            } else {
                f.ins().jump(this, &[]);
                f.switch_to_block(this);
                emit_cont(&mut f, kind, (closers[k], seconds[k]), &or, walk, head, exit, k, (last0, skip));
            }
        }

        // The loop over the regions: the next opener from place `r` on.
        f.switch_to_block(head);
        heads.push((head, Step::Region));
        let r = f.block_params(head)[0];
        let last = f.block_params(head)[1];
        let above = from(&mut f, r);
        // A kind with `after`: its openers only where the last plain kind is one it names.
        // With a level: only at level zero (the top frame's level bits none).
        let flat = if walk.level.is_some() {
            let frame = f.ins().band_imm(last, ones(lay.frame()));
            let lo = f.ins().icmp_imm(IntCC::UnsignedLessThan, frame, 1i64 << tk);
            Some(f.ins().uextend(types::I64, lo))
        } else {
            None
        };
        let openers: Vec<Value> = walk
            .kinds
            .iter()
            .zip(&openers)
            .map(|(kind, &o)| {
                if kind.after == 0 {
                    return o;
                }
                // The kinds it names, by their templates' numbers plus one (as a frame holds them).
                let named = (0..kinds).filter(|&q| kind.after >> q & 1 != 0).filter_map(|q| walk.template_of(q)).fold(0i64, |m, t| m | 1 << (t + 1));
                let named = f.ins().iconst(types::I64, named);
                let kind_of = f.ins().band_imm(last, ones(lay.tkind));
                let bit = f.ins().ushr(named, kind_of);
                let bit = f.ins().band_imm(bit, 1);
                let bit = match flat {
                    Some(z) => f.ins().band(bit, z),
                    None => bit,
                };
                let all = f.ins().ineg(bit);
                f.ins().band(o, all)
            })
            .collect();
        let mut any = None;
        for &o in &openers {
            let m = f.ins().band(o, above);
            any = Some(match any {
                None => m,
                Some(a) => f.ins().bor(a, m),
            });
        }
        let any = any.expect("a kind");
        // A bracket in a template's code before the next opener: the level, and on past it.
        if let (Some(level), Some((opens, closes))) = (walk.level, brackets) {
            let kind_of = f.ins().band_imm(last, ones(lay.tkind));
            let inside = f.ins().icmp_imm(IntCC::NotEqual, kind_of, 0);
            let inside = f.ins().uextend(types::I64, inside);
            let inside = f.ins().ineg(inside);
            let both = f.ins().bor(opens, closes);
            let both = f.ins().band(both, above);
            let br = f.ins().band(both, inside);
            let (ta, tb) = (f.ins().ctz(any), f.ins().ctz(br));
            let take = f.ins().icmp(IntCC::UnsignedLessThan, tb, ta);
            let (bracket, on) = (f.create_block(), f.create_block());
            f.ins().brif(take, bracket, &[], on, &[]);
            f.switch_to_block(bracket);
            let one = f.ins().iconst(types::I64, 1);
            let bit = f.ins().ishl(one, tb);
            let is_open = f.ins().ushr(opens, tb);
            let is_open = f.ins().band_imm(is_open, 1);
            let depth = f.ins().ushr_imm(last, tk);
            let depth = f.ins().band_imm(depth, ones(lay.tlevel));
            // `max` bounds the frames of every template open, not the top one's alone.
            let total = frames_total(&mut f, last, lay);
            let full = f.ins().icmp_imm(IntCC::Equal, total, i64::from(level.max));
            let full = f.ins().uextend(types::I64, full);
            let over = f.ins().band(is_open, full);
            // A close with a template's frame on top: deep too.
            let shut = f.ins().bxor_imm(is_open, 1);
            let none = f.ins().icmp_imm(IntCC::Equal, depth, 0);
            let none = f.ins().uextend(types::I64, none);
            let stray = f.ins().band(shut, none);
            let over = f.ins().bor(over, stray);
            let over_all = f.ins().ineg(over);
            let deep_bit = f.ins().band(bit, over_all);
            or(&mut f, level.deep, deep_bit);
            let up = f.ins().bxor_imm(full, 1);
            let up = f.ins().band(is_open, up);
            let some = f.ins().icmp_imm(IntCC::NotEqual, depth, 0);
            let some = f.ins().uextend(types::I64, some);
            let down = f.ins().band(shut, some);
            let depth = f.ins().iadd(depth, up);
            let depth = f.ins().isub(depth, down);
            let depth = f.ins().ishl_imm(depth, tk);
            let now = f.ins().bor(kind_of, depth);
            let around = f.ins().band_imm(last, !ones(lay.frame()));
            let now = f.ins().bor(now, around);
            let past = f.ins().iadd_imm(tb, 1);
            f.ins().jump(head, &[past.into(), now.into()]);
            f.switch_to_block(on);
        }
        let found = f.create_block();
        f.ins().brif(any, found, &[], exit, &[zero.into(), r.into(), last.into()]);
        f.switch_to_block(found);
        let t = f.ins().ctz(any);
        let one = f.ins().iconst(types::I64, 1);
        let bit = f.ins().ishl(one, t);
        // The first kind whose opener is at `t`.
        for (k, kind) in walk.kinds.iter().enumerate() {
            let this = f.create_block();
            if k + 1 < kinds {
                let next = f.create_block();
                let has = f.ins().band(openers[k], bit);
                f.ins().brif(has, this, &[], next, &[]);
                f.switch_to_block(this);
                emit_kind(&mut f, kind, &scans[k], (closers[k], seconds[k]), &or, walk, (head, exit, last), k, (t, bit), (base, i, len), &mut heads);
                f.switch_to_block(next);
            } else {
                f.ins().jump(this, &[]);
                f.switch_to_block(this);
                emit_kind(&mut f, kind, &scans[k], (closers[k], seconds[k]), &or, walk, (head, exit, last), k, (t, bit), (base, i, len), &mut heads);
            }
        }

        // The state out: the kind open, the places hidden past the block, the kinds' flags.
        f.switch_to_block(exit);
        let (open_out, r, last_out) = (f.block_params(exit)[0], f.block_params(exit)[1], f.block_params(exit)[2]);
        let past = f.ins().iadd_imm(r, -64);
        let over = f.ins().icmp_imm(IntCC::SignedGreaterThan, past, 0);
        let past = f.ins().select(over, past, zero);
        let past = f.ins().ishl_imm(past, i64::from(lay.open));
        let now = f.ins().load(types::I64, flags, io, 0);
        let kept = f.ins().band_imm(now, ones(lay.last) & !ones(lay.flags));
        let s = f.ins().bor(kept, open_out);
        let s = f.ins().bor(s, past);
        let s = if conditioned {
            let l = f.ins().ishl_imm(last_out, last_at);
            f.ins().bor(s, l)
        } else {
            s
        };
        f.ins().store(flags, s, io, 0);
        f.ins().return_(&[]);
        f.seal_all_blocks();
        f.finalize();
    }
    crate::native_cpu_shape::check(&func, &heads, &[]).map_err(|r| Error::RefusedShape(format!("walk {w}: {r:?}")))?;
    Ok(func)
}

/// A region of kind `k` open at the block's start: closed at its closer's first bit, or open
/// through the block.
#[allow(clippy::too_many_arguments)]
fn emit_cont(f: &mut FunctionBuilder<'_>, kind: &crate::block::WalkKind, (closer, second): (Value, Value), or: &dyn Fn(&mut FunctionBuilder<'_>, u16, Value), walk: &crate::block::Walk, head: Block, exit: Block, k: usize, (last, skip): (Value, Value)) {
    let hidden = walk.hidden;
    // An opener of more than one byte near the block before's end: its closer past its bytes,
    // the places of this block they reach (`skip`, carried as the hidden places are).
    let closer = if kind.opens > 1 {
        let past = from(&mut *f, skip);
        f.ins().band(closer, past)
    } else {
        closer
    };
    let (through, close) = (f.create_block(), f.create_block());
    f.ins().brif(closer, close, &[], through, &[]);
    f.switch_to_block(through);
    let all = f.ins().iconst(types::I64, -1);
    or(&mut *f, kind.fill, all);
    or(&mut *f, hidden, all);
    let open = f.ins().iconst(types::I64, k as i64 + 1);
    let zero = f.ins().iconst(types::I64, 0);
    f.ins().jump(exit, &[open.into(), zero.into(), last.into()]);
    f.switch_to_block(close);
    let c = f.ins().ctz(closer);
    let fill = low(&mut *f, c);
    or(&mut *f, kind.fill, fill);
    let to = closer_end(&mut *f, kind, c, second);
    let h = low(&mut *f, to);
    or(&mut *f, hidden, h);
    let last = template_last(&mut *f, kind, k, (c, second), last, walk, or);
    f.ins().jump(head, &[to.into(), last.into()]);
}

/// The last plain kind with a template from a close at `c`: this kind, where it has no `after`
/// and its second closer holds at `c` (a template's `$`); none where it resumes and closes at
/// its own closer; else as before. Where templates nest (`block::Level::nest`), a template in
/// a template's code puts the outer one's frame above it (one past `nest`: `deep` at `c`), and
/// a string's end takes it back.
fn template_last(f: &mut FunctionBuilder<'_>, kind: &crate::block::WalkKind, k: usize, (c, second): (Value, Value), last: Value, walk: &crate::block::Walk, or: &dyn Fn(&mut FunctionBuilder<'_>, u16, Value)) -> Value {
    // With a level, frames (one past `nest`: deep); without, the last template alone.
    let nest = walk.level;
    let lay = walk.layout();
    let fr = i64::from(lay.frame());
    // A kind that resumes, closed at its own closer: the string ended, none (decision 0600), or
    // the template around it.
    if kind.resumes {
        let at = f.ins().ushr(second, c);
        let at = f.ins().band_imm(at, 1);
        let none = match nest {
            Some(_) => f.ins().ushr_imm(last, fr),
            None => f.ins().iconst(types::I64, 0),
        };
        return f.ins().select(at, last, none);
    }
    let Some(t) = walk.template_of(k) else { return last };
    let at = f.ins().ushr(second, c);
    let at = f.ins().band_imm(at, 1);
    let me = f.ins().iconst(types::I64, i64::from(t) + 1);
    let Some(l) = nest else { return f.ins().select(at, me, last) };
    // The frames above: none where no template is open, so the shift is the frame alone.
    let top = f.ins().ushr_imm(last, fr * i64::from(l.nest - 1));
    let full = f.ins().icmp_imm(IntCC::NotEqual, top, 0);
    let full = f.ins().uextend(types::I64, full);
    // A template's frame past `max` (the frames of every template open): deep too.
    let total = frames_total(&mut *f, last, lay);
    let over = f.ins().icmp_imm(IntCC::Equal, total, i64::from(l.max));
    let over = f.ins().uextend(types::I64, over);
    let either = f.ins().bor(full, over);
    let either = f.ins().band(either, at);
    let full = f.ins().band(full, at);
    let one = f.ins().iconst(types::I64, 1);
    let bit = f.ins().ishl(one, c);
    let all = f.ins().ineg(either);
    let deep = f.ins().band(bit, all);
    or(&mut *f, l.deep, deep);
    let pushed = f.ins().ishl_imm(last, fr);
    let pushed = f.ins().bor(pushed, me);
    let pushed = f.ins().band_imm(pushed, ones(lay.frame_bits()));
    let kept = f.ins().band_imm(last, !ones(lay.frame()));
    let kept = f.ins().bor(kept, me);
    let now = f.ins().select(full, kept, pushed);
    f.ins().select(at, now, last)
}

/// The frames open in `last` (`block::Level`): each template's, and its level's brackets. A
/// frame's low `tkind` bits are its template (none: 0), its `tlevel` above them its level
/// (`block::WalkLayout`): per frame, one where the template is not 0 and the level, summed.
fn frames_total(f: &mut FunctionBuilder<'_>, last: Value, lay: crate::block::WalkLayout) -> Value {
    let (fr, tk) = (i64::from(lay.frame()), i64::from(lay.tkind));
    let mut sum = f.ins().iconst(types::I64, 0);
    for j in 0..i64::from(lay.frames) {
        let frame = f.ins().ushr_imm(last, fr * j);
        let t = f.ins().band_imm(frame, ones(lay.tkind));
        let used = f.ins().icmp_imm(IntCC::NotEqual, t, 0);
        let used = f.ins().uextend(types::I64, used);
        let lv = f.ins().ushr_imm(frame, tk);
        let lv = f.ins().band_imm(lv, ones(lay.tlevel));
        sum = f.ins().iadd(sum, used);
        sum = f.ins().iadd(sum, lv);
    }
    sum
}

/// The low `n` bits.
fn ones(n: u8) -> i64 {
    if n >= 64 { -1 } else { (1i64 << n) - 1 }
}

/// Where templates nest, the depth bits at an opener `bit` (`block::Level::depths`): the frames
/// open in `last`, less one for a kind that resumes (its own string's).
fn depth_bits(f: &mut FunctionBuilder<'_>, kind: &crate::block::WalkKind, walk: &crate::block::Walk, last: Value, bit: Value, or: &dyn Fn(&mut FunctionBuilder<'_>, u16, Value)) {
    let Some((l, (d0, d1))) = walk.level.and_then(|l| l.depths.map(|d| (l, d))) else { return };
    let lay = walk.layout();
    if !(kind.resumes || kind.after == 0 && kind.or.is_some()) {
        return;
    }
    let mut count = f.ins().iconst(types::I64, 0);
    for j in 0..l.nest {
        let b = f.ins().ushr_imm(last, i64::from(lay.frame()) * i64::from(j));
        let b = f.ins().band_imm(b, ones(lay.frame()));
        let b = f.ins().icmp_imm(IntCC::NotEqual, b, 0);
        let b = f.ins().uextend(types::I64, b);
        count = f.ins().iadd(count, b);
    }
    let count = if kind.resumes { f.ins().iadd_imm(count, -1) } else { count };
    for (j, d) in [d0, d1].into_iter().enumerate() {
        let b = f.ins().ushr_imm(count, j as i64);
        let b = f.ins().band_imm(b, 1);
        let all = f.ins().ineg(b);
        let m = f.ins().band(bit, all);
        or(&mut *f, d, m);
    }
}

/// The place after a closer at `c`: its bytes on (`outside`: `c`), or the second closer's
/// where it has a bit at `c` (`WalkKind::or`).
fn closer_end(f: &mut FunctionBuilder<'_>, kind: &crate::block::WalkKind, c: Value, second: Value) -> Value {
    if kind.outside {
        return c;
    }
    let to = f.ins().iadd_imm(c, i64::from(kind.bytes));
    let Some((_, m)) = kind.or else { return to };
    let at = f.ins().ushr(second, c);
    let at = f.ins().band_imm(at, 1);
    let wide = f.ins().iadd_imm(c, i64::from(m));
    f.ins().select(at, wide, to)
}

/// An opener of kind `k` taken at place `t` (`bit`): its region to its closer's first bit after
/// it, or open through the block; with an `else` and no closer later in the file, the empty
/// value instead.
#[allow(clippy::too_many_arguments)]
fn emit_kind(
    f: &mut FunctionBuilder<'_>,
    kind: &crate::block::WalkKind,
    scan: &Option<Vec<(u8, ByteTest)>>,
    (closer, second): (Value, Value),
    or: &dyn Fn(&mut FunctionBuilder<'_>, u16, Value),
    walk: &crate::block::Walk,
    (head, exit, last): (Block, Block, Value),
    k: usize,
    (t, bit): (Value, Value),
    (base, i, len): (Value, Value, Value),
    heads: &mut Vec<(Block, Step)>,
) {
    let hidden = walk.hidden;
    let lay = walk.layout();
    depth_bits(&mut *f, kind, walk, last, bit, or);
    let past = after(&mut *f, t);
    // Its closer past the opener's bytes (`WalkKind::opens`).
    let reach = if kind.opens > 1 { Some(f.ins().iadd_imm(t, i64::from(kind.opens))) } else { None };
    let cm = match reach {
        Some(n) => {
            let m = from(&mut *f, n);
            f.ins().band(closer, m)
        }
        None => f.ins().band(closer, past),
    };
    let (close, through) = (f.create_block(), f.create_block());
    // No closer in the block: open through it, or (an `else`) look past it first.
    let none = if scan.is_some() { f.create_block() } else { through };
    f.ins().brif(cm, close, &[], none, &[]);

    f.switch_to_block(close);
    let c = f.ins().ctz(cm);
    or(&mut *f, kind.open, bit);
    let all = f.ins().iconst(types::I64, -1);
    let start = f.ins().ishl(all, t);
    let below = low(&mut *f, c);
    let fill = f.ins().band(start, below);
    or(&mut *f, kind.fill, fill);
    let to = closer_end(&mut *f, kind, c, second);
    let upto = low(&mut *f, to);
    let h = f.ins().band(upto, past);
    or(&mut *f, hidden, h);
    let now = template_last(&mut *f, kind, k, (c, second), last, walk, or);
    f.ins().jump(head, &[to.into(), now.into()]);

    f.switch_to_block(through);
    or(&mut *f, kind.open, bit);
    let all = f.ins().iconst(types::I64, -1);
    let start = f.ins().ishl(all, t);
    or(&mut *f, kind.fill, start);
    let past2 = after(&mut *f, t);
    or(&mut *f, hidden, past2);
    let open = f.ins().iconst(types::I64, k as i64 + 1);
    // The opener's bytes past the block: the next block's closer is found past them (`skip`).
    let resume = match reach {
        Some(n) => n,
        None => f.ins().iconst(types::I64, 0),
    };
    f.ins().jump(exit, &[open.into(), resume.into(), last.into()]);

    let (Some(tests), Some((e, m))) = (scan, kind.empty) else { return };
    let flags = MemFlags::trusted();
    let empty = f.create_block();
    f.switch_to_block(none);
    // Known: no byte of the closer left in the file.
    let io_state = io_of(f);
    let state = f.ins().load(types::I64, flags, io_state, 0);
    let flag = f.ins().band_imm(state, 1i64 << (lay.flags + k as u8));
    let scan_start = f.create_block();
    f.ins().brif(flag, empty, &[], scan_start, &[]);

    // The scan: places `64 (i + 1)` on, below `len + k` for the least `k` of an `Inside` test,
    // eight a word. Place `p`'s tests read the file's byte `p - k` for each `(k, test)`.
    f.switch_to_block(scan_start);
    let inside = tests.iter().filter(|x| x.1 == ByteTest::Inside).map(|x| x.0).min().expect("an inside test");
    let limit = f.ins().iadd_imm(len, i64::from(inside));
    let next = f.ins().iadd_imm(i, 1);
    let p0 = f.ins().ishl_imm(next, 6);
    let i64s = f.ins().ishl_imm(i, 6);
    let file = f.ins().isub(base, i64s);
    let word = f.create_block();
    f.append_block_param(word, types::I64);
    f.ins().jump(word, &[p0.into()]);
    f.switch_to_block(word);
    heads.push((word, Step::Word));
    let p = f.block_params(word)[0];
    let (body, missing) = (f.create_block(), f.create_block());
    let more = f.ins().icmp(IntCC::SignedLessThan, p, limit);
    f.ins().brif(more, body, &[], missing, &[]);
    f.switch_to_block(body);
    let at = f.ins().iadd(file, p);
    let mut hits = f.ins().iconst(types::I64, 0x8080_8080_8080_8080u64 as i64);
    for &(off, test) in tests {
        if let ByteTest::Eq(b) = test {
            let x = f.ins().load(types::I64, MemFlags::new().with_notrap().with_readonly(), at, -i32::from(off));
            let eq = eq_bytes(&mut *f, x, b);
            hits = f.ins().band(hits, eq);
        }
    }
    // The places below the limit: `8 (limit - p)` low bits, at most 64.
    let rem = f.ins().isub(limit, p);
    let rem = f.ins().ishl_imm(rem, 3);
    let room = low(&mut *f, rem);
    let hits = f.ins().band(hits, room);
    let on = f.ins().iadd_imm(p, 8);
    f.ins().brif(hits, through, &[], word, &[on.into()]);
    f.switch_to_block(missing);
    let state = f.ins().load(types::I64, flags, io_state, 0);
    let state = f.ins().bor_imm(state, 1i64 << (lay.flags + k as u8));
    f.ins().store(flags, state, io_state, 0);
    f.ins().jump(empty, &[]);

    // The empty value at `t`; places `t + 1 ..= t + m - 1` hidden.
    f.switch_to_block(empty);
    or(&mut *f, e, bit);
    let to = f.ins().iadd_imm(t, i64::from(m));
    let upto = low(&mut *f, to);
    let h = f.ins().band(upto, past);
    or(&mut *f, hidden, h);
    f.ins().jump(head, &[to.into(), last.into()]);
}

/// The words' address: the function's first parameter.
fn io_of(f: &mut FunctionBuilder<'_>) -> Value {
    let entry = f.func.layout.entry_block().expect("an entry");
    f.func.dfg.block_params(entry)[0]
}

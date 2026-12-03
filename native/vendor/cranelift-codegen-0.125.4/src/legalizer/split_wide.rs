//! rerail's patch (decision 0755): each 256-bit vector operation the x64 back end has no 256-bit lowering for, made
//! two operations on its 128-bit halves (`vlow`, `vhigh`) and their pair (`vconcat`). It runs after the e-graph,
//! where `wide_vectors` is set. Which operations are lowered whole is `whole`: it matches the 256-bit rules at the
//! end of x64's `lower.isle`.

use crate::cursor::{Cursor, FuncCursor};
use crate::ir::condcodes::IntCC;
use crate::ir::{self, InstBuilder, InstBuilderBase, InstructionData, Opcode, Type, Value};
use std::collections::HashMap;
use std::vec::Vec;

fn wide(t: Type) -> bool {
    t.is_vector() && t.bits() == 256
}

/// Whether x64's lowering takes `inst` whole at 256 bits.
fn whole(func: &ir::Function, inst: ir::Inst) -> bool {
    let dfg = &func.dfg;
    let ty = dfg.ctrl_typevar(inst);
    let arg_ty = dfg.inst_args(inst).first().map(|&a| dfg.value_type(a));
    let lane = ty.lane_bits();
    let arg_lane = arg_ty.map_or(0, |t| t.lane_bits());
    match dfg.insts[inst].opcode() {
        Opcode::Load
        | Opcode::Store
        | Opcode::Vconst
        | Opcode::Iadd
        | Opcode::Isub
        | Opcode::Ineg
        | Opcode::Band
        | Opcode::Bor
        | Opcode::Bxor
        | Opcode::Bnot
        | Opcode::BandNot
        | Opcode::Bitselect
        | Opcode::Splat
        | Opcode::Vlow
        | Opcode::Vhigh
        | Opcode::Vconcat
        | Opcode::Fadd
        | Opcode::Fsub
        | Opcode::Fmul
        | Opcode::Fdiv
        | Opcode::SwidenLow
        | Opcode::SwidenHigh
        | Opcode::UwidenLow
        | Opcode::UwidenHigh
        | Opcode::VanyTrue => true,
        Opcode::Bitcast => arg_ty.is_some_and(wide) && wide(ty),
        Opcode::Imul => lane == 16 || lane == 32,
        Opcode::Smin | Opcode::Smax | Opcode::Umin | Opcode::Umax => lane <= 32,
        Opcode::Ishl | Opcode::Ushr => lane >= 16,
        Opcode::IshlLanes | Opcode::UshrLanes => lane >= 32,
        Opcode::SshrLanes => lane == 32,
        Opcode::Sshr => lane == 16 || lane == 32,
        Opcode::FcvtFromSint => lane == 32 && ty.is_float() && arg_lane == 32,
        Opcode::VhighBits => arg_lane != 16,
        Opcode::Icmp => match dfg.insts[inst] {
            InstructionData::IntCompare { cond, .. } => {
                arg_lane <= 32
                    || matches!(
                        cond,
                        IntCC::Equal
                            | IntCC::NotEqual
                            | IntCC::SignedGreaterThan
                            | IntCC::SignedLessThan
                            | IntCC::SignedGreaterThanOrEqual
                            | IntCC::SignedLessThanOrEqual
                    )
            }
            _ => false,
        },
        _ => false,
    }
}

/// Whether `inst` reads or makes a 256-bit vector, and is not control flow (whose values are a register each).
fn touches_wide(func: &ir::Function, inst: ir::Inst) -> bool {
    let dfg = &func.dfg;
    let op = dfg.insts[inst].opcode();
    if op.is_branch() || op.is_call() || op.is_return() {
        return false;
    }
    dfg.inst_args(inst).iter().any(|&a| wide(dfg.value_type(a)))
        || dfg.inst_results(inst).iter().any(|&r| wide(dfg.value_type(r)))
}

/// Split each 256-bit operation without a whole lowering.
pub fn split_wide(func: &mut ir::Function) {
    let mut halves: HashMap<Value, (Value, Value)> = HashMap::new();
    let mut pos = FuncCursor::new(func);
    while let Some(_block) = pos.next_block() {
        // A value's halves are made in the block that uses them: another block's may not dominate this one's uses.
        halves.clear();
        while let Some(inst) = pos.next_inst() {
            if !touches_wide(pos.func, inst) || whole(pos.func, inst) {
                continue;
            }
            split(&mut pos, inst, &mut halves);
        }
    }
}

/// `v`'s halves: a pair's own, else `vlow` and `vhigh` of it, before the cursor's instruction.
fn halves_of(pos: &mut FuncCursor, v: Value, memo: &mut HashMap<Value, (Value, Value)>) -> (Value, Value) {
    if let Some(&h) = memo.get(&v) {
        return h;
    }
    if let ir::ValueDef::Result(def, 0) = pos.func.dfg.value_def(v) {
        if pos.func.dfg.insts[def].opcode() == Opcode::Vconcat {
            let a = pos.func.dfg.inst_args(def);
            return (a[0], a[1]);
        }
    }
    let h = (pos.ins().vlow(v), pos.ins().vhigh(v));
    memo.insert(v, h);
    h
}

fn split(pos: &mut FuncCursor, inst: ir::Inst, memo: &mut HashMap<Value, (Value, Value)>) {
    let data = pos.func.dfg.insts[inst];
    let ty = pos.func.dfg.ctrl_typevar(inst);
    let args: Vec<Value> = pos.func.dfg.inst_args(inst).to_vec();
    match data {
        InstructionData::BinaryImm8 { opcode: Opcode::Extractlane, arg, imm } => {
            let n = pos.func.dfg.value_type(arg).lane_count() as u8;
            let (lo, hi) = halves_of(pos, arg, memo);
            let (h, k) = if imm < n / 2 { (lo, imm) } else { (hi, imm - n / 2) };
            pos.func.dfg.replace(inst).extractlane(h, k);
        }
        InstructionData::TernaryImm8 { opcode: Opcode::Insertlane, args: [x, y], imm } => {
            let n = ty.lane_count() as u8;
            let (lo, hi) = halves_of(pos, x, memo);
            let (lo, hi) = if imm < n / 2 {
                (pos.ins().insertlane(lo, y, imm), hi)
            } else {
                (lo, pos.ins().insertlane(hi, y, imm - n / 2))
            };
            pos.func.dfg.replace(inst).vconcat(lo, hi);
        }
        InstructionData::TernaryImm8 { opcode: Opcode::LoadLane, args: [x, p], imm } => {
            let n = ty.lane_count() as u8;
            let (lo, hi) = halves_of(pos, x, memo);
            let (lo, hi) = if imm < n / 2 {
                (pos.ins().load_lane(lo, p, imm), hi)
            } else {
                (lo, pos.ins().load_lane(hi, p, imm - n / 2))
            };
            pos.func.dfg.replace(inst).vconcat(lo, hi);
        }
        InstructionData::Unary { opcode: Opcode::VallTrue, arg } => {
            let (lo, hi) = halves_of(pos, arg, memo);
            let (a, b) = (pos.ins().vall_true(lo), pos.ins().vall_true(hi));
            pos.func.dfg.replace(inst).band(a, b);
        }
        InstructionData::Unary { opcode: Opcode::VhighBits, arg } => {
            let n = i64::from(pos.func.dfg.value_type(arg).lane_count());
            let (lo, hi) = halves_of(pos, arg, memo);
            let (a, b) = (pos.ins().vhigh_bits(ty, lo), pos.ins().vhigh_bits(ty, hi));
            let s = pos.ins().iconst(ty, n / 2);
            let b = pos.ins().ishl(b, s);
            pos.func.dfg.replace(inst).bor(a, b);
        }
        InstructionData::Binary { opcode: op @ (Opcode::Snarrow | Opcode::Unarrow | Opcode::Uunarrow | Opcode::IaddPairwise), args: [x, y] } => {
            // The result's lanes are `x`'s, then `y`'s: each half of it from one operand's halves.
            let (xl, xh) = halves_of(pos, x, memo);
            let (yl, yh) = halves_of(pos, y, memo);
            let f = |pos: &mut FuncCursor, a, b| match op {
                Opcode::Snarrow => pos.ins().snarrow(a, b),
                Opcode::Unarrow => pos.ins().unarrow(a, b),
                Opcode::Uunarrow => pos.ins().uunarrow(a, b),
                _ => pos.ins().iadd_pairwise(a, b),
            };
            let (lo, hi) = (f(pos, xl, xh), f(pos, yl, yh));
            pos.func.dfg.replace(inst).vconcat(lo, hi);
        }
        _ => {
            let op = data.opcode();
            assert!(
                !matches!(
                    op,
                    Opcode::Shuffle
                        | Opcode::Swizzle
                        | Opcode::ScalarToVector
                        | Opcode::FvpromoteLow
                        | Opcode::Fvdemote
                ),
                "split_wide: {op} moves lanes across a 256-bit vector's halves"
            );
            // Lane by lane: the same operation on each half, every 256-bit operand split, the rest (scalars) as
            // they are.
            let results = pos.func.dfg.inst_results(inst);
            assert!(results.len() == 1 && wide(pos.func.dfg.value_type(results[0])), "split_wide: {op}'s result is not one 256-bit vector");
            let mut parts = [Vec::new(), Vec::new()];
            for &a in &args {
                let at = pos.func.dfg.value_type(a);
                assert!(!at.is_vector() || wide(at), "split_wide: {op} of a {at} to a {ty}");
                if wide(at) {
                    let (lo, hi) = halves_of(pos, a, memo);
                    parts[0].push(lo);
                    parts[1].push(hi);
                } else {
                    parts[0].push(a);
                    parts[1].push(a);
                }
            }
            let half_ty = if ty.is_vector() { ty.half_vector().expect("a 256-bit vector's half") } else { ty };
            let mut made = [None, None];
            for (h, p) in parts.iter().enumerate() {
                let mut d = data.deep_clone(&mut pos.func.dfg.value_lists);
                d.arguments_mut(&mut pos.func.dfg.value_lists).copy_from_slice(p);
                let (i, dfg) = pos.ins().build(d, half_ty);
                made[h] = Some(dfg.first_result(i));
            }
            let (lo, hi) = (made[0].unwrap(), made[1].unwrap());
            pos.func.dfg.replace(inst).vconcat(lo, hi);
        }
    }
}

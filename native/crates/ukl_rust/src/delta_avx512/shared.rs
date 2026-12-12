//! What the delta operations' kernels (`mod.rs`) share, each once: their prelude, and their functions' instances,
//! each named by its text (rerail-ukl-vec's `rs::share`). Written by rerail-delta-device's tests: do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes it again.
#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
pub(super) unsafe fn l64(a: R<2>) -> [u64; 16] {
	let x = words2(a);
	let mut _o = [0u64; 16];
	let mut j = 0usize;
	while j < 16 { _o[j] = x[j] as u64 | (x[j + 16] as u64) << 32; j += 1; }
	_o
}
#[inline(always)]
pub(super) unsafe fn r64(a: [u64; 16]) -> R<2> {
	let mut _o = [0u32; 32];
	let mut j = 0usize;
	while j < 16 { _o[j] = a[j] as u32; _o[j + 16] = (a[j] >> 32) as u32; j += 1; }
	regs2(_o)
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
pub(super) unsafe fn first(k: &R<1>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
pub(super) unsafe fn last(k: &R<1>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
pub(super) unsafe fn base_on(k: &R<1>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}
/// Each lane's address: base `b` and its index of `i` times `s`.
#[inline(always)]
pub(super) unsafe fn at(b: u64, i: R<1>, s: u64) -> [u64; 16] {
	let i = words1(i);
	let mut _o = [0u64; 16];
	let mut j = 0usize;
	while j < 16 { _o[j] = b.wrapping_add((i[j] as u64).wrapping_mul(s)); j += 1; }
	_o
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
pub(super) unsafe fn ld64n(b: u64) -> R<2> {
	let mut _o = [0u64; 16];
	let mut j = 0usize;
	while j < 16 { _o[j] = (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned(); j += 1; }
	r64(_o)
}
#[inline(always)]
pub(super) unsafe fn st64n(b: u64, v: R<2>) {
	let a = l64(v);
	for j in 0..16 {
		(b.wrapping_add(8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
pub(super) unsafe fn fla(b: u64, s: u64) -> R<2> {
	let mut _o = [0u64; 16];
	let mut j = 0usize;
	while j < 16 { _o[j] = b.wrapping_add((j as u64).wrapping_mul(s)); j += 1; }
	r64(_o)
}
/// Each running lane of `k`'s `n` bytes copied from `f[j]` to `t[j]`, in lane order.
#[inline(always)]
pub(super) unsafe fn cpy(t: [u64; 16], f: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, n);
		}
	}
}
/// Each running lane of `k`'s `n` bytes at `t[j]` zeroed.
#[inline(always)]
pub(super) unsafe fn zro(t: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			core::ptr::write_bytes(t[j] as *mut u8, 0, n);
		}
	}
}
/// Lanes' places a block: lane `j`'s `n` bytes at `t + j n`, from `f + j n`. Every lane of `k` running, one copy of the
/// block; else each running lane's.
#[inline(always)]
pub(super) unsafe fn cpyb(t: u64, f: u64, k: &R<1>, n: usize) {
	if all(k) {
		core::ptr::copy(f as *const u8, t as *mut u8, 16 * n);
	} else {
		let mut b = bits(k);
		while b != 0 {
			let j = b.trailing_zeros() as usize;
			core::ptr::copy((f as usize).wrapping_add(j.wrapping_mul(n)) as *const u8, (t as usize).wrapping_add(j.wrapping_mul(n)) as *mut u8, n);
			b &= b - 1;
		}
	}
}
/// Lanes' places a block (`cpyb`) zeroed.
#[inline(always)]
pub(super) unsafe fn zrob(t: u64, k: &R<1>, n: usize) {
	if all(k) {
		core::ptr::write_bytes(t as *mut u8, 0, 16 * n);
	} else {
		let mut b = bits(k);
		while b != 0 {
			let j = b.trailing_zeros() as usize;
			core::ptr::write_bytes((t as usize).wrapping_add(j.wrapping_mul(n)) as *mut u8, 0, n);
			b &= b - 1;
		}
	}
}
/// A thread's frames for a kernel's entry, at least `need` bytes: one buffer for every kernel (an entry runs no other).
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn scratch(need: usize) -> *mut u8 {
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	})
}

/// Woven places (`weave`): lane `j`'s `n` bytes word by word, its word at byte `c` at `t + 32 c + 4 j`, from
/// `f`'s: each word's lanes a run, the lanes of `k` its, the others' as they were.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn cpyw(t: u64, f: u64, k: &R<1>, n: usize) {
	for c in (0..n).step_by(4) {
		let (s, d) = ((f as usize + 32 * c) as *const u32, (t as usize + 32 * c) as *mut u32);
		let a: R<1> = R([{ let r = 0usize; vld1q_u32(s.add(16 * r)) }]);
		let o: R<1> = R([{ let r = 0usize; vld1q_u32(d.add(16 * r)) }]);
		let v: R<1> = bsl_r(*k, a, o);
		for r in 0..1 {
			vst1q_u32(d.add(16 * r), v.0[r]);
		}
	}
}
/// Woven places zeroed (`cpyw`).
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn zrow(t: u64, k: &R<1>, n: usize) {
	for c in (0..n).step_by(4) {
		let d = (t as usize + 32 * c) as *mut u32;
		let o: R<1> = R([{ let r = 0usize; vld1q_u32(d.add(16 * r)) }]);
		let v: R<1> = bsl_r(*k, R([vdupq_n_u32(0); 1]), o);
		for r in 0..1 {
			vst1q_u32(d.add(16 * r), v.0[r]);
		}
	}
}
/// Woven places at each lane's own address (`cpyw`).
#[inline(always)]
pub(super) unsafe fn cpywg(t: [u64; 16], f: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			for c in (0..n).step_by(4) {
				core::ptr::copy((f[j] as usize + 32 * c) as *const u8, (t[j] as usize + 32 * c) as *mut u8, 4);
			}
		}
	}
}
#[inline(always)]
pub(super) unsafe fn zrowg(t: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			for c in (0..n).step_by(4) {
				core::ptr::write_bytes((t[j] as usize + 32 * c) as *mut u8, 0, 4);
			}
		}
	}
}
/// The kernel's arguments into its frame (`argv`'s each): `(argument, offset, bytes, each lane's, a pointer)`, each
/// lane's at its place and the lane times its bytes, else once, in the first lane's. A pointer is the host's `usize`
/// widened to the device's 8 bytes (wasm32's 4-byte pointers; elsewhere the same 8 bytes).
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn fill(fp: *mut u8, argv: *const *const u8, at: &[(usize, usize, usize, bool, bool)]) {
	for &(j, off, n, each, ptr) in at {
		let a = argv.wrapping_add(j).read_unaligned();
		let wide = if ptr { (a as *const usize).read_unaligned() as u64 } else { 0 };
		let s = if ptr { &wide as *const u64 as *const u8 } else { a };
		if each {
			for lane in 0..16 {
				core::ptr::copy(s, fp.add(off + lane * n), n);
			}
		} else {
			core::ptr::copy(s, fp.add(off), n);
		}
	}
}
/// What a function of the kernel reads of its launch: its group's, its chunk's first thread, its lanes' frame, the
/// group's threadgroup memory, the kernel's arguments.
#[derive(Clone, Copy)]
pub(super) struct Cx<'a> {
	pub(super) l: &'a Launch,
	pub(super) lid0: u32,
	pub(super) fp: *mut u8,
	pub(super) tg: *mut u8,
	pub(super) argv: *const *const u8,
}

pub(super) use super::shared_1::*;
pub(super) use super::shared_2::*;
pub(super) use super::shared_3::*;
pub(super) use super::shared_4::*;
pub(super) use super::shared_5::*;
pub(super) use super::shared_6::*;
pub(super) use super::shared_7::*;
pub(super) use super::shared_8::*;
pub(super) use super::shared_9::*;
pub(super) use super::shared_10::*;
pub(super) use super::shared_11::*;
pub(super) use super::shared_12::*;
pub(super) use super::shared_13::*;
pub(super) use super::shared_14::*;
pub(super) use super::shared_15::*;
pub(super) use super::shared_16::*;
pub(super) use super::shared_17::*;
pub(super) use super::shared_18::*;
pub(super) use super::shared_19::*;
pub(super) use super::shared_20::*;
pub(super) use super::shared_21::*;
pub(super) use super::shared_22::*;
pub(super) use super::shared_23::*;
pub(super) use super::shared_24::*;
pub(super) use super::shared_25::*;
pub(super) use super::shared_26::*;
pub(super) use super::shared_27::*;
pub(super) use super::shared_28::*;
pub(super) use super::shared_29::*;
pub(super) use super::shared_30::*;
pub(super) use super::shared_31::*;
pub(super) use super::shared_32::*;
pub(super) use super::shared_33::*;
pub(super) use super::shared_34::*;
pub(super) use super::shared_35::*;
pub(super) use super::shared_36::*;
pub(super) use super::shared_37::*;
pub(super) use super::shared_38::*;
pub(super) use super::shared_39::*;
pub(super) use super::shared_40::*;
pub(super) use super::shared_41::*;
pub(super) use super::shared_42::*;
pub(super) use super::shared_43::*;
pub(super) use super::shared_44::*;
pub(super) use super::shared_45::*;
pub(super) use super::shared_46::*;
pub(super) use super::shared_47::*;
pub(super) use super::shared_48::*;
pub(super) use super::shared_49::*;
pub(super) use super::shared_50::*;
pub(super) use super::shared_51::*;
pub(super) use super::shared_52::*;
pub(super) use super::shared_53::*;
pub(super) use super::shared_54::*;
pub(super) use super::shared_55::*;
pub(super) use super::shared_56::*;
pub(super) use super::shared_57::*;
pub(super) use super::shared_58::*;
pub(super) use super::shared_59::*;
pub(super) use super::shared_60::*;
pub(super) use super::shared_61::*;
pub(super) use super::shared_62::*;
pub(super) use super::shared_63::*;
pub(super) use super::shared_64::*;
pub(super) use super::shared_65::*;
pub(super) use super::shared_66::*;
pub(super) use super::shared_67::*;
pub(super) use super::shared_68::*;
pub(super) use super::shared_69::*;
pub(super) use super::shared_70::*;
pub(super) use super::shared_71::*;
pub(super) use super::shared_72::*;
pub(super) use super::shared_73::*;
pub(super) use super::shared_74::*;
pub(super) use super::shared_75::*;
pub(super) use super::shared_76::*;
pub(super) use super::shared_77::*;
pub(super) use super::shared_78::*;
pub(super) use super::shared_79::*;
pub(super) use super::shared_80::*;
pub(super) use super::shared_81::*;
pub(super) use super::shared_82::*;
pub(super) use super::shared_83::*;
pub(super) use super::shared_84::*;
pub(super) use super::shared_85::*;
pub(super) use super::shared_86::*;
pub(super) use super::shared_87::*;
pub(super) use super::shared_88::*;

//! `parent_back` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<16>) -> [u64; 32] {
	let x = words16(a);
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = x[j] as u64 | (x[j + 32] as u64) << 32; j += 1; }
	_o
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	let mut _o = [0u32; 64];
	let mut j = 0usize;
	while j < 32 { _o[j] = a[j] as u32; _o[j + 32] = (a[j] >> 32) as u32; j += 1; }
	regs16(_o)
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<8>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}
/// Each lane's address: base `b` and its index of `i` times `s`.
#[inline(always)]
unsafe fn at(b: u64, i: R<8>, s: u64) -> [u64; 32] {
	let i = words8(i);
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = b.wrapping_add((i[j] as u64).wrapping_mul(s)); j += 1; }
	_o
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<16> {
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned(); j += 1; }
	r64(_o)
}
#[inline(always)]
unsafe fn st64n(b: u64, v: R<16>) {
	let a = l64(v);
	for j in 0..32 {
		(b.wrapping_add(8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
unsafe fn fla(b: u64, s: u64) -> R<16> {
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = b.wrapping_add((j as u64).wrapping_mul(s)); j += 1; }
	r64(_o)
}
/// Each running lane of `k`'s `n` bytes copied from `f[j]` to `t[j]`, in lane order.
#[inline(always)]
unsafe fn cpy(t: [u64; 32], f: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, n);
		}
	}
}
/// Each running lane of `k`'s `n` bytes at `t[j]` zeroed.
#[inline(always)]
unsafe fn zro(t: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			core::ptr::write_bytes(t[j] as *mut u8, 0, n);
		}
	}
}
/// Lanes' places a block: lane `j`'s `n` bytes at `t + j n`, from `f + j n`. Every lane of `k` running, one copy of the
/// block; else each running lane's.
#[inline(always)]
unsafe fn cpyb(t: u64, f: u64, k: &R<8>, n: usize) {
	if all(k) {
		core::ptr::copy(f as *const u8, t as *mut u8, 32 * n);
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
unsafe fn zrob(t: u64, k: &R<8>, n: usize) {
	if all(k) {
		core::ptr::write_bytes(t as *mut u8, 0, 32 * n);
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
unsafe fn scratch(need: usize) -> *mut u8 {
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
unsafe fn cpyw(t: u64, f: u64, k: &R<8>, n: usize) {
	for c in (0..n).step_by(4) {
		let (s, d) = ((f as usize + 32 * c) as *const u32, (t as usize + 32 * c) as *mut u32);
		let a: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(s.add(4 * r)); r += 1; } R(_o) };
		let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(d.add(4 * r)); r += 1; } R(_o) };
		let v: R<8> = bsl_r(*k, a, o);
		for r in 0..8 {
			vst1q_u32(d.add(4 * r), v.0[r]);
		}
	}
}
/// Woven places zeroed (`cpyw`).
unsafe fn zrow(t: u64, k: &R<8>, n: usize) {
	for c in (0..n).step_by(4) {
		let d = (t as usize + 32 * c) as *mut u32;
		let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(d.add(4 * r)); r += 1; } R(_o) };
		let v: R<8> = bsl_r(*k, R([vdupq_n_u32(0); 8]), o);
		for r in 0..8 {
			vst1q_u32(d.add(4 * r), v.0[r]);
		}
	}
}
/// Woven places at each lane's own address (`cpyw`).
#[inline(always)]
unsafe fn cpywg(t: [u64; 32], f: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			for c in (0..n).step_by(4) {
				core::ptr::copy((f[j] as usize + 32 * c) as *const u8, (t[j] as usize + 32 * c) as *mut u8, 4);
			}
		}
	}
}
#[inline(always)]
unsafe fn zrowg(t: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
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
unsafe fn fill(fp: *mut u8, argv: *const *const u8, at: &[(usize, usize, usize, bool, bool)]) {
	for &(j, off, n, each, ptr) in at {
		let a = argv.wrapping_add(j).read_unaligned();
		let wide = if ptr { (a as *const usize).read_unaligned() as u64 } else { 0 };
		let s = if ptr { &wide as *const u64 as *const u8 } else { a };
		if each {
			for lane in 0..32 {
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

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b1_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3, a4_4, a4_5, a4_6, a4_7]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let mut v8: R<8>;
	let mut v23: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: R<8>;
	let mut v44: u32;
	let mut v45: R<8>;
	let mut v50: u32;
	let mut v51: R<8>;
	let mut v76: R<8>;
	let mut v59: u32;
	let mut v61: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v72: u32;
	let mut v74: R<8>;
	let mut v79: u64;
	let mut v86: u64;
	let mut v84: u64;
	let mut v88: R<8>;
	let mut v89: R<16>;
	let mut v94: R<16>;
	let mut v95: R<16>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: R<8>;
	let mut v117: u64;
	let mut v119: R<16>;
	let mut v122: R<16>;
	let mut v127: R<8>;
	let mut v128: R<16>;
	let mut v131: R<16>;
	let mut v133: u64;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v138: R<16>;
	let mut v142: R<8>;
	let mut v143: R<16>;
	let mut v146: R<16>;
	let mut v148: R<8>;
	let mut v153: u32;
	let mut v156: R<8>;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v160: R<8>;
	let mut v162: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v170: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: u64;
	let mut v177: R<16>;
	let mut v180: R<8>;
	let mut v193: R<16>;
	let mut v182: R<8>;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: u64;
	let mut v189: R<16>;
	let mut v200: R<8>;
	let mut v201: R<16>;
	let mut v196: R<8>;
	let mut v206: R<16>;
	let mut v217: R<8>;
	let mut v218: R<16>;
	let mut v208: R<8>;
	let mut v210: R<8>;
	let mut v213: R<16>;
	let mut v221: R<8>;
	let mut v222: R<8>;
	let mut v223: R<8>;
	let mut v224: bool;
	let mut v247: R<8>;
	let mut v248: R<8>;
	let mut v249: bool;
	let mut v226: R<8>;
	let mut v252: R<8>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v261: R<16>;
	let mut v262: R<16>;
	let mut v265: R<16>;
	let mut v267: R<16>;
	let mut v269: R<16>;
	let mut v273: R<16>;
	let mut v274: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v283: R<16>;
	let mut v284: R<16>;
	let mut v287: R<8>;
	let mut v231: u32;
	let mut v235: u32;
	let mut v238: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v244: R<16>;
	let mut v290: R<8>;
	let mut v295: R<16>;
	let mut v314: R<8>;
	let mut v315: R<16>;
	let mut v298: R<8>;
	let mut v300: R<8>;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v309: R<16>;
	let mut v318: u64;
	let mut v325: u64;
	let mut v323: u64;
	let mut v326: R<16>;
	'b3: {
		v8 = k;
		v23 = 0u64;
		v34 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = (v34.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v38 = 1u32.wrapping_add(a3);
		v39 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v44 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v45 = mul_r(v39, splat(v44 as u32));
		v50 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v51 = add_r(v45, splat(v50 as u32));
		if ((v38 == 0u32)) {
			v76 = v51;
			break 'b3;
		} else {
			v59 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v61 = sub_r(splat(v59 as u32), ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v39.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v63 = clt_r(v61, splat(1024u32 as u32));
			v64 = bic_r(v8, v63);
			v65 = bsl_r(v64, splat(1024u32 as u32), v61);
			v72 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(v38)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v74 = add_r(v51, mul_r(v65, splat(v72 as u32)));
			v76 = v74;
			break 'b3;
		}
	}
	'b6: {
		if ((v37 >= 8u32)) {
			v79 = (!0u64);
			v86 = v79;
			break 'b6;
		} else {
			v84 = 1u64.wrapping_shl(((v37.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v86 = v84;
			break 'b6;
		}
	}
	'b11: {
		v88 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v37 as u32));
		v89 = cat_w(v76, R([vdupq_n_u32(0); 8]));
		v94 = lda_u64(add64(splat64(a0 as u64), add64(v89, cat_w(v88, R([vdupq_n_u32(0); 8])))), v8);
		v95 = and_r(v94, splat64(v86 as u64));
		v97 = eq64(v95, splat64(v86 as u64));
		v98 = and_r(v8, v97);
		v99 = bic_r(v8, v97);
		v100 = any(&v98);
		if v100 {
			'b12: {
				v103 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v109 = (((a1.wrapping_add((((44u32.wrapping_add(v103).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v115 = (((a1.wrapping_add((((60u32.wrapping_add(v103).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v116 = mul_r(v39, splat(4u32 as u32));
				v117 = (v115 as u64);
				v119 = add64(splat64(v117 as u64), cat_w(v116, R([vdupq_n_u32(0); 8])));
				if v100 {
					v127 = ld_u32((0u64.wrapping_add((v117 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v116), 1);
					v128 = cat_w(v127, R([vdupq_n_u32(0); 8]));
					v131 = v128;
					break 'b12;
				} else {
					v131 = splat64(v23 as u64);
					break 'b12;
				}
			}
			'b15: {
				v133 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v135 = lo::<8, 16>(and_r(v131, splat64(v133 as u64)));
				v136 = add_r(v116, splat(4u32 as u32));
				v138 = add64(splat64(v117 as u64), cat_w(v136, R([vdupq_n_u32(0); 8])));
				if v100 {
					v142 = ld_u32((0u64.wrapping_add((v117 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v136), 1);
					v143 = cat_w(v142, R([vdupq_n_u32(0); 8]));
					v146 = v143;
					break 'b15;
				} else {
					v146 = splat64(v23 as u64);
					break 'b15;
				}
			}
			'b20: {
				v148 = lo::<8, 16>(and_r(v146, splat64(v133 as u64)));
				v153 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v156 = sub_r(splat(v153.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v116);
				v158 = clt_r(splat(4u32 as u32), v156);
				v159 = bic_r(v98, v158);
				v160 = bsl_r(v159, v156, splat(4u32 as u32));
				v162 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v164 = ceq_r(v162, splat(0u32 as u32));
				v165 = bic_r(v98, v164);
				v166 = any(&v165);
				if v166 {
					'b23: {
						v170 = add_r(v135, mul_r(splat(2u32 as u32), sub_r(v162, splat(1u32 as u32))));
						v172 = clt_r(v170, v148);
						v173 = bic_r(v165, v172);
						v174 = bsl_r(v173, v148, v170);
						v175 = (v109 as u64);
						v177 = add64(splat64(v175 as u64), cat_w(v174, R([vdupq_n_u32(0); 8])));
						if v166 {
							if v166 {
								v200 = ld_u16((0u64.wrapping_add((v175 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v165, v174), 1);
								v201 = cat_w(v200, R([vdupq_n_u32(0); 8]));
								v193 = v201;
								break 'b23;
							} else {
								v193 = splat64(v23 as u64);
								break 'b23;
							}
						} else {
							v193 = splat64(v23 as u64);
							break 'b23;
						}
					}
					v196 = bsl_r(v165, (lo::<8, 16>(and_r(v193, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v180 = v196;
					break 'b20;
				} else {
					v180 = splat(0u32 as u32);
					break 'b20;
				}
			}
			'b28: {
				v182 = add_r(v135, mul_r(splat(2u32 as u32), v162));
				v184 = clt_r(v182, v148);
				v185 = bic_r(v98, v184);
				v186 = bsl_r(v185, v148, v182);
				v187 = (v109 as u64);
				v189 = add64(splat64(v187 as u64), cat_w(v186, R([vdupq_n_u32(0); 8])));
				if v100 {
					if v100 {
						v217 = ld_u16((0u64.wrapping_add((v187 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v186), 1);
						v218 = cat_w(v217, R([vdupq_n_u32(0); 8]));
						v206 = v218;
						break 'b28;
					} else {
						v206 = splat64(v23 as u64);
						break 'b28;
					}
				} else {
					v206 = splat64(v23 as u64);
					break 'b28;
				}
			}
			v208 = lo::<8, 16>(and_r(v206, splat64(65535u64 as u64)));
			v210 = add_r(v135, mul_r(splat(2u32 as u32), v160));
			v213 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v221, v222, v223) = (v98, v180, v180);
			'l29: loop {
				'b34: {
					v224 = any(&v221);
					if v224 {
						v247 = clt_r(v222, v208);
						v248 = and_r(v221, v247);
						v249 = any(&v248);
						if v249 {
							v252 = add_r(v210, v222);
							v254 = clt_r(v252, v148);
							v255 = bic_r(v248, v254);
							v256 = bsl_r(v255, v148, v252);
							v261 = ld_u64((0u64.wrapping_add((v187 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v248, v256), 1);
							v262 = orr_r(v261, splat64(9259542123273814144u64 as u64));
							v265 = sub64(v262, and_r(v213, splat64(((!9259542123273814144u64)) as u64)));
							v267 = and_r(mvn_r(v261), v213);
							v269 = mvn_r(eor_r(v261, v213));
							v273 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v267, and_r(v269, mvn_r(v265))));
							v274 = sub_r(v208, v222);
							v276 = cge_r(v274, splat(8u32 as u32));
							v277 = bic_r(v248, v276);
							v283 = bsl_w(v277, and_r(v273, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v274), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v273);
							v284 = { let w0 = l64(v283); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
							v287 = bsl_r(v248, add_r(v223, (lo::<8, 16>(v284))), v223);
							if v249 {
								v290 = add_r(v222, splat(8u32 as u32));
								(v221, v222, v223) = (v248, v290, v287);
								continue 'l29;
							} else {
								v226 = v287;
								break 'b34;
							}
						} else {
							v226 = v223;
							break 'b34;
						}
					} else {
						v226 = v223;
						break 'b34;
					}
				}
				'b41: {
					v231 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v235 = (v231.wrapping_shr(((v103.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v238 = add_r(v135, mul_r(splat(2u32 as u32), sub_r(v160, splat(1u32 as u32))));
					v240 = clt_r(v238, v148);
					v241 = bic_r(v98, v240);
					v242 = bsl_r(v241, v148, v238);
					v244 = add64(splat64(v187 as u64), cat_w(v242, R([vdupq_n_u32(0); 8])));
					if v100 {
						if v100 {
							v314 = ld_u16((0u64.wrapping_add((v187 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v242), 1);
							v315 = cat_w(v314, R([vdupq_n_u32(0); 8]));
							v295 = v315;
							break 'b41;
						} else {
							v295 = splat64(v23 as u64);
							break 'b41;
						}
					} else {
						v295 = splat64(v23 as u64);
						break 'b41;
					}
				}
				'b44: {
					v298 = add_r(v210, (lo::<8, 16>(and_r(v295, splat64(65535u64 as u64)))));
					v300 = add_r(v298, mul_r(v226, splat(v235 as u32)));
					v302 = clt_r(v300, v148);
					v303 = bic_r(v98, v302);
					v304 = bsl_r(v303, v148, v300);
					v309 = ld_u64((0u64.wrapping_add((v187 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v304), 1);
					if ((v235 >= 8u32)) {
						v318 = (!0u64);
						v325 = v318;
						break 'b44;
					} else {
						v323 = 1u64.wrapping_shl(((v235.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v325 = v323;
						break 'b44;
					}
				}
				v326 = and_r(v309, splat64(v325 as u64));
				v122 = v326;
				break 'b11;
			}
		} else {
			v122 = splat64(v23 as u64);
			break 'b11;
		}
	}
	return bsl_w(v99, v95, v122);
}

/// `parent_back`'s chunk of some lanes.
unsafe fn b0_parent_back_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v10: R<8>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v22: R<8>;
	let mut v29: bool;
	let mut v35: u32;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v71: u32;
	let mut v72: u64;
	let mut v75: u32;
	let mut v77: R<8>;
	let mut v78: R<8>;
	let mut v56: u32;
	let mut v61: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v84: R<8>;
	let mut v87: R<8>;
	let mut v89: R<8>;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: bool;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: bool;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: bool;
	let mut v127: R<8>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v108: R<8>;
	let mut v131: u32;
	let mut v122: R<8>;
	let mut v137: R<8>;
	let mut v140: R<8>;
	let mut v141: bool;
	let mut v142: R<8>;
	let mut v143: bool;
	let mut v145: u32;
	let mut v135: bool;
	let mut v154: R<8>;
	let mut v157: R<8>;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v162: bool;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: bool;
	let mut v171: R<16>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: u64;
	let mut v176: R<8>;
	let mut v177: bool;
	let mut v296: R<8>;
	let mut v297: R<8>;
	let mut v298: u64;
	let mut v299: R<8>;
	let mut v300: bool;
	let mut v303: R<8>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v187: R<16>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: bool;
	let mut v225: R<8>;
	let mut v226: R<16>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v316: R<16>;
	let mut v317: R<8>;
	let mut v318: R<8>;
	let mut v319: bool;
	let mut v322: R<16>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: bool;
	let mut v194: R<8>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: R<16>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: bool;
	let mut v227: bool;
	let mut v338: R<8>;
	let mut v341: R<8>;
	let mut v342: R<8>;
	let mut v343: R<16>;
	let mut v344: R<8>;
	let mut v345: R<8>;
	let mut v346: bool;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v328: R<8>;
	let mut v331: R<8>;
	let mut v335: R<8>;
	let mut v369: R<8>;
	let mut v372: R<16>;
	let mut v376: R<8>;
	let mut v205: R<8>;
	let mut v208: R<8>;
	let mut v209: R<8>;
	let mut v210: R<16>;
	let mut v211: R<16>;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<16>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v222: R<16>;
	let mut v232: u64;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v237: bool;
	let mut v349: R<8>;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v354: R<16>;
	let mut v355: R<16>;
	let mut v356: R<8>;
	let mut v357: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v361: R<16>;
	let mut v362: R<8>;
	let mut v363: R<8>;
	let mut v366: R<16>;
	let mut v380: R<8>;
	let mut v381: R<8>;
	let mut v382: R<8>;
	let mut v383: bool;
	let mut v240: R<8>;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: R<8>;
	let mut v245: bool;
	let mut v230: R<8>;
	let mut v387: R<8>;
	let mut v388: u32;
	let mut v389: R<8>;
	let mut v248: R<8>;
	let mut v249: R<16>;
	let mut v252: R<8>;
	let mut v253: R<8>;
	let mut v255: R<16>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: bool;
	let mut v261: R<16>;
	let mut v390: bool;
	let mut v265: R<8>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: R<16>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v262: R<16>;
	let mut v401: bool;
	let mut v392: R<8>;
	let mut v276: R<8>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v281: R<16>;
	let mut v282: R<16>;
	let mut v283: R<8>;
	let mut v284: R<8>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v288: R<16>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v292: R<16>;
	let mut v405: R<8>;
	let mut v408: R<8>;
	let mut v411: R<8>;
	let mut v394: R<8>;
	let mut v397: R<8>;
	let mut v398: R<8>;
	let mut v399: bool;
	let mut v412: R<8>;
	let mut v413: R<8>;
	let mut v414: bool;
	let mut v521: R<8>;
	let mut v523: R<8>;
	let mut v524: R<8>;
	let mut v525: u64;
	let mut v526: R<8>;
	let mut v527: bool;
	let mut v530: R<8>;
	let mut v417: R<8>;
	let mut v418: R<8>;
	let mut v422: R<8>;
	let mut v423: R<8>;
	let mut v430: R<8>;
	let mut v431: R<8>;
	let mut v432: bool;
	let mut v536: R<8>;
	let mut v537: R<16>;
	let mut v540: R<8>;
	let mut v541: R<8>;
	let mut v543: R<16>;
	let mut v544: R<8>;
	let mut v545: R<8>;
	let mut v546: bool;
	let mut v581: R<8>;
	let mut v582: R<16>;
	let mut v534: R<8>;
	let mut v438: R<8>;
	let mut v439: R<8>;
	let mut v442: R<8>;
	let mut v550: R<8>;
	let mut v553: R<8>;
	let mut v554: R<8>;
	let mut v555: R<16>;
	let mut v556: R<8>;
	let mut v557: R<8>;
	let mut v558: bool;
	let mut v583: bool;
	let mut v444: R<8>;
	let mut v445: R<8>;
	let mut v446: bool;
	let mut v561: R<8>;
	let mut v564: R<8>;
	let mut v565: R<8>;
	let mut v566: R<16>;
	let mut v567: R<16>;
	let mut v568: R<8>;
	let mut v569: R<8>;
	let mut v571: R<8>;
	let mut v572: R<8>;
	let mut v573: R<16>;
	let mut v574: R<8>;
	let mut v575: R<8>;
	let mut v578: R<16>;
	let mut v588: u64;
	let mut v591: R<8>;
	let mut v592: R<8>;
	let mut v593: bool;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v451: u64;
	let mut v452: R<8>;
	let mut v453: bool;
	let mut v456: R<8>;
	let mut v596: R<8>;
	let mut v598: R<8>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v601: bool;
	let mut v586: R<8>;
	let mut v461: R<8>;
	let mut v462: R<16>;
	let mut v465: R<8>;
	let mut v466: R<8>;
	let mut v468: R<16>;
	let mut v469: R<8>;
	let mut v470: R<8>;
	let mut v471: bool;
	let mut v474: R<16>;
	let mut v457: R<8>;
	let mut v458: R<8>;
	let mut v459: bool;
	let mut v604: R<8>;
	let mut v605: R<16>;
	let mut v608: R<8>;
	let mut v609: R<8>;
	let mut v611: R<16>;
	let mut v612: R<8>;
	let mut v613: R<8>;
	let mut v614: bool;
	let mut v617: R<16>;
	let mut v486: R<8>;
	let mut v489: R<8>;
	let mut v490: R<8>;
	let mut v491: R<16>;
	let mut v492: R<8>;
	let mut v493: R<8>;
	let mut v494: bool;
	let mut v478: R<8>;
	let mut v479: R<8>;
	let mut v480: R<8>;
	let mut v483: R<8>;
	let mut v517: u32;
	let mut v621: R<8>;
	let mut v624: R<8>;
	let mut v625: R<8>;
	let mut v626: R<16>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: bool;
	let mut v618: R<16>;
	let mut v497: R<8>;
	let mut v500: R<8>;
	let mut v501: R<8>;
	let mut v502: R<16>;
	let mut v503: R<16>;
	let mut v504: R<8>;
	let mut v505: R<8>;
	let mut v507: R<8>;
	let mut v508: R<8>;
	let mut v509: R<16>;
	let mut v510: R<8>;
	let mut v511: R<8>;
	let mut v514: R<16>;
	let mut v632: R<8>;
	let mut v635: R<8>;
	let mut v636: R<8>;
	let mut v637: R<16>;
	let mut v638: R<16>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v642: R<8>;
	let mut v643: R<8>;
	let mut v644: R<16>;
	let mut v645: R<8>;
	let mut v646: R<8>;
	let mut v648: R<16>;
	'b5: {
		v10 = k;
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as u64);
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v22 = R([vdupq_n_u32(0); 8]);
		v29 = false;
		v35 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v17 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v17.wrapping_add((((v18 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v17.wrapping_add((((v18.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v17.wrapping_add((((v18.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v66 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v67 = iota(cx.lid0);
	v68 = and_r(v67, splat(31u32 as u32));
	v71 = v35.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32);
	v72 = v15.wrapping_add(128u64);
	v75 = v71.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	(v77, v78) = (v10, v22);
	'l8: loop {
		'b13: {
			v79 = v72.wrapping_add(0u64);
			v80 = (if any(&v77) { AtomicU32::from_ptr((v79 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			if ((v80 < v75)) {
				v84 = { let b = bits(&v77); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v79 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
				v87 = v84;
				break 'b13;
			} else {
				v87 = splat(v75 as u32);
				break 'b13;
			}
		}
		'b17: {
			v89 = cge_r(v87, splat(v75 as u32));
			v90 = and_r(v77, v89);
			v91 = orr_r(v78, v90);
			v92 = bic_r(v77, v91);
			v93 = any(&v92);
			if v93 {
				v95 = mul_r(v87, splat(256u32 as u32));
				v96 = add_r(v95, splat(256u32 as u32));
				v98 = clt_r(v96, splat(v71 as u32));
				v99 = bic_r(v92, v98);
				v100 = bsl_r(v99, splat(v71 as u32), v96);
				(v103, v104) = (v92, v95);
				'l16: loop {
					'b24: {
						v105 = any(&v103);
						if v105 {
							v111 = clt_r(v104, v100);
							v112 = and_r(v103, v111);
							v113 = any(&v112);
							if v113 {
								{ let i = words8(v104); stj_u32(v112, splat(0u32 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v113 {
									v122 = add_r(v104, splat(1u32 as u32));
									(v103, v104) = (v112, v122);
									continue 'l16;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					{ let b = bits(&v92); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v72.wrapping_add(128u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
					break 'b17;
				}
			} else {
				break 'b17;
			}
		}
		if v93 {
			(v77, v78) = (v92, v91);
			continue 'l8;
		} else {
			(v127, v128, v129) = (v22, 0u32, v29);
			'l25: loop {
				'b30: {
					v131 = (if true { AtomicU32::from_ptr((v72.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v131 >= v75)) {
						v137 = orr_r(v127, v10);
						(v140, v141) = (v137, true);
						break 'b30;
					} else {
						(v140, v141) = (v127, v129);
						break 'b30;
					}
				}
				'b35: {
					v142 = bic_r(v10, v140);
					v143 = any(&v142);
					if v143 {
						v145 = v128.wrapping_add(1u32);
						if v143 {
							if ((v145 < 65536u32)) {
								(v127, v128, v129) = (v140, v145, v141);
								continue 'l25;
							} else {
								break 'b35;
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				'b40: {
					v135 = (!(if any(&v142) { false } else { v141 }));
					if v135 {
						{ let b = bits(&v10); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v157 = sub_r(v66, v67);
				if v135 {
					v160 = clt_r(v66, splat(v35 as u32));
					v161 = and_r(v10, v160);
					v162 = any(&v161);
					if v162 {
						'b54: {
							v171 = add64(splat64(v13 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v173 = ceq_r(v66, splat(0u32 as u32));
							v174 = and_r(v161, v173);
							v175 = (4294967295u32 as u64);
							v176 = bic_r(v161, v174);
							v177 = any(&v176);
							if v177 {
								v180 = sub_r(v66, splat(1u32 as u32));
								v181 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v176[0], v176[1], v176[2], v176[3], v176[4], v176[5], v176[6], v176[7], 0u32, v180[0], v180[1], v180[2], v180[3], v180[4], v180[5], v180[6], v180[7]);
								v184 = eq64(and_r(v181, splat64(1u64 as u64)), splat64(0u64 as u64));
								v185 = and_r(v176, v184);
								v187 = bsl_w(v185, cat_w(v180, R([vdupq_n_u32(0); 8])), splat64(v175 as u64));
								v188 = orr_r(v174, v185);
								v189 = bic_r(v176, v188);
								v190 = any(&v189);
								if v190 {
									v194 = lo::<8, 16>(shr64(v181, (2u64 as u32) % 64));
									v197 = cge_r(sub_r(v194, splat(1u32 as u32)), v66);
									v198 = and_r(v189, v197);
									v199 = bsl_w(v198, splat64(v175 as u64), v187);
									v200 = orr_r(v188, v198);
									v201 = bic_r(v189, v200);
									v202 = any(&v201);
									if v202 {
										v205 = sub_r(v66, v194);
										v208 = ne64(and_r(v181, splat64(2u64 as u64)), splat64(0u64 as u64));
										v209 = and_r(v201, v208);
										v210 = cat_w(v205, R([vdupq_n_u32(0); 8]));
										v211 = bsl_w(v209, v210, v199);
										v212 = orr_r(v200, v209);
										v213 = bic_r(v201, v212);
										v215 = ceq_r(v205, splat(0u32 as u32));
										v216 = and_r(v213, v215);
										v217 = bsl_w(v216, splat64(v175 as u64), v211);
										v218 = orr_r(v212, v216);
										v219 = bic_r(v213, v218);
										v222 = bsl_w(v219, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v210), v217);
										(v225, v226) = (v161, v222);
										break 'b54;
									} else {
										(v225, v226) = (v161, v199);
										break 'b54;
									}
								} else {
									(v225, v226) = (v161, v187);
									break 'b54;
								}
							} else {
								(v225, v226) = (v161, splat64(v175 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v227 = any(&v225);
								if v227 {
									v232 = 1u64.wrapping_shl(32u64 as u32);
									v235 = ne64(and_r(v226, splat64(v232 as u64)), splat64(0u64 as u64));
									v236 = and_r(v225, v235);
									v237 = any(&v236);
									if v237 {
										'b77: {
											v240 = lo::<8, 16>(v226);
											v242 = ceq_r(v240, splat(0u32 as u32));
											v243 = and_r(v236, v242);
											v244 = bic_r(v236, v243);
											v245 = any(&v244);
											if v245 {
												v248 = sub_r(v240, splat(1u32 as u32));
												v249 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v244[0], v244[1], v244[2], v244[3], v244[4], v244[5], v244[6], v244[7], 0u32, v248[0], v248[1], v248[2], v248[3], v248[4], v248[5], v248[6], v248[7]);
												v252 = eq64(and_r(v249, splat64(1u64 as u64)), splat64(0u64 as u64));
												v253 = and_r(v244, v252);
												v255 = bsl_w(v253, cat_w(v248, R([vdupq_n_u32(0); 8])), splat64(v175 as u64));
												v256 = orr_r(v243, v253);
												v257 = bic_r(v244, v256);
												v258 = any(&v257);
												if v258 {
													v265 = lo::<8, 16>(shr64(v249, (2u64 as u32) % 64));
													v268 = cge_r(sub_r(v265, splat(1u32 as u32)), v240);
													v269 = and_r(v257, v268);
													v270 = bsl_w(v269, splat64(v175 as u64), v255);
													v271 = orr_r(v256, v269);
													v272 = bic_r(v257, v271);
													v273 = any(&v272);
													if v273 {
														v276 = sub_r(v240, v265);
														v279 = ne64(and_r(v249, splat64(2u64 as u64)), splat64(0u64 as u64));
														v280 = and_r(v272, v279);
														v281 = cat_w(v276, R([vdupq_n_u32(0); 8]));
														v282 = bsl_w(v280, v281, v270);
														v283 = orr_r(v271, v280);
														v284 = bic_r(v272, v283);
														v286 = ceq_r(v276, splat(0u32 as u32));
														v287 = and_r(v284, v286);
														v288 = bsl_w(v287, splat64(v175 as u64), v282);
														v289 = orr_r(v283, v287);
														v290 = bic_r(v284, v289);
														v292 = bsl_w(v290, orr_r(splat64(v232 as u64), v281), v288);
														v261 = v292;
														break 'b77;
													} else {
														v261 = v270;
														break 'b77;
													}
												} else {
													v261 = v255;
													break 'b77;
												}
											} else {
												v261 = splat64(v175 as u64);
												break 'b77;
											}
										}
										v262 = bsl_w(v236, v261, v226);
										(v225, v226) = (v236, v262);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let mut b = bits(&v161); if b != 0 { let _ix = words8(v66); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8((lo::<8, 16>(v226)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v165 = clt_r(v66, splat(v35 as u32));
						v166 = and_r(v10, v165);
						v167 = any(&v166);
						if v167 {
							'b57: {
								v296 = ceq_r(v66, splat(0u32 as u32));
								v297 = and_r(v166, v296);
								v298 = (4294967295u32 as u64);
								v299 = bic_r(v166, v297);
								v300 = any(&v299);
								if v300 {
									v309 = sub_r(v66, splat(1u32 as u32));
									v310 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v299[0], v299[1], v299[2], v299[3], v299[4], v299[5], v299[6], v299[7], 0u32, v309[0], v309[1], v309[2], v309[3], v309[4], v309[5], v309[6], v309[7]);
									v313 = eq64(and_r(v310, splat64(1u64 as u64)), splat64(0u64 as u64));
									v314 = and_r(v299, v313);
									v316 = bsl_w(v314, cat_w(v309, R([vdupq_n_u32(0); 8])), splat64(v298 as u64));
									v317 = orr_r(v297, v314);
									v318 = bic_r(v299, v317);
									v319 = any(&v318);
									if v319 {
										v338 = lo::<8, 16>(shr64(v310, (2u64 as u32) % 64));
										v341 = cge_r(sub_r(v338, splat(1u32 as u32)), v66);
										v342 = and_r(v318, v341);
										v343 = bsl_w(v342, splat64(v298 as u64), v316);
										v344 = orr_r(v317, v342);
										v345 = bic_r(v318, v344);
										v346 = any(&v345);
										if v346 {
											v349 = sub_r(v66, v338);
											v352 = ne64(and_r(v310, splat64(2u64 as u64)), splat64(0u64 as u64));
											v353 = and_r(v345, v352);
											v354 = cat_w(v349, R([vdupq_n_u32(0); 8]));
											v355 = bsl_w(v353, v354, v343);
											v356 = orr_r(v344, v353);
											v357 = bic_r(v345, v356);
											v359 = ceq_r(v349, splat(0u32 as u32));
											v360 = and_r(v357, v359);
											v361 = bsl_w(v360, splat64(v298 as u64), v355);
											v362 = orr_r(v356, v360);
											v363 = bic_r(v357, v362);
											v366 = bsl_w(v363, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v354), v361);
											v322 = v366;
											break 'b57;
										} else {
											v322 = v343;
											break 'b57;
										}
									} else {
										v322 = v316;
										break 'b57;
									}
								} else {
									v322 = splat64(v298 as u64);
									break 'b57;
								}
							}
							v326 = ne64(and_r(v322, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v327 = bic_r(v166, v326);
							v328 = lo::<8, 16>(v322);
							v331 = bsl_r(v166, bsl_r(v327, v328, orr_r(splat(2147483648u32 as u32), v328)), splat(4294967295u32 as u32));
							{ let mut b = bits(&v166); if b != 0 { let _ix = words8(v66); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8(v331);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							v303 = v331;
							break 'b51;
						} else {
							v303 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v305 = ceq_r(v68, splat(31u32 as u32));
						v306 = and_r(v10, v305);
						v307 = any(&v306);
						if v307 {
							v369 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v66.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
							v372 = add64(splat64(v14 as u64), mul64(cat_w(v369, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let mut b = bits(&v306); if b != 0 { let _ix = words8(v369); let _ab: u64 = 0u64.wrapping_add((v14 as u64)); let xs = words8(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v66.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(31u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v380 = cge_r(v66, splat(v35 as u32));
					v381 = and_r(v10, v380);
					v382 = bic_r(v10, v381);
					v383 = any(&v382);
					if v383 {
						(v387, v388, v389) = (v382, 0u32, v303);
						'l74: loop {
							'b84: {
								v390 = any(&v387);
								if v390 {
									'b85: {
										v401 = (v388 < 7u32);
										if v401 {
											v405 = cne_r(and_r(v389, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v408 = bsl_r(v387, and_r(v405, clt_r(v389, splat(4294967294u32 as u32))), splat(if v401 { u32::MAX } else { 0 }));
											v411 = v408;
											break 'b85;
										} else {
											v411 = splat(if v401 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v412 = v411;
									v413 = and_r(v387, v412);
									v414 = any(&v413);
									if v414 {
										'b98: {
											v417 = and_r(v389, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v418 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v417.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v422 = { let mut b = bits(&v413); let mut o = [0; 32]; if b != 0 { let _ix = words8(v418); let _ab: u64 = 0u64.wrapping_add((v14 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v423 = cge_r(v417, v157);
											v430 = orr_r(v423, cne_r(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v422.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v417.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)));
											v431 = and_r(v413, v430);
											v432 = any(&v431);
											if v432 {
												v438 = { let mut b = bits(&v431); let mut o = [0; 32]; if b != 0 { let _ix = words8(v417); let _ab: u64 = 0u64.wrapping_add((v13 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v439 = bsl_r(v431, v438, splat(4294967294u32 as u32));
												v442 = v439;
												break 'b98;
											} else {
												v442 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v444 = ceq_r(v442, splat(4294967294u32 as u32));
											v445 = and_r(v413, v444);
											v446 = any(&v445);
											if v446 {
												'b115: {
													v449 = ceq_r(v417, splat(0u32 as u32));
													v450 = and_r(v445, v449);
													v451 = (4294967295u32 as u64);
													v452 = bic_r(v445, v450);
													v453 = any(&v452);
													if v453 {
														v461 = sub_r(v417, splat(1u32 as u32));
														v462 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v452[0], v452[1], v452[2], v452[3], v452[4], v452[5], v452[6], v452[7], 0u32, v461[0], v461[1], v461[2], v461[3], v461[4], v461[5], v461[6], v461[7]);
														v465 = eq64(and_r(v462, splat64(1u64 as u64)), splat64(0u64 as u64));
														v466 = and_r(v452, v465);
														v468 = bsl_w(v466, cat_w(v461, R([vdupq_n_u32(0); 8])), splat64(v451 as u64));
														v469 = orr_r(v450, v466);
														v470 = bic_r(v452, v469);
														v471 = any(&v470);
														if v471 {
															v486 = lo::<8, 16>(shr64(v462, (2u64 as u32) % 64));
															v489 = cge_r(sub_r(v486, splat(1u32 as u32)), v417);
															v490 = and_r(v470, v489);
															v491 = bsl_w(v490, splat64(v451 as u64), v468);
															v492 = orr_r(v469, v490);
															v493 = bic_r(v470, v492);
															v494 = any(&v493);
															if v494 {
																v497 = sub_r(v417, v486);
																v500 = ne64(and_r(v462, splat64(2u64 as u64)), splat64(0u64 as u64));
																v501 = and_r(v493, v500);
																v502 = cat_w(v497, R([vdupq_n_u32(0); 8]));
																v503 = bsl_w(v501, v502, v491);
																v504 = orr_r(v492, v501);
																v505 = bic_r(v493, v504);
																v507 = ceq_r(v497, splat(0u32 as u32));
																v508 = and_r(v505, v507);
																v509 = bsl_w(v508, splat64(v451 as u64), v503);
																v510 = orr_r(v504, v508);
																v511 = bic_r(v505, v510);
																v514 = bsl_w(v511, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v502), v509);
																v474 = v514;
																break 'b115;
															} else {
																v474 = v491;
																break 'b115;
															}
														} else {
															v474 = v468;
															break 'b115;
														}
													} else {
														v474 = splat64(v451 as u64);
														break 'b115;
													}
												}
												v478 = ne64(and_r(v474, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v479 = bic_r(v445, v478);
												v480 = lo::<8, 16>(v474);
												v483 = bsl_r(v445, bsl_r(v479, v480, orr_r(splat(2147483648u32 as u32), v480)), v442);
												v456 = v483;
												break 'b110;
											} else {
												v456 = v442;
												break 'b110;
											}
										}
										v457 = bsl_r(v413, v456, v389);
										v458 = bic_r(v413, v381);
										v459 = any(&v458);
										if v459 {
											v517 = v388.wrapping_add(1u32);
											(v387, v388, v389) = (v458, v517, v457);
											continue 'l74;
										} else {
											v392 = v457;
											break 'b84;
										}
									} else {
										v392 = v389;
										break 'b84;
									}
								} else {
									v392 = v389;
									break 'b84;
								}
							}
							'b92: {
								v394 = cne_r(and_r(v392, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v397 = and_r(v394, clt_r(v392, splat(4294967294u32 as u32)));
								v398 = and_r(v382, v397);
								v399 = any(&v398);
								if v399 {
									'b97: {
										v521 = and_r(v392, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v523 = ceq_r(v521, splat(0u32 as u32));
										v524 = and_r(v398, v523);
										v525 = (4294967295u32 as u64);
										v526 = bic_r(v398, v524);
										v527 = any(&v526);
										if v527 {
											v536 = sub_r(v521, splat(1u32 as u32));
											v537 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v526[0], v526[1], v526[2], v526[3], v526[4], v526[5], v526[6], v526[7], 0u32, v536[0], v536[1], v536[2], v536[3], v536[4], v536[5], v536[6], v536[7]);
											v540 = eq64(and_r(v537, splat64(1u64 as u64)), splat64(0u64 as u64));
											v541 = and_r(v526, v540);
											v543 = bsl_w(v541, cat_w(v536, R([vdupq_n_u32(0); 8])), splat64(v525 as u64));
											v544 = orr_r(v524, v541);
											v545 = bic_r(v526, v544);
											v546 = any(&v545);
											if v546 {
												v550 = lo::<8, 16>(shr64(v537, (2u64 as u32) % 64));
												v553 = cge_r(sub_r(v550, splat(1u32 as u32)), v521);
												v554 = and_r(v545, v553);
												v555 = bsl_w(v554, splat64(v525 as u64), v543);
												v556 = orr_r(v544, v554);
												v557 = bic_r(v545, v556);
												v558 = any(&v557);
												if v558 {
													v561 = sub_r(v521, v550);
													v564 = ne64(and_r(v537, splat64(2u64 as u64)), splat64(0u64 as u64));
													v565 = and_r(v557, v564);
													v566 = cat_w(v561, R([vdupq_n_u32(0); 8]));
													v567 = bsl_w(v565, v566, v555);
													v568 = orr_r(v556, v565);
													v569 = bic_r(v557, v568);
													v571 = ceq_r(v561, splat(0u32 as u32));
													v572 = and_r(v569, v571);
													v573 = bsl_w(v572, splat64(v525 as u64), v567);
													v574 = orr_r(v568, v572);
													v575 = bic_r(v569, v574);
													v578 = bsl_w(v575, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v566), v573);
													(v581, v582) = (v398, v578);
													break 'b97;
												} else {
													(v581, v582) = (v398, v555);
													break 'b97;
												}
											} else {
												(v581, v582) = (v398, v543);
												break 'b97;
											}
										} else {
											(v581, v582) = (v398, splat64(v525 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v583 = any(&v581);
											if v583 {
												v588 = 1u64.wrapping_shl(32u64 as u32);
												v591 = ne64(and_r(v582, splat64(v588 as u64)), splat64(0u64 as u64));
												v592 = and_r(v581, v591);
												v593 = any(&v592);
												if v593 {
													'b120: {
														v596 = lo::<8, 16>(v582);
														v598 = ceq_r(v596, splat(0u32 as u32));
														v599 = and_r(v592, v598);
														v600 = bic_r(v592, v599);
														v601 = any(&v600);
														if v601 {
															v604 = sub_r(v596, splat(1u32 as u32));
															v605 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v600[0], v600[1], v600[2], v600[3], v600[4], v600[5], v600[6], v600[7], 0u32, v604[0], v604[1], v604[2], v604[3], v604[4], v604[5], v604[6], v604[7]);
															v608 = eq64(and_r(v605, splat64(1u64 as u64)), splat64(0u64 as u64));
															v609 = and_r(v600, v608);
															v611 = bsl_w(v609, cat_w(v604, R([vdupq_n_u32(0); 8])), splat64(v525 as u64));
															v612 = orr_r(v599, v609);
															v613 = bic_r(v600, v612);
															v614 = any(&v613);
															if v614 {
																v621 = lo::<8, 16>(shr64(v605, (2u64 as u32) % 64));
																v624 = cge_r(sub_r(v621, splat(1u32 as u32)), v596);
																v625 = and_r(v613, v624);
																v626 = bsl_w(v625, splat64(v525 as u64), v611);
																v627 = orr_r(v612, v625);
																v628 = bic_r(v613, v627);
																v629 = any(&v628);
																if v629 {
																	v632 = sub_r(v596, v621);
																	v635 = ne64(and_r(v605, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v636 = and_r(v628, v635);
																	v637 = cat_w(v632, R([vdupq_n_u32(0); 8]));
																	v638 = bsl_w(v636, v637, v626);
																	v639 = orr_r(v627, v636);
																	v640 = bic_r(v628, v639);
																	v642 = ceq_r(v632, splat(0u32 as u32));
																	v643 = and_r(v640, v642);
																	v644 = bsl_w(v643, splat64(v525 as u64), v638);
																	v645 = orr_r(v639, v643);
																	v646 = bic_r(v640, v645);
																	v648 = bsl_w(v646, orr_r(splat64(v588 as u64), v637), v644);
																	v617 = v648;
																	break 'b120;
																} else {
																	v617 = v626;
																	break 'b120;
																}
															} else {
																v617 = v611;
																break 'b120;
															}
														} else {
															v617 = splat64(v525 as u64);
															break 'b120;
														}
													}
													v618 = bsl_w(v592, v617, v582);
													(v581, v582) = (v592, v618);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v586 = bsl_r(v398, (lo::<8, 16>(v582)), v392);
										v530 = v586;
										break 'b92;
									}
								} else {
									v530 = v392;
									break 'b92;
								}
							}
							{ let mut b = bits(&v382); if b != 0 { let _ix = words8(v66); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8(v530);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `parent_back`'s chunk of every lane.
unsafe fn b0_parent_back_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v10: R<8>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v22: R<8>;
	let mut v29: bool;
	let mut v35: u32;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v71: u32;
	let mut v72: u64;
	let mut v75: u32;
	let mut v77: R<8>;
	let mut v78: R<8>;
	let mut v56: u32;
	let mut v61: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v84: R<8>;
	let mut v87: R<8>;
	let mut v89: R<8>;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: bool;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: bool;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: bool;
	let mut v127: R<8>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v108: R<8>;
	let mut v131: u32;
	let mut v122: R<8>;
	let mut v139: R<8>;
	let mut v140: bool;
	let mut v141: R<8>;
	let mut v142: bool;
	let mut v144: u32;
	let mut v135: bool;
	let mut v153: R<8>;
	let mut v156: R<8>;
	let mut v159: R<8>;
	let mut v160: bool;
	let mut v163: R<8>;
	let mut v164: bool;
	let mut v168: R<16>;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: u64;
	let mut v173: R<8>;
	let mut v174: bool;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: u64;
	let mut v296: R<8>;
	let mut v297: bool;
	let mut v300: R<8>;
	let mut v177: R<8>;
	let mut v178: R<16>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v184: R<16>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: bool;
	let mut v222: R<8>;
	let mut v223: R<16>;
	let mut v305: R<8>;
	let mut v306: R<16>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v312: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: bool;
	let mut v318: R<16>;
	let mut v302: R<8>;
	let mut v303: bool;
	let mut v191: R<8>;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: R<16>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: bool;
	let mut v224: bool;
	let mut v334: R<8>;
	let mut v337: R<8>;
	let mut v338: R<8>;
	let mut v339: R<16>;
	let mut v340: R<8>;
	let mut v341: R<8>;
	let mut v342: bool;
	let mut v322: R<8>;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v327: R<8>;
	let mut v331: R<8>;
	let mut v365: R<8>;
	let mut v368: R<16>;
	let mut v372: R<8>;
	let mut v202: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v208: R<16>;
	let mut v209: R<8>;
	let mut v210: R<8>;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v214: R<16>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v219: R<16>;
	let mut v229: u64;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v234: bool;
	let mut v345: R<8>;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v350: R<16>;
	let mut v351: R<16>;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v355: R<8>;
	let mut v356: R<8>;
	let mut v357: R<16>;
	let mut v358: R<8>;
	let mut v359: R<8>;
	let mut v362: R<16>;
	let mut v376: R<8>;
	let mut v377: R<8>;
	let mut v378: bool;
	let mut v237: R<8>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: bool;
	let mut v227: R<8>;
	let mut v382: R<8>;
	let mut v383: u32;
	let mut v384: R<8>;
	let mut v245: R<8>;
	let mut v246: R<16>;
	let mut v249: R<8>;
	let mut v250: R<8>;
	let mut v252: R<16>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: bool;
	let mut v258: R<16>;
	let mut v385: bool;
	let mut v262: R<8>;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: R<16>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: bool;
	let mut v259: R<16>;
	let mut v396: bool;
	let mut v387: R<8>;
	let mut v273: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: R<16>;
	let mut v279: R<16>;
	let mut v280: R<8>;
	let mut v281: R<8>;
	let mut v283: R<8>;
	let mut v284: R<8>;
	let mut v285: R<16>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v289: R<16>;
	let mut v400: R<8>;
	let mut v403: R<8>;
	let mut v406: R<8>;
	let mut v389: R<8>;
	let mut v392: R<8>;
	let mut v393: R<8>;
	let mut v394: bool;
	let mut v407: R<8>;
	let mut v408: R<8>;
	let mut v409: bool;
	let mut v516: R<8>;
	let mut v518: R<8>;
	let mut v519: R<8>;
	let mut v520: u64;
	let mut v521: R<8>;
	let mut v522: bool;
	let mut v525: R<8>;
	let mut v412: R<8>;
	let mut v413: R<8>;
	let mut v417: R<8>;
	let mut v418: R<8>;
	let mut v425: R<8>;
	let mut v426: R<8>;
	let mut v427: bool;
	let mut v531: R<8>;
	let mut v532: R<16>;
	let mut v535: R<8>;
	let mut v536: R<8>;
	let mut v538: R<16>;
	let mut v539: R<8>;
	let mut v540: R<8>;
	let mut v541: bool;
	let mut v576: R<8>;
	let mut v577: R<16>;
	let mut v529: R<8>;
	let mut v433: R<8>;
	let mut v434: R<8>;
	let mut v437: R<8>;
	let mut v545: R<8>;
	let mut v548: R<8>;
	let mut v549: R<8>;
	let mut v550: R<16>;
	let mut v551: R<8>;
	let mut v552: R<8>;
	let mut v553: bool;
	let mut v578: bool;
	let mut v439: R<8>;
	let mut v440: R<8>;
	let mut v441: bool;
	let mut v556: R<8>;
	let mut v559: R<8>;
	let mut v560: R<8>;
	let mut v561: R<16>;
	let mut v562: R<16>;
	let mut v563: R<8>;
	let mut v564: R<8>;
	let mut v566: R<8>;
	let mut v567: R<8>;
	let mut v568: R<16>;
	let mut v569: R<8>;
	let mut v570: R<8>;
	let mut v573: R<16>;
	let mut v583: u64;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v588: bool;
	let mut v444: R<8>;
	let mut v445: R<8>;
	let mut v446: u64;
	let mut v447: R<8>;
	let mut v448: bool;
	let mut v451: R<8>;
	let mut v591: R<8>;
	let mut v593: R<8>;
	let mut v594: R<8>;
	let mut v595: R<8>;
	let mut v596: bool;
	let mut v581: R<8>;
	let mut v456: R<8>;
	let mut v457: R<16>;
	let mut v460: R<8>;
	let mut v461: R<8>;
	let mut v463: R<16>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v466: bool;
	let mut v469: R<16>;
	let mut v452: R<8>;
	let mut v453: R<8>;
	let mut v454: bool;
	let mut v599: R<8>;
	let mut v600: R<16>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v606: R<16>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v609: bool;
	let mut v612: R<16>;
	let mut v481: R<8>;
	let mut v484: R<8>;
	let mut v485: R<8>;
	let mut v486: R<16>;
	let mut v487: R<8>;
	let mut v488: R<8>;
	let mut v489: bool;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v475: R<8>;
	let mut v478: R<8>;
	let mut v512: u32;
	let mut v616: R<8>;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v621: R<16>;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v624: bool;
	let mut v613: R<16>;
	let mut v492: R<8>;
	let mut v495: R<8>;
	let mut v496: R<8>;
	let mut v497: R<16>;
	let mut v498: R<16>;
	let mut v499: R<8>;
	let mut v500: R<8>;
	let mut v502: R<8>;
	let mut v503: R<8>;
	let mut v504: R<16>;
	let mut v505: R<8>;
	let mut v506: R<8>;
	let mut v509: R<16>;
	let mut v627: R<8>;
	let mut v630: R<8>;
	let mut v631: R<8>;
	let mut v632: R<16>;
	let mut v633: R<16>;
	let mut v634: R<8>;
	let mut v635: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<16>;
	let mut v640: R<8>;
	let mut v641: R<8>;
	let mut v643: R<16>;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 8]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as u64);
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v22 = R([vdupq_n_u32(0); 8]);
		v29 = false;
		v35 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v17 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v17.wrapping_add((((v18 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v17.wrapping_add((((v18.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v17.wrapping_add((((v18.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v66 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v67 = iota(cx.lid0);
	v68 = and_r(v67, splat(31u32 as u32));
	v71 = v35.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32);
	v72 = v15.wrapping_add(128u64);
	v75 = v71.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	(v77, v78) = (v10, v22);
	'l8: loop {
		'b13: {
			v79 = v72.wrapping_add(0u64);
			v80 = (if any(&v77) { AtomicU32::from_ptr((v79 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			if ((v80 < v75)) {
				v84 = { let b = bits(&v77); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v79 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
				v87 = v84;
				break 'b13;
			} else {
				v87 = splat(v75 as u32);
				break 'b13;
			}
		}
		'b17: {
			v89 = cge_r(v87, splat(v75 as u32));
			v90 = and_r(v77, v89);
			v91 = orr_r(v78, v90);
			v92 = bic_r(v77, v91);
			v93 = any(&v92);
			if v93 {
				v95 = mul_r(v87, splat(256u32 as u32));
				v96 = add_r(v95, splat(256u32 as u32));
				v98 = clt_r(v96, splat(v71 as u32));
				v99 = bic_r(v92, v98);
				v100 = bsl_r(v99, splat(v71 as u32), v96);
				(v103, v104) = (v92, v95);
				'l16: loop {
					'b24: {
						v105 = any(&v103);
						if v105 {
							v111 = clt_r(v104, v100);
							v112 = and_r(v103, v111);
							v113 = any(&v112);
							if v113 {
								{ let i = words8(v104); stj_u32(v112, splat(0u32 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v113 {
									v122 = add_r(v104, splat(1u32 as u32));
									(v103, v104) = (v112, v122);
									continue 'l16;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					{ let b = bits(&v92); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v72.wrapping_add(128u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
					break 'b17;
				}
			} else {
				break 'b17;
			}
		}
		if v93 {
			(v77, v78) = (v92, v91);
			continue 'l8;
		} else {
			(v127, v128, v129) = (v22, 0u32, v29);
			'l25: loop {
				'b30: {
					v131 = (if true { AtomicU32::from_ptr((v72.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v131 >= v75)) {
						(v139, v140) = (v10, true);
						break 'b30;
					} else {
						(v139, v140) = (v127, v129);
						break 'b30;
					}
				}
				'b35: {
					v141 = bic_r(v10, v139);
					v142 = any(&v141);
					if v142 {
						v144 = v128.wrapping_add(1u32);
						if v142 {
							if ((v144 < 65536u32)) {
								(v127, v128, v129) = (v139, v144, v140);
								continue 'l25;
							} else {
								break 'b35;
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				'b40: {
					v135 = (!(if any(&v141) { false } else { v140 }));
					if v135 {
						{ let b = bits(&v10); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v156 = sub_r(v66, v67);
				if v135 {
					v159 = clt_r(v66, splat(v35 as u32));
					v160 = any(&v159);
					if v160 {
						'b54: {
							v168 = add64(splat64(v13 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v170 = ceq_r(v66, splat(0u32 as u32));
							v171 = and_r(v159, v170);
							v172 = (4294967295u32 as u64);
							v173 = bic_r(v159, v171);
							v174 = any(&v173);
							if v174 {
								v177 = sub_r(v66, splat(1u32 as u32));
								v178 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v173[0], v173[1], v173[2], v173[3], v173[4], v173[5], v173[6], v173[7], 0u32, v177[0], v177[1], v177[2], v177[3], v177[4], v177[5], v177[6], v177[7]);
								v181 = eq64(and_r(v178, splat64(1u64 as u64)), splat64(0u64 as u64));
								v182 = and_r(v173, v181);
								v184 = bsl_w(v182, cat_w(v177, R([vdupq_n_u32(0); 8])), splat64(v172 as u64));
								v185 = orr_r(v171, v182);
								v186 = bic_r(v173, v185);
								v187 = any(&v186);
								if v187 {
									v191 = lo::<8, 16>(shr64(v178, (2u64 as u32) % 64));
									v194 = cge_r(sub_r(v191, splat(1u32 as u32)), v66);
									v195 = and_r(v186, v194);
									v196 = bsl_w(v195, splat64(v172 as u64), v184);
									v197 = orr_r(v185, v195);
									v198 = bic_r(v186, v197);
									v199 = any(&v198);
									if v199 {
										v202 = sub_r(v66, v191);
										v205 = ne64(and_r(v178, splat64(2u64 as u64)), splat64(0u64 as u64));
										v206 = and_r(v198, v205);
										v207 = cat_w(v202, R([vdupq_n_u32(0); 8]));
										v208 = bsl_w(v206, v207, v196);
										v209 = orr_r(v197, v206);
										v210 = bic_r(v198, v209);
										v212 = ceq_r(v202, splat(0u32 as u32));
										v213 = and_r(v210, v212);
										v214 = bsl_w(v213, splat64(v172 as u64), v208);
										v215 = orr_r(v209, v213);
										v216 = bic_r(v210, v215);
										v219 = bsl_w(v216, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v207), v214);
										(v222, v223) = (v159, v219);
										break 'b54;
									} else {
										(v222, v223) = (v159, v196);
										break 'b54;
									}
								} else {
									(v222, v223) = (v159, v184);
									break 'b54;
								}
							} else {
								(v222, v223) = (v159, splat64(v172 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v224 = any(&v222);
								if v224 {
									v229 = 1u64.wrapping_shl(32u64 as u32);
									v232 = ne64(and_r(v223, splat64(v229 as u64)), splat64(0u64 as u64));
									v233 = and_r(v222, v232);
									v234 = any(&v233);
									if v234 {
										'b77: {
											v237 = lo::<8, 16>(v223);
											v239 = ceq_r(v237, splat(0u32 as u32));
											v240 = and_r(v233, v239);
											v241 = bic_r(v233, v240);
											v242 = any(&v241);
											if v242 {
												v245 = sub_r(v237, splat(1u32 as u32));
												v246 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v241[0], v241[1], v241[2], v241[3], v241[4], v241[5], v241[6], v241[7], 0u32, v245[0], v245[1], v245[2], v245[3], v245[4], v245[5], v245[6], v245[7]);
												v249 = eq64(and_r(v246, splat64(1u64 as u64)), splat64(0u64 as u64));
												v250 = and_r(v241, v249);
												v252 = bsl_w(v250, cat_w(v245, R([vdupq_n_u32(0); 8])), splat64(v172 as u64));
												v253 = orr_r(v240, v250);
												v254 = bic_r(v241, v253);
												v255 = any(&v254);
												if v255 {
													v262 = lo::<8, 16>(shr64(v246, (2u64 as u32) % 64));
													v265 = cge_r(sub_r(v262, splat(1u32 as u32)), v237);
													v266 = and_r(v254, v265);
													v267 = bsl_w(v266, splat64(v172 as u64), v252);
													v268 = orr_r(v253, v266);
													v269 = bic_r(v254, v268);
													v270 = any(&v269);
													if v270 {
														v273 = sub_r(v237, v262);
														v276 = ne64(and_r(v246, splat64(2u64 as u64)), splat64(0u64 as u64));
														v277 = and_r(v269, v276);
														v278 = cat_w(v273, R([vdupq_n_u32(0); 8]));
														v279 = bsl_w(v277, v278, v267);
														v280 = orr_r(v268, v277);
														v281 = bic_r(v269, v280);
														v283 = ceq_r(v273, splat(0u32 as u32));
														v284 = and_r(v281, v283);
														v285 = bsl_w(v284, splat64(v172 as u64), v279);
														v286 = orr_r(v280, v284);
														v287 = bic_r(v281, v286);
														v289 = bsl_w(v287, orr_r(splat64(v229 as u64), v278), v285);
														v258 = v289;
														break 'b77;
													} else {
														v258 = v267;
														break 'b77;
													}
												} else {
													v258 = v252;
													break 'b77;
												}
											} else {
												v258 = splat64(v172 as u64);
												break 'b77;
											}
										}
										v259 = bsl_w(v233, v258, v223);
										(v222, v223) = (v233, v259);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let mut b = bits(&v159); if b != 0 { let _ix = words8(v66); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8((lo::<8, 16>(v223)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v163 = clt_r(v66, splat(v35 as u32));
						v164 = any(&v163);
						if v164 {
							'b57: {
								v293 = ceq_r(v66, splat(0u32 as u32));
								v294 = and_r(v163, v293);
								v295 = (4294967295u32 as u64);
								v296 = bic_r(v163, v294);
								v297 = any(&v296);
								if v297 {
									v305 = sub_r(v66, splat(1u32 as u32));
									v306 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v296[0], v296[1], v296[2], v296[3], v296[4], v296[5], v296[6], v296[7], 0u32, v305[0], v305[1], v305[2], v305[3], v305[4], v305[5], v305[6], v305[7]);
									v309 = eq64(and_r(v306, splat64(1u64 as u64)), splat64(0u64 as u64));
									v310 = and_r(v296, v309);
									v312 = bsl_w(v310, cat_w(v305, R([vdupq_n_u32(0); 8])), splat64(v295 as u64));
									v313 = orr_r(v294, v310);
									v314 = bic_r(v296, v313);
									v315 = any(&v314);
									if v315 {
										v334 = lo::<8, 16>(shr64(v306, (2u64 as u32) % 64));
										v337 = cge_r(sub_r(v334, splat(1u32 as u32)), v66);
										v338 = and_r(v314, v337);
										v339 = bsl_w(v338, splat64(v295 as u64), v312);
										v340 = orr_r(v313, v338);
										v341 = bic_r(v314, v340);
										v342 = any(&v341);
										if v342 {
											v345 = sub_r(v66, v334);
											v348 = ne64(and_r(v306, splat64(2u64 as u64)), splat64(0u64 as u64));
											v349 = and_r(v341, v348);
											v350 = cat_w(v345, R([vdupq_n_u32(0); 8]));
											v351 = bsl_w(v349, v350, v339);
											v352 = orr_r(v340, v349);
											v353 = bic_r(v341, v352);
											v355 = ceq_r(v345, splat(0u32 as u32));
											v356 = and_r(v353, v355);
											v357 = bsl_w(v356, splat64(v295 as u64), v351);
											v358 = orr_r(v352, v356);
											v359 = bic_r(v353, v358);
											v362 = bsl_w(v359, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v350), v357);
											v318 = v362;
											break 'b57;
										} else {
											v318 = v339;
											break 'b57;
										}
									} else {
										v318 = v312;
										break 'b57;
									}
								} else {
									v318 = splat64(v295 as u64);
									break 'b57;
								}
							}
							v322 = ne64(and_r(v318, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v323 = bic_r(v163, v322);
							v324 = lo::<8, 16>(v318);
							v327 = bsl_r(v163, bsl_r(v323, v324, orr_r(splat(2147483648u32 as u32), v324)), splat(4294967295u32 as u32));
							{ let mut b = bits(&v163); if b != 0 { let _ix = words8(v66); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8(v327);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							v300 = v327;
							break 'b51;
						} else {
							v300 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v302 = ceq_r(v68, splat(31u32 as u32));
						v303 = any(&v302);
						if v303 {
							v365 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v66.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
							v368 = add64(splat64(v14 as u64), mul64(cat_w(v365, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let mut b = bits(&v302); if b != 0 { let _ix = words8(v365); let _ab: u64 = 0u64.wrapping_add((v14 as u64)); let xs = words8(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v66.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(31u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v376 = cge_r(v66, splat(v35 as u32));
					v377 = bic_r(v10, v376);
					v378 = any(&v377);
					if v378 {
						(v382, v383, v384) = (v377, 0u32, v300);
						'l74: loop {
							'b84: {
								v385 = any(&v382);
								if v385 {
									'b85: {
										v396 = (v383 < 7u32);
										if v396 {
											v400 = cne_r(and_r(v384, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v403 = bsl_r(v382, and_r(v400, clt_r(v384, splat(4294967294u32 as u32))), splat(if v396 { u32::MAX } else { 0 }));
											v406 = v403;
											break 'b85;
										} else {
											v406 = splat(if v396 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v407 = v406;
									v408 = and_r(v382, v407);
									v409 = any(&v408);
									if v409 {
										'b98: {
											v412 = and_r(v384, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v413 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v412.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v417 = { let mut b = bits(&v408); let mut o = [0; 32]; if b != 0 { let _ix = words8(v413); let _ab: u64 = 0u64.wrapping_add((v14 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v418 = cge_r(v412, v156);
											v425 = orr_r(v418, cne_r(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v417.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v412.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)));
											v426 = and_r(v408, v425);
											v427 = any(&v426);
											if v427 {
												v433 = { let mut b = bits(&v426); let mut o = [0; 32]; if b != 0 { let _ix = words8(v412); let _ab: u64 = 0u64.wrapping_add((v13 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v434 = bsl_r(v426, v433, splat(4294967294u32 as u32));
												v437 = v434;
												break 'b98;
											} else {
												v437 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v439 = ceq_r(v437, splat(4294967294u32 as u32));
											v440 = and_r(v408, v439);
											v441 = any(&v440);
											if v441 {
												'b115: {
													v444 = ceq_r(v412, splat(0u32 as u32));
													v445 = and_r(v440, v444);
													v446 = (4294967295u32 as u64);
													v447 = bic_r(v440, v445);
													v448 = any(&v447);
													if v448 {
														v456 = sub_r(v412, splat(1u32 as u32));
														v457 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v447[0], v447[1], v447[2], v447[3], v447[4], v447[5], v447[6], v447[7], 0u32, v456[0], v456[1], v456[2], v456[3], v456[4], v456[5], v456[6], v456[7]);
														v460 = eq64(and_r(v457, splat64(1u64 as u64)), splat64(0u64 as u64));
														v461 = and_r(v447, v460);
														v463 = bsl_w(v461, cat_w(v456, R([vdupq_n_u32(0); 8])), splat64(v446 as u64));
														v464 = orr_r(v445, v461);
														v465 = bic_r(v447, v464);
														v466 = any(&v465);
														if v466 {
															v481 = lo::<8, 16>(shr64(v457, (2u64 as u32) % 64));
															v484 = cge_r(sub_r(v481, splat(1u32 as u32)), v412);
															v485 = and_r(v465, v484);
															v486 = bsl_w(v485, splat64(v446 as u64), v463);
															v487 = orr_r(v464, v485);
															v488 = bic_r(v465, v487);
															v489 = any(&v488);
															if v489 {
																v492 = sub_r(v412, v481);
																v495 = ne64(and_r(v457, splat64(2u64 as u64)), splat64(0u64 as u64));
																v496 = and_r(v488, v495);
																v497 = cat_w(v492, R([vdupq_n_u32(0); 8]));
																v498 = bsl_w(v496, v497, v486);
																v499 = orr_r(v487, v496);
																v500 = bic_r(v488, v499);
																v502 = ceq_r(v492, splat(0u32 as u32));
																v503 = and_r(v500, v502);
																v504 = bsl_w(v503, splat64(v446 as u64), v498);
																v505 = orr_r(v499, v503);
																v506 = bic_r(v500, v505);
																v509 = bsl_w(v506, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v497), v504);
																v469 = v509;
																break 'b115;
															} else {
																v469 = v486;
																break 'b115;
															}
														} else {
															v469 = v463;
															break 'b115;
														}
													} else {
														v469 = splat64(v446 as u64);
														break 'b115;
													}
												}
												v473 = ne64(and_r(v469, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v474 = bic_r(v440, v473);
												v475 = lo::<8, 16>(v469);
												v478 = bsl_r(v440, bsl_r(v474, v475, orr_r(splat(2147483648u32 as u32), v475)), v437);
												v451 = v478;
												break 'b110;
											} else {
												v451 = v437;
												break 'b110;
											}
										}
										v452 = bsl_r(v408, v451, v384);
										v453 = bic_r(v408, v376);
										v454 = any(&v453);
										if v454 {
											v512 = v383.wrapping_add(1u32);
											(v382, v383, v384) = (v453, v512, v452);
											continue 'l74;
										} else {
											v387 = v452;
											break 'b84;
										}
									} else {
										v387 = v384;
										break 'b84;
									}
								} else {
									v387 = v384;
									break 'b84;
								}
							}
							'b92: {
								v389 = cne_r(and_r(v387, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v392 = and_r(v389, clt_r(v387, splat(4294967294u32 as u32)));
								v393 = and_r(v377, v392);
								v394 = any(&v393);
								if v394 {
									'b97: {
										v516 = and_r(v387, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v518 = ceq_r(v516, splat(0u32 as u32));
										v519 = and_r(v393, v518);
										v520 = (4294967295u32 as u64);
										v521 = bic_r(v393, v519);
										v522 = any(&v521);
										if v522 {
											v531 = sub_r(v516, splat(1u32 as u32));
											v532 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v521[0], v521[1], v521[2], v521[3], v521[4], v521[5], v521[6], v521[7], 0u32, v531[0], v531[1], v531[2], v531[3], v531[4], v531[5], v531[6], v531[7]);
											v535 = eq64(and_r(v532, splat64(1u64 as u64)), splat64(0u64 as u64));
											v536 = and_r(v521, v535);
											v538 = bsl_w(v536, cat_w(v531, R([vdupq_n_u32(0); 8])), splat64(v520 as u64));
											v539 = orr_r(v519, v536);
											v540 = bic_r(v521, v539);
											v541 = any(&v540);
											if v541 {
												v545 = lo::<8, 16>(shr64(v532, (2u64 as u32) % 64));
												v548 = cge_r(sub_r(v545, splat(1u32 as u32)), v516);
												v549 = and_r(v540, v548);
												v550 = bsl_w(v549, splat64(v520 as u64), v538);
												v551 = orr_r(v539, v549);
												v552 = bic_r(v540, v551);
												v553 = any(&v552);
												if v553 {
													v556 = sub_r(v516, v545);
													v559 = ne64(and_r(v532, splat64(2u64 as u64)), splat64(0u64 as u64));
													v560 = and_r(v552, v559);
													v561 = cat_w(v556, R([vdupq_n_u32(0); 8]));
													v562 = bsl_w(v560, v561, v550);
													v563 = orr_r(v551, v560);
													v564 = bic_r(v552, v563);
													v566 = ceq_r(v556, splat(0u32 as u32));
													v567 = and_r(v564, v566);
													v568 = bsl_w(v567, splat64(v520 as u64), v562);
													v569 = orr_r(v563, v567);
													v570 = bic_r(v564, v569);
													v573 = bsl_w(v570, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v561), v568);
													(v576, v577) = (v393, v573);
													break 'b97;
												} else {
													(v576, v577) = (v393, v550);
													break 'b97;
												}
											} else {
												(v576, v577) = (v393, v538);
												break 'b97;
											}
										} else {
											(v576, v577) = (v393, splat64(v520 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v578 = any(&v576);
											if v578 {
												v583 = 1u64.wrapping_shl(32u64 as u32);
												v586 = ne64(and_r(v577, splat64(v583 as u64)), splat64(0u64 as u64));
												v587 = and_r(v576, v586);
												v588 = any(&v587);
												if v588 {
													'b120: {
														v591 = lo::<8, 16>(v577);
														v593 = ceq_r(v591, splat(0u32 as u32));
														v594 = and_r(v587, v593);
														v595 = bic_r(v587, v594);
														v596 = any(&v595);
														if v596 {
															v599 = sub_r(v591, splat(1u32 as u32));
															v600 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v595[0], v595[1], v595[2], v595[3], v595[4], v595[5], v595[6], v595[7], 0u32, v599[0], v599[1], v599[2], v599[3], v599[4], v599[5], v599[6], v599[7]);
															v603 = eq64(and_r(v600, splat64(1u64 as u64)), splat64(0u64 as u64));
															v604 = and_r(v595, v603);
															v606 = bsl_w(v604, cat_w(v599, R([vdupq_n_u32(0); 8])), splat64(v520 as u64));
															v607 = orr_r(v594, v604);
															v608 = bic_r(v595, v607);
															v609 = any(&v608);
															if v609 {
																v616 = lo::<8, 16>(shr64(v600, (2u64 as u32) % 64));
																v619 = cge_r(sub_r(v616, splat(1u32 as u32)), v591);
																v620 = and_r(v608, v619);
																v621 = bsl_w(v620, splat64(v520 as u64), v606);
																v622 = orr_r(v607, v620);
																v623 = bic_r(v608, v622);
																v624 = any(&v623);
																if v624 {
																	v627 = sub_r(v591, v616);
																	v630 = ne64(and_r(v600, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v631 = and_r(v623, v630);
																	v632 = cat_w(v627, R([vdupq_n_u32(0); 8]));
																	v633 = bsl_w(v631, v632, v621);
																	v634 = orr_r(v622, v631);
																	v635 = bic_r(v623, v634);
																	v637 = ceq_r(v627, splat(0u32 as u32));
																	v638 = and_r(v635, v637);
																	v639 = bsl_w(v638, splat64(v520 as u64), v633);
																	v640 = orr_r(v634, v638);
																	v641 = bic_r(v635, v640);
																	v643 = bsl_w(v641, orr_r(splat64(v583 as u64), v632), v639);
																	v612 = v643;
																	break 'b120;
																} else {
																	v612 = v621;
																	break 'b120;
																}
															} else {
																v612 = v606;
																break 'b120;
															}
														} else {
															v612 = splat64(v520 as u64);
															break 'b120;
														}
													}
													v613 = bsl_w(v587, v612, v577);
													(v576, v577) = (v587, v613);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v581 = bsl_r(v393, (lo::<8, 16>(v577)), v387);
										v525 = v581;
										break 'b92;
									}
								} else {
									v525 = v387;
									break 'b92;
								}
							}
							{ let mut b = bits(&v377); if b != 0 { let _ix = words8(v66); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8(v525);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_back_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 32768);
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_parent_back_f(cx);
		} else {
			b0_parent_back_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

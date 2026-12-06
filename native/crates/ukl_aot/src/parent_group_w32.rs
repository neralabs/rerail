//! `parent_group` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `parent_group`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_p0(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v14: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: u64;
	let mut v62: R<8>;
	let mut v63: bool;
	let mut v66: R<8>;
	let mut v78: R<8>;
	let mut v79: R<16>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v85: R<16>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: bool;
	let mut v91: R<16>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: bool;
	let mut v103: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: R<16>;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v111: bool;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v100: R<8>;
	let mut v114: R<8>;
	let mut v117: R<8>;
	let mut v118: R<8>;
	let mut v119: R<16>;
	let mut v120: R<16>;
	let mut v121: R<8>;
	let mut v122: R<8>;
	let mut v124: R<8>;
	let mut v125: R<8>;
	let mut v126: R<16>;
	let mut v127: R<8>;
	let mut v128: R<8>;
	let mut v131: R<16>;
	'b5: {
		v4 = k;
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (cx.tg as u64).wrapping_add(0);
		v19 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return 4294967295;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return 4294967295;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	'b14: {
		v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v51 = iota(cx.lid0);
		v52 = sub_r(v50, v51);
		v54 = clt_r(v50, splat(v19 as u32));
		v55 = and_r(v4, v54);
		v56 = any(&v55);
		if v56 {
			'b17: {
				v59 = ceq_r(v50, splat(0u32 as u32));
				v60 = and_r(v55, v59);
				v61 = (4294967295u32 as u64);
				v62 = bic_r(v55, v60);
				v63 = any(&v62);
				if v63 {
					v78 = sub_r(v50, splat(1u32 as u32));
					v79 = b1_clif_f16_get(cx, fp.wrapping_add(9728), v62[0], v62[1], v62[2], v62[3], v62[4], v62[5], v62[6], v62[7], 0u32, v78[0], v78[1], v78[2], v78[3], v78[4], v78[5], v78[6], v78[7]);
					v82 = eq64(and_r(v79, splat64(1u64 as u64)), splat64(0u64 as u64));
					v83 = and_r(v62, v82);
					v85 = bsl_w(v83, cat_w(v78, R([vdupq_n_u32(0); 8])), splat64(v61 as u64));
					v86 = orr_r(v60, v83);
					v87 = bic_r(v62, v86);
					v88 = any(&v87);
					if v88 {
						v103 = lo::<8, 16>(shr64(v79, (2u64 as u32) % 64));
						v106 = cge_r(sub_r(v103, splat(1u32 as u32)), v50);
						v107 = and_r(v87, v106);
						v108 = bsl_w(v107, splat64(v61 as u64), v85);
						v109 = orr_r(v86, v107);
						v110 = bic_r(v87, v109);
						v111 = any(&v110);
						if v111 {
							v114 = sub_r(v50, v103);
							v117 = ne64(and_r(v79, splat64(2u64 as u64)), splat64(0u64 as u64));
							v118 = and_r(v110, v117);
							v119 = cat_w(v114, R([vdupq_n_u32(0); 8]));
							v120 = bsl_w(v118, v119, v108);
							v121 = orr_r(v109, v118);
							v122 = bic_r(v110, v121);
							v124 = ceq_r(v114, splat(0u32 as u32));
							v125 = and_r(v122, v124);
							v126 = bsl_w(v125, splat64(v61 as u64), v120);
							v127 = orr_r(v121, v125);
							v128 = bic_r(v122, v127);
							v131 = bsl_w(v128, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v119), v126);
							v91 = v131;
							break 'b17;
						} else {
							v91 = v108;
							break 'b17;
						}
					} else {
						v91 = v85;
						break 'b17;
					}
				} else {
					v91 = splat64(v61 as u64);
					break 'b17;
				}
			}
			v95 = ne64(and_r(v91, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
			v96 = bic_r(v55, v95);
			v97 = lo::<8, 16>(v91);
			v100 = bsl_r(v55, bsl_r(v96, v97, orr_r(splat(2147483648u32 as u32), v97)), splat(4294967295u32 as u32));
			v66 = v100;
			break 'b14;
		} else {
			v66 = splat(4294967295u32 as u32);
			break 'b14;
		}
	}
	stj_u32(v4, v66, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((cx.lid0 as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
	(st.add(16) as *mut R<8>).write_unaligned(v4);
	(st.add(144) as *mut u32).write_unaligned(v19);
	(st.add(160) as *mut R<8>).write_unaligned(v52);
	(st.add(288) as *mut R<8>).write_unaligned(v66);
	return 1;
}

/// `parent_group`'s region 1 (Split(71, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_p1(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v19: u32;
	let mut v52: R<8>;
	let mut v66: R<8>;
	let mut v50: R<8>;
	let mut v14: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: bool;
	let mut v136: R<8>;
	let mut v137: u32;
	let mut v138: R<8>;
	let mut v139: bool;
	let mut v150: bool;
	let mut v141: R<8>;
	let mut v154: R<8>;
	let mut v157: R<8>;
	let mut v142: R<8>;
	let mut v146: R<8>;
	let mut v147: R<8>;
	let mut v148: bool;
	let mut v160: R<8>;
	let mut v162: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: bool;
	let mut v183: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: u64;
	let mut v188: R<8>;
	let mut v189: bool;
	let mut v192: R<8>;
	let mut v169: R<8>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v176: bool;
	let mut v198: R<8>;
	let mut v199: R<16>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v205: R<16>;
	let mut v206: R<8>;
	let mut v207: R<8>;
	let mut v208: bool;
	let mut v243: R<8>;
	let mut v244: R<16>;
	let mut v179: u32;
	let mut v212: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<16>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: bool;
	let mut v245: bool;
	let mut v223: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<16>;
	let mut v229: R<16>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v233: R<8>;
	let mut v234: R<8>;
	let mut v235: R<16>;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v240: R<16>;
	let mut v250: u64;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: bool;
	let mut v258: R<8>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: bool;
	let mut v248: R<8>;
	let mut v266: R<8>;
	let mut v267: R<16>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v273: R<16>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v276: bool;
	let mut v279: R<16>;
	let mut v283: R<8>;
	let mut v286: R<8>;
	let mut v287: R<8>;
	let mut v288: R<16>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v291: bool;
	let mut v280: R<16>;
	let mut v294: R<8>;
	let mut v297: R<8>;
	let mut v298: R<8>;
	let mut v299: R<16>;
	let mut v300: R<16>;
	let mut v301: R<8>;
	let mut v302: R<8>;
	let mut v304: R<8>;
	let mut v305: R<8>;
	let mut v306: R<16>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v310: R<16>;
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (cx.tg as u64).wrapping_add(0);
	v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
	v4 = (st.add(16) as *const R<8>).read_unaligned();
	v19 = (st.add(144) as *const u32).read_unaligned();
	v52 = (st.add(160) as *const R<8>).read_unaligned();
	v66 = (st.add(288) as *const R<8>).read_unaligned();
	v73 = cge_r(v50, splat(v19 as u32));
	v74 = and_r(v4, v73);
	v75 = bic_r(v4, v74);
	v76 = any(&v75);
	if v76 {
		(v136, v137, v138) = (v75, 0u32, v66);
		'l3: loop {
			'b8: {
				v139 = any(&v136);
				if v139 {
					'b9: {
						v150 = (v137 < 7u32);
						if v150 {
							v154 = bsl_r(v136, cne_r(v138, splat(4294967295u32 as u32)), splat(if v150 { u32::MAX } else { 0 }));
							v157 = v154;
							break 'b9;
						} else {
							v157 = splat(if v150 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v160 = and_r(v157, cne_r(and_r(v138, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v162 = and_r(v138, splat(2147483648u32.wrapping_sub(1u32) as u32));
					v165 = and_r(v160, cge_r(v162, v52));
					v166 = and_r(v136, v165);
					v167 = any(&v166);
					if v167 {
						v169 = sub_r(v162, v52);
						v173 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v166, v169), 4);
						v174 = bsl_r(v166, v173, v138);
						v175 = bic_r(v166, v74);
						v176 = any(&v175);
						if v176 {
							v179 = v137.wrapping_add(1u32);
							(v136, v137, v138) = (v175, v179, v174);
							continue 'l3;
						} else {
							v141 = v174;
							break 'b8;
						}
					} else {
						v141 = v138;
						break 'b8;
					}
				} else {
					v141 = v138;
					break 'b8;
				}
			}
			'b16: {
				v142 = cne_r(v141, splat(4294967295u32 as u32));
				v146 = and_r(v142, cne_r(and_r(v141, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v147 = and_r(v75, v146);
				v148 = any(&v147);
				if v148 {
					'b21: {
						v183 = and_r(v141, splat(2147483648u32.wrapping_sub(1u32) as u32));
						v185 = ceq_r(v183, splat(0u32 as u32));
						v186 = and_r(v147, v185);
						v187 = (4294967295u32 as u64);
						v188 = bic_r(v147, v186);
						v189 = any(&v188);
						if v189 {
							v198 = sub_r(v183, splat(1u32 as u32));
							v199 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v188[0], v188[1], v188[2], v188[3], v188[4], v188[5], v188[6], v188[7], 0u32, v198[0], v198[1], v198[2], v198[3], v198[4], v198[5], v198[6], v198[7]);
							v202 = eq64(and_r(v199, splat64(1u64 as u64)), splat64(0u64 as u64));
							v203 = and_r(v188, v202);
							v205 = bsl_w(v203, cat_w(v198, R([vdupq_n_u32(0); 8])), splat64(v187 as u64));
							v206 = orr_r(v186, v203);
							v207 = bic_r(v188, v206);
							v208 = any(&v207);
							if v208 {
								v212 = lo::<8, 16>(shr64(v199, (2u64 as u32) % 64));
								v215 = cge_r(sub_r(v212, splat(1u32 as u32)), v183);
								v216 = and_r(v207, v215);
								v217 = bsl_w(v216, splat64(v187 as u64), v205);
								v218 = orr_r(v206, v216);
								v219 = bic_r(v207, v218);
								v220 = any(&v219);
								if v220 {
									v223 = sub_r(v183, v212);
									v226 = ne64(and_r(v199, splat64(2u64 as u64)), splat64(0u64 as u64));
									v227 = and_r(v219, v226);
									v228 = cat_w(v223, R([vdupq_n_u32(0); 8]));
									v229 = bsl_w(v227, v228, v217);
									v230 = orr_r(v218, v227);
									v231 = bic_r(v219, v230);
									v233 = ceq_r(v223, splat(0u32 as u32));
									v234 = and_r(v231, v233);
									v235 = bsl_w(v234, splat64(v187 as u64), v229);
									v236 = orr_r(v230, v234);
									v237 = bic_r(v231, v236);
									v240 = bsl_w(v237, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v228), v235);
									(v243, v244) = (v147, v240);
									break 'b21;
								} else {
									(v243, v244) = (v147, v217);
									break 'b21;
								}
							} else {
								(v243, v244) = (v147, v205);
								break 'b21;
							}
						} else {
							(v243, v244) = (v147, splat64(v187 as u64));
							break 'b21;
						}
					}
					'l21: loop {
						'b28: {
							v245 = any(&v243);
							if v245 {
								v250 = 1u64.wrapping_shl(32u64 as u32);
								v253 = ne64(and_r(v244, splat64(v250 as u64)), splat64(0u64 as u64));
								v254 = and_r(v243, v253);
								v255 = any(&v254);
								if v255 {
									'b33: {
										v258 = lo::<8, 16>(v244);
										v260 = ceq_r(v258, splat(0u32 as u32));
										v261 = and_r(v254, v260);
										v262 = bic_r(v254, v261);
										v263 = any(&v262);
										if v263 {
											v266 = sub_r(v258, splat(1u32 as u32));
											v267 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v262[0], v262[1], v262[2], v262[3], v262[4], v262[5], v262[6], v262[7], 0u32, v266[0], v266[1], v266[2], v266[3], v266[4], v266[5], v266[6], v266[7]);
											v270 = eq64(and_r(v267, splat64(1u64 as u64)), splat64(0u64 as u64));
											v271 = and_r(v262, v270);
											v273 = bsl_w(v271, cat_w(v266, R([vdupq_n_u32(0); 8])), splat64(v187 as u64));
											v274 = orr_r(v261, v271);
											v275 = bic_r(v262, v274);
											v276 = any(&v275);
											if v276 {
												v283 = lo::<8, 16>(shr64(v267, (2u64 as u32) % 64));
												v286 = cge_r(sub_r(v283, splat(1u32 as u32)), v258);
												v287 = and_r(v275, v286);
												v288 = bsl_w(v287, splat64(v187 as u64), v273);
												v289 = orr_r(v274, v287);
												v290 = bic_r(v275, v289);
												v291 = any(&v290);
												if v291 {
													v294 = sub_r(v258, v283);
													v297 = ne64(and_r(v267, splat64(2u64 as u64)), splat64(0u64 as u64));
													v298 = and_r(v290, v297);
													v299 = cat_w(v294, R([vdupq_n_u32(0); 8]));
													v300 = bsl_w(v298, v299, v288);
													v301 = orr_r(v289, v298);
													v302 = bic_r(v290, v301);
													v304 = ceq_r(v294, splat(0u32 as u32));
													v305 = and_r(v302, v304);
													v306 = bsl_w(v305, splat64(v187 as u64), v300);
													v307 = orr_r(v301, v305);
													v308 = bic_r(v302, v307);
													v310 = bsl_w(v308, orr_r(splat64(v250 as u64), v299), v306);
													v279 = v310;
													break 'b33;
												} else {
													v279 = v288;
													break 'b33;
												}
											} else {
												v279 = v273;
												break 'b33;
											}
										} else {
											v279 = splat64(v187 as u64);
											break 'b33;
										}
									}
									v280 = bsl_w(v254, v279, v244);
									(v243, v244) = (v254, v280);
									continue 'l21;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v248 = bsl_r(v147, (lo::<8, 16>(v244)), v141);
						v192 = v248;
						break 'b16;
					}
				} else {
					v192 = v141;
					break 'b16;
				}
			}
			stj_u32(v75, v192, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `parent_group`'s chunk of some lanes: its next region.
unsafe fn b0_parent_group_p(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_parent_group_p0(cx, k, st),
		1 => b0_parent_group_p1(cx, k, st),
		_ => 4294967295,
	}
}

/// `parent_group`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_f0(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v14: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v54: R<8>;
	let mut v55: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: u64;
	let mut v61: R<8>;
	let mut v62: bool;
	let mut v65: R<8>;
	let mut v76: R<8>;
	let mut v77: R<16>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v83: R<16>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: bool;
	let mut v89: R<16>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: bool;
	let mut v101: R<8>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<16>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: bool;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v98: R<8>;
	let mut v112: R<8>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v117: R<16>;
	let mut v118: R<16>;
	let mut v119: R<8>;
	let mut v120: R<8>;
	let mut v122: R<8>;
	let mut v123: R<8>;
	let mut v124: R<16>;
	let mut v125: R<8>;
	let mut v126: R<8>;
	let mut v129: R<16>;
	'b5: {
		v4 = R([vdupq_n_u32(u32::MAX); 8]);
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (cx.tg as u64).wrapping_add(0);
		v19 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return 4294967295;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return 4294967295;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	'b14: {
		v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v51 = iota(cx.lid0);
		v52 = sub_r(v50, v51);
		v54 = clt_r(v50, splat(v19 as u32));
		v55 = any(&v54);
		if v55 {
			'b17: {
				v58 = ceq_r(v50, splat(0u32 as u32));
				v59 = and_r(v54, v58);
				v60 = (4294967295u32 as u64);
				v61 = bic_r(v54, v59);
				v62 = any(&v61);
				if v62 {
					v76 = sub_r(v50, splat(1u32 as u32));
					v77 = b1_clif_f16_get(cx, fp.wrapping_add(9728), v61[0], v61[1], v61[2], v61[3], v61[4], v61[5], v61[6], v61[7], 0u32, v76[0], v76[1], v76[2], v76[3], v76[4], v76[5], v76[6], v76[7]);
					v80 = eq64(and_r(v77, splat64(1u64 as u64)), splat64(0u64 as u64));
					v81 = and_r(v61, v80);
					v83 = bsl_w(v81, cat_w(v76, R([vdupq_n_u32(0); 8])), splat64(v60 as u64));
					v84 = orr_r(v59, v81);
					v85 = bic_r(v61, v84);
					v86 = any(&v85);
					if v86 {
						v101 = lo::<8, 16>(shr64(v77, (2u64 as u32) % 64));
						v104 = cge_r(sub_r(v101, splat(1u32 as u32)), v50);
						v105 = and_r(v85, v104);
						v106 = bsl_w(v105, splat64(v60 as u64), v83);
						v107 = orr_r(v84, v105);
						v108 = bic_r(v85, v107);
						v109 = any(&v108);
						if v109 {
							v112 = sub_r(v50, v101);
							v115 = ne64(and_r(v77, splat64(2u64 as u64)), splat64(0u64 as u64));
							v116 = and_r(v108, v115);
							v117 = cat_w(v112, R([vdupq_n_u32(0); 8]));
							v118 = bsl_w(v116, v117, v106);
							v119 = orr_r(v107, v116);
							v120 = bic_r(v108, v119);
							v122 = ceq_r(v112, splat(0u32 as u32));
							v123 = and_r(v120, v122);
							v124 = bsl_w(v123, splat64(v60 as u64), v118);
							v125 = orr_r(v119, v123);
							v126 = bic_r(v120, v125);
							v129 = bsl_w(v126, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v117), v124);
							v89 = v129;
							break 'b17;
						} else {
							v89 = v106;
							break 'b17;
						}
					} else {
						v89 = v83;
						break 'b17;
					}
				} else {
					v89 = splat64(v60 as u64);
					break 'b17;
				}
			}
			v93 = ne64(and_r(v89, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
			v94 = bic_r(v54, v93);
			v95 = lo::<8, 16>(v89);
			v98 = bsl_r(v54, bsl_r(v94, v95, orr_r(splat(2147483648u32 as u32), v95)), splat(4294967295u32 as u32));
			v65 = v98;
			break 'b14;
		} else {
			v65 = splat(4294967295u32 as u32);
			break 'b14;
		}
	}
	{ let v: R<8> = v65; for r in 0..8 { vst1q_u32(((0u64.wrapping_add((v14 as u64)).wrapping_add((cx.lid0 as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r]); } }
	(st.add(416) as *mut u32).write_unaligned(v19);
	(st.add(432) as *mut R<8>).write_unaligned(v52);
	(st.add(560) as *mut R<8>).write_unaligned(v65);
	return 1;
}

/// `parent_group`'s region 1 (Split(70, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_f1(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: u32;
	let mut v52: R<8>;
	let mut v65: R<8>;
	let mut v50: R<8>;
	let mut v4: R<8>;
	let mut v14: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: bool;
	let mut v134: R<8>;
	let mut v135: u32;
	let mut v136: R<8>;
	let mut v137: bool;
	let mut v148: bool;
	let mut v139: R<8>;
	let mut v152: R<8>;
	let mut v155: R<8>;
	let mut v140: R<8>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: bool;
	let mut v158: R<8>;
	let mut v160: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: bool;
	let mut v181: R<8>;
	let mut v183: R<8>;
	let mut v184: R<8>;
	let mut v185: u64;
	let mut v186: R<8>;
	let mut v187: bool;
	let mut v190: R<8>;
	let mut v167: R<8>;
	let mut v171: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v174: bool;
	let mut v196: R<8>;
	let mut v197: R<16>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v203: R<16>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: bool;
	let mut v241: R<8>;
	let mut v242: R<16>;
	let mut v177: u32;
	let mut v210: R<8>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v215: R<16>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: bool;
	let mut v243: bool;
	let mut v221: R<8>;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v226: R<16>;
	let mut v227: R<16>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v238: R<16>;
	let mut v248: u64;
	let mut v251: R<8>;
	let mut v252: R<8>;
	let mut v253: bool;
	let mut v256: R<8>;
	let mut v258: R<8>;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: bool;
	let mut v246: R<8>;
	let mut v264: R<8>;
	let mut v265: R<16>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v271: R<16>;
	let mut v272: R<8>;
	let mut v273: R<8>;
	let mut v274: bool;
	let mut v277: R<16>;
	let mut v281: R<8>;
	let mut v284: R<8>;
	let mut v285: R<8>;
	let mut v286: R<16>;
	let mut v287: R<8>;
	let mut v288: R<8>;
	let mut v289: bool;
	let mut v278: R<16>;
	let mut v292: R<8>;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v297: R<16>;
	let mut v298: R<16>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v308: R<16>;
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v4 = R([vdupq_n_u32(u32::MAX); 8]);
	v14 = (cx.tg as u64).wrapping_add(0);
	v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
	v19 = (st.add(416) as *const u32).read_unaligned();
	v52 = (st.add(432) as *const R<8>).read_unaligned();
	v65 = (st.add(560) as *const R<8>).read_unaligned();
	v72 = cge_r(v50, splat(v19 as u32));
	v73 = bic_r(v4, v72);
	v74 = any(&v73);
	if v74 {
		(v134, v135, v136) = (v73, 0u32, v65);
		'l3: loop {
			'b8: {
				v137 = any(&v134);
				if v137 {
					'b9: {
						v148 = (v135 < 7u32);
						if v148 {
							v152 = bsl_r(v134, cne_r(v136, splat(4294967295u32 as u32)), splat(if v148 { u32::MAX } else { 0 }));
							v155 = v152;
							break 'b9;
						} else {
							v155 = splat(if v148 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v158 = and_r(v155, cne_r(and_r(v136, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v160 = and_r(v136, splat(2147483648u32.wrapping_sub(1u32) as u32));
					v163 = and_r(v158, cge_r(v160, v52));
					v164 = and_r(v134, v163);
					v165 = any(&v164);
					if v165 {
						v167 = sub_r(v160, v52);
						v171 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v164, v167), 4);
						v172 = bsl_r(v164, v171, v136);
						v173 = bic_r(v164, v72);
						v174 = any(&v173);
						if v174 {
							v177 = v135.wrapping_add(1u32);
							(v134, v135, v136) = (v173, v177, v172);
							continue 'l3;
						} else {
							v139 = v172;
							break 'b8;
						}
					} else {
						v139 = v136;
						break 'b8;
					}
				} else {
					v139 = v136;
					break 'b8;
				}
			}
			'b16: {
				v140 = cne_r(v139, splat(4294967295u32 as u32));
				v144 = and_r(v140, cne_r(and_r(v139, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v145 = and_r(v73, v144);
				v146 = any(&v145);
				if v146 {
					'b21: {
						v181 = and_r(v139, splat(2147483648u32.wrapping_sub(1u32) as u32));
						v183 = ceq_r(v181, splat(0u32 as u32));
						v184 = and_r(v145, v183);
						v185 = (4294967295u32 as u64);
						v186 = bic_r(v145, v184);
						v187 = any(&v186);
						if v187 {
							v196 = sub_r(v181, splat(1u32 as u32));
							v197 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v186[0], v186[1], v186[2], v186[3], v186[4], v186[5], v186[6], v186[7], 0u32, v196[0], v196[1], v196[2], v196[3], v196[4], v196[5], v196[6], v196[7]);
							v200 = eq64(and_r(v197, splat64(1u64 as u64)), splat64(0u64 as u64));
							v201 = and_r(v186, v200);
							v203 = bsl_w(v201, cat_w(v196, R([vdupq_n_u32(0); 8])), splat64(v185 as u64));
							v204 = orr_r(v184, v201);
							v205 = bic_r(v186, v204);
							v206 = any(&v205);
							if v206 {
								v210 = lo::<8, 16>(shr64(v197, (2u64 as u32) % 64));
								v213 = cge_r(sub_r(v210, splat(1u32 as u32)), v181);
								v214 = and_r(v205, v213);
								v215 = bsl_w(v214, splat64(v185 as u64), v203);
								v216 = orr_r(v204, v214);
								v217 = bic_r(v205, v216);
								v218 = any(&v217);
								if v218 {
									v221 = sub_r(v181, v210);
									v224 = ne64(and_r(v197, splat64(2u64 as u64)), splat64(0u64 as u64));
									v225 = and_r(v217, v224);
									v226 = cat_w(v221, R([vdupq_n_u32(0); 8]));
									v227 = bsl_w(v225, v226, v215);
									v228 = orr_r(v216, v225);
									v229 = bic_r(v217, v228);
									v231 = ceq_r(v221, splat(0u32 as u32));
									v232 = and_r(v229, v231);
									v233 = bsl_w(v232, splat64(v185 as u64), v227);
									v234 = orr_r(v228, v232);
									v235 = bic_r(v229, v234);
									v238 = bsl_w(v235, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v226), v233);
									(v241, v242) = (v145, v238);
									break 'b21;
								} else {
									(v241, v242) = (v145, v215);
									break 'b21;
								}
							} else {
								(v241, v242) = (v145, v203);
								break 'b21;
							}
						} else {
							(v241, v242) = (v145, splat64(v185 as u64));
							break 'b21;
						}
					}
					'l21: loop {
						'b28: {
							v243 = any(&v241);
							if v243 {
								v248 = 1u64.wrapping_shl(32u64 as u32);
								v251 = ne64(and_r(v242, splat64(v248 as u64)), splat64(0u64 as u64));
								v252 = and_r(v241, v251);
								v253 = any(&v252);
								if v253 {
									'b33: {
										v256 = lo::<8, 16>(v242);
										v258 = ceq_r(v256, splat(0u32 as u32));
										v259 = and_r(v252, v258);
										v260 = bic_r(v252, v259);
										v261 = any(&v260);
										if v261 {
											v264 = sub_r(v256, splat(1u32 as u32));
											v265 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v260[0], v260[1], v260[2], v260[3], v260[4], v260[5], v260[6], v260[7], 0u32, v264[0], v264[1], v264[2], v264[3], v264[4], v264[5], v264[6], v264[7]);
											v268 = eq64(and_r(v265, splat64(1u64 as u64)), splat64(0u64 as u64));
											v269 = and_r(v260, v268);
											v271 = bsl_w(v269, cat_w(v264, R([vdupq_n_u32(0); 8])), splat64(v185 as u64));
											v272 = orr_r(v259, v269);
											v273 = bic_r(v260, v272);
											v274 = any(&v273);
											if v274 {
												v281 = lo::<8, 16>(shr64(v265, (2u64 as u32) % 64));
												v284 = cge_r(sub_r(v281, splat(1u32 as u32)), v256);
												v285 = and_r(v273, v284);
												v286 = bsl_w(v285, splat64(v185 as u64), v271);
												v287 = orr_r(v272, v285);
												v288 = bic_r(v273, v287);
												v289 = any(&v288);
												if v289 {
													v292 = sub_r(v256, v281);
													v295 = ne64(and_r(v265, splat64(2u64 as u64)), splat64(0u64 as u64));
													v296 = and_r(v288, v295);
													v297 = cat_w(v292, R([vdupq_n_u32(0); 8]));
													v298 = bsl_w(v296, v297, v286);
													v299 = orr_r(v287, v296);
													v300 = bic_r(v288, v299);
													v302 = ceq_r(v292, splat(0u32 as u32));
													v303 = and_r(v300, v302);
													v304 = bsl_w(v303, splat64(v185 as u64), v298);
													v305 = orr_r(v299, v303);
													v306 = bic_r(v300, v305);
													v308 = bsl_w(v306, orr_r(splat64(v248 as u64), v297), v304);
													v277 = v308;
													break 'b33;
												} else {
													v277 = v286;
													break 'b33;
												}
											} else {
												v277 = v271;
												break 'b33;
											}
										} else {
											v277 = splat64(v185 as u64);
											break 'b33;
										}
									}
									v278 = bsl_w(v252, v277, v242);
									(v241, v242) = (v252, v278);
									continue 'l21;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v246 = bsl_r(v145, (lo::<8, 16>(v242)), v139);
						v190 = v246;
						break 'b16;
					}
				} else {
					v190 = v139;
					break 'b16;
				}
			}
			stj_u32(v73, v190, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `parent_group`'s chunk of every lane: its next region.
unsafe fn b0_parent_group_f(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_parent_group_f0(cx, st),
		1 => b0_parent_group_f1(cx, st),
		_ => 4294967295,
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_group_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 128]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 28848 + 28160);
	let states = frames.add(n.div_ceil(32) as usize * 28160 + 28160);
	for c in 0..n.div_ceil(32) as usize {
		let fp = frames.add(c * 28160);
		
		(states.add(c * 688) as *mut u32).write(0);
	}
	loop {
		let mut more = false;
		for c in 0..n.div_ceil(32) as usize {
			let lid0 = (c * 32) as u32;
			let st = states.add(c * 688);
			if (st as *const u32).read() == 4294967295 {
				continue;
			}
			let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 28160), tg, argv };
			let next = if lid0 + 32 <= n { b0_parent_group_f(cx, st) } else { b0_parent_group_p(cx, clt_r(iota(lid0), splat(n)), st) };
			(st as *mut u32).write(next);
			more |= next != 4294967295;
		}
		if !more {
			break;
		}
	}
}

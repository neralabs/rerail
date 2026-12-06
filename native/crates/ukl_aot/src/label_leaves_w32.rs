//! `label_leaves` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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
	core::array::from_fn(|j| x[j] as u64 | (x[j + 32] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	regs16(core::array::from_fn(|j| if j < 32 { a[j] as u32 } else { (a[j - 32] >> 32) as u32 }))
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
	core::array::from_fn(|j| b.wrapping_add((i[j] as u64).wrapping_mul(s)))
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<16> {
	r64(core::array::from_fn(|j| (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned()))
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
	r64(core::array::from_fn(|j| b.wrapping_add((j as u64).wrapping_mul(s))))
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
		let a: R<8> = R(core::array::from_fn(|r| vld1q_u32(s.add(4 * r))));
		let o: R<8> = R(core::array::from_fn(|r| vld1q_u32(d.add(4 * r))));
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
		let o: R<8> = R(core::array::from_fn(|r| vld1q_u32(d.add(4 * r))));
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

/// `tape_next`, called.
#[inline(never)]
unsafe extern "C" fn b1_tape_next(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v6: R<8>;
	let mut v16: R<16>;
	let mut v18: R<16>;
	let mut v19: R<16>;
	let mut v20: R<16>;
	let mut v21: R<16>;
	let mut v22: u64;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: u64;
	let mut v27: R<8>;
	let mut v28: bool;
	let mut v30: R<8>;
	let mut v31: R<16>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v37: R<16>;
	let mut v38: R<8>;
	let mut v39: R<8>;
	let mut v40: bool;
	let mut v75: R<8>;
	let mut v76: R<16>;
	let mut v44: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<16>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: bool;
	let mut v77: bool;
	let mut v55: R<8>;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: R<16>;
	let mut v61: R<16>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<16>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v72: R<16>;
	let mut v85: u64;
	let mut v88: R<8>;
	let mut v89: R<8>;
	let mut v90: bool;
	let mut v93: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v79: R<8>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: bool;
	let mut v101: R<8>;
	let mut v102: R<16>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v108: R<16>;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v111: bool;
	let mut v114: R<16>;
	let mut v148: R<16>;
	let mut v150: R<16>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: bool;
	let mut v158: R<8>;
	let mut v118: R<8>;
	let mut v121: R<8>;
	let mut v122: R<8>;
	let mut v123: R<16>;
	let mut v124: R<8>;
	let mut v125: R<8>;
	let mut v126: bool;
	let mut v115: R<16>;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v166: R<8>;
	let mut v169: R<8>;
	let mut v129: R<8>;
	let mut v132: R<8>;
	let mut v133: R<8>;
	let mut v134: R<16>;
	let mut v135: R<16>;
	let mut v136: R<8>;
	let mut v137: R<8>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: R<16>;
	let mut v142: R<8>;
	let mut v143: R<8>;
	let mut v145: R<16>;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v177: bool;
	let mut v186: R<8>;
	let mut v182: u64;
	let mut v184: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v195: R<16>;
	let mut v197: R<16>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: bool;
	let mut v205: R<8>;
	let mut v207: R<8>;
	let mut v208: R<8>;
	let mut v210: R<8>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v228: R<8>;
	let mut v224: u64;
	let mut v226: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v241: R<8>;
	'b5: {
		v6 = k;
		v16 = fla((fp as u64).wrapping_add(0), 152);
		cpy(at((fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v6, 152);
		v18 = ld_u64(((fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v19 = add64(v16, splat64(16u64 as u64));
		v20 = fla((fp as u64).wrapping_add(8), 152);
		v21 = ld_u64(((fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v22 = (((fp as u64).wrapping_add(8).wrapping_add(first(&v6) as u64 * 152)) as *const u64).read_unaligned();
		v24 = ceq_r(a1, splat(0u32 as u32));
		v25 = and_r(v6, v24);
		v26 = (4294967295u32 as u64);
		v27 = bic_r(v6, v25);
		v28 = any(&v27);
		if v28 {
			v30 = sub_r(a1, splat(1u32 as u32));
			v31 = b8_clif_f16_get(cx, fp.wrapping_add(15360), v27[0], v27[1], v27[2], v27[3], v27[4], v27[5], v27[6], v27[7], v18[0], v18[1], v18[2], v18[3], v18[4], v18[5], v18[6], v18[7], v18[8], v18[9], v18[10], v18[11], v18[12], v18[13], v18[14], v18[15], v19[0], v19[1], v19[2], v19[3], v19[4], v19[5], v19[6], v19[7], v19[8], v19[9], v19[10], v19[11], v19[12], v19[13], v19[14], v19[15], v22, 0u32, v30[0], v30[1], v30[2], v30[3], v30[4], v30[5], v30[6], v30[7]);
			v34 = eq64(and_r(v31, splat64(1u64 as u64)), splat64(0u64 as u64));
			v35 = and_r(v27, v34);
			v37 = bsl_w(v35, cat_w(v30, R([vdupq_n_u32(0); 8])), splat64(v26 as u64));
			v38 = orr_r(v25, v35);
			v39 = bic_r(v27, v38);
			v40 = any(&v39);
			if v40 {
				v44 = lo::<8, 16>(shr64(v31, (2u64 as u32) % 64));
				v47 = cge_r(sub_r(v44, splat(1u32 as u32)), a1);
				v48 = and_r(v39, v47);
				v49 = bsl_w(v48, splat64(v26 as u64), v37);
				v50 = orr_r(v38, v48);
				v51 = bic_r(v39, v50);
				v52 = any(&v51);
				if v52 {
					v55 = sub_r(a1, v44);
					v58 = ne64(and_r(v31, splat64(2u64 as u64)), splat64(0u64 as u64));
					v59 = and_r(v51, v58);
					v60 = cat_w(v55, R([vdupq_n_u32(0); 8]));
					v61 = bsl_w(v59, v60, v49);
					v62 = orr_r(v50, v59);
					v63 = bic_r(v51, v62);
					v65 = ceq_r(v55, splat(0u32 as u32));
					v66 = and_r(v63, v65);
					v67 = bsl_w(v66, splat64(v26 as u64), v61);
					v68 = orr_r(v62, v66);
					v69 = bic_r(v63, v68);
					v72 = bsl_w(v69, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v60), v67);
					(v75, v76) = (v6, v72);
					break 'b5;
				} else {
					(v75, v76) = (v6, v49);
					break 'b5;
				}
			} else {
				(v75, v76) = (v6, v37);
				break 'b5;
			}
		} else {
			(v75, v76) = (v6, splat64(v26 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v77 = any(&v75);
			if v77 {
				v85 = 1u64.wrapping_shl(32u64 as u32);
				v88 = ne64(and_r(v76, splat64(v85 as u64)), splat64(0u64 as u64));
				v89 = and_r(v75, v88);
				v90 = any(&v89);
				if v90 {
					'b19: {
						v93 = lo::<8, 16>(v76);
						v95 = ceq_r(v93, splat(0u32 as u32));
						v96 = and_r(v89, v95);
						v97 = bic_r(v89, v96);
						v98 = any(&v97);
						if v98 {
							v101 = sub_r(v93, splat(1u32 as u32));
							v102 = b8_clif_f16_get(cx, fp.wrapping_add(15360), v97[0], v97[1], v97[2], v97[3], v97[4], v97[5], v97[6], v97[7], v18[0], v18[1], v18[2], v18[3], v18[4], v18[5], v18[6], v18[7], v18[8], v18[9], v18[10], v18[11], v18[12], v18[13], v18[14], v18[15], v19[0], v19[1], v19[2], v19[3], v19[4], v19[5], v19[6], v19[7], v19[8], v19[9], v19[10], v19[11], v19[12], v19[13], v19[14], v19[15], v22, 0u32, v101[0], v101[1], v101[2], v101[3], v101[4], v101[5], v101[6], v101[7]);
							v105 = eq64(and_r(v102, splat64(1u64 as u64)), splat64(0u64 as u64));
							v106 = and_r(v97, v105);
							v108 = bsl_w(v106, cat_w(v101, R([vdupq_n_u32(0); 8])), splat64(v26 as u64));
							v109 = orr_r(v96, v106);
							v110 = bic_r(v97, v109);
							v111 = any(&v110);
							if v111 {
								v118 = lo::<8, 16>(shr64(v102, (2u64 as u32) % 64));
								v121 = cge_r(sub_r(v118, splat(1u32 as u32)), v93);
								v122 = and_r(v110, v121);
								v123 = bsl_w(v122, splat64(v26 as u64), v108);
								v124 = orr_r(v109, v122);
								v125 = bic_r(v110, v124);
								v126 = any(&v125);
								if v126 {
									v129 = sub_r(v93, v118);
									v132 = ne64(and_r(v102, splat64(2u64 as u64)), splat64(0u64 as u64));
									v133 = and_r(v125, v132);
									v134 = cat_w(v129, R([vdupq_n_u32(0); 8]));
									v135 = bsl_w(v133, v134, v123);
									v136 = orr_r(v124, v133);
									v137 = bic_r(v125, v136);
									v139 = ceq_r(v129, splat(0u32 as u32));
									v140 = and_r(v137, v139);
									v141 = bsl_w(v140, splat64(v26 as u64), v135);
									v142 = orr_r(v136, v140);
									v143 = bic_r(v137, v142);
									v145 = bsl_w(v143, orr_r(splat64(v85 as u64), v134), v141);
									v114 = v145;
									break 'b19;
								} else {
									v114 = v123;
									break 'b19;
								}
							} else {
								v114 = v108;
								break 'b19;
							}
						} else {
							v114 = splat64(v26 as u64);
							break 'b19;
						}
					}
					v115 = bsl_w(v89, v114, v76);
					(v75, v76) = (v89, v115);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		'b22: {
			v79 = lo::<8, 16>(v76);
			v81 = ceq_r(v79, splat(4294967295u32 as u32));
			v82 = bic_r(v6, v81);
			v83 = any(&v82);
			if v83 {
				'b25: {
					v148 = b8_clif_f16_get(cx, fp.wrapping_add(14336), v82[0], v82[1], v82[2], v82[3], v82[4], v82[5], v82[6], v82[7], v18[0], v18[1], v18[2], v18[3], v18[4], v18[5], v18[6], v18[7], v18[8], v18[9], v18[10], v18[11], v18[12], v18[13], v18[14], v18[15], v19[0], v19[1], v19[2], v19[3], v19[4], v19[5], v19[6], v19[7], v19[8], v19[9], v19[10], v19[11], v19[12], v19[13], v19[14], v19[15], v22, 0u32, v79[0], v79[1], v79[2], v79[3], v79[4], v79[5], v79[6], v79[7]);
					v150 = v148;
					v153 = ne64(and_r(v150, splat64(1u64 as u64)), splat64(0u64 as u64));
					v154 = bic_r(v82, v153);
					v155 = any(&v154);
					if v155 {
						v161 = lo::<8, 16>(shr64(v150, (1u64 as u32) % 64));
						v163 = clt_r(v161, splat(1u32 as u32));
						v164 = bic_r(v154, v163);
						v166 = bsl_r(v154, bsl_r(v164, v161, splat(1u32 as u32)), splat(1u32 as u32));
						v169 = v166;
						break 'b25;
					} else {
						v169 = splat(1u32 as u32);
						break 'b25;
					}
				}
				'b28: {
					v170 = add_r(v79, v169);
					v171 = add_r(v79, splat(1u32 as u32));
					v173 = clt_r(v170, v171);
					v174 = bic_r(v82, v173);
					v175 = bsl_r(v174, v170, v171);
					v177 = false;
					if v177 {
						v186 = splat(16u32 as u32);
						break 'b28;
					} else {
						v182 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v184 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v182 as u64))) as *const u8, iota(0), 152);
						v186 = v184;
						break 'b28;
					}
				}
				'b31: {
					v188 = clt_r(v175, v186);
					v189 = bic_r(v82, v188);
					v190 = bsl_r(v189, v186, v175);
					v192 = clt_r(v190, v171);
					v193 = bic_r(v82, v192);
					v194 = bsl_r(v193, v190, v171);
					v195 = b8_clif_f16_get(cx, fp.wrapping_add(16384), v82[0], v82[1], v82[2], v82[3], v82[4], v82[5], v82[6], v82[7], v18[0], v18[1], v18[2], v18[3], v18[4], v18[5], v18[6], v18[7], v18[8], v18[9], v18[10], v18[11], v18[12], v18[13], v18[14], v18[15], v19[0], v19[1], v19[2], v19[3], v19[4], v19[5], v19[6], v19[7], v19[8], v19[9], v19[10], v19[11], v19[12], v19[13], v19[14], v19[15], v22, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
					v197 = v195;
					v200 = ne64(and_r(v197, splat64(1u64 as u64)), splat64(0u64 as u64));
					v201 = bic_r(v82, v200);
					v202 = any(&v201);
					if v202 {
						v205 = lo::<8, 16>(shr64(v197, (1u64 as u32) % 64));
						v207 = clt_r(v205, splat(1u32 as u32));
						v208 = bic_r(v201, v207);
						v210 = bsl_r(v201, bsl_r(v208, v205, splat(1u32 as u32)), splat(1u32 as u32));
						v213 = v210;
						break 'b31;
					} else {
						v213 = splat(1u32 as u32);
						break 'b31;
					}
				}
				'b34: {
					v214 = add_r(a1, v213);
					v215 = add_r(a1, splat(1u32 as u32));
					v217 = clt_r(v214, v215);
					v218 = bic_r(v82, v217);
					v219 = bsl_r(v218, v214, v215);
					if v177 {
						v228 = splat(16u32 as u32);
						break 'b34;
					} else {
						v224 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v226 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v224 as u64))) as *const u8, iota(0), 152);
						v228 = v226;
						break 'b34;
					}
				}
				v230 = clt_r(v219, v228);
				v231 = bic_r(v82, v230);
				v232 = bsl_r(v231, v228, v219);
				v234 = clt_r(v232, v215);
				v235 = bic_r(v82, v234);
				v236 = bsl_r(v235, v232, v215);
				v238 = clt_r(v236, v194);
				v239 = bic_r(v82, v238);
				v241 = bsl_r(v82, bsl_r(v239, splat(4294967295u32 as u32), v236), splat(4294967295u32 as u32));
				v158 = v241;
				break 'b22;
			} else {
				v158 = splat(4294967295u32 as u32);
				break 'b22;
			}
		}
		return v158;
	}
}

/// `tape_next_in`, called.
#[inline(never)]
unsafe extern "C" fn b2_tape_next_in(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a2_4: uint32x4_t, a2_5: uint32x4_t, a2_6: uint32x4_t, a2_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3, a2_4, a2_5, a2_6, a2_7]);
	let mut v2: R<8>;
	let mut v12: R<16>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: R<16>;
	let mut v17: R<16>;
	let mut v18: u64;
	let mut v19: R<16>;
	let mut v22: R<8>;
	let mut v23: R<8>;
	let mut v24: bool;
	let mut v27: R<8>;
	let mut v29: R<8>;
	let mut v30: R<8>;
	let mut v32: R<8>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v37: R<8>;
	let mut v39: R<8>;
	let mut v40: R<8>;
	let mut v41: R<8>;
	let mut v44: u64;
	let mut v46: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v56: R<8>;
	let mut v57: R<8>;
	'b3: {
		v2 = k;
		v12 = fla((fp as u64).wrapping_add(0), 152);
		cpy(at((fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v2, 152);
		v14 = ld_u64(((fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v15 = add64(v12, splat64(16u64 as u64));
		v16 = fla((fp as u64).wrapping_add(8), 152);
		v17 = ld_u64(((fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v18 = (((fp as u64).wrapping_add(8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v19 = b8_clif_f16_get(cx, fp.wrapping_add(15360), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], v14[0], v14[1], v14[2], v14[3], v14[4], v14[5], v14[6], v14[7], v14[8], v14[9], v14[10], v14[11], v14[12], v14[13], v14[14], v14[15], v15[0], v15[1], v15[2], v15[3], v15[4], v15[5], v15[6], v15[7], v15[8], v15[9], v15[10], v15[11], v15[12], v15[13], v15[14], v15[15], v18, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v22 = ne64(and_r(v19, splat64(1u64 as u64)), splat64(0u64 as u64));
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lo::<8, 16>(shr64(v19, (1u64 as u32) % 64));
			v29 = clt_r(v27, splat(1u32 as u32));
			v30 = bic_r(v23, v29);
			v32 = bsl_r(v23, bsl_r(v30, v27, splat(1u32 as u32)), splat(1u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v36 = add_r(a1, v35);
	v37 = add_r(a1, splat(1u32 as u32));
	v39 = clt_r(v36, v37);
	v40 = bic_r(v2, v39);
	v41 = bsl_r(v40, v36, v37);
	v44 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
	v46 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 152);
	v48 = clt_r(v41, v46);
	v49 = bic_r(v2, v48);
	v50 = bsl_r(v49, v46, v41);
	v52 = clt_r(v50, v37);
	v53 = bic_r(v2, v52);
	v54 = bsl_r(v53, v50, v37);
	v56 = clt_r(v54, a2);
	v57 = bic_r(v2, v56);
	return bsl_r(v57, splat(4294967295u32 as u32), v54);
}

/// `tape_end_of`, called.
#[inline(never)]
unsafe extern "C" fn b3_tape_end_of(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v2: R<8>;
	let mut v10: R<16>;
	let mut v12: R<16>;
	let mut v13: R<16>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: u64;
	let mut v17: R<16>;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v22: bool;
	let mut v25: R<8>;
	let mut v27: R<8>;
	let mut v28: R<8>;
	let mut v30: R<8>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v39: R<8>;
	let mut v42: u64;
	let mut v44: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	'b3: {
		v2 = k;
		v10 = fla((fp as u64).wrapping_add(0), 152);
		cpy(at((fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v2, 152);
		v12 = ld_u64(((fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v13 = add64(v10, splat64(16u64 as u64));
		v14 = fla((fp as u64).wrapping_add(8), 152);
		v15 = ld_u64(((fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v16 = (((fp as u64).wrapping_add(8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v17 = b8_clif_f16_get(cx, fp.wrapping_add(12288), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], v12[0], v12[1], v12[2], v12[3], v12[4], v12[5], v12[6], v12[7], v12[8], v12[9], v12[10], v12[11], v12[12], v12[13], v12[14], v12[15], v13[0], v13[1], v13[2], v13[3], v13[4], v13[5], v13[6], v13[7], v13[8], v13[9], v13[10], v13[11], v13[12], v13[13], v13[14], v13[15], v16, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v20 = ne64(and_r(v17, splat64(1u64 as u64)), splat64(0u64 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = lo::<8, 16>(shr64(v17, (1u64 as u32) % 64));
			v27 = clt_r(v25, splat(1u32 as u32));
			v28 = bic_r(v21, v27);
			v30 = bsl_r(v21, bsl_r(v28, v25, splat(1u32 as u32)), splat(1u32 as u32));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v34 = add_r(a1, v33);
	v35 = add_r(a1, splat(1u32 as u32));
	v37 = clt_r(v34, v35);
	v38 = bic_r(v2, v37);
	v39 = bsl_r(v38, v34, v35);
	v42 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
	v44 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v42 as u64))) as *const u8, iota(0), 152);
	v46 = clt_r(v39, v44);
	v47 = bic_r(v2, v46);
	v48 = bsl_r(v47, v44, v39);
	v50 = clt_r(v48, v35);
	v51 = bic_r(v2, v50);
	return bsl_r(v51, v48, v35);
}

/// `tape_first_child`, called.
#[inline(never)]
unsafe extern "C" fn b4_tape_first_child(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v2: R<8>;
	let mut v9: R<16>;
	let mut v11: R<16>;
	let mut v12: R<16>;
	let mut v13: R<16>;
	let mut v14: R<16>;
	let mut v15: u64;
	let mut v16: R<16>;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: bool;
	let mut v24: R<8>;
	let mut v26: R<8>;
	let mut v27: R<8>;
	let mut v29: R<8>;
	let mut v32: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	'b3: {
		v2 = k;
		v9 = fla((fp as u64).wrapping_add(0), 152);
		cpy(at((fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v2, 152);
		v11 = ld_u64(((fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v12 = add64(v9, splat64(16u64 as u64));
		v13 = fla((fp as u64).wrapping_add(8), 152);
		v14 = ld_u64(((fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v15 = (((fp as u64).wrapping_add(8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v16 = b8_clif_f16_get(cx, fp.wrapping_add(12288), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], v11[0], v11[1], v11[2], v11[3], v11[4], v11[5], v11[6], v11[7], v11[8], v11[9], v11[10], v11[11], v11[12], v11[13], v11[14], v11[15], v12[0], v12[1], v12[2], v12[3], v12[4], v12[5], v12[6], v12[7], v12[8], v12[9], v12[10], v12[11], v12[12], v12[13], v12[14], v12[15], v15, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v19 = ne64(and_r(v16, splat64(1u64 as u64)), splat64(0u64 as u64));
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lo::<8, 16>(shr64(v16, (1u64 as u32) % 64));
			v26 = clt_r(v24, splat(1u32 as u32));
			v27 = bic_r(v20, v26);
			v29 = bsl_r(v20, bsl_r(v27, v24, splat(1u32 as u32)), splat(1u32 as u32));
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v34 = cgt_r(v32, splat(1u32 as u32));
	v35 = bic_r(v2, v34);
	return bsl_r(v35, splat(4294967295u32 as u32), add_r(a1, splat(1u32 as u32)));
}

/// `tape_size`, called.
#[inline(never)]
unsafe extern "C" fn b5_tape_size(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v4: u32;
	let mut v5: R<16>;
	let mut v7: R<16>;
	let mut v8: R<16>;
	let mut v9: R<16>;
	let mut v10: R<16>;
	let mut v11: u64;
	let mut v13: R<8>;
	let mut v14: R<8>;
	let mut v15: R<8>;
	let mut v16: bool;
	let mut v18: R<8>;
	let mut v19: u32;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: R<8>;
	let mut v28: R<8>;
	v0 = k;
	v4 = 0u32;
	v5 = fla((fp as u64).wrapping_add(0), 152);
	cpy(at((fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v0, 152);
	v7 = ld_u64(((fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
	v8 = add64(v5, splat64(16u64 as u64));
	v9 = fla((fp as u64).wrapping_add(8), 152);
	v10 = ld_u64(((fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
	v11 = (((fp as u64).wrapping_add(8).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
	(v13, v14, v15) = (v0, v0, splat(v4 as u32));
	'l1: loop {
		v16 = any(&v13);
		if v16 {
			v18 = iota(cx.lid0 % 32);
			v19 = (words8(v18)[first(&v13) & 31] as u32);
			v21 = ceq_r(v18, splat(v19 as u32));
			v22 = and_r(v13, v21);
			v23 = (((fp as u64).wrapping_add(0).wrapping_add(first(&v22) as u64 * 152)) as *const u64).read_unaligned();
			v24 = (l64(v8)[first(&v22) & 31] as u64);
			v25 = (words8(a1)[first(&v22) & 31] as u32);
			v26 = b12_clif_tape_size(cx, fp.wrapping_add(5632), v22[0], v22[1], v22[2], v22[3], v22[4], v22[5], v22[6], v22[7], v23, v24, v11, v25);
			v27 = bsl_r(v22, splat(v26 as u32), v15);
			v28 = bic_r(v13, v22);
			(v13, v14, v15) = (v28, v22, v27);
			continue 'l1;
		} else {
			return v15;
		}
	}
}

/// `tape_number`, called.
#[inline(never)]
unsafe extern "C" fn b6_tape_number(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v11: R<8>;
	let mut v24: u64;
	let mut v32: R<16>;
	let mut v34: R<16>;
	let mut v35: R<16>;
	let mut v36: R<8>;
	let mut v39: u64;
	let mut v41: R<8>;
	let mut v42: R<8>;
	let mut v45: u64;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<16>;
	let mut v57: R<8>;
	let mut v60: R<8>;
	let mut v63: u64;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: bool;
	let mut v73: bool;
	let mut v76: R<8>;
	let mut v85: R<8>;
	let mut v81: u64;
	let mut v83: R<8>;
	let mut v94: R<8>;
	let mut v90: u64;
	let mut v92: R<8>;
	let mut v95: R<8>;
	let mut v96: R<16>;
	let mut v98: R<16>;
	let mut v102: R<8>;
	let mut v103: R<16>;
	let mut v106: R<16>;
	let mut v108: u64;
	let mut v110: R<8>;
	let mut v113: R<16>;
	let mut v117: R<8>;
	let mut v118: R<16>;
	let mut v121: R<16>;
	let mut v123: R<8>;
	let mut v132: R<8>;
	let mut v128: u64;
	let mut v130: R<8>;
	let mut v135: R<8>;
	let mut v137: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v141: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: bool;
	let mut v149: R<8>;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v156: R<16>;
	let mut v159: R<8>;
	let mut v172: R<16>;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<16>;
	let mut v168: R<16>;
	let mut v179: R<8>;
	let mut v180: R<16>;
	let mut v175: R<8>;
	let mut v185: R<16>;
	let mut v198: R<8>;
	let mut v199: R<16>;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: u64;
	let mut v194: R<16>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: bool;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: bool;
	let mut v207: R<8>;
	let mut v215: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v224: R<16>;
	let mut v225: u64;
	let mut v226: R<16>;
	let mut v227: R<16>;
	let mut v230: R<16>;
	let mut v232: R<16>;
	let mut v234: R<16>;
	let mut v238: R<16>;
	let mut v239: R<8>;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v250: R<16>;
	let mut v251: R<16>;
	let mut v254: R<8>;
	let mut v257: R<8>;
	let mut v267: R<8>;
	let mut v263: u64;
	let mut v265: R<8>;
	let mut v269: R<8>;
	let mut v272: R<8>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v278: R<16>;
	let mut v282: R<16>;
	let mut v312: R<8>;
	let mut v313: R<16>;
	let mut v285: R<8>;
	let mut v287: R<8>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v296: R<16>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v300: u64;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v323: R<8>;
	let mut v319: u64;
	let mut v321: R<8>;
	let mut v327: R<8>;
	'b5: {
		v11 = k;
		v24 = 0u64;
		v32 = fla((fp as u64).wrapping_add(0), 152);
		cpy(at((fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v11, 152);
		v34 = ld_u64(((fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v35 = add64(v32, splat64(16u64 as u64));
		v36 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v39 = ((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v41 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v39 as u64))) as *const u8, iota(0), 152);
		v42 = mul_r(v36, v41);
		v45 = ((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v47 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v45 as u64))) as *const u8, iota(0), 152);
		v48 = add_r(v42, v47);
		v49 = and_r(a1, splat(1023u32 as u32));
		v50 = cat_w(v48, R([vdupq_n_u32(0); 8]));
		v57 = lda_u8(add64(v34, add64(v50, cat_w(v49, R([vdupq_n_u32(0); 8])))), v11);
		v60 = lo::<8, 16>(and_r(cat_w(v57, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)));
		v63 = ((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v65 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v63 as u64))) as *const u8, iota(0), 152);
		v67 = clt_r(v60, v65);
		v68 = and_r(v11, v67);
		v69 = bic_r(v11, v68);
		v70 = any(&v69);
		if v70 {
			'b6: {
				v73 = false;
				if v73 {
					v85 = splat(16u32 as u32);
					break 'b6;
				} else {
					v81 = ((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v83 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v81 as u64))) as *const u8, iota(0), 152);
					v85 = v83;
					break 'b6;
				}
			}
			'b9: {
				if v73 {
					v94 = splat(16u32 as u32);
					break 'b9;
				} else {
					v90 = ((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v92 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v90 as u64))) as *const u8, iota(0), 152);
					v94 = v92;
					break 'b9;
				}
			}
			'b12: {
				v95 = mul_r(v36, splat(4u32 as u32));
				v96 = cat_w(v94, R([vdupq_n_u32(0); 8]));
				v98 = add64(v96, cat_w(v95, R([vdupq_n_u32(0); 8])));
				if v70 {
					v102 = lda_u32(add64(v34, v98), v69);
					v103 = cat_w(v102, R([vdupq_n_u32(0); 8]));
					v106 = v103;
					break 'b12;
				} else {
					v106 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v108 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v110 = lo::<8, 16>(and_r(v106, splat64(v108 as u64)));
				v113 = add64(v96, cat_w(add_r(v95, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v70 {
					v117 = lda_u32(add64(v34, v113), v69);
					v118 = cat_w(v117, R([vdupq_n_u32(0); 8]));
					v121 = v118;
					break 'b15;
				} else {
					v121 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b18: {
				v123 = lo::<8, 16>(and_r(v121, splat64(v108 as u64)));
				if v73 {
					v132 = splat(16u32 as u32);
					break 'b18;
				} else {
					v128 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v130 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v128 as u64))) as *const u8, iota(0), 152);
					v132 = v130;
					break 'b18;
				}
			}
			'b23: {
				v135 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v132, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v95);
				v137 = clt_r(splat(4u32 as u32), v135);
				v138 = bic_r(v69, v137);
				v139 = bsl_r(v138, v135, splat(4u32 as u32));
				v141 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v143 = ceq_r(v141, splat(0u32 as u32));
				v144 = bic_r(v69, v143);
				v145 = any(&v144);
				if v145 {
					'b26: {
						v149 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v141, splat(1u32 as u32))));
						v151 = clt_r(v149, v123);
						v152 = bic_r(v144, v151);
						v153 = bsl_r(v152, v123, v149);
						v154 = cat_w(v85, R([vdupq_n_u32(0); 8]));
						v156 = add64(v154, cat_w(v153, R([vdupq_n_u32(0); 8])));
						if v145 {
							if v145 {
								v179 = lda_u16(add64(v34, v156), v144);
								v180 = cat_w(v179, R([vdupq_n_u32(0); 8]));
								v172 = v180;
								break 'b26;
							} else {
								v172 = splat64(v24 as u64);
								break 'b26;
							}
						} else {
							v172 = splat64(v24 as u64);
							break 'b26;
						}
					}
					v175 = bsl_r(v144, (lo::<8, 16>(and_r(v172, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v159 = v175;
					break 'b23;
				} else {
					v159 = splat(0u32 as u32);
					break 'b23;
				}
			}
			'b31: {
				v161 = add_r(v110, mul_r(splat(2u32 as u32), v141));
				v163 = clt_r(v161, v123);
				v164 = bic_r(v69, v163);
				v165 = bsl_r(v164, v123, v161);
				v166 = cat_w(v85, R([vdupq_n_u32(0); 8]));
				v168 = add64(v166, cat_w(v165, R([vdupq_n_u32(0); 8])));
				if v70 {
					if v70 {
						v198 = lda_u16(add64(v34, v168), v69);
						v199 = cat_w(v198, R([vdupq_n_u32(0); 8]));
						v185 = v199;
						break 'b31;
					} else {
						v185 = splat64(v24 as u64);
						break 'b31;
					}
				} else {
					v185 = splat64(v24 as u64);
					break 'b31;
				}
			}
			v187 = lo::<8, 16>(and_r(v185, splat64(65535u64 as u64)));
			v189 = add_r(v110, mul_r(splat(2u32 as u32), v139));
			v190 = and_r(a1, splat(255u32 as u32));
			v191 = (9259542123273814144u64 as u64);
			v194 = mul64(cat_w(v190, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v202, v203, v204) = (v69, v159, v159);
			'l32: loop {
				'b37: {
					v205 = any(&v202);
					if v205 {
						v210 = clt_r(v203, v187);
						v211 = and_r(v202, v210);
						v212 = any(&v211);
						if v212 {
							v215 = add_r(v189, v203);
							v217 = clt_r(v215, v123);
							v218 = bic_r(v211, v217);
							v224 = lda_u64(add64(v34, add64(v166, cat_w(bsl_r(v218, v123, v215), R([vdupq_n_u32(0); 8])))), v211);
							v225 = (v191 as u64);
							v226 = orr_r(v224, splat64(v225 as u64));
							v227 = v194;
							v230 = sub64(v226, and_r(v227, splat64(((!v225)) as u64)));
							v232 = and_r(mvn_r(v224), v227);
							v234 = mvn_r(eor_r(v224, v227));
							v238 = and_r(splat64(v225 as u64), orr_r(v232, and_r(v234, mvn_r(v230))));
							v239 = sub_r(v187, v203);
							v241 = cge_r(v239, splat(8u32 as u32));
							v242 = bic_r(v211, v241);
							v250 = bsl_w(v242, and_r(v238, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v239), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v238);
							v251 = { let w0 = l64(v250); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v254 = bsl_r(v211, add_r(v204, (lo::<8, 16>(v251))), v204);
							if v212 {
								v257 = add_r(v203, splat(8u32 as u32));
								(v202, v203, v204) = (v211, v257, v254);
								continue 'l32;
							} else {
								v207 = v254;
								break 'b37;
							}
						} else {
							v207 = v204;
							break 'b37;
						}
					} else {
						v207 = v204;
						break 'b37;
					}
				}
				'b42: {
					if v73 {
						v267 = splat(16u32 as u32);
						break 'b42;
					} else {
						v263 = ((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v265 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v263 as u64))) as *const u8, iota(0), 152);
						v267 = v265;
						break 'b42;
					}
				}
				'b47: {
					v269 = and_r(R(core::array::from_fn(|r| vshlq_u32(v267.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v272 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v139, splat(1u32 as u32))));
					v274 = clt_r(v272, v123);
					v275 = bic_r(v69, v274);
					v278 = add64(v166, cat_w(bsl_r(v275, v123, v272), R([vdupq_n_u32(0); 8])));
					if v70 {
						if v70 {
							v312 = lda_u16(add64(v34, v278), v69);
							v313 = cat_w(v312, R([vdupq_n_u32(0); 8]));
							v282 = v313;
							break 'b47;
						} else {
							v282 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v282 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v285 = add_r(v189, (lo::<8, 16>(and_r(v282, splat64(65535u64 as u64)))));
					v287 = add_r(v285, mul_r(v207, v269));
					v289 = clt_r(v287, v123);
					v290 = bic_r(v69, v289);
					v296 = lda_u64(add64(v34, add64(v166, cat_w(bsl_r(v290, v123, v287), R([vdupq_n_u32(0); 8])))), v69);
					v298 = cge_r(v269, splat(8u32 as u32));
					v299 = bic_r(v69, v298);
					v300 = (!0u64);
					v307 = lo::<8, 16>(and_r(v296, bsl_w(v299, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v269, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v300 as u64))));
					v308 = sub_r(v60, v65);
					if v73 {
						v323 = splat(16u32 as u32);
						break 'b50;
					} else {
						v319 = ((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v321 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v319 as u64))) as *const u8, iota(0), 152);
						v323 = v321;
						break 'b50;
					}
				}
				v327 = bsl_r(v69, add_r(add_r(v65, mul_r(v308, v323)), v307), v60);
				v76 = v327;
				break 'b5;
			}
		} else {
			v76 = v60;
			break 'b5;
		}
	}
	return v76;
}

/// `tape_parent`, called.
#[inline(never)]
unsafe extern "C" fn b7_tape_parent(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v4: R<8>;
	let mut v11: R<16>;
	let mut v13: R<16>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: R<16>;
	let mut v17: u64;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: u64;
	let mut v22: R<8>;
	let mut v23: bool;
	let mut v25: R<8>;
	let mut v26: R<16>;
	let mut v29: R<8>;
	let mut v30: R<8>;
	let mut v32: R<16>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: bool;
	let mut v70: R<8>;
	let mut v71: R<16>;
	let mut v39: R<8>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v44: R<16>;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: bool;
	let mut v72: bool;
	let mut v50: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: R<16>;
	let mut v56: R<16>;
	let mut v57: R<8>;
	let mut v58: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: R<16>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v67: R<16>;
	let mut v76: u64;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v81: bool;
	let mut v84: R<8>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v89: bool;
	let mut v92: R<8>;
	let mut v93: R<16>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v99: R<16>;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v102: bool;
	let mut v105: R<16>;
	let mut v109: R<8>;
	let mut v112: R<8>;
	let mut v113: R<8>;
	let mut v114: R<16>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v117: bool;
	let mut v106: R<16>;
	let mut v120: R<8>;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: R<16>;
	let mut v126: R<16>;
	let mut v127: R<8>;
	let mut v128: R<8>;
	let mut v130: R<8>;
	let mut v131: R<8>;
	let mut v132: R<16>;
	let mut v133: R<8>;
	let mut v134: R<8>;
	let mut v136: R<16>;
	'b5: {
		v4 = k;
		v11 = fla((fp as u64).wrapping_add(0), 152);
		cpy(at((fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v4, 152);
		v13 = ld_u64(((fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v14 = add64(v11, splat64(16u64 as u64));
		v15 = fla((fp as u64).wrapping_add(8), 152);
		v16 = ld_u64(((fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v17 = (((fp as u64).wrapping_add(8).wrapping_add(first(&v4) as u64 * 152)) as *const u64).read_unaligned();
		v19 = ceq_r(a1, splat(0u32 as u32));
		v20 = and_r(v4, v19);
		v21 = (4294967295u32 as u64);
		v22 = bic_r(v4, v20);
		v23 = any(&v22);
		if v23 {
			v25 = sub_r(a1, splat(1u32 as u32));
			v26 = b8_clif_f16_get(cx, fp.wrapping_add(13312), v22[0], v22[1], v22[2], v22[3], v22[4], v22[5], v22[6], v22[7], v13[0], v13[1], v13[2], v13[3], v13[4], v13[5], v13[6], v13[7], v13[8], v13[9], v13[10], v13[11], v13[12], v13[13], v13[14], v13[15], v14[0], v14[1], v14[2], v14[3], v14[4], v14[5], v14[6], v14[7], v14[8], v14[9], v14[10], v14[11], v14[12], v14[13], v14[14], v14[15], v17, 0u32, v25[0], v25[1], v25[2], v25[3], v25[4], v25[5], v25[6], v25[7]);
			v29 = eq64(and_r(v26, splat64(1u64 as u64)), splat64(0u64 as u64));
			v30 = and_r(v22, v29);
			v32 = bsl_w(v30, cat_w(v25, R([vdupq_n_u32(0); 8])), splat64(v21 as u64));
			v33 = orr_r(v20, v30);
			v34 = bic_r(v22, v33);
			v35 = any(&v34);
			if v35 {
				v39 = lo::<8, 16>(shr64(v26, (2u64 as u32) % 64));
				v42 = cge_r(sub_r(v39, splat(1u32 as u32)), a1);
				v43 = and_r(v34, v42);
				v44 = bsl_w(v43, splat64(v21 as u64), v32);
				v45 = orr_r(v33, v43);
				v46 = bic_r(v34, v45);
				v47 = any(&v46);
				if v47 {
					v50 = sub_r(a1, v39);
					v53 = ne64(and_r(v26, splat64(2u64 as u64)), splat64(0u64 as u64));
					v54 = and_r(v46, v53);
					v55 = cat_w(v50, R([vdupq_n_u32(0); 8]));
					v56 = bsl_w(v54, v55, v44);
					v57 = orr_r(v45, v54);
					v58 = bic_r(v46, v57);
					v60 = ceq_r(v50, splat(0u32 as u32));
					v61 = and_r(v58, v60);
					v62 = bsl_w(v61, splat64(v21 as u64), v56);
					v63 = orr_r(v57, v61);
					v64 = bic_r(v58, v63);
					v67 = bsl_w(v64, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v55), v62);
					(v70, v71) = (v4, v67);
					break 'b5;
				} else {
					(v70, v71) = (v4, v44);
					break 'b5;
				}
			} else {
				(v70, v71) = (v4, v32);
				break 'b5;
			}
		} else {
			(v70, v71) = (v4, splat64(v21 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v72 = any(&v70);
			if v72 {
				v76 = 1u64.wrapping_shl(32u64 as u32);
				v79 = ne64(and_r(v71, splat64(v76 as u64)), splat64(0u64 as u64));
				v80 = and_r(v70, v79);
				v81 = any(&v80);
				if v81 {
					'b17: {
						v84 = lo::<8, 16>(v71);
						v86 = ceq_r(v84, splat(0u32 as u32));
						v87 = and_r(v80, v86);
						v88 = bic_r(v80, v87);
						v89 = any(&v88);
						if v89 {
							v92 = sub_r(v84, splat(1u32 as u32));
							v93 = b8_clif_f16_get(cx, fp.wrapping_add(13312), v88[0], v88[1], v88[2], v88[3], v88[4], v88[5], v88[6], v88[7], v13[0], v13[1], v13[2], v13[3], v13[4], v13[5], v13[6], v13[7], v13[8], v13[9], v13[10], v13[11], v13[12], v13[13], v13[14], v13[15], v14[0], v14[1], v14[2], v14[3], v14[4], v14[5], v14[6], v14[7], v14[8], v14[9], v14[10], v14[11], v14[12], v14[13], v14[14], v14[15], v17, 0u32, v92[0], v92[1], v92[2], v92[3], v92[4], v92[5], v92[6], v92[7]);
							v96 = eq64(and_r(v93, splat64(1u64 as u64)), splat64(0u64 as u64));
							v97 = and_r(v88, v96);
							v99 = bsl_w(v97, cat_w(v92, R([vdupq_n_u32(0); 8])), splat64(v21 as u64));
							v100 = orr_r(v87, v97);
							v101 = bic_r(v88, v100);
							v102 = any(&v101);
							if v102 {
								v109 = lo::<8, 16>(shr64(v93, (2u64 as u32) % 64));
								v112 = cge_r(sub_r(v109, splat(1u32 as u32)), v84);
								v113 = and_r(v101, v112);
								v114 = bsl_w(v113, splat64(v21 as u64), v99);
								v115 = orr_r(v100, v113);
								v116 = bic_r(v101, v115);
								v117 = any(&v116);
								if v117 {
									v120 = sub_r(v84, v109);
									v123 = ne64(and_r(v93, splat64(2u64 as u64)), splat64(0u64 as u64));
									v124 = and_r(v116, v123);
									v125 = cat_w(v120, R([vdupq_n_u32(0); 8]));
									v126 = bsl_w(v124, v125, v114);
									v127 = orr_r(v115, v124);
									v128 = bic_r(v116, v127);
									v130 = ceq_r(v120, splat(0u32 as u32));
									v131 = and_r(v128, v130);
									v132 = bsl_w(v131, splat64(v21 as u64), v126);
									v133 = orr_r(v127, v131);
									v134 = bic_r(v128, v133);
									v136 = bsl_w(v134, orr_r(splat64(v76 as u64), v125), v132);
									v105 = v136;
									break 'b17;
								} else {
									v105 = v114;
									break 'b17;
								}
							} else {
								v105 = v99;
								break 'b17;
							}
						} else {
							v105 = splat64(v21 as u64);
							break 'b17;
						}
					}
					v106 = bsl_w(v80, v105, v71);
					(v70, v71) = (v80, v106);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		return (lo::<8, 16>(v71));
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b8_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t, a1_8: uint32x4_t, a1_9: uint32x4_t, a1_10: uint32x4_t, a1_11: uint32x4_t, a1_12: uint32x4_t, a1_13: uint32x4_t, a1_14: uint32x4_t, a1_15: uint32x4_t, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7, a1_8, a1_9, a1_10, a1_11, a1_12, a1_13, a1_14, a1_15]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3, a4_4, a4_5, a4_6, a4_7]);
	let mut v10: R<8>;
	let mut v26: u64;
	let mut v37: R<8>;
	let mut v38: u32;
	let mut v40: R<8>;
	let mut v41: u32;
	let mut v42: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v73: R<8>;
	let mut v62: R<8>;
	let mut v64: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v70: u32;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: u64;
	let mut v82: R<16>;
	let mut v84: R<8>;
	let mut v85: R<16>;
	let mut v92: R<16>;
	let mut v95: R<16>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: bool;
	let mut v109: R<8>;
	let mut v107: R<8>;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: bool;
	let mut v121: R<16>;
	let mut v111: R<8>;
	let mut v131: R<8>;
	let mut v129: R<8>;
	let mut v132: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v144: R<8>;
	let mut v142: R<8>;
	let mut v145: R<8>;
	let mut v146: R<16>;
	let mut v148: R<16>;
	let mut v152: R<8>;
	let mut v153: R<16>;
	let mut v156: R<16>;
	let mut v158: u64;
	let mut v160: R<8>;
	let mut v163: R<16>;
	let mut v167: R<8>;
	let mut v168: R<16>;
	let mut v171: R<16>;
	let mut v173: R<8>;
	let mut v175: bool;
	let mut v184: R<8>;
	let mut v182: R<8>;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v193: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: bool;
	let mut v201: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<16>;
	let mut v208: R<16>;
	let mut v211: R<8>;
	let mut v224: R<16>;
	let mut v213: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<16>;
	let mut v220: R<16>;
	let mut v231: R<8>;
	let mut v232: R<16>;
	let mut v227: R<8>;
	let mut v237: R<16>;
	let mut v250: R<8>;
	let mut v251: R<16>;
	let mut v239: R<8>;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v243: u64;
	let mut v246: R<16>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: bool;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: bool;
	let mut v259: R<8>;
	let mut v267: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v276: R<16>;
	let mut v277: u64;
	let mut v278: R<16>;
	let mut v279: R<16>;
	let mut v282: R<16>;
	let mut v284: R<16>;
	let mut v286: R<16>;
	let mut v290: R<16>;
	let mut v291: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v302: R<16>;
	let mut v303: R<16>;
	let mut v306: R<8>;
	let mut v309: R<8>;
	let mut v319: R<8>;
	let mut v317: R<8>;
	let mut v321: u32;
	let mut v323: R<8>;
	let mut v326: R<8>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v332: R<16>;
	let mut v336: R<16>;
	let mut v363: R<8>;
	let mut v364: R<16>;
	let mut v339: R<8>;
	let mut v341: R<8>;
	let mut v343: R<8>;
	let mut v344: R<8>;
	let mut v350: R<16>;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v359: R<16>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v38 = 4u32.wrapping_mul(a3);
		v40 = and_r(R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-(((v38 as u32) % 32) as i32))))), splat(15u32 as u32));
		v41 = 1u32.wrapping_add(a3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v47 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v48 = mul_r(v42, v47);
		v53 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v54 = add_r(v48, v53);
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
				v64 = sub_r(v62, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v109 = splat(16u32 as u32);
					break 'b8;
				} else {
					v107 = lda_u32(add64(a1, splat64((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
					v109 = v107;
					break 'b8;
				}
			}
			v111 = add_r(v54, mul_r(v68, v109));
			v73 = v111;
			break 'b3;
		}
	}
	'b11: {
		v75 = cge_r(v40, splat(8u32 as u32));
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = bsl_w(v76, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v40, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64));
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), v40);
		v85 = cat_w(v73, R([vdupq_n_u32(0); 8]));
		v92 = lda_u64(add64(a0, add64(v85, cat_w(v84, R([vdupq_n_u32(0); 8])))), v10);
		v95 = and_r(v92, v82);
		v97 = eq64(v95, v82);
		v98 = and_r(v10, v97);
		v99 = bic_r(v10, v97);
		v100 = any(&v98);
		if v100 {
			'b12: {
				v114 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v115 = 44u32.wrapping_add(v114);
				v116 = (v115 == 12u32);
				v118 = v116;
				if v118 {
					v131 = splat(16u32 as u32);
					break 'b12;
				} else {
					v129 = lda_u32(add64(a1, splat64((((v115.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v131 = v129;
					break 'b12;
				}
			}
			'b15: {
				v132 = 60u32.wrapping_add(v114);
				v133 = (v132 == 12u32);
				v135 = v133;
				if v135 {
					v144 = splat(16u32 as u32);
					break 'b15;
				} else {
					v142 = lda_u32(add64(a1, splat64((((v132.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v144 = v142;
					break 'b15;
				}
			}
			'b18: {
				v145 = mul_r(v42, splat(4u32 as u32));
				v146 = cat_w(v144, R([vdupq_n_u32(0); 8]));
				v148 = add64(v146, cat_w(v145, R([vdupq_n_u32(0); 8])));
				if v100 {
					v152 = lda_u32(add64(a0, v148), v98);
					v153 = cat_w(v152, R([vdupq_n_u32(0); 8]));
					v156 = v153;
					break 'b18;
				} else {
					v156 = splat64(v26 as u64);
					break 'b18;
				}
			}
			'b21: {
				v158 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v160 = lo::<8, 16>(and_r(v156, splat64(v158 as u64)));
				v163 = add64(v146, cat_w(add_r(v145, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v100 {
					v167 = lda_u32(add64(a0, v163), v98);
					v168 = cat_w(v167, R([vdupq_n_u32(0); 8]));
					v171 = v168;
					break 'b21;
				} else {
					v171 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v173 = lo::<8, 16>(and_r(v171, splat64(v158 as u64)));
				v175 = false;
				if v175 {
					v184 = splat(16u32 as u32);
					break 'b24;
				} else {
					v182 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v184 = v182;
					break 'b24;
				}
			}
			'b29: {
				v187 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v184, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v145);
				v189 = clt_r(splat(4u32 as u32), v187);
				v190 = bic_r(v98, v189);
				v191 = bsl_r(v190, v187, splat(4u32 as u32));
				v193 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v195 = ceq_r(v193, splat(0u32 as u32));
				v196 = bic_r(v98, v195);
				v197 = any(&v196);
				if v197 {
					'b32: {
						v201 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v193, splat(1u32 as u32))));
						v203 = clt_r(v201, v173);
						v204 = bic_r(v196, v203);
						v205 = bsl_r(v204, v173, v201);
						v206 = cat_w(v131, R([vdupq_n_u32(0); 8]));
						v208 = add64(v206, cat_w(v205, R([vdupq_n_u32(0); 8])));
						if v197 {
							if v197 {
								v231 = lda_u16(add64(a0, v208), v196);
								v232 = cat_w(v231, R([vdupq_n_u32(0); 8]));
								v224 = v232;
								break 'b32;
							} else {
								v224 = splat64(v26 as u64);
								break 'b32;
							}
						} else {
							v224 = splat64(v26 as u64);
							break 'b32;
						}
					}
					v227 = bsl_r(v196, (lo::<8, 16>(and_r(v224, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v211 = v227;
					break 'b29;
				} else {
					v211 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = add_r(v160, mul_r(splat(2u32 as u32), v193));
				v215 = clt_r(v213, v173);
				v216 = bic_r(v98, v215);
				v217 = bsl_r(v216, v173, v213);
				v218 = cat_w(v131, R([vdupq_n_u32(0); 8]));
				v220 = add64(v218, cat_w(v217, R([vdupq_n_u32(0); 8])));
				if v100 {
					if v100 {
						v250 = lda_u16(add64(a0, v220), v98);
						v251 = cat_w(v250, R([vdupq_n_u32(0); 8]));
						v237 = v251;
						break 'b37;
					} else {
						v237 = splat64(v26 as u64);
						break 'b37;
					}
				} else {
					v237 = splat64(v26 as u64);
					break 'b37;
				}
			}
			v239 = lo::<8, 16>(and_r(v237, splat64(65535u64 as u64)));
			v241 = add_r(v160, mul_r(splat(2u32 as u32), v191));
			v242 = and_r(a4, splat(255u32 as u32));
			v243 = (9259542123273814144u64 as u64);
			v246 = mul64(cat_w(v242, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v254, v255, v256) = (v98, v211, v211);
			'l38: loop {
				'b43: {
					v257 = any(&v254);
					if v257 {
						v262 = clt_r(v255, v239);
						v263 = and_r(v254, v262);
						v264 = any(&v263);
						if v264 {
							v267 = add_r(v241, v255);
							v269 = clt_r(v267, v173);
							v270 = bic_r(v263, v269);
							v276 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v270, v173, v267), R([vdupq_n_u32(0); 8])))), v263);
							v277 = (v243 as u64);
							v278 = orr_r(v276, splat64(v277 as u64));
							v279 = v246;
							v282 = sub64(v278, and_r(v279, splat64(((!v277)) as u64)));
							v284 = and_r(mvn_r(v276), v279);
							v286 = mvn_r(eor_r(v276, v279));
							v290 = and_r(splat64(v277 as u64), orr_r(v284, and_r(v286, mvn_r(v282))));
							v291 = sub_r(v239, v255);
							v293 = cge_r(v291, splat(8u32 as u32));
							v294 = bic_r(v263, v293);
							v302 = bsl_w(v294, and_r(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v291), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v290);
							v303 = { let w0 = l64(v302); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v306 = bsl_r(v263, add_r(v256, (lo::<8, 16>(v303))), v256);
							if v264 {
								v309 = add_r(v255, splat(8u32 as u32));
								(v254, v255, v256) = (v263, v309, v306);
								continue 'l38;
							} else {
								v259 = v306;
								break 'b43;
							}
						} else {
							v259 = v256;
							break 'b43;
						}
					} else {
						v259 = v256;
						break 'b43;
					}
				}
				'b48: {
					if v175 {
						v319 = splat(16u32 as u32);
						break 'b48;
					} else {
						v317 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
						v319 = v317;
						break 'b48;
					}
				}
				'b53: {
					v321 = (v114.wrapping_add(16u32) & 31u32);
					v323 = and_r(R(core::array::from_fn(|r| vshlq_u32(v319.0[r], vdupq_n_s32(-(((v321 as u32) % 32) as i32))))), splat(15u32 as u32));
					v326 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v191, splat(1u32 as u32))));
					v328 = clt_r(v326, v173);
					v329 = bic_r(v98, v328);
					v332 = add64(v218, cat_w(bsl_r(v329, v173, v326), R([vdupq_n_u32(0); 8])));
					if v100 {
						if v100 {
							v363 = lda_u16(add64(a0, v332), v98);
							v364 = cat_w(v363, R([vdupq_n_u32(0); 8]));
							v336 = v364;
							break 'b53;
						} else {
							v336 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v336 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v339 = add_r(v241, (lo::<8, 16>(and_r(v336, splat64(65535u64 as u64)))));
				v341 = add_r(v339, mul_r(v259, v323));
				v343 = clt_r(v341, v173);
				v344 = bic_r(v98, v343);
				v350 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v344, v173, v341), R([vdupq_n_u32(0); 8])))), v98);
				v352 = cge_r(v323, splat(8u32 as u32));
				v353 = bic_r(v98, v352);
				v359 = and_r(v350, bsl_w(v353, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v323, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64)));
				v121 = v359;
				break 'b11;
			}
		} else {
			v121 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v99, v95, v121);
}

/// `tape_code`, called.
#[inline(never)]
unsafe extern "C" fn b9_tape_code(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v5: R<16>;
	let mut v7: R<8>;
	let mut v10: R<16>;
	let mut v11: R<8>;
	v0 = k;
	v5 = lda_u64(a0, v0);
	v7 = lda_u32(add64(a0, splat64(100u64 as u64)), v0);
	v10 = add64(v5, sx64(v7));
	v11 = b6_tape_number(cx, fp.wrapping_add(5632), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0[0], a0[1], a0[2], a0[3], a0[4], a0[5], a0[6], a0[7], a0[8], a0[9], a0[10], a0[11], a0[12], a0[13], a0[14], a0[15], a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
	return add64(v10, mul64(cat_w(v11, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
}

/// `tape_siblings_end`, called.
#[inline(never)]
unsafe extern "C" fn b10_tape_siblings_end(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v5: R<8>;
	let mut v7: R<8>;
	let mut v8: R<8>;
	let mut v9: bool;
	let mut v11: R<8>;
	let mut v12: R<8>;
	let mut v15: R<8>;
	'b3: {
		v0 = k;
		v5 = b7_tape_parent(cx, fp.wrapping_add(6144), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0[0], a0[1], a0[2], a0[3], a0[4], a0[5], a0[6], a0[7], a0[8], a0[9], a0[10], a0[11], a0[12], a0[13], a0[14], a0[15], a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v7 = ceq_r(v5, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b3_tape_end_of(cx, fp.wrapping_add(6144), v8[0], v8[1], v8[2], v8[3], v8[4], v8[5], v8[6], v8[7], a0[0], a0[1], a0[2], a0[3], a0[4], a0[5], a0[6], a0[7], a0[8], a0[9], a0[10], a0[11], a0[12], a0[13], a0[14], a0[15], v5[0], v5[1], v5[2], v5[3], v5[4], v5[5], v5[6], v5[7]);
			v12 = bsl_r(v8, v11, splat(0u32 as u32));
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v15;
}

/// `tape_flags`, called.
#[inline(never)]
unsafe extern "C" fn b11_tape_flags(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v4: R<16>;
	let mut v6: R<8>;
	v0 = k;
	v4 = b9_tape_code(cx, fp.wrapping_add(5632), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0[0], a0[1], a0[2], a0[3], a0[4], a0[5], a0[6], a0[7], a0[8], a0[9], a0[10], a0[11], a0[12], a0[13], a0[14], a0[15], a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
	v6 = lda_u8(add64(v4, splat64(4u64 as u64)), v0);
	return v6;
}

/// `clif_tape_size`, called.
#[inline(never)]
unsafe extern "C" fn b12_clif_tape_size(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v2: R<8>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = b13_clif_f16_get(cx, fp.wrapping_add(5120), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b13_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v10: R<8>;
	let mut v26: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v73: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: u32;
	let mut v70: u32;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: u64;
	let mut v92: u64;
	let mut v95: u64;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: bool;
	let mut v109: u32;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v120: u64;
	let mut v111: u32;
	let mut v130: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v142: u32;
	let mut v140: u32;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: bool;
	let mut v181: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: u32;
	let mut v190: u32;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: bool;
	let mut v198: u32;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u64;
	let mut v208: u32;
	let mut v221: u64;
	let mut v210: u32;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u64;
	let mut v228: u16;
	let mut v229: u64;
	let mut v224: u32;
	let mut v234: u64;
	let mut v247: u16;
	let mut v248: u64;
	let mut v236: u32;
	let mut v238: u32;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: u64;
	let mut v251: R<8>;
	let mut v252: u32;
	let mut v253: u32;
	let mut v254: bool;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: bool;
	let mut v256: u32;
	let mut v264: u32;
	let mut v266: R<8>;
	let mut v267: R<8>;
	let mut v273: u64;
	let mut v274: u64;
	let mut v275: u64;
	let mut v276: u64;
	let mut v279: u64;
	let mut v281: u64;
	let mut v283: u64;
	let mut v287: u64;
	let mut v288: u32;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v300: u64;
	let mut v303: u32;
	let mut v306: u32;
	let mut v316: u32;
	let mut v314: u32;
	let mut v320: u32;
	let mut v323: u32;
	let mut v325: R<8>;
	let mut v326: R<8>;
	let mut v329: u64;
	let mut v333: u64;
	let mut v360: u16;
	let mut v361: u64;
	let mut v336: u32;
	let mut v338: u32;
	let mut v340: R<8>;
	let mut v341: R<8>;
	let mut v347: u64;
	let mut v349: R<8>;
	let mut v350: R<8>;
	let mut v356: u64;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v37.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v41 = 1u32.wrapping_add(a3);
		v42 = a4.wrapping_shr(10u32 as u32);
		v47 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v48 = v42.wrapping_mul(v47);
		v53 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v54 = v48.wrapping_add(v53);
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v64 = v62.wrapping_sub(v42.wrapping_shl(10u32 as u32));
				v66 = splat(if ((v64 < 1024u32)) { u32::MAX } else { 0 });
				v67 = bic_r(v10, v66);
				v68 = if any(&v67) { 1024u32 } else { v64 };
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v109 = 16u32;
					break 'b8;
				} else {
					v107 = (((a1.wrapping_add((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = v107;
					break 'b8;
				}
			}
			v111 = v54.wrapping_add(v68.wrapping_mul(v109));
			v73 = v111;
			break 'b3;
		}
	}
	'b11: {
		v75 = splat(if ((v40 >= 8u32)) { u32::MAX } else { 0 });
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = if any(&v76) { 1u64.wrapping_shl(((v40.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v77 };
		v84 = ((a4 & 1023u32)).wrapping_mul(v40);
		v85 = (v73 as u64);
		v92 = (((a0.wrapping_add(((((((v85.wrapping_add(((v84 as u64))) as u64)) as u64)) as u64))) as u64)) as *const u64).read_unaligned();
		v95 = (((((v92 as u64)) as u64)) & v82);
		v97 = splat(if ((v95 == v82)) { u32::MAX } else { 0 });
		v98 = and_r(v10, v97);
		v99 = bic_r(v10, v97);
		v100 = any(&v98);
		if v100 {
			'b12: {
				v114 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v115 = 44u32.wrapping_add(v114);
				if (if any(&v98) { ((v115 == 12u32)) } else { true }) {
					v130 = 16u32;
					break 'b12;
				} else {
					v128 = (((a1.wrapping_add((((v115.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = v128;
					break 'b12;
				}
			}
			'b15: {
				v131 = 60u32.wrapping_add(v114);
				if (if any(&v98) { ((v131 == 12u32)) } else { true }) {
					v142 = 16u32;
					break 'b15;
				} else {
					v140 = (((a1.wrapping_add((((v131.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v142 = v140;
					break 'b15;
				}
			}
			'b18: {
				v143 = v42.wrapping_mul(4u32);
				v144 = (v142 as u64);
				v146 = v144.wrapping_add(((v143 as u64)));
				if v100 {
					v150 = (((a0.wrapping_add(((v146 as u64))) as u64)) as *const u32).read_unaligned();
					v151 = (v150 as u64);
					v154 = v151;
					break 'b18;
				} else {
					v154 = v26;
					break 'b18;
				}
			}
			'b21: {
				v156 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v158 = (((v154 & v156)) as u32);
				v161 = v144.wrapping_add(((v143.wrapping_add(4u32) as u64)));
				if v100 {
					v165 = (((a0.wrapping_add(((v161 as u64))) as u64)) as *const u32).read_unaligned();
					v166 = (v165 as u64);
					v169 = v166;
					break 'b21;
				} else {
					v169 = v26;
					break 'b21;
				}
			}
			'b24: {
				v171 = (((v169 & v156)) as u32);
				v172 = if any(&v98) { false } else { true };
				if v172 {
					v181 = 16u32;
					break 'b24;
				} else {
					v179 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v181 = v179;
					break 'b24;
				}
			}
			'b29: {
				v184 = v181.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v143);
				v186 = splat(if ((4u32 < v184)) { u32::MAX } else { 0 });
				v187 = bic_r(v98, v186);
				v188 = if any(&v187) { v184 } else { 4u32 };
				v190 = (a4.wrapping_shr(8u32 as u32) & 3u32);
				v192 = splat(if ((v190 == 0u32)) { u32::MAX } else { 0 });
				v193 = bic_r(v98, v192);
				v194 = any(&v193);
				if v194 {
					'b32: {
						v198 = v158.wrapping_add(2u32.wrapping_mul(v190.wrapping_sub(1u32)));
						v200 = splat(if ((v198 < v171)) { u32::MAX } else { 0 });
						v201 = bic_r(v193, v200);
						v202 = if any(&v201) { v171 } else { v198 };
						v203 = (v130 as u64);
						v205 = v203.wrapping_add(((v202 as u64)));
						if v194 {
							if v194 {
								v228 = (((a0.wrapping_add(((v205 as u64))) as u64)) as *const u16).read_unaligned();
								v229 = (v228 as u64);
								v221 = v229;
								break 'b32;
							} else {
								v221 = v26;
								break 'b32;
							}
						} else {
							v221 = v26;
							break 'b32;
						}
					}
					v224 = if any(&v193) { ((((v221 & 65535u64)) as u32)) } else { 0u32 };
					v208 = v224;
					break 'b29;
				} else {
					v208 = 0u32;
					break 'b29;
				}
			}
			'b37: {
				v210 = v158.wrapping_add(2u32.wrapping_mul(v190));
				v212 = splat(if ((v210 < v171)) { u32::MAX } else { 0 });
				v213 = bic_r(v98, v212);
				v214 = if any(&v213) { v171 } else { v210 };
				v215 = (v130 as u64);
				v217 = v215.wrapping_add(((v214 as u64)));
				if v100 {
					if v100 {
						v247 = (((a0.wrapping_add(((v217 as u64))) as u64)) as *const u16).read_unaligned();
						v248 = (v247 as u64);
						v234 = v248;
						break 'b37;
					} else {
						v234 = v26;
						break 'b37;
					}
				} else {
					v234 = v26;
					break 'b37;
				}
			}
			v236 = (((v234 & 65535u64)) as u32);
			v238 = v158.wrapping_add(2u32.wrapping_mul(v188));
			v239 = (a4 & 255u32);
			v240 = (9259542123273814144u64 as u64);
			v243 = ((((v239 as u64)).wrapping_mul(72340172838076673u64)) as u64);
			(v251, v252, v253) = (v98, v208, v208);
			'l38: loop {
				'b43: {
					v254 = any(&v251);
					if v254 {
						v259 = splat(if ((v252 < v236)) { u32::MAX } else { 0 });
						v260 = and_r(v251, v259);
						v261 = any(&v260);
						if v261 {
							v264 = v238.wrapping_add(v252);
							v266 = splat(if ((v264 < v171)) { u32::MAX } else { 0 });
							v267 = bic_r(v260, v266);
							v273 = (((a0.wrapping_add(((v215.wrapping_add((((if any(&v267) { v171 } else { v264 }) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
							v274 = (v240 as u64);
							v275 = (v273 | v274);
							v276 = (v243 as u64);
							v279 = v275.wrapping_sub(((v276 & ((!v274)))));
							v281 = (((!v273)) & v276);
							v283 = (!((v273 ^ v276)));
							v287 = (v274 & ((v281 | ((v283 & ((!v279)))))));
							v288 = v236.wrapping_sub(v252);
							v290 = splat(if ((v288 >= 8u32)) { u32::MAX } else { 0 });
							v291 = bic_r(v260, v290);
							v300 = ((((((if any(&v291) { ((v287 & 1u64.wrapping_shl(((8u32.wrapping_mul(v288) as u64)) as u32).wrapping_sub(1u64))) } else { v287 }) as u64)) as u64)).count_ones() as u64);
							v303 = if any(&v260) { v253.wrapping_add(((v300 as u32))) } else { v253 };
							if v261 {
								v306 = v252.wrapping_add(8u32);
								(v251, v252, v253) = (v260, v306, v303);
								continue 'l38;
							} else {
								v256 = v303;
								break 'b43;
							}
						} else {
							v256 = v253;
							break 'b43;
						}
					} else {
						v256 = v253;
						break 'b43;
					}
				}
				'b48: {
					if v172 {
						v316 = 16u32;
						break 'b48;
					} else {
						v314 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v316 = v314;
						break 'b48;
					}
				}
				'b53: {
					v320 = (v316.wrapping_shr(((v114.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v323 = v158.wrapping_add(2u32.wrapping_mul(v188.wrapping_sub(1u32)));
					v325 = splat(if ((v323 < v171)) { u32::MAX } else { 0 });
					v326 = bic_r(v98, v325);
					v329 = v215.wrapping_add((((if any(&v326) { v171 } else { v323 }) as u64)));
					if v100 {
						if v100 {
							v360 = (((a0.wrapping_add(((v329 as u64))) as u64)) as *const u16).read_unaligned();
							v361 = (v360 as u64);
							v333 = v361;
							break 'b53;
						} else {
							v333 = v26;
							break 'b53;
						}
					} else {
						v333 = v26;
						break 'b53;
					}
				}
				v336 = v238.wrapping_add(((((v333 & 65535u64)) as u32)));
				v338 = v336.wrapping_add(v256.wrapping_mul(v320));
				v340 = splat(if ((v338 < v171)) { u32::MAX } else { 0 });
				v341 = bic_r(v98, v340);
				v347 = (((a0.wrapping_add(((v215.wrapping_add((((if any(&v341) { v171 } else { v338 }) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
				v349 = splat(if ((v320 >= 8u32)) { u32::MAX } else { 0 });
				v350 = bic_r(v98, v349);
				v356 = (v347 & (if any(&v350) { 1u64.wrapping_shl(((v320.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v77 }));
				v120 = v356;
				break 'b11;
			}
		} else {
			v120 = v26;
			break 'b11;
		}
	}
	return (if any(&v99) { v95 } else { v120 });
}

/// `label_leaves`'s chunk of some lanes.
unsafe fn b0_label_leaves_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v8: R<8>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v27: R<8>;
	let mut v44: u64;
	let mut v56: bool;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: R<8>;
	let mut v94: u64;
	let mut v95: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v83: u32;
	let mut v88: u32;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: bool;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: bool;
	let mut v167: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v147: R<16>;
	let mut v149: R<8>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: u32;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: bool;
	let mut v184: u64;
	let mut v185: u64;
	let mut v187: u32;
	let mut v189: u64;
	let mut v192: R<8>;
	let mut v193: u64;
	let mut v194: R<8>;
	let mut v197: R<16>;
	let mut v201: R<16>;
	let mut v199: bool;
	let mut v202: R<8>;
	let mut v204: R<16>;
	let mut v206: u64;
	let mut v207: R<16>;
	let mut v210: R<16>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v221: R<8>;
	let mut v223: R<8>;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v226: bool;
	let mut v228: u64;
	let mut v230: u32;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v234: bool;
	let mut v431: R<8>;
	let mut v433: R<8>;
	let mut v434: R<8>;
	let mut v436: R<8>;
	let mut v437: R<8>;
	let mut v438: R<8>;
	let mut v439: R<8>;
	let mut v440: bool;
	let mut v238: u64;
	let mut v239: u64;
	let mut v241: u32;
	let mut v244: R<16>;
	let mut v245: R<8>;
	let mut v248: R<8>;
	let mut v249: R<16>;
	let mut v443: R<8>;
	let mut v445: R<8>;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v250: R<8>;
	let mut v253: R<16>;
	let mut v255: bool;
	let mut v450: R<8>;
	let mut v451: u32;
	let mut v452: R<8>;
	let mut v257: u64;
	let mut v259: u32;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: bool;
	let mut v453: bool;
	let mut v267: u64;
	let mut v268: u64;
	let mut v270: u32;
	let mut v273: R<16>;
	let mut v274: R<8>;
	let mut v277: R<8>;
	let mut v278: R<16>;
	let mut v462: R<8>;
	let mut v463: u32;
	let mut v279: R<8>;
	let mut v464: R<16>;
	let mut v466: u64;
	let mut v773: u64;
	let mut v469: R<8>;
	let mut v470: bool;
	let mut v472: R<8>;
	let mut v484: R<8>;
	let mut v485: u32;
	let mut v486: R<8>;
	let mut v282: R<16>;
	let mut v284: bool;
	let mut v476: u32;
	let mut v487: bool;
	let mut v286: u64;
	let mut v288: u32;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: bool;
	let mut v494: R<8>;
	let mut v495: R<8>;
	let mut v496: bool;
	let mut v489: R<8>;
	let mut v296: u64;
	let mut v297: u64;
	let mut v299: u32;
	let mut v302: R<16>;
	let mut v303: R<8>;
	let mut v306: R<8>;
	let mut v307: R<16>;
	let mut v499: R<8>;
	let mut v500: R<16>;
	let mut v490: R<8>;
	let mut v491: bool;
	let mut v308: R<8>;
	let mut v503: R<8>;
	let mut v504: u32;
	let mut v505: R<8>;
	let mut v509: R<8>;
	let mut v311: R<16>;
	let mut v313: bool;
	let mut v506: u32;
	let mut v510: R<8>;
	let mut v511: bool;
	let mut v740: i32;
	let mut v460: bool;
	let mut v315: u64;
	let mut v317: u32;
	let mut v319: R<8>;
	let mut v320: R<8>;
	let mut v321: bool;
	let mut v516: bool;
	let mut v716: u32;
	let mut v721: u32;
	let mut v764: u32;
	let mut v325: u64;
	let mut v326: u64;
	let mut v328: u32;
	let mut v331: R<16>;
	let mut v332: R<8>;
	let mut v335: R<8>;
	let mut v336: R<16>;
	let mut v521: u32;
	let mut v522: u32;
	let mut v523: u32;
	let mut v527: R<8>;
	let mut v723: u32;
	let mut v725: R<8>;
	let mut v728: R<16>;
	let mut v729: R<16>;
	let mut v731: u64;
	let mut v777: u64;
	let mut v733: R<8>;
	let mut v337: R<8>;
	let mut v531: R<8>;
	let mut v534: R<8>;
	let mut v538: R<8>;
	let mut v539: R<8>;
	let mut v528: R<8>;
	let mut v529: bool;
	let mut v746: u32;
	let mut v340: R<16>;
	let mut v342: bool;
	let mut v540: bool;
	let mut v543: R<8>;
	let mut v546: R<8>;
	let mut v708: u32;
	let mut v749: bool;
	let mut v344: u64;
	let mut v346: u32;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v350: bool;
	let mut v697: R<16>;
	let mut v699: u64;
	let mut v775: u64;
	let mut v700: R<16>;
	let mut v702: R<8>;
	let mut v703: R<8>;
	let mut v550: u32;
	let mut v551: u32;
	let mut v552: R<16>;
	let mut v553: R<8>;
	let mut v556: R<8>;
	let mut v557: R<8>;
	let mut v558: R<8>;
	let mut v559: R<8>;
	let mut v564: R<8>;
	let mut v754: R<8>;
	let mut v757: R<8>;
	let mut v354: u64;
	let mut v355: u64;
	let mut v357: u32;
	let mut v360: R<16>;
	let mut v361: R<8>;
	let mut v364: R<8>;
	let mut v365: R<16>;
	let mut v568: R<8>;
	let mut v570: R<8>;
	let mut v759: i32;
	let mut v366: R<8>;
	let mut v574: R<8>;
	let mut v575: R<8>;
	let mut v576: R<8>;
	let mut v580: R<8>;
	let mut v581: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v369: R<16>;
	let mut v371: bool;
	let mut v584: bool;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v616: R<8>;
	let mut v617: R<8>;
	let mut v618: R<8>;
	let mut v619: R<8>;
	let mut v373: u64;
	let mut v375: u32;
	let mut v377: R<8>;
	let mut v378: R<8>;
	let mut v379: bool;
	let mut v590: R<8>;
	let mut v591: R<8>;
	let mut v592: bool;
	let mut v586: R<8>;
	let mut v620: bool;
	let mut v646: R<8>;
	let mut v648: R<8>;
	let mut v650: R<8>;
	let mut v652: R<8>;
	let mut v653: u32;
	let mut v654: R<8>;
	let mut v655: R<8>;
	let mut v383: u64;
	let mut v384: u64;
	let mut v386: u32;
	let mut v389: R<16>;
	let mut v390: R<8>;
	let mut v393: R<8>;
	let mut v394: R<16>;
	let mut v595: R<8>;
	let mut v598: R<8>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: bool;
	let mut v587: R<8>;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v628: bool;
	let mut v622: R<8>;
	let mut v656: bool;
	let mut v395: R<8>;
	let mut v607: R<8>;
	let mut v631: R<8>;
	let mut v634: R<8>;
	let mut v635: R<8>;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: bool;
	let mut v623: R<8>;
	let mut v662: R<8>;
	let mut v665: R<8>;
	let mut v666: R<8>;
	let mut v667: bool;
	let mut v658: R<8>;
	let mut v398: R<16>;
	let mut v400: bool;
	let mut v643: R<8>;
	let mut v670: R<16>;
	let mut v673: R<16>;
	let mut v674: R<8>;
	let mut v677: R<8>;
	let mut v678: R<8>;
	let mut v679: R<8>;
	let mut v680: R<8>;
	let mut v681: R<8>;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v688: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v691: bool;
	let mut v659: R<8>;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: R<8>;
	let mut v407: R<8>;
	let mut v408: bool;
	let mut v694: u32;
	let mut v412: u64;
	let mut v413: u64;
	let mut v415: u32;
	let mut v418: R<16>;
	let mut v419: R<8>;
	let mut v422: R<8>;
	let mut v423: R<16>;
	let mut v424: R<8>;
	let mut v427: R<16>;
	let mut v429: R<16>;
	'b5: {
		v8 = k;
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v27 = R([vdupq_n_u32(0); 8]);
		v44 = 0u64;
		v56 = false;
		v58 = (((v12.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v12.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v12.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v22 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v22.wrapping_add((((v23 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v22.wrapping_add((((v23.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v22.wrapping_add((((v23.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v83 >= v88)) {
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
	v93 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v94 = (fp as u64).wrapping_add(11776);
	v95 = (fp as u64).wrapping_add(44544);
	(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v13);
	(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v14);
	(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v15);
	(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v95.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v95.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v95.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v95.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v21);
	v114 = (fp as u64).wrapping_add(16896);
	v116 = (fp as u64).wrapping_add(39936);
	v118 = (fp as u64).wrapping_add(42752);
	core::ptr::copy((v95 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v122 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	v126 = v9.wrapping_add(((((v122 & ((!63u64)))) as u64)));
	v127 = (fp as u64).wrapping_add(45568);
	v128 = v127.wrapping_add(0u64);
	v129 = v118.wrapping_add(0u64);
	core::ptr::copy((v129 as u64) as *const u8, (v128 as u64) as *mut u8, 72);
	(((v127.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v126);
	v133 = (fp as u64).wrapping_add(14336);
	core::ptr::copy((v127 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v140, v141, v142) = (v8, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v143 = any(&v140);
				if v143 {
					v161 = cgt_r(sub_r(v141, v142), splat(1u32 as u32));
					v162 = and_r(v140, v161);
					v163 = any(&v162);
					if v163 {
						v167 = R(core::array::from_fn(|r| vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1))));
						v172 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v162, v167), 136);
						v173 = R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-5))));
						v177 = cle_r(add_r(v173, mul_r(splat(2u32 as u32), v167)), v93);
						v178 = and_r(v162, v177);
						v179 = bic_r(v162, v177);
						v180 = bsl_r(v178, v167, v142);
						v181 = bsl_r(v179, v167, v141);
						(v140, v141, v142) = (v162, v181, v180);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v147 = add64(splat64(v9 as u64), mul64(cat_w(v142, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
				v149 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v8, v142), 136);
				v150 = v94.wrapping_add(64u64);
				v151 = (((v150 as u64)) as *const u64).read_unaligned();
				v153 = (((v151.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v155 = ceq_r(splat(v153 as u32), v149);
				v156 = and_r(v8, v155);
				v157 = any(&v156);
				if v157 {
					v184 = (((v94 as u64)) as *const u64).read_unaligned();
					v185 = (((v150 as u64)) as *const u64).read_unaligned();
					v187 = (((v185.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v189 = v184.wrapping_sub(((v187 as u64)));
					(v192, v193) = (v156, v189);
					break 'b20;
				} else {
					(v192, v193) = (v27, v44);
					break 'b20;
				}
			}
			'b23: {
				v194 = bic_r(v8, v192);
				if ((v153 == 0u32)) {
					v197 = bsl_w(v194, splat64(0u64 as u64), splat64(v193 as u64));
					v201 = v197;
					break 'b23;
				} else {
					v199 = any(&v194);
					if v199 {
						'b32: {
							v228 = (((v150 as u64)) as *const u64).read_unaligned();
							v230 = (((v228.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v232 = ceq_r(splat(v230 as u32), v149);
							v233 = and_r(v194, v232);
							v234 = any(&v233);
							if v234 {
								v238 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v239 = (((v150 as u64)) as *const u64).read_unaligned();
								v241 = (((v239.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v244 = bsl_w(v233, splat64(v238.wrapping_sub(((v241 as u64))) as u64), splat64(v193 as u64));
								v245 = orr_r(v192, v233);
								(v248, v249) = (v245, v244);
								break 'b32;
							} else {
								(v248, v249) = (v192, splat64(v193 as u64));
								break 'b32;
							}
						}
						v250 = bic_r(v194, v248);
						if ((v230 == 0u32)) {
							v253 = bsl_w(v250, splat64(0u64 as u64), v249);
							v201 = v253;
							break 'b23;
						} else {
							v255 = any(&v250);
							if v255 {
								'b46: {
									v257 = (((v150 as u64)) as *const u64).read_unaligned();
									v259 = (((v257.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v261 = ceq_r(splat(v259 as u32), v149);
									v262 = and_r(v250, v261);
									v263 = any(&v262);
									if v263 {
										v267 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v268 = (((v150 as u64)) as *const u64).read_unaligned();
										v270 = (((v268.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v273 = bsl_w(v262, splat64(v267.wrapping_sub(((v270 as u64))) as u64), v249);
										v274 = orr_r(v248, v262);
										(v277, v278) = (v274, v273);
										break 'b46;
									} else {
										(v277, v278) = (v248, v249);
										break 'b46;
									}
								}
								v279 = bic_r(v250, v277);
								if ((v259 == 0u32)) {
									v282 = bsl_w(v279, splat64(0u64 as u64), v278);
									v201 = v282;
									break 'b23;
								} else {
									v284 = any(&v279);
									if v284 {
										'b67: {
											v286 = (((v150 as u64)) as *const u64).read_unaligned();
											v288 = (((v286.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v290 = ceq_r(splat(v288 as u32), v149);
											v291 = and_r(v279, v290);
											v292 = any(&v291);
											if v292 {
												v296 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v297 = (((v150 as u64)) as *const u64).read_unaligned();
												v299 = (((v297.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v302 = bsl_w(v291, splat64(v296.wrapping_sub(((v299 as u64))) as u64), v278);
												v303 = orr_r(v277, v291);
												(v306, v307) = (v303, v302);
												break 'b67;
											} else {
												(v306, v307) = (v277, v278);
												break 'b67;
											}
										}
										v308 = bic_r(v279, v306);
										if ((v288 == 0u32)) {
											v311 = bsl_w(v308, splat64(0u64 as u64), v307);
											v201 = v311;
											break 'b23;
										} else {
											v313 = any(&v308);
											if v313 {
												'b96: {
													v315 = (((v150 as u64)) as *const u64).read_unaligned();
													v317 = (((v315.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v319 = ceq_r(splat(v317 as u32), v149);
													v320 = and_r(v308, v319);
													v321 = any(&v320);
													if v321 {
														v325 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v326 = (((v150 as u64)) as *const u64).read_unaligned();
														v328 = (((v326.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v331 = bsl_w(v320, splat64(v325.wrapping_sub(((v328 as u64))) as u64), v307);
														v332 = orr_r(v306, v320);
														(v335, v336) = (v332, v331);
														break 'b96;
													} else {
														(v335, v336) = (v306, v307);
														break 'b96;
													}
												}
												v337 = bic_r(v308, v335);
												if ((v317 == 0u32)) {
													v340 = bsl_w(v337, splat64(0u64 as u64), v336);
													v201 = v340;
													break 'b23;
												} else {
													v342 = any(&v337);
													if v342 {
														'b130: {
															v344 = (((v150 as u64)) as *const u64).read_unaligned();
															v346 = (((v344.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v348 = ceq_r(splat(v346 as u32), v149);
															v349 = and_r(v337, v348);
															v350 = any(&v349);
															if v350 {
																v354 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v355 = (((v150 as u64)) as *const u64).read_unaligned();
																v357 = (((v355.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v360 = bsl_w(v349, splat64(v354.wrapping_sub(((v357 as u64))) as u64), v336);
																v361 = orr_r(v335, v349);
																(v364, v365) = (v361, v360);
																break 'b130;
															} else {
																(v364, v365) = (v335, v336);
																break 'b130;
															}
														}
														v366 = bic_r(v337, v364);
														if ((v346 == 0u32)) {
															v369 = bsl_w(v366, splat64(0u64 as u64), v365);
															v201 = v369;
															break 'b23;
														} else {
															v371 = any(&v366);
															if v371 {
																'b155: {
																	v373 = (((v150 as u64)) as *const u64).read_unaligned();
																	v375 = (((v373.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v377 = ceq_r(splat(v375 as u32), v149);
																	v378 = and_r(v366, v377);
																	v379 = any(&v378);
																	if v379 {
																		v383 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v384 = (((v150 as u64)) as *const u64).read_unaligned();
																		v386 = (((v384.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v389 = bsl_w(v378, splat64(v383.wrapping_sub(((v386 as u64))) as u64), v365);
																		v390 = orr_r(v364, v378);
																		(v393, v394) = (v390, v389);
																		break 'b155;
																	} else {
																		(v393, v394) = (v364, v365);
																		break 'b155;
																	}
																}
																v395 = bic_r(v366, v393);
																if ((v375 == 0u32)) {
																	v398 = bsl_w(v395, splat64(0u64 as u64), v394);
																	v201 = v398;
																	break 'b23;
																} else {
																	v400 = any(&v395);
																	if v400 {
																		'b176: {
																			v402 = (((v150 as u64)) as *const u64).read_unaligned();
																			v404 = (((v402.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v406 = ceq_r(splat(v404 as u32), v149);
																			v407 = and_r(v395, v406);
																			v408 = any(&v407);
																			if v408 {
																				v412 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v413 = (((v150 as u64)) as *const u64).read_unaligned();
																				v415 = (((v413.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v418 = bsl_w(v407, splat64(v412.wrapping_sub(((v415 as u64))) as u64), v394);
																				v419 = orr_r(v393, v407);
																				(v422, v423) = (v419, v418);
																				break 'b176;
																			} else {
																				(v422, v423) = (v393, v394);
																				break 'b176;
																			}
																		}
																		v424 = bic_r(v395, v422);
																		if ((v404 == 0u32)) {
																			v427 = bsl_w(v424, splat64(0u64 as u64), v423);
																			v201 = v427;
																			break 'b23;
																		} else {
																			v429 = bsl_w(v424, splat64(0u64 as u64), v423);
																			v201 = v429;
																			break 'b23;
																		}
																	} else {
																		v201 = v394;
																		break 'b23;
																	}
																}
															} else {
																v201 = v365;
																break 'b23;
															}
														}
													} else {
														v201 = v336;
														break 'b23;
													}
												}
											} else {
												v201 = v307;
												break 'b23;
											}
										}
									} else {
										v201 = v278;
										break 'b23;
									}
								}
							} else {
								v201 = v249;
								break 'b23;
							}
						}
					} else {
						v201 = splat64(v193 as u64);
						break 'b23;
					}
				}
			}
			v202 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v8, v142), 136);
			v204 = add64(v201, cat_w(v202, R([vdupq_n_u32(0); 8])));
			v206 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			v207 = fla((fp as u64).wrapping_add(44544), 152);
			cpy(at((fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v142, 136), &v8, 136);
			v210 = fla((fp as u64).wrapping_add(24320), 152);
			cpy(at((fp as u64).wrapping_add(24320).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v142, 136), &v8, 136);
			{ let i = words8(iota(0)); stj_u64(v8, v204, |j| (((fp as u64).wrapping_add(24320).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			{ let i = words8(iota(0)); stj_u64(v8, splat64(v206 as u64), |j| (((fp as u64).wrapping_add(24320).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v218 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v142), 136);
			v219 = R(core::array::from_fn(|r| vshlq_u32(v218.0[r], vdupq_n_s32(-5))));
			v221 = add_r(v219, mul_r(splat(2u32 as u32), v142));
			v223 = clt_r(v93, v221);
			v224 = and_r(v8, v223);
			v225 = bic_r(v8, v224);
			v226 = any(&v225);
			if v226 {
				v431 = sub_r(v93, v221);
				v433 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v225, v142), 136);
				v434 = mul_r(v431, splat(32u32 as u32));
				v436 = cge_r(v434, v433);
				v437 = and_r(v225, v436);
				v438 = orr_r(v224, v437);
				v439 = bic_r(v225, v438);
				v440 = any(&v439);
				if v440 {
					v443 = sub_r(v433, v434);
					v445 = clt_r(splat(32u32 as u32), v443);
					v446 = bic_r(v439, v445);
					v447 = bsl_r(v446, v443, splat(32u32 as u32));
					if v440 {
						if ((0u32 < v60)) {
							(v450, v451, v452) = (v439, 0u32, splat(if v56 { u32::MAX } else { 0 }));
							'l41: loop {
								'b48: {
									v453 = any(&v450);
									if v453 {
										(v462, v463) = (v450, 0u32);
										'l47: loop {
											v464 = fla((fp as u64).wrapping_add(35328), 4);
											v466 = ((v463 as u64)).wrapping_mul(4u64);
											v773 = v466.wrapping_shl(5u64 as u32);
											{ let v = splat(0u32 as u32); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v773 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v462, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v773 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v469 = bic_r(v462, v438);
											v470 = any(&v469);
											if v470 {
												v476 = v463.wrapping_add(1u32);
												if v470 {
													if ((v476 < 8u32)) {
														(v462, v463) = (v469, v476);
														continue 'l47;
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											} else {
												break 'b48;
											}
										}
									} else {
										break 'b48;
									}
								}
								v472 = bic_r(v450, v438);
								(v484, v485, v486) = (v472, 0u32, v452);
								'l53: loop {
									'b66: {
										v487 = any(&v484);
										if v487 {
											v494 = clt_r(splat(v485 as u32), v447);
											v495 = and_r(v484, v494);
											v496 = any(&v495);
											if v496 {
												'b75: {
													v499 = add_r(v434, splat(v485 as u32));
													v500 = b9_tape_code(cx, fp.wrapping_add(39936), v495[0], v495[1], v495[2], v495[3], v495[4], v495[5], v495[6], v495[7], v210[0], v210[1], v210[2], v210[3], v210[4], v210[5], v210[6], v210[7], v210[8], v210[9], v210[10], v210[11], v210[12], v210[13], v210[14], v210[15], v499[0], v499[1], v499[2], v499[3], v499[4], v499[5], v499[6], v499[7]);
													if v496 {
														(v503, v504, v505) = (v495, 0u32, v486);
														'l74: loop {
															v506 = v451.wrapping_add(v504);
															if ((v506 >= v60)) {
																v509 = v505;
																break 'b75;
															} else {
																'b99: {
																	v516 = any(&v503);
																	if v516 {
																		'b106: {
																			v521 = (((v10.wrapping_add((((v506 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v522 = (v521 & 255u32);
																			v523 = v521.wrapping_shr(8u32 as u32);
																			if ((v522 == 1u32)) {
																				v531 = lda_u16(v500, v503);
																				v534 = bsl_r(v503, ceq_r(v531, splat(v523 as u32)), v505);
																				(v538, v539) = (v503, v534);
																				break 'b106;
																			} else {
																				if ((v522 == 2u32)) {
																					v543 = lda_u16(add64(v500, splat64(2u64 as u64)), v503);
																					v546 = bsl_r(v503, ceq_r(v543, splat(v523 as u32)), v505);
																					(v538, v539) = (v503, v546);
																					break 'b106;
																				} else {
																					if ((v522 == 3u32)) {
																						v550 = (v523 & 255u32);
																						v551 = v523.wrapping_shr(8u32 as u32);
																						v552 = add64(v500, splat64(4u64 as u64));
																						v553 = lda_u8(v552, v503);
																						v556 = ceq_r(and_r(v553, splat(v550 as u32)), splat(v550 as u32));
																						v557 = v556;
																						v558 = and_r(v503, v557);
																						v559 = lda_u8(v552, v558);
																						v564 = bsl_r(v503, and_r(v556, ceq_r(and_r(v559, splat(v551 as u32)), splat(0u32 as u32))), v505);
																						(v538, v539) = (v503, v564);
																						break 'b106;
																					} else {
																						if ((v522 == 18u32)) {
																							v568 = b1_tape_next(cx, fp.wrapping_add(39936), v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7], v210[0], v210[1], v210[2], v210[3], v210[4], v210[5], v210[6], v210[7], v210[8], v210[9], v210[10], v210[11], v210[12], v210[13], v210[14], v210[15], v499[0], v499[1], v499[2], v499[3], v499[4], v499[5], v499[6], v499[7]);
																							v570 = bsl_r(v503, cne_r(v568, splat(4294967295u32 as u32)), v505);
																							(v538, v539) = (v503, v570);
																							break 'b106;
																						} else {
																							if ((v522 == 22u32)) {
																								v574 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																								v575 = b10_tape_siblings_end(cx, fp.wrapping_add(39936), v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7], v210[0], v210[1], v210[2], v210[3], v210[4], v210[5], v210[6], v210[7], v210[8], v210[9], v210[10], v210[11], v210[12], v210[13], v210[14], v210[15], v499[0], v499[1], v499[2], v499[3], v499[4], v499[5], v499[6], v499[7]);
																								v576 = b2_tape_next_in(cx, fp.wrapping_add(39936), v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7], v210[0], v210[1], v210[2], v210[3], v210[4], v210[5], v210[6], v210[7], v210[8], v210[9], v210[10], v210[11], v210[12], v210[13], v210[14], v210[15], v499[0], v499[1], v499[2], v499[3], v499[4], v499[5], v499[6], v499[7], v575[0], v575[1], v575[2], v575[3], v575[4], v575[5], v575[6], v575[7]);
																								(v580, v581, v582, v583) = (v503, v576, v574, v27);
																								'l137: loop {
																									'b151: {
																										v584 = any(&v580);
																										if v584 {
																											v590 = cne_r(v581, splat(4294967295u32 as u32));
																											v591 = and_r(v580, v590);
																											v592 = any(&v591);
																											if v592 {
																												v595 = b11_tape_flags(cx, fp.wrapping_add(39936), v591[0], v591[1], v591[2], v591[3], v591[4], v591[5], v591[6], v591[7], v210[0], v210[1], v210[2], v210[3], v210[4], v210[5], v210[6], v210[7], v210[8], v210[9], v210[10], v210[11], v210[12], v210[13], v210[14], v210[15], v581[0], v581[1], v581[2], v581[3], v581[4], v581[5], v581[6], v581[7]);
																												v598 = cne_r(and_r(v595, splat(1u32 as u32)), splat(0u32 as u32));
																												v599 = and_r(v591, v598);
																												v600 = bsl_r(v599, splat(if true { u32::MAX } else { 0 }), v582);
																												v601 = orr_r(v583, v599);
																												v602 = bic_r(v591, v601);
																												v603 = bic_r(v602, v438);
																												v604 = any(&v603);
																												if v604 {
																													v607 = b2_tape_next_in(cx, fp.wrapping_add(39936), v603[0], v603[1], v603[2], v603[3], v603[4], v603[5], v603[6], v603[7], v210[0], v210[1], v210[2], v210[3], v210[4], v210[5], v210[6], v210[7], v210[8], v210[9], v210[10], v210[11], v210[12], v210[13], v210[14], v210[15], v581[0], v581[1], v581[2], v581[3], v581[4], v581[5], v581[6], v581[7], v575[0], v575[1], v575[2], v575[3], v575[4], v575[5], v575[6], v575[7]);
																													(v580, v581, v582, v583) = (v603, v607, v600, v601);
																													continue 'l137;
																												} else {
																													v586 = v600;
																													break 'b151;
																												}
																											} else {
																												v586 = v582;
																												break 'b151;
																											}
																										} else {
																											v586 = v582;
																											break 'b151;
																										}
																									}
																									v587 = bic_r(v503, v438);
																									(v538, v539) = (v587, v586);
																									break 'b106;
																								}
																							} else {
																								if ((v522 == 21u32)) {
																									v610 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																									v611 = b3_tape_end_of(cx, fp.wrapping_add(39936), v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7], v210[0], v210[1], v210[2], v210[3], v210[4], v210[5], v210[6], v210[7], v210[8], v210[9], v210[10], v210[11], v210[12], v210[13], v210[14], v210[15], v499[0], v499[1], v499[2], v499[3], v499[4], v499[5], v499[6], v499[7]);
																									v612 = b4_tape_first_child(cx, fp.wrapping_add(39936), v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7], v210[0], v210[1], v210[2], v210[3], v210[4], v210[5], v210[6], v210[7], v210[8], v210[9], v210[10], v210[11], v210[12], v210[13], v210[14], v210[15], v499[0], v499[1], v499[2], v499[3], v499[4], v499[5], v499[6], v499[7]);
																									(v616, v617, v618, v619) = (v503, v612, v610, v27);
																									'l144: loop {
																										'b160: {
																											v620 = any(&v616);
																											if v620 {
																												v626 = cne_r(v617, splat(4294967295u32 as u32));
																												v627 = and_r(v616, v626);
																												v628 = any(&v627);
																												if v628 {
																													v631 = b11_tape_flags(cx, fp.wrapping_add(39936), v627[0], v627[1], v627[2], v627[3], v627[4], v627[5], v627[6], v627[7], v210[0], v210[1], v210[2], v210[3], v210[4], v210[5], v210[6], v210[7], v210[8], v210[9], v210[10], v210[11], v210[12], v210[13], v210[14], v210[15], v617[0], v617[1], v617[2], v617[3], v617[4], v617[5], v617[6], v617[7]);
																													v634 = cne_r(and_r(v631, splat(1u32 as u32)), splat(0u32 as u32));
																													v635 = and_r(v627, v634);
																													v636 = bsl_r(v635, splat(if true { u32::MAX } else { 0 }), v618);
																													v637 = orr_r(v619, v635);
																													v638 = bic_r(v627, v637);
																													v639 = bic_r(v638, v438);
																													v640 = any(&v639);
																													if v640 {
																														v643 = b2_tape_next_in(cx, fp.wrapping_add(39936), v639[0], v639[1], v639[2], v639[3], v639[4], v639[5], v639[6], v639[7], v210[0], v210[1], v210[2], v210[3], v210[4], v210[5], v210[6], v210[7], v210[8], v210[9], v210[10], v210[11], v210[12], v210[13], v210[14], v210[15], v617[0], v617[1], v617[2], v617[3], v617[4], v617[5], v617[6], v617[7], v611[0], v611[1], v611[2], v611[3], v611[4], v611[5], v611[6], v611[7]);
																														(v616, v617, v618, v619) = (v639, v643, v636, v637);
																														continue 'l144;
																													} else {
																														v622 = v636;
																														break 'b160;
																													}
																												} else {
																													v622 = v618;
																													break 'b160;
																												}
																											} else {
																												v622 = v618;
																												break 'b160;
																											}
																										}
																										v623 = bic_r(v503, v438);
																										(v538, v539) = (v623, v622);
																										break 'b106;
																									}
																								} else {
																									if ((v522 == 19u32)) {
																										v646 = b5_tape_size(cx, fp.wrapping_add(39936), v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7], v210[0], v210[1], v210[2], v210[3], v210[4], v210[5], v210[6], v210[7], v210[8], v210[9], v210[10], v210[11], v210[12], v210[13], v210[14], v210[15], v499[0], v499[1], v499[2], v499[3], v499[4], v499[5], v499[6], v499[7]);
																										v648 = bsl_r(v503, cgt_r(v646, splat(1u32 as u32)), v505);
																										(v538, v539) = (v503, v648);
																										break 'b106;
																									} else {
																										v650 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																										(v652, v653, v654, v655) = (v503, 0u32, v650, v27);
																										'l154: loop {
																											'b169: {
																												v656 = any(&v652);
																												if v656 {
																													v662 = lda_u8(add64(v500, splat64(5u64 as u64)), v652);
																													v665 = clt_r(splat(v653 as u32), v662);
																													v666 = and_r(v652, v665);
																													v667 = any(&v666);
																													if v667 {
																														v670 = add64(v500, splat64(8u64 as u64));
																														v673 = add64(v670, splat64((((v653 as u64)).wrapping_mul(2u64)) as u64));
																														v674 = lda_u16(v673, v666);
																														v677 = ceq_r(v674, splat(v523 as u32));
																														v678 = and_r(v666, v677);
																														v679 = bsl_r(v678, splat(if true { u32::MAX } else { 0 }), v654);
																														v680 = orr_r(v655, v678);
																														v681 = bic_r(v666, v680);
																														v682 = bic_r(v681, v438);
																														v683 = lda_u16(v673, v682);
																														v686 = cgt_r(v683, splat(v523 as u32));
																														v687 = and_r(v682, v686);
																														v688 = orr_r(v680, v687);
																														v689 = bic_r(v666, v688);
																														v690 = bic_r(v689, v438);
																														v691 = any(&v690);
																														if v691 {
																															v694 = v653.wrapping_add(1u32);
																															(v652, v653, v654, v655) = (v690, v694, v679, v688);
																															continue 'l154;
																														} else {
																															v658 = v679;
																															break 'b169;
																														}
																													} else {
																														v658 = v654;
																														break 'b169;
																													}
																												} else {
																													v658 = v654;
																													break 'b169;
																												}
																											}
																											v659 = bic_r(v503, v438);
																											(v538, v539) = (v659, v658);
																											break 'b106;
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																		v540 = any(&v538);
																		if v540 {
																			v697 = fla((fp as u64).wrapping_add(35328), 4);
																			v699 = ((v504 as u64)).wrapping_mul(4u64);
																			v775 = v699.wrapping_shl(5u64 as u32);
																			v700 = add64(v697, splat64(v775 as u64));
																			v702 = R(core::array::from_fn(|r| vshlq_u32(and_r(v539, splat(1)).0[r], vdupq_n_s32((((v485 as u32) % 32) as i32)))));
																			v703 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v775 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
																			{ let v = orr_r(v703, v702); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v775 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v538, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v775 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																			v527 = v539;
																			break 'b99;
																		} else {
																			v527 = v539;
																			break 'b99;
																		}
																	} else {
																		v527 = v505;
																		break 'b99;
																	}
																}
																v528 = bic_r(v503, v438);
																v529 = any(&v528);
																if v529 {
																	v708 = v504.wrapping_add(1u32);
																	if v529 {
																		if ((v708 < 8u32)) {
																			(v503, v504, v505) = (v528, v708, v527);
																			continue 'l74;
																		} else {
																			v509 = v527;
																			break 'b75;
																		}
																	} else {
																		v509 = v527;
																		break 'b75;
																	}
																} else {
																	v509 = v527;
																	break 'b75;
																}
															}
														}
													} else {
														v509 = v486;
														break 'b75;
													}
												}
												v510 = bic_r(v495, v438);
												v511 = any(&v510);
												if v511 {
													v716 = v485.wrapping_add(1u32);
													(v484, v485, v486) = (v510, v716, v509);
													continue 'l53;
												} else {
													v489 = v509;
													break 'b66;
												}
											} else {
												v489 = v486;
												break 'b66;
											}
										} else {
											v489 = v486;
											break 'b66;
										}
									}
									'b78: {
										v490 = bic_r(v472, v438);
										v491 = any(&v490);
										if v491 {
											if v491 {
												v740 = (words8(and_r(bsl_r(v490, splat(if ((v451.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v490) & 31] as i32);
												if ((v740 != 0)) {
													v721 = 0u32;
													'l93: loop {
														v723 = v451.wrapping_add(v721).wrapping_mul(v62);
														v725 = add_r(add_r(splat(v723 as u32), v221), v431);
														v728 = add64(splat64(v11 as u64), mul64(cat_w(v725, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
														v729 = fla((fp as u64).wrapping_add(35328), 4);
														v731 = ((v721 as u64)).wrapping_mul(4u64);
														v777 = v731.wrapping_shl(5u64 as u32);
														v733 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v777 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
														{ let i = words8(v725); stj_u32(v490, v733, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v491 {
															v746 = v721.wrapping_add(1u32);
															if v491 {
																'b129: {
																	v749 = (v746 < 8u32);
																	if v749 {
																		v754 = bsl_r(v490, splat(if ((v451.wrapping_add(v746) < v60)) { u32::MAX } else { 0 }), splat(if v749 { u32::MAX } else { 0 }));
																		v757 = v754;
																		break 'b129;
																	} else {
																		v757 = splat(if v749 { u32::MAX } else { 0 });
																		break 'b129;
																	}
																}
																v759 = (words8(and_r(v757, splat(1)))[first(&v490) & 31] as i32);
																if ((v759 != 0)) {
																	v721 = v746;
																	continue 'l93;
																} else {
																	break 'b78;
																}
															} else {
																break 'b78;
															}
														} else {
															break 'b78;
														}
													}
												} else {
													break 'b78;
												}
											} else {
												break 'b78;
											}
										} else {
											break 'b78;
										}
									}
									v460 = any(&v472);
									if v460 {
										v764 = v451.wrapping_add(8u32);
										if v460 {
											if ((v764 < v60)) {
												(v450, v451, v452) = (v472, v764, v489);
												continue 'l41;
											} else {
												return;
											}
										} else {
											return;
										}
									} else {
										return;
									}
								}
							}
						} else {
							return;
						}
					} else {
						return;
					}
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

/// `label_leaves`'s chunk of every lane.
unsafe fn b0_label_leaves_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v8: R<8>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v27: R<8>;
	let mut v44: u64;
	let mut v56: bool;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: R<8>;
	let mut v94: u64;
	let mut v95: u64;
	let mut v114: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v83: u32;
	let mut v88: u32;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v137: bool;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v158: bool;
	let mut v162: R<8>;
	let mut v167: R<8>;
	let mut v168: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v141: R<16>;
	let mut v143: R<8>;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: R<8>;
	let mut v150: bool;
	let mut v151: R<8>;
	let mut v152: bool;
	let mut v1108: u64;
	let mut v1109: u64;
	let mut v1111: u32;
	let mut v1113: u64;
	let mut v1114: R<8>;
	let mut v1116: R<16>;
	let mut v1118: u64;
	let mut v1119: R<16>;
	let mut v1122: R<16>;
	let mut v1130: R<8>;
	let mut v1131: R<8>;
	let mut v1133: R<8>;
	let mut v1135: R<8>;
	let mut v1136: R<8>;
	let mut v1137: bool;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: u64;
	let mut v187: R<8>;
	let mut v188: u64;
	let mut v766: R<8>;
	let mut v768: R<8>;
	let mut v769: R<8>;
	let mut v771: R<8>;
	let mut v772: R<8>;
	let mut v773: R<8>;
	let mut v774: R<8>;
	let mut v775: bool;
	let mut v189: R<8>;
	let mut v778: R<8>;
	let mut v780: R<8>;
	let mut v781: R<8>;
	let mut v782: R<8>;
	let mut v192: R<16>;
	let mut v196: R<16>;
	let mut v194: bool;
	let mut v197: R<8>;
	let mut v199: R<16>;
	let mut v201: u64;
	let mut v202: R<16>;
	let mut v205: R<16>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v224: u32;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: bool;
	let mut v785: R<8>;
	let mut v786: u32;
	let mut v787: R<8>;
	let mut v425: R<8>;
	let mut v427: R<8>;
	let mut v428: R<8>;
	let mut v430: R<8>;
	let mut v431: R<8>;
	let mut v432: R<8>;
	let mut v433: R<8>;
	let mut v434: bool;
	let mut v232: u64;
	let mut v233: u64;
	let mut v235: u32;
	let mut v238: R<16>;
	let mut v239: R<8>;
	let mut v242: R<8>;
	let mut v243: R<16>;
	let mut v788: bool;
	let mut v437: R<8>;
	let mut v439: R<8>;
	let mut v440: R<8>;
	let mut v441: R<8>;
	let mut v244: R<8>;
	let mut v797: R<8>;
	let mut v798: u32;
	let mut v247: R<16>;
	let mut v249: bool;
	let mut v799: R<16>;
	let mut v801: u64;
	let mut v1146: u64;
	let mut v804: R<8>;
	let mut v805: bool;
	let mut v807: R<8>;
	let mut v819: R<8>;
	let mut v820: u32;
	let mut v821: R<8>;
	let mut v444: R<8>;
	let mut v445: u32;
	let mut v446: R<8>;
	let mut v251: u64;
	let mut v253: u32;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: bool;
	let mut v811: u32;
	let mut v822: bool;
	let mut v447: bool;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u32;
	let mut v267: R<16>;
	let mut v268: R<8>;
	let mut v271: R<8>;
	let mut v272: R<16>;
	let mut v829: R<8>;
	let mut v830: R<8>;
	let mut v831: bool;
	let mut v824: R<8>;
	let mut v456: R<8>;
	let mut v457: u32;
	let mut v273: R<8>;
	let mut v834: R<8>;
	let mut v835: R<16>;
	let mut v825: R<8>;
	let mut v826: bool;
	let mut v458: R<16>;
	let mut v460: u64;
	let mut v1140: u64;
	let mut v463: R<8>;
	let mut v464: bool;
	let mut v466: R<8>;
	let mut v478: R<8>;
	let mut v479: u32;
	let mut v480: R<8>;
	let mut v276: R<16>;
	let mut v278: bool;
	let mut v838: R<8>;
	let mut v839: u32;
	let mut v840: R<8>;
	let mut v844: R<8>;
	let mut v470: u32;
	let mut v481: bool;
	let mut v280: u64;
	let mut v282: u32;
	let mut v284: R<8>;
	let mut v285: R<8>;
	let mut v286: bool;
	let mut v841: u32;
	let mut v845: R<8>;
	let mut v846: bool;
	let mut v1075: i32;
	let mut v795: bool;
	let mut v488: R<8>;
	let mut v489: R<8>;
	let mut v490: bool;
	let mut v483: R<8>;
	let mut v290: u64;
	let mut v291: u64;
	let mut v293: u32;
	let mut v296: R<16>;
	let mut v297: R<8>;
	let mut v300: R<8>;
	let mut v301: R<16>;
	let mut v851: bool;
	let mut v1051: u32;
	let mut v1056: u32;
	let mut v1099: u32;
	let mut v493: R<8>;
	let mut v494: R<16>;
	let mut v484: R<8>;
	let mut v485: bool;
	let mut v302: R<8>;
	let mut v856: u32;
	let mut v857: u32;
	let mut v858: u32;
	let mut v862: R<8>;
	let mut v1058: u32;
	let mut v1060: R<8>;
	let mut v1063: R<16>;
	let mut v1064: R<16>;
	let mut v1066: u64;
	let mut v1150: u64;
	let mut v1068: R<8>;
	let mut v497: R<8>;
	let mut v498: u32;
	let mut v499: R<8>;
	let mut v503: R<8>;
	let mut v305: R<16>;
	let mut v307: bool;
	let mut v866: R<8>;
	let mut v869: R<8>;
	let mut v873: R<8>;
	let mut v874: R<8>;
	let mut v863: R<8>;
	let mut v864: bool;
	let mut v1081: u32;
	let mut v500: u32;
	let mut v504: R<8>;
	let mut v505: bool;
	let mut v734: i32;
	let mut v454: bool;
	let mut v309: u64;
	let mut v311: u32;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: bool;
	let mut v875: bool;
	let mut v878: R<8>;
	let mut v881: R<8>;
	let mut v1043: u32;
	let mut v1084: bool;
	let mut v510: bool;
	let mut v710: u32;
	let mut v715: u32;
	let mut v758: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u32;
	let mut v325: R<16>;
	let mut v326: R<8>;
	let mut v329: R<8>;
	let mut v330: R<16>;
	let mut v1032: R<16>;
	let mut v1034: u64;
	let mut v1148: u64;
	let mut v1035: R<16>;
	let mut v1037: R<8>;
	let mut v1038: R<8>;
	let mut v885: u32;
	let mut v886: u32;
	let mut v887: R<16>;
	let mut v888: R<8>;
	let mut v891: R<8>;
	let mut v892: R<8>;
	let mut v893: R<8>;
	let mut v894: R<8>;
	let mut v899: R<8>;
	let mut v1089: R<8>;
	let mut v1092: R<8>;
	let mut v515: u32;
	let mut v516: u32;
	let mut v517: u32;
	let mut v521: R<8>;
	let mut v717: u32;
	let mut v719: R<8>;
	let mut v722: R<16>;
	let mut v723: R<16>;
	let mut v725: u64;
	let mut v1144: u64;
	let mut v727: R<8>;
	let mut v331: R<8>;
	let mut v903: R<8>;
	let mut v905: R<8>;
	let mut v1094: i32;
	let mut v525: R<8>;
	let mut v528: R<8>;
	let mut v532: R<8>;
	let mut v533: R<8>;
	let mut v522: R<8>;
	let mut v523: bool;
	let mut v740: u32;
	let mut v334: R<16>;
	let mut v336: bool;
	let mut v909: R<8>;
	let mut v910: R<8>;
	let mut v911: R<8>;
	let mut v915: R<8>;
	let mut v916: R<8>;
	let mut v917: R<8>;
	let mut v918: R<8>;
	let mut v534: bool;
	let mut v537: R<8>;
	let mut v540: R<8>;
	let mut v702: u32;
	let mut v743: bool;
	let mut v338: u64;
	let mut v340: u32;
	let mut v342: R<8>;
	let mut v343: R<8>;
	let mut v344: bool;
	let mut v919: bool;
	let mut v945: R<8>;
	let mut v946: R<8>;
	let mut v947: R<8>;
	let mut v951: R<8>;
	let mut v952: R<8>;
	let mut v953: R<8>;
	let mut v954: R<8>;
	let mut v691: R<16>;
	let mut v693: u64;
	let mut v1142: u64;
	let mut v694: R<16>;
	let mut v696: R<8>;
	let mut v697: R<8>;
	let mut v544: u32;
	let mut v545: u32;
	let mut v546: R<16>;
	let mut v547: R<8>;
	let mut v550: R<8>;
	let mut v551: R<8>;
	let mut v552: R<8>;
	let mut v553: R<8>;
	let mut v558: R<8>;
	let mut v748: R<8>;
	let mut v751: R<8>;
	let mut v348: u64;
	let mut v349: u64;
	let mut v351: u32;
	let mut v354: R<16>;
	let mut v355: R<8>;
	let mut v358: R<8>;
	let mut v359: R<16>;
	let mut v925: R<8>;
	let mut v926: R<8>;
	let mut v927: bool;
	let mut v921: R<8>;
	let mut v955: bool;
	let mut v981: R<8>;
	let mut v983: R<8>;
	let mut v985: R<8>;
	let mut v987: R<8>;
	let mut v988: u32;
	let mut v989: R<8>;
	let mut v990: R<8>;
	let mut v562: R<8>;
	let mut v564: R<8>;
	let mut v753: i32;
	let mut v360: R<8>;
	let mut v930: R<8>;
	let mut v933: R<8>;
	let mut v934: R<8>;
	let mut v935: R<8>;
	let mut v936: R<8>;
	let mut v937: R<8>;
	let mut v938: R<8>;
	let mut v939: bool;
	let mut v922: R<8>;
	let mut v961: R<8>;
	let mut v962: R<8>;
	let mut v963: bool;
	let mut v957: R<8>;
	let mut v991: bool;
	let mut v568: R<8>;
	let mut v569: R<8>;
	let mut v570: R<8>;
	let mut v574: R<8>;
	let mut v575: R<8>;
	let mut v576: R<8>;
	let mut v577: R<8>;
	let mut v363: R<16>;
	let mut v365: bool;
	let mut v942: R<8>;
	let mut v966: R<8>;
	let mut v969: R<8>;
	let mut v970: R<8>;
	let mut v971: R<8>;
	let mut v972: R<8>;
	let mut v973: R<8>;
	let mut v974: R<8>;
	let mut v975: bool;
	let mut v958: R<8>;
	let mut v997: R<8>;
	let mut v1000: R<8>;
	let mut v1001: R<8>;
	let mut v1002: bool;
	let mut v993: R<8>;
	let mut v578: bool;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v613: R<8>;
	let mut v367: u64;
	let mut v369: u32;
	let mut v371: R<8>;
	let mut v372: R<8>;
	let mut v373: bool;
	let mut v978: R<8>;
	let mut v1005: R<16>;
	let mut v1008: R<16>;
	let mut v1009: R<8>;
	let mut v1012: R<8>;
	let mut v1013: R<8>;
	let mut v1014: R<8>;
	let mut v1015: R<8>;
	let mut v1016: R<8>;
	let mut v1017: R<8>;
	let mut v1018: R<8>;
	let mut v1021: R<8>;
	let mut v1022: R<8>;
	let mut v1023: R<8>;
	let mut v1024: R<8>;
	let mut v1025: R<8>;
	let mut v1026: bool;
	let mut v994: R<8>;
	let mut v584: R<8>;
	let mut v585: R<8>;
	let mut v586: bool;
	let mut v580: R<8>;
	let mut v614: bool;
	let mut v640: R<8>;
	let mut v642: R<8>;
	let mut v644: R<8>;
	let mut v646: R<8>;
	let mut v647: u32;
	let mut v648: R<8>;
	let mut v649: R<8>;
	let mut v377: u64;
	let mut v378: u64;
	let mut v380: u32;
	let mut v383: R<16>;
	let mut v384: R<8>;
	let mut v387: R<8>;
	let mut v388: R<16>;
	let mut v1029: u32;
	let mut v589: R<8>;
	let mut v592: R<8>;
	let mut v593: R<8>;
	let mut v594: R<8>;
	let mut v595: R<8>;
	let mut v596: R<8>;
	let mut v597: R<8>;
	let mut v598: bool;
	let mut v581: R<8>;
	let mut v620: R<8>;
	let mut v621: R<8>;
	let mut v622: bool;
	let mut v616: R<8>;
	let mut v650: bool;
	let mut v389: R<8>;
	let mut v601: R<8>;
	let mut v625: R<8>;
	let mut v628: R<8>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v631: R<8>;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v634: bool;
	let mut v617: R<8>;
	let mut v656: R<8>;
	let mut v659: R<8>;
	let mut v660: R<8>;
	let mut v661: bool;
	let mut v652: R<8>;
	let mut v392: R<16>;
	let mut v394: bool;
	let mut v637: R<8>;
	let mut v664: R<16>;
	let mut v667: R<16>;
	let mut v668: R<8>;
	let mut v671: R<8>;
	let mut v672: R<8>;
	let mut v673: R<8>;
	let mut v674: R<8>;
	let mut v675: R<8>;
	let mut v676: R<8>;
	let mut v677: R<8>;
	let mut v680: R<8>;
	let mut v681: R<8>;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v684: R<8>;
	let mut v685: bool;
	let mut v653: R<8>;
	let mut v396: u64;
	let mut v398: u32;
	let mut v400: R<8>;
	let mut v401: R<8>;
	let mut v402: bool;
	let mut v688: u32;
	let mut v406: u64;
	let mut v407: u64;
	let mut v409: u32;
	let mut v412: R<16>;
	let mut v413: R<8>;
	let mut v416: R<8>;
	let mut v417: R<16>;
	let mut v418: R<8>;
	let mut v421: R<16>;
	let mut v423: R<16>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 8]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v27 = R([vdupq_n_u32(0); 8]);
		v44 = 0u64;
		v56 = false;
		v58 = (((v12.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v12.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v12.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v22 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v22.wrapping_add((((v23 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v22.wrapping_add((((v23.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v22.wrapping_add((((v23.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v83 >= v88)) {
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
	v93 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v94 = (fp as u64).wrapping_add(11776);
	v95 = (fp as u64).wrapping_add(44544);
	(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v13);
	(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v14);
	(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v15);
	(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v95.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v95.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v95.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v95.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v21);
	v114 = (fp as u64).wrapping_add(42752);
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v118 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	v122 = v9.wrapping_add(((((v118 & ((!63u64)))) as u64)));
	v123 = (fp as u64).wrapping_add(45568);
	v124 = v123.wrapping_add(0u64);
	v125 = v114.wrapping_add(0u64);
	core::ptr::copy((v125 as u64) as *const u8, (v124 as u64) as *mut u8, 72);
	(((v123.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v122);
	core::ptr::copy((v123 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v134, v135, v136) = (v8, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v137 = any(&v134);
				if v137 {
					v156 = cgt_r(sub_r(v135, v136), splat(1u32 as u32));
					v157 = and_r(v134, v156);
					v158 = any(&v157);
					if v158 {
						v162 = R(core::array::from_fn(|r| vshlq_u32(add_r(v136, v135).0[r], vdupq_n_s32(-1))));
						v167 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v157, v162), 136);
						v168 = R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32(-5))));
						v172 = cle_r(add_r(v168, mul_r(splat(2u32 as u32), v162)), v93);
						v173 = and_r(v157, v172);
						v174 = bic_r(v157, v172);
						v175 = bsl_r(v173, v162, v136);
						v176 = bsl_r(v174, v162, v135);
						(v134, v135, v136) = (v157, v176, v175);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v141 = add64(splat64(v9 as u64), mul64(cat_w(v136, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
			v143 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(124u64)) as *const u8, v136, 136);
			v144 = v94.wrapping_add(64u64);
			v145 = (((v144 as u64)) as *const u64).read_unaligned();
			v147 = (((v145.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v149 = ceq_r(splat(v147 as u32), v143);
			v150 = any(&v149);
			v151 = bic_r(v8, v149);
			v152 = any(&v151);
			if v152 {
				'b24: {
					if v150 {
						v179 = (((v94 as u64)) as *const u64).read_unaligned();
						v180 = (((v144 as u64)) as *const u64).read_unaligned();
						v182 = (((v180.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v184 = v179.wrapping_sub(((v182 as u64)));
						(v187, v188) = (v149, v184);
						break 'b24;
					} else {
						(v187, v188) = (v27, v44);
						break 'b24;
					}
				}
				'b31: {
					v189 = bic_r(v8, v187);
					if ((v147 == 0u32)) {
						v192 = bsl_w(v189, splat64(0u64 as u64), splat64(v188 as u64));
						v196 = v192;
						break 'b31;
					} else {
						v194 = any(&v189);
						if v194 {
							'b43: {
								v222 = (((v144 as u64)) as *const u64).read_unaligned();
								v224 = (((v222.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v226 = ceq_r(splat(v224 as u32), v143);
								v227 = and_r(v189, v226);
								v228 = any(&v227);
								if v228 {
									v232 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
									v233 = (((v144 as u64)) as *const u64).read_unaligned();
									v235 = (((v233.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v238 = bsl_w(v227, splat64(v232.wrapping_sub(((v235 as u64))) as u64), splat64(v188 as u64));
									v239 = orr_r(v187, v227);
									(v242, v243) = (v239, v238);
									break 'b43;
								} else {
									(v242, v243) = (v187, splat64(v188 as u64));
									break 'b43;
								}
							}
							v244 = bic_r(v189, v242);
							if ((v224 == 0u32)) {
								v247 = bsl_w(v244, splat64(0u64 as u64), v243);
								v196 = v247;
								break 'b31;
							} else {
								v249 = any(&v244);
								if v249 {
									'b68: {
										v251 = (((v144 as u64)) as *const u64).read_unaligned();
										v253 = (((v251.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v255 = ceq_r(splat(v253 as u32), v143);
										v256 = and_r(v244, v255);
										v257 = any(&v256);
										if v257 {
											v261 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
											v262 = (((v144 as u64)) as *const u64).read_unaligned();
											v264 = (((v262.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
											v267 = bsl_w(v256, splat64(v261.wrapping_sub(((v264 as u64))) as u64), v243);
											v268 = orr_r(v242, v256);
											(v271, v272) = (v268, v267);
											break 'b68;
										} else {
											(v271, v272) = (v242, v243);
											break 'b68;
										}
									}
									v273 = bic_r(v244, v271);
									if ((v253 == 0u32)) {
										v276 = bsl_w(v273, splat64(0u64 as u64), v272);
										v196 = v276;
										break 'b31;
									} else {
										v278 = any(&v273);
										if v278 {
											'b111: {
												v280 = (((v144 as u64)) as *const u64).read_unaligned();
												v282 = (((v280.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
												v284 = ceq_r(splat(v282 as u32), v143);
												v285 = and_r(v273, v284);
												v286 = any(&v285);
												if v286 {
													v290 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
													v291 = (((v144 as u64)) as *const u64).read_unaligned();
													v293 = (((v291.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v296 = bsl_w(v285, splat64(v290.wrapping_sub(((v293 as u64))) as u64), v272);
													v297 = orr_r(v271, v285);
													(v300, v301) = (v297, v296);
													break 'b111;
												} else {
													(v300, v301) = (v271, v272);
													break 'b111;
												}
											}
											v302 = bic_r(v273, v300);
											if ((v282 == 0u32)) {
												v305 = bsl_w(v302, splat64(0u64 as u64), v301);
												v196 = v305;
												break 'b31;
											} else {
												v307 = any(&v302);
												if v307 {
													'b167: {
														v309 = (((v144 as u64)) as *const u64).read_unaligned();
														v311 = (((v309.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
														v313 = ceq_r(splat(v311 as u32), v143);
														v314 = and_r(v302, v313);
														v315 = any(&v314);
														if v315 {
															v319 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
															v320 = (((v144 as u64)) as *const u64).read_unaligned();
															v322 = (((v320.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
															v325 = bsl_w(v314, splat64(v319.wrapping_sub(((v322 as u64))) as u64), v301);
															v326 = orr_r(v300, v314);
															(v329, v330) = (v326, v325);
															break 'b167;
														} else {
															(v329, v330) = (v300, v301);
															break 'b167;
														}
													}
													v331 = bic_r(v302, v329);
													if ((v311 == 0u32)) {
														v334 = bsl_w(v331, splat64(0u64 as u64), v330);
														v196 = v334;
														break 'b31;
													} else {
														v336 = any(&v331);
														if v336 {
															'b218: {
																v338 = (((v144 as u64)) as *const u64).read_unaligned();
																v340 = (((v338.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																v342 = ceq_r(splat(v340 as u32), v143);
																v343 = and_r(v331, v342);
																v344 = any(&v343);
																if v344 {
																	v348 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																	v349 = (((v144 as u64)) as *const u64).read_unaligned();
																	v351 = (((v349.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																	v354 = bsl_w(v343, splat64(v348.wrapping_sub(((v351 as u64))) as u64), v330);
																	v355 = orr_r(v329, v343);
																	(v358, v359) = (v355, v354);
																	break 'b218;
																} else {
																	(v358, v359) = (v329, v330);
																	break 'b218;
																}
															}
															v360 = bic_r(v331, v358);
															if ((v340 == 0u32)) {
																v363 = bsl_w(v360, splat64(0u64 as u64), v359);
																v196 = v363;
																break 'b31;
															} else {
																v365 = any(&v360);
																if v365 {
																	'b263: {
																		v367 = (((v144 as u64)) as *const u64).read_unaligned();
																		v369 = (((v367.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v371 = ceq_r(splat(v369 as u32), v143);
																		v372 = and_r(v360, v371);
																		v373 = any(&v372);
																		if v373 {
																			v377 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																			v378 = (((v144 as u64)) as *const u64).read_unaligned();
																			v380 = (((v378.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																			v383 = bsl_w(v372, splat64(v377.wrapping_sub(((v380 as u64))) as u64), v359);
																			v384 = orr_r(v358, v372);
																			(v387, v388) = (v384, v383);
																			break 'b263;
																		} else {
																			(v387, v388) = (v358, v359);
																			break 'b263;
																		}
																	}
																	v389 = bic_r(v360, v387);
																	if ((v369 == 0u32)) {
																		v392 = bsl_w(v389, splat64(0u64 as u64), v388);
																		v196 = v392;
																		break 'b31;
																	} else {
																		v394 = any(&v389);
																		if v394 {
																			'b284: {
																				v396 = (((v144 as u64)) as *const u64).read_unaligned();
																				v398 = (((v396.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																				v400 = ceq_r(splat(v398 as u32), v143);
																				v401 = and_r(v389, v400);
																				v402 = any(&v401);
																				if v402 {
																					v406 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																					v407 = (((v144 as u64)) as *const u64).read_unaligned();
																					v409 = (((v407.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																					v412 = bsl_w(v401, splat64(v406.wrapping_sub(((v409 as u64))) as u64), v388);
																					v413 = orr_r(v387, v401);
																					(v416, v417) = (v413, v412);
																					break 'b284;
																				} else {
																					(v416, v417) = (v387, v388);
																					break 'b284;
																				}
																			}
																			v418 = bic_r(v389, v416);
																			if ((v398 == 0u32)) {
																				v421 = bsl_w(v418, splat64(0u64 as u64), v417);
																				v196 = v421;
																				break 'b31;
																			} else {
																				v423 = bsl_w(v418, splat64(0u64 as u64), v417);
																				v196 = v423;
																				break 'b31;
																			}
																		} else {
																			v196 = v388;
																			break 'b31;
																		}
																	}
																} else {
																	v196 = v359;
																	break 'b31;
																}
															}
														} else {
															v196 = v330;
															break 'b31;
														}
													}
												} else {
													v196 = v301;
													break 'b31;
												}
											}
										} else {
											v196 = v272;
											break 'b31;
										}
									}
								} else {
									v196 = v243;
									break 'b31;
								}
							}
						} else {
							v196 = splat64(v188 as u64);
							break 'b31;
						}
					}
				}
				v197 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, v136, 136);
				v199 = add64(v196, cat_w(v197, R([vdupq_n_u32(0); 8])));
				v201 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v202 = fla((fp as u64).wrapping_add(44544), 152);
				cpy(at((fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v136, 136), &v8, 136);
				v205 = fla((fp as u64).wrapping_add(24320), 152);
				cpy(at((fp as u64).wrapping_add(24320).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v136, 136), &v8, 136);
				{ let i = words8(iota(0)); stjf_u64(v199, |j| (((fp as u64).wrapping_add(24320).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				{ let i = words8(iota(0)); stjf_u64(splat64(v201 as u64), |j| (((fp as u64).wrapping_add(24320).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v213 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, v136, 136);
				v214 = R(core::array::from_fn(|r| vshlq_u32(v213.0[r], vdupq_n_s32(-5))));
				v216 = add_r(v214, mul_r(splat(2u32 as u32), v136));
				v218 = clt_r(v93, v216);
				v219 = bic_r(v8, v218);
				v220 = any(&v219);
				if v220 {
					v425 = sub_r(v93, v216);
					v427 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v219, v136), 136);
					v428 = mul_r(v425, splat(32u32 as u32));
					v430 = cge_r(v428, v427);
					v431 = and_r(v219, v430);
					v432 = orr_r(v218, v431);
					v433 = bic_r(v219, v432);
					v434 = any(&v433);
					if v434 {
						v437 = sub_r(v427, v428);
						v439 = clt_r(splat(32u32 as u32), v437);
						v440 = bic_r(v433, v439);
						v441 = bsl_r(v440, v437, splat(32u32 as u32));
						if v434 {
							if ((0u32 < v60)) {
								(v444, v445, v446) = (v433, 0u32, splat(if v56 { u32::MAX } else { 0 }));
								'l59: loop {
									'b75: {
										v447 = any(&v444);
										if v447 {
											(v456, v457) = (v444, 0u32);
											'l74: loop {
												v458 = fla((fp as u64).wrapping_add(35328), 4);
												v460 = ((v457 as u64)).wrapping_mul(4u64);
												v1140 = v460.wrapping_shl(5u64 as u32);
												{ let v = splat(0u32 as u32); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1140 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v456, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1140 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v463 = bic_r(v456, v432);
												v464 = any(&v463);
												if v464 {
													v470 = v457.wrapping_add(1u32);
													if v464 {
														if ((v470 < 8u32)) {
															(v456, v457) = (v463, v470);
															continue 'l74;
														} else {
															break 'b75;
														}
													} else {
														break 'b75;
													}
												} else {
													break 'b75;
												}
											}
										} else {
											break 'b75;
										}
									}
									v466 = bic_r(v444, v432);
									(v478, v479, v480) = (v466, 0u32, v446);
									'l84: loop {
										'b110: {
											v481 = any(&v478);
											if v481 {
												v488 = clt_r(splat(v479 as u32), v441);
												v489 = and_r(v478, v488);
												v490 = any(&v489);
												if v490 {
													'b131: {
														v493 = add_r(v428, splat(v479 as u32));
														v494 = b9_tape_code(cx, fp.wrapping_add(39936), v489[0], v489[1], v489[2], v489[3], v489[4], v489[5], v489[6], v489[7], v205[0], v205[1], v205[2], v205[3], v205[4], v205[5], v205[6], v205[7], v205[8], v205[9], v205[10], v205[11], v205[12], v205[13], v205[14], v205[15], v493[0], v493[1], v493[2], v493[3], v493[4], v493[5], v493[6], v493[7]);
														if v490 {
															(v497, v498, v499) = (v489, 0u32, v480);
															'l130: loop {
																v500 = v445.wrapping_add(v498);
																if ((v500 >= v60)) {
																	v503 = v499;
																	break 'b131;
																} else {
																	'b175: {
																		v510 = any(&v497);
																		if v510 {
																			'b186: {
																				v515 = (((v10.wrapping_add((((v500 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v516 = (v515 & 255u32);
																				v517 = v515.wrapping_shr(8u32 as u32);
																				if ((v516 == 1u32)) {
																					v525 = lda_u16(v494, v497);
																					v528 = bsl_r(v497, ceq_r(v525, splat(v517 as u32)), v499);
																					(v532, v533) = (v497, v528);
																					break 'b186;
																				} else {
																					if ((v516 == 2u32)) {
																						v537 = lda_u16(add64(v494, splat64(2u64 as u64)), v497);
																						v540 = bsl_r(v497, ceq_r(v537, splat(v517 as u32)), v499);
																						(v532, v533) = (v497, v540);
																						break 'b186;
																					} else {
																						if ((v516 == 3u32)) {
																							v544 = (v517 & 255u32);
																							v545 = v517.wrapping_shr(8u32 as u32);
																							v546 = add64(v494, splat64(4u64 as u64));
																							v547 = lda_u8(v546, v497);
																							v550 = ceq_r(and_r(v547, splat(v544 as u32)), splat(v544 as u32));
																							v551 = v550;
																							v552 = and_r(v497, v551);
																							v553 = lda_u8(v546, v552);
																							v558 = bsl_r(v497, and_r(v550, ceq_r(and_r(v553, splat(v545 as u32)), splat(0u32 as u32))), v499);
																							(v532, v533) = (v497, v558);
																							break 'b186;
																						} else {
																							if ((v516 == 18u32)) {
																								v562 = b1_tape_next(cx, fp.wrapping_add(39936), v497[0], v497[1], v497[2], v497[3], v497[4], v497[5], v497[6], v497[7], v205[0], v205[1], v205[2], v205[3], v205[4], v205[5], v205[6], v205[7], v205[8], v205[9], v205[10], v205[11], v205[12], v205[13], v205[14], v205[15], v493[0], v493[1], v493[2], v493[3], v493[4], v493[5], v493[6], v493[7]);
																								v564 = bsl_r(v497, cne_r(v562, splat(4294967295u32 as u32)), v499);
																								(v532, v533) = (v497, v564);
																								break 'b186;
																							} else {
																								if ((v516 == 22u32)) {
																									v568 = bsl_r(v497, splat(if false { u32::MAX } else { 0 }), v499);
																									v569 = b10_tape_siblings_end(cx, fp.wrapping_add(39936), v497[0], v497[1], v497[2], v497[3], v497[4], v497[5], v497[6], v497[7], v205[0], v205[1], v205[2], v205[3], v205[4], v205[5], v205[6], v205[7], v205[8], v205[9], v205[10], v205[11], v205[12], v205[13], v205[14], v205[15], v493[0], v493[1], v493[2], v493[3], v493[4], v493[5], v493[6], v493[7]);
																									v570 = b2_tape_next_in(cx, fp.wrapping_add(39936), v497[0], v497[1], v497[2], v497[3], v497[4], v497[5], v497[6], v497[7], v205[0], v205[1], v205[2], v205[3], v205[4], v205[5], v205[6], v205[7], v205[8], v205[9], v205[10], v205[11], v205[12], v205[13], v205[14], v205[15], v493[0], v493[1], v493[2], v493[3], v493[4], v493[5], v493[6], v493[7], v569[0], v569[1], v569[2], v569[3], v569[4], v569[5], v569[6], v569[7]);
																									(v574, v575, v576, v577) = (v497, v570, v568, v27);
																									'l238: loop {
																										'b259: {
																											v578 = any(&v574);
																											if v578 {
																												v584 = cne_r(v575, splat(4294967295u32 as u32));
																												v585 = and_r(v574, v584);
																												v586 = any(&v585);
																												if v586 {
																													v589 = b11_tape_flags(cx, fp.wrapping_add(39936), v585[0], v585[1], v585[2], v585[3], v585[4], v585[5], v585[6], v585[7], v205[0], v205[1], v205[2], v205[3], v205[4], v205[5], v205[6], v205[7], v205[8], v205[9], v205[10], v205[11], v205[12], v205[13], v205[14], v205[15], v575[0], v575[1], v575[2], v575[3], v575[4], v575[5], v575[6], v575[7]);
																													v592 = cne_r(and_r(v589, splat(1u32 as u32)), splat(0u32 as u32));
																													v593 = and_r(v585, v592);
																													v594 = bsl_r(v593, splat(if true { u32::MAX } else { 0 }), v576);
																													v595 = orr_r(v577, v593);
																													v596 = bic_r(v585, v595);
																													v597 = bic_r(v596, v432);
																													v598 = any(&v597);
																													if v598 {
																														v601 = b2_tape_next_in(cx, fp.wrapping_add(39936), v597[0], v597[1], v597[2], v597[3], v597[4], v597[5], v597[6], v597[7], v205[0], v205[1], v205[2], v205[3], v205[4], v205[5], v205[6], v205[7], v205[8], v205[9], v205[10], v205[11], v205[12], v205[13], v205[14], v205[15], v575[0], v575[1], v575[2], v575[3], v575[4], v575[5], v575[6], v575[7], v569[0], v569[1], v569[2], v569[3], v569[4], v569[5], v569[6], v569[7]);
																														(v574, v575, v576, v577) = (v597, v601, v594, v595);
																														continue 'l238;
																													} else {
																														v580 = v594;
																														break 'b259;
																													}
																												} else {
																													v580 = v576;
																													break 'b259;
																												}
																											} else {
																												v580 = v576;
																												break 'b259;
																											}
																										}
																										v581 = bic_r(v497, v432);
																										(v532, v533) = (v581, v580);
																										break 'b186;
																									}
																								} else {
																									if ((v516 == 21u32)) {
																										v604 = bsl_r(v497, splat(if false { u32::MAX } else { 0 }), v499);
																										v605 = b3_tape_end_of(cx, fp.wrapping_add(39936), v497[0], v497[1], v497[2], v497[3], v497[4], v497[5], v497[6], v497[7], v205[0], v205[1], v205[2], v205[3], v205[4], v205[5], v205[6], v205[7], v205[8], v205[9], v205[10], v205[11], v205[12], v205[13], v205[14], v205[15], v493[0], v493[1], v493[2], v493[3], v493[4], v493[5], v493[6], v493[7]);
																										v606 = b4_tape_first_child(cx, fp.wrapping_add(39936), v497[0], v497[1], v497[2], v497[3], v497[4], v497[5], v497[6], v497[7], v205[0], v205[1], v205[2], v205[3], v205[4], v205[5], v205[6], v205[7], v205[8], v205[9], v205[10], v205[11], v205[12], v205[13], v205[14], v205[15], v493[0], v493[1], v493[2], v493[3], v493[4], v493[5], v493[6], v493[7]);
																										(v610, v611, v612, v613) = (v497, v606, v604, v27);
																										'l250: loop {
																											'b268: {
																												v614 = any(&v610);
																												if v614 {
																													v620 = cne_r(v611, splat(4294967295u32 as u32));
																													v621 = and_r(v610, v620);
																													v622 = any(&v621);
																													if v622 {
																														v625 = b11_tape_flags(cx, fp.wrapping_add(39936), v621[0], v621[1], v621[2], v621[3], v621[4], v621[5], v621[6], v621[7], v205[0], v205[1], v205[2], v205[3], v205[4], v205[5], v205[6], v205[7], v205[8], v205[9], v205[10], v205[11], v205[12], v205[13], v205[14], v205[15], v611[0], v611[1], v611[2], v611[3], v611[4], v611[5], v611[6], v611[7]);
																														v628 = cne_r(and_r(v625, splat(1u32 as u32)), splat(0u32 as u32));
																														v629 = and_r(v621, v628);
																														v630 = bsl_r(v629, splat(if true { u32::MAX } else { 0 }), v612);
																														v631 = orr_r(v613, v629);
																														v632 = bic_r(v621, v631);
																														v633 = bic_r(v632, v432);
																														v634 = any(&v633);
																														if v634 {
																															v637 = b2_tape_next_in(cx, fp.wrapping_add(39936), v633[0], v633[1], v633[2], v633[3], v633[4], v633[5], v633[6], v633[7], v205[0], v205[1], v205[2], v205[3], v205[4], v205[5], v205[6], v205[7], v205[8], v205[9], v205[10], v205[11], v205[12], v205[13], v205[14], v205[15], v611[0], v611[1], v611[2], v611[3], v611[4], v611[5], v611[6], v611[7], v605[0], v605[1], v605[2], v605[3], v605[4], v605[5], v605[6], v605[7]);
																															(v610, v611, v612, v613) = (v633, v637, v630, v631);
																															continue 'l250;
																														} else {
																															v616 = v630;
																															break 'b268;
																														}
																													} else {
																														v616 = v612;
																														break 'b268;
																													}
																												} else {
																													v616 = v612;
																													break 'b268;
																												}
																											}
																											v617 = bic_r(v497, v432);
																											(v532, v533) = (v617, v616);
																											break 'b186;
																										}
																									} else {
																										if ((v516 == 19u32)) {
																											v640 = b5_tape_size(cx, fp.wrapping_add(39936), v497[0], v497[1], v497[2], v497[3], v497[4], v497[5], v497[6], v497[7], v205[0], v205[1], v205[2], v205[3], v205[4], v205[5], v205[6], v205[7], v205[8], v205[9], v205[10], v205[11], v205[12], v205[13], v205[14], v205[15], v493[0], v493[1], v493[2], v493[3], v493[4], v493[5], v493[6], v493[7]);
																											v642 = bsl_r(v497, cgt_r(v640, splat(1u32 as u32)), v499);
																											(v532, v533) = (v497, v642);
																											break 'b186;
																										} else {
																											v644 = bsl_r(v497, splat(if false { u32::MAX } else { 0 }), v499);
																											(v646, v647, v648, v649) = (v497, 0u32, v644, v27);
																											'l262: loop {
																												'b277: {
																													v650 = any(&v646);
																													if v650 {
																														v656 = lda_u8(add64(v494, splat64(5u64 as u64)), v646);
																														v659 = clt_r(splat(v647 as u32), v656);
																														v660 = and_r(v646, v659);
																														v661 = any(&v660);
																														if v661 {
																															v664 = add64(v494, splat64(8u64 as u64));
																															v667 = add64(v664, splat64((((v647 as u64)).wrapping_mul(2u64)) as u64));
																															v668 = lda_u16(v667, v660);
																															v671 = ceq_r(v668, splat(v517 as u32));
																															v672 = and_r(v660, v671);
																															v673 = bsl_r(v672, splat(if true { u32::MAX } else { 0 }), v648);
																															v674 = orr_r(v649, v672);
																															v675 = bic_r(v660, v674);
																															v676 = bic_r(v675, v432);
																															v677 = lda_u16(v667, v676);
																															v680 = cgt_r(v677, splat(v517 as u32));
																															v681 = and_r(v676, v680);
																															v682 = orr_r(v674, v681);
																															v683 = bic_r(v660, v682);
																															v684 = bic_r(v683, v432);
																															v685 = any(&v684);
																															if v685 {
																																v688 = v647.wrapping_add(1u32);
																																(v646, v647, v648, v649) = (v684, v688, v673, v682);
																																continue 'l262;
																															} else {
																																v652 = v673;
																																break 'b277;
																															}
																														} else {
																															v652 = v648;
																															break 'b277;
																														}
																													} else {
																														v652 = v648;
																														break 'b277;
																													}
																												}
																												v653 = bic_r(v497, v432);
																												(v532, v533) = (v653, v652);
																												break 'b186;
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																			v534 = any(&v532);
																			if v534 {
																				v691 = fla((fp as u64).wrapping_add(35328), 4);
																				v693 = ((v498 as u64)).wrapping_mul(4u64);
																				v1142 = v693.wrapping_shl(5u64 as u32);
																				v694 = add64(v691, splat64(v1142 as u64));
																				v696 = R(core::array::from_fn(|r| vshlq_u32(and_r(v533, splat(1)).0[r], vdupq_n_s32((((v479 as u32) % 32) as i32)))));
																				v697 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1142 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
																				{ let v = orr_r(v697, v696); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1142 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v532, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1142 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v521 = v533;
																				break 'b175;
																			} else {
																				v521 = v533;
																				break 'b175;
																			}
																		} else {
																			v521 = v499;
																			break 'b175;
																		}
																	}
																	v522 = bic_r(v497, v432);
																	v523 = any(&v522);
																	if v523 {
																		v702 = v498.wrapping_add(1u32);
																		if v523 {
																			if ((v702 < 8u32)) {
																				(v497, v498, v499) = (v522, v702, v521);
																				continue 'l130;
																			} else {
																				v503 = v521;
																				break 'b131;
																			}
																		} else {
																			v503 = v521;
																			break 'b131;
																		}
																	} else {
																		v503 = v521;
																		break 'b131;
																	}
																}
															}
														} else {
															v503 = v480;
															break 'b131;
														}
													}
													v504 = bic_r(v489, v432);
													v505 = any(&v504);
													if v505 {
														v710 = v479.wrapping_add(1u32);
														(v478, v479, v480) = (v504, v710, v503);
														continue 'l84;
													} else {
														v483 = v503;
														break 'b110;
													}
												} else {
													v483 = v480;
													break 'b110;
												}
											} else {
												v483 = v480;
												break 'b110;
											}
										}
										'b134: {
											v484 = bic_r(v466, v432);
											v485 = any(&v484);
											if v485 {
												if v485 {
													v734 = (words8(and_r(bsl_r(v484, splat(if ((v445.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v484) & 31] as i32);
													if ((v734 != 0)) {
														v715 = 0u32;
														'l164: loop {
															v717 = v445.wrapping_add(v715).wrapping_mul(v62);
															v719 = add_r(add_r(splat(v717 as u32), v216), v425);
															v722 = add64(splat64(v11 as u64), mul64(cat_w(v719, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v723 = fla((fp as u64).wrapping_add(35328), 4);
															v725 = ((v715 as u64)).wrapping_mul(4u64);
															v1144 = v725.wrapping_shl(5u64 as u32);
															v727 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1144 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
															{ let i = words8(v719); stj_u32(v484, v727, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v485 {
																v740 = v715.wrapping_add(1u32);
																if v485 {
																	'b217: {
																		v743 = (v740 < 8u32);
																		if v743 {
																			v748 = bsl_r(v484, splat(if ((v445.wrapping_add(v740) < v60)) { u32::MAX } else { 0 }), splat(if v743 { u32::MAX } else { 0 }));
																			v751 = v748;
																			break 'b217;
																		} else {
																			v751 = splat(if v743 { u32::MAX } else { 0 });
																			break 'b217;
																		}
																	}
																	v753 = (words8(and_r(v751, splat(1)))[first(&v484) & 31] as i32);
																	if ((v753 != 0)) {
																		v715 = v740;
																		continue 'l164;
																	} else {
																		break 'b134;
																	}
																} else {
																	break 'b134;
																}
															} else {
																break 'b134;
															}
														}
													} else {
														break 'b134;
													}
												} else {
													break 'b134;
												}
											} else {
												break 'b134;
											}
										}
										v454 = any(&v466);
										if v454 {
											v758 = v445.wrapping_add(8u32);
											if v454 {
												if ((v758 < v60)) {
													(v444, v445, v446) = (v466, v758, v483);
													continue 'l59;
												} else {
													return;
												}
											} else {
												return;
											}
										} else {
											return;
										}
									}
								}
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				} else {
					return;
				}
			} else {
				v1108 = (((v94 as u64)) as *const u64).read_unaligned();
				v1109 = (((v144 as u64)) as *const u64).read_unaligned();
				v1111 = (((v1109.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1113 = v1108.wrapping_sub(((v1111 as u64)));
				v1114 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, v136, 136);
				v1116 = add64(splat64(v1113 as u64), cat_w(v1114, R([vdupq_n_u32(0); 8])));
				v1118 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v1119 = fla((fp as u64).wrapping_add(44544), 152);
				cpy(at((fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v136, 136), &v8, 136);
				v1122 = fla((fp as u64).wrapping_add(24320), 152);
				cpy(at((fp as u64).wrapping_add(24320).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v136, 136), &v8, 136);
				{ let i = words8(iota(0)); stjf_u64(v1116, |j| (((fp as u64).wrapping_add(24320).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				{ let i = words8(iota(0)); stjf_u64(splat64(v1118 as u64), |j| (((fp as u64).wrapping_add(24320).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1130 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, v136, 136);
				v1131 = R(core::array::from_fn(|r| vshlq_u32(v1130.0[r], vdupq_n_s32(-5))));
				v1133 = add_r(v1131, mul_r(splat(2u32 as u32), v136));
				v1135 = clt_r(v93, v1133);
				v1136 = bic_r(v8, v1135);
				v1137 = any(&v1136);
				if v1137 {
					v766 = sub_r(v93, v1133);
					v768 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1136, v136), 136);
					v769 = mul_r(v766, splat(32u32 as u32));
					v771 = cge_r(v769, v768);
					v772 = and_r(v1136, v771);
					v773 = orr_r(v1135, v772);
					v774 = bic_r(v1136, v773);
					v775 = any(&v774);
					if v775 {
						v778 = sub_r(v768, v769);
						v780 = clt_r(splat(32u32 as u32), v778);
						v781 = bic_r(v774, v780);
						v782 = bsl_r(v781, v778, splat(32u32 as u32));
						if v775 {
							if ((0u32 < v60)) {
								(v785, v786, v787) = (v774, 0u32, splat(if v56 { u32::MAX } else { 0 }));
								'l40: loop {
									'b51: {
										v788 = any(&v785);
										if v788 {
											(v797, v798) = (v785, 0u32);
											'l50: loop {
												v799 = fla((fp as u64).wrapping_add(35328), 4);
												v801 = ((v798 as u64)).wrapping_mul(4u64);
												v1146 = v801.wrapping_shl(5u64 as u32);
												{ let v = splat(0u32 as u32); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1146 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v797, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1146 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v804 = bic_r(v797, v773);
												v805 = any(&v804);
												if v805 {
													v811 = v798.wrapping_add(1u32);
													if v805 {
														if ((v811 < 8u32)) {
															(v797, v798) = (v804, v811);
															continue 'l50;
														} else {
															break 'b51;
														}
													} else {
														break 'b51;
													}
												} else {
													break 'b51;
												}
											}
										} else {
											break 'b51;
										}
									}
									v807 = bic_r(v785, v773);
									(v819, v820, v821) = (v807, 0u32, v787);
									'l58: loop {
										'b73: {
											v822 = any(&v819);
											if v822 {
												v829 = clt_r(splat(v820 as u32), v782);
												v830 = and_r(v819, v829);
												v831 = any(&v830);
												if v831 {
													'b88: {
														v834 = add_r(v769, splat(v820 as u32));
														v835 = b9_tape_code(cx, fp.wrapping_add(39936), v830[0], v830[1], v830[2], v830[3], v830[4], v830[5], v830[6], v830[7], v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v1122[8], v1122[9], v1122[10], v1122[11], v1122[12], v1122[13], v1122[14], v1122[15], v834[0], v834[1], v834[2], v834[3], v834[4], v834[5], v834[6], v834[7]);
														if v831 {
															(v838, v839, v840) = (v830, 0u32, v821);
															'l87: loop {
																v841 = v786.wrapping_add(v839);
																if ((v841 >= v60)) {
																	v844 = v840;
																	break 'b88;
																} else {
																	'b125: {
																		v851 = any(&v838);
																		if v851 {
																			'b137: {
																				v856 = (((v10.wrapping_add((((v841 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v857 = (v856 & 255u32);
																				v858 = v856.wrapping_shr(8u32 as u32);
																				if ((v857 == 1u32)) {
																					v866 = lda_u16(v835, v838);
																					v869 = bsl_r(v838, ceq_r(v866, splat(v858 as u32)), v840);
																					(v873, v874) = (v838, v869);
																					break 'b137;
																				} else {
																					if ((v857 == 2u32)) {
																						v878 = lda_u16(add64(v835, splat64(2u64 as u64)), v838);
																						v881 = bsl_r(v838, ceq_r(v878, splat(v858 as u32)), v840);
																						(v873, v874) = (v838, v881);
																						break 'b137;
																					} else {
																						if ((v857 == 3u32)) {
																							v885 = (v858 & 255u32);
																							v886 = v858.wrapping_shr(8u32 as u32);
																							v887 = add64(v835, splat64(4u64 as u64));
																							v888 = lda_u8(v887, v838);
																							v891 = ceq_r(and_r(v888, splat(v885 as u32)), splat(v885 as u32));
																							v892 = v891;
																							v893 = and_r(v838, v892);
																							v894 = lda_u8(v887, v893);
																							v899 = bsl_r(v838, and_r(v891, ceq_r(and_r(v894, splat(v886 as u32)), splat(0u32 as u32))), v840);
																							(v873, v874) = (v838, v899);
																							break 'b137;
																						} else {
																							if ((v857 == 18u32)) {
																								v903 = b1_tape_next(cx, fp.wrapping_add(39936), v838[0], v838[1], v838[2], v838[3], v838[4], v838[5], v838[6], v838[7], v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v1122[8], v1122[9], v1122[10], v1122[11], v1122[12], v1122[13], v1122[14], v1122[15], v834[0], v834[1], v834[2], v834[3], v834[4], v834[5], v834[6], v834[7]);
																								v905 = bsl_r(v838, cne_r(v903, splat(4294967295u32 as u32)), v840);
																								(v873, v874) = (v838, v905);
																								break 'b137;
																							} else {
																								if ((v857 == 22u32)) {
																									v909 = bsl_r(v838, splat(if false { u32::MAX } else { 0 }), v840);
																									v910 = b10_tape_siblings_end(cx, fp.wrapping_add(39936), v838[0], v838[1], v838[2], v838[3], v838[4], v838[5], v838[6], v838[7], v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v1122[8], v1122[9], v1122[10], v1122[11], v1122[12], v1122[13], v1122[14], v1122[15], v834[0], v834[1], v834[2], v834[3], v834[4], v834[5], v834[6], v834[7]);
																									v911 = b2_tape_next_in(cx, fp.wrapping_add(39936), v838[0], v838[1], v838[2], v838[3], v838[4], v838[5], v838[6], v838[7], v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v1122[8], v1122[9], v1122[10], v1122[11], v1122[12], v1122[13], v1122[14], v1122[15], v834[0], v834[1], v834[2], v834[3], v834[4], v834[5], v834[6], v834[7], v910[0], v910[1], v910[2], v910[3], v910[4], v910[5], v910[6], v910[7]);
																									(v915, v916, v917, v918) = (v838, v911, v909, v27);
																									'l195: loop {
																										'b221: {
																											v919 = any(&v915);
																											if v919 {
																												v925 = cne_r(v916, splat(4294967295u32 as u32));
																												v926 = and_r(v915, v925);
																												v927 = any(&v926);
																												if v927 {
																													v930 = b11_tape_flags(cx, fp.wrapping_add(39936), v926[0], v926[1], v926[2], v926[3], v926[4], v926[5], v926[6], v926[7], v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v1122[8], v1122[9], v1122[10], v1122[11], v1122[12], v1122[13], v1122[14], v1122[15], v916[0], v916[1], v916[2], v916[3], v916[4], v916[5], v916[6], v916[7]);
																													v933 = cne_r(and_r(v930, splat(1u32 as u32)), splat(0u32 as u32));
																													v934 = and_r(v926, v933);
																													v935 = bsl_r(v934, splat(if true { u32::MAX } else { 0 }), v917);
																													v936 = orr_r(v918, v934);
																													v937 = bic_r(v926, v936);
																													v938 = bic_r(v937, v773);
																													v939 = any(&v938);
																													if v939 {
																														v942 = b2_tape_next_in(cx, fp.wrapping_add(39936), v938[0], v938[1], v938[2], v938[3], v938[4], v938[5], v938[6], v938[7], v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v1122[8], v1122[9], v1122[10], v1122[11], v1122[12], v1122[13], v1122[14], v1122[15], v916[0], v916[1], v916[2], v916[3], v916[4], v916[5], v916[6], v916[7], v910[0], v910[1], v910[2], v910[3], v910[4], v910[5], v910[6], v910[7]);
																														(v915, v916, v917, v918) = (v938, v942, v935, v936);
																														continue 'l195;
																													} else {
																														v921 = v935;
																														break 'b221;
																													}
																												} else {
																													v921 = v917;
																													break 'b221;
																												}
																											} else {
																												v921 = v917;
																												break 'b221;
																											}
																										}
																										v922 = bic_r(v838, v773);
																										(v873, v874) = (v922, v921);
																										break 'b137;
																									}
																								} else {
																									if ((v857 == 21u32)) {
																										v945 = bsl_r(v838, splat(if false { u32::MAX } else { 0 }), v840);
																										v946 = b3_tape_end_of(cx, fp.wrapping_add(39936), v838[0], v838[1], v838[2], v838[3], v838[4], v838[5], v838[6], v838[7], v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v1122[8], v1122[9], v1122[10], v1122[11], v1122[12], v1122[13], v1122[14], v1122[15], v834[0], v834[1], v834[2], v834[3], v834[4], v834[5], v834[6], v834[7]);
																										v947 = b4_tape_first_child(cx, fp.wrapping_add(39936), v838[0], v838[1], v838[2], v838[3], v838[4], v838[5], v838[6], v838[7], v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v1122[8], v1122[9], v1122[10], v1122[11], v1122[12], v1122[13], v1122[14], v1122[15], v834[0], v834[1], v834[2], v834[3], v834[4], v834[5], v834[6], v834[7]);
																										(v951, v952, v953, v954) = (v838, v947, v945, v27);
																										'l210: loop {
																											'b235: {
																												v955 = any(&v951);
																												if v955 {
																													v961 = cne_r(v952, splat(4294967295u32 as u32));
																													v962 = and_r(v951, v961);
																													v963 = any(&v962);
																													if v963 {
																														v966 = b11_tape_flags(cx, fp.wrapping_add(39936), v962[0], v962[1], v962[2], v962[3], v962[4], v962[5], v962[6], v962[7], v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v1122[8], v1122[9], v1122[10], v1122[11], v1122[12], v1122[13], v1122[14], v1122[15], v952[0], v952[1], v952[2], v952[3], v952[4], v952[5], v952[6], v952[7]);
																														v969 = cne_r(and_r(v966, splat(1u32 as u32)), splat(0u32 as u32));
																														v970 = and_r(v962, v969);
																														v971 = bsl_r(v970, splat(if true { u32::MAX } else { 0 }), v953);
																														v972 = orr_r(v954, v970);
																														v973 = bic_r(v962, v972);
																														v974 = bic_r(v973, v773);
																														v975 = any(&v974);
																														if v975 {
																															v978 = b2_tape_next_in(cx, fp.wrapping_add(39936), v974[0], v974[1], v974[2], v974[3], v974[4], v974[5], v974[6], v974[7], v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v1122[8], v1122[9], v1122[10], v1122[11], v1122[12], v1122[13], v1122[14], v1122[15], v952[0], v952[1], v952[2], v952[3], v952[4], v952[5], v952[6], v952[7], v946[0], v946[1], v946[2], v946[3], v946[4], v946[5], v946[6], v946[7]);
																															(v951, v952, v953, v954) = (v974, v978, v971, v972);
																															continue 'l210;
																														} else {
																															v957 = v971;
																															break 'b235;
																														}
																													} else {
																														v957 = v953;
																														break 'b235;
																													}
																												} else {
																													v957 = v953;
																													break 'b235;
																												}
																											}
																											v958 = bic_r(v838, v773);
																											(v873, v874) = (v958, v957);
																											break 'b137;
																										}
																									} else {
																										if ((v857 == 19u32)) {
																											v981 = b5_tape_size(cx, fp.wrapping_add(39936), v838[0], v838[1], v838[2], v838[3], v838[4], v838[5], v838[6], v838[7], v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v1122[8], v1122[9], v1122[10], v1122[11], v1122[12], v1122[13], v1122[14], v1122[15], v834[0], v834[1], v834[2], v834[3], v834[4], v834[5], v834[6], v834[7]);
																											v983 = bsl_r(v838, cgt_r(v981, splat(1u32 as u32)), v840);
																											(v873, v874) = (v838, v983);
																											break 'b137;
																										} else {
																											v985 = bsl_r(v838, splat(if false { u32::MAX } else { 0 }), v840);
																											(v987, v988, v989, v990) = (v838, 0u32, v985, v27);
																											'l224: loop {
																												'b247: {
																													v991 = any(&v987);
																													if v991 {
																														v997 = lda_u8(add64(v835, splat64(5u64 as u64)), v987);
																														v1000 = clt_r(splat(v988 as u32), v997);
																														v1001 = and_r(v987, v1000);
																														v1002 = any(&v1001);
																														if v1002 {
																															v1005 = add64(v835, splat64(8u64 as u64));
																															v1008 = add64(v1005, splat64((((v988 as u64)).wrapping_mul(2u64)) as u64));
																															v1009 = lda_u16(v1008, v1001);
																															v1012 = ceq_r(v1009, splat(v858 as u32));
																															v1013 = and_r(v1001, v1012);
																															v1014 = bsl_r(v1013, splat(if true { u32::MAX } else { 0 }), v989);
																															v1015 = orr_r(v990, v1013);
																															v1016 = bic_r(v1001, v1015);
																															v1017 = bic_r(v1016, v773);
																															v1018 = lda_u16(v1008, v1017);
																															v1021 = cgt_r(v1018, splat(v858 as u32));
																															v1022 = and_r(v1017, v1021);
																															v1023 = orr_r(v1015, v1022);
																															v1024 = bic_r(v1001, v1023);
																															v1025 = bic_r(v1024, v773);
																															v1026 = any(&v1025);
																															if v1026 {
																																v1029 = v988.wrapping_add(1u32);
																																(v987, v988, v989, v990) = (v1025, v1029, v1014, v1023);
																																continue 'l224;
																															} else {
																																v993 = v1014;
																																break 'b247;
																															}
																														} else {
																															v993 = v989;
																															break 'b247;
																														}
																													} else {
																														v993 = v989;
																														break 'b247;
																													}
																												}
																												v994 = bic_r(v838, v773);
																												(v873, v874) = (v994, v993);
																												break 'b137;
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																			v875 = any(&v873);
																			if v875 {
																				v1032 = fla((fp as u64).wrapping_add(35328), 4);
																				v1034 = ((v839 as u64)).wrapping_mul(4u64);
																				v1148 = v1034.wrapping_shl(5u64 as u32);
																				v1035 = add64(v1032, splat64(v1148 as u64));
																				v1037 = R(core::array::from_fn(|r| vshlq_u32(and_r(v874, splat(1)).0[r], vdupq_n_s32((((v820 as u32) % 32) as i32)))));
																				v1038 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1148 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
																				{ let v = orr_r(v1038, v1037); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1148 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v873, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1148 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v862 = v874;
																				break 'b125;
																			} else {
																				v862 = v874;
																				break 'b125;
																			}
																		} else {
																			v862 = v840;
																			break 'b125;
																		}
																	}
																	v863 = bic_r(v838, v773);
																	v864 = any(&v863);
																	if v864 {
																		v1043 = v839.wrapping_add(1u32);
																		if v864 {
																			if ((v1043 < 8u32)) {
																				(v838, v839, v840) = (v863, v1043, v862);
																				continue 'l87;
																			} else {
																				v844 = v862;
																				break 'b88;
																			}
																		} else {
																			v844 = v862;
																			break 'b88;
																		}
																	} else {
																		v844 = v862;
																		break 'b88;
																	}
																}
															}
														} else {
															v844 = v821;
															break 'b88;
														}
													}
													v845 = bic_r(v830, v773);
													v846 = any(&v845);
													if v846 {
														v1051 = v820.wrapping_add(1u32);
														(v819, v820, v821) = (v845, v1051, v844);
														continue 'l58;
													} else {
														v824 = v844;
														break 'b73;
													}
												} else {
													v824 = v821;
													break 'b73;
												}
											} else {
												v824 = v821;
												break 'b73;
											}
										}
										'b91: {
											v825 = bic_r(v807, v773);
											v826 = any(&v825);
											if v826 {
												if v826 {
													v1075 = (words8(and_r(bsl_r(v825, splat(if ((v786.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v825) & 31] as i32);
													if ((v1075 != 0)) {
														v1056 = 0u32;
														'l114: loop {
															v1058 = v786.wrapping_add(v1056).wrapping_mul(v62);
															v1060 = add_r(add_r(splat(v1058 as u32), v1133), v766);
															v1063 = add64(splat64(v11 as u64), mul64(cat_w(v1060, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v1064 = fla((fp as u64).wrapping_add(35328), 4);
															v1066 = ((v1056 as u64)).wrapping_mul(4u64);
															v1150 = v1066.wrapping_shl(5u64 as u32);
															v1068 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1150 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
															{ let i = words8(v1060); stj_u32(v825, v1068, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v826 {
																v1081 = v1056.wrapping_add(1u32);
																if v826 {
																	'b172: {
																		v1084 = (v1081 < 8u32);
																		if v1084 {
																			v1089 = bsl_r(v825, splat(if ((v786.wrapping_add(v1081) < v60)) { u32::MAX } else { 0 }), splat(if v1084 { u32::MAX } else { 0 }));
																			v1092 = v1089;
																			break 'b172;
																		} else {
																			v1092 = splat(if v1084 { u32::MAX } else { 0 });
																			break 'b172;
																		}
																	}
																	v1094 = (words8(and_r(v1092, splat(1)))[first(&v825) & 31] as i32);
																	if ((v1094 != 0)) {
																		v1056 = v1081;
																		continue 'l114;
																	} else {
																		break 'b91;
																	}
																} else {
																	break 'b91;
																}
															} else {
																break 'b91;
															}
														}
													} else {
														break 'b91;
													}
												} else {
													break 'b91;
												}
											} else {
												break 'b91;
											}
										}
										v795 = any(&v807);
										if v795 {
											v1099 = v786.wrapping_add(8u32);
											if v795 {
												if ((v1099 < v60)) {
													(v785, v786, v787) = (v807, v1099, v824);
													continue 'l40;
												} else {
													return;
												}
											} else {
												return;
											}
										} else {
											return;
										}
									}
								}
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				} else {
					return;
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
pub unsafe fn label_leaves_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 75776);
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		fill(fp, argv, &[(0, 0, 8, true, true)]);
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_label_leaves_f(cx);
		} else {
			b0_label_leaves_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

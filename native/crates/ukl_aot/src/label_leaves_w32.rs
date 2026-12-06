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
/// The kernel's arguments into its frame (`argv`'s each): `(argument, offset, bytes, each lane's)`, each lane's at
/// its place and the lane times its bytes, else once, in the first lane's.
#[inline(never)]
unsafe fn fill(fp: *mut u8, argv: *const *const u8, at: &[(usize, usize, usize, bool)]) {
	for &(j, off, n, each) in at {
		let s = argv.wrapping_add(j).read_unaligned();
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
		v36 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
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
				v135 = sub_r(R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(add_r(v132, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v95);
				v137 = clt_r(splat(4u32 as u32), v135);
				v138 = bic_r(v69, v137);
				v139 = bsl_r(v138, v135, splat(4u32 as u32));
				v141 = and_r(R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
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
					v269 = and_r(R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(v267.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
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
		v40 = and_r(R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-(((v38 as u32) % 32) as i32))))), splat(15u32 as u32));
		v41 = 1u32.wrapping_add(a3);
		v42 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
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
				v64 = sub_r(v62, R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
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
				v187 = sub_r(R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(add_r(v184, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v145);
				v189 = clt_r(splat(4u32 as u32), v187);
				v190 = bic_r(v98, v189);
				v191 = bsl_r(v190, v187, splat(4u32 as u32));
				v193 = and_r(R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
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
					v323 = and_r(R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(v319.0[r], vdupq_n_s32(-(((v321 as u32) % 32) as i32))))), splat(15u32 as u32));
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
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: bool;
	let mut v168: R<8>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v150: R<8>;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v158: bool;
	let mut v185: u64;
	let mut v186: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v193: R<8>;
	let mut v194: u64;
	let mut v195: R<8>;
	let mut v198: R<16>;
	let mut v202: R<16>;
	let mut v200: bool;
	let mut v203: R<8>;
	let mut v205: R<16>;
	let mut v207: u64;
	let mut v208: R<16>;
	let mut v209: R<16>;
	let mut v211: R<16>;
	let mut v218: R<16>;
	let mut v222: R<8>;
	let mut v223: R<8>;
	let mut v225: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: bool;
	let mut v232: u64;
	let mut v234: u32;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v238: bool;
	let mut v435: R<8>;
	let mut v437: R<8>;
	let mut v438: R<8>;
	let mut v440: R<8>;
	let mut v441: R<8>;
	let mut v442: R<8>;
	let mut v443: R<8>;
	let mut v444: bool;
	let mut v242: u64;
	let mut v243: u64;
	let mut v245: u32;
	let mut v248: R<16>;
	let mut v249: R<8>;
	let mut v252: R<8>;
	let mut v253: R<16>;
	let mut v447: R<8>;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v451: R<8>;
	let mut v254: R<8>;
	let mut v257: R<16>;
	let mut v259: bool;
	let mut v454: R<8>;
	let mut v455: u32;
	let mut v456: R<8>;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: bool;
	let mut v457: bool;
	let mut v271: u64;
	let mut v272: u64;
	let mut v274: u32;
	let mut v277: R<16>;
	let mut v278: R<8>;
	let mut v281: R<8>;
	let mut v282: R<16>;
	let mut v466: R<8>;
	let mut v467: u32;
	let mut v283: R<8>;
	let mut v468: R<16>;
	let mut v470: u64;
	let mut v777: u64;
	let mut v473: R<8>;
	let mut v474: bool;
	let mut v476: R<8>;
	let mut v488: R<8>;
	let mut v489: u32;
	let mut v490: R<8>;
	let mut v286: R<16>;
	let mut v288: bool;
	let mut v480: u32;
	let mut v491: bool;
	let mut v290: u64;
	let mut v292: u32;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v296: bool;
	let mut v498: R<8>;
	let mut v499: R<8>;
	let mut v500: bool;
	let mut v493: R<8>;
	let mut v300: u64;
	let mut v301: u64;
	let mut v303: u32;
	let mut v306: R<16>;
	let mut v307: R<8>;
	let mut v310: R<8>;
	let mut v311: R<16>;
	let mut v503: R<8>;
	let mut v504: R<16>;
	let mut v494: R<8>;
	let mut v495: bool;
	let mut v312: R<8>;
	let mut v507: R<8>;
	let mut v508: u32;
	let mut v509: R<8>;
	let mut v513: R<8>;
	let mut v315: R<16>;
	let mut v317: bool;
	let mut v510: u32;
	let mut v514: R<8>;
	let mut v515: bool;
	let mut v744: i32;
	let mut v464: bool;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v325: bool;
	let mut v520: bool;
	let mut v720: u32;
	let mut v725: u32;
	let mut v768: u32;
	let mut v329: u64;
	let mut v330: u64;
	let mut v332: u32;
	let mut v335: R<16>;
	let mut v336: R<8>;
	let mut v339: R<8>;
	let mut v340: R<16>;
	let mut v525: u32;
	let mut v526: u32;
	let mut v527: u32;
	let mut v531: R<8>;
	let mut v727: u32;
	let mut v729: R<8>;
	let mut v732: R<16>;
	let mut v733: R<16>;
	let mut v735: u64;
	let mut v781: u64;
	let mut v737: R<8>;
	let mut v341: R<8>;
	let mut v535: R<8>;
	let mut v538: R<8>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v532: R<8>;
	let mut v533: bool;
	let mut v750: u32;
	let mut v344: R<16>;
	let mut v346: bool;
	let mut v544: bool;
	let mut v547: R<8>;
	let mut v550: R<8>;
	let mut v712: u32;
	let mut v753: bool;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v354: bool;
	let mut v701: R<16>;
	let mut v703: u64;
	let mut v779: u64;
	let mut v704: R<16>;
	let mut v706: R<8>;
	let mut v707: R<8>;
	let mut v554: u32;
	let mut v555: u32;
	let mut v556: R<16>;
	let mut v557: R<8>;
	let mut v560: R<8>;
	let mut v561: R<8>;
	let mut v562: R<8>;
	let mut v563: R<8>;
	let mut v568: R<8>;
	let mut v758: R<8>;
	let mut v761: R<8>;
	let mut v358: u64;
	let mut v359: u64;
	let mut v361: u32;
	let mut v364: R<16>;
	let mut v365: R<8>;
	let mut v368: R<8>;
	let mut v369: R<16>;
	let mut v572: R<8>;
	let mut v574: R<8>;
	let mut v763: i32;
	let mut v370: R<8>;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v584: R<8>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v373: R<16>;
	let mut v375: bool;
	let mut v588: bool;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: R<8>;
	let mut v620: R<8>;
	let mut v621: R<8>;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v377: u64;
	let mut v379: u32;
	let mut v381: R<8>;
	let mut v382: R<8>;
	let mut v383: bool;
	let mut v594: R<8>;
	let mut v595: R<8>;
	let mut v596: bool;
	let mut v590: R<8>;
	let mut v624: bool;
	let mut v650: R<8>;
	let mut v652: R<8>;
	let mut v654: R<8>;
	let mut v656: R<8>;
	let mut v657: u32;
	let mut v658: R<8>;
	let mut v659: R<8>;
	let mut v387: u64;
	let mut v388: u64;
	let mut v390: u32;
	let mut v393: R<16>;
	let mut v394: R<8>;
	let mut v397: R<8>;
	let mut v398: R<16>;
	let mut v599: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v608: bool;
	let mut v591: R<8>;
	let mut v630: R<8>;
	let mut v631: R<8>;
	let mut v632: bool;
	let mut v626: R<8>;
	let mut v660: bool;
	let mut v399: R<8>;
	let mut v611: R<8>;
	let mut v635: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v641: R<8>;
	let mut v642: R<8>;
	let mut v643: R<8>;
	let mut v644: bool;
	let mut v627: R<8>;
	let mut v666: R<8>;
	let mut v669: R<8>;
	let mut v670: R<8>;
	let mut v671: bool;
	let mut v662: R<8>;
	let mut v402: R<16>;
	let mut v404: bool;
	let mut v647: R<8>;
	let mut v674: R<16>;
	let mut v677: R<16>;
	let mut v678: R<8>;
	let mut v681: R<8>;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v684: R<8>;
	let mut v685: R<8>;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v690: R<8>;
	let mut v691: R<8>;
	let mut v692: R<8>;
	let mut v693: R<8>;
	let mut v694: R<8>;
	let mut v695: bool;
	let mut v663: R<8>;
	let mut v406: u64;
	let mut v408: u32;
	let mut v410: R<8>;
	let mut v411: R<8>;
	let mut v412: bool;
	let mut v698: u32;
	let mut v416: u64;
	let mut v417: u64;
	let mut v419: u32;
	let mut v422: R<16>;
	let mut v423: R<8>;
	let mut v426: R<8>;
	let mut v427: R<16>;
	let mut v428: R<8>;
	let mut v431: R<16>;
	let mut v433: R<16>;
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
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (fp as u64).wrapping_add(42752);
	core::ptr::copy((v116 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v122 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	v126 = v9.wrapping_add(((((v122 & ((!63u64)))) as u64)));
	v127 = (fp as u64).wrapping_add(45568);
	v128 = v127.wrapping_add(0u64);
	v129 = v118.wrapping_add(0u64);
	core::ptr::copy((v129 as u64) as *const u8, (v128 as u64) as *mut u8, 72);
	(((v127.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v126);
	v133 = (fp as u64).wrapping_add(14336);
	core::ptr::copy((v127 as u64) as *const u8, (v133 as u64) as *mut u8, 80);
	core::ptr::copy((v133 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v140, v141, v142) = (v8, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v143 = any(&v140);
				if v143 {
					v162 = cgt_r(sub_r(v141, v142), splat(1u32 as u32));
					v163 = and_r(v140, v162);
					v164 = any(&v163);
					if v164 {
						v168 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1))));
						v173 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v163, v168), 136);
						v174 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-5))));
						v178 = cle_r(add_r(v174, mul_r(splat(2u32 as u32), v168)), v93);
						v179 = and_r(v163, v178);
						v180 = bic_r(v163, v178);
						v181 = bsl_r(v179, v168, v142);
						v182 = bsl_r(v180, v168, v141);
						(v140, v141, v142) = (v163, v182, v181);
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
				v148 = fla((fp as u64).wrapping_add(24320), 152);
				v150 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v8, v142), 136);
				v151 = v94.wrapping_add(64u64);
				v152 = (((v151 as u64)) as *const u64).read_unaligned();
				v154 = (((v152.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = ceq_r(splat(v154 as u32), v150);
				v157 = and_r(v8, v156);
				v158 = any(&v157);
				if v158 {
					v185 = (((v94 as u64)) as *const u64).read_unaligned();
					v186 = (((v151 as u64)) as *const u64).read_unaligned();
					v188 = (((v186.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v190 = v185.wrapping_sub(((v188 as u64)));
					(v193, v194) = (v157, v190);
					break 'b20;
				} else {
					(v193, v194) = (v27, v44);
					break 'b20;
				}
			}
			'b23: {
				v195 = bic_r(v8, v193);
				if ((v154 == 0u32)) {
					v198 = bsl_w(v195, splat64(0u64 as u64), splat64(v194 as u64));
					v202 = v198;
					break 'b23;
				} else {
					v200 = any(&v195);
					if v200 {
						'b32: {
							v232 = (((v151 as u64)) as *const u64).read_unaligned();
							v234 = (((v232.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v236 = ceq_r(splat(v234 as u32), v150);
							v237 = and_r(v195, v236);
							v238 = any(&v237);
							if v238 {
								v242 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v243 = (((v151 as u64)) as *const u64).read_unaligned();
								v245 = (((v243.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v248 = bsl_w(v237, splat64(v242.wrapping_sub(((v245 as u64))) as u64), splat64(v194 as u64));
								v249 = orr_r(v193, v237);
								(v252, v253) = (v249, v248);
								break 'b32;
							} else {
								(v252, v253) = (v193, splat64(v194 as u64));
								break 'b32;
							}
						}
						v254 = bic_r(v195, v252);
						if ((v234 == 0u32)) {
							v257 = bsl_w(v254, splat64(0u64 as u64), v253);
							v202 = v257;
							break 'b23;
						} else {
							v259 = any(&v254);
							if v259 {
								'b46: {
									v261 = (((v151 as u64)) as *const u64).read_unaligned();
									v263 = (((v261.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v265 = ceq_r(splat(v263 as u32), v150);
									v266 = and_r(v254, v265);
									v267 = any(&v266);
									if v267 {
										v271 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v272 = (((v151 as u64)) as *const u64).read_unaligned();
										v274 = (((v272.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v277 = bsl_w(v266, splat64(v271.wrapping_sub(((v274 as u64))) as u64), v253);
										v278 = orr_r(v252, v266);
										(v281, v282) = (v278, v277);
										break 'b46;
									} else {
										(v281, v282) = (v252, v253);
										break 'b46;
									}
								}
								v283 = bic_r(v254, v281);
								if ((v263 == 0u32)) {
									v286 = bsl_w(v283, splat64(0u64 as u64), v282);
									v202 = v286;
									break 'b23;
								} else {
									v288 = any(&v283);
									if v288 {
										'b67: {
											v290 = (((v151 as u64)) as *const u64).read_unaligned();
											v292 = (((v290.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v294 = ceq_r(splat(v292 as u32), v150);
											v295 = and_r(v283, v294);
											v296 = any(&v295);
											if v296 {
												v300 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v301 = (((v151 as u64)) as *const u64).read_unaligned();
												v303 = (((v301.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v306 = bsl_w(v295, splat64(v300.wrapping_sub(((v303 as u64))) as u64), v282);
												v307 = orr_r(v281, v295);
												(v310, v311) = (v307, v306);
												break 'b67;
											} else {
												(v310, v311) = (v281, v282);
												break 'b67;
											}
										}
										v312 = bic_r(v283, v310);
										if ((v292 == 0u32)) {
											v315 = bsl_w(v312, splat64(0u64 as u64), v311);
											v202 = v315;
											break 'b23;
										} else {
											v317 = any(&v312);
											if v317 {
												'b96: {
													v319 = (((v151 as u64)) as *const u64).read_unaligned();
													v321 = (((v319.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v323 = ceq_r(splat(v321 as u32), v150);
													v324 = and_r(v312, v323);
													v325 = any(&v324);
													if v325 {
														v329 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v330 = (((v151 as u64)) as *const u64).read_unaligned();
														v332 = (((v330.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v335 = bsl_w(v324, splat64(v329.wrapping_sub(((v332 as u64))) as u64), v311);
														v336 = orr_r(v310, v324);
														(v339, v340) = (v336, v335);
														break 'b96;
													} else {
														(v339, v340) = (v310, v311);
														break 'b96;
													}
												}
												v341 = bic_r(v312, v339);
												if ((v321 == 0u32)) {
													v344 = bsl_w(v341, splat64(0u64 as u64), v340);
													v202 = v344;
													break 'b23;
												} else {
													v346 = any(&v341);
													if v346 {
														'b130: {
															v348 = (((v151 as u64)) as *const u64).read_unaligned();
															v350 = (((v348.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v352 = ceq_r(splat(v350 as u32), v150);
															v353 = and_r(v341, v352);
															v354 = any(&v353);
															if v354 {
																v358 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v359 = (((v151 as u64)) as *const u64).read_unaligned();
																v361 = (((v359.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v364 = bsl_w(v353, splat64(v358.wrapping_sub(((v361 as u64))) as u64), v340);
																v365 = orr_r(v339, v353);
																(v368, v369) = (v365, v364);
																break 'b130;
															} else {
																(v368, v369) = (v339, v340);
																break 'b130;
															}
														}
														v370 = bic_r(v341, v368);
														if ((v350 == 0u32)) {
															v373 = bsl_w(v370, splat64(0u64 as u64), v369);
															v202 = v373;
															break 'b23;
														} else {
															v375 = any(&v370);
															if v375 {
																'b155: {
																	v377 = (((v151 as u64)) as *const u64).read_unaligned();
																	v379 = (((v377.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v381 = ceq_r(splat(v379 as u32), v150);
																	v382 = and_r(v370, v381);
																	v383 = any(&v382);
																	if v383 {
																		v387 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v388 = (((v151 as u64)) as *const u64).read_unaligned();
																		v390 = (((v388.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v393 = bsl_w(v382, splat64(v387.wrapping_sub(((v390 as u64))) as u64), v369);
																		v394 = orr_r(v368, v382);
																		(v397, v398) = (v394, v393);
																		break 'b155;
																	} else {
																		(v397, v398) = (v368, v369);
																		break 'b155;
																	}
																}
																v399 = bic_r(v370, v397);
																if ((v379 == 0u32)) {
																	v402 = bsl_w(v399, splat64(0u64 as u64), v398);
																	v202 = v402;
																	break 'b23;
																} else {
																	v404 = any(&v399);
																	if v404 {
																		'b176: {
																			v406 = (((v151 as u64)) as *const u64).read_unaligned();
																			v408 = (((v406.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v410 = ceq_r(splat(v408 as u32), v150);
																			v411 = and_r(v399, v410);
																			v412 = any(&v411);
																			if v412 {
																				v416 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v417 = (((v151 as u64)) as *const u64).read_unaligned();
																				v419 = (((v417.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v422 = bsl_w(v411, splat64(v416.wrapping_sub(((v419 as u64))) as u64), v398);
																				v423 = orr_r(v397, v411);
																				(v426, v427) = (v423, v422);
																				break 'b176;
																			} else {
																				(v426, v427) = (v397, v398);
																				break 'b176;
																			}
																		}
																		v428 = bic_r(v399, v426);
																		if ((v408 == 0u32)) {
																			v431 = bsl_w(v428, splat64(0u64 as u64), v427);
																			v202 = v431;
																			break 'b23;
																		} else {
																			v433 = bsl_w(v428, splat64(0u64 as u64), v427);
																			v202 = v433;
																			break 'b23;
																		}
																	} else {
																		v202 = v398;
																		break 'b23;
																	}
																}
															} else {
																v202 = v369;
																break 'b23;
															}
														}
													} else {
														v202 = v340;
														break 'b23;
													}
												}
											} else {
												v202 = v311;
												break 'b23;
											}
										}
									} else {
										v202 = v282;
										break 'b23;
									}
								}
							} else {
								v202 = v253;
								break 'b23;
							}
						}
					} else {
						v202 = splat64(v194 as u64);
						break 'b23;
					}
				}
			}
			v203 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v8, v142), 136);
			v205 = add64(v202, cat_w(v203, R([vdupq_n_u32(0); 8])));
			v207 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			v208 = fla((fp as u64).wrapping_add(44544), 152);
			v209 = add64(v208, splat64(16u64 as u64));
			cpy(at((fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v142, 136), &v8, 136);
			v211 = fla((fp as u64).wrapping_add(49664), 152);
			cpy(at((fp as u64).wrapping_add(49664).wrapping_add(16u64), iota(0), 152), at((fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), &v8, 136);
			{ let i = words8(iota(0)); stj_u64(v8, v205, |j| (((fp as u64).wrapping_add(49664).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			{ let i = words8(iota(0)); stj_u64(v8, splat64(v207 as u64), |j| (((fp as u64).wrapping_add(49664).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v218 = fla((fp as u64).wrapping_add(29184), 152);
			cpyb((fp as u64).wrapping_add(29184), (fp as u64).wrapping_add(49664), &v8, 152);
			cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(29184), &v8, 152);
			v222 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v142), 136);
			v223 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(v222.0[r], vdupq_n_s32(-5))));
			v225 = add_r(v223, mul_r(splat(2u32 as u32), v142));
			v227 = clt_r(v93, v225);
			v228 = and_r(v8, v227);
			v229 = bic_r(v8, v228);
			v230 = any(&v229);
			if v230 {
				v435 = sub_r(v93, v225);
				v437 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v229, v142), 136);
				v438 = mul_r(v435, splat(32u32 as u32));
				v440 = cge_r(v438, v437);
				v441 = and_r(v229, v440);
				v442 = orr_r(v228, v441);
				v443 = bic_r(v229, v442);
				v444 = any(&v443);
				if v444 {
					v447 = sub_r(v437, v438);
					v449 = clt_r(splat(32u32 as u32), v447);
					v450 = bic_r(v443, v449);
					v451 = bsl_r(v450, v447, splat(32u32 as u32));
					if v444 {
						if ((0u32 < v60)) {
							(v454, v455, v456) = (v443, 0u32, splat(if v56 { u32::MAX } else { 0 }));
							'l41: loop {
								'b48: {
									v457 = any(&v454);
									if v457 {
										(v466, v467) = (v454, 0u32);
										'l47: loop {
											v468 = fla((fp as u64).wrapping_add(35328), 4);
											v470 = ((v467 as u64)).wrapping_mul(4u64);
											v777 = v470.wrapping_shl(5u64 as u32);
											{ let v = splat(0u32 as u32); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v777 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v466, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v777 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v473 = bic_r(v466, v442);
											v474 = any(&v473);
											if v474 {
												v480 = v467.wrapping_add(1u32);
												if v474 {
													if ((v480 < 8u32)) {
														(v466, v467) = (v473, v480);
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
								v476 = bic_r(v454, v442);
								(v488, v489, v490) = (v476, 0u32, v456);
								'l53: loop {
									'b66: {
										v491 = any(&v488);
										if v491 {
											v498 = clt_r(splat(v489 as u32), v451);
											v499 = and_r(v488, v498);
											v500 = any(&v499);
											if v500 {
												'b75: {
													v503 = add_r(v438, splat(v489 as u32));
													v504 = b9_tape_code(cx, fp.wrapping_add(39936), v499[0], v499[1], v499[2], v499[3], v499[4], v499[5], v499[6], v499[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
													if v500 {
														(v507, v508, v509) = (v499, 0u32, v490);
														'l74: loop {
															v510 = v455.wrapping_add(v508);
															if ((v510 >= v60)) {
																v513 = v509;
																break 'b75;
															} else {
																'b99: {
																	v520 = any(&v507);
																	if v520 {
																		'b106: {
																			v525 = (((v10.wrapping_add((((v510 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v526 = (v525 & 255u32);
																			v527 = v525.wrapping_shr(8u32 as u32);
																			if ((v526 == 1u32)) {
																				v535 = lda_u16(v504, v507);
																				v538 = bsl_r(v507, ceq_r(v535, splat(v527 as u32)), v509);
																				(v542, v543) = (v507, v538);
																				break 'b106;
																			} else {
																				if ((v526 == 2u32)) {
																					v547 = lda_u16(add64(v504, splat64(2u64 as u64)), v507);
																					v550 = bsl_r(v507, ceq_r(v547, splat(v527 as u32)), v509);
																					(v542, v543) = (v507, v550);
																					break 'b106;
																				} else {
																					if ((v526 == 3u32)) {
																						v554 = (v527 & 255u32);
																						v555 = v527.wrapping_shr(8u32 as u32);
																						v556 = add64(v504, splat64(4u64 as u64));
																						v557 = lda_u8(v556, v507);
																						v560 = ceq_r(and_r(v557, splat(v554 as u32)), splat(v554 as u32));
																						v561 = v560;
																						v562 = and_r(v507, v561);
																						v563 = lda_u8(v556, v562);
																						v568 = bsl_r(v507, and_r(v560, ceq_r(and_r(v563, splat(v555 as u32)), splat(0u32 as u32))), v509);
																						(v542, v543) = (v507, v568);
																						break 'b106;
																					} else {
																						if ((v526 == 18u32)) {
																							v572 = b1_tape_next(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																							v574 = bsl_r(v507, cne_r(v572, splat(4294967295u32 as u32)), v509);
																							(v542, v543) = (v507, v574);
																							break 'b106;
																						} else {
																							if ((v526 == 22u32)) {
																								v578 = bsl_r(v507, splat(if false { u32::MAX } else { 0 }), v509);
																								v579 = b10_tape_siblings_end(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																								v580 = b2_tape_next_in(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7], v579[0], v579[1], v579[2], v579[3], v579[4], v579[5], v579[6], v579[7]);
																								(v584, v585, v586, v587) = (v507, v580, v578, v27);
																								'l137: loop {
																									'b151: {
																										v588 = any(&v584);
																										if v588 {
																											v594 = cne_r(v585, splat(4294967295u32 as u32));
																											v595 = and_r(v584, v594);
																											v596 = any(&v595);
																											if v596 {
																												v599 = b11_tape_flags(cx, fp.wrapping_add(39936), v595[0], v595[1], v595[2], v595[3], v595[4], v595[5], v595[6], v595[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v585[0], v585[1], v585[2], v585[3], v585[4], v585[5], v585[6], v585[7]);
																												v602 = cne_r(and_r(v599, splat(1u32 as u32)), splat(0u32 as u32));
																												v603 = and_r(v595, v602);
																												v604 = bsl_r(v603, splat(if true { u32::MAX } else { 0 }), v586);
																												v605 = orr_r(v587, v603);
																												v606 = bic_r(v595, v605);
																												v607 = bic_r(v606, v442);
																												v608 = any(&v607);
																												if v608 {
																													v611 = b2_tape_next_in(cx, fp.wrapping_add(39936), v607[0], v607[1], v607[2], v607[3], v607[4], v607[5], v607[6], v607[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v585[0], v585[1], v585[2], v585[3], v585[4], v585[5], v585[6], v585[7], v579[0], v579[1], v579[2], v579[3], v579[4], v579[5], v579[6], v579[7]);
																													(v584, v585, v586, v587) = (v607, v611, v604, v605);
																													continue 'l137;
																												} else {
																													v590 = v604;
																													break 'b151;
																												}
																											} else {
																												v590 = v586;
																												break 'b151;
																											}
																										} else {
																											v590 = v586;
																											break 'b151;
																										}
																									}
																									v591 = bic_r(v507, v442);
																									(v542, v543) = (v591, v590);
																									break 'b106;
																								}
																							} else {
																								if ((v526 == 21u32)) {
																									v614 = bsl_r(v507, splat(if false { u32::MAX } else { 0 }), v509);
																									v615 = b3_tape_end_of(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																									v616 = b4_tape_first_child(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																									(v620, v621, v622, v623) = (v507, v616, v614, v27);
																									'l144: loop {
																										'b160: {
																											v624 = any(&v620);
																											if v624 {
																												v630 = cne_r(v621, splat(4294967295u32 as u32));
																												v631 = and_r(v620, v630);
																												v632 = any(&v631);
																												if v632 {
																													v635 = b11_tape_flags(cx, fp.wrapping_add(39936), v631[0], v631[1], v631[2], v631[3], v631[4], v631[5], v631[6], v631[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v621[0], v621[1], v621[2], v621[3], v621[4], v621[5], v621[6], v621[7]);
																													v638 = cne_r(and_r(v635, splat(1u32 as u32)), splat(0u32 as u32));
																													v639 = and_r(v631, v638);
																													v640 = bsl_r(v639, splat(if true { u32::MAX } else { 0 }), v622);
																													v641 = orr_r(v623, v639);
																													v642 = bic_r(v631, v641);
																													v643 = bic_r(v642, v442);
																													v644 = any(&v643);
																													if v644 {
																														v647 = b2_tape_next_in(cx, fp.wrapping_add(39936), v643[0], v643[1], v643[2], v643[3], v643[4], v643[5], v643[6], v643[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v621[0], v621[1], v621[2], v621[3], v621[4], v621[5], v621[6], v621[7], v615[0], v615[1], v615[2], v615[3], v615[4], v615[5], v615[6], v615[7]);
																														(v620, v621, v622, v623) = (v643, v647, v640, v641);
																														continue 'l144;
																													} else {
																														v626 = v640;
																														break 'b160;
																													}
																												} else {
																													v626 = v622;
																													break 'b160;
																												}
																											} else {
																												v626 = v622;
																												break 'b160;
																											}
																										}
																										v627 = bic_r(v507, v442);
																										(v542, v543) = (v627, v626);
																										break 'b106;
																									}
																								} else {
																									if ((v526 == 19u32)) {
																										v650 = b5_tape_size(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																										v652 = bsl_r(v507, cgt_r(v650, splat(1u32 as u32)), v509);
																										(v542, v543) = (v507, v652);
																										break 'b106;
																									} else {
																										v654 = bsl_r(v507, splat(if false { u32::MAX } else { 0 }), v509);
																										(v656, v657, v658, v659) = (v507, 0u32, v654, v27);
																										'l154: loop {
																											'b169: {
																												v660 = any(&v656);
																												if v660 {
																													v666 = lda_u8(add64(v504, splat64(5u64 as u64)), v656);
																													v669 = clt_r(splat(v657 as u32), v666);
																													v670 = and_r(v656, v669);
																													v671 = any(&v670);
																													if v671 {
																														v674 = add64(v504, splat64(8u64 as u64));
																														v677 = add64(v674, splat64((((v657 as u64)).wrapping_mul(2u64)) as u64));
																														v678 = lda_u16(v677, v670);
																														v681 = ceq_r(v678, splat(v527 as u32));
																														v682 = and_r(v670, v681);
																														v683 = bsl_r(v682, splat(if true { u32::MAX } else { 0 }), v658);
																														v684 = orr_r(v659, v682);
																														v685 = bic_r(v670, v684);
																														v686 = bic_r(v685, v442);
																														v687 = lda_u16(v677, v686);
																														v690 = cgt_r(v687, splat(v527 as u32));
																														v691 = and_r(v686, v690);
																														v692 = orr_r(v684, v691);
																														v693 = bic_r(v670, v692);
																														v694 = bic_r(v693, v442);
																														v695 = any(&v694);
																														if v695 {
																															v698 = v657.wrapping_add(1u32);
																															(v656, v657, v658, v659) = (v694, v698, v683, v692);
																															continue 'l154;
																														} else {
																															v662 = v683;
																															break 'b169;
																														}
																													} else {
																														v662 = v658;
																														break 'b169;
																													}
																												} else {
																													v662 = v658;
																													break 'b169;
																												}
																											}
																											v663 = bic_r(v507, v442);
																											(v542, v543) = (v663, v662);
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
																		v544 = any(&v542);
																		if v544 {
																			v701 = fla((fp as u64).wrapping_add(35328), 4);
																			v703 = ((v508 as u64)).wrapping_mul(4u64);
																			v779 = v703.wrapping_shl(5u64 as u32);
																			v704 = add64(v701, splat64(v779 as u64));
																			v706 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(and_r(v543, splat(1)).0[r], vdupq_n_s32((((v489 as u32) % 32) as i32)))));
																			v707 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v779 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
																			{ let v = orr_r(v707, v706); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v779 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v542, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v779 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																			v531 = v543;
																			break 'b99;
																		} else {
																			v531 = v543;
																			break 'b99;
																		}
																	} else {
																		v531 = v509;
																		break 'b99;
																	}
																}
																v532 = bic_r(v507, v442);
																v533 = any(&v532);
																if v533 {
																	v712 = v508.wrapping_add(1u32);
																	if v533 {
																		if ((v712 < 8u32)) {
																			(v507, v508, v509) = (v532, v712, v531);
																			continue 'l74;
																		} else {
																			v513 = v531;
																			break 'b75;
																		}
																	} else {
																		v513 = v531;
																		break 'b75;
																	}
																} else {
																	v513 = v531;
																	break 'b75;
																}
															}
														}
													} else {
														v513 = v490;
														break 'b75;
													}
												}
												v514 = bic_r(v499, v442);
												v515 = any(&v514);
												if v515 {
													v720 = v489.wrapping_add(1u32);
													(v488, v489, v490) = (v514, v720, v513);
													continue 'l53;
												} else {
													v493 = v513;
													break 'b66;
												}
											} else {
												v493 = v490;
												break 'b66;
											}
										} else {
											v493 = v490;
											break 'b66;
										}
									}
									'b78: {
										v494 = bic_r(v476, v442);
										v495 = any(&v494);
										if v495 {
											if v495 {
												v744 = (words8(and_r(bsl_r(v494, splat(if ((v455.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v494) & 31] as i32);
												if ((v744 != 0)) {
													v725 = 0u32;
													'l93: loop {
														v727 = v455.wrapping_add(v725).wrapping_mul(v62);
														v729 = add_r(add_r(splat(v727 as u32), v225), v435);
														v732 = add64(splat64(v11 as u64), mul64(cat_w(v729, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
														v733 = fla((fp as u64).wrapping_add(35328), 4);
														v735 = ((v725 as u64)).wrapping_mul(4u64);
														v781 = v735.wrapping_shl(5u64 as u32);
														v737 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v781 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
														{ let i = words8(v729); stj_u32(v494, v737, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v495 {
															v750 = v725.wrapping_add(1u32);
															if v495 {
																'b129: {
																	v753 = (v750 < 8u32);
																	if v753 {
																		v758 = bsl_r(v494, splat(if ((v455.wrapping_add(v750) < v60)) { u32::MAX } else { 0 }), splat(if v753 { u32::MAX } else { 0 }));
																		v761 = v758;
																		break 'b129;
																	} else {
																		v761 = splat(if v753 { u32::MAX } else { 0 });
																		break 'b129;
																	}
																}
																v763 = (words8(and_r(v761, splat(1)))[first(&v494) & 31] as i32);
																if ((v763 != 0)) {
																	v725 = v750;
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
									v464 = any(&v476);
									if v464 {
										v768 = v455.wrapping_add(8u32);
										if v464 {
											if ((v768 < v60)) {
												(v454, v455, v456) = (v476, v768, v493);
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
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: bool;
	let mut v169: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v150: R<8>;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<8>;
	let mut v157: bool;
	let mut v158: R<8>;
	let mut v159: bool;
	let mut v1118: u64;
	let mut v1119: u64;
	let mut v1121: u32;
	let mut v1123: u64;
	let mut v1124: R<8>;
	let mut v1126: R<16>;
	let mut v1128: u64;
	let mut v1129: R<16>;
	let mut v1130: R<16>;
	let mut v1132: R<16>;
	let mut v1139: R<16>;
	let mut v1143: R<8>;
	let mut v1144: R<8>;
	let mut v1146: R<8>;
	let mut v1148: R<8>;
	let mut v1149: R<8>;
	let mut v1150: bool;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: R<8>;
	let mut v195: u64;
	let mut v776: R<8>;
	let mut v778: R<8>;
	let mut v779: R<8>;
	let mut v781: R<8>;
	let mut v782: R<8>;
	let mut v783: R<8>;
	let mut v784: R<8>;
	let mut v785: bool;
	let mut v196: R<8>;
	let mut v788: R<8>;
	let mut v790: R<8>;
	let mut v791: R<8>;
	let mut v792: R<8>;
	let mut v199: R<16>;
	let mut v203: R<16>;
	let mut v201: bool;
	let mut v204: R<8>;
	let mut v206: R<16>;
	let mut v208: u64;
	let mut v209: R<16>;
	let mut v210: R<16>;
	let mut v212: R<16>;
	let mut v219: R<16>;
	let mut v223: R<8>;
	let mut v224: R<8>;
	let mut v226: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: bool;
	let mut v232: u64;
	let mut v234: u32;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v238: bool;
	let mut v795: R<8>;
	let mut v796: u32;
	let mut v797: R<8>;
	let mut v435: R<8>;
	let mut v437: R<8>;
	let mut v438: R<8>;
	let mut v440: R<8>;
	let mut v441: R<8>;
	let mut v442: R<8>;
	let mut v443: R<8>;
	let mut v444: bool;
	let mut v242: u64;
	let mut v243: u64;
	let mut v245: u32;
	let mut v248: R<16>;
	let mut v249: R<8>;
	let mut v252: R<8>;
	let mut v253: R<16>;
	let mut v798: bool;
	let mut v447: R<8>;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v451: R<8>;
	let mut v254: R<8>;
	let mut v807: R<8>;
	let mut v808: u32;
	let mut v257: R<16>;
	let mut v259: bool;
	let mut v809: R<16>;
	let mut v811: u64;
	let mut v1159: u64;
	let mut v814: R<8>;
	let mut v815: bool;
	let mut v817: R<8>;
	let mut v829: R<8>;
	let mut v830: u32;
	let mut v831: R<8>;
	let mut v454: R<8>;
	let mut v455: u32;
	let mut v456: R<8>;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: bool;
	let mut v821: u32;
	let mut v832: bool;
	let mut v457: bool;
	let mut v271: u64;
	let mut v272: u64;
	let mut v274: u32;
	let mut v277: R<16>;
	let mut v278: R<8>;
	let mut v281: R<8>;
	let mut v282: R<16>;
	let mut v839: R<8>;
	let mut v840: R<8>;
	let mut v841: bool;
	let mut v834: R<8>;
	let mut v466: R<8>;
	let mut v467: u32;
	let mut v283: R<8>;
	let mut v844: R<8>;
	let mut v845: R<16>;
	let mut v835: R<8>;
	let mut v836: bool;
	let mut v468: R<16>;
	let mut v470: u64;
	let mut v1153: u64;
	let mut v473: R<8>;
	let mut v474: bool;
	let mut v476: R<8>;
	let mut v488: R<8>;
	let mut v489: u32;
	let mut v490: R<8>;
	let mut v286: R<16>;
	let mut v288: bool;
	let mut v848: R<8>;
	let mut v849: u32;
	let mut v850: R<8>;
	let mut v854: R<8>;
	let mut v480: u32;
	let mut v491: bool;
	let mut v290: u64;
	let mut v292: u32;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v296: bool;
	let mut v851: u32;
	let mut v855: R<8>;
	let mut v856: bool;
	let mut v1085: i32;
	let mut v805: bool;
	let mut v498: R<8>;
	let mut v499: R<8>;
	let mut v500: bool;
	let mut v493: R<8>;
	let mut v300: u64;
	let mut v301: u64;
	let mut v303: u32;
	let mut v306: R<16>;
	let mut v307: R<8>;
	let mut v310: R<8>;
	let mut v311: R<16>;
	let mut v861: bool;
	let mut v1061: u32;
	let mut v1066: u32;
	let mut v1109: u32;
	let mut v503: R<8>;
	let mut v504: R<16>;
	let mut v494: R<8>;
	let mut v495: bool;
	let mut v312: R<8>;
	let mut v866: u32;
	let mut v867: u32;
	let mut v868: u32;
	let mut v872: R<8>;
	let mut v1068: u32;
	let mut v1070: R<8>;
	let mut v1073: R<16>;
	let mut v1074: R<16>;
	let mut v1076: u64;
	let mut v1163: u64;
	let mut v1078: R<8>;
	let mut v507: R<8>;
	let mut v508: u32;
	let mut v509: R<8>;
	let mut v513: R<8>;
	let mut v315: R<16>;
	let mut v317: bool;
	let mut v876: R<8>;
	let mut v879: R<8>;
	let mut v883: R<8>;
	let mut v884: R<8>;
	let mut v873: R<8>;
	let mut v874: bool;
	let mut v1091: u32;
	let mut v510: u32;
	let mut v514: R<8>;
	let mut v515: bool;
	let mut v744: i32;
	let mut v464: bool;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v325: bool;
	let mut v885: bool;
	let mut v888: R<8>;
	let mut v891: R<8>;
	let mut v1053: u32;
	let mut v1094: bool;
	let mut v520: bool;
	let mut v720: u32;
	let mut v725: u32;
	let mut v768: u32;
	let mut v329: u64;
	let mut v330: u64;
	let mut v332: u32;
	let mut v335: R<16>;
	let mut v336: R<8>;
	let mut v339: R<8>;
	let mut v340: R<16>;
	let mut v1042: R<16>;
	let mut v1044: u64;
	let mut v1161: u64;
	let mut v1045: R<16>;
	let mut v1047: R<8>;
	let mut v1048: R<8>;
	let mut v895: u32;
	let mut v896: u32;
	let mut v897: R<16>;
	let mut v898: R<8>;
	let mut v901: R<8>;
	let mut v902: R<8>;
	let mut v903: R<8>;
	let mut v904: R<8>;
	let mut v909: R<8>;
	let mut v1099: R<8>;
	let mut v1102: R<8>;
	let mut v525: u32;
	let mut v526: u32;
	let mut v527: u32;
	let mut v531: R<8>;
	let mut v727: u32;
	let mut v729: R<8>;
	let mut v732: R<16>;
	let mut v733: R<16>;
	let mut v735: u64;
	let mut v1157: u64;
	let mut v737: R<8>;
	let mut v341: R<8>;
	let mut v913: R<8>;
	let mut v915: R<8>;
	let mut v1104: i32;
	let mut v535: R<8>;
	let mut v538: R<8>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v532: R<8>;
	let mut v533: bool;
	let mut v750: u32;
	let mut v344: R<16>;
	let mut v346: bool;
	let mut v919: R<8>;
	let mut v920: R<8>;
	let mut v921: R<8>;
	let mut v925: R<8>;
	let mut v926: R<8>;
	let mut v927: R<8>;
	let mut v928: R<8>;
	let mut v544: bool;
	let mut v547: R<8>;
	let mut v550: R<8>;
	let mut v712: u32;
	let mut v753: bool;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v354: bool;
	let mut v929: bool;
	let mut v955: R<8>;
	let mut v956: R<8>;
	let mut v957: R<8>;
	let mut v961: R<8>;
	let mut v962: R<8>;
	let mut v963: R<8>;
	let mut v964: R<8>;
	let mut v701: R<16>;
	let mut v703: u64;
	let mut v1155: u64;
	let mut v704: R<16>;
	let mut v706: R<8>;
	let mut v707: R<8>;
	let mut v554: u32;
	let mut v555: u32;
	let mut v556: R<16>;
	let mut v557: R<8>;
	let mut v560: R<8>;
	let mut v561: R<8>;
	let mut v562: R<8>;
	let mut v563: R<8>;
	let mut v568: R<8>;
	let mut v758: R<8>;
	let mut v761: R<8>;
	let mut v358: u64;
	let mut v359: u64;
	let mut v361: u32;
	let mut v364: R<16>;
	let mut v365: R<8>;
	let mut v368: R<8>;
	let mut v369: R<16>;
	let mut v935: R<8>;
	let mut v936: R<8>;
	let mut v937: bool;
	let mut v931: R<8>;
	let mut v965: bool;
	let mut v991: R<8>;
	let mut v993: R<8>;
	let mut v995: R<8>;
	let mut v997: R<8>;
	let mut v998: u32;
	let mut v999: R<8>;
	let mut v1000: R<8>;
	let mut v572: R<8>;
	let mut v574: R<8>;
	let mut v763: i32;
	let mut v370: R<8>;
	let mut v940: R<8>;
	let mut v943: R<8>;
	let mut v944: R<8>;
	let mut v945: R<8>;
	let mut v946: R<8>;
	let mut v947: R<8>;
	let mut v948: R<8>;
	let mut v949: bool;
	let mut v932: R<8>;
	let mut v971: R<8>;
	let mut v972: R<8>;
	let mut v973: bool;
	let mut v967: R<8>;
	let mut v1001: bool;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v584: R<8>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v373: R<16>;
	let mut v375: bool;
	let mut v952: R<8>;
	let mut v976: R<8>;
	let mut v979: R<8>;
	let mut v980: R<8>;
	let mut v981: R<8>;
	let mut v982: R<8>;
	let mut v983: R<8>;
	let mut v984: R<8>;
	let mut v985: bool;
	let mut v968: R<8>;
	let mut v1007: R<8>;
	let mut v1010: R<8>;
	let mut v1011: R<8>;
	let mut v1012: bool;
	let mut v1003: R<8>;
	let mut v588: bool;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: R<8>;
	let mut v620: R<8>;
	let mut v621: R<8>;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v377: u64;
	let mut v379: u32;
	let mut v381: R<8>;
	let mut v382: R<8>;
	let mut v383: bool;
	let mut v988: R<8>;
	let mut v1015: R<16>;
	let mut v1018: R<16>;
	let mut v1019: R<8>;
	let mut v1022: R<8>;
	let mut v1023: R<8>;
	let mut v1024: R<8>;
	let mut v1025: R<8>;
	let mut v1026: R<8>;
	let mut v1027: R<8>;
	let mut v1028: R<8>;
	let mut v1031: R<8>;
	let mut v1032: R<8>;
	let mut v1033: R<8>;
	let mut v1034: R<8>;
	let mut v1035: R<8>;
	let mut v1036: bool;
	let mut v1004: R<8>;
	let mut v594: R<8>;
	let mut v595: R<8>;
	let mut v596: bool;
	let mut v590: R<8>;
	let mut v624: bool;
	let mut v650: R<8>;
	let mut v652: R<8>;
	let mut v654: R<8>;
	let mut v656: R<8>;
	let mut v657: u32;
	let mut v658: R<8>;
	let mut v659: R<8>;
	let mut v387: u64;
	let mut v388: u64;
	let mut v390: u32;
	let mut v393: R<16>;
	let mut v394: R<8>;
	let mut v397: R<8>;
	let mut v398: R<16>;
	let mut v1039: u32;
	let mut v599: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v608: bool;
	let mut v591: R<8>;
	let mut v630: R<8>;
	let mut v631: R<8>;
	let mut v632: bool;
	let mut v626: R<8>;
	let mut v660: bool;
	let mut v399: R<8>;
	let mut v611: R<8>;
	let mut v635: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v641: R<8>;
	let mut v642: R<8>;
	let mut v643: R<8>;
	let mut v644: bool;
	let mut v627: R<8>;
	let mut v666: R<8>;
	let mut v669: R<8>;
	let mut v670: R<8>;
	let mut v671: bool;
	let mut v662: R<8>;
	let mut v402: R<16>;
	let mut v404: bool;
	let mut v647: R<8>;
	let mut v674: R<16>;
	let mut v677: R<16>;
	let mut v678: R<8>;
	let mut v681: R<8>;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v684: R<8>;
	let mut v685: R<8>;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v690: R<8>;
	let mut v691: R<8>;
	let mut v692: R<8>;
	let mut v693: R<8>;
	let mut v694: R<8>;
	let mut v695: bool;
	let mut v663: R<8>;
	let mut v406: u64;
	let mut v408: u32;
	let mut v410: R<8>;
	let mut v411: R<8>;
	let mut v412: bool;
	let mut v698: u32;
	let mut v416: u64;
	let mut v417: u64;
	let mut v419: u32;
	let mut v422: R<16>;
	let mut v423: R<8>;
	let mut v426: R<8>;
	let mut v427: R<16>;
	let mut v428: R<8>;
	let mut v431: R<16>;
	let mut v433: R<16>;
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
	v114 = (fp as u64).wrapping_add(16896);
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (fp as u64).wrapping_add(42752);
	core::ptr::copy((v116 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v122 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	v126 = v9.wrapping_add(((((v122 & ((!63u64)))) as u64)));
	v127 = (fp as u64).wrapping_add(45568);
	v128 = v127.wrapping_add(0u64);
	v129 = v118.wrapping_add(0u64);
	core::ptr::copy((v129 as u64) as *const u8, (v128 as u64) as *mut u8, 72);
	(((v127.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v126);
	v133 = (fp as u64).wrapping_add(14336);
	core::ptr::copy((v127 as u64) as *const u8, (v133 as u64) as *mut u8, 80);
	core::ptr::copy((v133 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v140, v141, v142) = (v8, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v143 = any(&v140);
				if v143 {
					v163 = cgt_r(sub_r(v141, v142), splat(1u32 as u32));
					v164 = and_r(v140, v163);
					v165 = any(&v164);
					if v165 {
						v169 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1))));
						v174 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v164, v169), 136);
						v175 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-5))));
						v179 = cle_r(add_r(v175, mul_r(splat(2u32 as u32), v169)), v93);
						v180 = and_r(v164, v179);
						v181 = bic_r(v164, v179);
						v182 = bsl_r(v180, v169, v142);
						v183 = bsl_r(v181, v169, v141);
						(v140, v141, v142) = (v164, v183, v182);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v147 = add64(splat64(v9 as u64), mul64(cat_w(v142, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
			v148 = fla((fp as u64).wrapping_add(24320), 152);
			v150 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(124u64)) as *const u8, v142, 136);
			v151 = v94.wrapping_add(64u64);
			v152 = (((v151 as u64)) as *const u64).read_unaligned();
			v154 = (((v152.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v156 = ceq_r(splat(v154 as u32), v150);
			v157 = any(&v156);
			v158 = bic_r(v8, v156);
			v159 = any(&v158);
			if v159 {
				'b24: {
					if v157 {
						v186 = (((v94 as u64)) as *const u64).read_unaligned();
						v187 = (((v151 as u64)) as *const u64).read_unaligned();
						v189 = (((v187.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v191 = v186.wrapping_sub(((v189 as u64)));
						(v194, v195) = (v156, v191);
						break 'b24;
					} else {
						(v194, v195) = (v27, v44);
						break 'b24;
					}
				}
				'b31: {
					v196 = bic_r(v8, v194);
					if ((v154 == 0u32)) {
						v199 = bsl_w(v196, splat64(0u64 as u64), splat64(v195 as u64));
						v203 = v199;
						break 'b31;
					} else {
						v201 = any(&v196);
						if v201 {
							'b43: {
								v232 = (((v151 as u64)) as *const u64).read_unaligned();
								v234 = (((v232.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v236 = ceq_r(splat(v234 as u32), v150);
								v237 = and_r(v196, v236);
								v238 = any(&v237);
								if v238 {
									v242 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
									v243 = (((v151 as u64)) as *const u64).read_unaligned();
									v245 = (((v243.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v248 = bsl_w(v237, splat64(v242.wrapping_sub(((v245 as u64))) as u64), splat64(v195 as u64));
									v249 = orr_r(v194, v237);
									(v252, v253) = (v249, v248);
									break 'b43;
								} else {
									(v252, v253) = (v194, splat64(v195 as u64));
									break 'b43;
								}
							}
							v254 = bic_r(v196, v252);
							if ((v234 == 0u32)) {
								v257 = bsl_w(v254, splat64(0u64 as u64), v253);
								v203 = v257;
								break 'b31;
							} else {
								v259 = any(&v254);
								if v259 {
									'b68: {
										v261 = (((v151 as u64)) as *const u64).read_unaligned();
										v263 = (((v261.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v265 = ceq_r(splat(v263 as u32), v150);
										v266 = and_r(v254, v265);
										v267 = any(&v266);
										if v267 {
											v271 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
											v272 = (((v151 as u64)) as *const u64).read_unaligned();
											v274 = (((v272.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
											v277 = bsl_w(v266, splat64(v271.wrapping_sub(((v274 as u64))) as u64), v253);
											v278 = orr_r(v252, v266);
											(v281, v282) = (v278, v277);
											break 'b68;
										} else {
											(v281, v282) = (v252, v253);
											break 'b68;
										}
									}
									v283 = bic_r(v254, v281);
									if ((v263 == 0u32)) {
										v286 = bsl_w(v283, splat64(0u64 as u64), v282);
										v203 = v286;
										break 'b31;
									} else {
										v288 = any(&v283);
										if v288 {
											'b111: {
												v290 = (((v151 as u64)) as *const u64).read_unaligned();
												v292 = (((v290.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
												v294 = ceq_r(splat(v292 as u32), v150);
												v295 = and_r(v283, v294);
												v296 = any(&v295);
												if v296 {
													v300 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
													v301 = (((v151 as u64)) as *const u64).read_unaligned();
													v303 = (((v301.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v306 = bsl_w(v295, splat64(v300.wrapping_sub(((v303 as u64))) as u64), v282);
													v307 = orr_r(v281, v295);
													(v310, v311) = (v307, v306);
													break 'b111;
												} else {
													(v310, v311) = (v281, v282);
													break 'b111;
												}
											}
											v312 = bic_r(v283, v310);
											if ((v292 == 0u32)) {
												v315 = bsl_w(v312, splat64(0u64 as u64), v311);
												v203 = v315;
												break 'b31;
											} else {
												v317 = any(&v312);
												if v317 {
													'b167: {
														v319 = (((v151 as u64)) as *const u64).read_unaligned();
														v321 = (((v319.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
														v323 = ceq_r(splat(v321 as u32), v150);
														v324 = and_r(v312, v323);
														v325 = any(&v324);
														if v325 {
															v329 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
															v330 = (((v151 as u64)) as *const u64).read_unaligned();
															v332 = (((v330.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
															v335 = bsl_w(v324, splat64(v329.wrapping_sub(((v332 as u64))) as u64), v311);
															v336 = orr_r(v310, v324);
															(v339, v340) = (v336, v335);
															break 'b167;
														} else {
															(v339, v340) = (v310, v311);
															break 'b167;
														}
													}
													v341 = bic_r(v312, v339);
													if ((v321 == 0u32)) {
														v344 = bsl_w(v341, splat64(0u64 as u64), v340);
														v203 = v344;
														break 'b31;
													} else {
														v346 = any(&v341);
														if v346 {
															'b218: {
																v348 = (((v151 as u64)) as *const u64).read_unaligned();
																v350 = (((v348.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																v352 = ceq_r(splat(v350 as u32), v150);
																v353 = and_r(v341, v352);
																v354 = any(&v353);
																if v354 {
																	v358 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																	v359 = (((v151 as u64)) as *const u64).read_unaligned();
																	v361 = (((v359.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																	v364 = bsl_w(v353, splat64(v358.wrapping_sub(((v361 as u64))) as u64), v340);
																	v365 = orr_r(v339, v353);
																	(v368, v369) = (v365, v364);
																	break 'b218;
																} else {
																	(v368, v369) = (v339, v340);
																	break 'b218;
																}
															}
															v370 = bic_r(v341, v368);
															if ((v350 == 0u32)) {
																v373 = bsl_w(v370, splat64(0u64 as u64), v369);
																v203 = v373;
																break 'b31;
															} else {
																v375 = any(&v370);
																if v375 {
																	'b263: {
																		v377 = (((v151 as u64)) as *const u64).read_unaligned();
																		v379 = (((v377.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v381 = ceq_r(splat(v379 as u32), v150);
																		v382 = and_r(v370, v381);
																		v383 = any(&v382);
																		if v383 {
																			v387 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																			v388 = (((v151 as u64)) as *const u64).read_unaligned();
																			v390 = (((v388.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																			v393 = bsl_w(v382, splat64(v387.wrapping_sub(((v390 as u64))) as u64), v369);
																			v394 = orr_r(v368, v382);
																			(v397, v398) = (v394, v393);
																			break 'b263;
																		} else {
																			(v397, v398) = (v368, v369);
																			break 'b263;
																		}
																	}
																	v399 = bic_r(v370, v397);
																	if ((v379 == 0u32)) {
																		v402 = bsl_w(v399, splat64(0u64 as u64), v398);
																		v203 = v402;
																		break 'b31;
																	} else {
																		v404 = any(&v399);
																		if v404 {
																			'b284: {
																				v406 = (((v151 as u64)) as *const u64).read_unaligned();
																				v408 = (((v406.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																				v410 = ceq_r(splat(v408 as u32), v150);
																				v411 = and_r(v399, v410);
																				v412 = any(&v411);
																				if v412 {
																					v416 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																					v417 = (((v151 as u64)) as *const u64).read_unaligned();
																					v419 = (((v417.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																					v422 = bsl_w(v411, splat64(v416.wrapping_sub(((v419 as u64))) as u64), v398);
																					v423 = orr_r(v397, v411);
																					(v426, v427) = (v423, v422);
																					break 'b284;
																				} else {
																					(v426, v427) = (v397, v398);
																					break 'b284;
																				}
																			}
																			v428 = bic_r(v399, v426);
																			if ((v408 == 0u32)) {
																				v431 = bsl_w(v428, splat64(0u64 as u64), v427);
																				v203 = v431;
																				break 'b31;
																			} else {
																				v433 = bsl_w(v428, splat64(0u64 as u64), v427);
																				v203 = v433;
																				break 'b31;
																			}
																		} else {
																			v203 = v398;
																			break 'b31;
																		}
																	}
																} else {
																	v203 = v369;
																	break 'b31;
																}
															}
														} else {
															v203 = v340;
															break 'b31;
														}
													}
												} else {
													v203 = v311;
													break 'b31;
												}
											}
										} else {
											v203 = v282;
											break 'b31;
										}
									}
								} else {
									v203 = v253;
									break 'b31;
								}
							}
						} else {
							v203 = splat64(v195 as u64);
							break 'b31;
						}
					}
				}
				v204 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, v142, 136);
				v206 = add64(v203, cat_w(v204, R([vdupq_n_u32(0); 8])));
				v208 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v209 = fla((fp as u64).wrapping_add(44544), 152);
				v210 = add64(v209, splat64(16u64 as u64));
				cpy(at((fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v142, 136), &v8, 136);
				v212 = fla((fp as u64).wrapping_add(49664), 152);
				cpy(at((fp as u64).wrapping_add(49664).wrapping_add(16u64), iota(0), 152), at((fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), &v8, 136);
				{ let i = words8(iota(0)); stjf_u64(v206, |j| (((fp as u64).wrapping_add(49664).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				{ let i = words8(iota(0)); stjf_u64(splat64(v208 as u64), |j| (((fp as u64).wrapping_add(49664).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v219 = fla((fp as u64).wrapping_add(29184), 152);
				cpyb((fp as u64).wrapping_add(29184), (fp as u64).wrapping_add(49664), &v8, 152);
				cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(29184), &v8, 152);
				v223 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, v142, 136);
				v224 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(v223.0[r], vdupq_n_s32(-5))));
				v226 = add_r(v224, mul_r(splat(2u32 as u32), v142));
				v228 = clt_r(v93, v226);
				v229 = bic_r(v8, v228);
				v230 = any(&v229);
				if v230 {
					v435 = sub_r(v93, v226);
					v437 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v229, v142), 136);
					v438 = mul_r(v435, splat(32u32 as u32));
					v440 = cge_r(v438, v437);
					v441 = and_r(v229, v440);
					v442 = orr_r(v228, v441);
					v443 = bic_r(v229, v442);
					v444 = any(&v443);
					if v444 {
						v447 = sub_r(v437, v438);
						v449 = clt_r(splat(32u32 as u32), v447);
						v450 = bic_r(v443, v449);
						v451 = bsl_r(v450, v447, splat(32u32 as u32));
						if v444 {
							if ((0u32 < v60)) {
								(v454, v455, v456) = (v443, 0u32, splat(if v56 { u32::MAX } else { 0 }));
								'l59: loop {
									'b75: {
										v457 = any(&v454);
										if v457 {
											(v466, v467) = (v454, 0u32);
											'l74: loop {
												v468 = fla((fp as u64).wrapping_add(35328), 4);
												v470 = ((v467 as u64)).wrapping_mul(4u64);
												v1153 = v470.wrapping_shl(5u64 as u32);
												{ let v = splat(0u32 as u32); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1153 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v466, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1153 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v473 = bic_r(v466, v442);
												v474 = any(&v473);
												if v474 {
													v480 = v467.wrapping_add(1u32);
													if v474 {
														if ((v480 < 8u32)) {
															(v466, v467) = (v473, v480);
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
									v476 = bic_r(v454, v442);
									(v488, v489, v490) = (v476, 0u32, v456);
									'l84: loop {
										'b110: {
											v491 = any(&v488);
											if v491 {
												v498 = clt_r(splat(v489 as u32), v451);
												v499 = and_r(v488, v498);
												v500 = any(&v499);
												if v500 {
													'b131: {
														v503 = add_r(v438, splat(v489 as u32));
														v504 = b9_tape_code(cx, fp.wrapping_add(39936), v499[0], v499[1], v499[2], v499[3], v499[4], v499[5], v499[6], v499[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
														if v500 {
															(v507, v508, v509) = (v499, 0u32, v490);
															'l130: loop {
																v510 = v455.wrapping_add(v508);
																if ((v510 >= v60)) {
																	v513 = v509;
																	break 'b131;
																} else {
																	'b175: {
																		v520 = any(&v507);
																		if v520 {
																			'b186: {
																				v525 = (((v10.wrapping_add((((v510 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v526 = (v525 & 255u32);
																				v527 = v525.wrapping_shr(8u32 as u32);
																				if ((v526 == 1u32)) {
																					v535 = lda_u16(v504, v507);
																					v538 = bsl_r(v507, ceq_r(v535, splat(v527 as u32)), v509);
																					(v542, v543) = (v507, v538);
																					break 'b186;
																				} else {
																					if ((v526 == 2u32)) {
																						v547 = lda_u16(add64(v504, splat64(2u64 as u64)), v507);
																						v550 = bsl_r(v507, ceq_r(v547, splat(v527 as u32)), v509);
																						(v542, v543) = (v507, v550);
																						break 'b186;
																					} else {
																						if ((v526 == 3u32)) {
																							v554 = (v527 & 255u32);
																							v555 = v527.wrapping_shr(8u32 as u32);
																							v556 = add64(v504, splat64(4u64 as u64));
																							v557 = lda_u8(v556, v507);
																							v560 = ceq_r(and_r(v557, splat(v554 as u32)), splat(v554 as u32));
																							v561 = v560;
																							v562 = and_r(v507, v561);
																							v563 = lda_u8(v556, v562);
																							v568 = bsl_r(v507, and_r(v560, ceq_r(and_r(v563, splat(v555 as u32)), splat(0u32 as u32))), v509);
																							(v542, v543) = (v507, v568);
																							break 'b186;
																						} else {
																							if ((v526 == 18u32)) {
																								v572 = b1_tape_next(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																								v574 = bsl_r(v507, cne_r(v572, splat(4294967295u32 as u32)), v509);
																								(v542, v543) = (v507, v574);
																								break 'b186;
																							} else {
																								if ((v526 == 22u32)) {
																									v578 = bsl_r(v507, splat(if false { u32::MAX } else { 0 }), v509);
																									v579 = b10_tape_siblings_end(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																									v580 = b2_tape_next_in(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7], v579[0], v579[1], v579[2], v579[3], v579[4], v579[5], v579[6], v579[7]);
																									(v584, v585, v586, v587) = (v507, v580, v578, v27);
																									'l238: loop {
																										'b259: {
																											v588 = any(&v584);
																											if v588 {
																												v594 = cne_r(v585, splat(4294967295u32 as u32));
																												v595 = and_r(v584, v594);
																												v596 = any(&v595);
																												if v596 {
																													v599 = b11_tape_flags(cx, fp.wrapping_add(39936), v595[0], v595[1], v595[2], v595[3], v595[4], v595[5], v595[6], v595[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v585[0], v585[1], v585[2], v585[3], v585[4], v585[5], v585[6], v585[7]);
																													v602 = cne_r(and_r(v599, splat(1u32 as u32)), splat(0u32 as u32));
																													v603 = and_r(v595, v602);
																													v604 = bsl_r(v603, splat(if true { u32::MAX } else { 0 }), v586);
																													v605 = orr_r(v587, v603);
																													v606 = bic_r(v595, v605);
																													v607 = bic_r(v606, v442);
																													v608 = any(&v607);
																													if v608 {
																														v611 = b2_tape_next_in(cx, fp.wrapping_add(39936), v607[0], v607[1], v607[2], v607[3], v607[4], v607[5], v607[6], v607[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v585[0], v585[1], v585[2], v585[3], v585[4], v585[5], v585[6], v585[7], v579[0], v579[1], v579[2], v579[3], v579[4], v579[5], v579[6], v579[7]);
																														(v584, v585, v586, v587) = (v607, v611, v604, v605);
																														continue 'l238;
																													} else {
																														v590 = v604;
																														break 'b259;
																													}
																												} else {
																													v590 = v586;
																													break 'b259;
																												}
																											} else {
																												v590 = v586;
																												break 'b259;
																											}
																										}
																										v591 = bic_r(v507, v442);
																										(v542, v543) = (v591, v590);
																										break 'b186;
																									}
																								} else {
																									if ((v526 == 21u32)) {
																										v614 = bsl_r(v507, splat(if false { u32::MAX } else { 0 }), v509);
																										v615 = b3_tape_end_of(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																										v616 = b4_tape_first_child(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																										(v620, v621, v622, v623) = (v507, v616, v614, v27);
																										'l250: loop {
																											'b268: {
																												v624 = any(&v620);
																												if v624 {
																													v630 = cne_r(v621, splat(4294967295u32 as u32));
																													v631 = and_r(v620, v630);
																													v632 = any(&v631);
																													if v632 {
																														v635 = b11_tape_flags(cx, fp.wrapping_add(39936), v631[0], v631[1], v631[2], v631[3], v631[4], v631[5], v631[6], v631[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v621[0], v621[1], v621[2], v621[3], v621[4], v621[5], v621[6], v621[7]);
																														v638 = cne_r(and_r(v635, splat(1u32 as u32)), splat(0u32 as u32));
																														v639 = and_r(v631, v638);
																														v640 = bsl_r(v639, splat(if true { u32::MAX } else { 0 }), v622);
																														v641 = orr_r(v623, v639);
																														v642 = bic_r(v631, v641);
																														v643 = bic_r(v642, v442);
																														v644 = any(&v643);
																														if v644 {
																															v647 = b2_tape_next_in(cx, fp.wrapping_add(39936), v643[0], v643[1], v643[2], v643[3], v643[4], v643[5], v643[6], v643[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v621[0], v621[1], v621[2], v621[3], v621[4], v621[5], v621[6], v621[7], v615[0], v615[1], v615[2], v615[3], v615[4], v615[5], v615[6], v615[7]);
																															(v620, v621, v622, v623) = (v643, v647, v640, v641);
																															continue 'l250;
																														} else {
																															v626 = v640;
																															break 'b268;
																														}
																													} else {
																														v626 = v622;
																														break 'b268;
																													}
																												} else {
																													v626 = v622;
																													break 'b268;
																												}
																											}
																											v627 = bic_r(v507, v442);
																											(v542, v543) = (v627, v626);
																											break 'b186;
																										}
																									} else {
																										if ((v526 == 19u32)) {
																											v650 = b5_tape_size(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																											v652 = bsl_r(v507, cgt_r(v650, splat(1u32 as u32)), v509);
																											(v542, v543) = (v507, v652);
																											break 'b186;
																										} else {
																											v654 = bsl_r(v507, splat(if false { u32::MAX } else { 0 }), v509);
																											(v656, v657, v658, v659) = (v507, 0u32, v654, v27);
																											'l262: loop {
																												'b277: {
																													v660 = any(&v656);
																													if v660 {
																														v666 = lda_u8(add64(v504, splat64(5u64 as u64)), v656);
																														v669 = clt_r(splat(v657 as u32), v666);
																														v670 = and_r(v656, v669);
																														v671 = any(&v670);
																														if v671 {
																															v674 = add64(v504, splat64(8u64 as u64));
																															v677 = add64(v674, splat64((((v657 as u64)).wrapping_mul(2u64)) as u64));
																															v678 = lda_u16(v677, v670);
																															v681 = ceq_r(v678, splat(v527 as u32));
																															v682 = and_r(v670, v681);
																															v683 = bsl_r(v682, splat(if true { u32::MAX } else { 0 }), v658);
																															v684 = orr_r(v659, v682);
																															v685 = bic_r(v670, v684);
																															v686 = bic_r(v685, v442);
																															v687 = lda_u16(v677, v686);
																															v690 = cgt_r(v687, splat(v527 as u32));
																															v691 = and_r(v686, v690);
																															v692 = orr_r(v684, v691);
																															v693 = bic_r(v670, v692);
																															v694 = bic_r(v693, v442);
																															v695 = any(&v694);
																															if v695 {
																																v698 = v657.wrapping_add(1u32);
																																(v656, v657, v658, v659) = (v694, v698, v683, v692);
																																continue 'l262;
																															} else {
																																v662 = v683;
																																break 'b277;
																															}
																														} else {
																															v662 = v658;
																															break 'b277;
																														}
																													} else {
																														v662 = v658;
																														break 'b277;
																													}
																												}
																												v663 = bic_r(v507, v442);
																												(v542, v543) = (v663, v662);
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
																			v544 = any(&v542);
																			if v544 {
																				v701 = fla((fp as u64).wrapping_add(35328), 4);
																				v703 = ((v508 as u64)).wrapping_mul(4u64);
																				v1155 = v703.wrapping_shl(5u64 as u32);
																				v704 = add64(v701, splat64(v1155 as u64));
																				v706 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(and_r(v543, splat(1)).0[r], vdupq_n_s32((((v489 as u32) % 32) as i32)))));
																				v707 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1155 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
																				{ let v = orr_r(v707, v706); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1155 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v542, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1155 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v531 = v543;
																				break 'b175;
																			} else {
																				v531 = v543;
																				break 'b175;
																			}
																		} else {
																			v531 = v509;
																			break 'b175;
																		}
																	}
																	v532 = bic_r(v507, v442);
																	v533 = any(&v532);
																	if v533 {
																		v712 = v508.wrapping_add(1u32);
																		if v533 {
																			if ((v712 < 8u32)) {
																				(v507, v508, v509) = (v532, v712, v531);
																				continue 'l130;
																			} else {
																				v513 = v531;
																				break 'b131;
																			}
																		} else {
																			v513 = v531;
																			break 'b131;
																		}
																	} else {
																		v513 = v531;
																		break 'b131;
																	}
																}
															}
														} else {
															v513 = v490;
															break 'b131;
														}
													}
													v514 = bic_r(v499, v442);
													v515 = any(&v514);
													if v515 {
														v720 = v489.wrapping_add(1u32);
														(v488, v489, v490) = (v514, v720, v513);
														continue 'l84;
													} else {
														v493 = v513;
														break 'b110;
													}
												} else {
													v493 = v490;
													break 'b110;
												}
											} else {
												v493 = v490;
												break 'b110;
											}
										}
										'b134: {
											v494 = bic_r(v476, v442);
											v495 = any(&v494);
											if v495 {
												if v495 {
													v744 = (words8(and_r(bsl_r(v494, splat(if ((v455.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v494) & 31] as i32);
													if ((v744 != 0)) {
														v725 = 0u32;
														'l164: loop {
															v727 = v455.wrapping_add(v725).wrapping_mul(v62);
															v729 = add_r(add_r(splat(v727 as u32), v226), v435);
															v732 = add64(splat64(v11 as u64), mul64(cat_w(v729, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v733 = fla((fp as u64).wrapping_add(35328), 4);
															v735 = ((v725 as u64)).wrapping_mul(4u64);
															v1157 = v735.wrapping_shl(5u64 as u32);
															v737 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1157 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
															{ let i = words8(v729); stj_u32(v494, v737, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v495 {
																v750 = v725.wrapping_add(1u32);
																if v495 {
																	'b217: {
																		v753 = (v750 < 8u32);
																		if v753 {
																			v758 = bsl_r(v494, splat(if ((v455.wrapping_add(v750) < v60)) { u32::MAX } else { 0 }), splat(if v753 { u32::MAX } else { 0 }));
																			v761 = v758;
																			break 'b217;
																		} else {
																			v761 = splat(if v753 { u32::MAX } else { 0 });
																			break 'b217;
																		}
																	}
																	v763 = (words8(and_r(v761, splat(1)))[first(&v494) & 31] as i32);
																	if ((v763 != 0)) {
																		v725 = v750;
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
										v464 = any(&v476);
										if v464 {
											v768 = v455.wrapping_add(8u32);
											if v464 {
												if ((v768 < v60)) {
													(v454, v455, v456) = (v476, v768, v493);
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
				v1118 = (((v94 as u64)) as *const u64).read_unaligned();
				v1119 = (((v151 as u64)) as *const u64).read_unaligned();
				v1121 = (((v1119.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1123 = v1118.wrapping_sub(((v1121 as u64)));
				v1124 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, v142, 136);
				v1126 = add64(splat64(v1123 as u64), cat_w(v1124, R([vdupq_n_u32(0); 8])));
				v1128 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v1129 = fla((fp as u64).wrapping_add(44544), 152);
				v1130 = add64(v1129, splat64(16u64 as u64));
				cpy(at((fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v142, 136), &v8, 136);
				v1132 = fla((fp as u64).wrapping_add(49664), 152);
				cpy(at((fp as u64).wrapping_add(49664).wrapping_add(16u64), iota(0), 152), at((fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), &v8, 136);
				{ let i = words8(iota(0)); stjf_u64(v1126, |j| (((fp as u64).wrapping_add(49664).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				{ let i = words8(iota(0)); stjf_u64(splat64(v1128 as u64), |j| (((fp as u64).wrapping_add(49664).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1139 = fla((fp as u64).wrapping_add(29184), 152);
				cpyb((fp as u64).wrapping_add(29184), (fp as u64).wrapping_add(49664), &v8, 152);
				cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(29184), &v8, 152);
				v1143 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, v142, 136);
				v1144 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(v1143.0[r], vdupq_n_s32(-5))));
				v1146 = add_r(v1144, mul_r(splat(2u32 as u32), v142));
				v1148 = clt_r(v93, v1146);
				v1149 = bic_r(v8, v1148);
				v1150 = any(&v1149);
				if v1150 {
					v776 = sub_r(v93, v1146);
					v778 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1149, v142), 136);
					v779 = mul_r(v776, splat(32u32 as u32));
					v781 = cge_r(v779, v778);
					v782 = and_r(v1149, v781);
					v783 = orr_r(v1148, v782);
					v784 = bic_r(v1149, v783);
					v785 = any(&v784);
					if v785 {
						v788 = sub_r(v778, v779);
						v790 = clt_r(splat(32u32 as u32), v788);
						v791 = bic_r(v784, v790);
						v792 = bsl_r(v791, v788, splat(32u32 as u32));
						if v785 {
							if ((0u32 < v60)) {
								(v795, v796, v797) = (v784, 0u32, splat(if v56 { u32::MAX } else { 0 }));
								'l40: loop {
									'b51: {
										v798 = any(&v795);
										if v798 {
											(v807, v808) = (v795, 0u32);
											'l50: loop {
												v809 = fla((fp as u64).wrapping_add(35328), 4);
												v811 = ((v808 as u64)).wrapping_mul(4u64);
												v1159 = v811.wrapping_shl(5u64 as u32);
												{ let v = splat(0u32 as u32); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1159 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v807, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1159 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v814 = bic_r(v807, v783);
												v815 = any(&v814);
												if v815 {
													v821 = v808.wrapping_add(1u32);
													if v815 {
														if ((v821 < 8u32)) {
															(v807, v808) = (v814, v821);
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
									v817 = bic_r(v795, v783);
									(v829, v830, v831) = (v817, 0u32, v797);
									'l58: loop {
										'b73: {
											v832 = any(&v829);
											if v832 {
												v839 = clt_r(splat(v830 as u32), v792);
												v840 = and_r(v829, v839);
												v841 = any(&v840);
												if v841 {
													'b88: {
														v844 = add_r(v779, splat(v830 as u32));
														v845 = b9_tape_code(cx, fp.wrapping_add(39936), v840[0], v840[1], v840[2], v840[3], v840[4], v840[5], v840[6], v840[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v844[0], v844[1], v844[2], v844[3], v844[4], v844[5], v844[6], v844[7]);
														if v841 {
															(v848, v849, v850) = (v840, 0u32, v831);
															'l87: loop {
																v851 = v796.wrapping_add(v849);
																if ((v851 >= v60)) {
																	v854 = v850;
																	break 'b88;
																} else {
																	'b125: {
																		v861 = any(&v848);
																		if v861 {
																			'b137: {
																				v866 = (((v10.wrapping_add((((v851 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v867 = (v866 & 255u32);
																				v868 = v866.wrapping_shr(8u32 as u32);
																				if ((v867 == 1u32)) {
																					v876 = lda_u16(v845, v848);
																					v879 = bsl_r(v848, ceq_r(v876, splat(v868 as u32)), v850);
																					(v883, v884) = (v848, v879);
																					break 'b137;
																				} else {
																					if ((v867 == 2u32)) {
																						v888 = lda_u16(add64(v845, splat64(2u64 as u64)), v848);
																						v891 = bsl_r(v848, ceq_r(v888, splat(v868 as u32)), v850);
																						(v883, v884) = (v848, v891);
																						break 'b137;
																					} else {
																						if ((v867 == 3u32)) {
																							v895 = (v868 & 255u32);
																							v896 = v868.wrapping_shr(8u32 as u32);
																							v897 = add64(v845, splat64(4u64 as u64));
																							v898 = lda_u8(v897, v848);
																							v901 = ceq_r(and_r(v898, splat(v895 as u32)), splat(v895 as u32));
																							v902 = v901;
																							v903 = and_r(v848, v902);
																							v904 = lda_u8(v897, v903);
																							v909 = bsl_r(v848, and_r(v901, ceq_r(and_r(v904, splat(v896 as u32)), splat(0u32 as u32))), v850);
																							(v883, v884) = (v848, v909);
																							break 'b137;
																						} else {
																							if ((v867 == 18u32)) {
																								v913 = b1_tape_next(cx, fp.wrapping_add(39936), v848[0], v848[1], v848[2], v848[3], v848[4], v848[5], v848[6], v848[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v844[0], v844[1], v844[2], v844[3], v844[4], v844[5], v844[6], v844[7]);
																								v915 = bsl_r(v848, cne_r(v913, splat(4294967295u32 as u32)), v850);
																								(v883, v884) = (v848, v915);
																								break 'b137;
																							} else {
																								if ((v867 == 22u32)) {
																									v919 = bsl_r(v848, splat(if false { u32::MAX } else { 0 }), v850);
																									v920 = b10_tape_siblings_end(cx, fp.wrapping_add(39936), v848[0], v848[1], v848[2], v848[3], v848[4], v848[5], v848[6], v848[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v844[0], v844[1], v844[2], v844[3], v844[4], v844[5], v844[6], v844[7]);
																									v921 = b2_tape_next_in(cx, fp.wrapping_add(39936), v848[0], v848[1], v848[2], v848[3], v848[4], v848[5], v848[6], v848[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v844[0], v844[1], v844[2], v844[3], v844[4], v844[5], v844[6], v844[7], v920[0], v920[1], v920[2], v920[3], v920[4], v920[5], v920[6], v920[7]);
																									(v925, v926, v927, v928) = (v848, v921, v919, v27);
																									'l195: loop {
																										'b221: {
																											v929 = any(&v925);
																											if v929 {
																												v935 = cne_r(v926, splat(4294967295u32 as u32));
																												v936 = and_r(v925, v935);
																												v937 = any(&v936);
																												if v937 {
																													v940 = b11_tape_flags(cx, fp.wrapping_add(39936), v936[0], v936[1], v936[2], v936[3], v936[4], v936[5], v936[6], v936[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v926[0], v926[1], v926[2], v926[3], v926[4], v926[5], v926[6], v926[7]);
																													v943 = cne_r(and_r(v940, splat(1u32 as u32)), splat(0u32 as u32));
																													v944 = and_r(v936, v943);
																													v945 = bsl_r(v944, splat(if true { u32::MAX } else { 0 }), v927);
																													v946 = orr_r(v928, v944);
																													v947 = bic_r(v936, v946);
																													v948 = bic_r(v947, v783);
																													v949 = any(&v948);
																													if v949 {
																														v952 = b2_tape_next_in(cx, fp.wrapping_add(39936), v948[0], v948[1], v948[2], v948[3], v948[4], v948[5], v948[6], v948[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v926[0], v926[1], v926[2], v926[3], v926[4], v926[5], v926[6], v926[7], v920[0], v920[1], v920[2], v920[3], v920[4], v920[5], v920[6], v920[7]);
																														(v925, v926, v927, v928) = (v948, v952, v945, v946);
																														continue 'l195;
																													} else {
																														v931 = v945;
																														break 'b221;
																													}
																												} else {
																													v931 = v927;
																													break 'b221;
																												}
																											} else {
																												v931 = v927;
																												break 'b221;
																											}
																										}
																										v932 = bic_r(v848, v783);
																										(v883, v884) = (v932, v931);
																										break 'b137;
																									}
																								} else {
																									if ((v867 == 21u32)) {
																										v955 = bsl_r(v848, splat(if false { u32::MAX } else { 0 }), v850);
																										v956 = b3_tape_end_of(cx, fp.wrapping_add(39936), v848[0], v848[1], v848[2], v848[3], v848[4], v848[5], v848[6], v848[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v844[0], v844[1], v844[2], v844[3], v844[4], v844[5], v844[6], v844[7]);
																										v957 = b4_tape_first_child(cx, fp.wrapping_add(39936), v848[0], v848[1], v848[2], v848[3], v848[4], v848[5], v848[6], v848[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v844[0], v844[1], v844[2], v844[3], v844[4], v844[5], v844[6], v844[7]);
																										(v961, v962, v963, v964) = (v848, v957, v955, v27);
																										'l210: loop {
																											'b235: {
																												v965 = any(&v961);
																												if v965 {
																													v971 = cne_r(v962, splat(4294967295u32 as u32));
																													v972 = and_r(v961, v971);
																													v973 = any(&v972);
																													if v973 {
																														v976 = b11_tape_flags(cx, fp.wrapping_add(39936), v972[0], v972[1], v972[2], v972[3], v972[4], v972[5], v972[6], v972[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v962[0], v962[1], v962[2], v962[3], v962[4], v962[5], v962[6], v962[7]);
																														v979 = cne_r(and_r(v976, splat(1u32 as u32)), splat(0u32 as u32));
																														v980 = and_r(v972, v979);
																														v981 = bsl_r(v980, splat(if true { u32::MAX } else { 0 }), v963);
																														v982 = orr_r(v964, v980);
																														v983 = bic_r(v972, v982);
																														v984 = bic_r(v983, v783);
																														v985 = any(&v984);
																														if v985 {
																															v988 = b2_tape_next_in(cx, fp.wrapping_add(39936), v984[0], v984[1], v984[2], v984[3], v984[4], v984[5], v984[6], v984[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v962[0], v962[1], v962[2], v962[3], v962[4], v962[5], v962[6], v962[7], v956[0], v956[1], v956[2], v956[3], v956[4], v956[5], v956[6], v956[7]);
																															(v961, v962, v963, v964) = (v984, v988, v981, v982);
																															continue 'l210;
																														} else {
																															v967 = v981;
																															break 'b235;
																														}
																													} else {
																														v967 = v963;
																														break 'b235;
																													}
																												} else {
																													v967 = v963;
																													break 'b235;
																												}
																											}
																											v968 = bic_r(v848, v783);
																											(v883, v884) = (v968, v967);
																											break 'b137;
																										}
																									} else {
																										if ((v867 == 19u32)) {
																											v991 = b5_tape_size(cx, fp.wrapping_add(39936), v848[0], v848[1], v848[2], v848[3], v848[4], v848[5], v848[6], v848[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v844[0], v844[1], v844[2], v844[3], v844[4], v844[5], v844[6], v844[7]);
																											v993 = bsl_r(v848, cgt_r(v991, splat(1u32 as u32)), v850);
																											(v883, v884) = (v848, v993);
																											break 'b137;
																										} else {
																											v995 = bsl_r(v848, splat(if false { u32::MAX } else { 0 }), v850);
																											(v997, v998, v999, v1000) = (v848, 0u32, v995, v27);
																											'l224: loop {
																												'b247: {
																													v1001 = any(&v997);
																													if v1001 {
																														v1007 = lda_u8(add64(v845, splat64(5u64 as u64)), v997);
																														v1010 = clt_r(splat(v998 as u32), v1007);
																														v1011 = and_r(v997, v1010);
																														v1012 = any(&v1011);
																														if v1012 {
																															v1015 = add64(v845, splat64(8u64 as u64));
																															v1018 = add64(v1015, splat64((((v998 as u64)).wrapping_mul(2u64)) as u64));
																															v1019 = lda_u16(v1018, v1011);
																															v1022 = ceq_r(v1019, splat(v868 as u32));
																															v1023 = and_r(v1011, v1022);
																															v1024 = bsl_r(v1023, splat(if true { u32::MAX } else { 0 }), v999);
																															v1025 = orr_r(v1000, v1023);
																															v1026 = bic_r(v1011, v1025);
																															v1027 = bic_r(v1026, v783);
																															v1028 = lda_u16(v1018, v1027);
																															v1031 = cgt_r(v1028, splat(v868 as u32));
																															v1032 = and_r(v1027, v1031);
																															v1033 = orr_r(v1025, v1032);
																															v1034 = bic_r(v1011, v1033);
																															v1035 = bic_r(v1034, v783);
																															v1036 = any(&v1035);
																															if v1036 {
																																v1039 = v998.wrapping_add(1u32);
																																(v997, v998, v999, v1000) = (v1035, v1039, v1024, v1033);
																																continue 'l224;
																															} else {
																																v1003 = v1024;
																																break 'b247;
																															}
																														} else {
																															v1003 = v999;
																															break 'b247;
																														}
																													} else {
																														v1003 = v999;
																														break 'b247;
																													}
																												}
																												v1004 = bic_r(v848, v783);
																												(v883, v884) = (v1004, v1003);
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
																			v885 = any(&v883);
																			if v885 {
																				v1042 = fla((fp as u64).wrapping_add(35328), 4);
																				v1044 = ((v849 as u64)).wrapping_mul(4u64);
																				v1161 = v1044.wrapping_shl(5u64 as u32);
																				v1045 = add64(v1042, splat64(v1161 as u64));
																				v1047 = R(core::array::from_fn::<_, 8, _>(|r| vshlq_u32(and_r(v884, splat(1)).0[r], vdupq_n_s32((((v830 as u32) % 32) as i32)))));
																				v1048 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1161 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
																				{ let v = orr_r(v1048, v1047); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1161 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v883, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1161 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v872 = v884;
																				break 'b125;
																			} else {
																				v872 = v884;
																				break 'b125;
																			}
																		} else {
																			v872 = v850;
																			break 'b125;
																		}
																	}
																	v873 = bic_r(v848, v783);
																	v874 = any(&v873);
																	if v874 {
																		v1053 = v849.wrapping_add(1u32);
																		if v874 {
																			if ((v1053 < 8u32)) {
																				(v848, v849, v850) = (v873, v1053, v872);
																				continue 'l87;
																			} else {
																				v854 = v872;
																				break 'b88;
																			}
																		} else {
																			v854 = v872;
																			break 'b88;
																		}
																	} else {
																		v854 = v872;
																		break 'b88;
																	}
																}
															}
														} else {
															v854 = v831;
															break 'b88;
														}
													}
													v855 = bic_r(v840, v783);
													v856 = any(&v855);
													if v856 {
														v1061 = v830.wrapping_add(1u32);
														(v829, v830, v831) = (v855, v1061, v854);
														continue 'l58;
													} else {
														v834 = v854;
														break 'b73;
													}
												} else {
													v834 = v831;
													break 'b73;
												}
											} else {
												v834 = v831;
												break 'b73;
											}
										}
										'b91: {
											v835 = bic_r(v817, v783);
											v836 = any(&v835);
											if v836 {
												if v836 {
													v1085 = (words8(and_r(bsl_r(v835, splat(if ((v796.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v835) & 31] as i32);
													if ((v1085 != 0)) {
														v1066 = 0u32;
														'l114: loop {
															v1068 = v796.wrapping_add(v1066).wrapping_mul(v62);
															v1070 = add_r(add_r(splat(v1068 as u32), v1146), v776);
															v1073 = add64(splat64(v11 as u64), mul64(cat_w(v1070, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v1074 = fla((fp as u64).wrapping_add(35328), 4);
															v1076 = ((v1066 as u64)).wrapping_mul(4u64);
															v1163 = v1076.wrapping_shl(5u64 as u32);
															v1078 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1163 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
															{ let i = words8(v1070); stj_u32(v835, v1078, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v836 {
																v1091 = v1066.wrapping_add(1u32);
																if v836 {
																	'b172: {
																		v1094 = (v1091 < 8u32);
																		if v1094 {
																			v1099 = bsl_r(v835, splat(if ((v796.wrapping_add(v1091) < v60)) { u32::MAX } else { 0 }), splat(if v1094 { u32::MAX } else { 0 }));
																			v1102 = v1099;
																			break 'b172;
																		} else {
																			v1102 = splat(if v1094 { u32::MAX } else { 0 });
																			break 'b172;
																		}
																	}
																	v1104 = (words8(and_r(v1102, splat(1)))[first(&v835) & 31] as i32);
																	if ((v1104 != 0)) {
																		v1066 = v1091;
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
										v805 = any(&v817);
										if v805 {
											v1109 = v796.wrapping_add(8u32);
											if v805 {
												if ((v1109 < v60)) {
													(v795, v796, v797) = (v817, v1109, v834);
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
		fill(fp, argv, &[(0, 0, 8, true)]);
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_label_leaves_f(cx);
		} else {
			b0_label_leaves_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

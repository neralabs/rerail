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
unsafe extern "C" fn b2_tape_next(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v6: R<8>;
	let mut v12: u64;
	let mut v17: R<16>;
	let mut v19: R<16>;
	let mut v20: R<16>;
	let mut v21: R<16>;
	let mut v22: R<16>;
	let mut v23: u64;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v27: u64;
	let mut v28: R<8>;
	let mut v29: bool;
	let mut v31: R<8>;
	let mut v32: R<16>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v38: R<16>;
	let mut v39: R<8>;
	let mut v40: R<8>;
	let mut v41: bool;
	let mut v76: R<8>;
	let mut v77: R<16>;
	let mut v78: R<16>;
	let mut v79: R<16>;
	let mut v45: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<16>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: bool;
	let mut v80: bool;
	let mut v56: R<8>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: R<16>;
	let mut v62: R<16>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<16>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v73: R<16>;
	let mut v88: u64;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: bool;
	let mut v96: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<16>;
	let mut v101: R<8>;
	let mut v102: bool;
	let mut v82: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: bool;
	let mut v105: R<8>;
	let mut v106: R<16>;
	let mut v107: R<16>;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v113: R<16>;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v116: bool;
	let mut v119: R<16>;
	let mut v120: R<16>;
	let mut v154: R<16>;
	let mut v156: R<16>;
	let mut v159: R<8>;
	let mut v160: R<8>;
	let mut v161: bool;
	let mut v164: R<8>;
	let mut v124: R<8>;
	let mut v127: R<8>;
	let mut v128: R<8>;
	let mut v129: R<16>;
	let mut v130: R<8>;
	let mut v131: R<8>;
	let mut v132: bool;
	let mut v121: R<16>;
	let mut v167: R<8>;
	let mut v169: R<8>;
	let mut v170: R<8>;
	let mut v172: R<8>;
	let mut v175: R<8>;
	let mut v135: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: R<16>;
	let mut v141: R<16>;
	let mut v142: R<8>;
	let mut v143: R<8>;
	let mut v145: R<8>;
	let mut v146: R<8>;
	let mut v147: R<16>;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v151: R<16>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v183: bool;
	let mut v192: R<8>;
	let mut v188: u64;
	let mut v190: R<8>;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v198: R<8>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v201: R<16>;
	let mut v203: R<16>;
	let mut v206: R<8>;
	let mut v207: R<8>;
	let mut v208: bool;
	let mut v211: R<8>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v223: R<8>;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v234: R<8>;
	let mut v230: u64;
	let mut v232: R<8>;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v238: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v244: R<8>;
	let mut v245: R<8>;
	let mut v247: R<8>;
	'b5: {
		v6 = k;
		v12 = 0u64;
		v17 = fla((fp as u64).wrapping_add(0), 152);
		cpy(at((fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v6, 152);
		v19 = ld_u64(((fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v20 = add64(v17, splat64(16u64 as u64));
		v21 = fla((fp as u64).wrapping_add(8), 152);
		v22 = ld_u64(((fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v23 = (((fp as u64).wrapping_add(8).wrapping_add(first(&v6) as u64 * 152)) as *const u64).read_unaligned();
		v25 = ceq_r(a1, splat(0u32 as u32));
		v26 = and_r(v6, v25);
		v27 = (4294967295u32 as u64);
		v28 = bic_r(v6, v26);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(a1, splat(1u32 as u32));
			v32 = b12_clif_f16_get(cx, fp.wrapping_add(15360), v28[0], v28[1], v28[2], v28[3], v28[4], v28[5], v28[6], v28[7], v19[0], v19[1], v19[2], v19[3], v19[4], v19[5], v19[6], v19[7], v19[8], v19[9], v19[10], v19[11], v19[12], v19[13], v19[14], v19[15], v20[0], v20[1], v20[2], v20[3], v20[4], v20[5], v20[6], v20[7], v20[8], v20[9], v20[10], v20[11], v20[12], v20[13], v20[14], v20[15], v23, 0u32, v31[0], v31[1], v31[2], v31[3], v31[4], v31[5], v31[6], v31[7]);
			v35 = eq64(and_r(v32, splat64(1u64 as u64)), splat64(0u64 as u64));
			v36 = and_r(v28, v35);
			v38 = bsl_w(v36, cat_w(v31, R([vdupq_n_u32(0); 8])), splat64(v27 as u64));
			v39 = orr_r(v26, v36);
			v40 = bic_r(v28, v39);
			v41 = any(&v40);
			if v41 {
				v45 = lo::<8, 16>(shr64(v32, (2u64 as u32) % 64));
				v48 = cge_r(sub_r(v45, splat(1u32 as u32)), a1);
				v49 = and_r(v40, v48);
				v50 = bsl_w(v49, splat64(v27 as u64), v38);
				v51 = orr_r(v39, v49);
				v52 = bic_r(v40, v51);
				v53 = any(&v52);
				if v53 {
					v56 = sub_r(a1, v45);
					v59 = ne64(and_r(v32, splat64(2u64 as u64)), splat64(0u64 as u64));
					v60 = and_r(v52, v59);
					v61 = cat_w(v56, R([vdupq_n_u32(0); 8]));
					v62 = bsl_w(v60, v61, v50);
					v63 = orr_r(v51, v60);
					v64 = bic_r(v52, v63);
					v66 = ceq_r(v56, splat(0u32 as u32));
					v67 = and_r(v64, v66);
					v68 = bsl_w(v67, splat64(v27 as u64), v62);
					v69 = orr_r(v63, v67);
					v70 = bic_r(v64, v69);
					v73 = bsl_w(v70, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v61), v68);
					(v76, v77, v78, v79) = (v6, v73, splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				} else {
					(v76, v77, v78, v79) = (v6, v50, splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				}
			} else {
				(v76, v77, v78, v79) = (v6, v38, splat64(v12 as u64), splat64(v12 as u64));
				break 'b5;
			}
		} else {
			(v76, v77, v78, v79) = (v6, splat64(v27 as u64), splat64(v12 as u64), splat64(v12 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v80 = any(&v76);
			if v80 {
				v88 = 1u64.wrapping_shl(32u64 as u32);
				v91 = ne64(and_r(v77, splat64(v88 as u64)), splat64(0u64 as u64));
				v92 = and_r(v76, v91);
				v93 = any(&v92);
				if v93 {
					'b19: {
						v96 = lo::<8, 16>(v77);
						v98 = ceq_r(v96, splat(0u32 as u32));
						v99 = and_r(v92, v98);
						v100 = bsl_w(v99, splat64(v27 as u64), v78);
						v101 = bic_r(v92, v99);
						v102 = any(&v101);
						if v102 {
							v105 = sub_r(v96, splat(1u32 as u32));
							v106 = b12_clif_f16_get(cx, fp.wrapping_add(15360), v101[0], v101[1], v101[2], v101[3], v101[4], v101[5], v101[6], v101[7], v19[0], v19[1], v19[2], v19[3], v19[4], v19[5], v19[6], v19[7], v19[8], v19[9], v19[10], v19[11], v19[12], v19[13], v19[14], v19[15], v20[0], v20[1], v20[2], v20[3], v20[4], v20[5], v20[6], v20[7], v20[8], v20[9], v20[10], v20[11], v20[12], v20[13], v20[14], v20[15], v23, 0u32, v105[0], v105[1], v105[2], v105[3], v105[4], v105[5], v105[6], v105[7]);
							v107 = bsl_w(v101, v106, v79);
							v110 = eq64(and_r(v107, splat64(1u64 as u64)), splat64(0u64 as u64));
							v111 = and_r(v101, v110);
							v113 = bsl_w(v111, cat_w(v105, R([vdupq_n_u32(0); 8])), v100);
							v114 = orr_r(v99, v111);
							v115 = bic_r(v101, v114);
							v116 = any(&v115);
							if v116 {
								v124 = lo::<8, 16>(shr64(v107, (2u64 as u32) % 64));
								v127 = cge_r(sub_r(v124, splat(1u32 as u32)), v96);
								v128 = and_r(v115, v127);
								v129 = bsl_w(v128, splat64(v27 as u64), v113);
								v130 = orr_r(v114, v128);
								v131 = bic_r(v115, v130);
								v132 = any(&v131);
								if v132 {
									v135 = sub_r(v96, v124);
									v138 = ne64(and_r(v107, splat64(2u64 as u64)), splat64(0u64 as u64));
									v139 = and_r(v131, v138);
									v140 = cat_w(v135, R([vdupq_n_u32(0); 8]));
									v141 = bsl_w(v139, v140, v129);
									v142 = orr_r(v130, v139);
									v143 = bic_r(v131, v142);
									v145 = ceq_r(v135, splat(0u32 as u32));
									v146 = and_r(v143, v145);
									v147 = bsl_w(v146, splat64(v27 as u64), v141);
									v148 = orr_r(v142, v146);
									v149 = bic_r(v143, v148);
									v151 = bsl_w(v149, orr_r(splat64(v88 as u64), v140), v147);
									(v119, v120) = (v151, v107);
									break 'b19;
								} else {
									(v119, v120) = (v129, v107);
									break 'b19;
								}
							} else {
								(v119, v120) = (v113, v107);
								break 'b19;
							}
						} else {
							(v119, v120) = (v100, v79);
							break 'b19;
						}
					}
					v121 = bsl_w(v92, v119, v77);
					(v76, v77, v78, v79) = (v92, v121, v119, v120);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		'b22: {
			v82 = lo::<8, 16>(v77);
			v84 = ceq_r(v82, splat(4294967295u32 as u32));
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b25: {
					v154 = b12_clif_f16_get(cx, fp.wrapping_add(14336), v85[0], v85[1], v85[2], v85[3], v85[4], v85[5], v85[6], v85[7], v19[0], v19[1], v19[2], v19[3], v19[4], v19[5], v19[6], v19[7], v19[8], v19[9], v19[10], v19[11], v19[12], v19[13], v19[14], v19[15], v20[0], v20[1], v20[2], v20[3], v20[4], v20[5], v20[6], v20[7], v20[8], v20[9], v20[10], v20[11], v20[12], v20[13], v20[14], v20[15], v23, 0u32, v82[0], v82[1], v82[2], v82[3], v82[4], v82[5], v82[6], v82[7]);
					v156 = v154;
					v159 = ne64(and_r(v156, splat64(1u64 as u64)), splat64(0u64 as u64));
					v160 = bic_r(v85, v159);
					v161 = any(&v160);
					if v161 {
						v167 = lo::<8, 16>(shr64(v156, (1u64 as u32) % 64));
						v169 = clt_r(v167, splat(1u32 as u32));
						v170 = bic_r(v160, v169);
						v172 = bsl_r(v160, bsl_r(v170, v167, splat(1u32 as u32)), splat(1u32 as u32));
						v175 = v172;
						break 'b25;
					} else {
						v175 = splat(1u32 as u32);
						break 'b25;
					}
				}
				'b28: {
					v176 = add_r(v82, v175);
					v177 = add_r(v82, splat(1u32 as u32));
					v179 = clt_r(v176, v177);
					v180 = bic_r(v85, v179);
					v181 = bsl_r(v180, v176, v177);
					v183 = false;
					if v183 {
						v192 = splat(16u32 as u32);
						break 'b28;
					} else {
						v188 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v190 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v188 as u64))) as *const u8, iota(0), 152);
						v192 = v190;
						break 'b28;
					}
				}
				'b31: {
					v194 = clt_r(v181, v192);
					v195 = bic_r(v85, v194);
					v196 = bsl_r(v195, v192, v181);
					v198 = clt_r(v196, v177);
					v199 = bic_r(v85, v198);
					v200 = bsl_r(v199, v196, v177);
					v201 = b12_clif_f16_get(cx, fp.wrapping_add(16384), v85[0], v85[1], v85[2], v85[3], v85[4], v85[5], v85[6], v85[7], v19[0], v19[1], v19[2], v19[3], v19[4], v19[5], v19[6], v19[7], v19[8], v19[9], v19[10], v19[11], v19[12], v19[13], v19[14], v19[15], v20[0], v20[1], v20[2], v20[3], v20[4], v20[5], v20[6], v20[7], v20[8], v20[9], v20[10], v20[11], v20[12], v20[13], v20[14], v20[15], v23, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
					v203 = v201;
					v206 = ne64(and_r(v203, splat64(1u64 as u64)), splat64(0u64 as u64));
					v207 = bic_r(v85, v206);
					v208 = any(&v207);
					if v208 {
						v211 = lo::<8, 16>(shr64(v203, (1u64 as u32) % 64));
						v213 = clt_r(v211, splat(1u32 as u32));
						v214 = bic_r(v207, v213);
						v216 = bsl_r(v207, bsl_r(v214, v211, splat(1u32 as u32)), splat(1u32 as u32));
						v219 = v216;
						break 'b31;
					} else {
						v219 = splat(1u32 as u32);
						break 'b31;
					}
				}
				'b34: {
					v220 = add_r(a1, v219);
					v221 = add_r(a1, splat(1u32 as u32));
					v223 = clt_r(v220, v221);
					v224 = bic_r(v85, v223);
					v225 = bsl_r(v224, v220, v221);
					if v183 {
						v234 = splat(16u32 as u32);
						break 'b34;
					} else {
						v230 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v232 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v230 as u64))) as *const u8, iota(0), 152);
						v234 = v232;
						break 'b34;
					}
				}
				v236 = clt_r(v225, v234);
				v237 = bic_r(v85, v236);
				v238 = bsl_r(v237, v234, v225);
				v240 = clt_r(v238, v221);
				v241 = bic_r(v85, v240);
				v242 = bsl_r(v241, v238, v221);
				v244 = clt_r(v242, v200);
				v245 = bic_r(v85, v244);
				v247 = bsl_r(v85, bsl_r(v245, splat(4294967295u32 as u32), v242), splat(4294967295u32 as u32));
				v164 = v247;
				break 'b22;
			} else {
				v164 = splat(4294967295u32 as u32);
				break 'b22;
			}
		}
		return v164;
	}
}

/// `tape_next_in`, called.
#[inline(never)]
unsafe extern "C" fn b4_tape_next_in(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a2_4: uint32x4_t, a2_5: uint32x4_t, a2_6: uint32x4_t, a2_7: uint32x4_t) -> R<8> {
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
		v19 = b12_clif_f16_get(cx, fp.wrapping_add(15360), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], v14[0], v14[1], v14[2], v14[3], v14[4], v14[5], v14[6], v14[7], v14[8], v14[9], v14[10], v14[11], v14[12], v14[13], v14[14], v14[15], v15[0], v15[1], v15[2], v15[3], v15[4], v15[5], v15[6], v15[7], v15[8], v15[9], v15[10], v15[11], v15[12], v15[13], v15[14], v15[15], v18, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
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
unsafe extern "C" fn b6_tape_end_of(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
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
		v17 = b12_clif_f16_get(cx, fp.wrapping_add(12288), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], v12[0], v12[1], v12[2], v12[3], v12[4], v12[5], v12[6], v12[7], v12[8], v12[9], v12[10], v12[11], v12[12], v12[13], v12[14], v12[15], v13[0], v13[1], v13[2], v13[3], v13[4], v13[5], v13[6], v13[7], v13[8], v13[9], v13[10], v13[11], v13[12], v13[13], v13[14], v13[15], v16, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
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
unsafe extern "C" fn b7_tape_first_child(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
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
		v16 = b12_clif_f16_get(cx, fp.wrapping_add(12288), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], v11[0], v11[1], v11[2], v11[3], v11[4], v11[5], v11[6], v11[7], v11[8], v11[9], v11[10], v11[11], v11[12], v11[13], v11[14], v11[15], v12[0], v12[1], v12[2], v12[3], v12[4], v12[5], v12[6], v12[7], v12[8], v12[9], v12[10], v12[11], v12[12], v12[13], v12[14], v12[15], v15, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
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
unsafe extern "C" fn b8_tape_size(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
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
			v26 = b28_clif_tape_size(cx, fp.wrapping_add(5632), v22[0], v22[1], v22[2], v22[3], v22[4], v22[5], v22[6], v22[7], v23, v24, v11, v25);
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
unsafe extern "C" fn b9_tape_number(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v11: R<8>;
	let mut v18: u32;
	let mut v24: u64;
	let mut v33: R<16>;
	let mut v35: R<16>;
	let mut v36: R<16>;
	let mut v37: R<8>;
	let mut v40: u64;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v46: u64;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<16>;
	let mut v58: R<8>;
	let mut v61: R<8>;
	let mut v64: u64;
	let mut v66: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<8>;
	let mut v86: R<8>;
	let mut v82: u64;
	let mut v84: R<8>;
	let mut v95: R<8>;
	let mut v91: u64;
	let mut v93: R<8>;
	let mut v96: R<8>;
	let mut v97: R<16>;
	let mut v99: R<16>;
	let mut v112: R<8>;
	let mut v113: R<16>;
	let mut v101: R<16>;
	let mut v103: u64;
	let mut v105: R<8>;
	let mut v108: R<16>;
	let mut v122: R<8>;
	let mut v123: R<16>;
	let mut v116: R<16>;
	let mut v118: R<8>;
	let mut v133: R<8>;
	let mut v129: u64;
	let mut v131: R<8>;
	let mut v136: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v142: R<8>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: bool;
	let mut v150: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: R<16>;
	let mut v157: R<16>;
	let mut v160: R<8>;
	let mut v171: R<16>;
	let mut v162: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: R<16>;
	let mut v169: R<16>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v174: R<8>;
	let mut v184: R<16>;
	let mut v199: R<8>;
	let mut v200: R<16>;
	let mut v186: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: u64;
	let mut v193: R<16>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v208: R<16>;
	let mut v209: R<16>;
	let mut v210: R<16>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: bool;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: bool;
	let mut v215: R<8>;
	let mut v223: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v235: R<16>;
	let mut v236: R<16>;
	let mut v237: R<16>;
	let mut v238: R<16>;
	let mut v239: u64;
	let mut v240: R<16>;
	let mut v241: R<16>;
	let mut v244: R<16>;
	let mut v246: R<16>;
	let mut v248: R<16>;
	let mut v252: R<16>;
	let mut v253: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v264: R<16>;
	let mut v266: R<16>;
	let mut v267: R<16>;
	let mut v269: R<8>;
	let mut v271: R<8>;
	let mut v274: R<8>;
	let mut v284: R<8>;
	let mut v280: u64;
	let mut v282: R<8>;
	let mut v286: R<8>;
	let mut v289: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v295: R<16>;
	let mut v297: R<16>;
	let mut v329: R<8>;
	let mut v330: R<16>;
	let mut v300: R<8>;
	let mut v302: R<8>;
	let mut v304: R<8>;
	let mut v305: R<8>;
	let mut v311: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: u64;
	let mut v322: R<8>;
	let mut v323: R<8>;
	let mut v340: R<8>;
	let mut v336: u64;
	let mut v338: R<8>;
	let mut v344: R<8>;
	'b5: {
		v11 = k;
		v18 = 0u32;
		v24 = 0u64;
		v33 = fla((fp as u64).wrapping_add(0), 152);
		cpy(at((fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v11, 152);
		v35 = ld_u64(((fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v36 = add64(v33, splat64(16u64 as u64));
		v37 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v40 = ((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v42 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v40 as u64))) as *const u8, iota(0), 152);
		v43 = mul_r(v37, v42);
		v46 = ((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v48 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v46 as u64))) as *const u8, iota(0), 152);
		v49 = add_r(v43, v48);
		v50 = and_r(a1, splat(1023u32 as u32));
		v51 = cat_w(v49, R([vdupq_n_u32(0); 8]));
		v58 = lda_u8(add64(v35, add64(v51, cat_w(v50, R([vdupq_n_u32(0); 8])))), v11);
		v61 = lo::<8, 16>(and_r(cat_w(v58, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)));
		v64 = ((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v66 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v64 as u64))) as *const u8, iota(0), 152);
		v68 = clt_r(v61, v66);
		v69 = and_r(v11, v68);
		v70 = bic_r(v11, v69);
		v71 = any(&v70);
		if v71 {
			'b6: {
				v74 = false;
				if v74 {
					v86 = splat(16u32 as u32);
					break 'b6;
				} else {
					v82 = ((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v84 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v82 as u64))) as *const u8, iota(0), 152);
					v86 = v84;
					break 'b6;
				}
			}
			'b9: {
				if v74 {
					v95 = splat(16u32 as u32);
					break 'b9;
				} else {
					v91 = ((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v93 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v91 as u64))) as *const u8, iota(0), 152);
					v95 = v93;
					break 'b9;
				}
			}
			'b12: {
				v96 = mul_r(v37, splat(4u32 as u32));
				v97 = cat_w(v95, R([vdupq_n_u32(0); 8]));
				v99 = add64(v97, cat_w(v96, R([vdupq_n_u32(0); 8])));
				if v71 {
					v112 = lda_u32(add64(v35, v99), v70);
					v113 = cat_w(v112, R([vdupq_n_u32(0); 8]));
					v101 = v113;
					break 'b12;
				} else {
					v101 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v103 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v105 = lo::<8, 16>(and_r(v101, splat64(v103 as u64)));
				v108 = add64(v97, cat_w(add_r(v96, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v71 {
					v122 = lda_u32(add64(v35, v108), v70);
					v123 = cat_w(v122, R([vdupq_n_u32(0); 8]));
					v116 = v123;
					break 'b15;
				} else {
					v116 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b18: {
				v118 = lo::<8, 16>(and_r(v116, splat64(v103 as u64)));
				if v74 {
					v133 = splat(16u32 as u32);
					break 'b18;
				} else {
					v129 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
					v131 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v129 as u64))) as *const u8, iota(0), 152);
					v133 = v131;
					break 'b18;
				}
			}
			'b23: {
				v136 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v133, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v96);
				v138 = clt_r(splat(4u32 as u32), v136);
				v139 = bic_r(v70, v138);
				v140 = bsl_r(v139, v136, splat(4u32 as u32));
				v142 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v144 = ceq_r(v142, splat(0u32 as u32));
				v145 = bic_r(v70, v144);
				v146 = any(&v145);
				if v146 {
					'b26: {
						v150 = add_r(v105, mul_r(splat(2u32 as u32), sub_r(v142, splat(1u32 as u32))));
						v152 = clt_r(v150, v118);
						v153 = bic_r(v145, v152);
						v154 = bsl_r(v153, v118, v150);
						v155 = cat_w(v86, R([vdupq_n_u32(0); 8]));
						v157 = add64(v155, cat_w(v154, R([vdupq_n_u32(0); 8])));
						if v146 {
							if v146 {
								v180 = lda_u16(add64(v35, v157), v145);
								v181 = cat_w(v180, R([vdupq_n_u32(0); 8]));
								v171 = v181;
								break 'b26;
							} else {
								v171 = splat64(v24 as u64);
								break 'b26;
							}
						} else {
							v171 = splat64(v24 as u64);
							break 'b26;
						}
					}
					v174 = bsl_r(v145, (lo::<8, 16>(and_r(v171, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v160 = v174;
					break 'b23;
				} else {
					v160 = splat(0u32 as u32);
					break 'b23;
				}
			}
			'b31: {
				v162 = add_r(v105, mul_r(splat(2u32 as u32), v142));
				v164 = clt_r(v162, v118);
				v165 = bic_r(v70, v164);
				v166 = bsl_r(v165, v118, v162);
				v167 = cat_w(v86, R([vdupq_n_u32(0); 8]));
				v169 = add64(v167, cat_w(v166, R([vdupq_n_u32(0); 8])));
				if v71 {
					if v71 {
						v199 = lda_u16(add64(v35, v169), v70);
						v200 = cat_w(v199, R([vdupq_n_u32(0); 8]));
						v184 = v200;
						break 'b31;
					} else {
						v184 = splat64(v24 as u64);
						break 'b31;
					}
				} else {
					v184 = splat64(v24 as u64);
					break 'b31;
				}
			}
			v186 = lo::<8, 16>(and_r(v184, splat64(65535u64 as u64)));
			v188 = add_r(v105, mul_r(splat(2u32 as u32), v140));
			v189 = and_r(a1, splat(255u32 as u32));
			v190 = (9259542123273814144u64 as u64);
			v193 = mul64(cat_w(v189, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v70, v160, splat(v18 as u32), splat(v18 as u32), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat(v18 as u32), v160);
			'l32: loop {
				'b37: {
					v213 = any(&v203);
					if v213 {
						v218 = clt_r(v204, v186);
						v219 = and_r(v203, v218);
						v220 = any(&v219);
						if v220 {
							v223 = add_r(v188, v204);
							v225 = clt_r(v223, v118);
							v226 = and_r(v219, v225);
							v227 = bic_r(v219, v225);
							v229 = bsl_r(v227, v118, bsl_r(v226, v223, v205));
							v230 = bsl_r(v219, v229, v206);
							v235 = lda_u64(add64(v35, add64(v167, cat_w(v230, R([vdupq_n_u32(0); 8])))), v219);
							v236 = bsl_w(v219, v235, v207);
							v237 = bsl_w(v219, v236, v208);
							v238 = bsl_w(v219, v237, v209);
							v239 = (v190 as u64);
							v240 = orr_r(v238, splat64(v239 as u64));
							v241 = v193;
							v244 = sub64(v240, and_r(v241, splat64(((!v239)) as u64)));
							v246 = and_r(mvn_r(v238), v241);
							v248 = mvn_r(eor_r(v238, v241));
							v252 = and_r(splat64(v239 as u64), orr_r(v246, and_r(v248, mvn_r(v244))));
							v253 = sub_r(v186, v204);
							v255 = cge_r(v253, splat(8u32 as u32));
							v256 = and_r(v219, v255);
							v257 = bic_r(v219, v255);
							v258 = bsl_w(v256, v252, v210);
							v264 = bsl_w(v257, and_r(v252, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v253), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v258);
							v266 = v264;
							v267 = { let w0 = l64(v266); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v269 = bsl_r(v219, (lo::<8, 16>(v267)), v211);
							v271 = bsl_r(v219, add_r(v212, v269), v212);
							if v220 {
								v274 = add_r(v204, splat(8u32 as u32));
								(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v219, v274, v229, v230, v236, v237, v238, v264, v269, v271);
								continue 'l32;
							} else {
								v215 = v271;
								break 'b37;
							}
						} else {
							v215 = v212;
							break 'b37;
						}
					} else {
						v215 = v212;
						break 'b37;
					}
				}
				'b42: {
					if v74 {
						v284 = splat(16u32 as u32);
						break 'b42;
					} else {
						v280 = ((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v282 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v280 as u64))) as *const u8, iota(0), 152);
						v284 = v282;
						break 'b42;
					}
				}
				'b47: {
					v286 = and_r(R(core::array::from_fn(|r| vshlq_u32(v284.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v289 = add_r(v105, mul_r(splat(2u32 as u32), sub_r(v140, splat(1u32 as u32))));
					v291 = clt_r(v289, v118);
					v292 = bic_r(v70, v291);
					v295 = add64(v167, cat_w(bsl_r(v292, v118, v289), R([vdupq_n_u32(0); 8])));
					if v71 {
						if v71 {
							v329 = lda_u16(add64(v35, v295), v70);
							v330 = cat_w(v329, R([vdupq_n_u32(0); 8]));
							v297 = v330;
							break 'b47;
						} else {
							v297 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v297 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v300 = add_r(v188, (lo::<8, 16>(and_r(v297, splat64(65535u64 as u64)))));
					v302 = add_r(v300, mul_r(v215, v286));
					v304 = clt_r(v302, v118);
					v305 = bic_r(v70, v304);
					v311 = lda_u64(add64(v35, add64(v167, cat_w(bsl_r(v305, v118, v302), R([vdupq_n_u32(0); 8])))), v70);
					v313 = cge_r(v286, splat(8u32 as u32));
					v314 = bic_r(v70, v313);
					v315 = (!0u64);
					v322 = lo::<8, 16>(and_r(v311, bsl_w(v314, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v286, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v315 as u64))));
					v323 = sub_r(v61, v66);
					if v74 {
						v340 = splat(16u32 as u32);
						break 'b50;
					} else {
						v336 = ((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v338 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v336 as u64))) as *const u8, iota(0), 152);
						v340 = v338;
						break 'b50;
					}
				}
				v344 = bsl_r(v70, add_r(add_r(v66, mul_r(v323, v340)), v322), v61);
				v77 = v344;
				break 'b5;
			}
		} else {
			v77 = v61;
			break 'b5;
		}
	}
	return v77;
}

/// `tape_parent`, called.
#[inline(never)]
unsafe extern "C" fn b10_tape_parent(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v4: R<8>;
	let mut v10: u64;
	let mut v12: R<16>;
	let mut v14: R<16>;
	let mut v15: R<16>;
	let mut v16: R<16>;
	let mut v17: R<16>;
	let mut v18: u64;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v22: u64;
	let mut v23: R<8>;
	let mut v24: bool;
	let mut v26: R<8>;
	let mut v27: R<16>;
	let mut v30: R<8>;
	let mut v31: R<8>;
	let mut v33: R<16>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: bool;
	let mut v71: R<8>;
	let mut v72: R<16>;
	let mut v73: R<16>;
	let mut v74: R<16>;
	let mut v40: R<8>;
	let mut v43: R<8>;
	let mut v44: R<8>;
	let mut v45: R<16>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: bool;
	let mut v75: bool;
	let mut v51: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: R<16>;
	let mut v57: R<16>;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<16>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v68: R<16>;
	let mut v79: u64;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v84: bool;
	let mut v87: R<8>;
	let mut v89: R<8>;
	let mut v90: R<8>;
	let mut v91: R<16>;
	let mut v92: R<8>;
	let mut v93: bool;
	let mut v96: R<8>;
	let mut v97: R<16>;
	let mut v98: R<16>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v104: R<16>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: bool;
	let mut v110: R<16>;
	let mut v111: R<16>;
	let mut v115: R<8>;
	let mut v118: R<8>;
	let mut v119: R<8>;
	let mut v120: R<16>;
	let mut v121: R<8>;
	let mut v122: R<8>;
	let mut v123: bool;
	let mut v112: R<16>;
	let mut v126: R<8>;
	let mut v129: R<8>;
	let mut v130: R<8>;
	let mut v131: R<16>;
	let mut v132: R<16>;
	let mut v133: R<8>;
	let mut v134: R<8>;
	let mut v136: R<8>;
	let mut v137: R<8>;
	let mut v138: R<16>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v142: R<16>;
	'b5: {
		v4 = k;
		v10 = 0u64;
		v12 = fla((fp as u64).wrapping_add(0), 152);
		cpy(at((fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v4, 152);
		v14 = ld_u64(((fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v15 = add64(v12, splat64(16u64 as u64));
		v16 = fla((fp as u64).wrapping_add(8), 152);
		v17 = ld_u64(((fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v18 = (((fp as u64).wrapping_add(8).wrapping_add(first(&v4) as u64 * 152)) as *const u64).read_unaligned();
		v20 = ceq_r(a1, splat(0u32 as u32));
		v21 = and_r(v4, v20);
		v22 = (4294967295u32 as u64);
		v23 = bic_r(v4, v21);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(a1, splat(1u32 as u32));
			v27 = b12_clif_f16_get(cx, fp.wrapping_add(13312), v23[0], v23[1], v23[2], v23[3], v23[4], v23[5], v23[6], v23[7], v14[0], v14[1], v14[2], v14[3], v14[4], v14[5], v14[6], v14[7], v14[8], v14[9], v14[10], v14[11], v14[12], v14[13], v14[14], v14[15], v15[0], v15[1], v15[2], v15[3], v15[4], v15[5], v15[6], v15[7], v15[8], v15[9], v15[10], v15[11], v15[12], v15[13], v15[14], v15[15], v18, 0u32, v26[0], v26[1], v26[2], v26[3], v26[4], v26[5], v26[6], v26[7]);
			v30 = eq64(and_r(v27, splat64(1u64 as u64)), splat64(0u64 as u64));
			v31 = and_r(v23, v30);
			v33 = bsl_w(v31, cat_w(v26, R([vdupq_n_u32(0); 8])), splat64(v22 as u64));
			v34 = orr_r(v21, v31);
			v35 = bic_r(v23, v34);
			v36 = any(&v35);
			if v36 {
				v40 = lo::<8, 16>(shr64(v27, (2u64 as u32) % 64));
				v43 = cge_r(sub_r(v40, splat(1u32 as u32)), a1);
				v44 = and_r(v35, v43);
				v45 = bsl_w(v44, splat64(v22 as u64), v33);
				v46 = orr_r(v34, v44);
				v47 = bic_r(v35, v46);
				v48 = any(&v47);
				if v48 {
					v51 = sub_r(a1, v40);
					v54 = ne64(and_r(v27, splat64(2u64 as u64)), splat64(0u64 as u64));
					v55 = and_r(v47, v54);
					v56 = cat_w(v51, R([vdupq_n_u32(0); 8]));
					v57 = bsl_w(v55, v56, v45);
					v58 = orr_r(v46, v55);
					v59 = bic_r(v47, v58);
					v61 = ceq_r(v51, splat(0u32 as u32));
					v62 = and_r(v59, v61);
					v63 = bsl_w(v62, splat64(v22 as u64), v57);
					v64 = orr_r(v58, v62);
					v65 = bic_r(v59, v64);
					v68 = bsl_w(v65, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v56), v63);
					(v71, v72, v73, v74) = (v4, v68, splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				} else {
					(v71, v72, v73, v74) = (v4, v45, splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				}
			} else {
				(v71, v72, v73, v74) = (v4, v33, splat64(v10 as u64), splat64(v10 as u64));
				break 'b5;
			}
		} else {
			(v71, v72, v73, v74) = (v4, splat64(v22 as u64), splat64(v10 as u64), splat64(v10 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v75 = any(&v71);
			if v75 {
				v79 = 1u64.wrapping_shl(32u64 as u32);
				v82 = ne64(and_r(v72, splat64(v79 as u64)), splat64(0u64 as u64));
				v83 = and_r(v71, v82);
				v84 = any(&v83);
				if v84 {
					'b17: {
						v87 = lo::<8, 16>(v72);
						v89 = ceq_r(v87, splat(0u32 as u32));
						v90 = and_r(v83, v89);
						v91 = bsl_w(v90, splat64(v22 as u64), v73);
						v92 = bic_r(v83, v90);
						v93 = any(&v92);
						if v93 {
							v96 = sub_r(v87, splat(1u32 as u32));
							v97 = b12_clif_f16_get(cx, fp.wrapping_add(13312), v92[0], v92[1], v92[2], v92[3], v92[4], v92[5], v92[6], v92[7], v14[0], v14[1], v14[2], v14[3], v14[4], v14[5], v14[6], v14[7], v14[8], v14[9], v14[10], v14[11], v14[12], v14[13], v14[14], v14[15], v15[0], v15[1], v15[2], v15[3], v15[4], v15[5], v15[6], v15[7], v15[8], v15[9], v15[10], v15[11], v15[12], v15[13], v15[14], v15[15], v18, 0u32, v96[0], v96[1], v96[2], v96[3], v96[4], v96[5], v96[6], v96[7]);
							v98 = bsl_w(v92, v97, v74);
							v101 = eq64(and_r(v98, splat64(1u64 as u64)), splat64(0u64 as u64));
							v102 = and_r(v92, v101);
							v104 = bsl_w(v102, cat_w(v96, R([vdupq_n_u32(0); 8])), v91);
							v105 = orr_r(v90, v102);
							v106 = bic_r(v92, v105);
							v107 = any(&v106);
							if v107 {
								v115 = lo::<8, 16>(shr64(v98, (2u64 as u32) % 64));
								v118 = cge_r(sub_r(v115, splat(1u32 as u32)), v87);
								v119 = and_r(v106, v118);
								v120 = bsl_w(v119, splat64(v22 as u64), v104);
								v121 = orr_r(v105, v119);
								v122 = bic_r(v106, v121);
								v123 = any(&v122);
								if v123 {
									v126 = sub_r(v87, v115);
									v129 = ne64(and_r(v98, splat64(2u64 as u64)), splat64(0u64 as u64));
									v130 = and_r(v122, v129);
									v131 = cat_w(v126, R([vdupq_n_u32(0); 8]));
									v132 = bsl_w(v130, v131, v120);
									v133 = orr_r(v121, v130);
									v134 = bic_r(v122, v133);
									v136 = ceq_r(v126, splat(0u32 as u32));
									v137 = and_r(v134, v136);
									v138 = bsl_w(v137, splat64(v22 as u64), v132);
									v139 = orr_r(v133, v137);
									v140 = bic_r(v134, v139);
									v142 = bsl_w(v140, orr_r(splat64(v79 as u64), v131), v138);
									(v110, v111) = (v142, v98);
									break 'b17;
								} else {
									(v110, v111) = (v120, v98);
									break 'b17;
								}
							} else {
								(v110, v111) = (v104, v98);
								break 'b17;
							}
						} else {
							(v110, v111) = (v91, v74);
							break 'b17;
						}
					}
					v112 = bsl_w(v83, v110, v72);
					(v71, v72, v73, v74) = (v83, v112, v110, v111);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		return (lo::<8, 16>(v72));
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b12_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t, a1_8: uint32x4_t, a1_9: uint32x4_t, a1_10: uint32x4_t, a1_11: uint32x4_t, a1_12: uint32x4_t, a1_13: uint32x4_t, a1_14: uint32x4_t, a1_15: uint32x4_t, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7, a1_8, a1_9, a1_10, a1_11, a1_12, a1_13, a1_14, a1_15]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3, a4_4, a4_5, a4_6, a4_7]);
	let mut v10: R<8>;
	let mut v18: u32;
	let mut v27: u64;
	let mut v38: R<8>;
	let mut v39: u32;
	let mut v41: R<8>;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v74: R<8>;
	let mut v63: R<8>;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: u32;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: u64;
	let mut v83: R<16>;
	let mut v85: R<8>;
	let mut v86: R<16>;
	let mut v93: R<16>;
	let mut v96: R<16>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v110: R<8>;
	let mut v108: R<8>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: bool;
	let mut v122: R<16>;
	let mut v112: R<8>;
	let mut v132: R<8>;
	let mut v130: R<8>;
	let mut v133: u32;
	let mut v134: bool;
	let mut v136: bool;
	let mut v145: R<8>;
	let mut v143: R<8>;
	let mut v146: R<8>;
	let mut v147: R<16>;
	let mut v149: R<16>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v151: R<16>;
	let mut v153: u64;
	let mut v155: R<8>;
	let mut v158: R<16>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v166: R<16>;
	let mut v168: R<8>;
	let mut v170: bool;
	let mut v185: R<8>;
	let mut v183: R<8>;
	let mut v188: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v194: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: bool;
	let mut v202: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v209: R<16>;
	let mut v212: R<8>;
	let mut v223: R<16>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<16>;
	let mut v221: R<16>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v226: R<8>;
	let mut v236: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v238: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: u64;
	let mut v245: R<16>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: R<16>;
	let mut v260: R<16>;
	let mut v261: R<16>;
	let mut v262: R<16>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: bool;
	let mut v267: R<8>;
	let mut v275: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v287: R<16>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: u64;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v296: R<16>;
	let mut v298: R<16>;
	let mut v300: R<16>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v316: R<16>;
	let mut v318: R<16>;
	let mut v319: R<16>;
	let mut v321: R<8>;
	let mut v323: R<8>;
	let mut v326: R<8>;
	let mut v336: R<8>;
	let mut v334: R<8>;
	let mut v338: u32;
	let mut v340: R<8>;
	let mut v343: R<8>;
	let mut v345: R<8>;
	let mut v346: R<8>;
	let mut v349: R<16>;
	let mut v351: R<16>;
	let mut v380: R<8>;
	let mut v381: R<16>;
	let mut v354: R<8>;
	let mut v356: R<8>;
	let mut v358: R<8>;
	let mut v359: R<8>;
	let mut v365: R<16>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v374: R<16>;
	'b3: {
		v10 = k;
		v18 = 0u32;
		v27 = 0u64;
		v38 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v39 = 4u32.wrapping_mul(a3);
		v41 = and_r(R(core::array::from_fn(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((v39 as u32) % 32) as i32))))), splat(15u32 as u32));
		v42 = 1u32.wrapping_add(a3);
		v43 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v48 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v49 = mul_r(v43, v48);
		v54 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v55 = add_r(v49, v54);
		if ((v42 == 0u32)) {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v63 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
				v65 = sub_r(v63, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v67 = clt_r(v65, splat(1024u32 as u32));
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(1024u32 as u32), v65);
				v71 = 20u32.wrapping_add(4u32.wrapping_mul(v42));
				if ((v71 == 12u32)) {
					v110 = splat(16u32 as u32);
					break 'b8;
				} else {
					v108 = lda_u32(add64(a1, splat64((((v71.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
					v110 = v108;
					break 'b8;
				}
			}
			v112 = add_r(v55, mul_r(v69, v110));
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v76 = cge_r(v41, splat(8u32 as u32));
		v77 = bic_r(v10, v76);
		v78 = (!0u64);
		v83 = bsl_w(v77, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v41, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64));
		v85 = mul_r(and_r(a4, splat(1023u32 as u32)), v41);
		v86 = cat_w(v74, R([vdupq_n_u32(0); 8]));
		v93 = lda_u64(add64(a0, add64(v86, cat_w(v85, R([vdupq_n_u32(0); 8])))), v10);
		v96 = and_r(v93, v83);
		v98 = eq64(v96, v83);
		v99 = and_r(v10, v98);
		v100 = bic_r(v10, v98);
		v101 = any(&v99);
		if v101 {
			'b12: {
				v115 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v116 = 44u32.wrapping_add(v115);
				v117 = (v116 == 12u32);
				v119 = v117;
				if v119 {
					v132 = splat(16u32 as u32);
					break 'b12;
				} else {
					v130 = lda_u32(add64(a1, splat64((((v116.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = 60u32.wrapping_add(v115);
				v134 = (v133 == 12u32);
				v136 = v134;
				if v136 {
					v145 = splat(16u32 as u32);
					break 'b15;
				} else {
					v143 = lda_u32(add64(a1, splat64((((v133.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(4u32 as u32));
				v147 = cat_w(v145, R([vdupq_n_u32(0); 8]));
				v149 = add64(v147, cat_w(v146, R([vdupq_n_u32(0); 8])));
				if v101 {
					v162 = lda_u32(add64(a0, v149), v99);
					v163 = cat_w(v162, R([vdupq_n_u32(0); 8]));
					v151 = v163;
					break 'b18;
				} else {
					v151 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v153 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v155 = lo::<8, 16>(and_r(v151, splat64(v153 as u64)));
				v158 = add64(v147, cat_w(add_r(v146, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v101 {
					v174 = lda_u32(add64(a0, v158), v99);
					v175 = cat_w(v174, R([vdupq_n_u32(0); 8]));
					v166 = v175;
					break 'b21;
				} else {
					v166 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v168 = lo::<8, 16>(and_r(v166, splat64(v153 as u64)));
				v170 = false;
				if v170 {
					v185 = splat(16u32 as u32);
					break 'b24;
				} else {
					v183 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v188 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v185, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v146);
				v190 = clt_r(splat(4u32 as u32), v188);
				v191 = bic_r(v99, v190);
				v192 = bsl_r(v191, v188, splat(4u32 as u32));
				v194 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v196 = ceq_r(v194, splat(0u32 as u32));
				v197 = bic_r(v99, v196);
				v198 = any(&v197);
				if v198 {
					'b32: {
						v202 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v194, splat(1u32 as u32))));
						v204 = clt_r(v202, v168);
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v168, v202);
						v207 = cat_w(v132, R([vdupq_n_u32(0); 8]));
						v209 = add64(v207, cat_w(v206, R([vdupq_n_u32(0); 8])));
						if v198 {
							if v198 {
								v232 = lda_u16(add64(a0, v209), v197);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 8]));
								v223 = v233;
								break 'b32;
							} else {
								v223 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v223 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v226 = bsl_r(v197, (lo::<8, 16>(and_r(v223, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v212 = v226;
					break 'b29;
				} else {
					v212 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v214 = add_r(v155, mul_r(splat(2u32 as u32), v194));
				v216 = clt_r(v214, v168);
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v168, v214);
				v219 = cat_w(v132, R([vdupq_n_u32(0); 8]));
				v221 = add64(v219, cat_w(v218, R([vdupq_n_u32(0); 8])));
				if v101 {
					if v101 {
						v251 = lda_u16(add64(a0, v221), v99);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 8]));
						v236 = v252;
						break 'b37;
					} else {
						v236 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v236 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v238 = lo::<8, 16>(and_r(v236, splat64(65535u64 as u64)));
			v240 = add_r(v155, mul_r(splat(2u32 as u32), v192));
			v241 = and_r(a4, splat(255u32 as u32));
			v242 = (9259542123273814144u64 as u64);
			v245 = mul64(cat_w(v241, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v270 = clt_r(v256, v238);
						v271 = and_r(v255, v270);
						v272 = any(&v271);
						if v272 {
							v275 = add_r(v240, v256);
							v277 = clt_r(v275, v168);
							v278 = and_r(v271, v277);
							v279 = bic_r(v271, v277);
							v281 = bsl_r(v279, v168, bsl_r(v278, v275, v257));
							v282 = bsl_r(v271, v281, v258);
							v287 = lda_u64(add64(a0, add64(v219, cat_w(v282, R([vdupq_n_u32(0); 8])))), v271);
							v288 = bsl_w(v271, v287, v259);
							v289 = bsl_w(v271, v288, v260);
							v290 = bsl_w(v271, v289, v261);
							v291 = (v242 as u64);
							v292 = orr_r(v290, splat64(v291 as u64));
							v293 = v245;
							v296 = sub64(v292, and_r(v293, splat64(((!v291)) as u64)));
							v298 = and_r(mvn_r(v290), v293);
							v300 = mvn_r(eor_r(v290, v293));
							v304 = and_r(splat64(v291 as u64), orr_r(v298, and_r(v300, mvn_r(v296))));
							v305 = sub_r(v238, v256);
							v307 = cge_r(v305, splat(8u32 as u32));
							v308 = and_r(v271, v307);
							v309 = bic_r(v271, v307);
							v310 = bsl_w(v308, v304, v262);
							v316 = bsl_w(v309, and_r(v304, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v305), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v310);
							v318 = v316;
							v319 = { let w0 = l64(v318); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v321 = bsl_r(v271, (lo::<8, 16>(v319)), v263);
							v323 = bsl_r(v271, add_r(v264, v321), v264);
							if v272 {
								v326 = add_r(v256, splat(8u32 as u32));
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v271, v326, v281, v282, v288, v289, v290, v316, v321, v323);
								continue 'l38;
							} else {
								v267 = v323;
								break 'b43;
							}
						} else {
							v267 = v264;
							break 'b43;
						}
					} else {
						v267 = v264;
						break 'b43;
					}
				}
				'b48: {
					if v170 {
						v336 = splat(16u32 as u32);
						break 'b48;
					} else {
						v334 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
						v336 = v334;
						break 'b48;
					}
				}
				'b53: {
					v338 = (v115.wrapping_add(16u32) & 31u32);
					v340 = and_r(R(core::array::from_fn(|r| vshlq_u32(v336.0[r], vdupq_n_s32(-(((v338 as u32) % 32) as i32))))), splat(15u32 as u32));
					v343 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v345 = clt_r(v343, v168);
					v346 = bic_r(v99, v345);
					v349 = add64(v219, cat_w(bsl_r(v346, v168, v343), R([vdupq_n_u32(0); 8])));
					if v101 {
						if v101 {
							v380 = lda_u16(add64(a0, v349), v99);
							v381 = cat_w(v380, R([vdupq_n_u32(0); 8]));
							v351 = v381;
							break 'b53;
						} else {
							v351 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v351 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v354 = add_r(v240, (lo::<8, 16>(and_r(v351, splat64(65535u64 as u64)))));
				v356 = add_r(v354, mul_r(v267, v340));
				v358 = clt_r(v356, v168);
				v359 = bic_r(v99, v358);
				v365 = lda_u64(add64(a0, add64(v219, cat_w(bsl_r(v359, v168, v356), R([vdupq_n_u32(0); 8])))), v99);
				v367 = cge_r(v340, splat(8u32 as u32));
				v368 = bic_r(v99, v367);
				v374 = and_r(v365, bsl_w(v368, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v340, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64)));
				v122 = v374;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	return bsl_w(v100, v96, v122);
}

/// `tape_code`, called.
#[inline(never)]
unsafe extern "C" fn b25_tape_code(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<16> {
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
	v11 = b9_tape_number(cx, fp.wrapping_add(5632), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0[0], a0[1], a0[2], a0[3], a0[4], a0[5], a0[6], a0[7], a0[8], a0[9], a0[10], a0[11], a0[12], a0[13], a0[14], a0[15], a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
	return add64(v10, mul64(cat_w(v11, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
}

/// `tape_siblings_end`, called.
#[inline(never)]
unsafe extern "C" fn b26_tape_siblings_end(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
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
		v5 = b10_tape_parent(cx, fp.wrapping_add(6144), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0[0], a0[1], a0[2], a0[3], a0[4], a0[5], a0[6], a0[7], a0[8], a0[9], a0[10], a0[11], a0[12], a0[13], a0[14], a0[15], a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v7 = ceq_r(v5, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b6_tape_end_of(cx, fp.wrapping_add(6144), v8[0], v8[1], v8[2], v8[3], v8[4], v8[5], v8[6], v8[7], a0[0], a0[1], a0[2], a0[3], a0[4], a0[5], a0[6], a0[7], a0[8], a0[9], a0[10], a0[11], a0[12], a0[13], a0[14], a0[15], v5[0], v5[1], v5[2], v5[3], v5[4], v5[5], v5[6], v5[7]);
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
unsafe extern "C" fn b27_tape_flags(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v4: R<16>;
	let mut v6: R<8>;
	v0 = k;
	v4 = b25_tape_code(cx, fp.wrapping_add(5632), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0[0], a0[1], a0[2], a0[3], a0[4], a0[5], a0[6], a0[7], a0[8], a0[9], a0[10], a0[11], a0[12], a0[13], a0[14], a0[15], a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
	v6 = lda_u8(add64(v4, splat64(4u64 as u64)), v0);
	return v6;
}

/// `clif_tape_size`, called.
#[inline(never)]
unsafe extern "C" fn b28_clif_tape_size(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v2: R<8>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = b29_clif_f16_get(cx, fp.wrapping_add(5120), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], a0, a1, a2, 0u32, a3);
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
unsafe extern "C" fn b29_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v8: R<8>;
	let mut v16: u32;
	let mut v25: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v66: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v71: u32;
	let mut v87: u64;
	let mut v94: u64;
	let mut v92: u64;
	let mut v73: u32;
	let mut v96: u32;
	let mut v97: u64;
	let mut v104: u64;
	let mut v107: u64;
	let mut v83: u32;
	let mut v81: u32;
	let mut v111: u32;
	let mut v112: u32;
	let mut v116: u64;
	let mut v85: u32;
	let mut v125: u32;
	let mut v123: u32;
	let mut v126: u32;
	let mut v136: u32;
	let mut v134: u32;
	let mut v137: u32;
	let mut v138: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v162: u32;
	let mut v165: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v181: u32;
	let mut v178: u32;
	let mut v183: u32;
	let mut v188: u32;
	let mut v201: u32;
	let mut v189: u64;
	let mut v194: u16;
	let mut v197: u32;
	let mut v202: u64;
	let mut v207: u16;
	let mut v210: u32;
	let mut v212: u32;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u64;
	let mut v219: R<8>;
	let mut v220: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u32;
	let mut v229: bool;
	let mut v243: R<8>;
	let mut v244: R<8>;
	let mut v245: bool;
	let mut v231: u32;
	let mut v248: u32;
	let mut v250: R<8>;
	let mut v251: R<8>;
	let mut v252: R<8>;
	let mut v254: u32;
	let mut v255: u32;
	let mut v260: u64;
	let mut v261: u64;
	let mut v262: u64;
	let mut v263: u64;
	let mut v264: u64;
	let mut v265: u64;
	let mut v266: u64;
	let mut v269: u64;
	let mut v271: u64;
	let mut v273: u64;
	let mut v277: u64;
	let mut v278: u32;
	let mut v280: R<8>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v283: u64;
	let mut v289: u64;
	let mut v292: u64;
	let mut v294: u32;
	let mut v296: u32;
	let mut v232: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v299: u32;
	let mut v304: u32;
	let mut v309: u16;
	let mut v313: u32;
	let mut v315: u32;
	let mut v317: R<8>;
	let mut v318: R<8>;
	let mut v324: u64;
	let mut v327: u64;
	let mut v334: u64;
	let mut v332: u64;
	let mut v335: u64;
	'b3: {
		v8 = k;
		v16 = 0u32;
		v25 = 0u64;
		v35 = a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v39 = (v36.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v40 = 1u32.wrapping_add(a3);
		v41 = a4.wrapping_shr(10u32 as u32);
		v46 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v47 = v41.wrapping_mul(v46);
		v52 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v53 = v47.wrapping_add(v52);
		if ((v40 == 0u32)) {
			v66 = v53;
			break 'b3;
		} else {
			'b8: {
				v61 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v63 = v61.wrapping_sub(v41.wrapping_shl(10u32 as u32));
				if ((v63 < 1024u32)) {
					v71 = v63;
					break 'b8;
				} else {
					v71 = 1024u32;
					break 'b8;
				}
			}
			'b14: {
				v73 = 20u32.wrapping_add(4u32.wrapping_mul(v40));
				if ((v73 == 12u32)) {
					v83 = 16u32;
					break 'b14;
				} else {
					v81 = (((a1.wrapping_add((((v73.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v83 = v81;
					break 'b14;
				}
			}
			v85 = v53.wrapping_add(v71.wrapping_mul(v83));
			v66 = v85;
			break 'b3;
		}
	}
	'b9: {
		if ((v39 >= 8u32)) {
			v87 = (!0u64);
			v94 = v87;
			break 'b9;
		} else {
			v92 = 1u64.wrapping_shl(((v39.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v94 = v92;
			break 'b9;
		}
	}
	'b17: {
		v96 = ((a4 & 1023u32)).wrapping_mul(v39);
		v97 = (v66 as u64);
		v104 = (((a0.wrapping_add(((((((v97.wrapping_add(((v96 as u64))) as u64)) as u64)) as u64))) as u64)) as *const u64).read_unaligned();
		v107 = (((((v104 as u64)) as u64)) & v94);
		if ((v107 == v94)) {
			'b18: {
				v111 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v112 = 44u32.wrapping_add(v111);
				if ((v112 == 12u32)) {
					v125 = 16u32;
					break 'b18;
				} else {
					v123 = (((a1.wrapping_add((((v112.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v125 = v123;
					break 'b18;
				}
			}
			'b21: {
				v126 = 60u32.wrapping_add(v111);
				if ((v126 == 12u32)) {
					v136 = 16u32;
					break 'b21;
				} else {
					v134 = (((a1.wrapping_add((((v126.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v136 = v134;
					break 'b21;
				}
			}
			'b24: {
				v137 = v41.wrapping_mul(4u32);
				v138 = (v136 as u64);
				v143 = (((a0.wrapping_add(((v138.wrapping_add(((v137 as u64))) as u64))) as u64)) as *const u32).read_unaligned();
				v144 = (v143 as u64);
				v146 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v148 = (((v144 & v146)) as u32);
				v154 = (((a0.wrapping_add(((v138.wrapping_add(((v137.wrapping_add(4u32) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
				v157 = (((((v154 as u64)) & v146)) as u32);
				v162 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v165 = v162.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v137);
				if ((4u32 < v165)) {
					v170 = 4u32;
					break 'b24;
				} else {
					v170 = v165;
					break 'b24;
				}
			}
			'b27: {
				v172 = (a4.wrapping_shr(8u32 as u32) & 3u32);
				if ((v172 == 0u32)) {
					v181 = 0u32;
					break 'b27;
				} else {
					'b32: {
						v178 = v148.wrapping_add(2u32.wrapping_mul(v172.wrapping_sub(1u32)));
						if ((v178 < v157)) {
							v188 = v178;
							break 'b32;
						} else {
							v188 = v157;
							break 'b32;
						}
					}
					v189 = (v125 as u64);
					v194 = (((a0.wrapping_add(((v189.wrapping_add(((v188 as u64))) as u64))) as u64)) as *const u16).read_unaligned();
					v197 = (((((v194 as u64)) & 65535u64)) as u32);
					v181 = v197;
					break 'b27;
				}
			}
			'b33: {
				v183 = v148.wrapping_add(2u32.wrapping_mul(v172));
				if ((v183 < v157)) {
					v201 = v183;
					break 'b33;
				} else {
					v201 = v157;
					break 'b33;
				}
			}
			v202 = (v125 as u64);
			v207 = (((a0.wrapping_add(((v202.wrapping_add(((v201 as u64))) as u64))) as u64)) as *const u16).read_unaligned();
			v210 = (((((v207 as u64)) & 65535u64)) as u32);
			v212 = v148.wrapping_add(2u32.wrapping_mul(v170));
			v213 = (a4 & 255u32);
			v214 = (9259542123273814144u64 as u64);
			v217 = ((((v213 as u64)).wrapping_mul(72340172838076673u64)) as u64);
			(v219, v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v8, v181, v16, v16, v25, v25, v25, v25, v16, v181);
			'l34: loop {
				'b39: {
					v229 = any(&v219);
					if v229 {
						v243 = splat(if ((v220 < v210)) { u32::MAX } else { 0 });
						v244 = and_r(v219, v243);
						v245 = any(&v244);
						if v245 {
							v248 = v212.wrapping_add(v220);
							v250 = splat(if ((v248 < v157)) { u32::MAX } else { 0 });
							v251 = and_r(v244, v250);
							v252 = bic_r(v244, v250);
							v254 = if any(&v252) { v157 } else { (if any(&v251) { v248 } else { v221 }) };
							v255 = if any(&v244) { v254 } else { v222 };
							v260 = (((a0.wrapping_add(((v202.wrapping_add(((v255 as u64))) as u64))) as u64)) as *const u64).read_unaligned();
							v261 = if any(&v244) { v260 } else { v223 };
							v262 = if any(&v244) { v261 } else { v224 };
							v263 = if any(&v244) { v262 } else { v225 };
							v264 = (v214 as u64);
							v265 = (v263 | v264);
							v266 = (v217 as u64);
							v269 = v265.wrapping_sub(((v266 & ((!v264)))));
							v271 = (((!v263)) & v266);
							v273 = (!((v263 ^ v266)));
							v277 = (v264 & ((v271 | ((v273 & ((!v269)))))));
							v278 = v210.wrapping_sub(v220);
							v280 = splat(if ((v278 >= 8u32)) { u32::MAX } else { 0 });
							v281 = and_r(v244, v280);
							v282 = bic_r(v244, v280);
							v283 = if any(&v281) { v277 } else { v226 };
							v289 = if any(&v282) { ((v277 & 1u64.wrapping_shl(((8u32.wrapping_mul(v278) as u64)) as u32).wrapping_sub(1u64))) } else { v283 };
							v292 = (((((v289 as u64)) as u64)).count_ones() as u64);
							v294 = if any(&v244) { ((v292 as u32)) } else { v227 };
							v296 = if any(&v244) { v228.wrapping_add(v294) } else { v228 };
							if v245 {
								v299 = v220.wrapping_add(8u32);
								(v219, v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v244, v299, v254, v255, v261, v262, v263, v289, v294, v296);
								continue 'l34;
							} else {
								v231 = v296;
								break 'b39;
							}
						} else {
							v231 = v228;
							break 'b39;
						}
					} else {
						v231 = v228;
						break 'b39;
					}
				}
				'b44: {
					v232 = (((v35 as u64)) as *const u32).read_unaligned();
					v236 = (v232.wrapping_shr(((v111.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v239 = v148.wrapping_add(2u32.wrapping_mul(v170.wrapping_sub(1u32)));
					if ((v239 < v157)) {
						v304 = v239;
						break 'b44;
					} else {
						v304 = v157;
						break 'b44;
					}
				}
				'b47: {
					v309 = (((a0.wrapping_add(((v202.wrapping_add(((v304 as u64))) as u64))) as u64)) as *const u16).read_unaligned();
					v313 = v212.wrapping_add(((((((v309 as u64)) & 65535u64)) as u32)));
					v315 = v313.wrapping_add(v231.wrapping_mul(v236));
					v317 = splat(if ((v315 < v157)) { u32::MAX } else { 0 });
					v318 = bic_r(v8, v317);
					v324 = (((a0.wrapping_add(((v202.wrapping_add((((if any(&v318) { v157 } else { v315 }) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
					if ((v236 >= 8u32)) {
						v327 = (!0u64);
						v334 = v327;
						break 'b47;
					} else {
						v332 = 1u64.wrapping_shl(((v236.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v334 = v332;
						break 'b47;
					}
				}
				v335 = (v324 & v334);
				v116 = v335;
				break 'b17;
			}
		} else {
			v116 = v107;
			break 'b17;
		}
	}
	return v116;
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
	let mut v28: u64;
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
	let mut v780: u64;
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
	let mut v747: i32;
	let mut v464: bool;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v325: bool;
	let mut v520: bool;
	let mut v720: u32;
	let mut v725: R<8>;
	let mut v726: u32;
	let mut v771: u32;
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
	let mut v728: u32;
	let mut v730: R<8>;
	let mut v733: R<16>;
	let mut v734: R<16>;
	let mut v736: u64;
	let mut v784: u64;
	let mut v738: R<8>;
	let mut v740: R<8>;
	let mut v741: bool;
	let mut v341: R<8>;
	let mut v535: R<8>;
	let mut v538: R<8>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v532: R<8>;
	let mut v533: bool;
	let mut v753: u32;
	let mut v344: R<16>;
	let mut v346: bool;
	let mut v544: bool;
	let mut v547: R<8>;
	let mut v550: R<8>;
	let mut v712: u32;
	let mut v756: bool;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v354: bool;
	let mut v701: R<16>;
	let mut v703: u64;
	let mut v782: u64;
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
	let mut v761: R<8>;
	let mut v764: R<8>;
	let mut v358: u64;
	let mut v359: u64;
	let mut v361: u32;
	let mut v364: R<16>;
	let mut v365: R<8>;
	let mut v368: R<8>;
	let mut v369: R<16>;
	let mut v572: R<8>;
	let mut v574: R<8>;
	let mut v766: i32;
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
		v28 = 0u64;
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
						v168 = R(core::array::from_fn(|r| vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1))));
						v173 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v163, v168), 136);
						v174 = R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-5))));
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
					(v193, v194) = (v27, v28);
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
			v223 = R(core::array::from_fn(|r| vshlq_u32(v222.0[r], vdupq_n_s32(-5))));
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
											v780 = v470.wrapping_shl(5u64 as u32);
											{ let v = splat(0u32 as u32); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v780 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v466, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v780 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
													v504 = b25_tape_code(cx, fp.wrapping_add(39936), v499[0], v499[1], v499[2], v499[3], v499[4], v499[5], v499[6], v499[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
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
																							v572 = b2_tape_next(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																							v574 = bsl_r(v507, cne_r(v572, splat(4294967295u32 as u32)), v509);
																							(v542, v543) = (v507, v574);
																							break 'b106;
																						} else {
																							if ((v526 == 22u32)) {
																								v578 = bsl_r(v507, splat(if false { u32::MAX } else { 0 }), v509);
																								v579 = b26_tape_siblings_end(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																								v580 = b4_tape_next_in(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7], v579[0], v579[1], v579[2], v579[3], v579[4], v579[5], v579[6], v579[7]);
																								(v584, v585, v586, v587) = (v507, v580, v578, v27);
																								'l137: loop {
																									'b151: {
																										v588 = any(&v584);
																										if v588 {
																											v594 = cne_r(v585, splat(4294967295u32 as u32));
																											v595 = and_r(v584, v594);
																											v596 = any(&v595);
																											if v596 {
																												v599 = b27_tape_flags(cx, fp.wrapping_add(39936), v595[0], v595[1], v595[2], v595[3], v595[4], v595[5], v595[6], v595[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v585[0], v585[1], v585[2], v585[3], v585[4], v585[5], v585[6], v585[7]);
																												v602 = cne_r(and_r(v599, splat(1u32 as u32)), splat(0u32 as u32));
																												v603 = and_r(v595, v602);
																												v604 = bsl_r(v603, splat(if true { u32::MAX } else { 0 }), v586);
																												v605 = orr_r(v587, v603);
																												v606 = bic_r(v595, v605);
																												v607 = bic_r(v606, v442);
																												v608 = any(&v607);
																												if v608 {
																													v611 = b4_tape_next_in(cx, fp.wrapping_add(39936), v607[0], v607[1], v607[2], v607[3], v607[4], v607[5], v607[6], v607[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v585[0], v585[1], v585[2], v585[3], v585[4], v585[5], v585[6], v585[7], v579[0], v579[1], v579[2], v579[3], v579[4], v579[5], v579[6], v579[7]);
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
																									v615 = b6_tape_end_of(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																									v616 = b7_tape_first_child(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																									(v620, v621, v622, v623) = (v507, v616, v614, v27);
																									'l144: loop {
																										'b160: {
																											v624 = any(&v620);
																											if v624 {
																												v630 = cne_r(v621, splat(4294967295u32 as u32));
																												v631 = and_r(v620, v630);
																												v632 = any(&v631);
																												if v632 {
																													v635 = b27_tape_flags(cx, fp.wrapping_add(39936), v631[0], v631[1], v631[2], v631[3], v631[4], v631[5], v631[6], v631[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v621[0], v621[1], v621[2], v621[3], v621[4], v621[5], v621[6], v621[7]);
																													v638 = cne_r(and_r(v635, splat(1u32 as u32)), splat(0u32 as u32));
																													v639 = and_r(v631, v638);
																													v640 = bsl_r(v639, splat(if true { u32::MAX } else { 0 }), v622);
																													v641 = orr_r(v623, v639);
																													v642 = bic_r(v631, v641);
																													v643 = bic_r(v642, v442);
																													v644 = any(&v643);
																													if v644 {
																														v647 = b4_tape_next_in(cx, fp.wrapping_add(39936), v643[0], v643[1], v643[2], v643[3], v643[4], v643[5], v643[6], v643[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v621[0], v621[1], v621[2], v621[3], v621[4], v621[5], v621[6], v621[7], v615[0], v615[1], v615[2], v615[3], v615[4], v615[5], v615[6], v615[7]);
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
																										v650 = b8_tape_size(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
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
																			v782 = v703.wrapping_shl(5u64 as u32);
																			v704 = add64(v701, splat64(v782 as u64));
																			v706 = R(core::array::from_fn(|r| vshlq_u32(and_r(v543, splat(1)).0[r], vdupq_n_s32((((v489 as u32) % 32) as i32)))));
																			v707 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v782 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
																			{ let v = orr_r(v707, v706); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v782 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v542, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v782 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
												v747 = (words8(and_r(bsl_r(v494, splat(if ((v455.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v494) & 31] as i32);
												if ((v747 != 0)) {
													(v725, v726) = (v494, 0u32);
													'l93: loop {
														v728 = v455.wrapping_add(v726).wrapping_mul(v62);
														v730 = add_r(add_r(splat(v728 as u32), v225), v435);
														v733 = add64(splat64(v11 as u64), mul64(cat_w(v730, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
														v734 = fla((fp as u64).wrapping_add(35328), 4);
														v736 = ((v726 as u64)).wrapping_mul(4u64);
														v784 = v736.wrapping_shl(5u64 as u32);
														v738 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v784 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
														{ let i = words8(v730); stj_u32(v725, v738, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v740 = bic_r(v725, v442);
														v741 = any(&v740);
														if v741 {
															v753 = v726.wrapping_add(1u32);
															if v741 {
																'b129: {
																	v756 = (v753 < 8u32);
																	if v756 {
																		v761 = bsl_r(v740, splat(if ((v455.wrapping_add(v753) < v60)) { u32::MAX } else { 0 }), splat(if v756 { u32::MAX } else { 0 }));
																		v764 = v761;
																		break 'b129;
																	} else {
																		v764 = splat(if v756 { u32::MAX } else { 0 });
																		break 'b129;
																	}
																}
																v766 = (words8(and_r(v764, splat(1)))[first(&v740) & 31] as i32);
																if ((v766 != 0)) {
																	(v725, v726) = (v740, v753);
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
										v771 = v455.wrapping_add(8u32);
										if v464 {
											if ((v771 < v60)) {
												(v454, v455, v456) = (v476, v771, v493);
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
	let mut v28: u64;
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
	let mut v1124: u64;
	let mut v1125: u64;
	let mut v1127: u32;
	let mut v1129: u64;
	let mut v1130: R<8>;
	let mut v1132: R<16>;
	let mut v1134: u64;
	let mut v1135: R<16>;
	let mut v1136: R<16>;
	let mut v1138: R<16>;
	let mut v1145: R<16>;
	let mut v1149: R<8>;
	let mut v1150: R<8>;
	let mut v1152: R<8>;
	let mut v1154: R<8>;
	let mut v1155: R<8>;
	let mut v1156: bool;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: R<8>;
	let mut v195: u64;
	let mut v779: R<8>;
	let mut v781: R<8>;
	let mut v782: R<8>;
	let mut v784: R<8>;
	let mut v785: R<8>;
	let mut v786: R<8>;
	let mut v787: R<8>;
	let mut v788: bool;
	let mut v196: R<8>;
	let mut v791: R<8>;
	let mut v793: R<8>;
	let mut v794: R<8>;
	let mut v795: R<8>;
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
	let mut v798: R<8>;
	let mut v799: u32;
	let mut v800: R<8>;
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
	let mut v801: bool;
	let mut v447: R<8>;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v451: R<8>;
	let mut v254: R<8>;
	let mut v810: R<8>;
	let mut v811: u32;
	let mut v257: R<16>;
	let mut v259: bool;
	let mut v812: R<16>;
	let mut v814: u64;
	let mut v1165: u64;
	let mut v817: R<8>;
	let mut v818: bool;
	let mut v820: R<8>;
	let mut v832: R<8>;
	let mut v833: u32;
	let mut v834: R<8>;
	let mut v454: R<8>;
	let mut v455: u32;
	let mut v456: R<8>;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: bool;
	let mut v824: u32;
	let mut v835: bool;
	let mut v457: bool;
	let mut v271: u64;
	let mut v272: u64;
	let mut v274: u32;
	let mut v277: R<16>;
	let mut v278: R<8>;
	let mut v281: R<8>;
	let mut v282: R<16>;
	let mut v842: R<8>;
	let mut v843: R<8>;
	let mut v844: bool;
	let mut v837: R<8>;
	let mut v466: R<8>;
	let mut v467: u32;
	let mut v283: R<8>;
	let mut v847: R<8>;
	let mut v848: R<16>;
	let mut v838: R<8>;
	let mut v839: bool;
	let mut v468: R<16>;
	let mut v470: u64;
	let mut v1159: u64;
	let mut v473: R<8>;
	let mut v474: bool;
	let mut v476: R<8>;
	let mut v488: R<8>;
	let mut v489: u32;
	let mut v490: R<8>;
	let mut v286: R<16>;
	let mut v288: bool;
	let mut v851: R<8>;
	let mut v852: u32;
	let mut v853: R<8>;
	let mut v857: R<8>;
	let mut v480: u32;
	let mut v491: bool;
	let mut v290: u64;
	let mut v292: u32;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v296: bool;
	let mut v854: u32;
	let mut v858: R<8>;
	let mut v859: bool;
	let mut v1091: i32;
	let mut v808: bool;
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
	let mut v864: bool;
	let mut v1064: u32;
	let mut v1069: R<8>;
	let mut v1070: u32;
	let mut v1115: u32;
	let mut v503: R<8>;
	let mut v504: R<16>;
	let mut v494: R<8>;
	let mut v495: bool;
	let mut v312: R<8>;
	let mut v869: u32;
	let mut v870: u32;
	let mut v871: u32;
	let mut v875: R<8>;
	let mut v1072: u32;
	let mut v1074: R<8>;
	let mut v1077: R<16>;
	let mut v1078: R<16>;
	let mut v1080: u64;
	let mut v1169: u64;
	let mut v1082: R<8>;
	let mut v1084: R<8>;
	let mut v1085: bool;
	let mut v507: R<8>;
	let mut v508: u32;
	let mut v509: R<8>;
	let mut v513: R<8>;
	let mut v315: R<16>;
	let mut v317: bool;
	let mut v879: R<8>;
	let mut v882: R<8>;
	let mut v886: R<8>;
	let mut v887: R<8>;
	let mut v876: R<8>;
	let mut v877: bool;
	let mut v1097: u32;
	let mut v510: u32;
	let mut v514: R<8>;
	let mut v515: bool;
	let mut v747: i32;
	let mut v464: bool;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v325: bool;
	let mut v888: bool;
	let mut v891: R<8>;
	let mut v894: R<8>;
	let mut v1056: u32;
	let mut v1100: bool;
	let mut v520: bool;
	let mut v720: u32;
	let mut v725: R<8>;
	let mut v726: u32;
	let mut v771: u32;
	let mut v329: u64;
	let mut v330: u64;
	let mut v332: u32;
	let mut v335: R<16>;
	let mut v336: R<8>;
	let mut v339: R<8>;
	let mut v340: R<16>;
	let mut v1045: R<16>;
	let mut v1047: u64;
	let mut v1167: u64;
	let mut v1048: R<16>;
	let mut v1050: R<8>;
	let mut v1051: R<8>;
	let mut v898: u32;
	let mut v899: u32;
	let mut v900: R<16>;
	let mut v901: R<8>;
	let mut v904: R<8>;
	let mut v905: R<8>;
	let mut v906: R<8>;
	let mut v907: R<8>;
	let mut v912: R<8>;
	let mut v1105: R<8>;
	let mut v1108: R<8>;
	let mut v525: u32;
	let mut v526: u32;
	let mut v527: u32;
	let mut v531: R<8>;
	let mut v728: u32;
	let mut v730: R<8>;
	let mut v733: R<16>;
	let mut v734: R<16>;
	let mut v736: u64;
	let mut v1163: u64;
	let mut v738: R<8>;
	let mut v740: R<8>;
	let mut v741: bool;
	let mut v341: R<8>;
	let mut v916: R<8>;
	let mut v918: R<8>;
	let mut v1110: i32;
	let mut v535: R<8>;
	let mut v538: R<8>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v532: R<8>;
	let mut v533: bool;
	let mut v753: u32;
	let mut v344: R<16>;
	let mut v346: bool;
	let mut v922: R<8>;
	let mut v923: R<8>;
	let mut v924: R<8>;
	let mut v928: R<8>;
	let mut v929: R<8>;
	let mut v930: R<8>;
	let mut v931: R<8>;
	let mut v544: bool;
	let mut v547: R<8>;
	let mut v550: R<8>;
	let mut v712: u32;
	let mut v756: bool;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v354: bool;
	let mut v932: bool;
	let mut v958: R<8>;
	let mut v959: R<8>;
	let mut v960: R<8>;
	let mut v964: R<8>;
	let mut v965: R<8>;
	let mut v966: R<8>;
	let mut v967: R<8>;
	let mut v701: R<16>;
	let mut v703: u64;
	let mut v1161: u64;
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
	let mut v761: R<8>;
	let mut v764: R<8>;
	let mut v358: u64;
	let mut v359: u64;
	let mut v361: u32;
	let mut v364: R<16>;
	let mut v365: R<8>;
	let mut v368: R<8>;
	let mut v369: R<16>;
	let mut v938: R<8>;
	let mut v939: R<8>;
	let mut v940: bool;
	let mut v934: R<8>;
	let mut v968: bool;
	let mut v994: R<8>;
	let mut v996: R<8>;
	let mut v998: R<8>;
	let mut v1000: R<8>;
	let mut v1001: u32;
	let mut v1002: R<8>;
	let mut v1003: R<8>;
	let mut v572: R<8>;
	let mut v574: R<8>;
	let mut v766: i32;
	let mut v370: R<8>;
	let mut v943: R<8>;
	let mut v946: R<8>;
	let mut v947: R<8>;
	let mut v948: R<8>;
	let mut v949: R<8>;
	let mut v950: R<8>;
	let mut v951: R<8>;
	let mut v952: bool;
	let mut v935: R<8>;
	let mut v974: R<8>;
	let mut v975: R<8>;
	let mut v976: bool;
	let mut v970: R<8>;
	let mut v1004: bool;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v584: R<8>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v373: R<16>;
	let mut v375: bool;
	let mut v955: R<8>;
	let mut v979: R<8>;
	let mut v982: R<8>;
	let mut v983: R<8>;
	let mut v984: R<8>;
	let mut v985: R<8>;
	let mut v986: R<8>;
	let mut v987: R<8>;
	let mut v988: bool;
	let mut v971: R<8>;
	let mut v1010: R<8>;
	let mut v1013: R<8>;
	let mut v1014: R<8>;
	let mut v1015: bool;
	let mut v1006: R<8>;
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
	let mut v991: R<8>;
	let mut v1018: R<16>;
	let mut v1021: R<16>;
	let mut v1022: R<8>;
	let mut v1025: R<8>;
	let mut v1026: R<8>;
	let mut v1027: R<8>;
	let mut v1028: R<8>;
	let mut v1029: R<8>;
	let mut v1030: R<8>;
	let mut v1031: R<8>;
	let mut v1034: R<8>;
	let mut v1035: R<8>;
	let mut v1036: R<8>;
	let mut v1037: R<8>;
	let mut v1038: R<8>;
	let mut v1039: bool;
	let mut v1007: R<8>;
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
	let mut v1042: u32;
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
		v28 = 0u64;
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
						v169 = R(core::array::from_fn(|r| vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1))));
						v174 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v164, v169), 136);
						v175 = R(core::array::from_fn(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-5))));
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
						(v194, v195) = (v27, v28);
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
				v224 = R(core::array::from_fn(|r| vshlq_u32(v223.0[r], vdupq_n_s32(-5))));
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
												v1159 = v470.wrapping_shl(5u64 as u32);
												{ let v = splat(0u32 as u32); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1159 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v466, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1159 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
														v504 = b25_tape_code(cx, fp.wrapping_add(39936), v499[0], v499[1], v499[2], v499[3], v499[4], v499[5], v499[6], v499[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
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
																								v572 = b2_tape_next(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																								v574 = bsl_r(v507, cne_r(v572, splat(4294967295u32 as u32)), v509);
																								(v542, v543) = (v507, v574);
																								break 'b186;
																							} else {
																								if ((v526 == 22u32)) {
																									v578 = bsl_r(v507, splat(if false { u32::MAX } else { 0 }), v509);
																									v579 = b26_tape_siblings_end(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																									v580 = b4_tape_next_in(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7], v579[0], v579[1], v579[2], v579[3], v579[4], v579[5], v579[6], v579[7]);
																									(v584, v585, v586, v587) = (v507, v580, v578, v27);
																									'l238: loop {
																										'b259: {
																											v588 = any(&v584);
																											if v588 {
																												v594 = cne_r(v585, splat(4294967295u32 as u32));
																												v595 = and_r(v584, v594);
																												v596 = any(&v595);
																												if v596 {
																													v599 = b27_tape_flags(cx, fp.wrapping_add(39936), v595[0], v595[1], v595[2], v595[3], v595[4], v595[5], v595[6], v595[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v585[0], v585[1], v585[2], v585[3], v585[4], v585[5], v585[6], v585[7]);
																													v602 = cne_r(and_r(v599, splat(1u32 as u32)), splat(0u32 as u32));
																													v603 = and_r(v595, v602);
																													v604 = bsl_r(v603, splat(if true { u32::MAX } else { 0 }), v586);
																													v605 = orr_r(v587, v603);
																													v606 = bic_r(v595, v605);
																													v607 = bic_r(v606, v442);
																													v608 = any(&v607);
																													if v608 {
																														v611 = b4_tape_next_in(cx, fp.wrapping_add(39936), v607[0], v607[1], v607[2], v607[3], v607[4], v607[5], v607[6], v607[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v585[0], v585[1], v585[2], v585[3], v585[4], v585[5], v585[6], v585[7], v579[0], v579[1], v579[2], v579[3], v579[4], v579[5], v579[6], v579[7]);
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
																										v615 = b6_tape_end_of(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																										v616 = b7_tape_first_child(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
																										(v620, v621, v622, v623) = (v507, v616, v614, v27);
																										'l250: loop {
																											'b268: {
																												v624 = any(&v620);
																												if v624 {
																													v630 = cne_r(v621, splat(4294967295u32 as u32));
																													v631 = and_r(v620, v630);
																													v632 = any(&v631);
																													if v632 {
																														v635 = b27_tape_flags(cx, fp.wrapping_add(39936), v631[0], v631[1], v631[2], v631[3], v631[4], v631[5], v631[6], v631[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v621[0], v621[1], v621[2], v621[3], v621[4], v621[5], v621[6], v621[7]);
																														v638 = cne_r(and_r(v635, splat(1u32 as u32)), splat(0u32 as u32));
																														v639 = and_r(v631, v638);
																														v640 = bsl_r(v639, splat(if true { u32::MAX } else { 0 }), v622);
																														v641 = orr_r(v623, v639);
																														v642 = bic_r(v631, v641);
																														v643 = bic_r(v642, v442);
																														v644 = any(&v643);
																														if v644 {
																															v647 = b4_tape_next_in(cx, fp.wrapping_add(39936), v643[0], v643[1], v643[2], v643[3], v643[4], v643[5], v643[6], v643[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v621[0], v621[1], v621[2], v621[3], v621[4], v621[5], v621[6], v621[7], v615[0], v615[1], v615[2], v615[3], v615[4], v615[5], v615[6], v615[7]);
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
																											v650 = b8_tape_size(cx, fp.wrapping_add(39936), v507[0], v507[1], v507[2], v507[3], v507[4], v507[5], v507[6], v507[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v503[0], v503[1], v503[2], v503[3], v503[4], v503[5], v503[6], v503[7]);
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
																				v1161 = v703.wrapping_shl(5u64 as u32);
																				v704 = add64(v701, splat64(v1161 as u64));
																				v706 = R(core::array::from_fn(|r| vshlq_u32(and_r(v543, splat(1)).0[r], vdupq_n_s32((((v489 as u32) % 32) as i32)))));
																				v707 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1161 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
																				{ let v = orr_r(v707, v706); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1161 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v542, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1161 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
													v747 = (words8(and_r(bsl_r(v494, splat(if ((v455.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v494) & 31] as i32);
													if ((v747 != 0)) {
														(v725, v726) = (v494, 0u32);
														'l164: loop {
															v728 = v455.wrapping_add(v726).wrapping_mul(v62);
															v730 = add_r(add_r(splat(v728 as u32), v226), v435);
															v733 = add64(splat64(v11 as u64), mul64(cat_w(v730, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v734 = fla((fp as u64).wrapping_add(35328), 4);
															v736 = ((v726 as u64)).wrapping_mul(4u64);
															v1163 = v736.wrapping_shl(5u64 as u32);
															v738 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1163 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
															{ let i = words8(v730); stj_u32(v725, v738, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v740 = bic_r(v725, v442);
															v741 = any(&v740);
															if v741 {
																v753 = v726.wrapping_add(1u32);
																if v741 {
																	'b217: {
																		v756 = (v753 < 8u32);
																		if v756 {
																			v761 = bsl_r(v740, splat(if ((v455.wrapping_add(v753) < v60)) { u32::MAX } else { 0 }), splat(if v756 { u32::MAX } else { 0 }));
																			v764 = v761;
																			break 'b217;
																		} else {
																			v764 = splat(if v756 { u32::MAX } else { 0 });
																			break 'b217;
																		}
																	}
																	v766 = (words8(and_r(v764, splat(1)))[first(&v740) & 31] as i32);
																	if ((v766 != 0)) {
																		(v725, v726) = (v740, v753);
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
											v771 = v455.wrapping_add(8u32);
											if v464 {
												if ((v771 < v60)) {
													(v454, v455, v456) = (v476, v771, v493);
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
				v1124 = (((v94 as u64)) as *const u64).read_unaligned();
				v1125 = (((v151 as u64)) as *const u64).read_unaligned();
				v1127 = (((v1125.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1129 = v1124.wrapping_sub(((v1127 as u64)));
				v1130 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, v142, 136);
				v1132 = add64(splat64(v1129 as u64), cat_w(v1130, R([vdupq_n_u32(0); 8])));
				v1134 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v1135 = fla((fp as u64).wrapping_add(44544), 152);
				v1136 = add64(v1135, splat64(16u64 as u64));
				cpy(at((fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v142, 136), &v8, 136);
				v1138 = fla((fp as u64).wrapping_add(49664), 152);
				cpy(at((fp as u64).wrapping_add(49664).wrapping_add(16u64), iota(0), 152), at((fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), &v8, 136);
				{ let i = words8(iota(0)); stjf_u64(v1132, |j| (((fp as u64).wrapping_add(49664).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				{ let i = words8(iota(0)); stjf_u64(splat64(v1134 as u64), |j| (((fp as u64).wrapping_add(49664).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1145 = fla((fp as u64).wrapping_add(29184), 152);
				cpyb((fp as u64).wrapping_add(29184), (fp as u64).wrapping_add(49664), &v8, 152);
				cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(29184), &v8, 152);
				v1149 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, v142, 136);
				v1150 = R(core::array::from_fn(|r| vshlq_u32(v1149.0[r], vdupq_n_s32(-5))));
				v1152 = add_r(v1150, mul_r(splat(2u32 as u32), v142));
				v1154 = clt_r(v93, v1152);
				v1155 = bic_r(v8, v1154);
				v1156 = any(&v1155);
				if v1156 {
					v779 = sub_r(v93, v1152);
					v781 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1155, v142), 136);
					v782 = mul_r(v779, splat(32u32 as u32));
					v784 = cge_r(v782, v781);
					v785 = and_r(v1155, v784);
					v786 = orr_r(v1154, v785);
					v787 = bic_r(v1155, v786);
					v788 = any(&v787);
					if v788 {
						v791 = sub_r(v781, v782);
						v793 = clt_r(splat(32u32 as u32), v791);
						v794 = bic_r(v787, v793);
						v795 = bsl_r(v794, v791, splat(32u32 as u32));
						if v788 {
							if ((0u32 < v60)) {
								(v798, v799, v800) = (v787, 0u32, splat(if v56 { u32::MAX } else { 0 }));
								'l40: loop {
									'b51: {
										v801 = any(&v798);
										if v801 {
											(v810, v811) = (v798, 0u32);
											'l50: loop {
												v812 = fla((fp as u64).wrapping_add(35328), 4);
												v814 = ((v811 as u64)).wrapping_mul(4u64);
												v1165 = v814.wrapping_shl(5u64 as u32);
												{ let v = splat(0u32 as u32); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1165 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v810, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1165 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v817 = bic_r(v810, v786);
												v818 = any(&v817);
												if v818 {
													v824 = v811.wrapping_add(1u32);
													if v818 {
														if ((v824 < 8u32)) {
															(v810, v811) = (v817, v824);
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
									v820 = bic_r(v798, v786);
									(v832, v833, v834) = (v820, 0u32, v800);
									'l58: loop {
										'b73: {
											v835 = any(&v832);
											if v835 {
												v842 = clt_r(splat(v833 as u32), v795);
												v843 = and_r(v832, v842);
												v844 = any(&v843);
												if v844 {
													'b88: {
														v847 = add_r(v782, splat(v833 as u32));
														v848 = b25_tape_code(cx, fp.wrapping_add(39936), v843[0], v843[1], v843[2], v843[3], v843[4], v843[5], v843[6], v843[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v847[0], v847[1], v847[2], v847[3], v847[4], v847[5], v847[6], v847[7]);
														if v844 {
															(v851, v852, v853) = (v843, 0u32, v834);
															'l87: loop {
																v854 = v799.wrapping_add(v852);
																if ((v854 >= v60)) {
																	v857 = v853;
																	break 'b88;
																} else {
																	'b125: {
																		v864 = any(&v851);
																		if v864 {
																			'b137: {
																				v869 = (((v10.wrapping_add((((v854 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v870 = (v869 & 255u32);
																				v871 = v869.wrapping_shr(8u32 as u32);
																				if ((v870 == 1u32)) {
																					v879 = lda_u16(v848, v851);
																					v882 = bsl_r(v851, ceq_r(v879, splat(v871 as u32)), v853);
																					(v886, v887) = (v851, v882);
																					break 'b137;
																				} else {
																					if ((v870 == 2u32)) {
																						v891 = lda_u16(add64(v848, splat64(2u64 as u64)), v851);
																						v894 = bsl_r(v851, ceq_r(v891, splat(v871 as u32)), v853);
																						(v886, v887) = (v851, v894);
																						break 'b137;
																					} else {
																						if ((v870 == 3u32)) {
																							v898 = (v871 & 255u32);
																							v899 = v871.wrapping_shr(8u32 as u32);
																							v900 = add64(v848, splat64(4u64 as u64));
																							v901 = lda_u8(v900, v851);
																							v904 = ceq_r(and_r(v901, splat(v898 as u32)), splat(v898 as u32));
																							v905 = v904;
																							v906 = and_r(v851, v905);
																							v907 = lda_u8(v900, v906);
																							v912 = bsl_r(v851, and_r(v904, ceq_r(and_r(v907, splat(v899 as u32)), splat(0u32 as u32))), v853);
																							(v886, v887) = (v851, v912);
																							break 'b137;
																						} else {
																							if ((v870 == 18u32)) {
																								v916 = b2_tape_next(cx, fp.wrapping_add(39936), v851[0], v851[1], v851[2], v851[3], v851[4], v851[5], v851[6], v851[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v847[0], v847[1], v847[2], v847[3], v847[4], v847[5], v847[6], v847[7]);
																								v918 = bsl_r(v851, cne_r(v916, splat(4294967295u32 as u32)), v853);
																								(v886, v887) = (v851, v918);
																								break 'b137;
																							} else {
																								if ((v870 == 22u32)) {
																									v922 = bsl_r(v851, splat(if false { u32::MAX } else { 0 }), v853);
																									v923 = b26_tape_siblings_end(cx, fp.wrapping_add(39936), v851[0], v851[1], v851[2], v851[3], v851[4], v851[5], v851[6], v851[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v847[0], v847[1], v847[2], v847[3], v847[4], v847[5], v847[6], v847[7]);
																									v924 = b4_tape_next_in(cx, fp.wrapping_add(39936), v851[0], v851[1], v851[2], v851[3], v851[4], v851[5], v851[6], v851[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v847[0], v847[1], v847[2], v847[3], v847[4], v847[5], v847[6], v847[7], v923[0], v923[1], v923[2], v923[3], v923[4], v923[5], v923[6], v923[7]);
																									(v928, v929, v930, v931) = (v851, v924, v922, v27);
																									'l195: loop {
																										'b221: {
																											v932 = any(&v928);
																											if v932 {
																												v938 = cne_r(v929, splat(4294967295u32 as u32));
																												v939 = and_r(v928, v938);
																												v940 = any(&v939);
																												if v940 {
																													v943 = b27_tape_flags(cx, fp.wrapping_add(39936), v939[0], v939[1], v939[2], v939[3], v939[4], v939[5], v939[6], v939[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v929[0], v929[1], v929[2], v929[3], v929[4], v929[5], v929[6], v929[7]);
																													v946 = cne_r(and_r(v943, splat(1u32 as u32)), splat(0u32 as u32));
																													v947 = and_r(v939, v946);
																													v948 = bsl_r(v947, splat(if true { u32::MAX } else { 0 }), v930);
																													v949 = orr_r(v931, v947);
																													v950 = bic_r(v939, v949);
																													v951 = bic_r(v950, v786);
																													v952 = any(&v951);
																													if v952 {
																														v955 = b4_tape_next_in(cx, fp.wrapping_add(39936), v951[0], v951[1], v951[2], v951[3], v951[4], v951[5], v951[6], v951[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v929[0], v929[1], v929[2], v929[3], v929[4], v929[5], v929[6], v929[7], v923[0], v923[1], v923[2], v923[3], v923[4], v923[5], v923[6], v923[7]);
																														(v928, v929, v930, v931) = (v951, v955, v948, v949);
																														continue 'l195;
																													} else {
																														v934 = v948;
																														break 'b221;
																													}
																												} else {
																													v934 = v930;
																													break 'b221;
																												}
																											} else {
																												v934 = v930;
																												break 'b221;
																											}
																										}
																										v935 = bic_r(v851, v786);
																										(v886, v887) = (v935, v934);
																										break 'b137;
																									}
																								} else {
																									if ((v870 == 21u32)) {
																										v958 = bsl_r(v851, splat(if false { u32::MAX } else { 0 }), v853);
																										v959 = b6_tape_end_of(cx, fp.wrapping_add(39936), v851[0], v851[1], v851[2], v851[3], v851[4], v851[5], v851[6], v851[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v847[0], v847[1], v847[2], v847[3], v847[4], v847[5], v847[6], v847[7]);
																										v960 = b7_tape_first_child(cx, fp.wrapping_add(39936), v851[0], v851[1], v851[2], v851[3], v851[4], v851[5], v851[6], v851[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v847[0], v847[1], v847[2], v847[3], v847[4], v847[5], v847[6], v847[7]);
																										(v964, v965, v966, v967) = (v851, v960, v958, v27);
																										'l210: loop {
																											'b235: {
																												v968 = any(&v964);
																												if v968 {
																													v974 = cne_r(v965, splat(4294967295u32 as u32));
																													v975 = and_r(v964, v974);
																													v976 = any(&v975);
																													if v976 {
																														v979 = b27_tape_flags(cx, fp.wrapping_add(39936), v975[0], v975[1], v975[2], v975[3], v975[4], v975[5], v975[6], v975[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v965[0], v965[1], v965[2], v965[3], v965[4], v965[5], v965[6], v965[7]);
																														v982 = cne_r(and_r(v979, splat(1u32 as u32)), splat(0u32 as u32));
																														v983 = and_r(v975, v982);
																														v984 = bsl_r(v983, splat(if true { u32::MAX } else { 0 }), v966);
																														v985 = orr_r(v967, v983);
																														v986 = bic_r(v975, v985);
																														v987 = bic_r(v986, v786);
																														v988 = any(&v987);
																														if v988 {
																															v991 = b4_tape_next_in(cx, fp.wrapping_add(39936), v987[0], v987[1], v987[2], v987[3], v987[4], v987[5], v987[6], v987[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v965[0], v965[1], v965[2], v965[3], v965[4], v965[5], v965[6], v965[7], v959[0], v959[1], v959[2], v959[3], v959[4], v959[5], v959[6], v959[7]);
																															(v964, v965, v966, v967) = (v987, v991, v984, v985);
																															continue 'l210;
																														} else {
																															v970 = v984;
																															break 'b235;
																														}
																													} else {
																														v970 = v966;
																														break 'b235;
																													}
																												} else {
																													v970 = v966;
																													break 'b235;
																												}
																											}
																											v971 = bic_r(v851, v786);
																											(v886, v887) = (v971, v970);
																											break 'b137;
																										}
																									} else {
																										if ((v870 == 19u32)) {
																											v994 = b8_tape_size(cx, fp.wrapping_add(39936), v851[0], v851[1], v851[2], v851[3], v851[4], v851[5], v851[6], v851[7], v148[0], v148[1], v148[2], v148[3], v148[4], v148[5], v148[6], v148[7], v148[8], v148[9], v148[10], v148[11], v148[12], v148[13], v148[14], v148[15], v847[0], v847[1], v847[2], v847[3], v847[4], v847[5], v847[6], v847[7]);
																											v996 = bsl_r(v851, cgt_r(v994, splat(1u32 as u32)), v853);
																											(v886, v887) = (v851, v996);
																											break 'b137;
																										} else {
																											v998 = bsl_r(v851, splat(if false { u32::MAX } else { 0 }), v853);
																											(v1000, v1001, v1002, v1003) = (v851, 0u32, v998, v27);
																											'l224: loop {
																												'b247: {
																													v1004 = any(&v1000);
																													if v1004 {
																														v1010 = lda_u8(add64(v848, splat64(5u64 as u64)), v1000);
																														v1013 = clt_r(splat(v1001 as u32), v1010);
																														v1014 = and_r(v1000, v1013);
																														v1015 = any(&v1014);
																														if v1015 {
																															v1018 = add64(v848, splat64(8u64 as u64));
																															v1021 = add64(v1018, splat64((((v1001 as u64)).wrapping_mul(2u64)) as u64));
																															v1022 = lda_u16(v1021, v1014);
																															v1025 = ceq_r(v1022, splat(v871 as u32));
																															v1026 = and_r(v1014, v1025);
																															v1027 = bsl_r(v1026, splat(if true { u32::MAX } else { 0 }), v1002);
																															v1028 = orr_r(v1003, v1026);
																															v1029 = bic_r(v1014, v1028);
																															v1030 = bic_r(v1029, v786);
																															v1031 = lda_u16(v1021, v1030);
																															v1034 = cgt_r(v1031, splat(v871 as u32));
																															v1035 = and_r(v1030, v1034);
																															v1036 = orr_r(v1028, v1035);
																															v1037 = bic_r(v1014, v1036);
																															v1038 = bic_r(v1037, v786);
																															v1039 = any(&v1038);
																															if v1039 {
																																v1042 = v1001.wrapping_add(1u32);
																																(v1000, v1001, v1002, v1003) = (v1038, v1042, v1027, v1036);
																																continue 'l224;
																															} else {
																																v1006 = v1027;
																																break 'b247;
																															}
																														} else {
																															v1006 = v1002;
																															break 'b247;
																														}
																													} else {
																														v1006 = v1002;
																														break 'b247;
																													}
																												}
																												v1007 = bic_r(v851, v786);
																												(v886, v887) = (v1007, v1006);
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
																			v888 = any(&v886);
																			if v888 {
																				v1045 = fla((fp as u64).wrapping_add(35328), 4);
																				v1047 = ((v852 as u64)).wrapping_mul(4u64);
																				v1167 = v1047.wrapping_shl(5u64 as u32);
																				v1048 = add64(v1045, splat64(v1167 as u64));
																				v1050 = R(core::array::from_fn(|r| vshlq_u32(and_r(v887, splat(1)).0[r], vdupq_n_s32((((v833 as u32) % 32) as i32)))));
																				v1051 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1167 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
																				{ let v = orr_r(v1051, v1050); { let o: R<8> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1167 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<8> = bsl_r(v886, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1167 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v875 = v887;
																				break 'b125;
																			} else {
																				v875 = v887;
																				break 'b125;
																			}
																		} else {
																			v875 = v853;
																			break 'b125;
																		}
																	}
																	v876 = bic_r(v851, v786);
																	v877 = any(&v876);
																	if v877 {
																		v1056 = v852.wrapping_add(1u32);
																		if v877 {
																			if ((v1056 < 8u32)) {
																				(v851, v852, v853) = (v876, v1056, v875);
																				continue 'l87;
																			} else {
																				v857 = v875;
																				break 'b88;
																			}
																		} else {
																			v857 = v875;
																			break 'b88;
																		}
																	} else {
																		v857 = v875;
																		break 'b88;
																	}
																}
															}
														} else {
															v857 = v834;
															break 'b88;
														}
													}
													v858 = bic_r(v843, v786);
													v859 = any(&v858);
													if v859 {
														v1064 = v833.wrapping_add(1u32);
														(v832, v833, v834) = (v858, v1064, v857);
														continue 'l58;
													} else {
														v837 = v857;
														break 'b73;
													}
												} else {
													v837 = v834;
													break 'b73;
												}
											} else {
												v837 = v834;
												break 'b73;
											}
										}
										'b91: {
											v838 = bic_r(v820, v786);
											v839 = any(&v838);
											if v839 {
												if v839 {
													v1091 = (words8(and_r(bsl_r(v838, splat(if ((v799.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v838) & 31] as i32);
													if ((v1091 != 0)) {
														(v1069, v1070) = (v838, 0u32);
														'l114: loop {
															v1072 = v799.wrapping_add(v1070).wrapping_mul(v62);
															v1074 = add_r(add_r(splat(v1072 as u32), v1152), v779);
															v1077 = add64(splat64(v11 as u64), mul64(cat_w(v1074, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v1078 = fla((fp as u64).wrapping_add(35328), 4);
															v1080 = ((v1070 as u64)).wrapping_mul(4u64);
															v1169 = v1080.wrapping_shl(5u64 as u32);
															v1082 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32((((fp as u64).wrapping_add(35328).wrapping_add((v1169 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
															{ let i = words8(v1074); stj_u32(v1069, v1082, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v1084 = bic_r(v1069, v786);
															v1085 = any(&v1084);
															if v1085 {
																v1097 = v1070.wrapping_add(1u32);
																if v1085 {
																	'b172: {
																		v1100 = (v1097 < 8u32);
																		if v1100 {
																			v1105 = bsl_r(v1084, splat(if ((v799.wrapping_add(v1097) < v60)) { u32::MAX } else { 0 }), splat(if v1100 { u32::MAX } else { 0 }));
																			v1108 = v1105;
																			break 'b172;
																		} else {
																			v1108 = splat(if v1100 { u32::MAX } else { 0 });
																			break 'b172;
																		}
																	}
																	v1110 = (words8(and_r(v1108, splat(1)))[first(&v1084) & 31] as i32);
																	if ((v1110 != 0)) {
																		(v1069, v1070) = (v1084, v1097);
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
										v808 = any(&v820);
										if v808 {
											v1115 = v799.wrapping_add(8u32);
											if v808 {
												if ((v1115 < v60)) {
													(v798, v799, v800) = (v820, v1115, v837);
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

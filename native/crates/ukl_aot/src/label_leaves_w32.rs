//! `label_leaves` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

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
unsafe fn b2_tape_next(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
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
		v17 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v6, 152);
		v19 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v20 = add64(v17, splat64(16u64 as u64));
		v21 = fla((cx.fp as u64).wrapping_add(8), 152);
		v22 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v23 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v6) as u64 * 152)) as *const u64).read_unaligned();
		v25 = ceq_r(a1, splat(0u32 as u32));
		v26 = and_r(v6, v25);
		v27 = (4294967295u32 as u64);
		v28 = bic_r(v6, v26);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(a1, splat(1u32 as u32));
			v32 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v28, v19, v20, v23, 0u32, v31);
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
							v106 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v101, v19, v20, v23, 0u32, v105);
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
					v154 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v85, v19, v20, v23, 0u32, v82);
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
						v190 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v188 as u64))) as *const u8, iota(0), 152);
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
					v201 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v85, v19, v20, v23, 0u32, a1);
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
						v232 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v230 as u64))) as *const u8, iota(0), 152);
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
unsafe fn b4_tape_next_in(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>, a2: R<8>) -> R<8> {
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
		v12 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v2, 152);
		v14 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v15 = add64(v12, splat64(16u64 as u64));
		v16 = fla((cx.fp as u64).wrapping_add(8), 152);
		v17 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v19 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v14, v15, v18, 0u32, a1);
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
	v46 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 152);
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
unsafe fn b6_tape_end_of(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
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
		v10 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v2, 152);
		v12 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v13 = add64(v10, splat64(16u64 as u64));
		v14 = fla((cx.fp as u64).wrapping_add(8), 152);
		v15 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v16 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v17 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v12, v13, v16, 0u32, a1);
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
	v44 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v42 as u64))) as *const u8, iota(0), 152);
	v46 = clt_r(v39, v44);
	v47 = bic_r(v2, v46);
	v48 = bsl_r(v47, v44, v39);
	v50 = clt_r(v48, v35);
	v51 = bic_r(v2, v50);
	return bsl_r(v51, v48, v35);
}

/// `tape_first_child`, called.
#[inline(never)]
unsafe fn b7_tape_first_child(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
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
		v9 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v2, 152);
		v11 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v12 = add64(v9, splat64(16u64 as u64));
		v13 = fla((cx.fp as u64).wrapping_add(8), 152);
		v14 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v15 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v16 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v11, v12, v15, 0u32, a1);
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
unsafe fn b8_tape_size(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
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
	v5 = fla((cx.fp as u64).wrapping_add(0), 152);
	cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v0, 152);
	v7 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
	v8 = add64(v5, splat64(16u64 as u64));
	v9 = fla((cx.fp as u64).wrapping_add(8), 152);
	v10 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
	v11 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
	(v13, v14, v15) = (v0, v0, splat(v4 as u32));
	'l1: loop {
		v16 = any(&v13);
		if v16 {
			v18 = iota(cx.lid0 % 32);
			v19 = (words8(v18)[first(&v13) & 31] as u32);
			v21 = ceq_r(v18, splat(v19 as u32));
			v22 = and_r(v13, v21);
			v23 = (((cx.fp as u64).wrapping_add(0).wrapping_add(first(&v22) as u64 * 152)) as *const u64).read_unaligned();
			v24 = (l64(v8)[first(&v22) & 31] as u64);
			v25 = (words8(a1)[first(&v22) & 31] as u32);
			v26 = b28_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v22, v23, v24, v11, v25);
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
unsafe fn b9_tape_number(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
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
		v33 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v11, 152);
		v35 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v36 = add64(v33, splat64(16u64 as u64));
		v37 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v40 = ((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v42 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v40 as u64))) as *const u8, iota(0), 152);
		v43 = mul_r(v37, v42);
		v46 = ((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v48 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v46 as u64))) as *const u8, iota(0), 152);
		v49 = add_r(v43, v48);
		v50 = and_r(a1, splat(1023u32 as u32));
		v51 = cat_w(v49, R([vdupq_n_u32(0); 8]));
		v58 = lda_u8(add64(v35, add64(v51, cat_w(v50, R([vdupq_n_u32(0); 8])))), v11);
		v61 = lo::<8, 16>(and_r(cat_w(v58, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)));
		v64 = ((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v66 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v64 as u64))) as *const u8, iota(0), 152);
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
					v84 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v82 as u64))) as *const u8, iota(0), 152);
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
					v93 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v91 as u64))) as *const u8, iota(0), 152);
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
					v131 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v129 as u64))) as *const u8, iota(0), 152);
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
						v282 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v280 as u64))) as *const u8, iota(0), 152);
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
						v338 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(16u64).wrapping_add((v336 as u64))) as *const u8, iota(0), 152);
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
unsafe fn b10_tape_parent(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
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
		v12 = fla((cx.fp as u64).wrapping_add(0), 152);
		cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 152), l64(a0), &v4, 152);
		v14 = ld_u64(((cx.fp as u64).wrapping_add(0)) as *const u8, iota(0), 152);
		v15 = add64(v12, splat64(16u64 as u64));
		v16 = fla((cx.fp as u64).wrapping_add(8), 152);
		v17 = ld_u64(((cx.fp as u64).wrapping_add(8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64).wrapping_add(8).wrapping_add(first(&v4) as u64 * 152)) as *const u64).read_unaligned();
		v20 = ceq_r(a1, splat(0u32 as u32));
		v21 = and_r(v4, v20);
		v22 = (4294967295u32 as u64);
		v23 = bic_r(v4, v21);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(a1, splat(1u32 as u32));
			v27 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, v14, v15, v18, 0u32, v26);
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
							v97 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v92, v14, v15, v18, 0u32, v96);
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
unsafe fn b12_clif_f16_get(cx: Cx, k: R<8>, a0: R<16>, a1: R<16>, a2: u64, a3: u32, a4: R<8>) -> R<16> {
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
unsafe fn b25_tape_code(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<16> {
	let mut v0: R<8>;
	let mut v5: R<16>;
	let mut v7: R<8>;
	let mut v10: R<16>;
	let mut v11: R<8>;
	v0 = k;
	v5 = lda_u64(a0, v0);
	v7 = lda_u32(add64(a0, splat64(100u64 as u64)), v0);
	v10 = add64(v5, sx64(v7));
	v11 = b9_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
	return add64(v10, mul64(cat_w(v11, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
}

/// `tape_siblings_end`, called.
#[inline(never)]
unsafe fn b26_tape_siblings_end(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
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
		v5 = b10_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1);
		v7 = ceq_r(v5, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v8, a0, v5);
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
unsafe fn b27_tape_flags(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v4: R<16>;
	let mut v6: R<8>;
	v0 = k;
	v4 = b25_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
	v6 = lda_u8(add64(v4, splat64(4u64 as u64)), v0);
	return v6;
}

/// `clif_tape_size`, called.
#[inline(never)]
unsafe fn b28_clif_tape_size(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<8>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = b29_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, a0, a1, a2, 0u32, a3);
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
unsafe fn b29_clif_f16_get(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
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
	let mut v9: R<8>;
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
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: R<8>;
	let mut v32: u64;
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
	let mut v97: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v83: u32;
	let mut v88: u32;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: bool;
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
	let mut v146: R<16>;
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
	let mut v207: R<16>;
	let mut v209: u64;
	let mut v213: R<16>;
	let mut v215: R<16>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v222: R<8>;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: bool;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: R<8>;
	let mut v234: R<8>;
	let mut v235: bool;
	let mut v432: R<8>;
	let mut v434: R<8>;
	let mut v435: R<8>;
	let mut v437: R<8>;
	let mut v438: R<8>;
	let mut v439: R<8>;
	let mut v440: R<8>;
	let mut v441: bool;
	let mut v239: u64;
	let mut v240: u64;
	let mut v242: u32;
	let mut v245: R<16>;
	let mut v246: R<8>;
	let mut v249: R<8>;
	let mut v250: R<16>;
	let mut v444: R<8>;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v251: R<8>;
	let mut v254: R<16>;
	let mut v256: bool;
	let mut v451: R<8>;
	let mut v452: u32;
	let mut v453: R<8>;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: bool;
	let mut v454: bool;
	let mut v268: u64;
	let mut v269: u64;
	let mut v271: u32;
	let mut v274: R<16>;
	let mut v275: R<8>;
	let mut v278: R<8>;
	let mut v279: R<16>;
	let mut v463: R<8>;
	let mut v464: u32;
	let mut v280: R<8>;
	let mut v465: R<16>;
	let mut v467: u64;
	let mut v470: R<8>;
	let mut v471: bool;
	let mut v473: R<8>;
	let mut v485: R<8>;
	let mut v486: u32;
	let mut v487: R<8>;
	let mut v283: R<16>;
	let mut v285: bool;
	let mut v477: u32;
	let mut v488: bool;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: bool;
	let mut v495: R<8>;
	let mut v496: R<8>;
	let mut v497: bool;
	let mut v490: R<8>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u32;
	let mut v303: R<16>;
	let mut v304: R<8>;
	let mut v307: R<8>;
	let mut v308: R<16>;
	let mut v500: R<8>;
	let mut v501: R<16>;
	let mut v491: R<8>;
	let mut v492: bool;
	let mut v309: R<8>;
	let mut v504: R<8>;
	let mut v505: u32;
	let mut v506: R<8>;
	let mut v510: R<8>;
	let mut v312: R<16>;
	let mut v314: bool;
	let mut v507: u32;
	let mut v511: R<8>;
	let mut v512: bool;
	let mut v744: i32;
	let mut v461: bool;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: bool;
	let mut v517: bool;
	let mut v717: u32;
	let mut v722: R<8>;
	let mut v723: u32;
	let mut v768: u32;
	let mut v326: u64;
	let mut v327: u64;
	let mut v329: u32;
	let mut v332: R<16>;
	let mut v333: R<8>;
	let mut v336: R<8>;
	let mut v337: R<16>;
	let mut v522: u32;
	let mut v523: u32;
	let mut v524: u32;
	let mut v528: R<8>;
	let mut v725: u32;
	let mut v727: R<8>;
	let mut v730: R<16>;
	let mut v731: R<16>;
	let mut v733: u64;
	let mut v735: R<8>;
	let mut v737: R<8>;
	let mut v738: bool;
	let mut v338: R<8>;
	let mut v532: R<8>;
	let mut v535: R<8>;
	let mut v539: R<8>;
	let mut v540: R<8>;
	let mut v529: R<8>;
	let mut v530: bool;
	let mut v750: u32;
	let mut v341: R<16>;
	let mut v343: bool;
	let mut v541: bool;
	let mut v544: R<8>;
	let mut v547: R<8>;
	let mut v709: u32;
	let mut v753: bool;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<8>;
	let mut v350: R<8>;
	let mut v351: bool;
	let mut v698: R<16>;
	let mut v700: u64;
	let mut v701: R<16>;
	let mut v703: R<8>;
	let mut v704: R<8>;
	let mut v551: u32;
	let mut v552: u32;
	let mut v553: R<16>;
	let mut v554: R<8>;
	let mut v557: R<8>;
	let mut v558: R<8>;
	let mut v559: R<8>;
	let mut v560: R<8>;
	let mut v565: R<8>;
	let mut v758: R<8>;
	let mut v761: R<8>;
	let mut v355: u64;
	let mut v356: u64;
	let mut v358: u32;
	let mut v361: R<16>;
	let mut v362: R<8>;
	let mut v365: R<8>;
	let mut v366: R<16>;
	let mut v569: R<8>;
	let mut v571: R<8>;
	let mut v763: i32;
	let mut v367: R<8>;
	let mut v575: R<8>;
	let mut v576: R<8>;
	let mut v577: R<8>;
	let mut v581: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: R<8>;
	let mut v370: R<16>;
	let mut v372: bool;
	let mut v585: bool;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v613: R<8>;
	let mut v617: R<8>;
	let mut v618: R<8>;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<8>;
	let mut v379: R<8>;
	let mut v380: bool;
	let mut v591: R<8>;
	let mut v592: R<8>;
	let mut v593: bool;
	let mut v587: R<8>;
	let mut v621: bool;
	let mut v647: R<8>;
	let mut v649: R<8>;
	let mut v651: R<8>;
	let mut v653: R<8>;
	let mut v654: u32;
	let mut v655: R<8>;
	let mut v656: R<8>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v387: u32;
	let mut v390: R<16>;
	let mut v391: R<8>;
	let mut v394: R<8>;
	let mut v395: R<16>;
	let mut v596: R<8>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: bool;
	let mut v588: R<8>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: bool;
	let mut v623: R<8>;
	let mut v657: bool;
	let mut v396: R<8>;
	let mut v608: R<8>;
	let mut v632: R<8>;
	let mut v635: R<8>;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v641: bool;
	let mut v624: R<8>;
	let mut v663: R<8>;
	let mut v666: R<8>;
	let mut v667: R<8>;
	let mut v668: bool;
	let mut v659: R<8>;
	let mut v399: R<16>;
	let mut v401: bool;
	let mut v644: R<8>;
	let mut v671: R<16>;
	let mut v674: R<16>;
	let mut v675: R<8>;
	let mut v678: R<8>;
	let mut v679: R<8>;
	let mut v680: R<8>;
	let mut v681: R<8>;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v684: R<8>;
	let mut v687: R<8>;
	let mut v688: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v691: R<8>;
	let mut v692: bool;
	let mut v660: R<8>;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<8>;
	let mut v408: R<8>;
	let mut v409: bool;
	let mut v695: u32;
	let mut v413: u64;
	let mut v414: u64;
	let mut v416: u32;
	let mut v419: R<16>;
	let mut v420: R<8>;
	let mut v423: R<8>;
	let mut v424: R<16>;
	let mut v425: R<8>;
	let mut v428: R<16>;
	let mut v430: R<16>;
	'b5: {
		v9 = k;
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v28 = R([vdupq_n_u32(0); 8]);
		v32 = 0u64;
		v56 = false;
		v58 = (((v13.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v13.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v13.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v23 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v94 = (cx.fp as u64).wrapping_add(11776);
	v95 = (cx.fp as u64).wrapping_add(42240);
	(((v95 as u64)) as *mut u64).write_unaligned(v14);
	v97 = (cx.fp as u64).wrapping_add(42248);
	(((v97 as u64)) as *mut u64).write_unaligned(v15);
	v99 = (cx.fp as u64).wrapping_add(42256);
	(((v99 as u64)) as *mut u64).write_unaligned(v16);
	v101 = (cx.fp as u64).wrapping_add(42264);
	(((v101 as u64)) as *mut u64).write_unaligned(v17);
	v103 = (cx.fp as u64).wrapping_add(42272);
	(((v103 as u64)) as *mut u64).write_unaligned(v18);
	v105 = (cx.fp as u64).wrapping_add(42280);
	(((v105 as u64)) as *mut u64).write_unaligned(v19);
	v107 = (cx.fp as u64).wrapping_add(42288);
	(((v107 as u64)) as *mut u64).write_unaligned(v20);
	v109 = (cx.fp as u64).wrapping_add(42296);
	(((v109 as u64)) as *mut u64).write_unaligned(v21);
	v111 = (cx.fp as u64).wrapping_add(42304);
	(((v111 as u64)) as *mut u64).write_unaligned(v22);
	v113 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v95 as u64) as *const u8, (v113 as u64) as *mut u8, 72);
	v115 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v113 as u64) as *const u8, (v115 as u64) as *mut u8, 72);
	v117 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v115 as u64) as *const u8, (v117 as u64) as *mut u8, 72);
	v119 = (cx.fp as u64).wrapping_add(42752);
	core::ptr::copy((v117 as u64) as *const u8, (v119 as u64) as *mut u8, 72);
	v121 = (cx.fp as u64).wrapping_add(42824);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v121 as u64)) as *mut u64).write_unaligned(v10.wrapping_add(((((v124 & ((!63u64)))) as u64))));
	v130 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v119 as u64) as *const u8, (v130 as u64) as *mut u8, 80);
	v132 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v130 as u64) as *const u8, (v132 as u64) as *mut u8, 80);
	core::ptr::copy((v132 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v139, v140, v141) = (v9, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v142 = any(&v139);
				if v142 {
					v162 = cgt_r(sub_r(v140, v141), splat(1u32 as u32));
					v163 = and_r(v139, v162);
					v164 = any(&v163);
					if v164 {
						v168 = R(core::array::from_fn(|r| vshlq_u32(add_r(v141, v140).0[r], vdupq_n_s32(-1))));
						v173 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v163, v168), 136);
						v174 = R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-5))));
						v178 = cle_r(add_r(v174, mul_r(splat(2u32 as u32), v168)), v93);
						v179 = and_r(v163, v178);
						v180 = bic_r(v163, v178);
						v181 = bsl_r(v179, v168, v141);
						v182 = bsl_r(v180, v168, v140);
						(v139, v140, v141) = (v163, v182, v181);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v146 = add64(splat64(v10 as u64), mul64(cat_w(v141, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
				v147 = fla((cx.fp as u64).wrapping_add(24320), 152);
				v148 = fla((cx.fp as u64).wrapping_add(44544), 152);
				v150 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v9, v141), 136);
				v151 = v94.wrapping_add(64u64);
				v152 = (((v151 as u64)) as *const u64).read_unaligned();
				v154 = (((v152.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = ceq_r(splat(v154 as u32), v150);
				v157 = and_r(v9, v156);
				v158 = any(&v157);
				if v158 {
					v185 = (((v94 as u64)) as *const u64).read_unaligned();
					v186 = (((v151 as u64)) as *const u64).read_unaligned();
					v188 = (((v186.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v190 = v185.wrapping_sub(((v188 as u64)));
					(v193, v194) = (v157, v190);
					break 'b20;
				} else {
					(v193, v194) = (v28, v32);
					break 'b20;
				}
			}
			'b23: {
				v195 = bic_r(v9, v193);
				if ((v154 == 0u32)) {
					v198 = bsl_w(v195, splat64(0u64 as u64), splat64(v194 as u64));
					v202 = v198;
					break 'b23;
				} else {
					v200 = any(&v195);
					if v200 {
						'b32: {
							v229 = (((v151 as u64)) as *const u64).read_unaligned();
							v231 = (((v229.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v233 = ceq_r(splat(v231 as u32), v150);
							v234 = and_r(v195, v233);
							v235 = any(&v234);
							if v235 {
								v239 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v240 = (((v151 as u64)) as *const u64).read_unaligned();
								v242 = (((v240.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v245 = bsl_w(v234, splat64(v239.wrapping_sub(((v242 as u64))) as u64), splat64(v194 as u64));
								v246 = orr_r(v193, v234);
								(v249, v250) = (v246, v245);
								break 'b32;
							} else {
								(v249, v250) = (v193, splat64(v194 as u64));
								break 'b32;
							}
						}
						v251 = bic_r(v195, v249);
						if ((v231 == 0u32)) {
							v254 = bsl_w(v251, splat64(0u64 as u64), v250);
							v202 = v254;
							break 'b23;
						} else {
							v256 = any(&v251);
							if v256 {
								'b46: {
									v258 = (((v151 as u64)) as *const u64).read_unaligned();
									v260 = (((v258.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v262 = ceq_r(splat(v260 as u32), v150);
									v263 = and_r(v251, v262);
									v264 = any(&v263);
									if v264 {
										v268 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v269 = (((v151 as u64)) as *const u64).read_unaligned();
										v271 = (((v269.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v274 = bsl_w(v263, splat64(v268.wrapping_sub(((v271 as u64))) as u64), v250);
										v275 = orr_r(v249, v263);
										(v278, v279) = (v275, v274);
										break 'b46;
									} else {
										(v278, v279) = (v249, v250);
										break 'b46;
									}
								}
								v280 = bic_r(v251, v278);
								if ((v260 == 0u32)) {
									v283 = bsl_w(v280, splat64(0u64 as u64), v279);
									v202 = v283;
									break 'b23;
								} else {
									v285 = any(&v280);
									if v285 {
										'b67: {
											v287 = (((v151 as u64)) as *const u64).read_unaligned();
											v289 = (((v287.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v291 = ceq_r(splat(v289 as u32), v150);
											v292 = and_r(v280, v291);
											v293 = any(&v292);
											if v293 {
												v297 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v298 = (((v151 as u64)) as *const u64).read_unaligned();
												v300 = (((v298.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v303 = bsl_w(v292, splat64(v297.wrapping_sub(((v300 as u64))) as u64), v279);
												v304 = orr_r(v278, v292);
												(v307, v308) = (v304, v303);
												break 'b67;
											} else {
												(v307, v308) = (v278, v279);
												break 'b67;
											}
										}
										v309 = bic_r(v280, v307);
										if ((v289 == 0u32)) {
											v312 = bsl_w(v309, splat64(0u64 as u64), v308);
											v202 = v312;
											break 'b23;
										} else {
											v314 = any(&v309);
											if v314 {
												'b96: {
													v316 = (((v151 as u64)) as *const u64).read_unaligned();
													v318 = (((v316.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v320 = ceq_r(splat(v318 as u32), v150);
													v321 = and_r(v309, v320);
													v322 = any(&v321);
													if v322 {
														v326 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v327 = (((v151 as u64)) as *const u64).read_unaligned();
														v329 = (((v327.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v332 = bsl_w(v321, splat64(v326.wrapping_sub(((v329 as u64))) as u64), v308);
														v333 = orr_r(v307, v321);
														(v336, v337) = (v333, v332);
														break 'b96;
													} else {
														(v336, v337) = (v307, v308);
														break 'b96;
													}
												}
												v338 = bic_r(v309, v336);
												if ((v318 == 0u32)) {
													v341 = bsl_w(v338, splat64(0u64 as u64), v337);
													v202 = v341;
													break 'b23;
												} else {
													v343 = any(&v338);
													if v343 {
														'b130: {
															v345 = (((v151 as u64)) as *const u64).read_unaligned();
															v347 = (((v345.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v349 = ceq_r(splat(v347 as u32), v150);
															v350 = and_r(v338, v349);
															v351 = any(&v350);
															if v351 {
																v355 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v356 = (((v151 as u64)) as *const u64).read_unaligned();
																v358 = (((v356.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v361 = bsl_w(v350, splat64(v355.wrapping_sub(((v358 as u64))) as u64), v337);
																v362 = orr_r(v336, v350);
																(v365, v366) = (v362, v361);
																break 'b130;
															} else {
																(v365, v366) = (v336, v337);
																break 'b130;
															}
														}
														v367 = bic_r(v338, v365);
														if ((v347 == 0u32)) {
															v370 = bsl_w(v367, splat64(0u64 as u64), v366);
															v202 = v370;
															break 'b23;
														} else {
															v372 = any(&v367);
															if v372 {
																'b155: {
																	v374 = (((v151 as u64)) as *const u64).read_unaligned();
																	v376 = (((v374.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v378 = ceq_r(splat(v376 as u32), v150);
																	v379 = and_r(v367, v378);
																	v380 = any(&v379);
																	if v380 {
																		v384 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v385 = (((v151 as u64)) as *const u64).read_unaligned();
																		v387 = (((v385.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v390 = bsl_w(v379, splat64(v384.wrapping_sub(((v387 as u64))) as u64), v366);
																		v391 = orr_r(v365, v379);
																		(v394, v395) = (v391, v390);
																		break 'b155;
																	} else {
																		(v394, v395) = (v365, v366);
																		break 'b155;
																	}
																}
																v396 = bic_r(v367, v394);
																if ((v376 == 0u32)) {
																	v399 = bsl_w(v396, splat64(0u64 as u64), v395);
																	v202 = v399;
																	break 'b23;
																} else {
																	v401 = any(&v396);
																	if v401 {
																		'b176: {
																			v403 = (((v151 as u64)) as *const u64).read_unaligned();
																			v405 = (((v403.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v407 = ceq_r(splat(v405 as u32), v150);
																			v408 = and_r(v396, v407);
																			v409 = any(&v408);
																			if v409 {
																				v413 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v414 = (((v151 as u64)) as *const u64).read_unaligned();
																				v416 = (((v414.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v419 = bsl_w(v408, splat64(v413.wrapping_sub(((v416 as u64))) as u64), v395);
																				v420 = orr_r(v394, v408);
																				(v423, v424) = (v420, v419);
																				break 'b176;
																			} else {
																				(v423, v424) = (v394, v395);
																				break 'b176;
																			}
																		}
																		v425 = bic_r(v396, v423);
																		if ((v405 == 0u32)) {
																			v428 = bsl_w(v425, splat64(0u64 as u64), v424);
																			v202 = v428;
																			break 'b23;
																		} else {
																			v430 = bsl_w(v425, splat64(0u64 as u64), v424);
																			v202 = v430;
																			break 'b23;
																		}
																	} else {
																		v202 = v395;
																		break 'b23;
																	}
																}
															} else {
																v202 = v366;
																break 'b23;
															}
														}
													} else {
														v202 = v337;
														break 'b23;
													}
												}
											} else {
												v202 = v308;
												break 'b23;
											}
										}
									} else {
										v202 = v279;
										break 'b23;
									}
								}
							} else {
								v202 = v250;
								break 'b23;
							}
						}
					} else {
						v202 = splat64(v194 as u64);
						break 'b23;
					}
				}
			}
			v203 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v9, v141), 136);
			{ let i = words8(iota(0)); stj_u64(v9, add64(v202, cat_w(v203, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v207 = fla((cx.fp as u64).wrapping_add(44552), 152);
			v209 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			{ let i = words8(iota(0)); stj_u64(v9, splat64(v209 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
			v213 = fla((cx.fp as u64).wrapping_add(49664), 152);
			cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v9, 152);
			v215 = fla((cx.fp as u64).wrapping_add(29184), 152);
			cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v9, 152);
			cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v9, 152);
			v219 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v9, v141), 136);
			v220 = R(core::array::from_fn(|r| vshlq_u32(v219.0[r], vdupq_n_s32(-5))));
			v222 = add_r(v220, mul_r(splat(2u32 as u32), v141));
			v224 = clt_r(v93, v222);
			v225 = and_r(v9, v224);
			v226 = bic_r(v9, v225);
			v227 = any(&v226);
			if v227 {
				v432 = sub_r(v93, v222);
				v434 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v226, v141), 136);
				v435 = mul_r(v432, splat(32u32 as u32));
				v437 = cge_r(v435, v434);
				v438 = and_r(v226, v437);
				v439 = orr_r(v225, v438);
				v440 = bic_r(v226, v439);
				v441 = any(&v440);
				if v441 {
					v444 = sub_r(v434, v435);
					v446 = clt_r(splat(32u32 as u32), v444);
					v447 = bic_r(v440, v446);
					v448 = bsl_r(v447, v444, splat(32u32 as u32));
					if v441 {
						if ((0u32 < v60)) {
							(v451, v452, v453) = (v440, 0u32, splat(if v56 { u32::MAX } else { 0 }));
							'l41: loop {
								'b48: {
									v454 = any(&v451);
									if v454 {
										(v463, v464) = (v451, 0u32);
										'l47: loop {
											v465 = fla((cx.fp as u64).wrapping_add(35328), 32);
											v467 = ((v464 as u64)).wrapping_mul(4u64);
											{ let i = words8(iota(0)); stj_u32(v463, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v467 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											v470 = bic_r(v463, v439);
											v471 = any(&v470);
											if v471 {
												v477 = v464.wrapping_add(1u32);
												if v471 {
													if ((v477 < 8u32)) {
														(v463, v464) = (v470, v477);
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
								v473 = bic_r(v451, v439);
								(v485, v486, v487) = (v473, 0u32, v453);
								'l53: loop {
									'b66: {
										v488 = any(&v485);
										if v488 {
											v495 = clt_r(splat(v486 as u32), v448);
											v496 = and_r(v485, v495);
											v497 = any(&v496);
											if v497 {
												'b75: {
													v500 = add_r(v435, splat(v486 as u32));
													v501 = b25_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v496, v147, v500);
													if v497 {
														(v504, v505, v506) = (v496, 0u32, v487);
														'l74: loop {
															v507 = v452.wrapping_add(v505);
															if ((v507 >= v60)) {
																v510 = v506;
																break 'b75;
															} else {
																'b99: {
																	v517 = any(&v504);
																	if v517 {
																		'b106: {
																			v522 = (((v11.wrapping_add((((v507 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v523 = (v522 & 255u32);
																			v524 = v522.wrapping_shr(8u32 as u32);
																			if ((v523 == 1u32)) {
																				v532 = lda_u16(v501, v504);
																				v535 = bsl_r(v504, ceq_r(v532, splat(v524 as u32)), v506);
																				(v539, v540) = (v504, v535);
																				break 'b106;
																			} else {
																				if ((v523 == 2u32)) {
																					v544 = lda_u16(add64(v501, splat64(2u64 as u64)), v504);
																					v547 = bsl_r(v504, ceq_r(v544, splat(v524 as u32)), v506);
																					(v539, v540) = (v504, v547);
																					break 'b106;
																				} else {
																					if ((v523 == 3u32)) {
																						v551 = (v524 & 255u32);
																						v552 = v524.wrapping_shr(8u32 as u32);
																						v553 = add64(v501, splat64(4u64 as u64));
																						v554 = lda_u8(v553, v504);
																						v557 = ceq_r(and_r(v554, splat(v551 as u32)), splat(v551 as u32));
																						v558 = v557;
																						v559 = and_r(v504, v558);
																						v560 = lda_u8(v553, v559);
																						v565 = bsl_r(v504, and_r(v557, ceq_r(and_r(v560, splat(v552 as u32)), splat(0u32 as u32))), v506);
																						(v539, v540) = (v504, v565);
																						break 'b106;
																					} else {
																						if ((v523 == 18u32)) {
																							v569 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																							v571 = bsl_r(v504, cne_r(v569, splat(4294967295u32 as u32)), v506);
																							(v539, v540) = (v504, v571);
																							break 'b106;
																						} else {
																							if ((v523 == 22u32)) {
																								v575 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																								v576 = b26_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																								v577 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500, v576);
																								(v581, v582, v583, v584) = (v504, v577, v575, v28);
																								'l137: loop {
																									'b151: {
																										v585 = any(&v581);
																										if v585 {
																											v591 = cne_r(v582, splat(4294967295u32 as u32));
																											v592 = and_r(v581, v591);
																											v593 = any(&v592);
																											if v593 {
																												v596 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v592, v147, v582);
																												v599 = cne_r(and_r(v596, splat(1u32 as u32)), splat(0u32 as u32));
																												v600 = and_r(v592, v599);
																												v601 = bsl_r(v600, splat(if true { u32::MAX } else { 0 }), v583);
																												v602 = orr_r(v584, v600);
																												v603 = bic_r(v592, v602);
																												v604 = bic_r(v603, v439);
																												v605 = any(&v604);
																												if v605 {
																													v608 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v604, v147, v582, v576);
																													(v581, v582, v583, v584) = (v604, v608, v601, v602);
																													continue 'l137;
																												} else {
																													v587 = v601;
																													break 'b151;
																												}
																											} else {
																												v587 = v583;
																												break 'b151;
																											}
																										} else {
																											v587 = v583;
																											break 'b151;
																										}
																									}
																									v588 = bic_r(v504, v439);
																									(v539, v540) = (v588, v587);
																									break 'b106;
																								}
																							} else {
																								if ((v523 == 21u32)) {
																									v611 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																									v612 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																									v613 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																									(v617, v618, v619, v620) = (v504, v613, v611, v28);
																									'l144: loop {
																										'b160: {
																											v621 = any(&v617);
																											if v621 {
																												v627 = cne_r(v618, splat(4294967295u32 as u32));
																												v628 = and_r(v617, v627);
																												v629 = any(&v628);
																												if v629 {
																													v632 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v628, v147, v618);
																													v635 = cne_r(and_r(v632, splat(1u32 as u32)), splat(0u32 as u32));
																													v636 = and_r(v628, v635);
																													v637 = bsl_r(v636, splat(if true { u32::MAX } else { 0 }), v619);
																													v638 = orr_r(v620, v636);
																													v639 = bic_r(v628, v638);
																													v640 = bic_r(v639, v439);
																													v641 = any(&v640);
																													if v641 {
																														v644 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v640, v147, v618, v612);
																														(v617, v618, v619, v620) = (v640, v644, v637, v638);
																														continue 'l144;
																													} else {
																														v623 = v637;
																														break 'b160;
																													}
																												} else {
																													v623 = v619;
																													break 'b160;
																												}
																											} else {
																												v623 = v619;
																												break 'b160;
																											}
																										}
																										v624 = bic_r(v504, v439);
																										(v539, v540) = (v624, v623);
																										break 'b106;
																									}
																								} else {
																									if ((v523 == 19u32)) {
																										v647 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																										v649 = bsl_r(v504, cgt_r(v647, splat(1u32 as u32)), v506);
																										(v539, v540) = (v504, v649);
																										break 'b106;
																									} else {
																										v651 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																										(v653, v654, v655, v656) = (v504, 0u32, v651, v28);
																										'l154: loop {
																											'b169: {
																												v657 = any(&v653);
																												if v657 {
																													v663 = lda_u8(add64(v501, splat64(5u64 as u64)), v653);
																													v666 = clt_r(splat(v654 as u32), v663);
																													v667 = and_r(v653, v666);
																													v668 = any(&v667);
																													if v668 {
																														v671 = add64(v501, splat64(8u64 as u64));
																														v674 = add64(v671, splat64((((v654 as u64)).wrapping_mul(2u64)) as u64));
																														v675 = lda_u16(v674, v667);
																														v678 = ceq_r(v675, splat(v524 as u32));
																														v679 = and_r(v667, v678);
																														v680 = bsl_r(v679, splat(if true { u32::MAX } else { 0 }), v655);
																														v681 = orr_r(v656, v679);
																														v682 = bic_r(v667, v681);
																														v683 = bic_r(v682, v439);
																														v684 = lda_u16(v674, v683);
																														v687 = cgt_r(v684, splat(v524 as u32));
																														v688 = and_r(v683, v687);
																														v689 = orr_r(v681, v688);
																														v690 = bic_r(v667, v689);
																														v691 = bic_r(v690, v439);
																														v692 = any(&v691);
																														if v692 {
																															v695 = v654.wrapping_add(1u32);
																															(v653, v654, v655, v656) = (v691, v695, v680, v689);
																															continue 'l154;
																														} else {
																															v659 = v680;
																															break 'b169;
																														}
																													} else {
																														v659 = v655;
																														break 'b169;
																													}
																												} else {
																													v659 = v655;
																													break 'b169;
																												}
																											}
																											v660 = bic_r(v504, v439);
																											(v539, v540) = (v660, v659);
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
																		v541 = any(&v539);
																		if v541 {
																			v698 = fla((cx.fp as u64).wrapping_add(35328), 32);
																			v700 = ((v505 as u64)).wrapping_mul(4u64);
																			v701 = add64(v698, splat64(v700 as u64));
																			v703 = R(core::array::from_fn(|r| vshlq_u32(and_r(v540, splat(1)).0[r], vdupq_n_s32((((v486 as u32) % 32) as i32)))));
																			v704 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v700 as u64))) as *const u8, iota(0), 32);
																			{ let i = words8(iota(0)); stj_u32(v539, orr_r(v704, v703), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v700 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
																			v528 = v540;
																			break 'b99;
																		} else {
																			v528 = v540;
																			break 'b99;
																		}
																	} else {
																		v528 = v506;
																		break 'b99;
																	}
																}
																v529 = bic_r(v504, v439);
																v530 = any(&v529);
																if v530 {
																	v709 = v505.wrapping_add(1u32);
																	if v530 {
																		if ((v709 < 8u32)) {
																			(v504, v505, v506) = (v529, v709, v528);
																			continue 'l74;
																		} else {
																			v510 = v528;
																			break 'b75;
																		}
																	} else {
																		v510 = v528;
																		break 'b75;
																	}
																} else {
																	v510 = v528;
																	break 'b75;
																}
															}
														}
													} else {
														v510 = v487;
														break 'b75;
													}
												}
												v511 = bic_r(v496, v439);
												v512 = any(&v511);
												if v512 {
													v717 = v486.wrapping_add(1u32);
													(v485, v486, v487) = (v511, v717, v510);
													continue 'l53;
												} else {
													v490 = v510;
													break 'b66;
												}
											} else {
												v490 = v487;
												break 'b66;
											}
										} else {
											v490 = v487;
											break 'b66;
										}
									}
									'b78: {
										v491 = bic_r(v473, v439);
										v492 = any(&v491);
										if v492 {
											if v492 {
												v744 = (words8(and_r(bsl_r(v491, splat(if ((v452.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v491) & 31] as i32);
												if ((v744 != 0)) {
													(v722, v723) = (v491, 0u32);
													'l93: loop {
														v725 = v452.wrapping_add(v723).wrapping_mul(v62);
														v727 = add_r(add_r(splat(v725 as u32), v222), v432);
														v730 = add64(splat64(v12 as u64), mul64(cat_w(v727, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
														v731 = fla((cx.fp as u64).wrapping_add(35328), 32);
														v733 = ((v723 as u64)).wrapping_mul(4u64);
														v735 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v733 as u64))) as *const u8, iota(0), 32);
														{ let i = words8(v727); stj_u32(v722, v735, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v737 = bic_r(v722, v439);
														v738 = any(&v737);
														if v738 {
															v750 = v723.wrapping_add(1u32);
															if v738 {
																'b129: {
																	v753 = (v750 < 8u32);
																	if v753 {
																		v758 = bsl_r(v737, splat(if ((v452.wrapping_add(v750) < v60)) { u32::MAX } else { 0 }), splat(if v753 { u32::MAX } else { 0 }));
																		v761 = v758;
																		break 'b129;
																	} else {
																		v761 = splat(if v753 { u32::MAX } else { 0 });
																		break 'b129;
																	}
																}
																v763 = (words8(and_r(v761, splat(1)))[first(&v737) & 31] as i32);
																if ((v763 != 0)) {
																	(v722, v723) = (v737, v750);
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
									v461 = any(&v473);
									if v461 {
										v768 = v452.wrapping_add(8u32);
										if v461 {
											if ((v768 < v60)) {
												(v451, v452, v453) = (v473, v768, v490);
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
	let mut v9: R<8>;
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
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: R<8>;
	let mut v32: u64;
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
	let mut v97: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v83: u32;
	let mut v88: u32;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: bool;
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
	let mut v146: R<16>;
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
	let mut v1121: u64;
	let mut v1122: u64;
	let mut v1124: u32;
	let mut v1126: u64;
	let mut v1127: R<8>;
	let mut v1131: R<16>;
	let mut v1133: u64;
	let mut v1137: R<16>;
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
	let mut v208: R<16>;
	let mut v210: u64;
	let mut v214: R<16>;
	let mut v216: R<16>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v223: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: bool;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: R<8>;
	let mut v234: R<8>;
	let mut v235: bool;
	let mut v795: R<8>;
	let mut v796: u32;
	let mut v797: R<8>;
	let mut v432: R<8>;
	let mut v434: R<8>;
	let mut v435: R<8>;
	let mut v437: R<8>;
	let mut v438: R<8>;
	let mut v439: R<8>;
	let mut v440: R<8>;
	let mut v441: bool;
	let mut v239: u64;
	let mut v240: u64;
	let mut v242: u32;
	let mut v245: R<16>;
	let mut v246: R<8>;
	let mut v249: R<8>;
	let mut v250: R<16>;
	let mut v798: bool;
	let mut v444: R<8>;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v251: R<8>;
	let mut v807: R<8>;
	let mut v808: u32;
	let mut v254: R<16>;
	let mut v256: bool;
	let mut v809: R<16>;
	let mut v811: u64;
	let mut v814: R<8>;
	let mut v815: bool;
	let mut v817: R<8>;
	let mut v829: R<8>;
	let mut v830: u32;
	let mut v831: R<8>;
	let mut v451: R<8>;
	let mut v452: u32;
	let mut v453: R<8>;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: bool;
	let mut v821: u32;
	let mut v832: bool;
	let mut v454: bool;
	let mut v268: u64;
	let mut v269: u64;
	let mut v271: u32;
	let mut v274: R<16>;
	let mut v275: R<8>;
	let mut v278: R<8>;
	let mut v279: R<16>;
	let mut v839: R<8>;
	let mut v840: R<8>;
	let mut v841: bool;
	let mut v834: R<8>;
	let mut v463: R<8>;
	let mut v464: u32;
	let mut v280: R<8>;
	let mut v844: R<8>;
	let mut v845: R<16>;
	let mut v835: R<8>;
	let mut v836: bool;
	let mut v465: R<16>;
	let mut v467: u64;
	let mut v470: R<8>;
	let mut v471: bool;
	let mut v473: R<8>;
	let mut v485: R<8>;
	let mut v486: u32;
	let mut v487: R<8>;
	let mut v283: R<16>;
	let mut v285: bool;
	let mut v848: R<8>;
	let mut v849: u32;
	let mut v850: R<8>;
	let mut v854: R<8>;
	let mut v477: u32;
	let mut v488: bool;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: bool;
	let mut v851: u32;
	let mut v855: R<8>;
	let mut v856: bool;
	let mut v1088: i32;
	let mut v805: bool;
	let mut v495: R<8>;
	let mut v496: R<8>;
	let mut v497: bool;
	let mut v490: R<8>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u32;
	let mut v303: R<16>;
	let mut v304: R<8>;
	let mut v307: R<8>;
	let mut v308: R<16>;
	let mut v861: bool;
	let mut v1061: u32;
	let mut v1066: R<8>;
	let mut v1067: u32;
	let mut v1112: u32;
	let mut v500: R<8>;
	let mut v501: R<16>;
	let mut v491: R<8>;
	let mut v492: bool;
	let mut v309: R<8>;
	let mut v866: u32;
	let mut v867: u32;
	let mut v868: u32;
	let mut v872: R<8>;
	let mut v1069: u32;
	let mut v1071: R<8>;
	let mut v1074: R<16>;
	let mut v1075: R<16>;
	let mut v1077: u64;
	let mut v1079: R<8>;
	let mut v1081: R<8>;
	let mut v1082: bool;
	let mut v504: R<8>;
	let mut v505: u32;
	let mut v506: R<8>;
	let mut v510: R<8>;
	let mut v312: R<16>;
	let mut v314: bool;
	let mut v876: R<8>;
	let mut v879: R<8>;
	let mut v883: R<8>;
	let mut v884: R<8>;
	let mut v873: R<8>;
	let mut v874: bool;
	let mut v1094: u32;
	let mut v507: u32;
	let mut v511: R<8>;
	let mut v512: bool;
	let mut v744: i32;
	let mut v461: bool;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: bool;
	let mut v885: bool;
	let mut v888: R<8>;
	let mut v891: R<8>;
	let mut v1053: u32;
	let mut v1097: bool;
	let mut v517: bool;
	let mut v717: u32;
	let mut v722: R<8>;
	let mut v723: u32;
	let mut v768: u32;
	let mut v326: u64;
	let mut v327: u64;
	let mut v329: u32;
	let mut v332: R<16>;
	let mut v333: R<8>;
	let mut v336: R<8>;
	let mut v337: R<16>;
	let mut v1042: R<16>;
	let mut v1044: u64;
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
	let mut v1102: R<8>;
	let mut v1105: R<8>;
	let mut v522: u32;
	let mut v523: u32;
	let mut v524: u32;
	let mut v528: R<8>;
	let mut v725: u32;
	let mut v727: R<8>;
	let mut v730: R<16>;
	let mut v731: R<16>;
	let mut v733: u64;
	let mut v735: R<8>;
	let mut v737: R<8>;
	let mut v738: bool;
	let mut v338: R<8>;
	let mut v913: R<8>;
	let mut v915: R<8>;
	let mut v1107: i32;
	let mut v532: R<8>;
	let mut v535: R<8>;
	let mut v539: R<8>;
	let mut v540: R<8>;
	let mut v529: R<8>;
	let mut v530: bool;
	let mut v750: u32;
	let mut v341: R<16>;
	let mut v343: bool;
	let mut v919: R<8>;
	let mut v920: R<8>;
	let mut v921: R<8>;
	let mut v925: R<8>;
	let mut v926: R<8>;
	let mut v927: R<8>;
	let mut v928: R<8>;
	let mut v541: bool;
	let mut v544: R<8>;
	let mut v547: R<8>;
	let mut v709: u32;
	let mut v753: bool;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<8>;
	let mut v350: R<8>;
	let mut v351: bool;
	let mut v929: bool;
	let mut v955: R<8>;
	let mut v956: R<8>;
	let mut v957: R<8>;
	let mut v961: R<8>;
	let mut v962: R<8>;
	let mut v963: R<8>;
	let mut v964: R<8>;
	let mut v698: R<16>;
	let mut v700: u64;
	let mut v701: R<16>;
	let mut v703: R<8>;
	let mut v704: R<8>;
	let mut v551: u32;
	let mut v552: u32;
	let mut v553: R<16>;
	let mut v554: R<8>;
	let mut v557: R<8>;
	let mut v558: R<8>;
	let mut v559: R<8>;
	let mut v560: R<8>;
	let mut v565: R<8>;
	let mut v758: R<8>;
	let mut v761: R<8>;
	let mut v355: u64;
	let mut v356: u64;
	let mut v358: u32;
	let mut v361: R<16>;
	let mut v362: R<8>;
	let mut v365: R<8>;
	let mut v366: R<16>;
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
	let mut v569: R<8>;
	let mut v571: R<8>;
	let mut v763: i32;
	let mut v367: R<8>;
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
	let mut v575: R<8>;
	let mut v576: R<8>;
	let mut v577: R<8>;
	let mut v581: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: R<8>;
	let mut v370: R<16>;
	let mut v372: bool;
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
	let mut v585: bool;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v613: R<8>;
	let mut v617: R<8>;
	let mut v618: R<8>;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<8>;
	let mut v379: R<8>;
	let mut v380: bool;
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
	let mut v591: R<8>;
	let mut v592: R<8>;
	let mut v593: bool;
	let mut v587: R<8>;
	let mut v621: bool;
	let mut v647: R<8>;
	let mut v649: R<8>;
	let mut v651: R<8>;
	let mut v653: R<8>;
	let mut v654: u32;
	let mut v655: R<8>;
	let mut v656: R<8>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v387: u32;
	let mut v390: R<16>;
	let mut v391: R<8>;
	let mut v394: R<8>;
	let mut v395: R<16>;
	let mut v1039: u32;
	let mut v596: R<8>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: bool;
	let mut v588: R<8>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: bool;
	let mut v623: R<8>;
	let mut v657: bool;
	let mut v396: R<8>;
	let mut v608: R<8>;
	let mut v632: R<8>;
	let mut v635: R<8>;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v641: bool;
	let mut v624: R<8>;
	let mut v663: R<8>;
	let mut v666: R<8>;
	let mut v667: R<8>;
	let mut v668: bool;
	let mut v659: R<8>;
	let mut v399: R<16>;
	let mut v401: bool;
	let mut v644: R<8>;
	let mut v671: R<16>;
	let mut v674: R<16>;
	let mut v675: R<8>;
	let mut v678: R<8>;
	let mut v679: R<8>;
	let mut v680: R<8>;
	let mut v681: R<8>;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v684: R<8>;
	let mut v687: R<8>;
	let mut v688: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v691: R<8>;
	let mut v692: bool;
	let mut v660: R<8>;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<8>;
	let mut v408: R<8>;
	let mut v409: bool;
	let mut v695: u32;
	let mut v413: u64;
	let mut v414: u64;
	let mut v416: u32;
	let mut v419: R<16>;
	let mut v420: R<8>;
	let mut v423: R<8>;
	let mut v424: R<16>;
	let mut v425: R<8>;
	let mut v428: R<16>;
	let mut v430: R<16>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 8]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v28 = R([vdupq_n_u32(0); 8]);
		v32 = 0u64;
		v56 = false;
		v58 = (((v13.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v13.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v13.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v23 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v94 = (cx.fp as u64).wrapping_add(11776);
	v95 = (cx.fp as u64).wrapping_add(42240);
	(((v95 as u64)) as *mut u64).write_unaligned(v14);
	v97 = (cx.fp as u64).wrapping_add(42248);
	(((v97 as u64)) as *mut u64).write_unaligned(v15);
	v99 = (cx.fp as u64).wrapping_add(42256);
	(((v99 as u64)) as *mut u64).write_unaligned(v16);
	v101 = (cx.fp as u64).wrapping_add(42264);
	(((v101 as u64)) as *mut u64).write_unaligned(v17);
	v103 = (cx.fp as u64).wrapping_add(42272);
	(((v103 as u64)) as *mut u64).write_unaligned(v18);
	v105 = (cx.fp as u64).wrapping_add(42280);
	(((v105 as u64)) as *mut u64).write_unaligned(v19);
	v107 = (cx.fp as u64).wrapping_add(42288);
	(((v107 as u64)) as *mut u64).write_unaligned(v20);
	v109 = (cx.fp as u64).wrapping_add(42296);
	(((v109 as u64)) as *mut u64).write_unaligned(v21);
	v111 = (cx.fp as u64).wrapping_add(42304);
	(((v111 as u64)) as *mut u64).write_unaligned(v22);
	v113 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v95 as u64) as *const u8, (v113 as u64) as *mut u8, 72);
	v115 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v113 as u64) as *const u8, (v115 as u64) as *mut u8, 72);
	v117 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v115 as u64) as *const u8, (v117 as u64) as *mut u8, 72);
	v119 = (cx.fp as u64).wrapping_add(42752);
	core::ptr::copy((v117 as u64) as *const u8, (v119 as u64) as *mut u8, 72);
	v121 = (cx.fp as u64).wrapping_add(42824);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v121 as u64)) as *mut u64).write_unaligned(v10.wrapping_add(((((v124 & ((!63u64)))) as u64))));
	v130 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v119 as u64) as *const u8, (v130 as u64) as *mut u8, 80);
	v132 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v130 as u64) as *const u8, (v132 as u64) as *mut u8, 80);
	core::ptr::copy((v132 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v139, v140, v141) = (v9, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v142 = any(&v139);
				if v142 {
					v163 = cgt_r(sub_r(v140, v141), splat(1u32 as u32));
					v164 = and_r(v139, v163);
					v165 = any(&v164);
					if v165 {
						v169 = R(core::array::from_fn(|r| vshlq_u32(add_r(v141, v140).0[r], vdupq_n_s32(-1))));
						v174 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v164, v169), 136);
						v175 = R(core::array::from_fn(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-5))));
						v179 = cle_r(add_r(v175, mul_r(splat(2u32 as u32), v169)), v93);
						v180 = and_r(v164, v179);
						v181 = bic_r(v164, v179);
						v182 = bsl_r(v180, v169, v141);
						v183 = bsl_r(v181, v169, v140);
						(v139, v140, v141) = (v164, v183, v182);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v146 = add64(splat64(v10 as u64), mul64(cat_w(v141, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
			v147 = fla((cx.fp as u64).wrapping_add(24320), 152);
			v148 = fla((cx.fp as u64).wrapping_add(44544), 152);
			v150 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, v141, 136);
			v151 = v94.wrapping_add(64u64);
			v152 = (((v151 as u64)) as *const u64).read_unaligned();
			v154 = (((v152.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v156 = ceq_r(splat(v154 as u32), v150);
			v157 = any(&v156);
			v158 = bic_r(v9, v156);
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
						(v194, v195) = (v28, v32);
						break 'b24;
					}
				}
				'b31: {
					v196 = bic_r(v9, v194);
					if ((v154 == 0u32)) {
						v199 = bsl_w(v196, splat64(0u64 as u64), splat64(v195 as u64));
						v203 = v199;
						break 'b31;
					} else {
						v201 = any(&v196);
						if v201 {
							'b43: {
								v229 = (((v151 as u64)) as *const u64).read_unaligned();
								v231 = (((v229.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v233 = ceq_r(splat(v231 as u32), v150);
								v234 = and_r(v196, v233);
								v235 = any(&v234);
								if v235 {
									v239 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
									v240 = (((v151 as u64)) as *const u64).read_unaligned();
									v242 = (((v240.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v245 = bsl_w(v234, splat64(v239.wrapping_sub(((v242 as u64))) as u64), splat64(v195 as u64));
									v246 = orr_r(v194, v234);
									(v249, v250) = (v246, v245);
									break 'b43;
								} else {
									(v249, v250) = (v194, splat64(v195 as u64));
									break 'b43;
								}
							}
							v251 = bic_r(v196, v249);
							if ((v231 == 0u32)) {
								v254 = bsl_w(v251, splat64(0u64 as u64), v250);
								v203 = v254;
								break 'b31;
							} else {
								v256 = any(&v251);
								if v256 {
									'b68: {
										v258 = (((v151 as u64)) as *const u64).read_unaligned();
										v260 = (((v258.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v262 = ceq_r(splat(v260 as u32), v150);
										v263 = and_r(v251, v262);
										v264 = any(&v263);
										if v264 {
											v268 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
											v269 = (((v151 as u64)) as *const u64).read_unaligned();
											v271 = (((v269.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
											v274 = bsl_w(v263, splat64(v268.wrapping_sub(((v271 as u64))) as u64), v250);
											v275 = orr_r(v249, v263);
											(v278, v279) = (v275, v274);
											break 'b68;
										} else {
											(v278, v279) = (v249, v250);
											break 'b68;
										}
									}
									v280 = bic_r(v251, v278);
									if ((v260 == 0u32)) {
										v283 = bsl_w(v280, splat64(0u64 as u64), v279);
										v203 = v283;
										break 'b31;
									} else {
										v285 = any(&v280);
										if v285 {
											'b111: {
												v287 = (((v151 as u64)) as *const u64).read_unaligned();
												v289 = (((v287.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
												v291 = ceq_r(splat(v289 as u32), v150);
												v292 = and_r(v280, v291);
												v293 = any(&v292);
												if v293 {
													v297 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
													v298 = (((v151 as u64)) as *const u64).read_unaligned();
													v300 = (((v298.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v303 = bsl_w(v292, splat64(v297.wrapping_sub(((v300 as u64))) as u64), v279);
													v304 = orr_r(v278, v292);
													(v307, v308) = (v304, v303);
													break 'b111;
												} else {
													(v307, v308) = (v278, v279);
													break 'b111;
												}
											}
											v309 = bic_r(v280, v307);
											if ((v289 == 0u32)) {
												v312 = bsl_w(v309, splat64(0u64 as u64), v308);
												v203 = v312;
												break 'b31;
											} else {
												v314 = any(&v309);
												if v314 {
													'b167: {
														v316 = (((v151 as u64)) as *const u64).read_unaligned();
														v318 = (((v316.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
														v320 = ceq_r(splat(v318 as u32), v150);
														v321 = and_r(v309, v320);
														v322 = any(&v321);
														if v322 {
															v326 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
															v327 = (((v151 as u64)) as *const u64).read_unaligned();
															v329 = (((v327.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
															v332 = bsl_w(v321, splat64(v326.wrapping_sub(((v329 as u64))) as u64), v308);
															v333 = orr_r(v307, v321);
															(v336, v337) = (v333, v332);
															break 'b167;
														} else {
															(v336, v337) = (v307, v308);
															break 'b167;
														}
													}
													v338 = bic_r(v309, v336);
													if ((v318 == 0u32)) {
														v341 = bsl_w(v338, splat64(0u64 as u64), v337);
														v203 = v341;
														break 'b31;
													} else {
														v343 = any(&v338);
														if v343 {
															'b218: {
																v345 = (((v151 as u64)) as *const u64).read_unaligned();
																v347 = (((v345.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																v349 = ceq_r(splat(v347 as u32), v150);
																v350 = and_r(v338, v349);
																v351 = any(&v350);
																if v351 {
																	v355 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																	v356 = (((v151 as u64)) as *const u64).read_unaligned();
																	v358 = (((v356.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																	v361 = bsl_w(v350, splat64(v355.wrapping_sub(((v358 as u64))) as u64), v337);
																	v362 = orr_r(v336, v350);
																	(v365, v366) = (v362, v361);
																	break 'b218;
																} else {
																	(v365, v366) = (v336, v337);
																	break 'b218;
																}
															}
															v367 = bic_r(v338, v365);
															if ((v347 == 0u32)) {
																v370 = bsl_w(v367, splat64(0u64 as u64), v366);
																v203 = v370;
																break 'b31;
															} else {
																v372 = any(&v367);
																if v372 {
																	'b263: {
																		v374 = (((v151 as u64)) as *const u64).read_unaligned();
																		v376 = (((v374.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v378 = ceq_r(splat(v376 as u32), v150);
																		v379 = and_r(v367, v378);
																		v380 = any(&v379);
																		if v380 {
																			v384 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																			v385 = (((v151 as u64)) as *const u64).read_unaligned();
																			v387 = (((v385.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																			v390 = bsl_w(v379, splat64(v384.wrapping_sub(((v387 as u64))) as u64), v366);
																			v391 = orr_r(v365, v379);
																			(v394, v395) = (v391, v390);
																			break 'b263;
																		} else {
																			(v394, v395) = (v365, v366);
																			break 'b263;
																		}
																	}
																	v396 = bic_r(v367, v394);
																	if ((v376 == 0u32)) {
																		v399 = bsl_w(v396, splat64(0u64 as u64), v395);
																		v203 = v399;
																		break 'b31;
																	} else {
																		v401 = any(&v396);
																		if v401 {
																			'b284: {
																				v403 = (((v151 as u64)) as *const u64).read_unaligned();
																				v405 = (((v403.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																				v407 = ceq_r(splat(v405 as u32), v150);
																				v408 = and_r(v396, v407);
																				v409 = any(&v408);
																				if v409 {
																					v413 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																					v414 = (((v151 as u64)) as *const u64).read_unaligned();
																					v416 = (((v414.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																					v419 = bsl_w(v408, splat64(v413.wrapping_sub(((v416 as u64))) as u64), v395);
																					v420 = orr_r(v394, v408);
																					(v423, v424) = (v420, v419);
																					break 'b284;
																				} else {
																					(v423, v424) = (v394, v395);
																					break 'b284;
																				}
																			}
																			v425 = bic_r(v396, v423);
																			if ((v405 == 0u32)) {
																				v428 = bsl_w(v425, splat64(0u64 as u64), v424);
																				v203 = v428;
																				break 'b31;
																			} else {
																				v430 = bsl_w(v425, splat64(0u64 as u64), v424);
																				v203 = v430;
																				break 'b31;
																			}
																		} else {
																			v203 = v395;
																			break 'b31;
																		}
																	}
																} else {
																	v203 = v366;
																	break 'b31;
																}
															}
														} else {
															v203 = v337;
															break 'b31;
														}
													}
												} else {
													v203 = v308;
													break 'b31;
												}
											}
										} else {
											v203 = v279;
											break 'b31;
										}
									}
								} else {
									v203 = v250;
									break 'b31;
								}
							}
						} else {
							v203 = splat64(v195 as u64);
							break 'b31;
						}
					}
				}
				v204 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v141, 136);
				{ let i = words8(iota(0)); stjf_u64(add64(v203, cat_w(v204, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v208 = fla((cx.fp as u64).wrapping_add(44552), 152);
				v210 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v210 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
				v214 = fla((cx.fp as u64).wrapping_add(49664), 152);
				cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v9, 152);
				v216 = fla((cx.fp as u64).wrapping_add(29184), 152);
				cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v9, 152);
				cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v9, 152);
				v220 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v141, 136);
				v221 = R(core::array::from_fn(|r| vshlq_u32(v220.0[r], vdupq_n_s32(-5))));
				v223 = add_r(v221, mul_r(splat(2u32 as u32), v141));
				v225 = clt_r(v93, v223);
				v226 = bic_r(v9, v225);
				v227 = any(&v226);
				if v227 {
					v432 = sub_r(v93, v223);
					v434 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v226, v141), 136);
					v435 = mul_r(v432, splat(32u32 as u32));
					v437 = cge_r(v435, v434);
					v438 = and_r(v226, v437);
					v439 = orr_r(v225, v438);
					v440 = bic_r(v226, v439);
					v441 = any(&v440);
					if v441 {
						v444 = sub_r(v434, v435);
						v446 = clt_r(splat(32u32 as u32), v444);
						v447 = bic_r(v440, v446);
						v448 = bsl_r(v447, v444, splat(32u32 as u32));
						if v441 {
							if ((0u32 < v60)) {
								(v451, v452, v453) = (v440, 0u32, splat(if v56 { u32::MAX } else { 0 }));
								'l59: loop {
									'b75: {
										v454 = any(&v451);
										if v454 {
											(v463, v464) = (v451, 0u32);
											'l74: loop {
												v465 = fla((cx.fp as u64).wrapping_add(35328), 32);
												v467 = ((v464 as u64)).wrapping_mul(4u64);
												{ let i = words8(iota(0)); stj_u32(v463, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v467 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												v470 = bic_r(v463, v439);
												v471 = any(&v470);
												if v471 {
													v477 = v464.wrapping_add(1u32);
													if v471 {
														if ((v477 < 8u32)) {
															(v463, v464) = (v470, v477);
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
									v473 = bic_r(v451, v439);
									(v485, v486, v487) = (v473, 0u32, v453);
									'l84: loop {
										'b110: {
											v488 = any(&v485);
											if v488 {
												v495 = clt_r(splat(v486 as u32), v448);
												v496 = and_r(v485, v495);
												v497 = any(&v496);
												if v497 {
													'b131: {
														v500 = add_r(v435, splat(v486 as u32));
														v501 = b25_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v496, v147, v500);
														if v497 {
															(v504, v505, v506) = (v496, 0u32, v487);
															'l130: loop {
																v507 = v452.wrapping_add(v505);
																if ((v507 >= v60)) {
																	v510 = v506;
																	break 'b131;
																} else {
																	'b175: {
																		v517 = any(&v504);
																		if v517 {
																			'b186: {
																				v522 = (((v11.wrapping_add((((v507 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v523 = (v522 & 255u32);
																				v524 = v522.wrapping_shr(8u32 as u32);
																				if ((v523 == 1u32)) {
																					v532 = lda_u16(v501, v504);
																					v535 = bsl_r(v504, ceq_r(v532, splat(v524 as u32)), v506);
																					(v539, v540) = (v504, v535);
																					break 'b186;
																				} else {
																					if ((v523 == 2u32)) {
																						v544 = lda_u16(add64(v501, splat64(2u64 as u64)), v504);
																						v547 = bsl_r(v504, ceq_r(v544, splat(v524 as u32)), v506);
																						(v539, v540) = (v504, v547);
																						break 'b186;
																					} else {
																						if ((v523 == 3u32)) {
																							v551 = (v524 & 255u32);
																							v552 = v524.wrapping_shr(8u32 as u32);
																							v553 = add64(v501, splat64(4u64 as u64));
																							v554 = lda_u8(v553, v504);
																							v557 = ceq_r(and_r(v554, splat(v551 as u32)), splat(v551 as u32));
																							v558 = v557;
																							v559 = and_r(v504, v558);
																							v560 = lda_u8(v553, v559);
																							v565 = bsl_r(v504, and_r(v557, ceq_r(and_r(v560, splat(v552 as u32)), splat(0u32 as u32))), v506);
																							(v539, v540) = (v504, v565);
																							break 'b186;
																						} else {
																							if ((v523 == 18u32)) {
																								v569 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																								v571 = bsl_r(v504, cne_r(v569, splat(4294967295u32 as u32)), v506);
																								(v539, v540) = (v504, v571);
																								break 'b186;
																							} else {
																								if ((v523 == 22u32)) {
																									v575 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																									v576 = b26_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																									v577 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500, v576);
																									(v581, v582, v583, v584) = (v504, v577, v575, v28);
																									'l238: loop {
																										'b259: {
																											v585 = any(&v581);
																											if v585 {
																												v591 = cne_r(v582, splat(4294967295u32 as u32));
																												v592 = and_r(v581, v591);
																												v593 = any(&v592);
																												if v593 {
																													v596 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v592, v147, v582);
																													v599 = cne_r(and_r(v596, splat(1u32 as u32)), splat(0u32 as u32));
																													v600 = and_r(v592, v599);
																													v601 = bsl_r(v600, splat(if true { u32::MAX } else { 0 }), v583);
																													v602 = orr_r(v584, v600);
																													v603 = bic_r(v592, v602);
																													v604 = bic_r(v603, v439);
																													v605 = any(&v604);
																													if v605 {
																														v608 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v604, v147, v582, v576);
																														(v581, v582, v583, v584) = (v604, v608, v601, v602);
																														continue 'l238;
																													} else {
																														v587 = v601;
																														break 'b259;
																													}
																												} else {
																													v587 = v583;
																													break 'b259;
																												}
																											} else {
																												v587 = v583;
																												break 'b259;
																											}
																										}
																										v588 = bic_r(v504, v439);
																										(v539, v540) = (v588, v587);
																										break 'b186;
																									}
																								} else {
																									if ((v523 == 21u32)) {
																										v611 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																										v612 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																										v613 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																										(v617, v618, v619, v620) = (v504, v613, v611, v28);
																										'l250: loop {
																											'b268: {
																												v621 = any(&v617);
																												if v621 {
																													v627 = cne_r(v618, splat(4294967295u32 as u32));
																													v628 = and_r(v617, v627);
																													v629 = any(&v628);
																													if v629 {
																														v632 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v628, v147, v618);
																														v635 = cne_r(and_r(v632, splat(1u32 as u32)), splat(0u32 as u32));
																														v636 = and_r(v628, v635);
																														v637 = bsl_r(v636, splat(if true { u32::MAX } else { 0 }), v619);
																														v638 = orr_r(v620, v636);
																														v639 = bic_r(v628, v638);
																														v640 = bic_r(v639, v439);
																														v641 = any(&v640);
																														if v641 {
																															v644 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v640, v147, v618, v612);
																															(v617, v618, v619, v620) = (v640, v644, v637, v638);
																															continue 'l250;
																														} else {
																															v623 = v637;
																															break 'b268;
																														}
																													} else {
																														v623 = v619;
																														break 'b268;
																													}
																												} else {
																													v623 = v619;
																													break 'b268;
																												}
																											}
																											v624 = bic_r(v504, v439);
																											(v539, v540) = (v624, v623);
																											break 'b186;
																										}
																									} else {
																										if ((v523 == 19u32)) {
																											v647 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v504, v147, v500);
																											v649 = bsl_r(v504, cgt_r(v647, splat(1u32 as u32)), v506);
																											(v539, v540) = (v504, v649);
																											break 'b186;
																										} else {
																											v651 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), v506);
																											(v653, v654, v655, v656) = (v504, 0u32, v651, v28);
																											'l262: loop {
																												'b277: {
																													v657 = any(&v653);
																													if v657 {
																														v663 = lda_u8(add64(v501, splat64(5u64 as u64)), v653);
																														v666 = clt_r(splat(v654 as u32), v663);
																														v667 = and_r(v653, v666);
																														v668 = any(&v667);
																														if v668 {
																															v671 = add64(v501, splat64(8u64 as u64));
																															v674 = add64(v671, splat64((((v654 as u64)).wrapping_mul(2u64)) as u64));
																															v675 = lda_u16(v674, v667);
																															v678 = ceq_r(v675, splat(v524 as u32));
																															v679 = and_r(v667, v678);
																															v680 = bsl_r(v679, splat(if true { u32::MAX } else { 0 }), v655);
																															v681 = orr_r(v656, v679);
																															v682 = bic_r(v667, v681);
																															v683 = bic_r(v682, v439);
																															v684 = lda_u16(v674, v683);
																															v687 = cgt_r(v684, splat(v524 as u32));
																															v688 = and_r(v683, v687);
																															v689 = orr_r(v681, v688);
																															v690 = bic_r(v667, v689);
																															v691 = bic_r(v690, v439);
																															v692 = any(&v691);
																															if v692 {
																																v695 = v654.wrapping_add(1u32);
																																(v653, v654, v655, v656) = (v691, v695, v680, v689);
																																continue 'l262;
																															} else {
																																v659 = v680;
																																break 'b277;
																															}
																														} else {
																															v659 = v655;
																															break 'b277;
																														}
																													} else {
																														v659 = v655;
																														break 'b277;
																													}
																												}
																												v660 = bic_r(v504, v439);
																												(v539, v540) = (v660, v659);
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
																			v541 = any(&v539);
																			if v541 {
																				v698 = fla((cx.fp as u64).wrapping_add(35328), 32);
																				v700 = ((v505 as u64)).wrapping_mul(4u64);
																				v701 = add64(v698, splat64(v700 as u64));
																				v703 = R(core::array::from_fn(|r| vshlq_u32(and_r(v540, splat(1)).0[r], vdupq_n_s32((((v486 as u32) % 32) as i32)))));
																				v704 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v700 as u64))) as *const u8, iota(0), 32);
																				{ let i = words8(iota(0)); stj_u32(v539, orr_r(v704, v703), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v700 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
																				v528 = v540;
																				break 'b175;
																			} else {
																				v528 = v540;
																				break 'b175;
																			}
																		} else {
																			v528 = v506;
																			break 'b175;
																		}
																	}
																	v529 = bic_r(v504, v439);
																	v530 = any(&v529);
																	if v530 {
																		v709 = v505.wrapping_add(1u32);
																		if v530 {
																			if ((v709 < 8u32)) {
																				(v504, v505, v506) = (v529, v709, v528);
																				continue 'l130;
																			} else {
																				v510 = v528;
																				break 'b131;
																			}
																		} else {
																			v510 = v528;
																			break 'b131;
																		}
																	} else {
																		v510 = v528;
																		break 'b131;
																	}
																}
															}
														} else {
															v510 = v487;
															break 'b131;
														}
													}
													v511 = bic_r(v496, v439);
													v512 = any(&v511);
													if v512 {
														v717 = v486.wrapping_add(1u32);
														(v485, v486, v487) = (v511, v717, v510);
														continue 'l84;
													} else {
														v490 = v510;
														break 'b110;
													}
												} else {
													v490 = v487;
													break 'b110;
												}
											} else {
												v490 = v487;
												break 'b110;
											}
										}
										'b134: {
											v491 = bic_r(v473, v439);
											v492 = any(&v491);
											if v492 {
												if v492 {
													v744 = (words8(and_r(bsl_r(v491, splat(if ((v452.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v491) & 31] as i32);
													if ((v744 != 0)) {
														(v722, v723) = (v491, 0u32);
														'l164: loop {
															v725 = v452.wrapping_add(v723).wrapping_mul(v62);
															v727 = add_r(add_r(splat(v725 as u32), v223), v432);
															v730 = add64(splat64(v12 as u64), mul64(cat_w(v727, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v731 = fla((cx.fp as u64).wrapping_add(35328), 32);
															v733 = ((v723 as u64)).wrapping_mul(4u64);
															v735 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v733 as u64))) as *const u8, iota(0), 32);
															{ let i = words8(v727); stj_u32(v722, v735, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v737 = bic_r(v722, v439);
															v738 = any(&v737);
															if v738 {
																v750 = v723.wrapping_add(1u32);
																if v738 {
																	'b217: {
																		v753 = (v750 < 8u32);
																		if v753 {
																			v758 = bsl_r(v737, splat(if ((v452.wrapping_add(v750) < v60)) { u32::MAX } else { 0 }), splat(if v753 { u32::MAX } else { 0 }));
																			v761 = v758;
																			break 'b217;
																		} else {
																			v761 = splat(if v753 { u32::MAX } else { 0 });
																			break 'b217;
																		}
																	}
																	v763 = (words8(and_r(v761, splat(1)))[first(&v737) & 31] as i32);
																	if ((v763 != 0)) {
																		(v722, v723) = (v737, v750);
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
										v461 = any(&v473);
										if v461 {
											v768 = v452.wrapping_add(8u32);
											if v461 {
												if ((v768 < v60)) {
													(v451, v452, v453) = (v473, v768, v490);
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
				v1121 = (((v94 as u64)) as *const u64).read_unaligned();
				v1122 = (((v151 as u64)) as *const u64).read_unaligned();
				v1124 = (((v1122.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1126 = v1121.wrapping_sub(((v1124 as u64)));
				v1127 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v141, 136);
				{ let i = words8(iota(0)); stjf_u64(add64(splat64(v1126 as u64), cat_w(v1127, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1131 = fla((cx.fp as u64).wrapping_add(44552), 152);
				v1133 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v1133 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
				v1137 = fla((cx.fp as u64).wrapping_add(49664), 152);
				cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v9, 152);
				v1139 = fla((cx.fp as u64).wrapping_add(29184), 152);
				cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v9, 152);
				cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v9, 152);
				v1143 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v141, 136);
				v1144 = R(core::array::from_fn(|r| vshlq_u32(v1143.0[r], vdupq_n_s32(-5))));
				v1146 = add_r(v1144, mul_r(splat(2u32 as u32), v141));
				v1148 = clt_r(v93, v1146);
				v1149 = bic_r(v9, v1148);
				v1150 = any(&v1149);
				if v1150 {
					v776 = sub_r(v93, v1146);
					v778 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1149, v141), 136);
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
												v809 = fla((cx.fp as u64).wrapping_add(35328), 32);
												v811 = ((v808 as u64)).wrapping_mul(4u64);
												{ let i = words8(iota(0)); stj_u32(v807, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v811 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
														v845 = b25_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v840, v147, v844);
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
																				v866 = (((v11.wrapping_add((((v851 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
																								v913 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v848, v147, v844);
																								v915 = bsl_r(v848, cne_r(v913, splat(4294967295u32 as u32)), v850);
																								(v883, v884) = (v848, v915);
																								break 'b137;
																							} else {
																								if ((v867 == 22u32)) {
																									v919 = bsl_r(v848, splat(if false { u32::MAX } else { 0 }), v850);
																									v920 = b26_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v848, v147, v844);
																									v921 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v848, v147, v844, v920);
																									(v925, v926, v927, v928) = (v848, v921, v919, v28);
																									'l195: loop {
																										'b221: {
																											v929 = any(&v925);
																											if v929 {
																												v935 = cne_r(v926, splat(4294967295u32 as u32));
																												v936 = and_r(v925, v935);
																												v937 = any(&v936);
																												if v937 {
																													v940 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v936, v147, v926);
																													v943 = cne_r(and_r(v940, splat(1u32 as u32)), splat(0u32 as u32));
																													v944 = and_r(v936, v943);
																													v945 = bsl_r(v944, splat(if true { u32::MAX } else { 0 }), v927);
																													v946 = orr_r(v928, v944);
																													v947 = bic_r(v936, v946);
																													v948 = bic_r(v947, v783);
																													v949 = any(&v948);
																													if v949 {
																														v952 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v948, v147, v926, v920);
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
																										v956 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v848, v147, v844);
																										v957 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v848, v147, v844);
																										(v961, v962, v963, v964) = (v848, v957, v955, v28);
																										'l210: loop {
																											'b235: {
																												v965 = any(&v961);
																												if v965 {
																													v971 = cne_r(v962, splat(4294967295u32 as u32));
																													v972 = and_r(v961, v971);
																													v973 = any(&v972);
																													if v973 {
																														v976 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v972, v147, v962);
																														v979 = cne_r(and_r(v976, splat(1u32 as u32)), splat(0u32 as u32));
																														v980 = and_r(v972, v979);
																														v981 = bsl_r(v980, splat(if true { u32::MAX } else { 0 }), v963);
																														v982 = orr_r(v964, v980);
																														v983 = bic_r(v972, v982);
																														v984 = bic_r(v983, v783);
																														v985 = any(&v984);
																														if v985 {
																															v988 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v984, v147, v962, v956);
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
																											v991 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v848, v147, v844);
																											v993 = bsl_r(v848, cgt_r(v991, splat(1u32 as u32)), v850);
																											(v883, v884) = (v848, v993);
																											break 'b137;
																										} else {
																											v995 = bsl_r(v848, splat(if false { u32::MAX } else { 0 }), v850);
																											(v997, v998, v999, v1000) = (v848, 0u32, v995, v28);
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
																				v1042 = fla((cx.fp as u64).wrapping_add(35328), 32);
																				v1044 = ((v849 as u64)).wrapping_mul(4u64);
																				v1045 = add64(v1042, splat64(v1044 as u64));
																				v1047 = R(core::array::from_fn(|r| vshlq_u32(and_r(v884, splat(1)).0[r], vdupq_n_s32((((v830 as u32) % 32) as i32)))));
																				v1048 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v1044 as u64))) as *const u8, iota(0), 32);
																				{ let i = words8(iota(0)); stj_u32(v883, orr_r(v1048, v1047), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v1044 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
													v1088 = (words8(and_r(bsl_r(v835, splat(if ((v796.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v835) & 31] as i32);
													if ((v1088 != 0)) {
														(v1066, v1067) = (v835, 0u32);
														'l114: loop {
															v1069 = v796.wrapping_add(v1067).wrapping_mul(v62);
															v1071 = add_r(add_r(splat(v1069 as u32), v1146), v776);
															v1074 = add64(splat64(v12 as u64), mul64(cat_w(v1071, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v1075 = fla((cx.fp as u64).wrapping_add(35328), 32);
															v1077 = ((v1067 as u64)).wrapping_mul(4u64);
															v1079 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v1077 as u64))) as *const u8, iota(0), 32);
															{ let i = words8(v1071); stj_u32(v1066, v1079, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v1081 = bic_r(v1066, v783);
															v1082 = any(&v1081);
															if v1082 {
																v1094 = v1067.wrapping_add(1u32);
																if v1082 {
																	'b172: {
																		v1097 = (v1094 < 8u32);
																		if v1097 {
																			v1102 = bsl_r(v1081, splat(if ((v796.wrapping_add(v1094) < v60)) { u32::MAX } else { 0 }), splat(if v1097 { u32::MAX } else { 0 }));
																			v1105 = v1102;
																			break 'b172;
																		} else {
																			v1105 = splat(if v1097 { u32::MAX } else { 0 });
																			break 'b172;
																		}
																	}
																	v1107 = (words8(and_r(v1105, splat(1)))[first(&v1081) & 31] as i32);
																	if ((v1107 != 0)) {
																		(v1066, v1067) = (v1081, v1094);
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
											v1112 = v796.wrapping_add(8u32);
											if v805 {
												if ((v1112 < v60)) {
													(v795, v796, v797) = (v817, v1112, v834);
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
		for lane in 0..32 { core::ptr::copy(argv.wrapping_add(0).read_unaligned(), fp.add(0 + lane * 8), 8); } 
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_label_leaves_f(cx);
		} else {
			b0_label_leaves_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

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
	let mut v120: u64;
	let mut v123: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v83: u32;
	let mut v88: u32;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: bool;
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
	let mut v145: R<16>;
	let mut v146: R<16>;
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
	let mut v206: R<16>;
	let mut v208: u64;
	let mut v212: R<16>;
	let mut v214: R<16>;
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
	let mut v743: i32;
	let mut v460: bool;
	let mut v315: u64;
	let mut v317: u32;
	let mut v319: R<8>;
	let mut v320: R<8>;
	let mut v321: bool;
	let mut v516: bool;
	let mut v716: u32;
	let mut v721: R<8>;
	let mut v722: u32;
	let mut v767: u32;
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
	let mut v724: u32;
	let mut v726: R<8>;
	let mut v729: R<16>;
	let mut v730: R<16>;
	let mut v732: u64;
	let mut v734: R<8>;
	let mut v736: R<8>;
	let mut v737: bool;
	let mut v337: R<8>;
	let mut v531: R<8>;
	let mut v534: R<8>;
	let mut v538: R<8>;
	let mut v539: R<8>;
	let mut v528: R<8>;
	let mut v529: bool;
	let mut v749: u32;
	let mut v340: R<16>;
	let mut v342: bool;
	let mut v540: bool;
	let mut v543: R<8>;
	let mut v546: R<8>;
	let mut v708: u32;
	let mut v752: bool;
	let mut v344: u64;
	let mut v346: u32;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v350: bool;
	let mut v697: R<16>;
	let mut v699: u64;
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
	let mut v757: R<8>;
	let mut v760: R<8>;
	let mut v354: u64;
	let mut v355: u64;
	let mut v357: u32;
	let mut v360: R<16>;
	let mut v361: R<8>;
	let mut v364: R<8>;
	let mut v365: R<16>;
	let mut v568: R<8>;
	let mut v570: R<8>;
	let mut v762: i32;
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
	v94 = (cx.fp as u64).wrapping_add(11776);
	v95 = (cx.fp as u64).wrapping_add(44544);
	(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v13);
	(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v14);
	(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v15);
	(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v95.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v95.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v95.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v95.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v21);
	v114 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (cx.fp as u64).wrapping_add(42752);
	core::ptr::copy((v116 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v120 = (cx.fp as u64).wrapping_add(42824);
	v123 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v120 as u64)) as *mut u64).write_unaligned(v9.wrapping_add(((((v123 & ((!63u64)))) as u64))));
	v129 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v118 as u64) as *const u8, (v129 as u64) as *mut u8, 80);
	v131 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v129 as u64) as *const u8, (v131 as u64) as *mut u8, 80);
	core::ptr::copy((v131 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v138, v139, v140) = (v8, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v141 = any(&v138);
				if v141 {
					v161 = cgt_r(sub_r(v139, v140), splat(1u32 as u32));
					v162 = and_r(v138, v161);
					v163 = any(&v162);
					if v163 {
						v167 = R(core::array::from_fn(|r| vshlq_u32(add_r(v140, v139).0[r], vdupq_n_s32(-1))));
						v172 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v162, v167), 136);
						v173 = R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-5))));
						v177 = cle_r(add_r(v173, mul_r(splat(2u32 as u32), v167)), v93);
						v178 = and_r(v162, v177);
						v179 = bic_r(v162, v177);
						v180 = bsl_r(v178, v167, v140);
						v181 = bsl_r(v179, v167, v139);
						(v138, v139, v140) = (v162, v181, v180);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v145 = add64(splat64(v9 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
				v146 = fla((cx.fp as u64).wrapping_add(24320), 152);
				v147 = fla((cx.fp as u64).wrapping_add(44544), 152);
				v149 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v8, v140), 136);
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
					(v192, v193) = (v27, v28);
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
			v202 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v8, v140), 136);
			{ let i = words8(iota(0)); stj_u64(v8, add64(v201, cat_w(v202, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v206 = fla((cx.fp as u64).wrapping_add(44552), 152);
			v208 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			{ let i = words8(iota(0)); stj_u64(v8, splat64(v208 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v140, 136), &v8, 136);
			v212 = fla((cx.fp as u64).wrapping_add(49664), 152);
			cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v8, 152);
			v214 = fla((cx.fp as u64).wrapping_add(29184), 152);
			cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v8, 152);
			cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v8, 152);
			v218 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v140), 136);
			v219 = R(core::array::from_fn(|r| vshlq_u32(v218.0[r], vdupq_n_s32(-5))));
			v221 = add_r(v219, mul_r(splat(2u32 as u32), v140));
			v223 = clt_r(v93, v221);
			v224 = and_r(v8, v223);
			v225 = bic_r(v8, v224);
			v226 = any(&v225);
			if v226 {
				v431 = sub_r(v93, v221);
				v433 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v225, v140), 136);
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
											v464 = fla((cx.fp as u64).wrapping_add(35328), 32);
											v466 = ((v463 as u64)).wrapping_mul(4u64);
											{ let i = words8(iota(0)); stj_u32(v462, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v466 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
													v500 = b25_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v495, v146, v499);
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
																							v568 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																							v570 = bsl_r(v503, cne_r(v568, splat(4294967295u32 as u32)), v505);
																							(v538, v539) = (v503, v570);
																							break 'b106;
																						} else {
																							if ((v522 == 22u32)) {
																								v574 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																								v575 = b26_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																								v576 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499, v575);
																								(v580, v581, v582, v583) = (v503, v576, v574, v27);
																								'l137: loop {
																									'b151: {
																										v584 = any(&v580);
																										if v584 {
																											v590 = cne_r(v581, splat(4294967295u32 as u32));
																											v591 = and_r(v580, v590);
																											v592 = any(&v591);
																											if v592 {
																												v595 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v591, v146, v581);
																												v598 = cne_r(and_r(v595, splat(1u32 as u32)), splat(0u32 as u32));
																												v599 = and_r(v591, v598);
																												v600 = bsl_r(v599, splat(if true { u32::MAX } else { 0 }), v582);
																												v601 = orr_r(v583, v599);
																												v602 = bic_r(v591, v601);
																												v603 = bic_r(v602, v438);
																												v604 = any(&v603);
																												if v604 {
																													v607 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v603, v146, v581, v575);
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
																									v611 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																									v612 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																									(v616, v617, v618, v619) = (v503, v612, v610, v27);
																									'l144: loop {
																										'b160: {
																											v620 = any(&v616);
																											if v620 {
																												v626 = cne_r(v617, splat(4294967295u32 as u32));
																												v627 = and_r(v616, v626);
																												v628 = any(&v627);
																												if v628 {
																													v631 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v627, v146, v617);
																													v634 = cne_r(and_r(v631, splat(1u32 as u32)), splat(0u32 as u32));
																													v635 = and_r(v627, v634);
																													v636 = bsl_r(v635, splat(if true { u32::MAX } else { 0 }), v618);
																													v637 = orr_r(v619, v635);
																													v638 = bic_r(v627, v637);
																													v639 = bic_r(v638, v438);
																													v640 = any(&v639);
																													if v640 {
																														v643 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v639, v146, v617, v611);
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
																										v646 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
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
																			v697 = fla((cx.fp as u64).wrapping_add(35328), 32);
																			v699 = ((v504 as u64)).wrapping_mul(4u64);
																			v700 = add64(v697, splat64(v699 as u64));
																			v702 = R(core::array::from_fn(|r| vshlq_u32(and_r(v539, splat(1)).0[r], vdupq_n_s32((((v485 as u32) % 32) as i32)))));
																			v703 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v699 as u64))) as *const u8, iota(0), 32);
																			{ let i = words8(iota(0)); stj_u32(v538, orr_r(v703, v702), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v699 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
												v743 = (words8(and_r(bsl_r(v490, splat(if ((v451.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v490) & 31] as i32);
												if ((v743 != 0)) {
													(v721, v722) = (v490, 0u32);
													'l93: loop {
														v724 = v451.wrapping_add(v722).wrapping_mul(v62);
														v726 = add_r(add_r(splat(v724 as u32), v221), v431);
														v729 = add64(splat64(v11 as u64), mul64(cat_w(v726, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
														v730 = fla((cx.fp as u64).wrapping_add(35328), 32);
														v732 = ((v722 as u64)).wrapping_mul(4u64);
														v734 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v732 as u64))) as *const u8, iota(0), 32);
														{ let i = words8(v726); stj_u32(v721, v734, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v736 = bic_r(v721, v438);
														v737 = any(&v736);
														if v737 {
															v749 = v722.wrapping_add(1u32);
															if v737 {
																'b129: {
																	v752 = (v749 < 8u32);
																	if v752 {
																		v757 = bsl_r(v736, splat(if ((v451.wrapping_add(v749) < v60)) { u32::MAX } else { 0 }), splat(if v752 { u32::MAX } else { 0 }));
																		v760 = v757;
																		break 'b129;
																	} else {
																		v760 = splat(if v752 { u32::MAX } else { 0 });
																		break 'b129;
																	}
																}
																v762 = (words8(and_r(v760, splat(1)))[first(&v736) & 31] as i32);
																if ((v762 != 0)) {
																	(v721, v722) = (v736, v749);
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
										v767 = v451.wrapping_add(8u32);
										if v460 {
											if ((v767 < v60)) {
												(v450, v451, v452) = (v472, v767, v489);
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
	let mut v120: u64;
	let mut v123: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v83: u32;
	let mut v88: u32;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: bool;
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
	let mut v145: R<16>;
	let mut v146: R<16>;
	let mut v147: R<16>;
	let mut v149: R<8>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: u32;
	let mut v155: R<8>;
	let mut v156: bool;
	let mut v157: R<8>;
	let mut v158: bool;
	let mut v1120: u64;
	let mut v1121: u64;
	let mut v1123: u32;
	let mut v1125: u64;
	let mut v1126: R<8>;
	let mut v1130: R<16>;
	let mut v1132: u64;
	let mut v1136: R<16>;
	let mut v1138: R<16>;
	let mut v1142: R<8>;
	let mut v1143: R<8>;
	let mut v1145: R<8>;
	let mut v1147: R<8>;
	let mut v1148: R<8>;
	let mut v1149: bool;
	let mut v185: u64;
	let mut v186: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v193: R<8>;
	let mut v194: u64;
	let mut v775: R<8>;
	let mut v777: R<8>;
	let mut v778: R<8>;
	let mut v780: R<8>;
	let mut v781: R<8>;
	let mut v782: R<8>;
	let mut v783: R<8>;
	let mut v784: bool;
	let mut v195: R<8>;
	let mut v787: R<8>;
	let mut v789: R<8>;
	let mut v790: R<8>;
	let mut v791: R<8>;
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
	let mut v226: bool;
	let mut v228: u64;
	let mut v230: u32;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v234: bool;
	let mut v794: R<8>;
	let mut v795: u32;
	let mut v796: R<8>;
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
	let mut v797: bool;
	let mut v443: R<8>;
	let mut v445: R<8>;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v250: R<8>;
	let mut v806: R<8>;
	let mut v807: u32;
	let mut v253: R<16>;
	let mut v255: bool;
	let mut v808: R<16>;
	let mut v810: u64;
	let mut v813: R<8>;
	let mut v814: bool;
	let mut v816: R<8>;
	let mut v828: R<8>;
	let mut v829: u32;
	let mut v830: R<8>;
	let mut v450: R<8>;
	let mut v451: u32;
	let mut v452: R<8>;
	let mut v257: u64;
	let mut v259: u32;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: bool;
	let mut v820: u32;
	let mut v831: bool;
	let mut v453: bool;
	let mut v267: u64;
	let mut v268: u64;
	let mut v270: u32;
	let mut v273: R<16>;
	let mut v274: R<8>;
	let mut v277: R<8>;
	let mut v278: R<16>;
	let mut v838: R<8>;
	let mut v839: R<8>;
	let mut v840: bool;
	let mut v833: R<8>;
	let mut v462: R<8>;
	let mut v463: u32;
	let mut v279: R<8>;
	let mut v843: R<8>;
	let mut v844: R<16>;
	let mut v834: R<8>;
	let mut v835: bool;
	let mut v464: R<16>;
	let mut v466: u64;
	let mut v469: R<8>;
	let mut v470: bool;
	let mut v472: R<8>;
	let mut v484: R<8>;
	let mut v485: u32;
	let mut v486: R<8>;
	let mut v282: R<16>;
	let mut v284: bool;
	let mut v847: R<8>;
	let mut v848: u32;
	let mut v849: R<8>;
	let mut v853: R<8>;
	let mut v476: u32;
	let mut v487: bool;
	let mut v286: u64;
	let mut v288: u32;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: bool;
	let mut v850: u32;
	let mut v854: R<8>;
	let mut v855: bool;
	let mut v1087: i32;
	let mut v804: bool;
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
	let mut v860: bool;
	let mut v1060: u32;
	let mut v1065: R<8>;
	let mut v1066: u32;
	let mut v1111: u32;
	let mut v499: R<8>;
	let mut v500: R<16>;
	let mut v490: R<8>;
	let mut v491: bool;
	let mut v308: R<8>;
	let mut v865: u32;
	let mut v866: u32;
	let mut v867: u32;
	let mut v871: R<8>;
	let mut v1068: u32;
	let mut v1070: R<8>;
	let mut v1073: R<16>;
	let mut v1074: R<16>;
	let mut v1076: u64;
	let mut v1078: R<8>;
	let mut v1080: R<8>;
	let mut v1081: bool;
	let mut v503: R<8>;
	let mut v504: u32;
	let mut v505: R<8>;
	let mut v509: R<8>;
	let mut v311: R<16>;
	let mut v313: bool;
	let mut v875: R<8>;
	let mut v878: R<8>;
	let mut v882: R<8>;
	let mut v883: R<8>;
	let mut v872: R<8>;
	let mut v873: bool;
	let mut v1093: u32;
	let mut v506: u32;
	let mut v510: R<8>;
	let mut v511: bool;
	let mut v743: i32;
	let mut v460: bool;
	let mut v315: u64;
	let mut v317: u32;
	let mut v319: R<8>;
	let mut v320: R<8>;
	let mut v321: bool;
	let mut v884: bool;
	let mut v887: R<8>;
	let mut v890: R<8>;
	let mut v1052: u32;
	let mut v1096: bool;
	let mut v516: bool;
	let mut v716: u32;
	let mut v721: R<8>;
	let mut v722: u32;
	let mut v767: u32;
	let mut v325: u64;
	let mut v326: u64;
	let mut v328: u32;
	let mut v331: R<16>;
	let mut v332: R<8>;
	let mut v335: R<8>;
	let mut v336: R<16>;
	let mut v1041: R<16>;
	let mut v1043: u64;
	let mut v1044: R<16>;
	let mut v1046: R<8>;
	let mut v1047: R<8>;
	let mut v894: u32;
	let mut v895: u32;
	let mut v896: R<16>;
	let mut v897: R<8>;
	let mut v900: R<8>;
	let mut v901: R<8>;
	let mut v902: R<8>;
	let mut v903: R<8>;
	let mut v908: R<8>;
	let mut v1101: R<8>;
	let mut v1104: R<8>;
	let mut v521: u32;
	let mut v522: u32;
	let mut v523: u32;
	let mut v527: R<8>;
	let mut v724: u32;
	let mut v726: R<8>;
	let mut v729: R<16>;
	let mut v730: R<16>;
	let mut v732: u64;
	let mut v734: R<8>;
	let mut v736: R<8>;
	let mut v737: bool;
	let mut v337: R<8>;
	let mut v912: R<8>;
	let mut v914: R<8>;
	let mut v1106: i32;
	let mut v531: R<8>;
	let mut v534: R<8>;
	let mut v538: R<8>;
	let mut v539: R<8>;
	let mut v528: R<8>;
	let mut v529: bool;
	let mut v749: u32;
	let mut v340: R<16>;
	let mut v342: bool;
	let mut v918: R<8>;
	let mut v919: R<8>;
	let mut v920: R<8>;
	let mut v924: R<8>;
	let mut v925: R<8>;
	let mut v926: R<8>;
	let mut v927: R<8>;
	let mut v540: bool;
	let mut v543: R<8>;
	let mut v546: R<8>;
	let mut v708: u32;
	let mut v752: bool;
	let mut v344: u64;
	let mut v346: u32;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v350: bool;
	let mut v928: bool;
	let mut v954: R<8>;
	let mut v955: R<8>;
	let mut v956: R<8>;
	let mut v960: R<8>;
	let mut v961: R<8>;
	let mut v962: R<8>;
	let mut v963: R<8>;
	let mut v697: R<16>;
	let mut v699: u64;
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
	let mut v757: R<8>;
	let mut v760: R<8>;
	let mut v354: u64;
	let mut v355: u64;
	let mut v357: u32;
	let mut v360: R<16>;
	let mut v361: R<8>;
	let mut v364: R<8>;
	let mut v365: R<16>;
	let mut v934: R<8>;
	let mut v935: R<8>;
	let mut v936: bool;
	let mut v930: R<8>;
	let mut v964: bool;
	let mut v990: R<8>;
	let mut v992: R<8>;
	let mut v994: R<8>;
	let mut v996: R<8>;
	let mut v997: u32;
	let mut v998: R<8>;
	let mut v999: R<8>;
	let mut v568: R<8>;
	let mut v570: R<8>;
	let mut v762: i32;
	let mut v366: R<8>;
	let mut v939: R<8>;
	let mut v942: R<8>;
	let mut v943: R<8>;
	let mut v944: R<8>;
	let mut v945: R<8>;
	let mut v946: R<8>;
	let mut v947: R<8>;
	let mut v948: bool;
	let mut v931: R<8>;
	let mut v970: R<8>;
	let mut v971: R<8>;
	let mut v972: bool;
	let mut v966: R<8>;
	let mut v1000: bool;
	let mut v574: R<8>;
	let mut v575: R<8>;
	let mut v576: R<8>;
	let mut v580: R<8>;
	let mut v581: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v369: R<16>;
	let mut v371: bool;
	let mut v951: R<8>;
	let mut v975: R<8>;
	let mut v978: R<8>;
	let mut v979: R<8>;
	let mut v980: R<8>;
	let mut v981: R<8>;
	let mut v982: R<8>;
	let mut v983: R<8>;
	let mut v984: bool;
	let mut v967: R<8>;
	let mut v1006: R<8>;
	let mut v1009: R<8>;
	let mut v1010: R<8>;
	let mut v1011: bool;
	let mut v1002: R<8>;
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
	let mut v987: R<8>;
	let mut v1014: R<16>;
	let mut v1017: R<16>;
	let mut v1018: R<8>;
	let mut v1021: R<8>;
	let mut v1022: R<8>;
	let mut v1023: R<8>;
	let mut v1024: R<8>;
	let mut v1025: R<8>;
	let mut v1026: R<8>;
	let mut v1027: R<8>;
	let mut v1030: R<8>;
	let mut v1031: R<8>;
	let mut v1032: R<8>;
	let mut v1033: R<8>;
	let mut v1034: R<8>;
	let mut v1035: bool;
	let mut v1003: R<8>;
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
	let mut v1038: u32;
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
	v94 = (cx.fp as u64).wrapping_add(11776);
	v95 = (cx.fp as u64).wrapping_add(44544);
	(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v13);
	(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v14);
	(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v15);
	(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v95.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v95.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v95.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v95.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v21);
	v114 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (cx.fp as u64).wrapping_add(42752);
	core::ptr::copy((v116 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v120 = (cx.fp as u64).wrapping_add(42824);
	v123 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v120 as u64)) as *mut u64).write_unaligned(v9.wrapping_add(((((v123 & ((!63u64)))) as u64))));
	v129 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v118 as u64) as *const u8, (v129 as u64) as *mut u8, 80);
	v131 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v129 as u64) as *const u8, (v131 as u64) as *mut u8, 80);
	core::ptr::copy((v131 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return;
	} else {
		(v138, v139, v140) = (v8, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v141 = any(&v138);
				if v141 {
					v162 = cgt_r(sub_r(v139, v140), splat(1u32 as u32));
					v163 = and_r(v138, v162);
					v164 = any(&v163);
					if v164 {
						v168 = R(core::array::from_fn(|r| vshlq_u32(add_r(v140, v139).0[r], vdupq_n_s32(-1))));
						v173 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v163, v168), 136);
						v174 = R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-5))));
						v178 = cle_r(add_r(v174, mul_r(splat(2u32 as u32), v168)), v93);
						v179 = and_r(v163, v178);
						v180 = bic_r(v163, v178);
						v181 = bsl_r(v179, v168, v140);
						v182 = bsl_r(v180, v168, v139);
						(v138, v139, v140) = (v163, v182, v181);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v145 = add64(splat64(v9 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
			v146 = fla((cx.fp as u64).wrapping_add(24320), 152);
			v147 = fla((cx.fp as u64).wrapping_add(44544), 152);
			v149 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(124u64)) as *const u8, v140, 136);
			v150 = v94.wrapping_add(64u64);
			v151 = (((v150 as u64)) as *const u64).read_unaligned();
			v153 = (((v151.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v155 = ceq_r(splat(v153 as u32), v149);
			v156 = any(&v155);
			v157 = bic_r(v8, v155);
			v158 = any(&v157);
			if v158 {
				'b24: {
					if v156 {
						v185 = (((v94 as u64)) as *const u64).read_unaligned();
						v186 = (((v150 as u64)) as *const u64).read_unaligned();
						v188 = (((v186.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v190 = v185.wrapping_sub(((v188 as u64)));
						(v193, v194) = (v155, v190);
						break 'b24;
					} else {
						(v193, v194) = (v27, v28);
						break 'b24;
					}
				}
				'b31: {
					v195 = bic_r(v8, v193);
					if ((v153 == 0u32)) {
						v198 = bsl_w(v195, splat64(0u64 as u64), splat64(v194 as u64));
						v202 = v198;
						break 'b31;
					} else {
						v200 = any(&v195);
						if v200 {
							'b43: {
								v228 = (((v150 as u64)) as *const u64).read_unaligned();
								v230 = (((v228.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v232 = ceq_r(splat(v230 as u32), v149);
								v233 = and_r(v195, v232);
								v234 = any(&v233);
								if v234 {
									v238 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
									v239 = (((v150 as u64)) as *const u64).read_unaligned();
									v241 = (((v239.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v244 = bsl_w(v233, splat64(v238.wrapping_sub(((v241 as u64))) as u64), splat64(v194 as u64));
									v245 = orr_r(v193, v233);
									(v248, v249) = (v245, v244);
									break 'b43;
								} else {
									(v248, v249) = (v193, splat64(v194 as u64));
									break 'b43;
								}
							}
							v250 = bic_r(v195, v248);
							if ((v230 == 0u32)) {
								v253 = bsl_w(v250, splat64(0u64 as u64), v249);
								v202 = v253;
								break 'b31;
							} else {
								v255 = any(&v250);
								if v255 {
									'b68: {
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
											break 'b68;
										} else {
											(v277, v278) = (v248, v249);
											break 'b68;
										}
									}
									v279 = bic_r(v250, v277);
									if ((v259 == 0u32)) {
										v282 = bsl_w(v279, splat64(0u64 as u64), v278);
										v202 = v282;
										break 'b31;
									} else {
										v284 = any(&v279);
										if v284 {
											'b111: {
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
													break 'b111;
												} else {
													(v306, v307) = (v277, v278);
													break 'b111;
												}
											}
											v308 = bic_r(v279, v306);
											if ((v288 == 0u32)) {
												v311 = bsl_w(v308, splat64(0u64 as u64), v307);
												v202 = v311;
												break 'b31;
											} else {
												v313 = any(&v308);
												if v313 {
													'b167: {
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
															break 'b167;
														} else {
															(v335, v336) = (v306, v307);
															break 'b167;
														}
													}
													v337 = bic_r(v308, v335);
													if ((v317 == 0u32)) {
														v340 = bsl_w(v337, splat64(0u64 as u64), v336);
														v202 = v340;
														break 'b31;
													} else {
														v342 = any(&v337);
														if v342 {
															'b218: {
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
																	break 'b218;
																} else {
																	(v364, v365) = (v335, v336);
																	break 'b218;
																}
															}
															v366 = bic_r(v337, v364);
															if ((v346 == 0u32)) {
																v369 = bsl_w(v366, splat64(0u64 as u64), v365);
																v202 = v369;
																break 'b31;
															} else {
																v371 = any(&v366);
																if v371 {
																	'b263: {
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
																			break 'b263;
																		} else {
																			(v393, v394) = (v364, v365);
																			break 'b263;
																		}
																	}
																	v395 = bic_r(v366, v393);
																	if ((v375 == 0u32)) {
																		v398 = bsl_w(v395, splat64(0u64 as u64), v394);
																		v202 = v398;
																		break 'b31;
																	} else {
																		v400 = any(&v395);
																		if v400 {
																			'b284: {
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
																					break 'b284;
																				} else {
																					(v422, v423) = (v393, v394);
																					break 'b284;
																				}
																			}
																			v424 = bic_r(v395, v422);
																			if ((v404 == 0u32)) {
																				v427 = bsl_w(v424, splat64(0u64 as u64), v423);
																				v202 = v427;
																				break 'b31;
																			} else {
																				v429 = bsl_w(v424, splat64(0u64 as u64), v423);
																				v202 = v429;
																				break 'b31;
																			}
																		} else {
																			v202 = v394;
																			break 'b31;
																		}
																	}
																} else {
																	v202 = v365;
																	break 'b31;
																}
															}
														} else {
															v202 = v336;
															break 'b31;
														}
													}
												} else {
													v202 = v307;
													break 'b31;
												}
											}
										} else {
											v202 = v278;
											break 'b31;
										}
									}
								} else {
									v202 = v249;
									break 'b31;
								}
							}
						} else {
							v202 = splat64(v194 as u64);
							break 'b31;
						}
					}
				}
				v203 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, v140, 136);
				{ let i = words8(iota(0)); stjf_u64(add64(v202, cat_w(v203, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v207 = fla((cx.fp as u64).wrapping_add(44552), 152);
				v209 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v209 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v140, 136), &v8, 136);
				v213 = fla((cx.fp as u64).wrapping_add(49664), 152);
				cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v8, 152);
				v215 = fla((cx.fp as u64).wrapping_add(29184), 152);
				cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v8, 152);
				cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v8, 152);
				v219 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, v140, 136);
				v220 = R(core::array::from_fn(|r| vshlq_u32(v219.0[r], vdupq_n_s32(-5))));
				v222 = add_r(v220, mul_r(splat(2u32 as u32), v140));
				v224 = clt_r(v93, v222);
				v225 = bic_r(v8, v224);
				v226 = any(&v225);
				if v226 {
					v431 = sub_r(v93, v222);
					v433 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v225, v140), 136);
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
								'l59: loop {
									'b75: {
										v453 = any(&v450);
										if v453 {
											(v462, v463) = (v450, 0u32);
											'l74: loop {
												v464 = fla((cx.fp as u64).wrapping_add(35328), 32);
												v466 = ((v463 as u64)).wrapping_mul(4u64);
												{ let i = words8(iota(0)); stj_u32(v462, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v466 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												v469 = bic_r(v462, v438);
												v470 = any(&v469);
												if v470 {
													v476 = v463.wrapping_add(1u32);
													if v470 {
														if ((v476 < 8u32)) {
															(v462, v463) = (v469, v476);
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
									v472 = bic_r(v450, v438);
									(v484, v485, v486) = (v472, 0u32, v452);
									'l84: loop {
										'b110: {
											v487 = any(&v484);
											if v487 {
												v494 = clt_r(splat(v485 as u32), v447);
												v495 = and_r(v484, v494);
												v496 = any(&v495);
												if v496 {
													'b131: {
														v499 = add_r(v434, splat(v485 as u32));
														v500 = b25_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v495, v146, v499);
														if v496 {
															(v503, v504, v505) = (v495, 0u32, v486);
															'l130: loop {
																v506 = v451.wrapping_add(v504);
																if ((v506 >= v60)) {
																	v509 = v505;
																	break 'b131;
																} else {
																	'b175: {
																		v516 = any(&v503);
																		if v516 {
																			'b186: {
																				v521 = (((v10.wrapping_add((((v506 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v522 = (v521 & 255u32);
																				v523 = v521.wrapping_shr(8u32 as u32);
																				if ((v522 == 1u32)) {
																					v531 = lda_u16(v500, v503);
																					v534 = bsl_r(v503, ceq_r(v531, splat(v523 as u32)), v505);
																					(v538, v539) = (v503, v534);
																					break 'b186;
																				} else {
																					if ((v522 == 2u32)) {
																						v543 = lda_u16(add64(v500, splat64(2u64 as u64)), v503);
																						v546 = bsl_r(v503, ceq_r(v543, splat(v523 as u32)), v505);
																						(v538, v539) = (v503, v546);
																						break 'b186;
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
																							break 'b186;
																						} else {
																							if ((v522 == 18u32)) {
																								v568 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																								v570 = bsl_r(v503, cne_r(v568, splat(4294967295u32 as u32)), v505);
																								(v538, v539) = (v503, v570);
																								break 'b186;
																							} else {
																								if ((v522 == 22u32)) {
																									v574 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																									v575 = b26_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																									v576 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499, v575);
																									(v580, v581, v582, v583) = (v503, v576, v574, v27);
																									'l238: loop {
																										'b259: {
																											v584 = any(&v580);
																											if v584 {
																												v590 = cne_r(v581, splat(4294967295u32 as u32));
																												v591 = and_r(v580, v590);
																												v592 = any(&v591);
																												if v592 {
																													v595 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v591, v146, v581);
																													v598 = cne_r(and_r(v595, splat(1u32 as u32)), splat(0u32 as u32));
																													v599 = and_r(v591, v598);
																													v600 = bsl_r(v599, splat(if true { u32::MAX } else { 0 }), v582);
																													v601 = orr_r(v583, v599);
																													v602 = bic_r(v591, v601);
																													v603 = bic_r(v602, v438);
																													v604 = any(&v603);
																													if v604 {
																														v607 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v603, v146, v581, v575);
																														(v580, v581, v582, v583) = (v603, v607, v600, v601);
																														continue 'l238;
																													} else {
																														v586 = v600;
																														break 'b259;
																													}
																												} else {
																													v586 = v582;
																													break 'b259;
																												}
																											} else {
																												v586 = v582;
																												break 'b259;
																											}
																										}
																										v587 = bic_r(v503, v438);
																										(v538, v539) = (v587, v586);
																										break 'b186;
																									}
																								} else {
																									if ((v522 == 21u32)) {
																										v610 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																										v611 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																										v612 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																										(v616, v617, v618, v619) = (v503, v612, v610, v27);
																										'l250: loop {
																											'b268: {
																												v620 = any(&v616);
																												if v620 {
																													v626 = cne_r(v617, splat(4294967295u32 as u32));
																													v627 = and_r(v616, v626);
																													v628 = any(&v627);
																													if v628 {
																														v631 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v627, v146, v617);
																														v634 = cne_r(and_r(v631, splat(1u32 as u32)), splat(0u32 as u32));
																														v635 = and_r(v627, v634);
																														v636 = bsl_r(v635, splat(if true { u32::MAX } else { 0 }), v618);
																														v637 = orr_r(v619, v635);
																														v638 = bic_r(v627, v637);
																														v639 = bic_r(v638, v438);
																														v640 = any(&v639);
																														if v640 {
																															v643 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v639, v146, v617, v611);
																															(v616, v617, v618, v619) = (v639, v643, v636, v637);
																															continue 'l250;
																														} else {
																															v622 = v636;
																															break 'b268;
																														}
																													} else {
																														v622 = v618;
																														break 'b268;
																													}
																												} else {
																													v622 = v618;
																													break 'b268;
																												}
																											}
																											v623 = bic_r(v503, v438);
																											(v538, v539) = (v623, v622);
																											break 'b186;
																										}
																									} else {
																										if ((v522 == 19u32)) {
																											v646 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v503, v146, v499);
																											v648 = bsl_r(v503, cgt_r(v646, splat(1u32 as u32)), v505);
																											(v538, v539) = (v503, v648);
																											break 'b186;
																										} else {
																											v650 = bsl_r(v503, splat(if false { u32::MAX } else { 0 }), v505);
																											(v652, v653, v654, v655) = (v503, 0u32, v650, v27);
																											'l262: loop {
																												'b277: {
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
																																continue 'l262;
																															} else {
																																v658 = v679;
																																break 'b277;
																															}
																														} else {
																															v658 = v654;
																															break 'b277;
																														}
																													} else {
																														v658 = v654;
																														break 'b277;
																													}
																												}
																												v659 = bic_r(v503, v438);
																												(v538, v539) = (v659, v658);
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
																			v540 = any(&v538);
																			if v540 {
																				v697 = fla((cx.fp as u64).wrapping_add(35328), 32);
																				v699 = ((v504 as u64)).wrapping_mul(4u64);
																				v700 = add64(v697, splat64(v699 as u64));
																				v702 = R(core::array::from_fn(|r| vshlq_u32(and_r(v539, splat(1)).0[r], vdupq_n_s32((((v485 as u32) % 32) as i32)))));
																				v703 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v699 as u64))) as *const u8, iota(0), 32);
																				{ let i = words8(iota(0)); stj_u32(v538, orr_r(v703, v702), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v699 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
																				v527 = v539;
																				break 'b175;
																			} else {
																				v527 = v539;
																				break 'b175;
																			}
																		} else {
																			v527 = v505;
																			break 'b175;
																		}
																	}
																	v528 = bic_r(v503, v438);
																	v529 = any(&v528);
																	if v529 {
																		v708 = v504.wrapping_add(1u32);
																		if v529 {
																			if ((v708 < 8u32)) {
																				(v503, v504, v505) = (v528, v708, v527);
																				continue 'l130;
																			} else {
																				v509 = v527;
																				break 'b131;
																			}
																		} else {
																			v509 = v527;
																			break 'b131;
																		}
																	} else {
																		v509 = v527;
																		break 'b131;
																	}
																}
															}
														} else {
															v509 = v486;
															break 'b131;
														}
													}
													v510 = bic_r(v495, v438);
													v511 = any(&v510);
													if v511 {
														v716 = v485.wrapping_add(1u32);
														(v484, v485, v486) = (v510, v716, v509);
														continue 'l84;
													} else {
														v489 = v509;
														break 'b110;
													}
												} else {
													v489 = v486;
													break 'b110;
												}
											} else {
												v489 = v486;
												break 'b110;
											}
										}
										'b134: {
											v490 = bic_r(v472, v438);
											v491 = any(&v490);
											if v491 {
												if v491 {
													v743 = (words8(and_r(bsl_r(v490, splat(if ((v451.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v490) & 31] as i32);
													if ((v743 != 0)) {
														(v721, v722) = (v490, 0u32);
														'l164: loop {
															v724 = v451.wrapping_add(v722).wrapping_mul(v62);
															v726 = add_r(add_r(splat(v724 as u32), v222), v431);
															v729 = add64(splat64(v11 as u64), mul64(cat_w(v726, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v730 = fla((cx.fp as u64).wrapping_add(35328), 32);
															v732 = ((v722 as u64)).wrapping_mul(4u64);
															v734 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v732 as u64))) as *const u8, iota(0), 32);
															{ let i = words8(v726); stj_u32(v721, v734, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v736 = bic_r(v721, v438);
															v737 = any(&v736);
															if v737 {
																v749 = v722.wrapping_add(1u32);
																if v737 {
																	'b217: {
																		v752 = (v749 < 8u32);
																		if v752 {
																			v757 = bsl_r(v736, splat(if ((v451.wrapping_add(v749) < v60)) { u32::MAX } else { 0 }), splat(if v752 { u32::MAX } else { 0 }));
																			v760 = v757;
																			break 'b217;
																		} else {
																			v760 = splat(if v752 { u32::MAX } else { 0 });
																			break 'b217;
																		}
																	}
																	v762 = (words8(and_r(v760, splat(1)))[first(&v736) & 31] as i32);
																	if ((v762 != 0)) {
																		(v721, v722) = (v736, v749);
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
										v460 = any(&v472);
										if v460 {
											v767 = v451.wrapping_add(8u32);
											if v460 {
												if ((v767 < v60)) {
													(v450, v451, v452) = (v472, v767, v489);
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
				v1120 = (((v94 as u64)) as *const u64).read_unaligned();
				v1121 = (((v150 as u64)) as *const u64).read_unaligned();
				v1123 = (((v1121.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1125 = v1120.wrapping_sub(((v1123 as u64)));
				v1126 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, v140, 136);
				{ let i = words8(iota(0)); stjf_u64(add64(splat64(v1125 as u64), cat_w(v1126, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1130 = fla((cx.fp as u64).wrapping_add(44552), 152);
				v1132 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v1132 as u64), |j| (((cx.fp as u64).wrapping_add(44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v9 as u64)), v140, 136), &v8, 136);
				v1136 = fla((cx.fp as u64).wrapping_add(49664), 152);
				cpyb((cx.fp as u64).wrapping_add(49664), (cx.fp as u64).wrapping_add(44544), &v8, 152);
				v1138 = fla((cx.fp as u64).wrapping_add(29184), 152);
				cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(49664), &v8, 152);
				cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(29184), &v8, 152);
				v1142 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(8u64)) as *const u8, v140, 136);
				v1143 = R(core::array::from_fn(|r| vshlq_u32(v1142.0[r], vdupq_n_s32(-5))));
				v1145 = add_r(v1143, mul_r(splat(2u32 as u32), v140));
				v1147 = clt_r(v93, v1145);
				v1148 = bic_r(v8, v1147);
				v1149 = any(&v1148);
				if v1149 {
					v775 = sub_r(v93, v1145);
					v777 = ld_u32((0u64.wrapping_add((v9 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1148, v140), 136);
					v778 = mul_r(v775, splat(32u32 as u32));
					v780 = cge_r(v778, v777);
					v781 = and_r(v1148, v780);
					v782 = orr_r(v1147, v781);
					v783 = bic_r(v1148, v782);
					v784 = any(&v783);
					if v784 {
						v787 = sub_r(v777, v778);
						v789 = clt_r(splat(32u32 as u32), v787);
						v790 = bic_r(v783, v789);
						v791 = bsl_r(v790, v787, splat(32u32 as u32));
						if v784 {
							if ((0u32 < v60)) {
								(v794, v795, v796) = (v783, 0u32, splat(if v56 { u32::MAX } else { 0 }));
								'l40: loop {
									'b51: {
										v797 = any(&v794);
										if v797 {
											(v806, v807) = (v794, 0u32);
											'l50: loop {
												v808 = fla((cx.fp as u64).wrapping_add(35328), 32);
												v810 = ((v807 as u64)).wrapping_mul(4u64);
												{ let i = words8(iota(0)); stj_u32(v806, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v810 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												v813 = bic_r(v806, v782);
												v814 = any(&v813);
												if v814 {
													v820 = v807.wrapping_add(1u32);
													if v814 {
														if ((v820 < 8u32)) {
															(v806, v807) = (v813, v820);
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
									v816 = bic_r(v794, v782);
									(v828, v829, v830) = (v816, 0u32, v796);
									'l58: loop {
										'b73: {
											v831 = any(&v828);
											if v831 {
												v838 = clt_r(splat(v829 as u32), v791);
												v839 = and_r(v828, v838);
												v840 = any(&v839);
												if v840 {
													'b88: {
														v843 = add_r(v778, splat(v829 as u32));
														v844 = b25_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v839, v146, v843);
														if v840 {
															(v847, v848, v849) = (v839, 0u32, v830);
															'l87: loop {
																v850 = v795.wrapping_add(v848);
																if ((v850 >= v60)) {
																	v853 = v849;
																	break 'b88;
																} else {
																	'b125: {
																		v860 = any(&v847);
																		if v860 {
																			'b137: {
																				v865 = (((v10.wrapping_add((((v850 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v866 = (v865 & 255u32);
																				v867 = v865.wrapping_shr(8u32 as u32);
																				if ((v866 == 1u32)) {
																					v875 = lda_u16(v844, v847);
																					v878 = bsl_r(v847, ceq_r(v875, splat(v867 as u32)), v849);
																					(v882, v883) = (v847, v878);
																					break 'b137;
																				} else {
																					if ((v866 == 2u32)) {
																						v887 = lda_u16(add64(v844, splat64(2u64 as u64)), v847);
																						v890 = bsl_r(v847, ceq_r(v887, splat(v867 as u32)), v849);
																						(v882, v883) = (v847, v890);
																						break 'b137;
																					} else {
																						if ((v866 == 3u32)) {
																							v894 = (v867 & 255u32);
																							v895 = v867.wrapping_shr(8u32 as u32);
																							v896 = add64(v844, splat64(4u64 as u64));
																							v897 = lda_u8(v896, v847);
																							v900 = ceq_r(and_r(v897, splat(v894 as u32)), splat(v894 as u32));
																							v901 = v900;
																							v902 = and_r(v847, v901);
																							v903 = lda_u8(v896, v902);
																							v908 = bsl_r(v847, and_r(v900, ceq_r(and_r(v903, splat(v895 as u32)), splat(0u32 as u32))), v849);
																							(v882, v883) = (v847, v908);
																							break 'b137;
																						} else {
																							if ((v866 == 18u32)) {
																								v912 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v847, v146, v843);
																								v914 = bsl_r(v847, cne_r(v912, splat(4294967295u32 as u32)), v849);
																								(v882, v883) = (v847, v914);
																								break 'b137;
																							} else {
																								if ((v866 == 22u32)) {
																									v918 = bsl_r(v847, splat(if false { u32::MAX } else { 0 }), v849);
																									v919 = b26_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v847, v146, v843);
																									v920 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v847, v146, v843, v919);
																									(v924, v925, v926, v927) = (v847, v920, v918, v27);
																									'l195: loop {
																										'b221: {
																											v928 = any(&v924);
																											if v928 {
																												v934 = cne_r(v925, splat(4294967295u32 as u32));
																												v935 = and_r(v924, v934);
																												v936 = any(&v935);
																												if v936 {
																													v939 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v935, v146, v925);
																													v942 = cne_r(and_r(v939, splat(1u32 as u32)), splat(0u32 as u32));
																													v943 = and_r(v935, v942);
																													v944 = bsl_r(v943, splat(if true { u32::MAX } else { 0 }), v926);
																													v945 = orr_r(v927, v943);
																													v946 = bic_r(v935, v945);
																													v947 = bic_r(v946, v782);
																													v948 = any(&v947);
																													if v948 {
																														v951 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v947, v146, v925, v919);
																														(v924, v925, v926, v927) = (v947, v951, v944, v945);
																														continue 'l195;
																													} else {
																														v930 = v944;
																														break 'b221;
																													}
																												} else {
																													v930 = v926;
																													break 'b221;
																												}
																											} else {
																												v930 = v926;
																												break 'b221;
																											}
																										}
																										v931 = bic_r(v847, v782);
																										(v882, v883) = (v931, v930);
																										break 'b137;
																									}
																								} else {
																									if ((v866 == 21u32)) {
																										v954 = bsl_r(v847, splat(if false { u32::MAX } else { 0 }), v849);
																										v955 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v847, v146, v843);
																										v956 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v847, v146, v843);
																										(v960, v961, v962, v963) = (v847, v956, v954, v27);
																										'l210: loop {
																											'b235: {
																												v964 = any(&v960);
																												if v964 {
																													v970 = cne_r(v961, splat(4294967295u32 as u32));
																													v971 = and_r(v960, v970);
																													v972 = any(&v971);
																													if v972 {
																														v975 = b27_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v971, v146, v961);
																														v978 = cne_r(and_r(v975, splat(1u32 as u32)), splat(0u32 as u32));
																														v979 = and_r(v971, v978);
																														v980 = bsl_r(v979, splat(if true { u32::MAX } else { 0 }), v962);
																														v981 = orr_r(v963, v979);
																														v982 = bic_r(v971, v981);
																														v983 = bic_r(v982, v782);
																														v984 = any(&v983);
																														if v984 {
																															v987 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v983, v146, v961, v955);
																															(v960, v961, v962, v963) = (v983, v987, v980, v981);
																															continue 'l210;
																														} else {
																															v966 = v980;
																															break 'b235;
																														}
																													} else {
																														v966 = v962;
																														break 'b235;
																													}
																												} else {
																													v966 = v962;
																													break 'b235;
																												}
																											}
																											v967 = bic_r(v847, v782);
																											(v882, v883) = (v967, v966);
																											break 'b137;
																										}
																									} else {
																										if ((v866 == 19u32)) {
																											v990 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v847, v146, v843);
																											v992 = bsl_r(v847, cgt_r(v990, splat(1u32 as u32)), v849);
																											(v882, v883) = (v847, v992);
																											break 'b137;
																										} else {
																											v994 = bsl_r(v847, splat(if false { u32::MAX } else { 0 }), v849);
																											(v996, v997, v998, v999) = (v847, 0u32, v994, v27);
																											'l224: loop {
																												'b247: {
																													v1000 = any(&v996);
																													if v1000 {
																														v1006 = lda_u8(add64(v844, splat64(5u64 as u64)), v996);
																														v1009 = clt_r(splat(v997 as u32), v1006);
																														v1010 = and_r(v996, v1009);
																														v1011 = any(&v1010);
																														if v1011 {
																															v1014 = add64(v844, splat64(8u64 as u64));
																															v1017 = add64(v1014, splat64((((v997 as u64)).wrapping_mul(2u64)) as u64));
																															v1018 = lda_u16(v1017, v1010);
																															v1021 = ceq_r(v1018, splat(v867 as u32));
																															v1022 = and_r(v1010, v1021);
																															v1023 = bsl_r(v1022, splat(if true { u32::MAX } else { 0 }), v998);
																															v1024 = orr_r(v999, v1022);
																															v1025 = bic_r(v1010, v1024);
																															v1026 = bic_r(v1025, v782);
																															v1027 = lda_u16(v1017, v1026);
																															v1030 = cgt_r(v1027, splat(v867 as u32));
																															v1031 = and_r(v1026, v1030);
																															v1032 = orr_r(v1024, v1031);
																															v1033 = bic_r(v1010, v1032);
																															v1034 = bic_r(v1033, v782);
																															v1035 = any(&v1034);
																															if v1035 {
																																v1038 = v997.wrapping_add(1u32);
																																(v996, v997, v998, v999) = (v1034, v1038, v1023, v1032);
																																continue 'l224;
																															} else {
																																v1002 = v1023;
																																break 'b247;
																															}
																														} else {
																															v1002 = v998;
																															break 'b247;
																														}
																													} else {
																														v1002 = v998;
																														break 'b247;
																													}
																												}
																												v1003 = bic_r(v847, v782);
																												(v882, v883) = (v1003, v1002);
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
																			v884 = any(&v882);
																			if v884 {
																				v1041 = fla((cx.fp as u64).wrapping_add(35328), 32);
																				v1043 = ((v848 as u64)).wrapping_mul(4u64);
																				v1044 = add64(v1041, splat64(v1043 as u64));
																				v1046 = R(core::array::from_fn(|r| vshlq_u32(and_r(v883, splat(1)).0[r], vdupq_n_s32((((v829 as u32) % 32) as i32)))));
																				v1047 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v1043 as u64))) as *const u8, iota(0), 32);
																				{ let i = words8(iota(0)); stj_u32(v882, orr_r(v1047, v1046), |j| (((cx.fp as u64).wrapping_add(35328).wrapping_add((v1043 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
																				v871 = v883;
																				break 'b125;
																			} else {
																				v871 = v883;
																				break 'b125;
																			}
																		} else {
																			v871 = v849;
																			break 'b125;
																		}
																	}
																	v872 = bic_r(v847, v782);
																	v873 = any(&v872);
																	if v873 {
																		v1052 = v848.wrapping_add(1u32);
																		if v873 {
																			if ((v1052 < 8u32)) {
																				(v847, v848, v849) = (v872, v1052, v871);
																				continue 'l87;
																			} else {
																				v853 = v871;
																				break 'b88;
																			}
																		} else {
																			v853 = v871;
																			break 'b88;
																		}
																	} else {
																		v853 = v871;
																		break 'b88;
																	}
																}
															}
														} else {
															v853 = v830;
															break 'b88;
														}
													}
													v854 = bic_r(v839, v782);
													v855 = any(&v854);
													if v855 {
														v1060 = v829.wrapping_add(1u32);
														(v828, v829, v830) = (v854, v1060, v853);
														continue 'l58;
													} else {
														v833 = v853;
														break 'b73;
													}
												} else {
													v833 = v830;
													break 'b73;
												}
											} else {
												v833 = v830;
												break 'b73;
											}
										}
										'b91: {
											v834 = bic_r(v816, v782);
											v835 = any(&v834);
											if v835 {
												if v835 {
													v1087 = (words8(and_r(bsl_r(v834, splat(if ((v795.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v834) & 31] as i32);
													if ((v1087 != 0)) {
														(v1065, v1066) = (v834, 0u32);
														'l114: loop {
															v1068 = v795.wrapping_add(v1066).wrapping_mul(v62);
															v1070 = add_r(add_r(splat(v1068 as u32), v1145), v775);
															v1073 = add64(splat64(v11 as u64), mul64(cat_w(v1070, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v1074 = fla((cx.fp as u64).wrapping_add(35328), 32);
															v1076 = ((v1066 as u64)).wrapping_mul(4u64);
															v1078 = ld_u32(((cx.fp as u64).wrapping_add(35328).wrapping_add((v1076 as u64))) as *const u8, iota(0), 32);
															{ let i = words8(v1070); stj_u32(v1065, v1078, |j| ((0u64.wrapping_add((v11 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v1080 = bic_r(v1065, v782);
															v1081 = any(&v1080);
															if v1081 {
																v1093 = v1066.wrapping_add(1u32);
																if v1081 {
																	'b172: {
																		v1096 = (v1093 < 8u32);
																		if v1096 {
																			v1101 = bsl_r(v1080, splat(if ((v795.wrapping_add(v1093) < v60)) { u32::MAX } else { 0 }), splat(if v1096 { u32::MAX } else { 0 }));
																			v1104 = v1101;
																			break 'b172;
																		} else {
																			v1104 = splat(if v1096 { u32::MAX } else { 0 });
																			break 'b172;
																		}
																	}
																	v1106 = (words8(and_r(v1104, splat(1)))[first(&v1080) & 31] as i32);
																	if ((v1106 != 0)) {
																		(v1065, v1066) = (v1080, v1093);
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
										v804 = any(&v816);
										if v804 {
											v1111 = v795.wrapping_add(8u32);
											if v804 {
												if ((v1111 < v60)) {
													(v794, v795, v796) = (v816, v1111, v833);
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

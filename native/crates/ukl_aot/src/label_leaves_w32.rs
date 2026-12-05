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
	core::array::from_fn(|j| b.wrapping_add(i[j] as u64 * s))
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<16> {
	r64(core::array::from_fn(|j| ((b + 8 * j as u64) as *const u64).read_unaligned()))
}
#[inline(always)]
unsafe fn st64n(b: u64, v: R<16>) {
	let a = l64(v);
	for j in 0..32 {
		((b + 8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
unsafe fn fla(b: u64, s: u64) -> R<16> {
	r64(core::array::from_fn(|j| b + j as u64 * s))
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
			core::ptr::copy((f as usize + j * n) as *const u8, (t as usize + j * n) as *mut u8, n);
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
			core::ptr::write_bytes((t as usize + j * n) as *mut u8, 0, n);
			b &= b - 1;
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

/// `tape_code`, called.
#[inline(never)]
unsafe fn b1_tape_code(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<16> {
	let mut v0: R<8>;
	let mut v5: R<16>;
	let mut v7: R<8>;
	let mut v10: R<16>;
	let mut v11: u64;
	let mut v13: R<8>;
	let mut v14: R<8>;
	let mut v15: bool;
	let mut v17: R<8>;
	let mut v21: R<8>;
	let mut v19: R<8>;
	'b3: {
		v0 = k;
		v5 = lda_u64(a0, v0);
		v7 = lda_u32(add64(a0, splat64(100u64 as u64)), v0);
		v10 = add64(v5, sx64(v7));
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = b9_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v21 = v17;
			break 'b3;
		} else {
			v19 = b21_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v11, a1);
			v21 = v19;
			break 'b3;
		}
	}
	return add64(v10, mul64(cat_w(v21, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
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
	let mut v80: R<16>;
	let mut v45: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<16>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: bool;
	let mut v81: bool;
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
	let mut v89: u64;
	let mut v92: R<8>;
	let mut v93: R<8>;
	let mut v94: bool;
	let mut v97: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: R<16>;
	let mut v102: R<8>;
	let mut v103: bool;
	let mut v83: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: bool;
	let mut v106: R<8>;
	let mut v107: u64;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v111: u64;
	let mut v113: R<8>;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v116: bool;
	let mut v119: R<16>;
	let mut v120: R<16>;
	let mut v121: R<16>;
	let mut v173: R<16>;
	let mut v175: R<16>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: bool;
	let mut v183: R<8>;
	let mut v124: R<16>;
	let mut v125: R<16>;
	let mut v130: R<16>;
	let mut v127: R<16>;
	let mut v128: R<16>;
	let mut v122: R<16>;
	let mut v186: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v191: R<8>;
	let mut v194: R<8>;
	let mut v131: R<16>;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v137: R<16>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: bool;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v198: R<8>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v202: bool;
	let mut v143: R<8>;
	let mut v146: R<8>;
	let mut v147: R<8>;
	let mut v148: R<16>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v151: bool;
	let mut v211: R<8>;
	let mut v207: u64;
	let mut v209: R<8>;
	let mut v154: R<8>;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: R<16>;
	let mut v160: R<16>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<16>;
	let mut v167: R<8>;
	let mut v168: R<8>;
	let mut v170: R<16>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: R<16>;
	let mut v222: R<16>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: bool;
	let mut v230: R<8>;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v235: R<8>;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: R<8>;
	let mut v253: R<8>;
	let mut v249: u64;
	let mut v251: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v266: R<8>;
	'b5: {
		v6 = k;
		v12 = 0u64;
		v17 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v6, 152);
		v19 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v20 = add64(v17, splat64(16u64 as u64));
		v21 = fla(cx.fp as u64 + 8, 152);
		v22 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v23 = (((cx.fp as u64 + 8).wrapping_add(first(&v6) as u64 * 152)) as *const u64).read_unaligned();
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
					(v76, v77, v78, v79, v80) = (v6, v73, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				} else {
					(v76, v77, v78, v79, v80) = (v6, v50, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				}
			} else {
				(v76, v77, v78, v79, v80) = (v6, v38, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
				break 'b5;
			}
		} else {
			(v76, v77, v78, v79, v80) = (v6, splat64(v27 as u64), splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v81 = any(&v76);
			if v81 {
				v89 = 1u64.wrapping_shl(32u64 as u32);
				v92 = ne64(and_r(v77, splat64(v89 as u64)), splat64(0u64 as u64));
				v93 = and_r(v76, v92);
				v94 = any(&v93);
				if v94 {
					'b19: {
						v97 = lo::<8, 16>(v77);
						v99 = ceq_r(v97, splat(0u32 as u32));
						v100 = and_r(v93, v99);
						v101 = bsl_w(v100, splat64(v27 as u64), v78);
						v102 = bic_r(v93, v100);
						v103 = any(&v102);
						if v103 {
							'b23: {
								v106 = sub_r(v97, splat(1u32 as u32));
								v107 = (((cx.fp as u64 + 0).wrapping_add(first(&v102) as u64 * 152)) as *const u64).read_unaligned();
								v109 = eq64(v19, splat64(v107 as u64));
								v110 = bic_r(v102, v109);
								v111 = (l64(v20)[first(&v102)] as u64);
								v113 = eq64(v20, splat64(v111 as u64));
								v114 = bic_r(v102, v113);
								v115 = orr_r(v110, v114);
								v116 = any(&v115);
								if v116 {
									v124 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v102, v19, v20, v23, 0u32, v106);
									v125 = bsl_w(v102, v124, v79);
									v130 = v125;
									break 'b23;
								} else {
									v127 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v102, v107, v111, v23, 0u32, v106);
									v128 = bsl_w(v102, v127, v79);
									v130 = v128;
									break 'b23;
								}
							}
							v131 = bsl_w(v102, v130, v80);
							v134 = eq64(and_r(v131, splat64(1u64 as u64)), splat64(0u64 as u64));
							v135 = and_r(v102, v134);
							v137 = bsl_w(v135, cat_w(v106, R([vdupq_n_u32(0); 8])), v101);
							v138 = orr_r(v100, v135);
							v139 = bic_r(v102, v138);
							v140 = any(&v139);
							if v140 {
								v143 = lo::<8, 16>(shr64(v131, (2u64 as u32) % 64));
								v146 = cge_r(sub_r(v143, splat(1u32 as u32)), v97);
								v147 = and_r(v139, v146);
								v148 = bsl_w(v147, splat64(v27 as u64), v137);
								v149 = orr_r(v138, v147);
								v150 = bic_r(v139, v149);
								v151 = any(&v150);
								if v151 {
									v154 = sub_r(v97, v143);
									v157 = ne64(and_r(v131, splat64(2u64 as u64)), splat64(0u64 as u64));
									v158 = and_r(v150, v157);
									v159 = cat_w(v154, R([vdupq_n_u32(0); 8]));
									v160 = bsl_w(v158, v159, v148);
									v161 = orr_r(v149, v158);
									v162 = bic_r(v150, v161);
									v164 = ceq_r(v154, splat(0u32 as u32));
									v165 = and_r(v162, v164);
									v166 = bsl_w(v165, splat64(v27 as u64), v160);
									v167 = orr_r(v161, v165);
									v168 = bic_r(v162, v167);
									v170 = bsl_w(v168, orr_r(splat64(v89 as u64), v159), v166);
									(v119, v120, v121) = (v170, v130, v131);
									break 'b19;
								} else {
									(v119, v120, v121) = (v148, v130, v131);
									break 'b19;
								}
							} else {
								(v119, v120, v121) = (v137, v130, v131);
								break 'b19;
							}
						} else {
							(v119, v120, v121) = (v101, v79, v80);
							break 'b19;
						}
					}
					v122 = bsl_w(v93, v119, v77);
					(v76, v77, v78, v79, v80) = (v93, v122, v119, v120, v121);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		'b22: {
			v83 = lo::<8, 16>(v77);
			v85 = ceq_r(v83, splat(4294967295u32 as u32));
			v86 = bic_r(v6, v85);
			v87 = any(&v86);
			if v87 {
				'b24: {
					v173 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, v19, v20, v23, 0u32, v83);
					v175 = v173;
					v178 = ne64(and_r(v175, splat64(1u64 as u64)), splat64(0u64 as u64));
					v179 = bic_r(v86, v178);
					v180 = any(&v179);
					if v180 {
						v186 = lo::<8, 16>(shr64(v175, (1u64 as u32) % 64));
						v188 = clt_r(v186, splat(1u32 as u32));
						v189 = bic_r(v179, v188);
						v191 = bsl_r(v179, bsl_r(v189, v186, splat(1u32 as u32)), splat(1u32 as u32));
						v194 = v191;
						break 'b24;
					} else {
						v194 = splat(1u32 as u32);
						break 'b24;
					}
				}
				'b31: {
					v195 = add_r(v83, v194);
					v196 = add_r(v83, splat(1u32 as u32));
					v198 = clt_r(v195, v196);
					v199 = bic_r(v86, v198);
					v200 = bsl_r(v199, v195, v196);
					v202 = false;
					if v202 {
						v211 = splat(16u32 as u32);
						break 'b31;
					} else {
						v207 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v209 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v207 as u64))) as *const u8, iota(0), 152);
						v211 = v209;
						break 'b31;
					}
				}
				'b34: {
					v213 = clt_r(v200, v211);
					v214 = bic_r(v86, v213);
					v215 = bsl_r(v214, v211, v200);
					v217 = clt_r(v215, v196);
					v218 = bic_r(v86, v217);
					v219 = bsl_r(v218, v215, v196);
					v220 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v86, v19, v20, v23, 0u32, a1);
					v222 = v220;
					v225 = ne64(and_r(v222, splat64(1u64 as u64)), splat64(0u64 as u64));
					v226 = bic_r(v86, v225);
					v227 = any(&v226);
					if v227 {
						v230 = lo::<8, 16>(shr64(v222, (1u64 as u32) % 64));
						v232 = clt_r(v230, splat(1u32 as u32));
						v233 = bic_r(v226, v232);
						v235 = bsl_r(v226, bsl_r(v233, v230, splat(1u32 as u32)), splat(1u32 as u32));
						v238 = v235;
						break 'b34;
					} else {
						v238 = splat(1u32 as u32);
						break 'b34;
					}
				}
				'b37: {
					v239 = add_r(a1, v238);
					v240 = add_r(a1, splat(1u32 as u32));
					v242 = clt_r(v239, v240);
					v243 = bic_r(v86, v242);
					v244 = bsl_r(v243, v239, v240);
					if v202 {
						v253 = splat(16u32 as u32);
						break 'b37;
					} else {
						v249 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v251 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v249 as u64))) as *const u8, iota(0), 152);
						v253 = v251;
						break 'b37;
					}
				}
				v255 = clt_r(v244, v253);
				v256 = bic_r(v86, v255);
				v257 = bsl_r(v256, v253, v244);
				v259 = clt_r(v257, v240);
				v260 = bic_r(v86, v259);
				v261 = bsl_r(v260, v257, v240);
				v263 = clt_r(v261, v219);
				v264 = bic_r(v86, v263);
				v266 = bsl_r(v86, bsl_r(v264, splat(4294967295u32 as u32), v261), splat(4294967295u32 as u32));
				v183 = v266;
				break 'b22;
			} else {
				v183 = splat(4294967295u32 as u32);
				break 'b22;
			}
		}
		return v183;
	}
}

/// `tape_siblings_end`, called.
#[inline(never)]
unsafe fn b3_tape_siblings_end(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v5: u64;
	let mut v7: R<8>;
	let mut v8: R<8>;
	let mut v9: bool;
	let mut v11: R<8>;
	let mut v15: R<8>;
	let mut v13: R<8>;
	let mut v17: R<8>;
	let mut v18: R<8>;
	let mut v19: bool;
	let mut v21: u64;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: bool;
	let mut v28: R<8>;
	let mut v30: R<8>;
	let mut v34: R<8>;
	let mut v32: R<8>;
	let mut v35: R<8>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b10_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1);
			v15 = v11;
			break 'b3;
		} else {
			v13 = b22_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, v5, a1);
			v15 = v13;
			break 'b3;
		}
	}
	'b8: {
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b9: {
				v21 = (l64(a0)[first(&v18)] as u64);
				v23 = eq64(a0, splat64(v21 as u64));
				v24 = bic_r(v18, v23);
				v25 = any(&v24);
				if v25 {
					v30 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v18, a0, v15);
					v34 = v30;
					break 'b9;
				} else {
					v32 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v18, v21, v15);
					v34 = v32;
					break 'b9;
				}
			}
			v35 = bsl_r(v18, v34, splat(0u32 as u32));
			v28 = v35;
			break 'b8;
		} else {
			v28 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v28;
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
		v12 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v2, 152);
		v14 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v15 = add64(v12, splat64(16u64 as u64));
		v16 = fla(cx.fp as u64 + 8, 152);
		v17 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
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
	v46 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 152);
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

/// `tape_flags`, called.
#[inline(never)]
unsafe fn b5_tape_flags(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v4: u64;
	let mut v6: R<8>;
	let mut v7: R<8>;
	let mut v8: bool;
	let mut v10: R<16>;
	let mut v14: R<16>;
	let mut v12: R<16>;
	let mut v16: R<8>;
	'b3: {
		v0 = k;
		v4 = (l64(a0)[first(&v0)] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v0, v6);
		v8 = any(&v7);
		if v8 {
			v10 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v14 = v10;
			break 'b3;
		} else {
			v12 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v4, a1);
			v14 = v12;
			break 'b3;
		}
	}
	v16 = lda_u8(add64(v14, splat64(4u64 as u64)), v0);
	return v16;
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
		v10 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v2, 152);
		v12 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v13 = add64(v10, splat64(16u64 as u64));
		v14 = fla(cx.fp as u64 + 8, 152);
		v15 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v16 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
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
	v44 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v42 as u64))) as *const u8, iota(0), 152);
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
		v9 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v2, 152);
		v11 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v12 = add64(v9, splat64(16u64 as u64));
		v13 = fla(cx.fp as u64 + 8, 152);
		v14 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v15 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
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
	let mut v4: R<16>;
	let mut v6: R<16>;
	let mut v7: R<16>;
	let mut v8: R<16>;
	let mut v9: R<16>;
	let mut v10: u64;
	let mut v11: R<8>;
	v0 = k;
	v4 = fla(cx.fp as u64 + 0, 152);
	cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v0, 152);
	v6 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
	v7 = add64(v4, splat64(16u64 as u64));
	v8 = fla(cx.fp as u64 + 8, 152);
	v9 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
	v10 = (((cx.fp as u64 + 8).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
	v11 = b11_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v6, v7, v10, a1);
	return v11;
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
	let mut v275: R<8>;
	let mut v285: R<8>;
	let mut v281: u64;
	let mut v283: R<8>;
	let mut v287: R<8>;
	let mut v290: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v296: R<16>;
	let mut v298: R<16>;
	let mut v330: R<8>;
	let mut v331: R<16>;
	let mut v301: R<8>;
	let mut v303: R<8>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v312: R<16>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: u64;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v341: R<8>;
	let mut v337: u64;
	let mut v339: R<8>;
	let mut v345: R<8>;
	'b5: {
		v11 = k;
		v18 = 0u32;
		v24 = 0u64;
		v33 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v11, 152);
		v35 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v36 = add64(v33, splat64(16u64 as u64));
		v37 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v40 = ((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v42 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v40 as u64))) as *const u8, iota(0), 152);
		v43 = mul_r(v37, v42);
		v46 = ((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v48 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v46 as u64))) as *const u8, iota(0), 152);
		v49 = add_r(v43, v48);
		v50 = and_r(a1, splat(1023u32 as u32));
		v51 = cat_w(v49, R([vdupq_n_u32(0); 8]));
		v58 = lda_u8(add64(v35, add64(v51, cat_w(v50, R([vdupq_n_u32(0); 8])))), v11);
		v61 = lo::<8, 16>(and_r(cat_w(v58, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)));
		v64 = ((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
		v66 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v64 as u64))) as *const u8, iota(0), 152);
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
					v84 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v82 as u64))) as *const u8, iota(0), 152);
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
					v93 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v91 as u64))) as *const u8, iota(0), 152);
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
					v131 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v129 as u64))) as *const u8, iota(0), 152);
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
								v275 = bsl_r(v219, add_r(v204, splat(8u32 as u32)), v204);
								(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v219, v275, v229, v230, v236, v237, v238, v264, v269, v271);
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
						v285 = splat(16u32 as u32);
						break 'b42;
					} else {
						v281 = ((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v283 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v281 as u64))) as *const u8, iota(0), 152);
						v285 = v283;
						break 'b42;
					}
				}
				'b47: {
					v287 = and_r(R(core::array::from_fn(|r| vshlq_u32(v285.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v290 = add_r(v105, mul_r(splat(2u32 as u32), sub_r(v140, splat(1u32 as u32))));
					v292 = clt_r(v290, v118);
					v293 = bic_r(v70, v292);
					v296 = add64(v167, cat_w(bsl_r(v293, v118, v290), R([vdupq_n_u32(0); 8])));
					if v71 {
						if v71 {
							v330 = lda_u16(add64(v35, v296), v70);
							v331 = cat_w(v330, R([vdupq_n_u32(0); 8]));
							v298 = v331;
							break 'b47;
						} else {
							v298 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v298 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v301 = add_r(v188, (lo::<8, 16>(and_r(v298, splat64(65535u64 as u64)))));
					v303 = add_r(v301, mul_r(v215, v287));
					v305 = clt_r(v303, v118);
					v306 = bic_r(v70, v305);
					v312 = lda_u64(add64(v35, add64(v167, cat_w(bsl_r(v306, v118, v303), R([vdupq_n_u32(0); 8])))), v70);
					v314 = cge_r(v287, splat(8u32 as u32));
					v315 = bic_r(v70, v314);
					v316 = (!0u64);
					v323 = lo::<8, 16>(and_r(v312, bsl_w(v315, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v287, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v316 as u64))));
					v324 = sub_r(v61, v66);
					if v74 {
						v341 = splat(16u32 as u32);
						break 'b50;
					} else {
						v337 = ((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v339 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v337 as u64))) as *const u8, iota(0), 152);
						v341 = v339;
						break 'b50;
					}
				}
				v345 = bsl_r(v70, add_r(add_r(v66, mul_r(v324, v341)), v323), v61);
				v77 = v345;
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
	let mut v75: R<16>;
	let mut v40: R<8>;
	let mut v43: R<8>;
	let mut v44: R<8>;
	let mut v45: R<16>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: bool;
	let mut v76: bool;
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
	let mut v80: u64;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: bool;
	let mut v88: R<8>;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v92: R<16>;
	let mut v93: R<8>;
	let mut v94: bool;
	let mut v97: R<8>;
	let mut v98: u64;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v102: u64;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: bool;
	let mut v110: R<16>;
	let mut v111: R<16>;
	let mut v112: R<16>;
	let mut v115: R<16>;
	let mut v116: R<16>;
	let mut v121: R<16>;
	let mut v118: R<16>;
	let mut v119: R<16>;
	let mut v113: R<16>;
	let mut v122: R<16>;
	let mut v125: R<8>;
	let mut v126: R<8>;
	let mut v128: R<16>;
	let mut v129: R<8>;
	let mut v130: R<8>;
	let mut v131: bool;
	let mut v134: R<8>;
	let mut v137: R<8>;
	let mut v138: R<8>;
	let mut v139: R<16>;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: bool;
	let mut v145: R<8>;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: R<16>;
	let mut v151: R<16>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: R<16>;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v161: R<16>;
	'b5: {
		v4 = k;
		v10 = 0u64;
		v12 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v4, 152);
		v14 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v15 = add64(v12, splat64(16u64 as u64));
		v16 = fla(cx.fp as u64 + 8, 152);
		v17 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64 + 8).wrapping_add(first(&v4) as u64 * 152)) as *const u64).read_unaligned();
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
					(v71, v72, v73, v74, v75) = (v4, v68, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				} else {
					(v71, v72, v73, v74, v75) = (v4, v45, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				}
			} else {
				(v71, v72, v73, v74, v75) = (v4, v33, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
				break 'b5;
			}
		} else {
			(v71, v72, v73, v74, v75) = (v4, splat64(v22 as u64), splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v76 = any(&v71);
			if v76 {
				v80 = 1u64.wrapping_shl(32u64 as u32);
				v83 = ne64(and_r(v72, splat64(v80 as u64)), splat64(0u64 as u64));
				v84 = and_r(v71, v83);
				v85 = any(&v84);
				if v85 {
					'b17: {
						v88 = lo::<8, 16>(v72);
						v90 = ceq_r(v88, splat(0u32 as u32));
						v91 = and_r(v84, v90);
						v92 = bsl_w(v91, splat64(v22 as u64), v73);
						v93 = bic_r(v84, v91);
						v94 = any(&v93);
						if v94 {
							'b18: {
								v97 = sub_r(v88, splat(1u32 as u32));
								v98 = (((cx.fp as u64 + 0).wrapping_add(first(&v93) as u64 * 152)) as *const u64).read_unaligned();
								v100 = eq64(v14, splat64(v98 as u64));
								v101 = bic_r(v93, v100);
								v102 = (l64(v15)[first(&v93)] as u64);
								v104 = eq64(v15, splat64(v102 as u64));
								v105 = bic_r(v93, v104);
								v106 = orr_r(v101, v105);
								v107 = any(&v106);
								if v107 {
									v115 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v93, v14, v15, v18, 0u32, v97);
									v116 = bsl_w(v93, v115, v74);
									v121 = v116;
									break 'b18;
								} else {
									v118 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v93, v98, v102, v18, 0u32, v97);
									v119 = bsl_w(v93, v118, v74);
									v121 = v119;
									break 'b18;
								}
							}
							v122 = bsl_w(v93, v121, v75);
							v125 = eq64(and_r(v122, splat64(1u64 as u64)), splat64(0u64 as u64));
							v126 = and_r(v93, v125);
							v128 = bsl_w(v126, cat_w(v97, R([vdupq_n_u32(0); 8])), v92);
							v129 = orr_r(v91, v126);
							v130 = bic_r(v93, v129);
							v131 = any(&v130);
							if v131 {
								v134 = lo::<8, 16>(shr64(v122, (2u64 as u32) % 64));
								v137 = cge_r(sub_r(v134, splat(1u32 as u32)), v88);
								v138 = and_r(v130, v137);
								v139 = bsl_w(v138, splat64(v22 as u64), v128);
								v140 = orr_r(v129, v138);
								v141 = bic_r(v130, v140);
								v142 = any(&v141);
								if v142 {
									v145 = sub_r(v88, v134);
									v148 = ne64(and_r(v122, splat64(2u64 as u64)), splat64(0u64 as u64));
									v149 = and_r(v141, v148);
									v150 = cat_w(v145, R([vdupq_n_u32(0); 8]));
									v151 = bsl_w(v149, v150, v139);
									v152 = orr_r(v140, v149);
									v153 = bic_r(v141, v152);
									v155 = ceq_r(v145, splat(0u32 as u32));
									v156 = and_r(v153, v155);
									v157 = bsl_w(v156, splat64(v22 as u64), v151);
									v158 = orr_r(v152, v156);
									v159 = bic_r(v153, v158);
									v161 = bsl_w(v159, orr_r(splat64(v80 as u64), v150), v157);
									(v110, v111, v112) = (v161, v121, v122);
									break 'b17;
								} else {
									(v110, v111, v112) = (v139, v121, v122);
									break 'b17;
								}
							} else {
								(v110, v111, v112) = (v128, v121, v122);
								break 'b17;
							}
						} else {
							(v110, v111, v112) = (v92, v74, v75);
							break 'b17;
						}
					}
					v113 = bsl_w(v84, v110, v72);
					(v71, v72, v73, v74, v75) = (v84, v113, v110, v111, v112);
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

/// `clif_tape_size`, called.
#[inline(never)]
unsafe fn b11_clif_tape_size(cx: Cx, k: R<8>, a0: R<16>, a1: R<16>, a2: u64, a3: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v9: u64;
	let mut v11: R<8>;
	let mut v12: R<8>;
	let mut v13: u64;
	let mut v15: R<8>;
	let mut v16: R<8>;
	let mut v17: R<8>;
	let mut v18: bool;
	let mut v20: R<16>;
	let mut v24: R<16>;
	let mut v22: R<16>;
	let mut v27: R<8>;
	let mut v28: R<8>;
	let mut v29: bool;
	let mut v32: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v37: R<8>;
	let mut v40: R<8>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v24 = v20;
			break 'b3;
		} else {
			v22 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v9, v13, a2, 0u32, a3);
			v24 = v22;
			break 'b3;
		}
	}
	'b6: {
		v27 = ne64(and_r(v24, splat64(1u64 as u64)), splat64(0u64 as u64));
		v28 = bic_r(v2, v27);
		v29 = any(&v28);
		if v29 {
			v32 = lo::<8, 16>(shr64(v24, (1u64 as u32) % 64));
			v34 = clt_r(v32, splat(1u32 as u32));
			v35 = bic_r(v28, v34);
			v37 = bsl_r(v28, bsl_r(v35, v32, splat(1u32 as u32)), splat(1u32 as u32));
			v40 = v37;
			break 'b6;
		} else {
			v40 = splat(1u32 as u32);
			break 'b6;
		}
	}
	return v40;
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
	let mut v327: R<8>;
	let mut v337: R<8>;
	let mut v335: R<8>;
	let mut v339: u32;
	let mut v341: R<8>;
	let mut v344: R<8>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v350: R<16>;
	let mut v352: R<16>;
	let mut v381: R<8>;
	let mut v382: R<16>;
	let mut v355: R<8>;
	let mut v357: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v366: R<16>;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v375: R<16>;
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
								v327 = bsl_r(v271, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v271, v327, v281, v282, v288, v289, v290, v316, v321, v323);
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
						v337 = splat(16u32 as u32);
						break 'b48;
					} else {
						v335 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
						v337 = v335;
						break 'b48;
					}
				}
				'b53: {
					v339 = (v115.wrapping_add(16u32) & 31u32);
					v341 = and_r(R(core::array::from_fn(|r| vshlq_u32(v337.0[r], vdupq_n_s32(-(((v339 as u32) % 32) as i32))))), splat(15u32 as u32));
					v344 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v346 = clt_r(v344, v168);
					v347 = bic_r(v99, v346);
					v350 = add64(v219, cat_w(bsl_r(v347, v168, v344), R([vdupq_n_u32(0); 8])));
					if v101 {
						if v101 {
							v381 = lda_u16(add64(a0, v350), v99);
							v382 = cat_w(v381, R([vdupq_n_u32(0); 8]));
							v352 = v382;
							break 'b53;
						} else {
							v352 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v352 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v355 = add_r(v240, (lo::<8, 16>(and_r(v352, splat64(65535u64 as u64)))));
				v357 = add_r(v355, mul_r(v267, v341));
				v359 = clt_r(v357, v168);
				v360 = bic_r(v99, v359);
				v366 = lda_u64(add64(a0, add64(v219, cat_w(bsl_r(v360, v168, v357), R([vdupq_n_u32(0); 8])))), v99);
				v368 = cge_r(v341, splat(8u32 as u32));
				v369 = bic_r(v99, v368);
				v375 = and_r(v366, bsl_w(v369, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v341, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64)));
				v122 = v375;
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
unsafe fn b13_tape_code(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<16> {
	let mut v0: R<8>;
	let mut v5: u64;
	let mut v7: u32;
	let mut v10: u64;
	let mut v11: R<8>;
	v0 = k;
	v5 = (((a0 as u64)) as *const u64).read_unaligned();
	v7 = (((a0.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
	v10 = v5.wrapping_add(((((v7 as i32)) as u64)));
	v11 = b21_tape_number(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
	return add64(splat64(v10 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
}

/// `tape_end_of`, called.
#[inline(never)]
unsafe fn b18_tape_end_of(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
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
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v36: R<8>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v43: u32;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v2)] as *const u8, (v10 as u64) as *mut u8, 152); }
		v12 = (((v10 as u64)) as *const u64).read_unaligned();
		v13 = v10.wrapping_add(16u64);
		v14 = (cx.fp as u64 + 8);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v12, v13, v15, 0u32, a1);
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
	v33 = add_r(a1, v32);
	v34 = add_r(a1, splat(1u32 as u32));
	v36 = clt_r(v33, v34);
	v37 = bic_r(v2, v36);
	v38 = bsl_r(v37, v33, v34);
	v43 = (((v13.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v45 = clt_r(v38, splat(v43 as u32));
	v46 = bic_r(v2, v45);
	v47 = bsl_r(v46, splat(v43 as u32), v38);
	v49 = clt_r(v47, v34);
	v50 = bic_r(v2, v49);
	return bsl_r(v50, v47, v34);
}

/// `tape_number`, called.
#[inline(never)]
unsafe fn b21_tape_number(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v11: R<8>;
	let mut v18: u32;
	let mut v24: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<8>;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v48: u32;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<16>;
	let mut v58: R<8>;
	let mut v61: R<8>;
	let mut v66: u32;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<8>;
	let mut v86: u32;
	let mut v84: u32;
	let mut v95: u32;
	let mut v93: u32;
	let mut v96: R<8>;
	let mut v97: u64;
	let mut v99: R<16>;
	let mut v112: R<8>;
	let mut v113: R<16>;
	let mut v101: R<16>;
	let mut v103: u64;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v108: R<16>;
	let mut v122: R<8>;
	let mut v123: R<16>;
	let mut v116: R<16>;
	let mut v118: R<8>;
	let mut v133: u32;
	let mut v131: u32;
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
	let mut v155: u64;
	let mut v157: R<16>;
	let mut v160: R<8>;
	let mut v171: R<16>;
	let mut v162: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: u64;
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
	let mut v275: R<8>;
	let mut v285: u32;
	let mut v283: u32;
	let mut v287: u32;
	let mut v290: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v296: R<16>;
	let mut v298: R<16>;
	let mut v330: R<8>;
	let mut v331: R<16>;
	let mut v301: R<8>;
	let mut v303: R<8>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v312: R<16>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: u64;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v341: u32;
	let mut v339: u32;
	let mut v345: R<8>;
	'b5: {
		v11 = k;
		v18 = 0u32;
		v24 = 0u64;
		v33 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v11)] as *const u8, (v33 as u64) as *mut u8, 152); }
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v36 = v33.wrapping_add(16u64);
		v37 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v42 = (((v36.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = mul_r(v37, splat(v42 as u32));
		v48 = (((v36.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v49 = add_r(v43, splat(v48 as u32));
		v50 = and_r(a1, splat(1023u32 as u32));
		v51 = cat_w(v49, R([vdupq_n_u32(0); 8]));
		v58 = lda_u8(add64(splat64(v35 as u64), add64(v51, cat_w(v50, R([vdupq_n_u32(0); 8])))), v11);
		v61 = lo::<8, 16>(and_r(cat_w(v58, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)));
		v66 = (((v36.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v68 = clt_r(v61, splat(v66 as u32));
		v69 = and_r(v11, v68);
		v70 = bic_r(v11, v69);
		v71 = any(&v70);
		if v71 {
			'b6: {
				v74 = false;
				if v74 {
					v86 = 16u32;
					break 'b6;
				} else {
					v84 = (((v36.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v86 = v84;
					break 'b6;
				}
			}
			'b9: {
				if v74 {
					v95 = 16u32;
					break 'b9;
				} else {
					v93 = (((v36.wrapping_add((((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = v93;
					break 'b9;
				}
			}
			'b12: {
				v96 = mul_r(v37, splat(4u32 as u32));
				v97 = (v95 as u64);
				v99 = add64(splat64(v97 as u64), cat_w(v96, R([vdupq_n_u32(0); 8])));
				if v71 {
					v112 = ld_u32((0u64.wrapping_add((v97 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v96), 1);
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
				v106 = add_r(v96, splat(4u32 as u32));
				v108 = add64(splat64(v97 as u64), cat_w(v106, R([vdupq_n_u32(0); 8])));
				if v71 {
					v122 = ld_u32((0u64.wrapping_add((v97 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v106), 1);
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
					v133 = 16u32;
					break 'b18;
				} else {
					v131 = (((v36.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v133 = v131;
					break 'b18;
				}
			}
			'b23: {
				v136 = sub_r(splat(v133.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v96);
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
						v155 = (v86 as u64);
						v157 = add64(splat64(v155 as u64), cat_w(v154, R([vdupq_n_u32(0); 8])));
						if v146 {
							if v146 {
								v180 = ld_u16((0u64.wrapping_add((v155 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v145, v154), 1);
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
				v167 = (v86 as u64);
				v169 = add64(splat64(v167 as u64), cat_w(v166, R([vdupq_n_u32(0); 8])));
				if v71 {
					if v71 {
						v199 = ld_u16((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v166), 1);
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
							v235 = ld_u64((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v219, v230), 1);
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
								v275 = bsl_r(v219, add_r(v204, splat(8u32 as u32)), v204);
								(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v219, v275, v229, v230, v236, v237, v238, v264, v269, v271);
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
						v285 = 16u32;
						break 'b42;
					} else {
						v283 = (((v36.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v285 = v283;
						break 'b42;
					}
				}
				'b47: {
					v287 = (v285.wrapping_shr(16u32 as u32) & 15u32);
					v290 = add_r(v105, mul_r(splat(2u32 as u32), sub_r(v140, splat(1u32 as u32))));
					v292 = clt_r(v290, v118);
					v293 = bic_r(v70, v292);
					v294 = bsl_r(v293, v118, v290);
					v296 = add64(splat64(v167 as u64), cat_w(v294, R([vdupq_n_u32(0); 8])));
					if v71 {
						if v71 {
							v330 = ld_u16((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v294), 1);
							v331 = cat_w(v330, R([vdupq_n_u32(0); 8]));
							v298 = v331;
							break 'b47;
						} else {
							v298 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v298 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v301 = add_r(v188, (lo::<8, 16>(and_r(v298, splat64(65535u64 as u64)))));
					v303 = add_r(v301, mul_r(v215, splat(v287 as u32)));
					v305 = clt_r(v303, v118);
					v306 = bic_r(v70, v305);
					v307 = bsl_r(v306, v118, v303);
					v312 = ld_u64((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v307), 1);
					v314 = splat(if ((v287 >= 8u32)) { u32::MAX } else { 0 });
					v315 = bic_r(v70, v314);
					v316 = (!0u64);
					v323 = lo::<8, 16>(and_r(v312, bsl_w(v315, splat64(1u64.wrapping_shl(((v287.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v316 as u64))));
					v324 = sub_r(v61, splat(v66 as u32));
					if v74 {
						v341 = 16u32;
						break 'b50;
					} else {
						v339 = (((v36.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v341 = v339;
						break 'b50;
					}
				}
				v345 = bsl_r(v70, add_r(add_r(splat(v66 as u32), mul_r(v324, splat(v341 as u32))), v323), v61);
				v77 = v345;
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
unsafe fn b22_tape_parent(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v4: R<8>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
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
	let mut v72: R<16>;
	let mut v73: R<16>;
	let mut v74: R<16>;
	let mut v39: R<8>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v44: R<16>;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: bool;
	let mut v75: bool;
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
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: bool;
	let mut v107: R<16>;
	let mut v108: R<16>;
	let mut v109: R<16>;
	let mut v112: R<16>;
	let mut v113: R<16>;
	let mut v118: R<16>;
	let mut v115: R<16>;
	let mut v116: R<16>;
	let mut v110: R<16>;
	let mut v119: R<16>;
	let mut v122: R<8>;
	let mut v123: R<8>;
	let mut v125: R<16>;
	let mut v126: R<8>;
	let mut v127: R<8>;
	let mut v128: bool;
	let mut v131: R<8>;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: R<16>;
	let mut v137: R<8>;
	let mut v138: R<8>;
	let mut v139: bool;
	let mut v142: R<8>;
	let mut v145: R<8>;
	let mut v146: R<8>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v158: R<16>;
	'b5: {
		v4 = k;
		v10 = 0u64;
		v12 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v4)] as *const u8, (v12 as u64) as *mut u8, 152); }
		v14 = (((v12 as u64)) as *const u64).read_unaligned();
		v15 = v12.wrapping_add(16u64);
		v16 = (cx.fp as u64 + 8);
		v17 = (((v16 as u64)) as *const u64).read_unaligned();
		v19 = ceq_r(a1, splat(0u32 as u32));
		v20 = and_r(v4, v19);
		v21 = (4294967295u32 as u64);
		v22 = bic_r(v4, v20);
		v23 = any(&v22);
		if v23 {
			v25 = sub_r(a1, splat(1u32 as u32));
			v26 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, v14, v15, v17, 0u32, v25);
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
					(v70, v71, v72, v73, v74) = (v4, v67, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				} else {
					(v70, v71, v72, v73, v74) = (v4, v44, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				}
			} else {
				(v70, v71, v72, v73, v74) = (v4, v32, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
				break 'b5;
			}
		} else {
			(v70, v71, v72, v73, v74) = (v4, splat64(v21 as u64), splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v75 = any(&v70);
			if v75 {
				v79 = 1u64.wrapping_shl(32u64 as u32);
				v82 = ne64(and_r(v71, splat64(v79 as u64)), splat64(0u64 as u64));
				v83 = and_r(v70, v82);
				v84 = any(&v83);
				if v84 {
					'b17: {
						v87 = lo::<8, 16>(v71);
						v89 = ceq_r(v87, splat(0u32 as u32));
						v90 = and_r(v83, v89);
						v91 = bsl_w(v90, splat64(v21 as u64), v72);
						v92 = bic_r(v83, v90);
						v93 = any(&v92);
						if v93 {
							'b18: {
								v96 = sub_r(v87, splat(1u32 as u32));
								v98 = splat(if ((v14 == v14)) { u32::MAX } else { 0 });
								v99 = bic_r(v92, v98);
								v101 = splat(if ((v15 == v15)) { u32::MAX } else { 0 });
								v102 = bic_r(v92, v101);
								v103 = orr_r(v99, v102);
								v104 = any(&v103);
								if v104 {
									v112 = b25_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v92, v14, v15, v17, 0u32, v96);
									v113 = bsl_w(v92, v112, v73);
									v118 = v113;
									break 'b18;
								} else {
									v115 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v92, v14, v15, v17, 0u32, v96);
									v116 = bsl_w(v92, v115, v73);
									v118 = v116;
									break 'b18;
								}
							}
							v119 = bsl_w(v92, v118, v74);
							v122 = eq64(and_r(v119, splat64(1u64 as u64)), splat64(0u64 as u64));
							v123 = and_r(v92, v122);
							v125 = bsl_w(v123, cat_w(v96, R([vdupq_n_u32(0); 8])), v91);
							v126 = orr_r(v90, v123);
							v127 = bic_r(v92, v126);
							v128 = any(&v127);
							if v128 {
								v131 = lo::<8, 16>(shr64(v119, (2u64 as u32) % 64));
								v134 = cge_r(sub_r(v131, splat(1u32 as u32)), v87);
								v135 = and_r(v127, v134);
								v136 = bsl_w(v135, splat64(v21 as u64), v125);
								v137 = orr_r(v126, v135);
								v138 = bic_r(v127, v137);
								v139 = any(&v138);
								if v139 {
									v142 = sub_r(v87, v131);
									v145 = ne64(and_r(v119, splat64(2u64 as u64)), splat64(0u64 as u64));
									v146 = and_r(v138, v145);
									v147 = cat_w(v142, R([vdupq_n_u32(0); 8]));
									v148 = bsl_w(v146, v147, v136);
									v149 = orr_r(v137, v146);
									v150 = bic_r(v138, v149);
									v152 = ceq_r(v142, splat(0u32 as u32));
									v153 = and_r(v150, v152);
									v154 = bsl_w(v153, splat64(v21 as u64), v148);
									v155 = orr_r(v149, v153);
									v156 = bic_r(v150, v155);
									v158 = bsl_w(v156, orr_r(splat64(v79 as u64), v147), v154);
									(v107, v108, v109) = (v158, v118, v119);
									break 'b17;
								} else {
									(v107, v108, v109) = (v136, v118, v119);
									break 'b17;
								}
							} else {
								(v107, v108, v109) = (v125, v118, v119);
								break 'b17;
							}
						} else {
							(v107, v108, v109) = (v91, v73, v74);
							break 'b17;
						}
					}
					v110 = bsl_w(v83, v107, v71);
					(v70, v71, v72, v73, v74) = (v83, v110, v107, v108, v109);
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
unsafe fn b24_clif_f16_get(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<8>) -> R<16> {
	let mut v10: R<8>;
	let mut v18: u32;
	let mut v27: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v48: u32;
	let mut v49: R<8>;
	let mut v54: u32;
	let mut v55: R<8>;
	let mut v74: R<8>;
	let mut v63: u32;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: u32;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: u64;
	let mut v83: u64;
	let mut v85: R<8>;
	let mut v86: R<16>;
	let mut v93: R<16>;
	let mut v96: R<16>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v110: u32;
	let mut v108: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: bool;
	let mut v122: R<16>;
	let mut v112: R<8>;
	let mut v132: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v134: bool;
	let mut v136: bool;
	let mut v145: u32;
	let mut v143: u32;
	let mut v146: R<8>;
	let mut v147: u64;
	let mut v149: R<16>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v151: R<16>;
	let mut v153: u64;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v158: R<16>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v166: R<16>;
	let mut v168: R<8>;
	let mut v170: bool;
	let mut v185: u32;
	let mut v183: u32;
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
	let mut v207: u64;
	let mut v209: R<16>;
	let mut v212: R<8>;
	let mut v223: R<16>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: u64;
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
	let mut v327: R<8>;
	let mut v337: u32;
	let mut v335: u32;
	let mut v341: u32;
	let mut v344: R<8>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v350: R<16>;
	let mut v352: R<16>;
	let mut v381: R<8>;
	let mut v382: R<16>;
	let mut v355: R<8>;
	let mut v357: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v361: R<8>;
	let mut v366: R<16>;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v375: R<16>;
	'b3: {
		v10 = k;
		v18 = 0u32;
		v27 = 0u64;
		v38 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v41 = (v38.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v42 = 1u32.wrapping_add(a3);
		v43 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v48 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v49 = mul_r(v43, splat(v48 as u32));
		v54 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v55 = add_r(v49, splat(v54 as u32));
		if ((v42 == 0u32)) {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v63 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v65 = sub_r(splat(v63 as u32), R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v67 = clt_r(v65, splat(1024u32 as u32));
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(1024u32 as u32), v65);
				v71 = 20u32.wrapping_add(4u32.wrapping_mul(v42));
				if ((v71 == 12u32)) {
					v110 = 16u32;
					break 'b8;
				} else {
					v108 = (((a1.wrapping_add((((v71.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = v108;
					break 'b8;
				}
			}
			v112 = add_r(v55, mul_r(v69, splat(v110 as u32)));
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v76 = splat(if ((v41 >= 8u32)) { u32::MAX } else { 0 });
		v77 = bic_r(v10, v76);
		v78 = (!0u64);
		v83 = if any(&v77) { 1u64.wrapping_shl(((v41.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v78 };
		v85 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v41 as u32));
		v86 = cat_w(v74, R([vdupq_n_u32(0); 8]));
		v93 = lda_u64(add64(splat64(a0 as u64), add64(v86, cat_w(v85, R([vdupq_n_u32(0); 8])))), v10);
		v96 = and_r(v93, splat64(v83 as u64));
		v98 = eq64(v96, splat64(v83 as u64));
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
					v132 = 16u32;
					break 'b12;
				} else {
					v130 = (((a1.wrapping_add((((v116.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = 60u32.wrapping_add(v115);
				v134 = (v133 == 12u32);
				v136 = v134;
				if v136 {
					v145 = 16u32;
					break 'b15;
				} else {
					v143 = (((a1.wrapping_add((((v133.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(4u32 as u32));
				v147 = (v145 as u64);
				v149 = add64(splat64(v147 as u64), cat_w(v146, R([vdupq_n_u32(0); 8])));
				if v101 {
					v162 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v146), 1);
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
				v156 = add_r(v146, splat(4u32 as u32));
				v158 = add64(splat64(v147 as u64), cat_w(v156, R([vdupq_n_u32(0); 8])));
				if v101 {
					v174 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v156), 1);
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
					v185 = 16u32;
					break 'b24;
				} else {
					v183 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v188 = sub_r(splat(v185.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v146);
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
						v207 = (v132 as u64);
						v209 = add64(splat64(v207 as u64), cat_w(v206, R([vdupq_n_u32(0); 8])));
						if v198 {
							if v198 {
								v232 = ld_u16((0u64.wrapping_add((v207 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v206), 1);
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
				v219 = (v132 as u64);
				v221 = add64(splat64(v219 as u64), cat_w(v218, R([vdupq_n_u32(0); 8])));
				if v101 {
					if v101 {
						v251 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v218), 1);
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
							v287 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v271, v282), 1);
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
								v327 = bsl_r(v271, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v271, v327, v281, v282, v288, v289, v290, v316, v321, v323);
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
						v337 = 16u32;
						break 'b48;
					} else {
						v335 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v337 = v335;
						break 'b48;
					}
				}
				'b53: {
					v341 = (v337.wrapping_shr(((v115.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v344 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v346 = clt_r(v344, v168);
					v347 = bic_r(v99, v346);
					v348 = bsl_r(v347, v168, v344);
					v350 = add64(splat64(v219 as u64), cat_w(v348, R([vdupq_n_u32(0); 8])));
					if v101 {
						if v101 {
							v381 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v348), 1);
							v382 = cat_w(v381, R([vdupq_n_u32(0); 8]));
							v352 = v382;
							break 'b53;
						} else {
							v352 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v352 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v355 = add_r(v240, (lo::<8, 16>(and_r(v352, splat64(65535u64 as u64)))));
				v357 = add_r(v355, mul_r(v267, splat(v341 as u32)));
				v359 = clt_r(v357, v168);
				v360 = bic_r(v99, v359);
				v361 = bsl_r(v360, v168, v357);
				v366 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v361), 1);
				v368 = splat(if ((v341 >= 8u32)) { u32::MAX } else { 0 });
				v369 = bic_r(v99, v368);
				v375 = and_r(v366, bsl_w(v369, splat64(1u64.wrapping_shl(((v341.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v78 as u64)));
				v122 = v375;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	return bsl_w(v100, v96, v122);
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe fn b25_clif_f16_get(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<8>) -> R<16> {
	let mut v10: R<8>;
	let mut v18: u32;
	let mut v27: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v48: u32;
	let mut v49: R<8>;
	let mut v54: u32;
	let mut v55: R<8>;
	let mut v74: R<8>;
	let mut v63: u32;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: u32;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: u64;
	let mut v83: u64;
	let mut v85: R<8>;
	let mut v86: R<16>;
	let mut v93: R<16>;
	let mut v96: R<16>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v110: u32;
	let mut v108: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: bool;
	let mut v122: R<16>;
	let mut v112: R<8>;
	let mut v132: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v134: bool;
	let mut v136: bool;
	let mut v145: u32;
	let mut v143: u32;
	let mut v146: R<8>;
	let mut v147: u64;
	let mut v149: R<16>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v151: R<16>;
	let mut v153: u64;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v158: R<16>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v166: R<16>;
	let mut v168: R<8>;
	let mut v170: bool;
	let mut v185: u32;
	let mut v183: u32;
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
	let mut v207: u64;
	let mut v209: R<16>;
	let mut v212: R<8>;
	let mut v223: R<16>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: u64;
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
	let mut v327: R<8>;
	let mut v337: u32;
	let mut v335: u32;
	let mut v341: u32;
	let mut v344: R<8>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v350: R<16>;
	let mut v352: R<16>;
	let mut v381: R<8>;
	let mut v382: R<16>;
	let mut v355: R<8>;
	let mut v357: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v361: R<8>;
	let mut v366: R<16>;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v375: R<16>;
	'b3: {
		v10 = k;
		v18 = 0u32;
		v27 = 0u64;
		v38 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v41 = (v38.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v42 = 1u32.wrapping_add(a3);
		v43 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v48 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v49 = mul_r(v43, splat(v48 as u32));
		v54 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v55 = add_r(v49, splat(v54 as u32));
		if ((v42 == 0u32)) {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v63 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v65 = sub_r(splat(v63 as u32), R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v67 = clt_r(v65, splat(1024u32 as u32));
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(1024u32 as u32), v65);
				v71 = 20u32.wrapping_add(4u32.wrapping_mul(v42));
				if ((v71 == 12u32)) {
					v110 = 16u32;
					break 'b8;
				} else {
					v108 = (((a1.wrapping_add((((v71.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = v108;
					break 'b8;
				}
			}
			v112 = add_r(v55, mul_r(v69, splat(v110 as u32)));
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v76 = splat(if ((v41 >= 8u32)) { u32::MAX } else { 0 });
		v77 = bic_r(v10, v76);
		v78 = (!0u64);
		v83 = if any(&v77) { 1u64.wrapping_shl(((v41.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v78 };
		v85 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v41 as u32));
		v86 = cat_w(v74, R([vdupq_n_u32(0); 8]));
		v93 = lda_u64(add64(splat64(a0 as u64), add64(v86, cat_w(v85, R([vdupq_n_u32(0); 8])))), v10);
		v96 = and_r(v93, splat64(v83 as u64));
		v98 = eq64(v96, splat64(v83 as u64));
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
					v132 = 16u32;
					break 'b12;
				} else {
					v130 = (((a1.wrapping_add((((v116.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = 60u32.wrapping_add(v115);
				v134 = (v133 == 12u32);
				v136 = v134;
				if v136 {
					v145 = 16u32;
					break 'b15;
				} else {
					v143 = (((a1.wrapping_add((((v133.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(4u32 as u32));
				v147 = (v145 as u64);
				v149 = add64(splat64(v147 as u64), cat_w(v146, R([vdupq_n_u32(0); 8])));
				if v101 {
					v162 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v146), 1);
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
				v156 = add_r(v146, splat(4u32 as u32));
				v158 = add64(splat64(v147 as u64), cat_w(v156, R([vdupq_n_u32(0); 8])));
				if v101 {
					v174 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v156), 1);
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
					v185 = 16u32;
					break 'b24;
				} else {
					v183 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v188 = sub_r(splat(v185.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v146);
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
						v207 = (v132 as u64);
						v209 = add64(splat64(v207 as u64), cat_w(v206, R([vdupq_n_u32(0); 8])));
						if v198 {
							if v198 {
								v232 = ld_u16((0u64.wrapping_add((v207 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v206), 1);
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
				v219 = (v132 as u64);
				v221 = add64(splat64(v219 as u64), cat_w(v218, R([vdupq_n_u32(0); 8])));
				if v101 {
					if v101 {
						v251 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v218), 1);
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
							v287 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v271, v282), 1);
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
								v327 = bsl_r(v271, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v271, v327, v281, v282, v288, v289, v290, v316, v321, v323);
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
						v337 = 16u32;
						break 'b48;
					} else {
						v335 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v337 = v335;
						break 'b48;
					}
				}
				'b53: {
					v341 = (v337.wrapping_shr(((v115.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v344 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v346 = clt_r(v344, v168);
					v347 = bic_r(v99, v346);
					v348 = bsl_r(v347, v168, v344);
					v350 = add64(splat64(v219 as u64), cat_w(v348, R([vdupq_n_u32(0); 8])));
					if v101 {
						if v101 {
							v381 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v348), 1);
							v382 = cat_w(v381, R([vdupq_n_u32(0); 8]));
							v352 = v382;
							break 'b53;
						} else {
							v352 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v352 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v355 = add_r(v240, (lo::<8, 16>(and_r(v352, splat64(65535u64 as u64)))));
				v357 = add_r(v355, mul_r(v267, splat(v341 as u32)));
				v359 = clt_r(v357, v168);
				v360 = bic_r(v99, v359);
				v361 = bsl_r(v360, v168, v357);
				v366 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v361), 1);
				v368 = splat(if ((v341 >= 8u32)) { u32::MAX } else { 0 });
				v369 = bic_r(v99, v368);
				v375 = and_r(v366, bsl_w(v369, splat64(1u64.wrapping_shl(((v341.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v78 as u64)));
				v122 = v375;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	return bsl_w(v100, v96, v122);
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
	let mut v452: R<8>;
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
	let mut v464: R<8>;
	let mut v280: R<8>;
	let mut v465: R<16>;
	let mut v470: R<8>;
	let mut v471: bool;
	let mut v473: R<8>;
	let mut v487: R<8>;
	let mut v488: R<8>;
	let mut v489: R<8>;
	let mut v283: R<16>;
	let mut v285: bool;
	let mut v478: R<8>;
	let mut v490: bool;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: bool;
	let mut v481: u32;
	let mut v497: R<8>;
	let mut v498: R<8>;
	let mut v499: bool;
	let mut v492: R<8>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u32;
	let mut v303: R<16>;
	let mut v304: R<8>;
	let mut v307: R<8>;
	let mut v308: R<16>;
	let mut v502: R<8>;
	let mut v503: R<16>;
	let mut v493: R<8>;
	let mut v494: bool;
	let mut v309: R<8>;
	let mut v506: R<8>;
	let mut v507: R<8>;
	let mut v508: R<8>;
	let mut v514: R<8>;
	let mut v312: R<16>;
	let mut v314: bool;
	let mut v509: u32;
	let mut v510: u32;
	let mut v511: u32;
	let mut v515: R<8>;
	let mut v516: bool;
	let mut v750: u32;
	let mut v755: i32;
	let mut v461: bool;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: bool;
	let mut v521: bool;
	let mut v727: R<8>;
	let mut v732: R<8>;
	let mut v733: R<8>;
	let mut v783: R<8>;
	let mut v326: u64;
	let mut v327: u64;
	let mut v329: u32;
	let mut v332: R<16>;
	let mut v333: R<8>;
	let mut v336: R<8>;
	let mut v337: R<16>;
	let mut v526: u32;
	let mut v527: u32;
	let mut v528: u32;
	let mut v532: R<8>;
	let mut v737: R<8>;
	let mut v740: R<16>;
	let mut v741: R<16>;
	let mut v745: R<8>;
	let mut v747: R<8>;
	let mut v748: bool;
	let mut v786: u32;
	let mut v338: R<8>;
	let mut v536: R<8>;
	let mut v539: R<8>;
	let mut v543: R<8>;
	let mut v544: R<8>;
	let mut v533: R<8>;
	let mut v534: bool;
	let mut v762: R<8>;
	let mut v341: R<16>;
	let mut v343: bool;
	let mut v545: bool;
	let mut v548: R<8>;
	let mut v551: R<8>;
	let mut v717: R<8>;
	let mut v765: u32;
	let mut v766: bool;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<8>;
	let mut v350: R<8>;
	let mut v351: bool;
	let mut v705: R<16>;
	let mut v708: R<16>;
	let mut v710: R<8>;
	let mut v711: R<8>;
	let mut v555: u32;
	let mut v556: u32;
	let mut v557: R<16>;
	let mut v558: R<8>;
	let mut v561: R<8>;
	let mut v562: R<8>;
	let mut v563: R<8>;
	let mut v564: R<8>;
	let mut v569: R<8>;
	let mut v720: u32;
	let mut v769: u32;
	let mut v772: R<8>;
	let mut v775: R<8>;
	let mut v355: u64;
	let mut v356: u64;
	let mut v358: u32;
	let mut v361: R<16>;
	let mut v362: R<8>;
	let mut v365: R<8>;
	let mut v366: R<16>;
	let mut v573: R<8>;
	let mut v575: R<8>;
	let mut v777: i32;
	let mut v367: R<8>;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v581: R<8>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v588: R<8>;
	let mut v370: R<16>;
	let mut v372: bool;
	let mut v589: bool;
	let mut v616: R<8>;
	let mut v617: R<8>;
	let mut v618: R<8>;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v625: R<8>;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<8>;
	let mut v379: R<8>;
	let mut v380: bool;
	let mut v595: R<8>;
	let mut v596: R<8>;
	let mut v597: bool;
	let mut v591: R<8>;
	let mut v626: bool;
	let mut v653: R<8>;
	let mut v655: R<8>;
	let mut v657: R<8>;
	let mut v659: R<8>;
	let mut v660: R<8>;
	let mut v661: R<8>;
	let mut v662: R<8>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v387: u32;
	let mut v390: R<16>;
	let mut v391: R<8>;
	let mut v394: R<8>;
	let mut v395: R<16>;
	let mut v600: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v609: bool;
	let mut v592: R<8>;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v634: bool;
	let mut v628: R<8>;
	let mut v663: bool;
	let mut v396: R<8>;
	let mut v612: R<8>;
	let mut v613: R<8>;
	let mut v637: R<8>;
	let mut v640: R<8>;
	let mut v641: R<8>;
	let mut v642: R<8>;
	let mut v643: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v646: bool;
	let mut v629: R<8>;
	let mut v669: R<8>;
	let mut v672: R<8>;
	let mut v673: R<8>;
	let mut v674: bool;
	let mut v665: R<8>;
	let mut v399: R<16>;
	let mut v401: bool;
	let mut v649: R<8>;
	let mut v650: R<8>;
	let mut v677: R<16>;
	let mut v680: R<16>;
	let mut v681: R<8>;
	let mut v684: R<8>;
	let mut v685: R<8>;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v688: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v693: R<8>;
	let mut v694: R<8>;
	let mut v695: R<8>;
	let mut v696: R<8>;
	let mut v697: R<8>;
	let mut v698: bool;
	let mut v666: R<8>;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<8>;
	let mut v408: R<8>;
	let mut v409: bool;
	let mut v702: R<8>;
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
	v94 = (cx.fp as u64 + 11776);
	v95 = (cx.fp as u64 + 42240);
	(((v95 as u64)) as *mut u64).write_unaligned(v14);
	v97 = (cx.fp as u64 + 42248);
	(((v97 as u64)) as *mut u64).write_unaligned(v15);
	v99 = (cx.fp as u64 + 42256);
	(((v99 as u64)) as *mut u64).write_unaligned(v16);
	v101 = (cx.fp as u64 + 42264);
	(((v101 as u64)) as *mut u64).write_unaligned(v17);
	v103 = (cx.fp as u64 + 42272);
	(((v103 as u64)) as *mut u64).write_unaligned(v18);
	v105 = (cx.fp as u64 + 42280);
	(((v105 as u64)) as *mut u64).write_unaligned(v19);
	v107 = (cx.fp as u64 + 42288);
	(((v107 as u64)) as *mut u64).write_unaligned(v20);
	v109 = (cx.fp as u64 + 42296);
	(((v109 as u64)) as *mut u64).write_unaligned(v21);
	v111 = (cx.fp as u64 + 42304);
	(((v111 as u64)) as *mut u64).write_unaligned(v22);
	v113 = (cx.fp as u64 + 44544);
	{ let f = [(v95 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v113 as u64) as *mut u8, 72); }
	v115 = (cx.fp as u64 + 16896);
	{ let f = [(v113 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v115 as u64) as *mut u8, 72); }
	v117 = (cx.fp as u64 + 39936);
	{ let f = [(v115 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v117 as u64) as *mut u8, 72); }
	v119 = (cx.fp as u64 + 42752);
	{ let f = [(v117 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v119 as u64) as *mut u8, 72); }
	v121 = (cx.fp as u64 + 42824);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v121 as u64)) as *mut u64).write_unaligned(v10.wrapping_add(((((v124 & ((!63u64)))) as u64))));
	v130 = (cx.fp as u64 + 45568);
	{ let f = [(v119 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v130 as u64) as *mut u8, 80); }
	v132 = (cx.fp as u64 + 14336);
	{ let f = [(v130 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v132 as u64) as *mut u8, 80); }
	{ let f = [(v132 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v94 as u64) as *mut u8, 80); }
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
				v147 = fla(cx.fp as u64 + 24320, 152);
				v148 = fla(cx.fp as u64 + 44544, 152);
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
			{ let i = words8(iota(0)); stj_u64(v9, add64(v202, cat_w(v203, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v207 = fla(cx.fp as u64 + 44552, 152);
			v209 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			{ let i = words8(iota(0)); stj_u64(v9, splat64(v209 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
			v213 = fla(cx.fp as u64 + 49664, 152);
			cpyb((cx.fp as u64 + 49664), (cx.fp as u64 + 44544), &v9, 152);
			v215 = fla(cx.fp as u64 + 29184, 152);
			cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 49664), &v9, 152);
			cpyb((cx.fp as u64 + 24320), (cx.fp as u64 + 29184), &v9, 152);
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
							(v451, v452, v453) = (v440, splat(0u32 as u32), splat(if v56 { u32::MAX } else { 0 }));
							'l41: loop {
								'b48: {
									v454 = any(&v451);
									if v454 {
										(v463, v464) = (v451, splat(0u32 as u32));
										'l47: loop {
											v465 = fla(cx.fp as u64 + 35328, 32);
											sta_u32(add64(v465, mul64(cat_w(v464, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v463, splat(0u32 as u32));
											v470 = bic_r(v463, v439);
											v471 = any(&v470);
											if v471 {
												v478 = bsl_r(v470, add_r(v464, splat(1u32 as u32)), v464);
												if v471 {
													v481 = (words8(v478)[first(&v470)] as u32);
													if ((v481 < 8u32)) {
														(v463, v464) = (v470, v478);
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
								(v487, v488, v489) = (v473, splat(0u32 as u32), v453);
								'l53: loop {
									'b66: {
										v490 = any(&v487);
										if v490 {
											v497 = clt_r(v488, v448);
											v498 = and_r(v487, v497);
											v499 = any(&v498);
											if v499 {
												'b75: {
													v502 = add_r(v435, v488);
													v503 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v498, v147, v502);
													if v499 {
														(v506, v507, v508) = (v498, splat(0u32 as u32), v489);
														'l74: loop {
															v509 = (words8(v452)[first(&v506)] as u32);
															v510 = (words8(v507)[first(&v506)] as u32);
															v511 = v509.wrapping_add(v510);
															if ((v511 >= v60)) {
																v514 = v508;
																break 'b75;
															} else {
																'b99: {
																	v521 = any(&v506);
																	if v521 {
																		'b106: {
																			v526 = (((v11.wrapping_add((((v511 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v527 = (v526 & 255u32);
																			v528 = v526.wrapping_shr(8u32 as u32);
																			if ((v527 == 1u32)) {
																				v536 = lda_u16(v503, v506);
																				v539 = bsl_r(v506, ceq_r(v536, splat(v528 as u32)), v508);
																				(v543, v544) = (v506, v539);
																				break 'b106;
																			} else {
																				if ((v527 == 2u32)) {
																					v548 = lda_u16(add64(v503, splat64(2u64 as u64)), v506);
																					v551 = bsl_r(v506, ceq_r(v548, splat(v528 as u32)), v508);
																					(v543, v544) = (v506, v551);
																					break 'b106;
																				} else {
																					if ((v527 == 3u32)) {
																						v555 = (v528 & 255u32);
																						v556 = v528.wrapping_shr(8u32 as u32);
																						v557 = add64(v503, splat64(4u64 as u64));
																						v558 = lda_u8(v557, v506);
																						v561 = ceq_r(and_r(v558, splat(v555 as u32)), splat(v555 as u32));
																						v562 = v561;
																						v563 = and_r(v506, v562);
																						v564 = lda_u8(v557, v563);
																						v569 = bsl_r(v506, and_r(v561, ceq_r(and_r(v564, splat(v556 as u32)), splat(0u32 as u32))), v508);
																						(v543, v544) = (v506, v569);
																						break 'b106;
																					} else {
																						if ((v527 == 18u32)) {
																							v573 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																							v575 = bsl_r(v506, cne_r(v573, splat(4294967295u32 as u32)), v508);
																							(v543, v544) = (v506, v575);
																							break 'b106;
																						} else {
																							if ((v527 == 22u32)) {
																								v579 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																								v580 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																								v581 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502, v580);
																								(v585, v586, v587, v588) = (v506, v581, v579, v28);
																								'l137: loop {
																									'b151: {
																										v589 = any(&v585);
																										if v589 {
																											v595 = cne_r(v586, splat(4294967295u32 as u32));
																											v596 = and_r(v585, v595);
																											v597 = any(&v596);
																											if v597 {
																												v600 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v596, v147, v586);
																												v603 = cne_r(and_r(v600, splat(1u32 as u32)), splat(0u32 as u32));
																												v604 = and_r(v596, v603);
																												v605 = bsl_r(v604, splat(if true { u32::MAX } else { 0 }), v587);
																												v606 = orr_r(v588, v604);
																												v607 = bic_r(v596, v606);
																												v608 = bic_r(v607, v439);
																												v609 = any(&v608);
																												if v609 {
																													v612 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v608, v147, v586, v580);
																													v613 = bsl_r(v608, v612, v586);
																													(v585, v586, v587, v588) = (v608, v613, v605, v606);
																													continue 'l137;
																												} else {
																													v591 = v605;
																													break 'b151;
																												}
																											} else {
																												v591 = v587;
																												break 'b151;
																											}
																										} else {
																											v591 = v587;
																											break 'b151;
																										}
																									}
																									v592 = bic_r(v506, v439);
																									(v543, v544) = (v592, v591);
																									break 'b106;
																								}
																							} else {
																								if ((v527 == 21u32)) {
																									v616 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																									v617 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																									v618 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																									(v622, v623, v624, v625) = (v506, v618, v616, v28);
																									'l144: loop {
																										'b160: {
																											v626 = any(&v622);
																											if v626 {
																												v632 = cne_r(v623, splat(4294967295u32 as u32));
																												v633 = and_r(v622, v632);
																												v634 = any(&v633);
																												if v634 {
																													v637 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v633, v147, v623);
																													v640 = cne_r(and_r(v637, splat(1u32 as u32)), splat(0u32 as u32));
																													v641 = and_r(v633, v640);
																													v642 = bsl_r(v641, splat(if true { u32::MAX } else { 0 }), v624);
																													v643 = orr_r(v625, v641);
																													v644 = bic_r(v633, v643);
																													v645 = bic_r(v644, v439);
																													v646 = any(&v645);
																													if v646 {
																														v649 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v645, v147, v623, v617);
																														v650 = bsl_r(v645, v649, v623);
																														(v622, v623, v624, v625) = (v645, v650, v642, v643);
																														continue 'l144;
																													} else {
																														v628 = v642;
																														break 'b160;
																													}
																												} else {
																													v628 = v624;
																													break 'b160;
																												}
																											} else {
																												v628 = v624;
																												break 'b160;
																											}
																										}
																										v629 = bic_r(v506, v439);
																										(v543, v544) = (v629, v628);
																										break 'b106;
																									}
																								} else {
																									if ((v527 == 19u32)) {
																										v653 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																										v655 = bsl_r(v506, cgt_r(v653, splat(1u32 as u32)), v508);
																										(v543, v544) = (v506, v655);
																										break 'b106;
																									} else {
																										v657 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																										(v659, v660, v661, v662) = (v506, splat(0u32 as u32), v657, v28);
																										'l154: loop {
																											'b169: {
																												v663 = any(&v659);
																												if v663 {
																													v669 = lda_u8(add64(v503, splat64(5u64 as u64)), v659);
																													v672 = clt_r(v660, v669);
																													v673 = and_r(v659, v672);
																													v674 = any(&v673);
																													if v674 {
																														v677 = add64(v503, splat64(8u64 as u64));
																														v680 = add64(v677, mul64(cat_w(v660, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																														v681 = lda_u16(v680, v673);
																														v684 = ceq_r(v681, splat(v528 as u32));
																														v685 = and_r(v673, v684);
																														v686 = bsl_r(v685, splat(if true { u32::MAX } else { 0 }), v661);
																														v687 = orr_r(v662, v685);
																														v688 = bic_r(v673, v687);
																														v689 = bic_r(v688, v439);
																														v690 = lda_u16(v680, v689);
																														v693 = cgt_r(v690, splat(v528 as u32));
																														v694 = and_r(v689, v693);
																														v695 = orr_r(v687, v694);
																														v696 = bic_r(v673, v695);
																														v697 = bic_r(v696, v439);
																														v698 = any(&v697);
																														if v698 {
																															v702 = bsl_r(v697, add_r(v660, splat(1u32 as u32)), v660);
																															(v659, v660, v661, v662) = (v697, v702, v686, v695);
																															continue 'l154;
																														} else {
																															v665 = v686;
																															break 'b169;
																														}
																													} else {
																														v665 = v661;
																														break 'b169;
																													}
																												} else {
																													v665 = v661;
																													break 'b169;
																												}
																											}
																											v666 = bic_r(v506, v439);
																											(v543, v544) = (v666, v665);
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
																		v545 = any(&v543);
																		if v545 {
																			v705 = fla(cx.fp as u64 + 35328, 32);
																			v708 = add64(v705, mul64(cat_w(v507, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																			v710 = R(core::array::from_fn(|r| vshlq_u32(and_r(v544, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v488.0[r], vdupq_n_u32(31))))));
																			v711 = lda_u32(v708, v543);
																			sta_u32(v708, v543, orr_r(v711, v710));
																			v532 = v544;
																			break 'b99;
																		} else {
																			v532 = v544;
																			break 'b99;
																		}
																	} else {
																		v532 = v508;
																		break 'b99;
																	}
																}
																v533 = bic_r(v506, v439);
																v534 = any(&v533);
																if v534 {
																	v717 = bsl_r(v533, add_r(v507, splat(1u32 as u32)), v507);
																	if v534 {
																		v720 = (words8(v717)[first(&v533)] as u32);
																		if ((v720 < 8u32)) {
																			(v506, v507, v508) = (v533, v717, v532);
																			continue 'l74;
																		} else {
																			v514 = v532;
																			break 'b75;
																		}
																	} else {
																		v514 = v532;
																		break 'b75;
																	}
																} else {
																	v514 = v532;
																	break 'b75;
																}
															}
														}
													} else {
														v514 = v489;
														break 'b75;
													}
												}
												v515 = bic_r(v498, v439);
												v516 = any(&v515);
												if v516 {
													v727 = bsl_r(v515, add_r(v488, splat(1u32 as u32)), v488);
													(v487, v488, v489) = (v515, v727, v514);
													continue 'l53;
												} else {
													v492 = v514;
													break 'b66;
												}
											} else {
												v492 = v489;
												break 'b66;
											}
										} else {
											v492 = v489;
											break 'b66;
										}
									}
									'b78: {
										v493 = bic_r(v473, v439);
										v494 = any(&v493);
										if v494 {
											if v494 {
												v750 = (words8(v452)[first(&v493)] as u32);
												v755 = (words8(and_r(bsl_r(v493, splat(if ((v750.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v493)] as i32);
												if ((v755 != 0)) {
													(v732, v733) = (v493, splat(0u32 as u32));
													'l93: loop {
														v737 = add_r(add_r(mul_r(add_r(v452, v733), splat(v62 as u32)), v222), v432);
														v740 = add64(splat64(v12 as u64), mul64(cat_w(v737, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
														v741 = fla(cx.fp as u64 + 35328, 32);
														v745 = lda_u32(add64(v741, mul64(cat_w(v733, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v732);
														{ let i = words8(v737); stj_u32(v732, v745, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v747 = bic_r(v732, v439);
														v748 = any(&v747);
														if v748 {
															v762 = bsl_r(v747, add_r(v733, splat(1u32 as u32)), v733);
															if v748 {
																'b129: {
																	v765 = (words8(v762)[first(&v747)] as u32);
																	v766 = (v765 < 8u32);
																	if v766 {
																		v769 = (words8(v452)[first(&v747)] as u32);
																		v772 = bsl_r(v747, splat(if ((v769.wrapping_add(v765) < v60)) { u32::MAX } else { 0 }), splat(if v766 { u32::MAX } else { 0 }));
																		v775 = v772;
																		break 'b129;
																	} else {
																		v775 = splat(if v766 { u32::MAX } else { 0 });
																		break 'b129;
																	}
																}
																v777 = (words8(and_r(v775, splat(1)))[first(&v747)] as i32);
																if ((v777 != 0)) {
																	(v732, v733) = (v747, v762);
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
										v783 = bsl_r(v473, add_r(v452, splat(8u32 as u32)), v452);
										if v461 {
											v786 = (words8(v783)[first(&v473)] as u32);
											if ((v786 < v60)) {
												(v451, v452, v453) = (v473, v783, v492);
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
	let mut v1153: u64;
	let mut v1154: u64;
	let mut v1156: u32;
	let mut v1158: u64;
	let mut v1159: R<8>;
	let mut v1163: R<16>;
	let mut v1165: u64;
	let mut v1169: R<16>;
	let mut v1171: R<16>;
	let mut v1175: R<8>;
	let mut v1176: R<8>;
	let mut v1178: R<8>;
	let mut v1180: R<8>;
	let mut v1181: R<8>;
	let mut v1182: bool;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: R<8>;
	let mut v195: u64;
	let mut v792: R<8>;
	let mut v794: R<8>;
	let mut v795: R<8>;
	let mut v797: R<8>;
	let mut v798: R<8>;
	let mut v799: R<8>;
	let mut v800: R<8>;
	let mut v801: bool;
	let mut v196: R<8>;
	let mut v804: R<8>;
	let mut v806: R<8>;
	let mut v807: R<8>;
	let mut v808: R<8>;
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
	let mut v811: R<8>;
	let mut v812: R<8>;
	let mut v813: R<8>;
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
	let mut v814: bool;
	let mut v444: R<8>;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v251: R<8>;
	let mut v823: R<8>;
	let mut v824: R<8>;
	let mut v254: R<16>;
	let mut v256: bool;
	let mut v825: R<16>;
	let mut v830: R<8>;
	let mut v831: bool;
	let mut v833: R<8>;
	let mut v847: R<8>;
	let mut v848: R<8>;
	let mut v849: R<8>;
	let mut v451: R<8>;
	let mut v452: R<8>;
	let mut v453: R<8>;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: bool;
	let mut v838: R<8>;
	let mut v850: bool;
	let mut v454: bool;
	let mut v268: u64;
	let mut v269: u64;
	let mut v271: u32;
	let mut v274: R<16>;
	let mut v275: R<8>;
	let mut v278: R<8>;
	let mut v279: R<16>;
	let mut v841: u32;
	let mut v857: R<8>;
	let mut v858: R<8>;
	let mut v859: bool;
	let mut v852: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v280: R<8>;
	let mut v862: R<8>;
	let mut v863: R<16>;
	let mut v853: R<8>;
	let mut v854: bool;
	let mut v465: R<16>;
	let mut v470: R<8>;
	let mut v471: bool;
	let mut v473: R<8>;
	let mut v487: R<8>;
	let mut v488: R<8>;
	let mut v489: R<8>;
	let mut v283: R<16>;
	let mut v285: bool;
	let mut v866: R<8>;
	let mut v867: R<8>;
	let mut v868: R<8>;
	let mut v874: R<8>;
	let mut v478: R<8>;
	let mut v490: bool;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: bool;
	let mut v869: u32;
	let mut v870: u32;
	let mut v871: u32;
	let mut v875: R<8>;
	let mut v876: bool;
	let mut v1110: u32;
	let mut v1115: i32;
	let mut v821: bool;
	let mut v481: u32;
	let mut v497: R<8>;
	let mut v498: R<8>;
	let mut v499: bool;
	let mut v492: R<8>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u32;
	let mut v303: R<16>;
	let mut v304: R<8>;
	let mut v307: R<8>;
	let mut v308: R<16>;
	let mut v881: bool;
	let mut v1087: R<8>;
	let mut v1092: R<8>;
	let mut v1093: R<8>;
	let mut v1143: R<8>;
	let mut v502: R<8>;
	let mut v503: R<16>;
	let mut v493: R<8>;
	let mut v494: bool;
	let mut v309: R<8>;
	let mut v886: u32;
	let mut v887: u32;
	let mut v888: u32;
	let mut v892: R<8>;
	let mut v1097: R<8>;
	let mut v1100: R<16>;
	let mut v1101: R<16>;
	let mut v1105: R<8>;
	let mut v1107: R<8>;
	let mut v1108: bool;
	let mut v1146: u32;
	let mut v506: R<8>;
	let mut v507: R<8>;
	let mut v508: R<8>;
	let mut v514: R<8>;
	let mut v312: R<16>;
	let mut v314: bool;
	let mut v896: R<8>;
	let mut v899: R<8>;
	let mut v903: R<8>;
	let mut v904: R<8>;
	let mut v893: R<8>;
	let mut v894: bool;
	let mut v1122: R<8>;
	let mut v509: u32;
	let mut v510: u32;
	let mut v511: u32;
	let mut v515: R<8>;
	let mut v516: bool;
	let mut v750: u32;
	let mut v755: i32;
	let mut v461: bool;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: bool;
	let mut v905: bool;
	let mut v908: R<8>;
	let mut v911: R<8>;
	let mut v1077: R<8>;
	let mut v1125: u32;
	let mut v1126: bool;
	let mut v521: bool;
	let mut v727: R<8>;
	let mut v732: R<8>;
	let mut v733: R<8>;
	let mut v783: R<8>;
	let mut v326: u64;
	let mut v327: u64;
	let mut v329: u32;
	let mut v332: R<16>;
	let mut v333: R<8>;
	let mut v336: R<8>;
	let mut v337: R<16>;
	let mut v1065: R<16>;
	let mut v1068: R<16>;
	let mut v1070: R<8>;
	let mut v1071: R<8>;
	let mut v915: u32;
	let mut v916: u32;
	let mut v917: R<16>;
	let mut v918: R<8>;
	let mut v921: R<8>;
	let mut v922: R<8>;
	let mut v923: R<8>;
	let mut v924: R<8>;
	let mut v929: R<8>;
	let mut v1080: u32;
	let mut v1129: u32;
	let mut v1132: R<8>;
	let mut v1135: R<8>;
	let mut v526: u32;
	let mut v527: u32;
	let mut v528: u32;
	let mut v532: R<8>;
	let mut v737: R<8>;
	let mut v740: R<16>;
	let mut v741: R<16>;
	let mut v745: R<8>;
	let mut v747: R<8>;
	let mut v748: bool;
	let mut v786: u32;
	let mut v338: R<8>;
	let mut v933: R<8>;
	let mut v935: R<8>;
	let mut v1137: i32;
	let mut v536: R<8>;
	let mut v539: R<8>;
	let mut v543: R<8>;
	let mut v544: R<8>;
	let mut v533: R<8>;
	let mut v534: bool;
	let mut v762: R<8>;
	let mut v341: R<16>;
	let mut v343: bool;
	let mut v939: R<8>;
	let mut v940: R<8>;
	let mut v941: R<8>;
	let mut v945: R<8>;
	let mut v946: R<8>;
	let mut v947: R<8>;
	let mut v948: R<8>;
	let mut v545: bool;
	let mut v548: R<8>;
	let mut v551: R<8>;
	let mut v717: R<8>;
	let mut v765: u32;
	let mut v766: bool;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<8>;
	let mut v350: R<8>;
	let mut v351: bool;
	let mut v949: bool;
	let mut v976: R<8>;
	let mut v977: R<8>;
	let mut v978: R<8>;
	let mut v982: R<8>;
	let mut v983: R<8>;
	let mut v984: R<8>;
	let mut v985: R<8>;
	let mut v705: R<16>;
	let mut v708: R<16>;
	let mut v710: R<8>;
	let mut v711: R<8>;
	let mut v555: u32;
	let mut v556: u32;
	let mut v557: R<16>;
	let mut v558: R<8>;
	let mut v561: R<8>;
	let mut v562: R<8>;
	let mut v563: R<8>;
	let mut v564: R<8>;
	let mut v569: R<8>;
	let mut v720: u32;
	let mut v769: u32;
	let mut v772: R<8>;
	let mut v775: R<8>;
	let mut v355: u64;
	let mut v356: u64;
	let mut v358: u32;
	let mut v361: R<16>;
	let mut v362: R<8>;
	let mut v365: R<8>;
	let mut v366: R<16>;
	let mut v955: R<8>;
	let mut v956: R<8>;
	let mut v957: bool;
	let mut v951: R<8>;
	let mut v986: bool;
	let mut v1013: R<8>;
	let mut v1015: R<8>;
	let mut v1017: R<8>;
	let mut v1019: R<8>;
	let mut v1020: R<8>;
	let mut v1021: R<8>;
	let mut v1022: R<8>;
	let mut v573: R<8>;
	let mut v575: R<8>;
	let mut v777: i32;
	let mut v367: R<8>;
	let mut v960: R<8>;
	let mut v963: R<8>;
	let mut v964: R<8>;
	let mut v965: R<8>;
	let mut v966: R<8>;
	let mut v967: R<8>;
	let mut v968: R<8>;
	let mut v969: bool;
	let mut v952: R<8>;
	let mut v992: R<8>;
	let mut v993: R<8>;
	let mut v994: bool;
	let mut v988: R<8>;
	let mut v1023: bool;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v581: R<8>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v588: R<8>;
	let mut v370: R<16>;
	let mut v372: bool;
	let mut v972: R<8>;
	let mut v973: R<8>;
	let mut v997: R<8>;
	let mut v1000: R<8>;
	let mut v1001: R<8>;
	let mut v1002: R<8>;
	let mut v1003: R<8>;
	let mut v1004: R<8>;
	let mut v1005: R<8>;
	let mut v1006: bool;
	let mut v989: R<8>;
	let mut v1029: R<8>;
	let mut v1032: R<8>;
	let mut v1033: R<8>;
	let mut v1034: bool;
	let mut v1025: R<8>;
	let mut v589: bool;
	let mut v616: R<8>;
	let mut v617: R<8>;
	let mut v618: R<8>;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v625: R<8>;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<8>;
	let mut v379: R<8>;
	let mut v380: bool;
	let mut v1009: R<8>;
	let mut v1010: R<8>;
	let mut v1037: R<16>;
	let mut v1040: R<16>;
	let mut v1041: R<8>;
	let mut v1044: R<8>;
	let mut v1045: R<8>;
	let mut v1046: R<8>;
	let mut v1047: R<8>;
	let mut v1048: R<8>;
	let mut v1049: R<8>;
	let mut v1050: R<8>;
	let mut v1053: R<8>;
	let mut v1054: R<8>;
	let mut v1055: R<8>;
	let mut v1056: R<8>;
	let mut v1057: R<8>;
	let mut v1058: bool;
	let mut v1026: R<8>;
	let mut v595: R<8>;
	let mut v596: R<8>;
	let mut v597: bool;
	let mut v591: R<8>;
	let mut v626: bool;
	let mut v653: R<8>;
	let mut v655: R<8>;
	let mut v657: R<8>;
	let mut v659: R<8>;
	let mut v660: R<8>;
	let mut v661: R<8>;
	let mut v662: R<8>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v387: u32;
	let mut v390: R<16>;
	let mut v391: R<8>;
	let mut v394: R<8>;
	let mut v395: R<16>;
	let mut v1062: R<8>;
	let mut v600: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v609: bool;
	let mut v592: R<8>;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v634: bool;
	let mut v628: R<8>;
	let mut v663: bool;
	let mut v396: R<8>;
	let mut v612: R<8>;
	let mut v613: R<8>;
	let mut v637: R<8>;
	let mut v640: R<8>;
	let mut v641: R<8>;
	let mut v642: R<8>;
	let mut v643: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v646: bool;
	let mut v629: R<8>;
	let mut v669: R<8>;
	let mut v672: R<8>;
	let mut v673: R<8>;
	let mut v674: bool;
	let mut v665: R<8>;
	let mut v399: R<16>;
	let mut v401: bool;
	let mut v649: R<8>;
	let mut v650: R<8>;
	let mut v677: R<16>;
	let mut v680: R<16>;
	let mut v681: R<8>;
	let mut v684: R<8>;
	let mut v685: R<8>;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v688: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v693: R<8>;
	let mut v694: R<8>;
	let mut v695: R<8>;
	let mut v696: R<8>;
	let mut v697: R<8>;
	let mut v698: bool;
	let mut v666: R<8>;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<8>;
	let mut v408: R<8>;
	let mut v409: bool;
	let mut v702: R<8>;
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
	v94 = (cx.fp as u64 + 11776);
	v95 = (cx.fp as u64 + 42240);
	(((v95 as u64)) as *mut u64).write_unaligned(v14);
	v97 = (cx.fp as u64 + 42248);
	(((v97 as u64)) as *mut u64).write_unaligned(v15);
	v99 = (cx.fp as u64 + 42256);
	(((v99 as u64)) as *mut u64).write_unaligned(v16);
	v101 = (cx.fp as u64 + 42264);
	(((v101 as u64)) as *mut u64).write_unaligned(v17);
	v103 = (cx.fp as u64 + 42272);
	(((v103 as u64)) as *mut u64).write_unaligned(v18);
	v105 = (cx.fp as u64 + 42280);
	(((v105 as u64)) as *mut u64).write_unaligned(v19);
	v107 = (cx.fp as u64 + 42288);
	(((v107 as u64)) as *mut u64).write_unaligned(v20);
	v109 = (cx.fp as u64 + 42296);
	(((v109 as u64)) as *mut u64).write_unaligned(v21);
	v111 = (cx.fp as u64 + 42304);
	(((v111 as u64)) as *mut u64).write_unaligned(v22);
	v113 = (cx.fp as u64 + 44544);
	{ let f = [(v95 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v113 as u64) as *mut u8, 72); }
	v115 = (cx.fp as u64 + 16896);
	{ let f = [(v113 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v115 as u64) as *mut u8, 72); }
	v117 = (cx.fp as u64 + 39936);
	{ let f = [(v115 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v117 as u64) as *mut u8, 72); }
	v119 = (cx.fp as u64 + 42752);
	{ let f = [(v117 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v119 as u64) as *mut u8, 72); }
	v121 = (cx.fp as u64 + 42824);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v121 as u64)) as *mut u64).write_unaligned(v10.wrapping_add(((((v124 & ((!63u64)))) as u64))));
	v130 = (cx.fp as u64 + 45568);
	{ let f = [(v119 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v130 as u64) as *mut u8, 80); }
	v132 = (cx.fp as u64 + 14336);
	{ let f = [(v130 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v132 as u64) as *mut u8, 80); }
	{ let f = [(v132 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v94 as u64) as *mut u8, 80); }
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
			v147 = fla(cx.fp as u64 + 24320, 152);
			v148 = fla(cx.fp as u64 + 44544, 152);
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
				{ let i = words8(iota(0)); stjf_u64(add64(v203, cat_w(v204, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v208 = fla(cx.fp as u64 + 44552, 152);
				v210 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v210 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
				v214 = fla(cx.fp as u64 + 49664, 152);
				cpyb((cx.fp as u64 + 49664), (cx.fp as u64 + 44544), &v9, 152);
				v216 = fla(cx.fp as u64 + 29184, 152);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 49664), &v9, 152);
				cpyb((cx.fp as u64 + 24320), (cx.fp as u64 + 29184), &v9, 152);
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
								(v451, v452, v453) = (v440, splat(0u32 as u32), splat(if v56 { u32::MAX } else { 0 }));
								'l59: loop {
									'b75: {
										v454 = any(&v451);
										if v454 {
											(v463, v464) = (v451, splat(0u32 as u32));
											'l74: loop {
												v465 = fla(cx.fp as u64 + 35328, 32);
												sta_u32(add64(v465, mul64(cat_w(v464, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v463, splat(0u32 as u32));
												v470 = bic_r(v463, v439);
												v471 = any(&v470);
												if v471 {
													v478 = bsl_r(v470, add_r(v464, splat(1u32 as u32)), v464);
													if v471 {
														v481 = (words8(v478)[first(&v470)] as u32);
														if ((v481 < 8u32)) {
															(v463, v464) = (v470, v478);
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
									(v487, v488, v489) = (v473, splat(0u32 as u32), v453);
									'l84: loop {
										'b110: {
											v490 = any(&v487);
											if v490 {
												v497 = clt_r(v488, v448);
												v498 = and_r(v487, v497);
												v499 = any(&v498);
												if v499 {
													'b131: {
														v502 = add_r(v435, v488);
														v503 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v498, v147, v502);
														if v499 {
															(v506, v507, v508) = (v498, splat(0u32 as u32), v489);
															'l130: loop {
																v509 = (words8(v452)[first(&v506)] as u32);
																v510 = (words8(v507)[first(&v506)] as u32);
																v511 = v509.wrapping_add(v510);
																if ((v511 >= v60)) {
																	v514 = v508;
																	break 'b131;
																} else {
																	'b175: {
																		v521 = any(&v506);
																		if v521 {
																			'b186: {
																				v526 = (((v11.wrapping_add((((v511 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v527 = (v526 & 255u32);
																				v528 = v526.wrapping_shr(8u32 as u32);
																				if ((v527 == 1u32)) {
																					v536 = lda_u16(v503, v506);
																					v539 = bsl_r(v506, ceq_r(v536, splat(v528 as u32)), v508);
																					(v543, v544) = (v506, v539);
																					break 'b186;
																				} else {
																					if ((v527 == 2u32)) {
																						v548 = lda_u16(add64(v503, splat64(2u64 as u64)), v506);
																						v551 = bsl_r(v506, ceq_r(v548, splat(v528 as u32)), v508);
																						(v543, v544) = (v506, v551);
																						break 'b186;
																					} else {
																						if ((v527 == 3u32)) {
																							v555 = (v528 & 255u32);
																							v556 = v528.wrapping_shr(8u32 as u32);
																							v557 = add64(v503, splat64(4u64 as u64));
																							v558 = lda_u8(v557, v506);
																							v561 = ceq_r(and_r(v558, splat(v555 as u32)), splat(v555 as u32));
																							v562 = v561;
																							v563 = and_r(v506, v562);
																							v564 = lda_u8(v557, v563);
																							v569 = bsl_r(v506, and_r(v561, ceq_r(and_r(v564, splat(v556 as u32)), splat(0u32 as u32))), v508);
																							(v543, v544) = (v506, v569);
																							break 'b186;
																						} else {
																							if ((v527 == 18u32)) {
																								v573 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																								v575 = bsl_r(v506, cne_r(v573, splat(4294967295u32 as u32)), v508);
																								(v543, v544) = (v506, v575);
																								break 'b186;
																							} else {
																								if ((v527 == 22u32)) {
																									v579 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																									v580 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																									v581 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502, v580);
																									(v585, v586, v587, v588) = (v506, v581, v579, v28);
																									'l238: loop {
																										'b259: {
																											v589 = any(&v585);
																											if v589 {
																												v595 = cne_r(v586, splat(4294967295u32 as u32));
																												v596 = and_r(v585, v595);
																												v597 = any(&v596);
																												if v597 {
																													v600 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v596, v147, v586);
																													v603 = cne_r(and_r(v600, splat(1u32 as u32)), splat(0u32 as u32));
																													v604 = and_r(v596, v603);
																													v605 = bsl_r(v604, splat(if true { u32::MAX } else { 0 }), v587);
																													v606 = orr_r(v588, v604);
																													v607 = bic_r(v596, v606);
																													v608 = bic_r(v607, v439);
																													v609 = any(&v608);
																													if v609 {
																														v612 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v608, v147, v586, v580);
																														v613 = bsl_r(v608, v612, v586);
																														(v585, v586, v587, v588) = (v608, v613, v605, v606);
																														continue 'l238;
																													} else {
																														v591 = v605;
																														break 'b259;
																													}
																												} else {
																													v591 = v587;
																													break 'b259;
																												}
																											} else {
																												v591 = v587;
																												break 'b259;
																											}
																										}
																										v592 = bic_r(v506, v439);
																										(v543, v544) = (v592, v591);
																										break 'b186;
																									}
																								} else {
																									if ((v527 == 21u32)) {
																										v616 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																										v617 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																										v618 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																										(v622, v623, v624, v625) = (v506, v618, v616, v28);
																										'l250: loop {
																											'b268: {
																												v626 = any(&v622);
																												if v626 {
																													v632 = cne_r(v623, splat(4294967295u32 as u32));
																													v633 = and_r(v622, v632);
																													v634 = any(&v633);
																													if v634 {
																														v637 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v633, v147, v623);
																														v640 = cne_r(and_r(v637, splat(1u32 as u32)), splat(0u32 as u32));
																														v641 = and_r(v633, v640);
																														v642 = bsl_r(v641, splat(if true { u32::MAX } else { 0 }), v624);
																														v643 = orr_r(v625, v641);
																														v644 = bic_r(v633, v643);
																														v645 = bic_r(v644, v439);
																														v646 = any(&v645);
																														if v646 {
																															v649 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v645, v147, v623, v617);
																															v650 = bsl_r(v645, v649, v623);
																															(v622, v623, v624, v625) = (v645, v650, v642, v643);
																															continue 'l250;
																														} else {
																															v628 = v642;
																															break 'b268;
																														}
																													} else {
																														v628 = v624;
																														break 'b268;
																													}
																												} else {
																													v628 = v624;
																													break 'b268;
																												}
																											}
																											v629 = bic_r(v506, v439);
																											(v543, v544) = (v629, v628);
																											break 'b186;
																										}
																									} else {
																										if ((v527 == 19u32)) {
																											v653 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v506, v147, v502);
																											v655 = bsl_r(v506, cgt_r(v653, splat(1u32 as u32)), v508);
																											(v543, v544) = (v506, v655);
																											break 'b186;
																										} else {
																											v657 = bsl_r(v506, splat(if false { u32::MAX } else { 0 }), v508);
																											(v659, v660, v661, v662) = (v506, splat(0u32 as u32), v657, v28);
																											'l262: loop {
																												'b277: {
																													v663 = any(&v659);
																													if v663 {
																														v669 = lda_u8(add64(v503, splat64(5u64 as u64)), v659);
																														v672 = clt_r(v660, v669);
																														v673 = and_r(v659, v672);
																														v674 = any(&v673);
																														if v674 {
																															v677 = add64(v503, splat64(8u64 as u64));
																															v680 = add64(v677, mul64(cat_w(v660, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																															v681 = lda_u16(v680, v673);
																															v684 = ceq_r(v681, splat(v528 as u32));
																															v685 = and_r(v673, v684);
																															v686 = bsl_r(v685, splat(if true { u32::MAX } else { 0 }), v661);
																															v687 = orr_r(v662, v685);
																															v688 = bic_r(v673, v687);
																															v689 = bic_r(v688, v439);
																															v690 = lda_u16(v680, v689);
																															v693 = cgt_r(v690, splat(v528 as u32));
																															v694 = and_r(v689, v693);
																															v695 = orr_r(v687, v694);
																															v696 = bic_r(v673, v695);
																															v697 = bic_r(v696, v439);
																															v698 = any(&v697);
																															if v698 {
																																v702 = bsl_r(v697, add_r(v660, splat(1u32 as u32)), v660);
																																(v659, v660, v661, v662) = (v697, v702, v686, v695);
																																continue 'l262;
																															} else {
																																v665 = v686;
																																break 'b277;
																															}
																														} else {
																															v665 = v661;
																															break 'b277;
																														}
																													} else {
																														v665 = v661;
																														break 'b277;
																													}
																												}
																												v666 = bic_r(v506, v439);
																												(v543, v544) = (v666, v665);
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
																			v545 = any(&v543);
																			if v545 {
																				v705 = fla(cx.fp as u64 + 35328, 32);
																				v708 = add64(v705, mul64(cat_w(v507, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																				v710 = R(core::array::from_fn(|r| vshlq_u32(and_r(v544, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v488.0[r], vdupq_n_u32(31))))));
																				v711 = lda_u32(v708, v543);
																				sta_u32(v708, v543, orr_r(v711, v710));
																				v532 = v544;
																				break 'b175;
																			} else {
																				v532 = v544;
																				break 'b175;
																			}
																		} else {
																			v532 = v508;
																			break 'b175;
																		}
																	}
																	v533 = bic_r(v506, v439);
																	v534 = any(&v533);
																	if v534 {
																		v717 = bsl_r(v533, add_r(v507, splat(1u32 as u32)), v507);
																		if v534 {
																			v720 = (words8(v717)[first(&v533)] as u32);
																			if ((v720 < 8u32)) {
																				(v506, v507, v508) = (v533, v717, v532);
																				continue 'l130;
																			} else {
																				v514 = v532;
																				break 'b131;
																			}
																		} else {
																			v514 = v532;
																			break 'b131;
																		}
																	} else {
																		v514 = v532;
																		break 'b131;
																	}
																}
															}
														} else {
															v514 = v489;
															break 'b131;
														}
													}
													v515 = bic_r(v498, v439);
													v516 = any(&v515);
													if v516 {
														v727 = bsl_r(v515, add_r(v488, splat(1u32 as u32)), v488);
														(v487, v488, v489) = (v515, v727, v514);
														continue 'l84;
													} else {
														v492 = v514;
														break 'b110;
													}
												} else {
													v492 = v489;
													break 'b110;
												}
											} else {
												v492 = v489;
												break 'b110;
											}
										}
										'b134: {
											v493 = bic_r(v473, v439);
											v494 = any(&v493);
											if v494 {
												if v494 {
													v750 = (words8(v452)[first(&v493)] as u32);
													v755 = (words8(and_r(bsl_r(v493, splat(if ((v750.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v493)] as i32);
													if ((v755 != 0)) {
														(v732, v733) = (v493, splat(0u32 as u32));
														'l164: loop {
															v737 = add_r(add_r(mul_r(add_r(v452, v733), splat(v62 as u32)), v223), v432);
															v740 = add64(splat64(v12 as u64), mul64(cat_w(v737, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v741 = fla(cx.fp as u64 + 35328, 32);
															v745 = lda_u32(add64(v741, mul64(cat_w(v733, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v732);
															{ let i = words8(v737); stj_u32(v732, v745, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v747 = bic_r(v732, v439);
															v748 = any(&v747);
															if v748 {
																v762 = bsl_r(v747, add_r(v733, splat(1u32 as u32)), v733);
																if v748 {
																	'b217: {
																		v765 = (words8(v762)[first(&v747)] as u32);
																		v766 = (v765 < 8u32);
																		if v766 {
																			v769 = (words8(v452)[first(&v747)] as u32);
																			v772 = bsl_r(v747, splat(if ((v769.wrapping_add(v765) < v60)) { u32::MAX } else { 0 }), splat(if v766 { u32::MAX } else { 0 }));
																			v775 = v772;
																			break 'b217;
																		} else {
																			v775 = splat(if v766 { u32::MAX } else { 0 });
																			break 'b217;
																		}
																	}
																	v777 = (words8(and_r(v775, splat(1)))[first(&v747)] as i32);
																	if ((v777 != 0)) {
																		(v732, v733) = (v747, v762);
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
											v783 = bsl_r(v473, add_r(v452, splat(8u32 as u32)), v452);
											if v461 {
												v786 = (words8(v783)[first(&v473)] as u32);
												if ((v786 < v60)) {
													(v451, v452, v453) = (v473, v783, v492);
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
				v1153 = (((v94 as u64)) as *const u64).read_unaligned();
				v1154 = (((v151 as u64)) as *const u64).read_unaligned();
				v1156 = (((v1154.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1158 = v1153.wrapping_sub(((v1156 as u64)));
				v1159 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v141, 136);
				{ let i = words8(iota(0)); stjf_u64(add64(splat64(v1158 as u64), cat_w(v1159, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1163 = fla(cx.fp as u64 + 44552, 152);
				v1165 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v1165 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v141, 136), &v9, 136);
				v1169 = fla(cx.fp as u64 + 49664, 152);
				cpyb((cx.fp as u64 + 49664), (cx.fp as u64 + 44544), &v9, 152);
				v1171 = fla(cx.fp as u64 + 29184, 152);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 49664), &v9, 152);
				cpyb((cx.fp as u64 + 24320), (cx.fp as u64 + 29184), &v9, 152);
				v1175 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v141, 136);
				v1176 = R(core::array::from_fn(|r| vshlq_u32(v1175.0[r], vdupq_n_s32(-5))));
				v1178 = add_r(v1176, mul_r(splat(2u32 as u32), v141));
				v1180 = clt_r(v93, v1178);
				v1181 = bic_r(v9, v1180);
				v1182 = any(&v1181);
				if v1182 {
					v792 = sub_r(v93, v1178);
					v794 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1181, v141), 136);
					v795 = mul_r(v792, splat(32u32 as u32));
					v797 = cge_r(v795, v794);
					v798 = and_r(v1181, v797);
					v799 = orr_r(v1180, v798);
					v800 = bic_r(v1181, v799);
					v801 = any(&v800);
					if v801 {
						v804 = sub_r(v794, v795);
						v806 = clt_r(splat(32u32 as u32), v804);
						v807 = bic_r(v800, v806);
						v808 = bsl_r(v807, v804, splat(32u32 as u32));
						if v801 {
							if ((0u32 < v60)) {
								(v811, v812, v813) = (v800, splat(0u32 as u32), splat(if v56 { u32::MAX } else { 0 }));
								'l40: loop {
									'b51: {
										v814 = any(&v811);
										if v814 {
											(v823, v824) = (v811, splat(0u32 as u32));
											'l50: loop {
												v825 = fla(cx.fp as u64 + 35328, 32);
												sta_u32(add64(v825, mul64(cat_w(v824, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v823, splat(0u32 as u32));
												v830 = bic_r(v823, v799);
												v831 = any(&v830);
												if v831 {
													v838 = bsl_r(v830, add_r(v824, splat(1u32 as u32)), v824);
													if v831 {
														v841 = (words8(v838)[first(&v830)] as u32);
														if ((v841 < 8u32)) {
															(v823, v824) = (v830, v838);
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
									v833 = bic_r(v811, v799);
									(v847, v848, v849) = (v833, splat(0u32 as u32), v813);
									'l58: loop {
										'b73: {
											v850 = any(&v847);
											if v850 {
												v857 = clt_r(v848, v808);
												v858 = and_r(v847, v857);
												v859 = any(&v858);
												if v859 {
													'b88: {
														v862 = add_r(v795, v848);
														v863 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v858, v147, v862);
														if v859 {
															(v866, v867, v868) = (v858, splat(0u32 as u32), v849);
															'l87: loop {
																v869 = (words8(v812)[first(&v866)] as u32);
																v870 = (words8(v867)[first(&v866)] as u32);
																v871 = v869.wrapping_add(v870);
																if ((v871 >= v60)) {
																	v874 = v868;
																	break 'b88;
																} else {
																	'b125: {
																		v881 = any(&v866);
																		if v881 {
																			'b137: {
																				v886 = (((v11.wrapping_add((((v871 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v887 = (v886 & 255u32);
																				v888 = v886.wrapping_shr(8u32 as u32);
																				if ((v887 == 1u32)) {
																					v896 = lda_u16(v863, v866);
																					v899 = bsl_r(v866, ceq_r(v896, splat(v888 as u32)), v868);
																					(v903, v904) = (v866, v899);
																					break 'b137;
																				} else {
																					if ((v887 == 2u32)) {
																						v908 = lda_u16(add64(v863, splat64(2u64 as u64)), v866);
																						v911 = bsl_r(v866, ceq_r(v908, splat(v888 as u32)), v868);
																						(v903, v904) = (v866, v911);
																						break 'b137;
																					} else {
																						if ((v887 == 3u32)) {
																							v915 = (v888 & 255u32);
																							v916 = v888.wrapping_shr(8u32 as u32);
																							v917 = add64(v863, splat64(4u64 as u64));
																							v918 = lda_u8(v917, v866);
																							v921 = ceq_r(and_r(v918, splat(v915 as u32)), splat(v915 as u32));
																							v922 = v921;
																							v923 = and_r(v866, v922);
																							v924 = lda_u8(v917, v923);
																							v929 = bsl_r(v866, and_r(v921, ceq_r(and_r(v924, splat(v916 as u32)), splat(0u32 as u32))), v868);
																							(v903, v904) = (v866, v929);
																							break 'b137;
																						} else {
																							if ((v887 == 18u32)) {
																								v933 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v866, v147, v862);
																								v935 = bsl_r(v866, cne_r(v933, splat(4294967295u32 as u32)), v868);
																								(v903, v904) = (v866, v935);
																								break 'b137;
																							} else {
																								if ((v887 == 22u32)) {
																									v939 = bsl_r(v866, splat(if false { u32::MAX } else { 0 }), v868);
																									v940 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v866, v147, v862);
																									v941 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v866, v147, v862, v940);
																									(v945, v946, v947, v948) = (v866, v941, v939, v28);
																									'l195: loop {
																										'b221: {
																											v949 = any(&v945);
																											if v949 {
																												v955 = cne_r(v946, splat(4294967295u32 as u32));
																												v956 = and_r(v945, v955);
																												v957 = any(&v956);
																												if v957 {
																													v960 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v956, v147, v946);
																													v963 = cne_r(and_r(v960, splat(1u32 as u32)), splat(0u32 as u32));
																													v964 = and_r(v956, v963);
																													v965 = bsl_r(v964, splat(if true { u32::MAX } else { 0 }), v947);
																													v966 = orr_r(v948, v964);
																													v967 = bic_r(v956, v966);
																													v968 = bic_r(v967, v799);
																													v969 = any(&v968);
																													if v969 {
																														v972 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v968, v147, v946, v940);
																														v973 = bsl_r(v968, v972, v946);
																														(v945, v946, v947, v948) = (v968, v973, v965, v966);
																														continue 'l195;
																													} else {
																														v951 = v965;
																														break 'b221;
																													}
																												} else {
																													v951 = v947;
																													break 'b221;
																												}
																											} else {
																												v951 = v947;
																												break 'b221;
																											}
																										}
																										v952 = bic_r(v866, v799);
																										(v903, v904) = (v952, v951);
																										break 'b137;
																									}
																								} else {
																									if ((v887 == 21u32)) {
																										v976 = bsl_r(v866, splat(if false { u32::MAX } else { 0 }), v868);
																										v977 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v866, v147, v862);
																										v978 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v866, v147, v862);
																										(v982, v983, v984, v985) = (v866, v978, v976, v28);
																										'l210: loop {
																											'b235: {
																												v986 = any(&v982);
																												if v986 {
																													v992 = cne_r(v983, splat(4294967295u32 as u32));
																													v993 = and_r(v982, v992);
																													v994 = any(&v993);
																													if v994 {
																														v997 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v993, v147, v983);
																														v1000 = cne_r(and_r(v997, splat(1u32 as u32)), splat(0u32 as u32));
																														v1001 = and_r(v993, v1000);
																														v1002 = bsl_r(v1001, splat(if true { u32::MAX } else { 0 }), v984);
																														v1003 = orr_r(v985, v1001);
																														v1004 = bic_r(v993, v1003);
																														v1005 = bic_r(v1004, v799);
																														v1006 = any(&v1005);
																														if v1006 {
																															v1009 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1005, v147, v983, v977);
																															v1010 = bsl_r(v1005, v1009, v983);
																															(v982, v983, v984, v985) = (v1005, v1010, v1002, v1003);
																															continue 'l210;
																														} else {
																															v988 = v1002;
																															break 'b235;
																														}
																													} else {
																														v988 = v984;
																														break 'b235;
																													}
																												} else {
																													v988 = v984;
																													break 'b235;
																												}
																											}
																											v989 = bic_r(v866, v799);
																											(v903, v904) = (v989, v988);
																											break 'b137;
																										}
																									} else {
																										if ((v887 == 19u32)) {
																											v1013 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v866, v147, v862);
																											v1015 = bsl_r(v866, cgt_r(v1013, splat(1u32 as u32)), v868);
																											(v903, v904) = (v866, v1015);
																											break 'b137;
																										} else {
																											v1017 = bsl_r(v866, splat(if false { u32::MAX } else { 0 }), v868);
																											(v1019, v1020, v1021, v1022) = (v866, splat(0u32 as u32), v1017, v28);
																											'l224: loop {
																												'b247: {
																													v1023 = any(&v1019);
																													if v1023 {
																														v1029 = lda_u8(add64(v863, splat64(5u64 as u64)), v1019);
																														v1032 = clt_r(v1020, v1029);
																														v1033 = and_r(v1019, v1032);
																														v1034 = any(&v1033);
																														if v1034 {
																															v1037 = add64(v863, splat64(8u64 as u64));
																															v1040 = add64(v1037, mul64(cat_w(v1020, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																															v1041 = lda_u16(v1040, v1033);
																															v1044 = ceq_r(v1041, splat(v888 as u32));
																															v1045 = and_r(v1033, v1044);
																															v1046 = bsl_r(v1045, splat(if true { u32::MAX } else { 0 }), v1021);
																															v1047 = orr_r(v1022, v1045);
																															v1048 = bic_r(v1033, v1047);
																															v1049 = bic_r(v1048, v799);
																															v1050 = lda_u16(v1040, v1049);
																															v1053 = cgt_r(v1050, splat(v888 as u32));
																															v1054 = and_r(v1049, v1053);
																															v1055 = orr_r(v1047, v1054);
																															v1056 = bic_r(v1033, v1055);
																															v1057 = bic_r(v1056, v799);
																															v1058 = any(&v1057);
																															if v1058 {
																																v1062 = bsl_r(v1057, add_r(v1020, splat(1u32 as u32)), v1020);
																																(v1019, v1020, v1021, v1022) = (v1057, v1062, v1046, v1055);
																																continue 'l224;
																															} else {
																																v1025 = v1046;
																																break 'b247;
																															}
																														} else {
																															v1025 = v1021;
																															break 'b247;
																														}
																													} else {
																														v1025 = v1021;
																														break 'b247;
																													}
																												}
																												v1026 = bic_r(v866, v799);
																												(v903, v904) = (v1026, v1025);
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
																			v905 = any(&v903);
																			if v905 {
																				v1065 = fla(cx.fp as u64 + 35328, 32);
																				v1068 = add64(v1065, mul64(cat_w(v867, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																				v1070 = R(core::array::from_fn(|r| vshlq_u32(and_r(v904, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v848.0[r], vdupq_n_u32(31))))));
																				v1071 = lda_u32(v1068, v903);
																				sta_u32(v1068, v903, orr_r(v1071, v1070));
																				v892 = v904;
																				break 'b125;
																			} else {
																				v892 = v904;
																				break 'b125;
																			}
																		} else {
																			v892 = v868;
																			break 'b125;
																		}
																	}
																	v893 = bic_r(v866, v799);
																	v894 = any(&v893);
																	if v894 {
																		v1077 = bsl_r(v893, add_r(v867, splat(1u32 as u32)), v867);
																		if v894 {
																			v1080 = (words8(v1077)[first(&v893)] as u32);
																			if ((v1080 < 8u32)) {
																				(v866, v867, v868) = (v893, v1077, v892);
																				continue 'l87;
																			} else {
																				v874 = v892;
																				break 'b88;
																			}
																		} else {
																			v874 = v892;
																			break 'b88;
																		}
																	} else {
																		v874 = v892;
																		break 'b88;
																	}
																}
															}
														} else {
															v874 = v849;
															break 'b88;
														}
													}
													v875 = bic_r(v858, v799);
													v876 = any(&v875);
													if v876 {
														v1087 = bsl_r(v875, add_r(v848, splat(1u32 as u32)), v848);
														(v847, v848, v849) = (v875, v1087, v874);
														continue 'l58;
													} else {
														v852 = v874;
														break 'b73;
													}
												} else {
													v852 = v849;
													break 'b73;
												}
											} else {
												v852 = v849;
												break 'b73;
											}
										}
										'b91: {
											v853 = bic_r(v833, v799);
											v854 = any(&v853);
											if v854 {
												if v854 {
													v1110 = (words8(v812)[first(&v853)] as u32);
													v1115 = (words8(and_r(bsl_r(v853, splat(if ((v1110.wrapping_add(0u32) < v60)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v853)] as i32);
													if ((v1115 != 0)) {
														(v1092, v1093) = (v853, splat(0u32 as u32));
														'l114: loop {
															v1097 = add_r(add_r(mul_r(add_r(v812, v1093), splat(v62 as u32)), v1178), v792);
															v1100 = add64(splat64(v12 as u64), mul64(cat_w(v1097, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v1101 = fla(cx.fp as u64 + 35328, 32);
															v1105 = lda_u32(add64(v1101, mul64(cat_w(v1093, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v1092);
															{ let i = words8(v1097); stj_u32(v1092, v1105, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v1107 = bic_r(v1092, v799);
															v1108 = any(&v1107);
															if v1108 {
																v1122 = bsl_r(v1107, add_r(v1093, splat(1u32 as u32)), v1093);
																if v1108 {
																	'b172: {
																		v1125 = (words8(v1122)[first(&v1107)] as u32);
																		v1126 = (v1125 < 8u32);
																		if v1126 {
																			v1129 = (words8(v812)[first(&v1107)] as u32);
																			v1132 = bsl_r(v1107, splat(if ((v1129.wrapping_add(v1125) < v60)) { u32::MAX } else { 0 }), splat(if v1126 { u32::MAX } else { 0 }));
																			v1135 = v1132;
																			break 'b172;
																		} else {
																			v1135 = splat(if v1126 { u32::MAX } else { 0 });
																			break 'b172;
																		}
																	}
																	v1137 = (words8(and_r(v1135, splat(1)))[first(&v1107)] as i32);
																	if ((v1137 != 0)) {
																		(v1092, v1093) = (v1107, v1122);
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
										v821 = any(&v833);
										if v821 {
											v1143 = bsl_r(v833, add_r(v812, splat(8u32 as u32)), v812);
											if v821 {
												v1146 = (words8(v1143)[first(&v833)] as u32);
												if ((v1146 < v60)) {
													(v811, v812, v813) = (v833, v1143, v852);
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
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(32) as usize * 0 + 75776;
	let frames: *mut u8 = SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	});
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		for lane in 0..32 { core::ptr::copy_nonoverlapping(*argv.add(0), fp.add(0 + lane * 8), 8); } 
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_label_leaves_f(cx);
		} else {
			b0_label_leaves_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

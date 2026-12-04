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
	let mut v32: u64;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: u64;
	let mut v38: R<8>;
	let mut v39: R<8>;
	let mut v40: R<8>;
	let mut v41: bool;
	let mut v91: R<8>;
	let mut v92: R<16>;
	let mut v93: R<16>;
	let mut v94: R<16>;
	let mut v95: R<16>;
	let mut v44: R<16>;
	let mut v48: R<16>;
	let mut v46: R<16>;
	let mut v96: bool;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v54: R<16>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: bool;
	let mut v104: u64;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: bool;
	let mut v60: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<16>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: bool;
	let mut v112: R<8>;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v116: R<16>;
	let mut v117: R<8>;
	let mut v118: bool;
	let mut v98: R<8>;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v102: bool;
	let mut v71: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<16>;
	let mut v77: R<16>;
	let mut v78: R<8>;
	let mut v79: R<8>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<16>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v88: R<16>;
	let mut v121: R<8>;
	let mut v122: u64;
	let mut v124: R<8>;
	let mut v125: R<8>;
	let mut v126: u64;
	let mut v128: R<8>;
	let mut v129: R<8>;
	let mut v130: R<8>;
	let mut v131: bool;
	let mut v134: R<16>;
	let mut v135: R<16>;
	let mut v136: R<16>;
	let mut v188: u64;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: u64;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: bool;
	let mut v200: R<8>;
	let mut v139: R<16>;
	let mut v140: R<16>;
	let mut v145: R<16>;
	let mut v142: R<16>;
	let mut v143: R<16>;
	let mut v137: R<16>;
	let mut v202: R<16>;
	let mut v206: R<16>;
	let mut v204: R<16>;
	let mut v146: R<16>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v152: R<16>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: bool;
	let mut v208: R<16>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: bool;
	let mut v158: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v216: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v221: R<8>;
	let mut v224: R<8>;
	let mut v169: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v174: R<16>;
	let mut v175: R<16>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v185: R<16>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v232: bool;
	let mut v241: R<8>;
	let mut v237: u64;
	let mut v239: R<8>;
	let mut v243: R<8>;
	let mut v244: R<8>;
	let mut v245: R<8>;
	let mut v247: R<8>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v251: R<16>;
	let mut v255: R<16>;
	let mut v253: R<16>;
	let mut v257: R<16>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: bool;
	let mut v265: R<8>;
	let mut v267: R<8>;
	let mut v268: R<8>;
	let mut v270: R<8>;
	let mut v273: R<8>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v288: R<8>;
	let mut v284: u64;
	let mut v286: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v301: R<8>;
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
			'b6: {
				v31 = sub_r(a1, splat(1u32 as u32));
				v32 = (((cx.fp as u64 + 0).wrapping_add(first(&v28) as u64 * 152)) as *const u64).read_unaligned();
				v34 = eq64(v19, splat64(v32 as u64));
				v35 = bic_r(v28, v34);
				v36 = (l64(v20)[first(&v28)] as u64);
				v38 = eq64(v20, splat64(v36 as u64));
				v39 = bic_r(v28, v38);
				v40 = orr_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v44 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v28, v19, v20, v23, 0u32, v31);
					v48 = v44;
					break 'b6;
				} else {
					v46 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v28, v32, v36, v23, 0u32, v31);
					v48 = v46;
					break 'b6;
				}
			}
			v51 = eq64(and_r(v48, splat64(1u64 as u64)), splat64(0u64 as u64));
			v52 = and_r(v28, v51);
			v54 = bsl_w(v52, cat_w(v31, R([vdupq_n_u32(0); 8])), splat64(v27 as u64));
			v55 = orr_r(v26, v52);
			v56 = bic_r(v28, v55);
			v57 = any(&v56);
			if v57 {
				v60 = lo::<8, 16>(shr64(v48, (2u64 as u32) % 64));
				v63 = cge_r(sub_r(v60, splat(1u32 as u32)), a1);
				v64 = and_r(v56, v63);
				v65 = bsl_w(v64, splat64(v27 as u64), v54);
				v66 = orr_r(v55, v64);
				v67 = bic_r(v56, v66);
				v68 = any(&v67);
				if v68 {
					v71 = sub_r(a1, v60);
					v74 = ne64(and_r(v48, splat64(2u64 as u64)), splat64(0u64 as u64));
					v75 = and_r(v67, v74);
					v76 = cat_w(v71, R([vdupq_n_u32(0); 8]));
					v77 = bsl_w(v75, v76, v65);
					v78 = orr_r(v66, v75);
					v79 = bic_r(v67, v78);
					v81 = ceq_r(v71, splat(0u32 as u32));
					v82 = and_r(v79, v81);
					v83 = bsl_w(v82, splat64(v27 as u64), v77);
					v84 = orr_r(v78, v82);
					v85 = bic_r(v79, v84);
					v88 = bsl_w(v85, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v76), v83);
					(v91, v92, v93, v94, v95) = (v6, v88, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				} else {
					(v91, v92, v93, v94, v95) = (v6, v65, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				}
			} else {
				(v91, v92, v93, v94, v95) = (v6, v54, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
				break 'b5;
			}
		} else {
			(v91, v92, v93, v94, v95) = (v6, splat64(v27 as u64), splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b13: {
			v96 = any(&v91);
			if v96 {
				v104 = 1u64.wrapping_shl(32u64 as u32);
				v107 = ne64(and_r(v92, splat64(v104 as u64)), splat64(0u64 as u64));
				v108 = and_r(v91, v107);
				v109 = any(&v108);
				if v109 {
					'b22: {
						v112 = lo::<8, 16>(v92);
						v114 = ceq_r(v112, splat(0u32 as u32));
						v115 = and_r(v108, v114);
						v116 = bsl_w(v115, splat64(v27 as u64), v93);
						v117 = bic_r(v108, v115);
						v118 = any(&v117);
						if v118 {
							'b26: {
								v121 = sub_r(v112, splat(1u32 as u32));
								v122 = (((cx.fp as u64 + 0).wrapping_add(first(&v117) as u64 * 152)) as *const u64).read_unaligned();
								v124 = eq64(v19, splat64(v122 as u64));
								v125 = bic_r(v117, v124);
								v126 = (l64(v20)[first(&v117)] as u64);
								v128 = eq64(v20, splat64(v126 as u64));
								v129 = bic_r(v117, v128);
								v130 = orr_r(v125, v129);
								v131 = any(&v130);
								if v131 {
									v139 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, v19, v20, v23, 0u32, v121);
									v140 = bsl_w(v117, v139, v94);
									v145 = v140;
									break 'b26;
								} else {
									v142 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, v122, v126, v23, 0u32, v121);
									v143 = bsl_w(v117, v142, v94);
									v145 = v143;
									break 'b26;
								}
							}
							v146 = bsl_w(v117, v145, v95);
							v149 = eq64(and_r(v146, splat64(1u64 as u64)), splat64(0u64 as u64));
							v150 = and_r(v117, v149);
							v152 = bsl_w(v150, cat_w(v121, R([vdupq_n_u32(0); 8])), v116);
							v153 = orr_r(v115, v150);
							v154 = bic_r(v117, v153);
							v155 = any(&v154);
							if v155 {
								v158 = lo::<8, 16>(shr64(v146, (2u64 as u32) % 64));
								v161 = cge_r(sub_r(v158, splat(1u32 as u32)), v112);
								v162 = and_r(v154, v161);
								v163 = bsl_w(v162, splat64(v27 as u64), v152);
								v164 = orr_r(v153, v162);
								v165 = bic_r(v154, v164);
								v166 = any(&v165);
								if v166 {
									v169 = sub_r(v112, v158);
									v172 = ne64(and_r(v146, splat64(2u64 as u64)), splat64(0u64 as u64));
									v173 = and_r(v165, v172);
									v174 = cat_w(v169, R([vdupq_n_u32(0); 8]));
									v175 = bsl_w(v173, v174, v163);
									v176 = orr_r(v164, v173);
									v177 = bic_r(v165, v176);
									v179 = ceq_r(v169, splat(0u32 as u32));
									v180 = and_r(v177, v179);
									v181 = bsl_w(v180, splat64(v27 as u64), v175);
									v182 = orr_r(v176, v180);
									v183 = bic_r(v177, v182);
									v185 = bsl_w(v183, orr_r(splat64(v104 as u64), v174), v181);
									(v134, v135, v136) = (v185, v145, v146);
									break 'b22;
								} else {
									(v134, v135, v136) = (v163, v145, v146);
									break 'b22;
								}
							} else {
								(v134, v135, v136) = (v152, v145, v146);
								break 'b22;
							}
						} else {
							(v134, v135, v136) = (v116, v94, v95);
							break 'b22;
						}
					}
					v137 = bsl_w(v108, v134, v92);
					(v91, v92, v93, v94, v95) = (v108, v137, v134, v135, v136);
					continue 'l5;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b25: {
			v98 = lo::<8, 16>(v92);
			v100 = ceq_r(v98, splat(4294967295u32 as u32));
			v101 = bic_r(v6, v100);
			v102 = any(&v101);
			if v102 {
				'b27: {
					v188 = (((cx.fp as u64 + 0).wrapping_add(first(&v101) as u64 * 152)) as *const u64).read_unaligned();
					v190 = eq64(v19, splat64(v188 as u64));
					v191 = bic_r(v101, v190);
					v192 = (l64(v20)[first(&v101)] as u64);
					v194 = eq64(v20, splat64(v192 as u64));
					v195 = bic_r(v101, v194);
					v196 = orr_r(v191, v195);
					v197 = any(&v196);
					if v197 {
						v202 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v101, v19, v20, v23, 0u32, v98);
						v206 = v202;
						break 'b27;
					} else {
						v204 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v101, v188, v192, v23, 0u32, v98);
						v206 = v204;
						break 'b27;
					}
				}
				'b34: {
					v208 = v206;
					v211 = ne64(and_r(v208, splat64(1u64 as u64)), splat64(0u64 as u64));
					v212 = bic_r(v101, v211);
					v213 = any(&v212);
					if v213 {
						v216 = lo::<8, 16>(shr64(v208, (1u64 as u32) % 64));
						v218 = clt_r(v216, splat(1u32 as u32));
						v219 = bic_r(v212, v218);
						v221 = bsl_r(v212, bsl_r(v219, v216, splat(1u32 as u32)), splat(1u32 as u32));
						v224 = v221;
						break 'b34;
					} else {
						v224 = splat(1u32 as u32);
						break 'b34;
					}
				}
				'b37: {
					v225 = add_r(v98, v224);
					v226 = add_r(v98, splat(1u32 as u32));
					v228 = clt_r(v225, v226);
					v229 = bic_r(v101, v228);
					v230 = bsl_r(v229, v225, v226);
					v232 = false;
					if v232 {
						v241 = splat(16u32 as u32);
						break 'b37;
					} else {
						v237 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v239 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v237 as u64))) as *const u8, iota(0), 152);
						v241 = v239;
						break 'b37;
					}
				}
				'b40: {
					v243 = clt_r(v230, v241);
					v244 = bic_r(v101, v243);
					v245 = bsl_r(v244, v241, v230);
					v247 = clt_r(v245, v226);
					v248 = bic_r(v101, v247);
					v249 = bsl_r(v248, v245, v226);
					if v197 {
						v251 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v101, v19, v20, v23, 0u32, a1);
						v255 = v251;
						break 'b40;
					} else {
						v253 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v101, v188, v192, v23, 0u32, a1);
						v255 = v253;
						break 'b40;
					}
				}
				'b43: {
					v257 = v255;
					v260 = ne64(and_r(v257, splat64(1u64 as u64)), splat64(0u64 as u64));
					v261 = bic_r(v101, v260);
					v262 = any(&v261);
					if v262 {
						v265 = lo::<8, 16>(shr64(v257, (1u64 as u32) % 64));
						v267 = clt_r(v265, splat(1u32 as u32));
						v268 = bic_r(v261, v267);
						v270 = bsl_r(v261, bsl_r(v268, v265, splat(1u32 as u32)), splat(1u32 as u32));
						v273 = v270;
						break 'b43;
					} else {
						v273 = splat(1u32 as u32);
						break 'b43;
					}
				}
				'b46: {
					v274 = add_r(a1, v273);
					v275 = add_r(a1, splat(1u32 as u32));
					v277 = clt_r(v274, v275);
					v278 = bic_r(v101, v277);
					v279 = bsl_r(v278, v274, v275);
					if v232 {
						v288 = splat(16u32 as u32);
						break 'b46;
					} else {
						v284 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v286 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v284 as u64))) as *const u8, iota(0), 152);
						v288 = v286;
						break 'b46;
					}
				}
				v290 = clt_r(v279, v288);
				v291 = bic_r(v101, v290);
				v292 = bsl_r(v291, v288, v279);
				v294 = clt_r(v292, v275);
				v295 = bic_r(v101, v294);
				v296 = bsl_r(v295, v292, v275);
				v298 = clt_r(v296, v249);
				v299 = bic_r(v101, v298);
				v301 = bsl_r(v101, bsl_r(v299, splat(4294967295u32 as u32), v296), splat(4294967295u32 as u32));
				v200 = v301;
				break 'b25;
			} else {
				v200 = splat(4294967295u32 as u32);
				break 'b25;
			}
		}
		return v200;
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
	let mut v19: u64;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: u64;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v27: R<8>;
	let mut v28: bool;
	let mut v30: R<16>;
	let mut v34: R<16>;
	let mut v32: R<16>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v39: bool;
	let mut v42: R<8>;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v47: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v59: u64;
	let mut v61: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	'b3: {
		v2 = k;
		v12 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v2, 152);
		v14 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v15 = add64(v12, splat64(16u64 as u64));
		v16 = fla(cx.fp as u64 + 8, 152);
		v17 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v18 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v19 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v21 = eq64(v14, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = (l64(v15)[first(&v2)] as u64);
		v25 = eq64(v15, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v14, v15, v18, 0u32, a1);
			v34 = v30;
			break 'b3;
		} else {
			v32 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v19, v23, v18, 0u32, a1);
			v34 = v32;
			break 'b3;
		}
	}
	'b6: {
		v37 = ne64(and_r(v34, splat64(1u64 as u64)), splat64(0u64 as u64));
		v38 = bic_r(v2, v37);
		v39 = any(&v38);
		if v39 {
			v42 = lo::<8, 16>(shr64(v34, (1u64 as u32) % 64));
			v44 = clt_r(v42, splat(1u32 as u32));
			v45 = bic_r(v38, v44);
			v47 = bsl_r(v38, bsl_r(v45, v42, splat(1u32 as u32)), splat(1u32 as u32));
			v50 = v47;
			break 'b6;
		} else {
			v50 = splat(1u32 as u32);
			break 'b6;
		}
	}
	v51 = add_r(a1, v50);
	v52 = add_r(a1, splat(1u32 as u32));
	v54 = clt_r(v51, v52);
	v55 = bic_r(v2, v54);
	v56 = bsl_r(v55, v51, v52);
	v59 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
	v61 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v59 as u64))) as *const u8, iota(0), 152);
	v63 = clt_r(v56, v61);
	v64 = bic_r(v2, v63);
	v65 = bsl_r(v64, v61, v56);
	v67 = clt_r(v65, v52);
	v68 = bic_r(v2, v67);
	v69 = bsl_r(v68, v65, v52);
	v71 = clt_r(v69, a2);
	v72 = bic_r(v2, v71);
	return bsl_r(v72, splat(4294967295u32 as u32), v69);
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
	let mut v17: u64;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: u64;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: R<8>;
	let mut v26: bool;
	let mut v28: R<16>;
	let mut v32: R<16>;
	let mut v30: R<16>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v37: bool;
	let mut v40: R<8>;
	let mut v42: R<8>;
	let mut v43: R<8>;
	let mut v45: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v57: u64;
	let mut v59: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	'b3: {
		v2 = k;
		v10 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v2, 152);
		v12 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v13 = add64(v10, splat64(16u64 as u64));
		v14 = fla(cx.fp as u64 + 8, 152);
		v15 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v16 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v17 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v19 = eq64(v12, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(v13)[first(&v2)] as u64);
		v23 = eq64(v13, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v12, v13, v16, 0u32, a1);
			v32 = v28;
			break 'b3;
		} else {
			v30 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v17, v21, v16, 0u32, a1);
			v32 = v30;
			break 'b3;
		}
	}
	'b6: {
		v35 = ne64(and_r(v32, splat64(1u64 as u64)), splat64(0u64 as u64));
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			v40 = lo::<8, 16>(shr64(v32, (1u64 as u32) % 64));
			v42 = clt_r(v40, splat(1u32 as u32));
			v43 = bic_r(v36, v42);
			v45 = bsl_r(v36, bsl_r(v43, v40, splat(1u32 as u32)), splat(1u32 as u32));
			v48 = v45;
			break 'b6;
		} else {
			v48 = splat(1u32 as u32);
			break 'b6;
		}
	}
	v49 = add_r(a1, v48);
	v50 = add_r(a1, splat(1u32 as u32));
	v52 = clt_r(v49, v50);
	v53 = bic_r(v2, v52);
	v54 = bsl_r(v53, v49, v50);
	v57 = ((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
	v59 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v57 as u64))) as *const u8, iota(0), 152);
	v61 = clt_r(v54, v59);
	v62 = bic_r(v2, v61);
	v63 = bsl_r(v62, v59, v54);
	v65 = clt_r(v63, v50);
	v66 = bic_r(v2, v65);
	return bsl_r(v66, v63, v50);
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
	let mut v16: u64;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: u64;
	let mut v22: R<8>;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: bool;
	let mut v27: R<16>;
	let mut v31: R<16>;
	let mut v29: R<16>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: bool;
	let mut v39: R<8>;
	let mut v41: R<8>;
	let mut v42: R<8>;
	let mut v44: R<8>;
	let mut v47: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v2, 152);
		v11 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v12 = add64(v9, splat64(16u64 as u64));
		v13 = fla(cx.fp as u64 + 8, 152);
		v14 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v15 = (((cx.fp as u64 + 8).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v16 = (((cx.fp as u64 + 0).wrapping_add(first(&v2) as u64 * 152)) as *const u64).read_unaligned();
		v18 = eq64(v11, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(v12)[first(&v2)] as u64);
		v22 = eq64(v12, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v11, v12, v15, 0u32, a1);
			v31 = v27;
			break 'b3;
		} else {
			v29 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v16, v20, v15, 0u32, a1);
			v31 = v29;
			break 'b3;
		}
	}
	'b6: {
		v34 = ne64(and_r(v31, splat64(1u64 as u64)), splat64(0u64 as u64));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v39 = lo::<8, 16>(shr64(v31, (1u64 as u32) % 64));
			v41 = clt_r(v39, splat(1u32 as u32));
			v42 = bic_r(v35, v41);
			v44 = bsl_r(v35, bsl_r(v42, v39, splat(1u32 as u32)), splat(1u32 as u32));
			v47 = v44;
			break 'b6;
		} else {
			v47 = splat(1u32 as u32);
			break 'b6;
		}
	}
	v49 = cgt_r(v47, splat(1u32 as u32));
	v50 = bic_r(v2, v49);
	return bsl_r(v50, splat(4294967295u32 as u32), add_r(a1, splat(1u32 as u32)));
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
	let mut v11: u64;
	let mut v13: R<8>;
	let mut v14: R<8>;
	let mut v15: u64;
	let mut v17: R<8>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: bool;
	let mut v22: R<8>;
	let mut v26: R<8>;
	let mut v24: R<8>;
	'b3: {
		v0 = k;
		v4 = fla(cx.fp as u64 + 0, 152);
		cpy(at((cx.fp as u64 + 0), iota(0), 152), l64(a0), &v0, 152);
		v6 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 152);
		v7 = add64(v4, splat64(16u64 as u64));
		v8 = fla(cx.fp as u64 + 8, 152);
		v9 = ld_u64(((cx.fp as u64 + 8)) as *const u8, iota(0), 152);
		v10 = (((cx.fp as u64 + 8).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
		v11 = (((cx.fp as u64 + 0).wrapping_add(first(&v0) as u64 * 152)) as *const u64).read_unaligned();
		v13 = eq64(v6, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(v7)[first(&v0)] as u64);
		v17 = eq64(v7, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = b11_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v6, v7, v10, a1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = b23_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v11, v15, v10, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `tape_number`, called.
#[inline(never)]
unsafe fn b9_tape_number(cx: Cx, k: R<8>, a0: R<16>, a1: R<8>) -> R<8> {
	let mut v11: R<8>;
	let mut v18: u32;
	let mut v25: u64;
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
	let mut v103: R<8>;
	let mut v104: R<16>;
	let mut v107: R<16>;
	let mut v109: u64;
	let mut v111: R<8>;
	let mut v114: R<16>;
	let mut v118: R<8>;
	let mut v119: R<16>;
	let mut v122: R<16>;
	let mut v124: R<8>;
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
	let mut v173: R<16>;
	let mut v162: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: R<16>;
	let mut v169: R<16>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v176: R<8>;
	let mut v186: R<16>;
	let mut v199: R<8>;
	let mut v200: R<16>;
	let mut v188: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: u64;
	let mut v195: R<16>;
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
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: bool;
	let mut v215: R<8>;
	let mut v224: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v236: R<16>;
	let mut v237: R<16>;
	let mut v238: R<16>;
	let mut v239: R<16>;
	let mut v240: u64;
	let mut v241: R<16>;
	let mut v242: R<16>;
	let mut v245: R<16>;
	let mut v247: R<16>;
	let mut v249: R<16>;
	let mut v253: R<16>;
	let mut v254: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: R<16>;
	let mut v265: R<16>;
	let mut v267: R<16>;
	let mut v268: R<16>;
	let mut v270: R<8>;
	let mut v272: R<8>;
	let mut v216: R<8>;
	let mut v276: R<8>;
	let mut v286: R<8>;
	let mut v282: u64;
	let mut v284: R<8>;
	let mut v288: R<8>;
	let mut v291: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v297: R<16>;
	let mut v301: R<16>;
	let mut v331: R<8>;
	let mut v332: R<16>;
	let mut v304: R<8>;
	let mut v306: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v315: R<16>;
	let mut v317: R<8>;
	let mut v318: R<8>;
	let mut v319: u64;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v342: R<8>;
	let mut v338: u64;
	let mut v340: R<8>;
	let mut v346: R<8>;
	'b5: {
		v11 = k;
		v18 = 0u32;
		v25 = 0u64;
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
					v103 = lda_u32(add64(v35, v99), v70);
					v104 = cat_w(v103, R([vdupq_n_u32(0); 8]));
					v107 = v104;
					break 'b12;
				} else {
					v107 = splat64(v25 as u64);
					break 'b12;
				}
			}
			'b15: {
				v109 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v111 = lo::<8, 16>(and_r(v107, splat64(v109 as u64)));
				v114 = add64(v97, cat_w(add_r(v96, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v71 {
					v118 = lda_u32(add64(v35, v114), v70);
					v119 = cat_w(v118, R([vdupq_n_u32(0); 8]));
					v122 = v119;
					break 'b15;
				} else {
					v122 = splat64(v25 as u64);
					break 'b15;
				}
			}
			'b18: {
				v124 = lo::<8, 16>(and_r(v122, splat64(v109 as u64)));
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
						v150 = add_r(v111, mul_r(splat(2u32 as u32), sub_r(v142, splat(1u32 as u32))));
						v152 = clt_r(v150, v124);
						v153 = bic_r(v145, v152);
						v154 = bsl_r(v153, v124, v150);
						v155 = cat_w(v86, R([vdupq_n_u32(0); 8]));
						v157 = add64(v155, cat_w(v154, R([vdupq_n_u32(0); 8])));
						if v146 {
							if v146 {
								v180 = lda_u16(add64(v35, v157), v145);
								v181 = cat_w(v180, R([vdupq_n_u32(0); 8]));
								v173 = v181;
								break 'b26;
							} else {
								v173 = splat64(v25 as u64);
								break 'b26;
							}
						} else {
							v173 = splat64(v25 as u64);
							break 'b26;
						}
					}
					v176 = bsl_r(v145, (lo::<8, 16>(and_r(v173, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v160 = v176;
					break 'b23;
				} else {
					v160 = splat(0u32 as u32);
					break 'b23;
				}
			}
			'b31: {
				v162 = add_r(v111, mul_r(splat(2u32 as u32), v142));
				v164 = clt_r(v162, v124);
				v165 = bic_r(v70, v164);
				v166 = bsl_r(v165, v124, v162);
				v167 = cat_w(v86, R([vdupq_n_u32(0); 8]));
				v169 = add64(v167, cat_w(v166, R([vdupq_n_u32(0); 8])));
				if v71 {
					if v71 {
						v199 = lda_u16(add64(v35, v169), v70);
						v200 = cat_w(v199, R([vdupq_n_u32(0); 8]));
						v186 = v200;
						break 'b31;
					} else {
						v186 = splat64(v25 as u64);
						break 'b31;
					}
				} else {
					v186 = splat64(v25 as u64);
					break 'b31;
				}
			}
			v188 = lo::<8, 16>(and_r(v186, splat64(65535u64 as u64)));
			v190 = add_r(v111, mul_r(splat(2u32 as u32), v140));
			v191 = and_r(a1, splat(255u32 as u32));
			v192 = (9259542123273814144u64 as u64);
			v195 = mul64(cat_w(v191, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v70, v160, splat(v18 as u32), splat(v18 as u32), splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), splat(v18 as u32), v160);
			'l32: loop {
				'b37: {
					v213 = any(&v203);
					if v213 {
						v219 = clt_r(v204, v188);
						v220 = and_r(v203, v219);
						v221 = any(&v220);
						if v221 {
							v224 = add_r(v190, v204);
							v226 = clt_r(v224, v124);
							v227 = and_r(v220, v226);
							v228 = bic_r(v220, v226);
							v230 = bsl_r(v228, v124, bsl_r(v227, v224, v205));
							v231 = bsl_r(v220, v230, v206);
							v236 = lda_u64(add64(v35, add64(v167, cat_w(v231, R([vdupq_n_u32(0); 8])))), v220);
							v237 = bsl_w(v220, v236, v207);
							v238 = bsl_w(v220, v237, v208);
							v239 = bsl_w(v220, v238, v209);
							v240 = (v192 as u64);
							v241 = orr_r(v239, splat64(v240 as u64));
							v242 = v195;
							v245 = sub64(v241, and_r(v242, splat64(((!v240)) as u64)));
							v247 = and_r(mvn_r(v239), v242);
							v249 = mvn_r(eor_r(v239, v242));
							v253 = and_r(splat64(v240 as u64), orr_r(v247, and_r(v249, mvn_r(v245))));
							v254 = sub_r(v188, v204);
							v256 = cge_r(v254, splat(8u32 as u32));
							v257 = and_r(v220, v256);
							v258 = bic_r(v220, v256);
							v259 = bsl_w(v257, v253, v210);
							v265 = bsl_w(v258, and_r(v253, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v254), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v259);
							v267 = v265;
							v268 = { let w0 = l64(v267); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v270 = bsl_r(v220, (lo::<8, 16>(v268)), v211);
							v272 = bsl_r(v220, add_r(v212, v270), v212);
							if v221 {
								v276 = bsl_r(v220, add_r(v204, splat(8u32 as u32)), v204);
								(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v220, v276, v230, v231, v237, v238, v239, v265, v270, v272);
								continue 'l32;
							} else {
								v215 = v272;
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
					v216 = bsl_r(v70, v215, v160);
					if v74 {
						v286 = splat(16u32 as u32);
						break 'b42;
					} else {
						v282 = ((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v284 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v282 as u64))) as *const u8, iota(0), 152);
						v286 = v284;
						break 'b42;
					}
				}
				'b47: {
					v288 = and_r(R(core::array::from_fn(|r| vshlq_u32(v286.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v291 = add_r(v111, mul_r(splat(2u32 as u32), sub_r(v140, splat(1u32 as u32))));
					v293 = clt_r(v291, v124);
					v294 = bic_r(v70, v293);
					v297 = add64(v167, cat_w(bsl_r(v294, v124, v291), R([vdupq_n_u32(0); 8])));
					if v71 {
						if v71 {
							v331 = lda_u16(add64(v35, v297), v70);
							v332 = cat_w(v331, R([vdupq_n_u32(0); 8]));
							v301 = v332;
							break 'b47;
						} else {
							v301 = splat64(v25 as u64);
							break 'b47;
						}
					} else {
						v301 = splat64(v25 as u64);
						break 'b47;
					}
				}
				'b50: {
					v304 = add_r(v190, (lo::<8, 16>(and_r(v301, splat64(65535u64 as u64)))));
					v306 = add_r(v304, mul_r(v216, v288));
					v308 = clt_r(v306, v124);
					v309 = bic_r(v70, v308);
					v315 = lda_u64(add64(v35, add64(v167, cat_w(bsl_r(v309, v124, v306), R([vdupq_n_u32(0); 8])))), v70);
					v317 = cge_r(v288, splat(8u32 as u32));
					v318 = bic_r(v70, v317);
					v319 = (!0u64);
					v326 = lo::<8, 16>(and_r(v315, bsl_w(v318, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v288, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v319 as u64))));
					v327 = sub_r(v61, v66);
					if v74 {
						v342 = splat(16u32 as u32);
						break 'b50;
					} else {
						v338 = ((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64);
						v340 = ld_u32(((cx.fp as u64 + 0).wrapping_add(16u64).wrapping_add((v338 as u64))) as *const u8, iota(0), 152);
						v342 = v340;
						break 'b50;
					}
				}
				v346 = bsl_r(v70, add_r(add_r(v66, mul_r(v327, v342)), v326), v61);
				v77 = v346;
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
	let mut v27: u64;
	let mut v29: R<8>;
	let mut v30: R<8>;
	let mut v31: u64;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: bool;
	let mut v86: R<8>;
	let mut v87: R<16>;
	let mut v88: R<16>;
	let mut v89: R<16>;
	let mut v90: R<16>;
	let mut v39: R<16>;
	let mut v43: R<16>;
	let mut v41: R<16>;
	let mut v91: bool;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v49: R<16>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: bool;
	let mut v95: u64;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: bool;
	let mut v55: R<8>;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: R<16>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: bool;
	let mut v103: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v109: bool;
	let mut v66: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: R<16>;
	let mut v72: R<16>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: R<16>;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v83: R<16>;
	let mut v112: R<8>;
	let mut v113: u64;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v117: u64;
	let mut v119: R<8>;
	let mut v120: R<8>;
	let mut v121: R<8>;
	let mut v122: bool;
	let mut v125: R<16>;
	let mut v126: R<16>;
	let mut v127: R<16>;
	let mut v130: R<16>;
	let mut v131: R<16>;
	let mut v136: R<16>;
	let mut v133: R<16>;
	let mut v134: R<16>;
	let mut v128: R<16>;
	let mut v137: R<16>;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v143: R<16>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: bool;
	let mut v149: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: bool;
	let mut v160: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<16>;
	let mut v166: R<16>;
	let mut v167: R<8>;
	let mut v168: R<8>;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: R<16>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v176: R<16>;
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
			'b6: {
				v26 = sub_r(a1, splat(1u32 as u32));
				v27 = (((cx.fp as u64 + 0).wrapping_add(first(&v23) as u64 * 152)) as *const u64).read_unaligned();
				v29 = eq64(v14, splat64(v27 as u64));
				v30 = bic_r(v23, v29);
				v31 = (l64(v15)[first(&v23)] as u64);
				v33 = eq64(v15, splat64(v31 as u64));
				v34 = bic_r(v23, v33);
				v35 = orr_r(v30, v34);
				v36 = any(&v35);
				if v36 {
					v39 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, v14, v15, v18, 0u32, v26);
					v43 = v39;
					break 'b6;
				} else {
					v41 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, v27, v31, v18, 0u32, v26);
					v43 = v41;
					break 'b6;
				}
			}
			v46 = eq64(and_r(v43, splat64(1u64 as u64)), splat64(0u64 as u64));
			v47 = and_r(v23, v46);
			v49 = bsl_w(v47, cat_w(v26, R([vdupq_n_u32(0); 8])), splat64(v22 as u64));
			v50 = orr_r(v21, v47);
			v51 = bic_r(v23, v50);
			v52 = any(&v51);
			if v52 {
				v55 = lo::<8, 16>(shr64(v43, (2u64 as u32) % 64));
				v58 = cge_r(sub_r(v55, splat(1u32 as u32)), a1);
				v59 = and_r(v51, v58);
				v60 = bsl_w(v59, splat64(v22 as u64), v49);
				v61 = orr_r(v50, v59);
				v62 = bic_r(v51, v61);
				v63 = any(&v62);
				if v63 {
					v66 = sub_r(a1, v55);
					v69 = ne64(and_r(v43, splat64(2u64 as u64)), splat64(0u64 as u64));
					v70 = and_r(v62, v69);
					v71 = cat_w(v66, R([vdupq_n_u32(0); 8]));
					v72 = bsl_w(v70, v71, v60);
					v73 = orr_r(v61, v70);
					v74 = bic_r(v62, v73);
					v76 = ceq_r(v66, splat(0u32 as u32));
					v77 = and_r(v74, v76);
					v78 = bsl_w(v77, splat64(v22 as u64), v72);
					v79 = orr_r(v73, v77);
					v80 = bic_r(v74, v79);
					v83 = bsl_w(v80, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v71), v78);
					(v86, v87, v88, v89, v90) = (v4, v83, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				} else {
					(v86, v87, v88, v89, v90) = (v4, v60, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
					break 'b5;
				}
			} else {
				(v86, v87, v88, v89, v90) = (v4, v49, splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
				break 'b5;
			}
		} else {
			(v86, v87, v88, v89, v90) = (v4, splat64(v22 as u64), splat64(v10 as u64), splat64(v10 as u64), splat64(v10 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b13: {
			v91 = any(&v86);
			if v91 {
				v95 = 1u64.wrapping_shl(32u64 as u32);
				v98 = ne64(and_r(v87, splat64(v95 as u64)), splat64(0u64 as u64));
				v99 = and_r(v86, v98);
				v100 = any(&v99);
				if v100 {
					'b20: {
						v103 = lo::<8, 16>(v87);
						v105 = ceq_r(v103, splat(0u32 as u32));
						v106 = and_r(v99, v105);
						v107 = bsl_w(v106, splat64(v22 as u64), v88);
						v108 = bic_r(v99, v106);
						v109 = any(&v108);
						if v109 {
							'b21: {
								v112 = sub_r(v103, splat(1u32 as u32));
								v113 = (((cx.fp as u64 + 0).wrapping_add(first(&v108) as u64 * 152)) as *const u64).read_unaligned();
								v115 = eq64(v14, splat64(v113 as u64));
								v116 = bic_r(v108, v115);
								v117 = (l64(v15)[first(&v108)] as u64);
								v119 = eq64(v15, splat64(v117 as u64));
								v120 = bic_r(v108, v119);
								v121 = orr_r(v116, v120);
								v122 = any(&v121);
								if v122 {
									v130 = b12_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v108, v14, v15, v18, 0u32, v112);
									v131 = bsl_w(v108, v130, v89);
									v136 = v131;
									break 'b21;
								} else {
									v133 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v108, v113, v117, v18, 0u32, v112);
									v134 = bsl_w(v108, v133, v89);
									v136 = v134;
									break 'b21;
								}
							}
							v137 = bsl_w(v108, v136, v90);
							v140 = eq64(and_r(v137, splat64(1u64 as u64)), splat64(0u64 as u64));
							v141 = and_r(v108, v140);
							v143 = bsl_w(v141, cat_w(v112, R([vdupq_n_u32(0); 8])), v107);
							v144 = orr_r(v106, v141);
							v145 = bic_r(v108, v144);
							v146 = any(&v145);
							if v146 {
								v149 = lo::<8, 16>(shr64(v137, (2u64 as u32) % 64));
								v152 = cge_r(sub_r(v149, splat(1u32 as u32)), v103);
								v153 = and_r(v145, v152);
								v154 = bsl_w(v153, splat64(v22 as u64), v143);
								v155 = orr_r(v144, v153);
								v156 = bic_r(v145, v155);
								v157 = any(&v156);
								if v157 {
									v160 = sub_r(v103, v149);
									v163 = ne64(and_r(v137, splat64(2u64 as u64)), splat64(0u64 as u64));
									v164 = and_r(v156, v163);
									v165 = cat_w(v160, R([vdupq_n_u32(0); 8]));
									v166 = bsl_w(v164, v165, v154);
									v167 = orr_r(v155, v164);
									v168 = bic_r(v156, v167);
									v170 = ceq_r(v160, splat(0u32 as u32));
									v171 = and_r(v168, v170);
									v172 = bsl_w(v171, splat64(v22 as u64), v166);
									v173 = orr_r(v167, v171);
									v174 = bic_r(v168, v173);
									v176 = bsl_w(v174, orr_r(splat64(v95 as u64), v165), v172);
									(v125, v126, v127) = (v176, v136, v137);
									break 'b20;
								} else {
									(v125, v126, v127) = (v154, v136, v137);
									break 'b20;
								}
							} else {
								(v125, v126, v127) = (v143, v136, v137);
								break 'b20;
							}
						} else {
							(v125, v126, v127) = (v107, v89, v90);
							break 'b20;
						}
					}
					v128 = bsl_w(v99, v125, v87);
					(v86, v87, v88, v89, v90) = (v99, v128, v125, v126, v127);
					continue 'l5;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return (lo::<8, 16>(v87));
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
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v157: R<16>;
	let mut v159: u64;
	let mut v161: R<8>;
	let mut v164: R<16>;
	let mut v168: R<8>;
	let mut v169: R<16>;
	let mut v172: R<16>;
	let mut v174: R<8>;
	let mut v176: bool;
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
	let mut v225: R<16>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<16>;
	let mut v221: R<16>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v228: R<8>;
	let mut v238: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v240: R<8>;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: u64;
	let mut v247: R<16>;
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
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v267: R<8>;
	let mut v276: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v282: R<8>;
	let mut v283: R<8>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: R<16>;
	let mut v292: u64;
	let mut v293: R<16>;
	let mut v294: R<16>;
	let mut v297: R<16>;
	let mut v299: R<16>;
	let mut v301: R<16>;
	let mut v305: R<16>;
	let mut v306: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v311: R<16>;
	let mut v317: R<16>;
	let mut v319: R<16>;
	let mut v320: R<16>;
	let mut v322: R<8>;
	let mut v324: R<8>;
	let mut v268: R<8>;
	let mut v328: R<8>;
	let mut v338: R<8>;
	let mut v336: R<8>;
	let mut v340: u32;
	let mut v342: R<8>;
	let mut v345: R<8>;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v351: R<16>;
	let mut v355: R<16>;
	let mut v382: R<8>;
	let mut v383: R<16>;
	let mut v358: R<8>;
	let mut v360: R<8>;
	let mut v362: R<8>;
	let mut v363: R<8>;
	let mut v369: R<16>;
	let mut v371: R<8>;
	let mut v372: R<8>;
	let mut v378: R<16>;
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
					v153 = lda_u32(add64(a0, v149), v99);
					v154 = cat_w(v153, R([vdupq_n_u32(0); 8]));
					v157 = v154;
					break 'b18;
				} else {
					v157 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v159 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v161 = lo::<8, 16>(and_r(v157, splat64(v159 as u64)));
				v164 = add64(v147, cat_w(add_r(v146, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v101 {
					v168 = lda_u32(add64(a0, v164), v99);
					v169 = cat_w(v168, R([vdupq_n_u32(0); 8]));
					v172 = v169;
					break 'b21;
				} else {
					v172 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v174 = lo::<8, 16>(and_r(v172, splat64(v159 as u64)));
				v176 = false;
				if v176 {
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
						v202 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v194, splat(1u32 as u32))));
						v204 = clt_r(v202, v174);
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v174, v202);
						v207 = cat_w(v132, R([vdupq_n_u32(0); 8]));
						v209 = add64(v207, cat_w(v206, R([vdupq_n_u32(0); 8])));
						if v198 {
							if v198 {
								v232 = lda_u16(add64(a0, v209), v197);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 8]));
								v225 = v233;
								break 'b32;
							} else {
								v225 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v225 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v228 = bsl_r(v197, (lo::<8, 16>(and_r(v225, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v212 = v228;
					break 'b29;
				} else {
					v212 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v214 = add_r(v161, mul_r(splat(2u32 as u32), v194));
				v216 = clt_r(v214, v174);
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v174, v214);
				v219 = cat_w(v132, R([vdupq_n_u32(0); 8]));
				v221 = add64(v219, cat_w(v218, R([vdupq_n_u32(0); 8])));
				if v101 {
					if v101 {
						v251 = lda_u16(add64(a0, v221), v99);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 8]));
						v238 = v252;
						break 'b37;
					} else {
						v238 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v238 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v240 = lo::<8, 16>(and_r(v238, splat64(65535u64 as u64)));
			v242 = add_r(v161, mul_r(splat(2u32 as u32), v192));
			v243 = and_r(a4, splat(255u32 as u32));
			v244 = (9259542123273814144u64 as u64);
			v247 = mul64(cat_w(v243, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v271 = clt_r(v256, v240);
						v272 = and_r(v255, v271);
						v273 = any(&v272);
						if v273 {
							v276 = add_r(v242, v256);
							v278 = clt_r(v276, v174);
							v279 = and_r(v272, v278);
							v280 = bic_r(v272, v278);
							v282 = bsl_r(v280, v174, bsl_r(v279, v276, v257));
							v283 = bsl_r(v272, v282, v258);
							v288 = lda_u64(add64(a0, add64(v219, cat_w(v283, R([vdupq_n_u32(0); 8])))), v272);
							v289 = bsl_w(v272, v288, v259);
							v290 = bsl_w(v272, v289, v260);
							v291 = bsl_w(v272, v290, v261);
							v292 = (v244 as u64);
							v293 = orr_r(v291, splat64(v292 as u64));
							v294 = v247;
							v297 = sub64(v293, and_r(v294, splat64(((!v292)) as u64)));
							v299 = and_r(mvn_r(v291), v294);
							v301 = mvn_r(eor_r(v291, v294));
							v305 = and_r(splat64(v292 as u64), orr_r(v299, and_r(v301, mvn_r(v297))));
							v306 = sub_r(v240, v256);
							v308 = cge_r(v306, splat(8u32 as u32));
							v309 = and_r(v272, v308);
							v310 = bic_r(v272, v308);
							v311 = bsl_w(v309, v305, v262);
							v317 = bsl_w(v310, and_r(v305, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v306), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v311);
							v319 = v317;
							v320 = { let w0 = l64(v319); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v322 = bsl_r(v272, (lo::<8, 16>(v320)), v263);
							v324 = bsl_r(v272, add_r(v264, v322), v264);
							if v273 {
								v328 = bsl_r(v272, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v272, v328, v282, v283, v289, v290, v291, v317, v322, v324);
								continue 'l38;
							} else {
								v267 = v324;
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
					v268 = bsl_r(v99, v267, v212);
					if v176 {
						v338 = splat(16u32 as u32);
						break 'b48;
					} else {
						v336 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
						v338 = v336;
						break 'b48;
					}
				}
				'b53: {
					v340 = (v115.wrapping_add(16u32) & 31u32);
					v342 = and_r(R(core::array::from_fn(|r| vshlq_u32(v338.0[r], vdupq_n_s32(-(((v340 as u32) % 32) as i32))))), splat(15u32 as u32));
					v345 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v347 = clt_r(v345, v174);
					v348 = bic_r(v99, v347);
					v351 = add64(v219, cat_w(bsl_r(v348, v174, v345), R([vdupq_n_u32(0); 8])));
					if v101 {
						if v101 {
							v382 = lda_u16(add64(a0, v351), v99);
							v383 = cat_w(v382, R([vdupq_n_u32(0); 8]));
							v355 = v383;
							break 'b53;
						} else {
							v355 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v355 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v358 = add_r(v242, (lo::<8, 16>(and_r(v355, splat64(65535u64 as u64)))));
				v360 = add_r(v358, mul_r(v268, v342));
				v362 = clt_r(v360, v174);
				v363 = bic_r(v99, v362);
				v369 = lda_u64(add64(a0, add64(v219, cat_w(bsl_r(v363, v174, v360), R([vdupq_n_u32(0); 8])))), v99);
				v371 = cge_r(v342, splat(8u32 as u32));
				v372 = bic_r(v99, v371);
				v378 = and_r(v369, bsl_w(v372, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v342, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64)));
				v122 = v378;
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

/// `tape_next`, called.
#[inline(never)]
unsafe fn b14_tape_next(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v6: R<8>;
	let mut v12: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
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
	let mut v77: R<16>;
	let mut v78: R<16>;
	let mut v79: R<16>;
	let mut v44: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<16>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: bool;
	let mut v80: bool;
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
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: bool;
	let mut v116: R<16>;
	let mut v117: R<16>;
	let mut v118: R<16>;
	let mut v170: R<16>;
	let mut v172: R<16>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: bool;
	let mut v180: R<8>;
	let mut v121: R<16>;
	let mut v122: R<16>;
	let mut v127: R<16>;
	let mut v124: R<16>;
	let mut v125: R<16>;
	let mut v119: R<16>;
	let mut v183: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v188: R<8>;
	let mut v191: R<8>;
	let mut v128: R<16>;
	let mut v131: R<8>;
	let mut v132: R<8>;
	let mut v134: R<16>;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v137: bool;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v199: bool;
	let mut v140: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: R<16>;
	let mut v146: R<8>;
	let mut v147: R<8>;
	let mut v148: bool;
	let mut v208: u32;
	let mut v206: u32;
	let mut v151: R<8>;
	let mut v154: R<8>;
	let mut v155: R<8>;
	let mut v156: R<16>;
	let mut v157: R<16>;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v167: R<16>;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<16>;
	let mut v219: R<16>;
	let mut v222: R<8>;
	let mut v223: R<8>;
	let mut v224: bool;
	let mut v227: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v232: R<8>;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v250: u32;
	let mut v248: u32;
	let mut v252: R<8>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v263: R<8>;
	'b5: {
		v6 = k;
		v12 = 0u64;
		v17 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v6)] as *const u8, (v17 as u64) as *mut u8, 152); }
		v19 = (((v17 as u64)) as *const u64).read_unaligned();
		v20 = v17.wrapping_add(16u64);
		v21 = (cx.fp as u64 + 8);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v24 = ceq_r(a1, splat(0u32 as u32));
		v25 = and_r(v6, v24);
		v26 = (4294967295u32 as u64);
		v27 = bic_r(v6, v25);
		v28 = any(&v27);
		if v28 {
			v30 = sub_r(a1, splat(1u32 as u32));
			v31 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v27, v19, v20, v22, 0u32, v30);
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
					(v75, v76, v77, v78, v79) = (v6, v72, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				} else {
					(v75, v76, v77, v78, v79) = (v6, v49, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
					break 'b5;
				}
			} else {
				(v75, v76, v77, v78, v79) = (v6, v37, splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
				break 'b5;
			}
		} else {
			(v75, v76, v77, v78, v79) = (v6, splat64(v26 as u64), splat64(v12 as u64), splat64(v12 as u64), splat64(v12 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v80 = any(&v75);
			if v80 {
				v88 = 1u64.wrapping_shl(32u64 as u32);
				v91 = ne64(and_r(v76, splat64(v88 as u64)), splat64(0u64 as u64));
				v92 = and_r(v75, v91);
				v93 = any(&v92);
				if v93 {
					'b19: {
						v96 = lo::<8, 16>(v76);
						v98 = ceq_r(v96, splat(0u32 as u32));
						v99 = and_r(v92, v98);
						v100 = bsl_w(v99, splat64(v26 as u64), v77);
						v101 = bic_r(v92, v99);
						v102 = any(&v101);
						if v102 {
							'b23: {
								v105 = sub_r(v96, splat(1u32 as u32));
								v107 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
								v108 = bic_r(v101, v107);
								v110 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
								v111 = bic_r(v101, v110);
								v112 = orr_r(v108, v111);
								v113 = any(&v112);
								if v113 {
									v121 = b25_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v101, v19, v20, v22, 0u32, v105);
									v122 = bsl_w(v101, v121, v78);
									v127 = v122;
									break 'b23;
								} else {
									v124 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v101, v19, v20, v22, 0u32, v105);
									v125 = bsl_w(v101, v124, v78);
									v127 = v125;
									break 'b23;
								}
							}
							v128 = bsl_w(v101, v127, v79);
							v131 = eq64(and_r(v128, splat64(1u64 as u64)), splat64(0u64 as u64));
							v132 = and_r(v101, v131);
							v134 = bsl_w(v132, cat_w(v105, R([vdupq_n_u32(0); 8])), v100);
							v135 = orr_r(v99, v132);
							v136 = bic_r(v101, v135);
							v137 = any(&v136);
							if v137 {
								v140 = lo::<8, 16>(shr64(v128, (2u64 as u32) % 64));
								v143 = cge_r(sub_r(v140, splat(1u32 as u32)), v96);
								v144 = and_r(v136, v143);
								v145 = bsl_w(v144, splat64(v26 as u64), v134);
								v146 = orr_r(v135, v144);
								v147 = bic_r(v136, v146);
								v148 = any(&v147);
								if v148 {
									v151 = sub_r(v96, v140);
									v154 = ne64(and_r(v128, splat64(2u64 as u64)), splat64(0u64 as u64));
									v155 = and_r(v147, v154);
									v156 = cat_w(v151, R([vdupq_n_u32(0); 8]));
									v157 = bsl_w(v155, v156, v145);
									v158 = orr_r(v146, v155);
									v159 = bic_r(v147, v158);
									v161 = ceq_r(v151, splat(0u32 as u32));
									v162 = and_r(v159, v161);
									v163 = bsl_w(v162, splat64(v26 as u64), v157);
									v164 = orr_r(v158, v162);
									v165 = bic_r(v159, v164);
									v167 = bsl_w(v165, orr_r(splat64(v88 as u64), v156), v163);
									(v116, v117, v118) = (v167, v127, v128);
									break 'b19;
								} else {
									(v116, v117, v118) = (v145, v127, v128);
									break 'b19;
								}
							} else {
								(v116, v117, v118) = (v134, v127, v128);
								break 'b19;
							}
						} else {
							(v116, v117, v118) = (v100, v78, v79);
							break 'b19;
						}
					}
					v119 = bsl_w(v92, v116, v76);
					(v75, v76, v77, v78, v79) = (v92, v119, v116, v117, v118);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		'b22: {
			v82 = lo::<8, 16>(v76);
			v84 = ceq_r(v82, splat(4294967295u32 as u32));
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b24: {
					v170 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v85, v19, v20, v22, 0u32, v82);
					v172 = v170;
					v175 = ne64(and_r(v172, splat64(1u64 as u64)), splat64(0u64 as u64));
					v176 = bic_r(v85, v175);
					v177 = any(&v176);
					if v177 {
						v183 = lo::<8, 16>(shr64(v172, (1u64 as u32) % 64));
						v185 = clt_r(v183, splat(1u32 as u32));
						v186 = bic_r(v176, v185);
						v188 = bsl_r(v176, bsl_r(v186, v183, splat(1u32 as u32)), splat(1u32 as u32));
						v191 = v188;
						break 'b24;
					} else {
						v191 = splat(1u32 as u32);
						break 'b24;
					}
				}
				'b31: {
					v192 = add_r(v82, v191);
					v193 = add_r(v82, splat(1u32 as u32));
					v195 = clt_r(v192, v193);
					v196 = bic_r(v85, v195);
					v197 = bsl_r(v196, v192, v193);
					v199 = false;
					if v199 {
						v208 = 16u32;
						break 'b31;
					} else {
						v206 = (((v20.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v208 = v206;
						break 'b31;
					}
				}
				'b34: {
					v210 = clt_r(v197, splat(v208 as u32));
					v211 = bic_r(v85, v210);
					v212 = bsl_r(v211, splat(v208 as u32), v197);
					v214 = clt_r(v212, v193);
					v215 = bic_r(v85, v214);
					v216 = bsl_r(v215, v212, v193);
					v217 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v85, v19, v20, v22, 0u32, a1);
					v219 = v217;
					v222 = ne64(and_r(v219, splat64(1u64 as u64)), splat64(0u64 as u64));
					v223 = bic_r(v85, v222);
					v224 = any(&v223);
					if v224 {
						v227 = lo::<8, 16>(shr64(v219, (1u64 as u32) % 64));
						v229 = clt_r(v227, splat(1u32 as u32));
						v230 = bic_r(v223, v229);
						v232 = bsl_r(v223, bsl_r(v230, v227, splat(1u32 as u32)), splat(1u32 as u32));
						v235 = v232;
						break 'b34;
					} else {
						v235 = splat(1u32 as u32);
						break 'b34;
					}
				}
				'b37: {
					v236 = add_r(a1, v235);
					v237 = add_r(a1, splat(1u32 as u32));
					v239 = clt_r(v236, v237);
					v240 = bic_r(v85, v239);
					v241 = bsl_r(v240, v236, v237);
					if v199 {
						v250 = 16u32;
						break 'b37;
					} else {
						v248 = (((v20.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v250 = v248;
						break 'b37;
					}
				}
				v252 = clt_r(v241, splat(v250 as u32));
				v253 = bic_r(v85, v252);
				v254 = bsl_r(v253, splat(v250 as u32), v241);
				v256 = clt_r(v254, v237);
				v257 = bic_r(v85, v256);
				v258 = bsl_r(v257, v254, v237);
				v260 = clt_r(v258, v216);
				v261 = bic_r(v85, v260);
				v263 = bsl_r(v85, bsl_r(v261, splat(4294967295u32 as u32), v258), splat(4294967295u32 as u32));
				v180 = v263;
				break 'b22;
			} else {
				v180 = splat(4294967295u32 as u32);
				break 'b22;
			}
		}
		return v180;
	}
}

/// `tape_siblings_end`, called.
#[inline(never)]
unsafe fn b15_tape_siblings_end(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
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
		v5 = b22_tape_parent(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1);
		v7 = ceq_r(v5, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v8, a0, v5);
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

/// `tape_next_in`, called.
#[inline(never)]
unsafe fn b16_tape_next_in(cx: Cx, k: R<8>, a0: u64, a1: R<8>, a2: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<16>;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: bool;
	let mut v26: R<8>;
	let mut v28: R<8>;
	let mut v29: R<8>;
	let mut v31: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v38: R<8>;
	let mut v39: R<8>;
	let mut v40: R<8>;
	let mut v45: u32;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	'b3: {
		v2 = k;
		v12 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v2)] as *const u8, (v12 as u64) as *mut u8, 152); }
		v14 = (((v12 as u64)) as *const u64).read_unaligned();
		v15 = v12.wrapping_add(16u64);
		v16 = (cx.fp as u64 + 8);
		v17 = (((v16 as u64)) as *const u64).read_unaligned();
		v18 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v2, v14, v15, v17, 0u32, a1);
		v21 = ne64(and_r(v18, splat64(1u64 as u64)), splat64(0u64 as u64));
		v22 = bic_r(v2, v21);
		v23 = any(&v22);
		if v23 {
			v26 = lo::<8, 16>(shr64(v18, (1u64 as u32) % 64));
			v28 = clt_r(v26, splat(1u32 as u32));
			v29 = bic_r(v22, v28);
			v31 = bsl_r(v22, bsl_r(v29, v26, splat(1u32 as u32)), splat(1u32 as u32));
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v35 = add_r(a1, v34);
	v36 = add_r(a1, splat(1u32 as u32));
	v38 = clt_r(v35, v36);
	v39 = bic_r(v2, v38);
	v40 = bsl_r(v39, v35, v36);
	v45 = (((v15.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v47 = clt_r(v40, splat(v45 as u32));
	v48 = bic_r(v2, v47);
	v49 = bsl_r(v48, splat(v45 as u32), v40);
	v51 = clt_r(v49, v36);
	v52 = bic_r(v2, v51);
	v53 = bsl_r(v52, v49, v36);
	v55 = clt_r(v53, a2);
	v56 = bic_r(v2, v55);
	return bsl_r(v56, splat(4294967295u32 as u32), v53);
}

/// `tape_flags`, called.
#[inline(never)]
unsafe fn b17_tape_flags(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v4: R<16>;
	let mut v6: R<8>;
	v0 = k;
	v4 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
	v6 = lda_u8(add64(v4, splat64(4u64 as u64)), v0);
	return v6;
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

/// `tape_first_child`, called.
#[inline(never)]
unsafe fn b19_tape_first_child(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<16>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: bool;
	let mut v23: R<8>;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v28: R<8>;
	let mut v31: R<8>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64 + 0);
		{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v2)] as *const u8, (v9 as u64) as *mut u8, 152); }
		v11 = (((v9 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(16u64);
		v13 = (cx.fp as u64 + 8);
		v14 = (((v13 as u64)) as *const u64).read_unaligned();
		v15 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v11, v12, v14, 0u32, a1);
		v18 = ne64(and_r(v15, splat64(1u64 as u64)), splat64(0u64 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v23 = lo::<8, 16>(shr64(v15, (1u64 as u32) % 64));
			v25 = clt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v19, v25);
			v28 = bsl_r(v19, bsl_r(v26, v23, splat(1u32 as u32)), splat(1u32 as u32));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v33 = cgt_r(v31, splat(1u32 as u32));
	v34 = bic_r(v2, v33);
	return bsl_r(v34, splat(4294967295u32 as u32), add_r(a1, splat(1u32 as u32)));
}

/// `tape_size`, called.
#[inline(never)]
unsafe fn b20_tape_size(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v0: R<8>;
	let mut v4: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: R<8>;
	v0 = k;
	v4 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 32]; core::ptr::copy(f[first(&v0)] as *const u8, (v4 as u64) as *mut u8, 152); }
	v6 = (((v4 as u64)) as *const u64).read_unaligned();
	v7 = v4.wrapping_add(16u64);
	v8 = (cx.fp as u64 + 8);
	v9 = (((v8 as u64)) as *const u64).read_unaligned();
	v10 = b23_clif_tape_size(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v6, v7, v9, a1);
	return v10;
}

/// `tape_number`, called.
#[inline(never)]
unsafe fn b21_tape_number(cx: Cx, k: R<8>, a0: u64, a1: R<8>) -> R<8> {
	let mut v11: R<8>;
	let mut v18: u32;
	let mut v25: u64;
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
	let mut v103: R<8>;
	let mut v104: R<16>;
	let mut v107: R<16>;
	let mut v109: u64;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v114: R<16>;
	let mut v118: R<8>;
	let mut v119: R<16>;
	let mut v122: R<16>;
	let mut v124: R<8>;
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
	let mut v173: R<16>;
	let mut v162: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: u64;
	let mut v169: R<16>;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v176: R<8>;
	let mut v186: R<16>;
	let mut v199: R<8>;
	let mut v200: R<16>;
	let mut v188: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: u64;
	let mut v195: R<16>;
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
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: bool;
	let mut v215: R<8>;
	let mut v224: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v236: R<16>;
	let mut v237: R<16>;
	let mut v238: R<16>;
	let mut v239: R<16>;
	let mut v240: u64;
	let mut v241: R<16>;
	let mut v242: R<16>;
	let mut v245: R<16>;
	let mut v247: R<16>;
	let mut v249: R<16>;
	let mut v253: R<16>;
	let mut v254: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: R<16>;
	let mut v265: R<16>;
	let mut v267: R<16>;
	let mut v268: R<16>;
	let mut v270: R<8>;
	let mut v272: R<8>;
	let mut v216: R<8>;
	let mut v276: R<8>;
	let mut v286: u32;
	let mut v284: u32;
	let mut v288: u32;
	let mut v291: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v297: R<16>;
	let mut v301: R<16>;
	let mut v331: R<8>;
	let mut v332: R<16>;
	let mut v304: R<8>;
	let mut v306: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v315: R<16>;
	let mut v317: R<8>;
	let mut v318: R<8>;
	let mut v319: u64;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v342: u32;
	let mut v340: u32;
	let mut v346: R<8>;
	'b5: {
		v11 = k;
		v18 = 0u32;
		v25 = 0u64;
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
					v103 = ld_u32((0u64.wrapping_add((v97 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v96), 1);
					v104 = cat_w(v103, R([vdupq_n_u32(0); 8]));
					v107 = v104;
					break 'b12;
				} else {
					v107 = splat64(v25 as u64);
					break 'b12;
				}
			}
			'b15: {
				v109 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v111 = lo::<8, 16>(and_r(v107, splat64(v109 as u64)));
				v112 = add_r(v96, splat(4u32 as u32));
				v114 = add64(splat64(v97 as u64), cat_w(v112, R([vdupq_n_u32(0); 8])));
				if v71 {
					v118 = ld_u32((0u64.wrapping_add((v97 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v112), 1);
					v119 = cat_w(v118, R([vdupq_n_u32(0); 8]));
					v122 = v119;
					break 'b15;
				} else {
					v122 = splat64(v25 as u64);
					break 'b15;
				}
			}
			'b18: {
				v124 = lo::<8, 16>(and_r(v122, splat64(v109 as u64)));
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
						v150 = add_r(v111, mul_r(splat(2u32 as u32), sub_r(v142, splat(1u32 as u32))));
						v152 = clt_r(v150, v124);
						v153 = bic_r(v145, v152);
						v154 = bsl_r(v153, v124, v150);
						v155 = (v86 as u64);
						v157 = add64(splat64(v155 as u64), cat_w(v154, R([vdupq_n_u32(0); 8])));
						if v146 {
							if v146 {
								v180 = ld_u16((0u64.wrapping_add((v155 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v145, v154), 1);
								v181 = cat_w(v180, R([vdupq_n_u32(0); 8]));
								v173 = v181;
								break 'b26;
							} else {
								v173 = splat64(v25 as u64);
								break 'b26;
							}
						} else {
							v173 = splat64(v25 as u64);
							break 'b26;
						}
					}
					v176 = bsl_r(v145, (lo::<8, 16>(and_r(v173, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v160 = v176;
					break 'b23;
				} else {
					v160 = splat(0u32 as u32);
					break 'b23;
				}
			}
			'b31: {
				v162 = add_r(v111, mul_r(splat(2u32 as u32), v142));
				v164 = clt_r(v162, v124);
				v165 = bic_r(v70, v164);
				v166 = bsl_r(v165, v124, v162);
				v167 = (v86 as u64);
				v169 = add64(splat64(v167 as u64), cat_w(v166, R([vdupq_n_u32(0); 8])));
				if v71 {
					if v71 {
						v199 = ld_u16((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v166), 1);
						v200 = cat_w(v199, R([vdupq_n_u32(0); 8]));
						v186 = v200;
						break 'b31;
					} else {
						v186 = splat64(v25 as u64);
						break 'b31;
					}
				} else {
					v186 = splat64(v25 as u64);
					break 'b31;
				}
			}
			v188 = lo::<8, 16>(and_r(v186, splat64(65535u64 as u64)));
			v190 = add_r(v111, mul_r(splat(2u32 as u32), v140));
			v191 = and_r(a1, splat(255u32 as u32));
			v192 = (9259542123273814144u64 as u64);
			v195 = mul64(cat_w(v191, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v70, v160, splat(v18 as u32), splat(v18 as u32), splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), splat(v18 as u32), v160);
			'l32: loop {
				'b37: {
					v213 = any(&v203);
					if v213 {
						v219 = clt_r(v204, v188);
						v220 = and_r(v203, v219);
						v221 = any(&v220);
						if v221 {
							v224 = add_r(v190, v204);
							v226 = clt_r(v224, v124);
							v227 = and_r(v220, v226);
							v228 = bic_r(v220, v226);
							v230 = bsl_r(v228, v124, bsl_r(v227, v224, v205));
							v231 = bsl_r(v220, v230, v206);
							v236 = ld_u64((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v220, v231), 1);
							v237 = bsl_w(v220, v236, v207);
							v238 = bsl_w(v220, v237, v208);
							v239 = bsl_w(v220, v238, v209);
							v240 = (v192 as u64);
							v241 = orr_r(v239, splat64(v240 as u64));
							v242 = v195;
							v245 = sub64(v241, and_r(v242, splat64(((!v240)) as u64)));
							v247 = and_r(mvn_r(v239), v242);
							v249 = mvn_r(eor_r(v239, v242));
							v253 = and_r(splat64(v240 as u64), orr_r(v247, and_r(v249, mvn_r(v245))));
							v254 = sub_r(v188, v204);
							v256 = cge_r(v254, splat(8u32 as u32));
							v257 = and_r(v220, v256);
							v258 = bic_r(v220, v256);
							v259 = bsl_w(v257, v253, v210);
							v265 = bsl_w(v258, and_r(v253, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v254), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v259);
							v267 = v265;
							v268 = { let w0 = l64(v267); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v270 = bsl_r(v220, (lo::<8, 16>(v268)), v211);
							v272 = bsl_r(v220, add_r(v212, v270), v212);
							if v221 {
								v276 = bsl_r(v220, add_r(v204, splat(8u32 as u32)), v204);
								(v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v220, v276, v230, v231, v237, v238, v239, v265, v270, v272);
								continue 'l32;
							} else {
								v215 = v272;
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
					v216 = bsl_r(v70, v215, v160);
					if v74 {
						v286 = 16u32;
						break 'b42;
					} else {
						v284 = (((v36.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v286 = v284;
						break 'b42;
					}
				}
				'b47: {
					v288 = (v286.wrapping_shr(16u32 as u32) & 15u32);
					v291 = add_r(v111, mul_r(splat(2u32 as u32), sub_r(v140, splat(1u32 as u32))));
					v293 = clt_r(v291, v124);
					v294 = bic_r(v70, v293);
					v295 = bsl_r(v294, v124, v291);
					v297 = add64(splat64(v167 as u64), cat_w(v295, R([vdupq_n_u32(0); 8])));
					if v71 {
						if v71 {
							v331 = ld_u16((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v295), 1);
							v332 = cat_w(v331, R([vdupq_n_u32(0); 8]));
							v301 = v332;
							break 'b47;
						} else {
							v301 = splat64(v25 as u64);
							break 'b47;
						}
					} else {
						v301 = splat64(v25 as u64);
						break 'b47;
					}
				}
				'b50: {
					v304 = add_r(v190, (lo::<8, 16>(and_r(v301, splat64(65535u64 as u64)))));
					v306 = add_r(v304, mul_r(v216, splat(v288 as u32)));
					v308 = clt_r(v306, v124);
					v309 = bic_r(v70, v308);
					v310 = bsl_r(v309, v124, v306);
					v315 = ld_u64((0u64.wrapping_add((v167 as u64)).wrapping_add((v35 as u64))) as *const u8, ix_on(v70, v310), 1);
					v317 = splat(if ((v288 >= 8u32)) { u32::MAX } else { 0 });
					v318 = bic_r(v70, v317);
					v319 = (!0u64);
					v326 = lo::<8, 16>(and_r(v315, bsl_w(v318, splat64(1u64.wrapping_shl(((v288.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v319 as u64))));
					v327 = sub_r(v61, splat(v66 as u32));
					if v74 {
						v342 = 16u32;
						break 'b50;
					} else {
						v340 = (((v36.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v342 = v340;
						break 'b50;
					}
				}
				v346 = bsl_r(v70, add_r(add_r(splat(v66 as u32), mul_r(v327, splat(v342 as u32))), v326), v61);
				v77 = v346;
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

/// `clif_tape_size`, called.
#[inline(never)]
unsafe fn b23_clif_tape_size(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: R<8>) -> R<8> {
	let mut v2: R<8>;
	let mut v9: R<16>;
	let mut v12: R<8>;
	let mut v13: R<8>;
	let mut v14: bool;
	let mut v17: R<8>;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v22: R<8>;
	let mut v25: R<8>;
	'b3: {
		v2 = k;
		v9 = b24_clif_f16_get(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<8, 16>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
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
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v157: R<16>;
	let mut v159: u64;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v164: R<16>;
	let mut v168: R<8>;
	let mut v169: R<16>;
	let mut v172: R<16>;
	let mut v174: R<8>;
	let mut v176: bool;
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
	let mut v225: R<16>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: u64;
	let mut v221: R<16>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v228: R<8>;
	let mut v238: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v240: R<8>;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: u64;
	let mut v247: R<16>;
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
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v267: R<8>;
	let mut v276: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v282: R<8>;
	let mut v283: R<8>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: R<16>;
	let mut v292: u64;
	let mut v293: R<16>;
	let mut v294: R<16>;
	let mut v297: R<16>;
	let mut v299: R<16>;
	let mut v301: R<16>;
	let mut v305: R<16>;
	let mut v306: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v311: R<16>;
	let mut v317: R<16>;
	let mut v319: R<16>;
	let mut v320: R<16>;
	let mut v322: R<8>;
	let mut v324: R<8>;
	let mut v268: R<8>;
	let mut v328: R<8>;
	let mut v338: u32;
	let mut v336: u32;
	let mut v342: u32;
	let mut v345: R<8>;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v351: R<16>;
	let mut v355: R<16>;
	let mut v382: R<8>;
	let mut v383: R<16>;
	let mut v358: R<8>;
	let mut v360: R<8>;
	let mut v362: R<8>;
	let mut v363: R<8>;
	let mut v364: R<8>;
	let mut v369: R<16>;
	let mut v371: R<8>;
	let mut v372: R<8>;
	let mut v378: R<16>;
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
					v153 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v146), 1);
					v154 = cat_w(v153, R([vdupq_n_u32(0); 8]));
					v157 = v154;
					break 'b18;
				} else {
					v157 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v159 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v161 = lo::<8, 16>(and_r(v157, splat64(v159 as u64)));
				v162 = add_r(v146, splat(4u32 as u32));
				v164 = add64(splat64(v147 as u64), cat_w(v162, R([vdupq_n_u32(0); 8])));
				if v101 {
					v168 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v162), 1);
					v169 = cat_w(v168, R([vdupq_n_u32(0); 8]));
					v172 = v169;
					break 'b21;
				} else {
					v172 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v174 = lo::<8, 16>(and_r(v172, splat64(v159 as u64)));
				v176 = false;
				if v176 {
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
						v202 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v194, splat(1u32 as u32))));
						v204 = clt_r(v202, v174);
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v174, v202);
						v207 = (v132 as u64);
						v209 = add64(splat64(v207 as u64), cat_w(v206, R([vdupq_n_u32(0); 8])));
						if v198 {
							if v198 {
								v232 = ld_u16((0u64.wrapping_add((v207 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v206), 1);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 8]));
								v225 = v233;
								break 'b32;
							} else {
								v225 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v225 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v228 = bsl_r(v197, (lo::<8, 16>(and_r(v225, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v212 = v228;
					break 'b29;
				} else {
					v212 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v214 = add_r(v161, mul_r(splat(2u32 as u32), v194));
				v216 = clt_r(v214, v174);
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v174, v214);
				v219 = (v132 as u64);
				v221 = add64(splat64(v219 as u64), cat_w(v218, R([vdupq_n_u32(0); 8])));
				if v101 {
					if v101 {
						v251 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v218), 1);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 8]));
						v238 = v252;
						break 'b37;
					} else {
						v238 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v238 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v240 = lo::<8, 16>(and_r(v238, splat64(65535u64 as u64)));
			v242 = add_r(v161, mul_r(splat(2u32 as u32), v192));
			v243 = and_r(a4, splat(255u32 as u32));
			v244 = (9259542123273814144u64 as u64);
			v247 = mul64(cat_w(v243, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v271 = clt_r(v256, v240);
						v272 = and_r(v255, v271);
						v273 = any(&v272);
						if v273 {
							v276 = add_r(v242, v256);
							v278 = clt_r(v276, v174);
							v279 = and_r(v272, v278);
							v280 = bic_r(v272, v278);
							v282 = bsl_r(v280, v174, bsl_r(v279, v276, v257));
							v283 = bsl_r(v272, v282, v258);
							v288 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v272, v283), 1);
							v289 = bsl_w(v272, v288, v259);
							v290 = bsl_w(v272, v289, v260);
							v291 = bsl_w(v272, v290, v261);
							v292 = (v244 as u64);
							v293 = orr_r(v291, splat64(v292 as u64));
							v294 = v247;
							v297 = sub64(v293, and_r(v294, splat64(((!v292)) as u64)));
							v299 = and_r(mvn_r(v291), v294);
							v301 = mvn_r(eor_r(v291, v294));
							v305 = and_r(splat64(v292 as u64), orr_r(v299, and_r(v301, mvn_r(v297))));
							v306 = sub_r(v240, v256);
							v308 = cge_r(v306, splat(8u32 as u32));
							v309 = and_r(v272, v308);
							v310 = bic_r(v272, v308);
							v311 = bsl_w(v309, v305, v262);
							v317 = bsl_w(v310, and_r(v305, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v306), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v311);
							v319 = v317;
							v320 = { let w0 = l64(v319); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v322 = bsl_r(v272, (lo::<8, 16>(v320)), v263);
							v324 = bsl_r(v272, add_r(v264, v322), v264);
							if v273 {
								v328 = bsl_r(v272, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v272, v328, v282, v283, v289, v290, v291, v317, v322, v324);
								continue 'l38;
							} else {
								v267 = v324;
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
					v268 = bsl_r(v99, v267, v212);
					if v176 {
						v338 = 16u32;
						break 'b48;
					} else {
						v336 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v338 = v336;
						break 'b48;
					}
				}
				'b53: {
					v342 = (v338.wrapping_shr(((v115.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v345 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v347 = clt_r(v345, v174);
					v348 = bic_r(v99, v347);
					v349 = bsl_r(v348, v174, v345);
					v351 = add64(splat64(v219 as u64), cat_w(v349, R([vdupq_n_u32(0); 8])));
					if v101 {
						if v101 {
							v382 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v349), 1);
							v383 = cat_w(v382, R([vdupq_n_u32(0); 8]));
							v355 = v383;
							break 'b53;
						} else {
							v355 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v355 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v358 = add_r(v242, (lo::<8, 16>(and_r(v355, splat64(65535u64 as u64)))));
				v360 = add_r(v358, mul_r(v268, splat(v342 as u32)));
				v362 = clt_r(v360, v174);
				v363 = bic_r(v99, v362);
				v364 = bsl_r(v363, v174, v360);
				v369 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v364), 1);
				v371 = splat(if ((v342 >= 8u32)) { u32::MAX } else { 0 });
				v372 = bic_r(v99, v371);
				v378 = and_r(v369, bsl_w(v372, splat64(1u64.wrapping_shl(((v342.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v78 as u64)));
				v122 = v378;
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
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v157: R<16>;
	let mut v159: u64;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v164: R<16>;
	let mut v168: R<8>;
	let mut v169: R<16>;
	let mut v172: R<16>;
	let mut v174: R<8>;
	let mut v176: bool;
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
	let mut v225: R<16>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: u64;
	let mut v221: R<16>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v228: R<8>;
	let mut v238: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v240: R<8>;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: u64;
	let mut v247: R<16>;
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
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v267: R<8>;
	let mut v276: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v282: R<8>;
	let mut v283: R<8>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: R<16>;
	let mut v292: u64;
	let mut v293: R<16>;
	let mut v294: R<16>;
	let mut v297: R<16>;
	let mut v299: R<16>;
	let mut v301: R<16>;
	let mut v305: R<16>;
	let mut v306: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v311: R<16>;
	let mut v317: R<16>;
	let mut v319: R<16>;
	let mut v320: R<16>;
	let mut v322: R<8>;
	let mut v324: R<8>;
	let mut v268: R<8>;
	let mut v328: R<8>;
	let mut v338: u32;
	let mut v336: u32;
	let mut v342: u32;
	let mut v345: R<8>;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v351: R<16>;
	let mut v355: R<16>;
	let mut v382: R<8>;
	let mut v383: R<16>;
	let mut v358: R<8>;
	let mut v360: R<8>;
	let mut v362: R<8>;
	let mut v363: R<8>;
	let mut v364: R<8>;
	let mut v369: R<16>;
	let mut v371: R<8>;
	let mut v372: R<8>;
	let mut v378: R<16>;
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
					v153 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v146), 1);
					v154 = cat_w(v153, R([vdupq_n_u32(0); 8]));
					v157 = v154;
					break 'b18;
				} else {
					v157 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v159 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v161 = lo::<8, 16>(and_r(v157, splat64(v159 as u64)));
				v162 = add_r(v146, splat(4u32 as u32));
				v164 = add64(splat64(v147 as u64), cat_w(v162, R([vdupq_n_u32(0); 8])));
				if v101 {
					v168 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v162), 1);
					v169 = cat_w(v168, R([vdupq_n_u32(0); 8]));
					v172 = v169;
					break 'b21;
				} else {
					v172 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v174 = lo::<8, 16>(and_r(v172, splat64(v159 as u64)));
				v176 = false;
				if v176 {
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
						v202 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v194, splat(1u32 as u32))));
						v204 = clt_r(v202, v174);
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v174, v202);
						v207 = (v132 as u64);
						v209 = add64(splat64(v207 as u64), cat_w(v206, R([vdupq_n_u32(0); 8])));
						if v198 {
							if v198 {
								v232 = ld_u16((0u64.wrapping_add((v207 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v206), 1);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 8]));
								v225 = v233;
								break 'b32;
							} else {
								v225 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v225 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v228 = bsl_r(v197, (lo::<8, 16>(and_r(v225, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v212 = v228;
					break 'b29;
				} else {
					v212 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v214 = add_r(v161, mul_r(splat(2u32 as u32), v194));
				v216 = clt_r(v214, v174);
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v174, v214);
				v219 = (v132 as u64);
				v221 = add64(splat64(v219 as u64), cat_w(v218, R([vdupq_n_u32(0); 8])));
				if v101 {
					if v101 {
						v251 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v218), 1);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 8]));
						v238 = v252;
						break 'b37;
					} else {
						v238 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v238 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v240 = lo::<8, 16>(and_r(v238, splat64(65535u64 as u64)));
			v242 = add_r(v161, mul_r(splat(2u32 as u32), v192));
			v243 = and_r(a4, splat(255u32 as u32));
			v244 = (9259542123273814144u64 as u64);
			v247 = mul64(cat_w(v243, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v271 = clt_r(v256, v240);
						v272 = and_r(v255, v271);
						v273 = any(&v272);
						if v273 {
							v276 = add_r(v242, v256);
							v278 = clt_r(v276, v174);
							v279 = and_r(v272, v278);
							v280 = bic_r(v272, v278);
							v282 = bsl_r(v280, v174, bsl_r(v279, v276, v257));
							v283 = bsl_r(v272, v282, v258);
							v288 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v272, v283), 1);
							v289 = bsl_w(v272, v288, v259);
							v290 = bsl_w(v272, v289, v260);
							v291 = bsl_w(v272, v290, v261);
							v292 = (v244 as u64);
							v293 = orr_r(v291, splat64(v292 as u64));
							v294 = v247;
							v297 = sub64(v293, and_r(v294, splat64(((!v292)) as u64)));
							v299 = and_r(mvn_r(v291), v294);
							v301 = mvn_r(eor_r(v291, v294));
							v305 = and_r(splat64(v292 as u64), orr_r(v299, and_r(v301, mvn_r(v297))));
							v306 = sub_r(v240, v256);
							v308 = cge_r(v306, splat(8u32 as u32));
							v309 = and_r(v272, v308);
							v310 = bic_r(v272, v308);
							v311 = bsl_w(v309, v305, v262);
							v317 = bsl_w(v310, and_r(v305, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v306), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v311);
							v319 = v317;
							v320 = { let w0 = l64(v319); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v322 = bsl_r(v272, (lo::<8, 16>(v320)), v263);
							v324 = bsl_r(v272, add_r(v264, v322), v264);
							if v273 {
								v328 = bsl_r(v272, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v272, v328, v282, v283, v289, v290, v291, v317, v322, v324);
								continue 'l38;
							} else {
								v267 = v324;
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
					v268 = bsl_r(v99, v267, v212);
					if v176 {
						v338 = 16u32;
						break 'b48;
					} else {
						v336 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v338 = v336;
						break 'b48;
					}
				}
				'b53: {
					v342 = (v338.wrapping_shr(((v115.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v345 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v347 = clt_r(v345, v174);
					v348 = bic_r(v99, v347);
					v349 = bsl_r(v348, v174, v345);
					v351 = add64(splat64(v219 as u64), cat_w(v349, R([vdupq_n_u32(0); 8])));
					if v101 {
						if v101 {
							v382 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v349), 1);
							v383 = cat_w(v382, R([vdupq_n_u32(0); 8]));
							v355 = v383;
							break 'b53;
						} else {
							v355 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v355 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v358 = add_r(v242, (lo::<8, 16>(and_r(v355, splat64(65535u64 as u64)))));
				v360 = add_r(v358, mul_r(v268, splat(v342 as u32)));
				v362 = clt_r(v360, v174);
				v363 = bic_r(v99, v362);
				v364 = bsl_r(v363, v174, v360);
				v369 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v364), 1);
				v371 = splat(if ((v342 >= 8u32)) { u32::MAX } else { 0 });
				v372 = bic_r(v99, v371);
				v378 = and_r(v369, bsl_w(v372, splat64(1u64.wrapping_shl(((v342.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v78 as u64)));
				v122 = v378;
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
	let mut v34: u32;
	let mut v57: bool;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v94: R<8>;
	let mut v95: R<16>;
	let mut v96: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: R<16>;
	let mut v122: R<16>;
	let mut v125: u64;
	let mut v131: R<16>;
	let mut v133: R<16>;
	let mut v84: u32;
	let mut v89: u32;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: bool;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v170: R<8>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v184: R<8>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v149: R<16>;
	let mut v151: R<8>;
	let mut v152: R<16>;
	let mut v153: R<16>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v160: bool;
	let mut v187: R<16>;
	let mut v188: u64;
	let mut v189: R<16>;
	let mut v190: u64;
	let mut v192: u32;
	let mut v194: u64;
	let mut v197: R<8>;
	let mut v198: u64;
	let mut v199: R<8>;
	let mut v202: R<16>;
	let mut v206: R<16>;
	let mut v204: bool;
	let mut v207: R<8>;
	let mut v211: R<16>;
	let mut v213: R<16>;
	let mut v214: u64;
	let mut v218: R<16>;
	let mut v220: R<16>;
	let mut v224: R<8>;
	let mut v225: R<8>;
	let mut v227: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: bool;
	let mut v234: R<16>;
	let mut v235: u64;
	let mut v237: u32;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: bool;
	let mut v458: R<8>;
	let mut v460: R<8>;
	let mut v461: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v466: R<8>;
	let mut v467: bool;
	let mut v245: R<16>;
	let mut v246: u64;
	let mut v247: R<16>;
	let mut v248: u64;
	let mut v250: u32;
	let mut v253: R<16>;
	let mut v254: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v470: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v259: R<8>;
	let mut v262: R<16>;
	let mut v264: bool;
	let mut v477: R<8>;
	let mut v478: R<16>;
	let mut v479: R<8>;
	let mut v480: R<8>;
	let mut v481: R<8>;
	let mut v482: R<8>;
	let mut v483: R<8>;
	let mut v484: R<8>;
	let mut v485: R<8>;
	let mut v486: R<8>;
	let mut v487: R<8>;
	let mut v488: R<8>;
	let mut v489: R<8>;
	let mut v490: R<8>;
	let mut v266: R<16>;
	let mut v267: u64;
	let mut v269: u32;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v491: bool;
	let mut v277: R<16>;
	let mut v278: u64;
	let mut v279: R<16>;
	let mut v280: u64;
	let mut v282: u32;
	let mut v285: R<16>;
	let mut v286: R<8>;
	let mut v289: R<8>;
	let mut v290: R<16>;
	let mut v500: R<8>;
	let mut v501: R<8>;
	let mut v291: R<8>;
	let mut v502: R<16>;
	let mut v507: R<8>;
	let mut v508: bool;
	let mut v510: R<8>;
	let mut v524: R<8>;
	let mut v525: R<8>;
	let mut v526: R<16>;
	let mut v527: R<8>;
	let mut v528: R<8>;
	let mut v529: R<8>;
	let mut v530: R<8>;
	let mut v531: R<8>;
	let mut v532: R<8>;
	let mut v533: R<8>;
	let mut v534: R<8>;
	let mut v535: R<8>;
	let mut v536: R<8>;
	let mut v537: R<8>;
	let mut v294: R<16>;
	let mut v296: bool;
	let mut v515: R<8>;
	let mut v538: bool;
	let mut v298: R<16>;
	let mut v299: u64;
	let mut v301: u32;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v305: bool;
	let mut v518: u32;
	let mut v556: R<8>;
	let mut v557: R<8>;
	let mut v558: bool;
	let mut v540: R<16>;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v544: R<8>;
	let mut v545: R<8>;
	let mut v546: R<8>;
	let mut v547: R<8>;
	let mut v548: R<8>;
	let mut v549: R<8>;
	let mut v550: R<8>;
	let mut v551: R<8>;
	let mut v309: R<16>;
	let mut v310: u64;
	let mut v311: R<16>;
	let mut v312: u64;
	let mut v314: u32;
	let mut v317: R<16>;
	let mut v318: R<8>;
	let mut v321: R<8>;
	let mut v322: R<16>;
	let mut v561: R<8>;
	let mut v562: u64;
	let mut v564: R<8>;
	let mut v565: R<8>;
	let mut v566: bool;
	let mut v552: R<8>;
	let mut v553: bool;
	let mut v323: R<8>;
	let mut v569: R<16>;
	let mut v570: R<16>;
	let mut v575: R<16>;
	let mut v572: R<16>;
	let mut v573: R<16>;
	let mut v326: R<16>;
	let mut v328: bool;
	let mut v977: u32;
	let mut v982: i32;
	let mut v498: bool;
	let mut v330: R<16>;
	let mut v331: u64;
	let mut v333: u32;
	let mut v335: R<8>;
	let mut v336: R<8>;
	let mut v337: bool;
	let mut v577: R<8>;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v581: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: R<8>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v588: R<8>;
	let mut v589: R<8>;
	let mut v595: R<8>;
	let mut v596: R<8>;
	let mut v597: R<8>;
	let mut v598: R<8>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v959: R<8>;
	let mut v960: R<8>;
	let mut v1010: R<8>;
	let mut v341: R<16>;
	let mut v342: u64;
	let mut v343: R<16>;
	let mut v344: u64;
	let mut v346: u32;
	let mut v349: R<16>;
	let mut v350: R<8>;
	let mut v353: R<8>;
	let mut v354: R<16>;
	let mut v590: u32;
	let mut v591: u32;
	let mut v592: u32;
	let mut v606: R<8>;
	let mut v607: bool;
	let mut v964: R<8>;
	let mut v967: R<16>;
	let mut v968: R<16>;
	let mut v972: R<8>;
	let mut v974: R<8>;
	let mut v975: bool;
	let mut v1013: u32;
	let mut v355: R<8>;
	let mut v612: bool;
	let mut v954: R<8>;
	let mut v989: R<8>;
	let mut v358: R<16>;
	let mut v360: bool;
	let mut v617: u32;
	let mut v618: u32;
	let mut v619: u32;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v625: R<8>;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v631: R<8>;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v992: u32;
	let mut v993: bool;
	let mut v362: R<16>;
	let mut v363: u64;
	let mut v365: u32;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: bool;
	let mut v637: R<8>;
	let mut v640: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v646: R<8>;
	let mut v647: R<8>;
	let mut v648: R<8>;
	let mut v649: R<8>;
	let mut v650: R<8>;
	let mut v651: R<8>;
	let mut v652: R<8>;
	let mut v653: R<8>;
	let mut v654: R<8>;
	let mut v655: R<8>;
	let mut v634: R<8>;
	let mut v635: bool;
	let mut v996: u32;
	let mut v999: R<8>;
	let mut v1002: R<8>;
	let mut v373: R<16>;
	let mut v374: u64;
	let mut v375: R<16>;
	let mut v376: u64;
	let mut v378: u32;
	let mut v381: R<16>;
	let mut v382: R<8>;
	let mut v385: R<8>;
	let mut v386: R<16>;
	let mut v656: bool;
	let mut v659: R<8>;
	let mut v662: R<8>;
	let mut v944: R<8>;
	let mut v1004: i32;
	let mut v387: R<8>;
	let mut v932: R<16>;
	let mut v935: R<16>;
	let mut v937: R<8>;
	let mut v938: R<8>;
	let mut v666: u32;
	let mut v667: u32;
	let mut v668: R<16>;
	let mut v669: R<8>;
	let mut v672: R<8>;
	let mut v673: R<8>;
	let mut v674: R<8>;
	let mut v675: R<8>;
	let mut v680: R<8>;
	let mut v947: u32;
	let mut v390: R<16>;
	let mut v392: bool;
	let mut v684: u64;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v688: bool;
	let mut v394: R<16>;
	let mut v395: u64;
	let mut v397: u32;
	let mut v399: R<8>;
	let mut v400: R<8>;
	let mut v401: bool;
	let mut v692: R<8>;
	let mut v693: R<8>;
	let mut v698: R<8>;
	let mut v695: R<8>;
	let mut v696: R<8>;
	let mut v702: R<8>;
	let mut v703: u64;
	let mut v705: R<8>;
	let mut v706: R<8>;
	let mut v707: bool;
	let mut v405: R<16>;
	let mut v406: u64;
	let mut v407: R<16>;
	let mut v408: u64;
	let mut v410: u32;
	let mut v413: R<16>;
	let mut v414: R<8>;
	let mut v417: R<8>;
	let mut v418: R<16>;
	let mut v700: R<8>;
	let mut v711: R<8>;
	let mut v712: R<8>;
	let mut v717: R<8>;
	let mut v714: R<8>;
	let mut v715: R<8>;
	let mut v785: R<8>;
	let mut v786: u64;
	let mut v788: R<8>;
	let mut v789: R<8>;
	let mut v790: bool;
	let mut v419: R<8>;
	let mut v794: R<8>;
	let mut v795: R<8>;
	let mut v800: R<8>;
	let mut v797: R<8>;
	let mut v798: R<8>;
	let mut v868: u64;
	let mut v870: R<8>;
	let mut v871: R<8>;
	let mut v872: bool;
	let mut v874: R<8>;
	let mut v886: R<8>;
	let mut v887: R<8>;
	let mut v888: R<8>;
	let mut v889: R<8>;
	let mut v422: R<16>;
	let mut v424: bool;
	let mut v719: R<8>;
	let mut v720: R<8>;
	let mut v725: R<8>;
	let mut v722: R<8>;
	let mut v723: R<8>;
	let mut v876: R<8>;
	let mut v877: R<8>;
	let mut v882: R<8>;
	let mut v879: R<8>;
	let mut v880: R<8>;
	let mut v890: bool;
	let mut v426: R<16>;
	let mut v427: u64;
	let mut v429: u32;
	let mut v431: R<8>;
	let mut v432: R<8>;
	let mut v433: bool;
	let mut v727: R<8>;
	let mut v728: R<8>;
	let mut v729: R<8>;
	let mut v730: R<8>;
	let mut v731: R<8>;
	let mut v732: R<8>;
	let mut v802: R<8>;
	let mut v803: R<8>;
	let mut v808: R<8>;
	let mut v805: R<8>;
	let mut v806: R<8>;
	let mut v884: R<8>;
	let mut v896: R<8>;
	let mut v899: R<8>;
	let mut v900: R<8>;
	let mut v901: bool;
	let mut v892: R<8>;
	let mut v437: R<16>;
	let mut v438: u64;
	let mut v439: R<16>;
	let mut v440: u64;
	let mut v442: u32;
	let mut v445: R<16>;
	let mut v446: R<8>;
	let mut v449: R<8>;
	let mut v450: R<16>;
	let mut v733: bool;
	let mut v810: R<8>;
	let mut v811: R<8>;
	let mut v812: R<8>;
	let mut v813: R<8>;
	let mut v814: R<8>;
	let mut v815: R<8>;
	let mut v904: R<16>;
	let mut v907: R<16>;
	let mut v908: R<8>;
	let mut v911: R<8>;
	let mut v912: R<8>;
	let mut v913: R<8>;
	let mut v914: R<8>;
	let mut v915: R<8>;
	let mut v916: R<8>;
	let mut v917: R<8>;
	let mut v920: R<8>;
	let mut v921: R<8>;
	let mut v922: R<8>;
	let mut v923: R<8>;
	let mut v924: R<8>;
	let mut v925: bool;
	let mut v893: R<8>;
	let mut v451: R<8>;
	let mut v740: R<8>;
	let mut v741: R<8>;
	let mut v742: bool;
	let mut v735: R<8>;
	let mut v736: R<8>;
	let mut v816: bool;
	let mut v929: R<8>;
	let mut v454: R<16>;
	let mut v456: R<16>;
	let mut v745: u64;
	let mut v747: R<8>;
	let mut v748: R<8>;
	let mut v749: bool;
	let mut v737: R<8>;
	let mut v823: R<8>;
	let mut v824: R<8>;
	let mut v825: bool;
	let mut v818: R<8>;
	let mut v819: R<8>;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v758: R<8>;
	let mut v755: R<8>;
	let mut v756: R<8>;
	let mut v828: u64;
	let mut v830: R<8>;
	let mut v831: R<8>;
	let mut v832: bool;
	let mut v820: R<8>;
	let mut v761: R<8>;
	let mut v762: R<8>;
	let mut v763: R<8>;
	let mut v764: R<8>;
	let mut v765: R<8>;
	let mut v766: R<8>;
	let mut v767: bool;
	let mut v835: R<8>;
	let mut v836: R<8>;
	let mut v841: R<8>;
	let mut v838: R<8>;
	let mut v839: R<8>;
	let mut v769: u64;
	let mut v771: R<8>;
	let mut v772: R<8>;
	let mut v773: bool;
	let mut v844: R<8>;
	let mut v845: R<8>;
	let mut v846: R<8>;
	let mut v847: R<8>;
	let mut v848: R<8>;
	let mut v849: R<8>;
	let mut v850: bool;
	let mut v776: R<8>;
	let mut v777: R<8>;
	let mut v782: R<8>;
	let mut v779: R<8>;
	let mut v780: R<8>;
	let mut v852: u64;
	let mut v854: R<8>;
	let mut v855: R<8>;
	let mut v856: bool;
	let mut v783: R<8>;
	let mut v859: R<8>;
	let mut v860: R<8>;
	let mut v865: R<8>;
	let mut v862: R<8>;
	let mut v863: R<8>;
	let mut v866: R<8>;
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
		v34 = 0u32;
		v57 = false;
		v59 = (((v13.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v13.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v23 != 0)) {
			v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v70 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v66 >= v70)) {
				return;
			} else {
				v75 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v80 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v75 >= v80)) {
					return;
				} else {
					v84 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v89 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v84 >= v89)) {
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
	v94 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v95 = fla(cx.fp as u64 + 11776, 80);
	v96 = (cx.fp as u64 + 42240);
	(((v96 as u64)) as *mut u64).write_unaligned(v14);
	v98 = (cx.fp as u64 + 42248);
	(((v98 as u64)) as *mut u64).write_unaligned(v15);
	v100 = (cx.fp as u64 + 42256);
	(((v100 as u64)) as *mut u64).write_unaligned(v16);
	v102 = (cx.fp as u64 + 42264);
	(((v102 as u64)) as *mut u64).write_unaligned(v17);
	v104 = (cx.fp as u64 + 42272);
	(((v104 as u64)) as *mut u64).write_unaligned(v18);
	v106 = (cx.fp as u64 + 42280);
	(((v106 as u64)) as *mut u64).write_unaligned(v19);
	v108 = (cx.fp as u64 + 42288);
	(((v108 as u64)) as *mut u64).write_unaligned(v20);
	v110 = (cx.fp as u64 + 42296);
	(((v110 as u64)) as *mut u64).write_unaligned(v21);
	v112 = (cx.fp as u64 + 42304);
	(((v112 as u64)) as *mut u64).write_unaligned(v22);
	v114 = (cx.fp as u64 + 44544);
	{ let f = [(v96 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v114 as u64) as *mut u8, 72); }
	v116 = (cx.fp as u64 + 16896);
	{ let f = [(v114 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v116 as u64) as *mut u8, 72); }
	v118 = (cx.fp as u64 + 39936);
	{ let f = [(v116 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v118 as u64) as *mut u8, 72); }
	v120 = fla(cx.fp as u64 + 42752, 80);
	cpy(at((cx.fp as u64 + 42752), iota(0), 80), [(v118 as u64); 32], &v9, 72);
	v122 = fla(cx.fp as u64 + 42824, 80);
	v125 = (((v59 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	{ let i = words8(iota(0)); stj_u64(v9, splat64(v10.wrapping_add(((((v125 & ((!63u64)))) as u64))) as u64), |j| (((cx.fp as u64 + 42824)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v131 = fla(cx.fp as u64 + 45568, 80);
	cpy(at((cx.fp as u64 + 45568), iota(0), 80), at((cx.fp as u64 + 42752), iota(0), 80), &v9, 80);
	v133 = fla(cx.fp as u64 + 14336, 80);
	cpy(at((cx.fp as u64 + 14336), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v9, 80);
	cpy(at((cx.fp as u64 + 11776), iota(0), 80), at((cx.fp as u64 + 14336), iota(0), 80), &v9, 80);
	if ((v59 == 0u32)) {
		return;
	} else {
		(v140, v141, v142) = (v9, splat(v59 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v143 = any(&v140);
				if v143 {
					v164 = cgt_r(sub_r(v141, v142), splat(1u32 as u32));
					v165 = and_r(v140, v164);
					v166 = any(&v165);
					if v166 {
						v170 = R(core::array::from_fn(|r| vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1))));
						v175 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v165, v170), 136);
						v176 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32(-5))));
						v180 = cle_r(add_r(v176, mul_r(splat(2u32 as u32), v170)), v94);
						v181 = and_r(v165, v180);
						v182 = bic_r(v165, v180);
						v183 = bsl_r(v181, v170, v142);
						v184 = bsl_r(v182, v170, v141);
						(v140, v141, v142) = (v165, v184, v183);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v147 = add64(splat64(v10 as u64), mul64(cat_w(v142, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
				v148 = fla(cx.fp as u64 + 24320, 152);
				v149 = fla(cx.fp as u64 + 44544, 152);
				v151 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v9, v142), 136);
				v152 = add64(v95, splat64(64u64 as u64));
				v153 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v154 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				v156 = (((v154.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v158 = ceq_r(splat(v156 as u32), v151);
				v159 = and_r(v9, v158);
				v160 = any(&v159);
				if v160 {
					v187 = ld_u64(((cx.fp as u64 + 11776)) as *const u8, iota(0), 80);
					v188 = (((cx.fp as u64 + 11776).wrapping_add(first(&v159) as u64 * 80)) as *const u64).read_unaligned();
					v189 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
					v190 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v159) as u64 * 80)) as *const u64).read_unaligned();
					v192 = (((v190.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v194 = v188.wrapping_sub(((v192 as u64)));
					(v197, v198) = (v159, v194);
					break 'b20;
				} else {
					(v197, v198) = (v28, v32);
					break 'b20;
				}
			}
			'b23: {
				v199 = bic_r(v9, v197);
				if ((v156 == 0u32)) {
					v202 = bsl_w(v199, splat64(0u64 as u64), splat64(v198 as u64));
					v206 = v202;
					break 'b23;
				} else {
					v204 = any(&v199);
					if v204 {
						'b32: {
							v234 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
							v235 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v199) as u64 * 80)) as *const u64).read_unaligned();
							v237 = (((v235.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v239 = ceq_r(splat(v237 as u32), v151);
							v240 = and_r(v199, v239);
							v241 = any(&v240);
							if v241 {
								v245 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(8u64)) as *const u8, iota(0), 80);
								v246 = (((cx.fp as u64 + 11776).wrapping_add(8u64).wrapping_add(first(&v240) as u64 * 80)) as *const u64).read_unaligned();
								v247 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v248 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v240) as u64 * 80)) as *const u64).read_unaligned();
								v250 = (((v248.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v253 = bsl_w(v240, splat64(v246.wrapping_sub(((v250 as u64))) as u64), splat64(v198 as u64));
								v254 = orr_r(v197, v240);
								(v257, v258) = (v254, v253);
								break 'b32;
							} else {
								(v257, v258) = (v197, splat64(v198 as u64));
								break 'b32;
							}
						}
						v259 = bic_r(v199, v257);
						if ((v237 == 0u32)) {
							v262 = bsl_w(v259, splat64(0u64 as u64), v258);
							v206 = v262;
							break 'b23;
						} else {
							v264 = any(&v259);
							if v264 {
								'b46: {
									v266 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v267 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v259) as u64 * 80)) as *const u64).read_unaligned();
									v269 = (((v267.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v271 = ceq_r(splat(v269 as u32), v151);
									v272 = and_r(v259, v271);
									v273 = any(&v272);
									if v273 {
										v277 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(16u64)) as *const u8, iota(0), 80);
										v278 = (((cx.fp as u64 + 11776).wrapping_add(16u64).wrapping_add(first(&v272) as u64 * 80)) as *const u64).read_unaligned();
										v279 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
										v280 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v272) as u64 * 80)) as *const u64).read_unaligned();
										v282 = (((v280.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v285 = bsl_w(v272, splat64(v278.wrapping_sub(((v282 as u64))) as u64), v258);
										v286 = orr_r(v257, v272);
										(v289, v290) = (v286, v285);
										break 'b46;
									} else {
										(v289, v290) = (v257, v258);
										break 'b46;
									}
								}
								v291 = bic_r(v259, v289);
								if ((v269 == 0u32)) {
									v294 = bsl_w(v291, splat64(0u64 as u64), v290);
									v206 = v294;
									break 'b23;
								} else {
									v296 = any(&v291);
									if v296 {
										'b67: {
											v298 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v299 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v291) as u64 * 80)) as *const u64).read_unaligned();
											v301 = (((v299.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v303 = ceq_r(splat(v301 as u32), v151);
											v304 = and_r(v291, v303);
											v305 = any(&v304);
											if v305 {
												v309 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(24u64)) as *const u8, iota(0), 80);
												v310 = (((cx.fp as u64 + 11776).wrapping_add(24u64).wrapping_add(first(&v304) as u64 * 80)) as *const u64).read_unaligned();
												v311 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
												v312 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v304) as u64 * 80)) as *const u64).read_unaligned();
												v314 = (((v312.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v317 = bsl_w(v304, splat64(v310.wrapping_sub(((v314 as u64))) as u64), v290);
												v318 = orr_r(v289, v304);
												(v321, v322) = (v318, v317);
												break 'b67;
											} else {
												(v321, v322) = (v289, v290);
												break 'b67;
											}
										}
										v323 = bic_r(v291, v321);
										if ((v301 == 0u32)) {
											v326 = bsl_w(v323, splat64(0u64 as u64), v322);
											v206 = v326;
											break 'b23;
										} else {
											v328 = any(&v323);
											if v328 {
												'b93: {
													v330 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v331 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v323) as u64 * 80)) as *const u64).read_unaligned();
													v333 = (((v331.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v335 = ceq_r(splat(v333 as u32), v151);
													v336 = and_r(v323, v335);
													v337 = any(&v336);
													if v337 {
														v341 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(32u64)) as *const u8, iota(0), 80);
														v342 = (((cx.fp as u64 + 11776).wrapping_add(32u64).wrapping_add(first(&v336) as u64 * 80)) as *const u64).read_unaligned();
														v343 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
														v344 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v336) as u64 * 80)) as *const u64).read_unaligned();
														v346 = (((v344.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v349 = bsl_w(v336, splat64(v342.wrapping_sub(((v346 as u64))) as u64), v322);
														v350 = orr_r(v321, v336);
														(v353, v354) = (v350, v349);
														break 'b93;
													} else {
														(v353, v354) = (v321, v322);
														break 'b93;
													}
												}
												v355 = bic_r(v323, v353);
												if ((v333 == 0u32)) {
													v358 = bsl_w(v355, splat64(0u64 as u64), v354);
													v206 = v358;
													break 'b23;
												} else {
													v360 = any(&v355);
													if v360 {
														'b123: {
															v362 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v363 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v355) as u64 * 80)) as *const u64).read_unaligned();
															v365 = (((v363.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v367 = ceq_r(splat(v365 as u32), v151);
															v368 = and_r(v355, v367);
															v369 = any(&v368);
															if v369 {
																v373 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(40u64)) as *const u8, iota(0), 80);
																v374 = (((cx.fp as u64 + 11776).wrapping_add(40u64).wrapping_add(first(&v368) as u64 * 80)) as *const u64).read_unaligned();
																v375 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																v376 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v368) as u64 * 80)) as *const u64).read_unaligned();
																v378 = (((v376.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v381 = bsl_w(v368, splat64(v374.wrapping_sub(((v378 as u64))) as u64), v354);
																v382 = orr_r(v353, v368);
																(v385, v386) = (v382, v381);
																break 'b123;
															} else {
																(v385, v386) = (v353, v354);
																break 'b123;
															}
														}
														v387 = bic_r(v355, v385);
														if ((v365 == 0u32)) {
															v390 = bsl_w(v387, splat64(0u64 as u64), v386);
															v206 = v390;
															break 'b23;
														} else {
															v392 = any(&v387);
															if v392 {
																'b151: {
																	v394 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v395 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v387) as u64 * 80)) as *const u64).read_unaligned();
																	v397 = (((v395.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v399 = ceq_r(splat(v397 as u32), v151);
																	v400 = and_r(v387, v399);
																	v401 = any(&v400);
																	if v401 {
																		v405 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(48u64)) as *const u8, iota(0), 80);
																		v406 = (((cx.fp as u64 + 11776).wrapping_add(48u64).wrapping_add(first(&v400) as u64 * 80)) as *const u64).read_unaligned();
																		v407 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																		v408 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v400) as u64 * 80)) as *const u64).read_unaligned();
																		v410 = (((v408.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v413 = bsl_w(v400, splat64(v406.wrapping_sub(((v410 as u64))) as u64), v386);
																		v414 = orr_r(v385, v400);
																		(v417, v418) = (v414, v413);
																		break 'b151;
																	} else {
																		(v417, v418) = (v385, v386);
																		break 'b151;
																	}
																}
																v419 = bic_r(v387, v417);
																if ((v397 == 0u32)) {
																	v422 = bsl_w(v419, splat64(0u64 as u64), v418);
																	v206 = v422;
																	break 'b23;
																} else {
																	v424 = any(&v419);
																	if v424 {
																		'b180: {
																			v426 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v427 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v419) as u64 * 80)) as *const u64).read_unaligned();
																			v429 = (((v427.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v431 = ceq_r(splat(v429 as u32), v151);
																			v432 = and_r(v419, v431);
																			v433 = any(&v432);
																			if v433 {
																				v437 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(56u64)) as *const u8, iota(0), 80);
																				v438 = (((cx.fp as u64 + 11776).wrapping_add(56u64).wrapping_add(first(&v432) as u64 * 80)) as *const u64).read_unaligned();
																				v439 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																				v440 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v432) as u64 * 80)) as *const u64).read_unaligned();
																				v442 = (((v440.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v445 = bsl_w(v432, splat64(v438.wrapping_sub(((v442 as u64))) as u64), v418);
																				v446 = orr_r(v417, v432);
																				(v449, v450) = (v446, v445);
																				break 'b180;
																			} else {
																				(v449, v450) = (v417, v418);
																				break 'b180;
																			}
																		}
																		v451 = bic_r(v419, v449);
																		if ((v429 == 0u32)) {
																			v454 = bsl_w(v451, splat64(0u64 as u64), v450);
																			v206 = v454;
																			break 'b23;
																		} else {
																			v456 = bsl_w(v451, splat64(0u64 as u64), v450);
																			v206 = v456;
																			break 'b23;
																		}
																	} else {
																		v206 = v418;
																		break 'b23;
																	}
																}
															} else {
																v206 = v386;
																break 'b23;
															}
														}
													} else {
														v206 = v354;
														break 'b23;
													}
												}
											} else {
												v206 = v322;
												break 'b23;
											}
										}
									} else {
										v206 = v290;
										break 'b23;
									}
								}
							} else {
								v206 = v258;
								break 'b23;
							}
						}
					} else {
						v206 = splat64(v198 as u64);
						break 'b23;
					}
				}
			}
			v207 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v9, v142), 136);
			{ let i = words8(iota(0)); stj_u64(v9, add64(v206, cat_w(v207, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			v211 = fla(cx.fp as u64 + 44552, 152);
			v213 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(72u64)) as *const u8, iota(0), 80);
			v214 = (((cx.fp as u64 + 11776).wrapping_add(72u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
			{ let i = words8(iota(0)); stj_u64(v9, splat64(v214 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
			cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v142, 136), &v9, 136);
			v218 = fla(cx.fp as u64 + 49664, 152);
			cpy(at((cx.fp as u64 + 49664), iota(0), 152), at((cx.fp as u64 + 44544), iota(0), 152), &v9, 152);
			v220 = fla(cx.fp as u64 + 29184, 152);
			cpy(at((cx.fp as u64 + 29184), iota(0), 152), at((cx.fp as u64 + 49664), iota(0), 152), &v9, 152);
			cpy(at((cx.fp as u64 + 24320), iota(0), 152), at((cx.fp as u64 + 29184), iota(0), 152), &v9, 152);
			v224 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v9, v142), 136);
			v225 = R(core::array::from_fn(|r| vshlq_u32(v224.0[r], vdupq_n_s32(-5))));
			v227 = add_r(v225, mul_r(splat(2u32 as u32), v142));
			v229 = clt_r(v94, v227);
			v230 = and_r(v9, v229);
			v231 = bic_r(v9, v230);
			v232 = any(&v231);
			if v232 {
				v458 = sub_r(v94, v227);
				v460 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v231, v142), 136);
				v461 = mul_r(v458, splat(32u32 as u32));
				v463 = cge_r(v461, v460);
				v464 = and_r(v231, v463);
				v465 = orr_r(v230, v464);
				v466 = bic_r(v231, v465);
				v467 = any(&v466);
				if v467 {
					v470 = sub_r(v460, v461);
					v472 = clt_r(splat(32u32 as u32), v470);
					v473 = bic_r(v466, v472);
					v474 = bsl_r(v473, v470, splat(32u32 as u32));
					if v467 {
						if ((0u32 < v61)) {
							(v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v466, splat64(v32 as u64), splat(0u32 as u32), splat(if v57 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32));
							'l41: loop {
								'b48: {
									v491 = any(&v477);
									if v491 {
										(v500, v501) = (v477, splat(0u32 as u32));
										'l47: loop {
											v502 = fla(cx.fp as u64 + 35328, 32);
											sta_u32(add64(v502, mul64(cat_w(v501, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v500, splat(0u32 as u32));
											v507 = bic_r(v500, v465);
											v508 = any(&v507);
											if v508 {
												v515 = bsl_r(v507, add_r(v501, splat(1u32 as u32)), v501);
												if v508 {
													v518 = (words8(v515)[first(&v507)] as u32);
													if ((v518 < 8u32)) {
														(v500, v501) = (v507, v515);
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
								v510 = bic_r(v477, v465);
								(v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537) = (v510, splat(0u32 as u32), v478, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
								'l53: loop {
									'b66: {
										v538 = any(&v524);
										if v538 {
											v556 = clt_r(v525, v474);
											v557 = and_r(v524, v556);
											v558 = any(&v557);
											if v558 {
												'b74: {
													v561 = add_r(v461, v525);
													v562 = (l64(v148)[first(&v557)] as u64);
													v564 = eq64(v148, splat64(v562 as u64));
													v565 = bic_r(v557, v564);
													v566 = any(&v565);
													if v566 {
														v569 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v557, v148, v561);
														v570 = bsl_w(v557, v569, v526);
														v575 = v570;
														break 'b74;
													} else {
														v572 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v557, v562, v561);
														v573 = bsl_w(v557, v572, v526);
														v575 = v573;
														break 'b74;
													}
												}
												'b89: {
													if v558 {
														(v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589) = (v557, splat(0u32 as u32), v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537);
														'l88: loop {
															v590 = (words8(v479)[first(&v577)] as u32);
															v591 = (words8(v578)[first(&v577)] as u32);
															v592 = v590.wrapping_add(v591);
															if ((v592 >= v61)) {
																(v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605) = (v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																break 'b89;
															} else {
																'b112: {
																	v612 = any(&v577);
																	if v612 {
																		'b117: {
																			v617 = (((v11.wrapping_add((((v592 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v618 = (v617 & 255u32);
																			v619 = v617.wrapping_shr(8u32 as u32);
																			if ((v618 == 1u32)) {
																				v637 = lda_u16(v575, v577);
																				v640 = bsl_r(v577, ceq_r(v637, splat(v619 as u32)), v579);
																				(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v577, v640, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																				break 'b117;
																			} else {
																				if ((v618 == 2u32)) {
																					v659 = lda_u16(add64(v575, splat64(2u64 as u64)), v577);
																					v662 = bsl_r(v577, ceq_r(v659, splat(v619 as u32)), v579);
																					(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v577, v662, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																					break 'b117;
																				} else {
																					if ((v618 == 3u32)) {
																						v666 = (v619 & 255u32);
																						v667 = v619.wrapping_shr(8u32 as u32);
																						v668 = add64(v575, splat64(4u64 as u64));
																						v669 = lda_u8(v668, v577);
																						v672 = ceq_r(and_r(v669, splat(v666 as u32)), splat(v666 as u32));
																						v673 = v672;
																						v674 = and_r(v577, v673);
																						v675 = lda_u8(v668, v674);
																						v680 = bsl_r(v577, and_r(v672, ceq_r(and_r(v675, splat(v667 as u32)), splat(0u32 as u32))), v579);
																						(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v577, v680, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																						break 'b117;
																					} else {
																						if ((v618 == 18u32)) {
																							'b146: {
																								v684 = (l64(v148)[first(&v577)] as u64);
																								v686 = eq64(v148, splat64(v684 as u64));
																								v687 = bic_r(v577, v686);
																								v688 = any(&v687);
																								if v688 {
																									v692 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561);
																									v693 = bsl_r(v577, v692, v580);
																									v698 = v693;
																									break 'b146;
																								} else {
																									v695 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v684, v561);
																									v696 = bsl_r(v577, v695, v580);
																									v698 = v696;
																									break 'b146;
																								}
																							}
																							v700 = bsl_r(v577, cne_r(v698, splat(4294967295u32 as u32)), v579);
																							(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v577, v700, v698, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																							break 'b117;
																						} else {
																							if ((v618 == 22u32)) {
																								'b152: {
																									v702 = bsl_r(v577, splat(if false { u32::MAX } else { 0 }), v579);
																									v703 = (l64(v148)[first(&v577)] as u64);
																									v705 = eq64(v148, splat64(v703 as u64));
																									v706 = bic_r(v577, v705);
																									v707 = any(&v706);
																									if v707 {
																										v711 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561);
																										v712 = bsl_r(v577, v711, v581);
																										v717 = v712;
																										break 'b152;
																									} else {
																										v714 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v703, v561);
																										v715 = bsl_r(v577, v714, v581);
																										v717 = v715;
																										break 'b152;
																									}
																								}
																								'b167: {
																									if v707 {
																										v719 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561, v717);
																										v720 = bsl_r(v577, v719, v582);
																										v725 = v720;
																										break 'b167;
																									} else {
																										v722 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v703, v561, v717);
																										v723 = bsl_r(v577, v722, v582);
																										v725 = v723;
																										break 'b167;
																									}
																								}
																								(v727, v728, v729, v730, v731, v732) = (v577, v725, v583, v702, v28, v584);
																								'l175: loop {
																									'b190: {
																										v733 = any(&v727);
																										if v733 {
																											v740 = cne_r(v728, splat(4294967295u32 as u32));
																											v741 = and_r(v727, v740);
																											v742 = any(&v741);
																											if v742 {
																												'b198: {
																													v745 = (l64(v148)[first(&v741)] as u64);
																													v747 = eq64(v148, splat64(v745 as u64));
																													v748 = bic_r(v741, v747);
																													v749 = any(&v748);
																													if v749 {
																														v752 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v741, v148, v728);
																														v753 = bsl_r(v741, v752, v729);
																														v758 = v753;
																														break 'b198;
																													} else {
																														v755 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v741, v745, v728);
																														v756 = bsl_r(v741, v755, v729);
																														v758 = v756;
																														break 'b198;
																													}
																												}
																												v761 = cne_r(and_r(v758, splat(1u32 as u32)), splat(0u32 as u32));
																												v762 = and_r(v741, v761);
																												v763 = bsl_r(v762, splat(if true { u32::MAX } else { 0 }), v730);
																												v764 = orr_r(v731, v762);
																												v765 = bic_r(v741, v764);
																												v766 = bic_r(v765, v465);
																												v767 = any(&v766);
																												if v767 {
																													'b208: {
																														v769 = (l64(v148)[first(&v766)] as u64);
																														v771 = eq64(v148, splat64(v769 as u64));
																														v772 = bic_r(v766, v771);
																														v773 = any(&v772);
																														if v773 {
																															v776 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v766, v148, v728, v717);
																															v777 = bsl_r(v766, v776, v732);
																															v782 = v777;
																															break 'b208;
																														} else {
																															v779 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v766, v769, v728, v717);
																															v780 = bsl_r(v766, v779, v732);
																															v782 = v780;
																															break 'b208;
																														}
																													}
																													v783 = bsl_r(v766, v782, v728);
																													(v727, v728, v729, v730, v731, v732) = (v766, v783, v758, v763, v764, v782);
																													continue 'l175;
																												} else {
																													(v735, v736) = (v763, v758);
																													break 'b190;
																												}
																											} else {
																												(v735, v736) = (v730, v729);
																												break 'b190;
																											}
																										} else {
																											(v735, v736) = (v730, v729);
																											break 'b190;
																										}
																									}
																									v737 = bic_r(v577, v465);
																									(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v737, v735, v580, v717, v725, v736, v732, v585, v586, v587, v588, v589);
																									break 'b117;
																								}
																							} else {
																								if ((v618 == 21u32)) {
																									'b161: {
																										v785 = bsl_r(v577, splat(if false { u32::MAX } else { 0 }), v579);
																										v786 = (l64(v148)[first(&v577)] as u64);
																										v788 = eq64(v148, splat64(v786 as u64));
																										v789 = bic_r(v577, v788);
																										v790 = any(&v789);
																										if v790 {
																											v794 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561);
																											v795 = bsl_r(v577, v794, v585);
																											v800 = v795;
																											break 'b161;
																										} else {
																											v797 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v786, v561);
																											v798 = bsl_r(v577, v797, v585);
																											v800 = v798;
																											break 'b161;
																										}
																									}
																									'b176: {
																										if v790 {
																											v802 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561);
																											v803 = bsl_r(v577, v802, v586);
																											v808 = v803;
																											break 'b176;
																										} else {
																											v805 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v786, v561);
																											v806 = bsl_r(v577, v805, v586);
																											v808 = v806;
																											break 'b176;
																										}
																									}
																									(v810, v811, v812, v813, v814, v815) = (v577, v808, v587, v785, v28, v588);
																									'l183: loop {
																										'b197: {
																											v816 = any(&v810);
																											if v816 {
																												v823 = cne_r(v811, splat(4294967295u32 as u32));
																												v824 = and_r(v810, v823);
																												v825 = any(&v824);
																												if v825 {
																													'b203: {
																														v828 = (l64(v148)[first(&v824)] as u64);
																														v830 = eq64(v148, splat64(v828 as u64));
																														v831 = bic_r(v824, v830);
																														v832 = any(&v831);
																														if v832 {
																															v835 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v824, v148, v811);
																															v836 = bsl_r(v824, v835, v812);
																															v841 = v836;
																															break 'b203;
																														} else {
																															v838 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v824, v828, v811);
																															v839 = bsl_r(v824, v838, v812);
																															v841 = v839;
																															break 'b203;
																														}
																													}
																													v844 = cne_r(and_r(v841, splat(1u32 as u32)), splat(0u32 as u32));
																													v845 = and_r(v824, v844);
																													v846 = bsl_r(v845, splat(if true { u32::MAX } else { 0 }), v813);
																													v847 = orr_r(v814, v845);
																													v848 = bic_r(v824, v847);
																													v849 = bic_r(v848, v465);
																													v850 = any(&v849);
																													if v850 {
																														'b211: {
																															v852 = (l64(v148)[first(&v849)] as u64);
																															v854 = eq64(v148, splat64(v852 as u64));
																															v855 = bic_r(v849, v854);
																															v856 = any(&v855);
																															if v856 {
																																v859 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v849, v148, v811, v800);
																																v860 = bsl_r(v849, v859, v815);
																																v865 = v860;
																																break 'b211;
																															} else {
																																v862 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v849, v852, v811, v800);
																																v863 = bsl_r(v849, v862, v815);
																																v865 = v863;
																																break 'b211;
																															}
																														}
																														v866 = bsl_r(v849, v865, v811);
																														(v810, v811, v812, v813, v814, v815) = (v849, v866, v841, v846, v847, v865);
																														continue 'l183;
																													} else {
																														(v818, v819) = (v846, v841);
																														break 'b197;
																													}
																												} else {
																													(v818, v819) = (v813, v812);
																													break 'b197;
																												}
																											} else {
																												(v818, v819) = (v813, v812);
																												break 'b197;
																											}
																										}
																										v820 = bic_r(v577, v465);
																										(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v820, v818, v580, v581, v582, v583, v584, v800, v808, v819, v815, v589);
																										break 'b117;
																									}
																								} else {
																									if ((v618 == 19u32)) {
																										'b170: {
																											v868 = (l64(v148)[first(&v577)] as u64);
																											v870 = eq64(v148, splat64(v868 as u64));
																											v871 = bic_r(v577, v870);
																											v872 = any(&v871);
																											if v872 {
																												v876 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561);
																												v877 = bsl_r(v577, v876, v589);
																												v882 = v877;
																												break 'b170;
																											} else {
																												v879 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v868, v561);
																												v880 = bsl_r(v577, v879, v589);
																												v882 = v880;
																												break 'b170;
																											}
																										}
																										v884 = bsl_r(v577, cgt_r(v882, splat(1u32 as u32)), v579);
																										(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v577, v884, v580, v581, v582, v583, v584, v585, v586, v587, v588, v882);
																										break 'b117;
																									} else {
																										v874 = bsl_r(v577, splat(if false { u32::MAX } else { 0 }), v579);
																										(v886, v887, v888, v889) = (v577, splat(0u32 as u32), v874, v28);
																										'l164: loop {
																											'b179: {
																												v890 = any(&v886);
																												if v890 {
																													v896 = lda_u8(add64(v575, splat64(5u64 as u64)), v886);
																													v899 = clt_r(v887, v896);
																													v900 = and_r(v886, v899);
																													v901 = any(&v900);
																													if v901 {
																														v904 = add64(v575, splat64(8u64 as u64));
																														v907 = add64(v904, mul64(cat_w(v887, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																														v908 = lda_u16(v907, v900);
																														v911 = ceq_r(v908, splat(v619 as u32));
																														v912 = and_r(v900, v911);
																														v913 = bsl_r(v912, splat(if true { u32::MAX } else { 0 }), v888);
																														v914 = orr_r(v889, v912);
																														v915 = bic_r(v900, v914);
																														v916 = bic_r(v915, v465);
																														v917 = lda_u16(v907, v916);
																														v920 = cgt_r(v917, splat(v619 as u32));
																														v921 = and_r(v916, v920);
																														v922 = orr_r(v914, v921);
																														v923 = bic_r(v900, v922);
																														v924 = bic_r(v923, v465);
																														v925 = any(&v924);
																														if v925 {
																															v929 = bsl_r(v924, add_r(v887, splat(1u32 as u32)), v887);
																															(v886, v887, v888, v889) = (v924, v929, v913, v922);
																															continue 'l164;
																														} else {
																															v892 = v913;
																															break 'b179;
																														}
																													} else {
																														v892 = v888;
																														break 'b179;
																													}
																												} else {
																													v892 = v888;
																													break 'b179;
																												}
																											}
																											v893 = bic_r(v577, v465);
																											(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v893, v892, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																											break 'b117;
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																		v656 = any(&v644);
																		if v656 {
																			v932 = fla(cx.fp as u64 + 35328, 32);
																			v935 = add64(v932, mul64(cat_w(v578, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																			v937 = R(core::array::from_fn(|r| vshlq_u32(and_r(v645, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v525.0[r], vdupq_n_u32(31))))));
																			v938 = lda_u32(v935, v644);
																			sta_u32(v935, v644, orr_r(v938, v937));
																			(v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655);
																			break 'b112;
																		} else {
																			(v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655);
																			break 'b112;
																		}
																	} else {
																		(v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																		break 'b112;
																	}
																}
																v634 = bic_r(v577, v465);
																v635 = any(&v634);
																if v635 {
																	v944 = bsl_r(v634, add_r(v578, splat(1u32 as u32)), v578);
																	if v635 {
																		v947 = (words8(v944)[first(&v634)] as u32);
																		if ((v947 < 8u32)) {
																			(v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589) = (v634, v944, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
																			continue 'l88;
																		} else {
																			(v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605) = (v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
																			break 'b89;
																		}
																	} else {
																		(v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605) = (v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
																		break 'b89;
																	}
																} else {
																	(v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605) = (v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
																	break 'b89;
																}
															}
														}
													} else {
														(v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605) = (v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537);
														break 'b89;
													}
												}
												v606 = bic_r(v557, v465);
												v607 = any(&v606);
												if v607 {
													v954 = bsl_r(v606, add_r(v525, splat(1u32 as u32)), v525);
													(v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537) = (v606, v954, v575, v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605);
													continue 'l53;
												} else {
													(v540, v541, v542, v543, v544, v545, v546, v547, v548, v549, v550, v551) = (v575, v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605);
													break 'b66;
												}
											} else {
												(v540, v541, v542, v543, v544, v545, v546, v547, v548, v549, v550, v551) = (v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537);
												break 'b66;
											}
										} else {
											(v540, v541, v542, v543, v544, v545, v546, v547, v548, v549, v550, v551) = (v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537);
											break 'b66;
										}
									}
									'b77: {
										v552 = bic_r(v510, v465);
										v553 = any(&v552);
										if v553 {
											if v553 {
												v977 = (words8(v479)[first(&v552)] as u32);
												v982 = (words8(and_r(bsl_r(v552, splat(if ((v977.wrapping_add(0u32) < v61)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v552)] as i32);
												if ((v982 != 0)) {
													(v959, v960) = (v552, splat(0u32 as u32));
													'l90: loop {
														v964 = add_r(add_r(mul_r(add_r(v479, v960), splat(v63 as u32)), v227), v458);
														v967 = add64(splat64(v12 as u64), mul64(cat_w(v964, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
														v968 = fla(cx.fp as u64 + 35328, 32);
														v972 = lda_u32(add64(v968, mul64(cat_w(v960, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v959);
														{ let i = words8(v964); stj_u32(v959, v972, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v974 = bic_r(v959, v465);
														v975 = any(&v974);
														if v975 {
															v989 = bsl_r(v974, add_r(v960, splat(1u32 as u32)), v960);
															if v975 {
																'b122: {
																	v992 = (words8(v989)[first(&v974)] as u32);
																	v993 = (v992 < 8u32);
																	if v993 {
																		v996 = (words8(v479)[first(&v974)] as u32);
																		v999 = bsl_r(v974, splat(if ((v996.wrapping_add(v992) < v61)) { u32::MAX } else { 0 }), splat(if v993 { u32::MAX } else { 0 }));
																		v1002 = v999;
																		break 'b122;
																	} else {
																		v1002 = splat(if v993 { u32::MAX } else { 0 });
																		break 'b122;
																	}
																}
																v1004 = (words8(and_r(v1002, splat(1)))[first(&v974)] as i32);
																if ((v1004 != 0)) {
																	(v959, v960) = (v974, v989);
																	continue 'l90;
																} else {
																	break 'b77;
																}
															} else {
																break 'b77;
															}
														} else {
															break 'b77;
														}
													}
												} else {
													break 'b77;
												}
											} else {
												break 'b77;
											}
										} else {
											break 'b77;
										}
									}
									v498 = any(&v510);
									if v498 {
										v1010 = bsl_r(v510, add_r(v479, splat(8u32 as u32)), v479);
										if v498 {
											v1013 = (words8(v1010)[first(&v510)] as u32);
											if ((v1013 < v61)) {
												(v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v510, v540, v1010, v541, v542, v543, v544, v545, v546, v547, v548, v549, v550, v551);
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
	let mut v34: u32;
	let mut v57: bool;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v94: R<8>;
	let mut v95: R<16>;
	let mut v96: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: R<16>;
	let mut v122: R<16>;
	let mut v125: u64;
	let mut v131: R<16>;
	let mut v133: R<16>;
	let mut v84: u32;
	let mut v89: u32;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: bool;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: bool;
	let mut v171: R<8>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v147: R<16>;
	let mut v148: R<16>;
	let mut v149: R<16>;
	let mut v151: R<8>;
	let mut v152: R<16>;
	let mut v153: R<16>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<8>;
	let mut v159: bool;
	let mut v160: R<8>;
	let mut v161: bool;
	let mut v1581: R<16>;
	let mut v1582: u64;
	let mut v1583: R<16>;
	let mut v1584: u64;
	let mut v1586: u32;
	let mut v1588: u64;
	let mut v1589: R<8>;
	let mut v1593: R<16>;
	let mut v1595: R<16>;
	let mut v1596: u64;
	let mut v1600: R<16>;
	let mut v1602: R<16>;
	let mut v1606: R<8>;
	let mut v1607: R<8>;
	let mut v1609: R<8>;
	let mut v1611: R<8>;
	let mut v1612: R<8>;
	let mut v1613: bool;
	let mut v188: R<16>;
	let mut v189: u64;
	let mut v190: R<16>;
	let mut v191: u64;
	let mut v193: u32;
	let mut v195: u64;
	let mut v198: R<8>;
	let mut v199: u64;
	let mut v1019: R<8>;
	let mut v1021: R<8>;
	let mut v1022: R<8>;
	let mut v1024: R<8>;
	let mut v1025: R<8>;
	let mut v1026: R<8>;
	let mut v1027: R<8>;
	let mut v1028: bool;
	let mut v200: R<8>;
	let mut v1031: R<8>;
	let mut v1033: R<8>;
	let mut v1034: R<8>;
	let mut v1035: R<8>;
	let mut v203: R<16>;
	let mut v207: R<16>;
	let mut v205: bool;
	let mut v208: R<8>;
	let mut v212: R<16>;
	let mut v214: R<16>;
	let mut v215: u64;
	let mut v219: R<16>;
	let mut v221: R<16>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v228: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: bool;
	let mut v234: R<16>;
	let mut v235: u64;
	let mut v237: u32;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: bool;
	let mut v1038: R<8>;
	let mut v1039: R<16>;
	let mut v1040: R<8>;
	let mut v1041: R<8>;
	let mut v1042: R<8>;
	let mut v1043: R<8>;
	let mut v1044: R<8>;
	let mut v1045: R<8>;
	let mut v1046: R<8>;
	let mut v1047: R<8>;
	let mut v1048: R<8>;
	let mut v1049: R<8>;
	let mut v1050: R<8>;
	let mut v1051: R<8>;
	let mut v458: R<8>;
	let mut v460: R<8>;
	let mut v461: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v466: R<8>;
	let mut v467: bool;
	let mut v245: R<16>;
	let mut v246: u64;
	let mut v247: R<16>;
	let mut v248: u64;
	let mut v250: u32;
	let mut v253: R<16>;
	let mut v254: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v1052: bool;
	let mut v470: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v259: R<8>;
	let mut v1061: R<8>;
	let mut v1062: R<8>;
	let mut v262: R<16>;
	let mut v264: bool;
	let mut v1063: R<16>;
	let mut v1068: R<8>;
	let mut v1069: bool;
	let mut v1071: R<8>;
	let mut v1085: R<8>;
	let mut v1086: R<8>;
	let mut v1087: R<16>;
	let mut v1088: R<8>;
	let mut v1089: R<8>;
	let mut v1090: R<8>;
	let mut v1091: R<8>;
	let mut v1092: R<8>;
	let mut v1093: R<8>;
	let mut v1094: R<8>;
	let mut v1095: R<8>;
	let mut v1096: R<8>;
	let mut v1097: R<8>;
	let mut v1098: R<8>;
	let mut v477: R<8>;
	let mut v478: R<16>;
	let mut v479: R<8>;
	let mut v480: R<8>;
	let mut v481: R<8>;
	let mut v482: R<8>;
	let mut v483: R<8>;
	let mut v484: R<8>;
	let mut v485: R<8>;
	let mut v486: R<8>;
	let mut v487: R<8>;
	let mut v488: R<8>;
	let mut v489: R<8>;
	let mut v490: R<8>;
	let mut v266: R<16>;
	let mut v267: u64;
	let mut v269: u32;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v1076: R<8>;
	let mut v1099: bool;
	let mut v491: bool;
	let mut v277: R<16>;
	let mut v278: u64;
	let mut v279: R<16>;
	let mut v280: u64;
	let mut v282: u32;
	let mut v285: R<16>;
	let mut v286: R<8>;
	let mut v289: R<8>;
	let mut v290: R<16>;
	let mut v1079: u32;
	let mut v1117: R<8>;
	let mut v1118: R<8>;
	let mut v1119: bool;
	let mut v1101: R<16>;
	let mut v1102: R<8>;
	let mut v1103: R<8>;
	let mut v1104: R<8>;
	let mut v1105: R<8>;
	let mut v1106: R<8>;
	let mut v1107: R<8>;
	let mut v1108: R<8>;
	let mut v1109: R<8>;
	let mut v1110: R<8>;
	let mut v1111: R<8>;
	let mut v1112: R<8>;
	let mut v500: R<8>;
	let mut v501: R<8>;
	let mut v291: R<8>;
	let mut v1122: R<8>;
	let mut v1123: u64;
	let mut v1125: R<8>;
	let mut v1126: R<8>;
	let mut v1127: bool;
	let mut v1113: R<8>;
	let mut v1114: bool;
	let mut v502: R<16>;
	let mut v507: R<8>;
	let mut v508: bool;
	let mut v510: R<8>;
	let mut v524: R<8>;
	let mut v525: R<8>;
	let mut v526: R<16>;
	let mut v527: R<8>;
	let mut v528: R<8>;
	let mut v529: R<8>;
	let mut v530: R<8>;
	let mut v531: R<8>;
	let mut v532: R<8>;
	let mut v533: R<8>;
	let mut v534: R<8>;
	let mut v535: R<8>;
	let mut v536: R<8>;
	let mut v537: R<8>;
	let mut v294: R<16>;
	let mut v296: bool;
	let mut v1130: R<16>;
	let mut v1131: R<16>;
	let mut v1136: R<16>;
	let mut v1133: R<16>;
	let mut v1134: R<16>;
	let mut v515: R<8>;
	let mut v538: bool;
	let mut v298: R<16>;
	let mut v299: u64;
	let mut v301: u32;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v305: bool;
	let mut v1538: u32;
	let mut v1543: i32;
	let mut v1059: bool;
	let mut v518: u32;
	let mut v556: R<8>;
	let mut v557: R<8>;
	let mut v558: bool;
	let mut v540: R<16>;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v544: R<8>;
	let mut v545: R<8>;
	let mut v546: R<8>;
	let mut v547: R<8>;
	let mut v548: R<8>;
	let mut v549: R<8>;
	let mut v550: R<8>;
	let mut v551: R<8>;
	let mut v309: R<16>;
	let mut v310: u64;
	let mut v311: R<16>;
	let mut v312: u64;
	let mut v314: u32;
	let mut v317: R<16>;
	let mut v318: R<8>;
	let mut v321: R<8>;
	let mut v322: R<16>;
	let mut v1138: R<8>;
	let mut v1139: R<8>;
	let mut v1140: R<8>;
	let mut v1141: R<8>;
	let mut v1142: R<8>;
	let mut v1143: R<8>;
	let mut v1144: R<8>;
	let mut v1145: R<8>;
	let mut v1146: R<8>;
	let mut v1147: R<8>;
	let mut v1148: R<8>;
	let mut v1149: R<8>;
	let mut v1150: R<8>;
	let mut v1156: R<8>;
	let mut v1157: R<8>;
	let mut v1158: R<8>;
	let mut v1159: R<8>;
	let mut v1160: R<8>;
	let mut v1161: R<8>;
	let mut v1162: R<8>;
	let mut v1163: R<8>;
	let mut v1164: R<8>;
	let mut v1165: R<8>;
	let mut v1166: R<8>;
	let mut v1520: R<8>;
	let mut v1521: R<8>;
	let mut v1571: R<8>;
	let mut v561: R<8>;
	let mut v562: u64;
	let mut v564: R<8>;
	let mut v565: R<8>;
	let mut v566: bool;
	let mut v552: R<8>;
	let mut v553: bool;
	let mut v323: R<8>;
	let mut v1151: u32;
	let mut v1152: u32;
	let mut v1153: u32;
	let mut v1167: R<8>;
	let mut v1168: bool;
	let mut v1525: R<8>;
	let mut v1528: R<16>;
	let mut v1529: R<16>;
	let mut v1533: R<8>;
	let mut v1535: R<8>;
	let mut v1536: bool;
	let mut v1574: u32;
	let mut v569: R<16>;
	let mut v570: R<16>;
	let mut v575: R<16>;
	let mut v572: R<16>;
	let mut v573: R<16>;
	let mut v326: R<16>;
	let mut v328: bool;
	let mut v1173: bool;
	let mut v1515: R<8>;
	let mut v1550: R<8>;
	let mut v977: u32;
	let mut v982: i32;
	let mut v498: bool;
	let mut v330: R<16>;
	let mut v331: u64;
	let mut v333: u32;
	let mut v335: R<8>;
	let mut v336: R<8>;
	let mut v337: bool;
	let mut v1178: u32;
	let mut v1179: u32;
	let mut v1180: u32;
	let mut v1184: R<8>;
	let mut v1185: R<8>;
	let mut v1186: R<8>;
	let mut v1187: R<8>;
	let mut v1188: R<8>;
	let mut v1189: R<8>;
	let mut v1190: R<8>;
	let mut v1191: R<8>;
	let mut v1192: R<8>;
	let mut v1193: R<8>;
	let mut v1194: R<8>;
	let mut v1553: u32;
	let mut v1554: bool;
	let mut v577: R<8>;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v581: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: R<8>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v588: R<8>;
	let mut v589: R<8>;
	let mut v595: R<8>;
	let mut v596: R<8>;
	let mut v597: R<8>;
	let mut v598: R<8>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v959: R<8>;
	let mut v960: R<8>;
	let mut v1010: R<8>;
	let mut v341: R<16>;
	let mut v342: u64;
	let mut v343: R<16>;
	let mut v344: u64;
	let mut v346: u32;
	let mut v349: R<16>;
	let mut v350: R<8>;
	let mut v353: R<8>;
	let mut v354: R<16>;
	let mut v1198: R<8>;
	let mut v1201: R<8>;
	let mut v1205: R<8>;
	let mut v1206: R<8>;
	let mut v1207: R<8>;
	let mut v1208: R<8>;
	let mut v1209: R<8>;
	let mut v1210: R<8>;
	let mut v1211: R<8>;
	let mut v1212: R<8>;
	let mut v1213: R<8>;
	let mut v1214: R<8>;
	let mut v1215: R<8>;
	let mut v1216: R<8>;
	let mut v1195: R<8>;
	let mut v1196: bool;
	let mut v1557: u32;
	let mut v1560: R<8>;
	let mut v1563: R<8>;
	let mut v590: u32;
	let mut v591: u32;
	let mut v592: u32;
	let mut v606: R<8>;
	let mut v607: bool;
	let mut v964: R<8>;
	let mut v967: R<16>;
	let mut v968: R<16>;
	let mut v972: R<8>;
	let mut v974: R<8>;
	let mut v975: bool;
	let mut v1013: u32;
	let mut v355: R<8>;
	let mut v1217: bool;
	let mut v1220: R<8>;
	let mut v1223: R<8>;
	let mut v1505: R<8>;
	let mut v1565: i32;
	let mut v612: bool;
	let mut v954: R<8>;
	let mut v989: R<8>;
	let mut v358: R<16>;
	let mut v360: bool;
	let mut v1493: R<16>;
	let mut v1496: R<16>;
	let mut v1498: R<8>;
	let mut v1499: R<8>;
	let mut v1227: u32;
	let mut v1228: u32;
	let mut v1229: R<16>;
	let mut v1230: R<8>;
	let mut v1233: R<8>;
	let mut v1234: R<8>;
	let mut v1235: R<8>;
	let mut v1236: R<8>;
	let mut v1241: R<8>;
	let mut v1508: u32;
	let mut v617: u32;
	let mut v618: u32;
	let mut v619: u32;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v625: R<8>;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v631: R<8>;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v992: u32;
	let mut v993: bool;
	let mut v362: R<16>;
	let mut v363: u64;
	let mut v365: u32;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: bool;
	let mut v1245: u64;
	let mut v1247: R<8>;
	let mut v1248: R<8>;
	let mut v1249: bool;
	let mut v637: R<8>;
	let mut v640: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v646: R<8>;
	let mut v647: R<8>;
	let mut v648: R<8>;
	let mut v649: R<8>;
	let mut v650: R<8>;
	let mut v651: R<8>;
	let mut v652: R<8>;
	let mut v653: R<8>;
	let mut v654: R<8>;
	let mut v655: R<8>;
	let mut v634: R<8>;
	let mut v635: bool;
	let mut v996: u32;
	let mut v999: R<8>;
	let mut v1002: R<8>;
	let mut v373: R<16>;
	let mut v374: u64;
	let mut v375: R<16>;
	let mut v376: u64;
	let mut v378: u32;
	let mut v381: R<16>;
	let mut v382: R<8>;
	let mut v385: R<8>;
	let mut v386: R<16>;
	let mut v1253: R<8>;
	let mut v1254: R<8>;
	let mut v1259: R<8>;
	let mut v1256: R<8>;
	let mut v1257: R<8>;
	let mut v1263: R<8>;
	let mut v1264: u64;
	let mut v1266: R<8>;
	let mut v1267: R<8>;
	let mut v1268: bool;
	let mut v656: bool;
	let mut v659: R<8>;
	let mut v662: R<8>;
	let mut v944: R<8>;
	let mut v1004: i32;
	let mut v387: R<8>;
	let mut v1261: R<8>;
	let mut v1272: R<8>;
	let mut v1273: R<8>;
	let mut v1278: R<8>;
	let mut v1275: R<8>;
	let mut v1276: R<8>;
	let mut v1346: R<8>;
	let mut v1347: u64;
	let mut v1349: R<8>;
	let mut v1350: R<8>;
	let mut v1351: bool;
	let mut v932: R<16>;
	let mut v935: R<16>;
	let mut v937: R<8>;
	let mut v938: R<8>;
	let mut v666: u32;
	let mut v667: u32;
	let mut v668: R<16>;
	let mut v669: R<8>;
	let mut v672: R<8>;
	let mut v673: R<8>;
	let mut v674: R<8>;
	let mut v675: R<8>;
	let mut v680: R<8>;
	let mut v947: u32;
	let mut v390: R<16>;
	let mut v392: bool;
	let mut v1355: R<8>;
	let mut v1356: R<8>;
	let mut v1361: R<8>;
	let mut v1358: R<8>;
	let mut v1359: R<8>;
	let mut v1429: u64;
	let mut v1431: R<8>;
	let mut v1432: R<8>;
	let mut v1433: bool;
	let mut v1435: R<8>;
	let mut v1447: R<8>;
	let mut v1448: R<8>;
	let mut v1449: R<8>;
	let mut v1450: R<8>;
	let mut v684: u64;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v688: bool;
	let mut v394: R<16>;
	let mut v395: u64;
	let mut v397: u32;
	let mut v399: R<8>;
	let mut v400: R<8>;
	let mut v401: bool;
	let mut v1280: R<8>;
	let mut v1281: R<8>;
	let mut v1286: R<8>;
	let mut v1283: R<8>;
	let mut v1284: R<8>;
	let mut v1437: R<8>;
	let mut v1438: R<8>;
	let mut v1443: R<8>;
	let mut v1440: R<8>;
	let mut v1441: R<8>;
	let mut v1451: bool;
	let mut v692: R<8>;
	let mut v693: R<8>;
	let mut v698: R<8>;
	let mut v695: R<8>;
	let mut v696: R<8>;
	let mut v702: R<8>;
	let mut v703: u64;
	let mut v705: R<8>;
	let mut v706: R<8>;
	let mut v707: bool;
	let mut v405: R<16>;
	let mut v406: u64;
	let mut v407: R<16>;
	let mut v408: u64;
	let mut v410: u32;
	let mut v413: R<16>;
	let mut v414: R<8>;
	let mut v417: R<8>;
	let mut v418: R<16>;
	let mut v1288: R<8>;
	let mut v1289: R<8>;
	let mut v1290: R<8>;
	let mut v1291: R<8>;
	let mut v1292: R<8>;
	let mut v1293: R<8>;
	let mut v1363: R<8>;
	let mut v1364: R<8>;
	let mut v1369: R<8>;
	let mut v1366: R<8>;
	let mut v1367: R<8>;
	let mut v1445: R<8>;
	let mut v1457: R<8>;
	let mut v1460: R<8>;
	let mut v1461: R<8>;
	let mut v1462: bool;
	let mut v1453: R<8>;
	let mut v700: R<8>;
	let mut v711: R<8>;
	let mut v712: R<8>;
	let mut v717: R<8>;
	let mut v714: R<8>;
	let mut v715: R<8>;
	let mut v785: R<8>;
	let mut v786: u64;
	let mut v788: R<8>;
	let mut v789: R<8>;
	let mut v790: bool;
	let mut v419: R<8>;
	let mut v1294: bool;
	let mut v1371: R<8>;
	let mut v1372: R<8>;
	let mut v1373: R<8>;
	let mut v1374: R<8>;
	let mut v1375: R<8>;
	let mut v1376: R<8>;
	let mut v1465: R<16>;
	let mut v1468: R<16>;
	let mut v1469: R<8>;
	let mut v1472: R<8>;
	let mut v1473: R<8>;
	let mut v1474: R<8>;
	let mut v1475: R<8>;
	let mut v1476: R<8>;
	let mut v1477: R<8>;
	let mut v1478: R<8>;
	let mut v1481: R<8>;
	let mut v1482: R<8>;
	let mut v1483: R<8>;
	let mut v1484: R<8>;
	let mut v1485: R<8>;
	let mut v1486: bool;
	let mut v1454: R<8>;
	let mut v794: R<8>;
	let mut v795: R<8>;
	let mut v800: R<8>;
	let mut v797: R<8>;
	let mut v798: R<8>;
	let mut v868: u64;
	let mut v870: R<8>;
	let mut v871: R<8>;
	let mut v872: bool;
	let mut v874: R<8>;
	let mut v886: R<8>;
	let mut v887: R<8>;
	let mut v888: R<8>;
	let mut v889: R<8>;
	let mut v422: R<16>;
	let mut v424: bool;
	let mut v1301: R<8>;
	let mut v1302: R<8>;
	let mut v1303: bool;
	let mut v1296: R<8>;
	let mut v1297: R<8>;
	let mut v1377: bool;
	let mut v1490: R<8>;
	let mut v719: R<8>;
	let mut v720: R<8>;
	let mut v725: R<8>;
	let mut v722: R<8>;
	let mut v723: R<8>;
	let mut v876: R<8>;
	let mut v877: R<8>;
	let mut v882: R<8>;
	let mut v879: R<8>;
	let mut v880: R<8>;
	let mut v890: bool;
	let mut v426: R<16>;
	let mut v427: u64;
	let mut v429: u32;
	let mut v431: R<8>;
	let mut v432: R<8>;
	let mut v433: bool;
	let mut v1306: u64;
	let mut v1308: R<8>;
	let mut v1309: R<8>;
	let mut v1310: bool;
	let mut v1298: R<8>;
	let mut v1384: R<8>;
	let mut v1385: R<8>;
	let mut v1386: bool;
	let mut v1379: R<8>;
	let mut v1380: R<8>;
	let mut v727: R<8>;
	let mut v728: R<8>;
	let mut v729: R<8>;
	let mut v730: R<8>;
	let mut v731: R<8>;
	let mut v732: R<8>;
	let mut v802: R<8>;
	let mut v803: R<8>;
	let mut v808: R<8>;
	let mut v805: R<8>;
	let mut v806: R<8>;
	let mut v884: R<8>;
	let mut v896: R<8>;
	let mut v899: R<8>;
	let mut v900: R<8>;
	let mut v901: bool;
	let mut v892: R<8>;
	let mut v437: R<16>;
	let mut v438: u64;
	let mut v439: R<16>;
	let mut v440: u64;
	let mut v442: u32;
	let mut v445: R<16>;
	let mut v446: R<8>;
	let mut v449: R<8>;
	let mut v450: R<16>;
	let mut v1313: R<8>;
	let mut v1314: R<8>;
	let mut v1319: R<8>;
	let mut v1316: R<8>;
	let mut v1317: R<8>;
	let mut v1389: u64;
	let mut v1391: R<8>;
	let mut v1392: R<8>;
	let mut v1393: bool;
	let mut v1381: R<8>;
	let mut v733: bool;
	let mut v810: R<8>;
	let mut v811: R<8>;
	let mut v812: R<8>;
	let mut v813: R<8>;
	let mut v814: R<8>;
	let mut v815: R<8>;
	let mut v904: R<16>;
	let mut v907: R<16>;
	let mut v908: R<8>;
	let mut v911: R<8>;
	let mut v912: R<8>;
	let mut v913: R<8>;
	let mut v914: R<8>;
	let mut v915: R<8>;
	let mut v916: R<8>;
	let mut v917: R<8>;
	let mut v920: R<8>;
	let mut v921: R<8>;
	let mut v922: R<8>;
	let mut v923: R<8>;
	let mut v924: R<8>;
	let mut v925: bool;
	let mut v893: R<8>;
	let mut v451: R<8>;
	let mut v1322: R<8>;
	let mut v1323: R<8>;
	let mut v1324: R<8>;
	let mut v1325: R<8>;
	let mut v1326: R<8>;
	let mut v1327: R<8>;
	let mut v1328: bool;
	let mut v1396: R<8>;
	let mut v1397: R<8>;
	let mut v1402: R<8>;
	let mut v1399: R<8>;
	let mut v1400: R<8>;
	let mut v740: R<8>;
	let mut v741: R<8>;
	let mut v742: bool;
	let mut v735: R<8>;
	let mut v736: R<8>;
	let mut v816: bool;
	let mut v929: R<8>;
	let mut v454: R<16>;
	let mut v456: R<16>;
	let mut v1330: u64;
	let mut v1332: R<8>;
	let mut v1333: R<8>;
	let mut v1334: bool;
	let mut v1405: R<8>;
	let mut v1406: R<8>;
	let mut v1407: R<8>;
	let mut v1408: R<8>;
	let mut v1409: R<8>;
	let mut v1410: R<8>;
	let mut v1411: bool;
	let mut v745: u64;
	let mut v747: R<8>;
	let mut v748: R<8>;
	let mut v749: bool;
	let mut v737: R<8>;
	let mut v823: R<8>;
	let mut v824: R<8>;
	let mut v825: bool;
	let mut v818: R<8>;
	let mut v819: R<8>;
	let mut v1337: R<8>;
	let mut v1338: R<8>;
	let mut v1343: R<8>;
	let mut v1340: R<8>;
	let mut v1341: R<8>;
	let mut v1413: u64;
	let mut v1415: R<8>;
	let mut v1416: R<8>;
	let mut v1417: bool;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v758: R<8>;
	let mut v755: R<8>;
	let mut v756: R<8>;
	let mut v828: u64;
	let mut v830: R<8>;
	let mut v831: R<8>;
	let mut v832: bool;
	let mut v820: R<8>;
	let mut v1344: R<8>;
	let mut v1420: R<8>;
	let mut v1421: R<8>;
	let mut v1426: R<8>;
	let mut v1423: R<8>;
	let mut v1424: R<8>;
	let mut v761: R<8>;
	let mut v762: R<8>;
	let mut v763: R<8>;
	let mut v764: R<8>;
	let mut v765: R<8>;
	let mut v766: R<8>;
	let mut v767: bool;
	let mut v835: R<8>;
	let mut v836: R<8>;
	let mut v841: R<8>;
	let mut v838: R<8>;
	let mut v839: R<8>;
	let mut v1427: R<8>;
	let mut v769: u64;
	let mut v771: R<8>;
	let mut v772: R<8>;
	let mut v773: bool;
	let mut v844: R<8>;
	let mut v845: R<8>;
	let mut v846: R<8>;
	let mut v847: R<8>;
	let mut v848: R<8>;
	let mut v849: R<8>;
	let mut v850: bool;
	let mut v776: R<8>;
	let mut v777: R<8>;
	let mut v782: R<8>;
	let mut v779: R<8>;
	let mut v780: R<8>;
	let mut v852: u64;
	let mut v854: R<8>;
	let mut v855: R<8>;
	let mut v856: bool;
	let mut v783: R<8>;
	let mut v859: R<8>;
	let mut v860: R<8>;
	let mut v865: R<8>;
	let mut v862: R<8>;
	let mut v863: R<8>;
	let mut v866: R<8>;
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
		v34 = 0u32;
		v57 = false;
		v59 = (((v13.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v13.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v23 != 0)) {
			v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v70 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v66 >= v70)) {
				return;
			} else {
				v75 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v80 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v75 >= v80)) {
					return;
				} else {
					v84 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v89 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v84 >= v89)) {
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
	v94 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v95 = fla(cx.fp as u64 + 11776, 80);
	v96 = (cx.fp as u64 + 42240);
	(((v96 as u64)) as *mut u64).write_unaligned(v14);
	v98 = (cx.fp as u64 + 42248);
	(((v98 as u64)) as *mut u64).write_unaligned(v15);
	v100 = (cx.fp as u64 + 42256);
	(((v100 as u64)) as *mut u64).write_unaligned(v16);
	v102 = (cx.fp as u64 + 42264);
	(((v102 as u64)) as *mut u64).write_unaligned(v17);
	v104 = (cx.fp as u64 + 42272);
	(((v104 as u64)) as *mut u64).write_unaligned(v18);
	v106 = (cx.fp as u64 + 42280);
	(((v106 as u64)) as *mut u64).write_unaligned(v19);
	v108 = (cx.fp as u64 + 42288);
	(((v108 as u64)) as *mut u64).write_unaligned(v20);
	v110 = (cx.fp as u64 + 42296);
	(((v110 as u64)) as *mut u64).write_unaligned(v21);
	v112 = (cx.fp as u64 + 42304);
	(((v112 as u64)) as *mut u64).write_unaligned(v22);
	v114 = (cx.fp as u64 + 44544);
	{ let f = [(v96 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v114 as u64) as *mut u8, 72); }
	v116 = (cx.fp as u64 + 16896);
	{ let f = [(v114 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v116 as u64) as *mut u8, 72); }
	v118 = (cx.fp as u64 + 39936);
	{ let f = [(v116 as u64); 32]; core::ptr::copy(f[first(&v9)] as *const u8, (v118 as u64) as *mut u8, 72); }
	v120 = fla(cx.fp as u64 + 42752, 80);
	cpy(at((cx.fp as u64 + 42752), iota(0), 80), [(v118 as u64); 32], &v9, 72);
	v122 = fla(cx.fp as u64 + 42824, 80);
	v125 = (((v59 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	{ let i = words8(iota(0)); stjf_u64(splat64(v10.wrapping_add(((((v125 & ((!63u64)))) as u64))) as u64), |j| (((cx.fp as u64 + 42824)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v131 = fla(cx.fp as u64 + 45568, 80);
	cpy(at((cx.fp as u64 + 45568), iota(0), 80), at((cx.fp as u64 + 42752), iota(0), 80), &v9, 80);
	v133 = fla(cx.fp as u64 + 14336, 80);
	cpy(at((cx.fp as u64 + 14336), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v9, 80);
	cpy(at((cx.fp as u64 + 11776), iota(0), 80), at((cx.fp as u64 + 14336), iota(0), 80), &v9, 80);
	if ((v59 == 0u32)) {
		return;
	} else {
		(v140, v141, v142) = (v9, splat(v59 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v143 = any(&v140);
				if v143 {
					v165 = cgt_r(sub_r(v141, v142), splat(1u32 as u32));
					v166 = and_r(v140, v165);
					v167 = any(&v166);
					if v167 {
						v171 = R(core::array::from_fn(|r| vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1))));
						v176 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v166, v171), 136);
						v177 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32(-5))));
						v181 = cle_r(add_r(v177, mul_r(splat(2u32 as u32), v171)), v94);
						v182 = and_r(v166, v181);
						v183 = bic_r(v166, v181);
						v184 = bsl_r(v182, v171, v142);
						v185 = bsl_r(v183, v171, v141);
						(v140, v141, v142) = (v166, v185, v184);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v147 = add64(splat64(v10 as u64), mul64(cat_w(v142, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
			v148 = fla(cx.fp as u64 + 24320, 152);
			v149 = fla(cx.fp as u64 + 44544, 152);
			v151 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(124u64)) as *const u8, v142, 136);
			v152 = add64(v95, splat64(64u64 as u64));
			v153 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
			v154 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
			v156 = (((v154.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v158 = ceq_r(splat(v156 as u32), v151);
			v159 = any(&v158);
			v160 = bic_r(v9, v158);
			v161 = any(&v160);
			if v161 {
				'b24: {
					if v159 {
						v188 = ld_u64(((cx.fp as u64 + 11776)) as *const u8, iota(0), 80);
						v189 = (((cx.fp as u64 + 11776).wrapping_add(first(&v158) as u64 * 80)) as *const u64).read_unaligned();
						v190 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
						v191 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v158) as u64 * 80)) as *const u64).read_unaligned();
						v193 = (((v191.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v195 = v189.wrapping_sub(((v193 as u64)));
						(v198, v199) = (v158, v195);
						break 'b24;
					} else {
						(v198, v199) = (v28, v32);
						break 'b24;
					}
				}
				'b31: {
					v200 = bic_r(v9, v198);
					if ((v156 == 0u32)) {
						v203 = bsl_w(v200, splat64(0u64 as u64), splat64(v199 as u64));
						v207 = v203;
						break 'b31;
					} else {
						v205 = any(&v200);
						if v205 {
							'b43: {
								v234 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v235 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v200) as u64 * 80)) as *const u64).read_unaligned();
								v237 = (((v235.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v239 = ceq_r(splat(v237 as u32), v151);
								v240 = and_r(v200, v239);
								v241 = any(&v240);
								if v241 {
									v245 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(8u64)) as *const u8, iota(0), 80);
									v246 = (((cx.fp as u64 + 11776).wrapping_add(8u64).wrapping_add(first(&v240) as u64 * 80)) as *const u64).read_unaligned();
									v247 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v248 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v240) as u64 * 80)) as *const u64).read_unaligned();
									v250 = (((v248.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v253 = bsl_w(v240, splat64(v246.wrapping_sub(((v250 as u64))) as u64), splat64(v199 as u64));
									v254 = orr_r(v198, v240);
									(v257, v258) = (v254, v253);
									break 'b43;
								} else {
									(v257, v258) = (v198, splat64(v199 as u64));
									break 'b43;
								}
							}
							v259 = bic_r(v200, v257);
							if ((v237 == 0u32)) {
								v262 = bsl_w(v259, splat64(0u64 as u64), v258);
								v207 = v262;
								break 'b31;
							} else {
								v264 = any(&v259);
								if v264 {
									'b68: {
										v266 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
										v267 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v259) as u64 * 80)) as *const u64).read_unaligned();
										v269 = (((v267.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v271 = ceq_r(splat(v269 as u32), v151);
										v272 = and_r(v259, v271);
										v273 = any(&v272);
										if v273 {
											v277 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(16u64)) as *const u8, iota(0), 80);
											v278 = (((cx.fp as u64 + 11776).wrapping_add(16u64).wrapping_add(first(&v272) as u64 * 80)) as *const u64).read_unaligned();
											v279 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v280 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v272) as u64 * 80)) as *const u64).read_unaligned();
											v282 = (((v280.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
											v285 = bsl_w(v272, splat64(v278.wrapping_sub(((v282 as u64))) as u64), v258);
											v286 = orr_r(v257, v272);
											(v289, v290) = (v286, v285);
											break 'b68;
										} else {
											(v289, v290) = (v257, v258);
											break 'b68;
										}
									}
									v291 = bic_r(v259, v289);
									if ((v269 == 0u32)) {
										v294 = bsl_w(v291, splat64(0u64 as u64), v290);
										v207 = v294;
										break 'b31;
									} else {
										v296 = any(&v291);
										if v296 {
											'b108: {
												v298 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
												v299 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v291) as u64 * 80)) as *const u64).read_unaligned();
												v301 = (((v299.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
												v303 = ceq_r(splat(v301 as u32), v151);
												v304 = and_r(v291, v303);
												v305 = any(&v304);
												if v305 {
													v309 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(24u64)) as *const u8, iota(0), 80);
													v310 = (((cx.fp as u64 + 11776).wrapping_add(24u64).wrapping_add(first(&v304) as u64 * 80)) as *const u64).read_unaligned();
													v311 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v312 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v304) as u64 * 80)) as *const u64).read_unaligned();
													v314 = (((v312.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v317 = bsl_w(v304, splat64(v310.wrapping_sub(((v314 as u64))) as u64), v290);
													v318 = orr_r(v289, v304);
													(v321, v322) = (v318, v317);
													break 'b108;
												} else {
													(v321, v322) = (v289, v290);
													break 'b108;
												}
											}
											v323 = bic_r(v291, v321);
											if ((v301 == 0u32)) {
												v326 = bsl_w(v323, splat64(0u64 as u64), v322);
												v207 = v326;
												break 'b31;
											} else {
												v328 = any(&v323);
												if v328 {
													'b156: {
														v330 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
														v331 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v323) as u64 * 80)) as *const u64).read_unaligned();
														v333 = (((v331.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
														v335 = ceq_r(splat(v333 as u32), v151);
														v336 = and_r(v323, v335);
														v337 = any(&v336);
														if v337 {
															v341 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(32u64)) as *const u8, iota(0), 80);
															v342 = (((cx.fp as u64 + 11776).wrapping_add(32u64).wrapping_add(first(&v336) as u64 * 80)) as *const u64).read_unaligned();
															v343 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v344 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v336) as u64 * 80)) as *const u64).read_unaligned();
															v346 = (((v344.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
															v349 = bsl_w(v336, splat64(v342.wrapping_sub(((v346 as u64))) as u64), v322);
															v350 = orr_r(v321, v336);
															(v353, v354) = (v350, v349);
															break 'b156;
														} else {
															(v353, v354) = (v321, v322);
															break 'b156;
														}
													}
													v355 = bic_r(v323, v353);
													if ((v333 == 0u32)) {
														v358 = bsl_w(v355, splat64(0u64 as u64), v354);
														v207 = v358;
														break 'b31;
													} else {
														v360 = any(&v355);
														if v360 {
															'b208: {
																v362 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																v363 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v355) as u64 * 80)) as *const u64).read_unaligned();
																v365 = (((v363.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																v367 = ceq_r(splat(v365 as u32), v151);
																v368 = and_r(v355, v367);
																v369 = any(&v368);
																if v369 {
																	v373 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(40u64)) as *const u8, iota(0), 80);
																	v374 = (((cx.fp as u64 + 11776).wrapping_add(40u64).wrapping_add(first(&v368) as u64 * 80)) as *const u64).read_unaligned();
																	v375 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v376 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v368) as u64 * 80)) as *const u64).read_unaligned();
																	v378 = (((v376.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																	v381 = bsl_w(v368, splat64(v374.wrapping_sub(((v378 as u64))) as u64), v354);
																	v382 = orr_r(v353, v368);
																	(v385, v386) = (v382, v381);
																	break 'b208;
																} else {
																	(v385, v386) = (v353, v354);
																	break 'b208;
																}
															}
															v387 = bic_r(v355, v385);
															if ((v365 == 0u32)) {
																v390 = bsl_w(v387, splat64(0u64 as u64), v386);
																v207 = v390;
																break 'b31;
															} else {
																v392 = any(&v387);
																if v392 {
																	'b258: {
																		v394 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																		v395 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v387) as u64 * 80)) as *const u64).read_unaligned();
																		v397 = (((v395.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v399 = ceq_r(splat(v397 as u32), v151);
																		v400 = and_r(v387, v399);
																		v401 = any(&v400);
																		if v401 {
																			v405 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(48u64)) as *const u8, iota(0), 80);
																			v406 = (((cx.fp as u64 + 11776).wrapping_add(48u64).wrapping_add(first(&v400) as u64 * 80)) as *const u64).read_unaligned();
																			v407 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v408 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v400) as u64 * 80)) as *const u64).read_unaligned();
																			v410 = (((v408.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																			v413 = bsl_w(v400, splat64(v406.wrapping_sub(((v410 as u64))) as u64), v386);
																			v414 = orr_r(v385, v400);
																			(v417, v418) = (v414, v413);
																			break 'b258;
																		} else {
																			(v417, v418) = (v385, v386);
																			break 'b258;
																		}
																	}
																	v419 = bic_r(v387, v417);
																	if ((v397 == 0u32)) {
																		v422 = bsl_w(v419, splat64(0u64 as u64), v418);
																		v207 = v422;
																		break 'b31;
																	} else {
																		v424 = any(&v419);
																		if v424 {
																			'b307: {
																				v426 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																				v427 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v419) as u64 * 80)) as *const u64).read_unaligned();
																				v429 = (((v427.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																				v431 = ceq_r(splat(v429 as u32), v151);
																				v432 = and_r(v419, v431);
																				v433 = any(&v432);
																				if v433 {
																					v437 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(56u64)) as *const u8, iota(0), 80);
																					v438 = (((cx.fp as u64 + 11776).wrapping_add(56u64).wrapping_add(first(&v432) as u64 * 80)) as *const u64).read_unaligned();
																					v439 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
																					v440 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v432) as u64 * 80)) as *const u64).read_unaligned();
																					v442 = (((v440.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																					v445 = bsl_w(v432, splat64(v438.wrapping_sub(((v442 as u64))) as u64), v418);
																					v446 = orr_r(v417, v432);
																					(v449, v450) = (v446, v445);
																					break 'b307;
																				} else {
																					(v449, v450) = (v417, v418);
																					break 'b307;
																				}
																			}
																			v451 = bic_r(v419, v449);
																			if ((v429 == 0u32)) {
																				v454 = bsl_w(v451, splat64(0u64 as u64), v450);
																				v207 = v454;
																				break 'b31;
																			} else {
																				v456 = bsl_w(v451, splat64(0u64 as u64), v450);
																				v207 = v456;
																				break 'b31;
																			}
																		} else {
																			v207 = v418;
																			break 'b31;
																		}
																	}
																} else {
																	v207 = v386;
																	break 'b31;
																}
															}
														} else {
															v207 = v354;
															break 'b31;
														}
													}
												} else {
													v207 = v322;
													break 'b31;
												}
											}
										} else {
											v207 = v290;
											break 'b31;
										}
									}
								} else {
									v207 = v258;
									break 'b31;
								}
							}
						} else {
							v207 = splat64(v199 as u64);
							break 'b31;
						}
					}
				}
				v208 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v142, 136);
				{ let i = words8(iota(0)); stjf_u64(add64(v207, cat_w(v208, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v212 = fla(cx.fp as u64 + 44552, 152);
				v214 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(72u64)) as *const u8, iota(0), 80);
				v215 = (((cx.fp as u64 + 11776).wrapping_add(72u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v215 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v142, 136), &v9, 136);
				v219 = fla(cx.fp as u64 + 49664, 152);
				cpy(at((cx.fp as u64 + 49664), iota(0), 152), at((cx.fp as u64 + 44544), iota(0), 152), &v9, 152);
				v221 = fla(cx.fp as u64 + 29184, 152);
				cpy(at((cx.fp as u64 + 29184), iota(0), 152), at((cx.fp as u64 + 49664), iota(0), 152), &v9, 152);
				cpy(at((cx.fp as u64 + 24320), iota(0), 152), at((cx.fp as u64 + 29184), iota(0), 152), &v9, 152);
				v225 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v142, 136);
				v226 = R(core::array::from_fn(|r| vshlq_u32(v225.0[r], vdupq_n_s32(-5))));
				v228 = add_r(v226, mul_r(splat(2u32 as u32), v142));
				v230 = clt_r(v94, v228);
				v231 = bic_r(v9, v230);
				v232 = any(&v231);
				if v232 {
					v458 = sub_r(v94, v228);
					v460 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v231, v142), 136);
					v461 = mul_r(v458, splat(32u32 as u32));
					v463 = cge_r(v461, v460);
					v464 = and_r(v231, v463);
					v465 = orr_r(v230, v464);
					v466 = bic_r(v231, v465);
					v467 = any(&v466);
					if v467 {
						v470 = sub_r(v460, v461);
						v472 = clt_r(splat(32u32 as u32), v470);
						v473 = bic_r(v466, v472);
						v474 = bsl_r(v473, v470, splat(32u32 as u32));
						if v467 {
							if ((0u32 < v61)) {
								(v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v466, splat64(v32 as u64), splat(0u32 as u32), splat(if v57 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32));
								'l59: loop {
									'b75: {
										v491 = any(&v477);
										if v491 {
											(v500, v501) = (v477, splat(0u32 as u32));
											'l74: loop {
												v502 = fla(cx.fp as u64 + 35328, 32);
												sta_u32(add64(v502, mul64(cat_w(v501, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v500, splat(0u32 as u32));
												v507 = bic_r(v500, v465);
												v508 = any(&v507);
												if v508 {
													v515 = bsl_r(v507, add_r(v501, splat(1u32 as u32)), v501);
													if v508 {
														v518 = (words8(v515)[first(&v507)] as u32);
														if ((v518 < 8u32)) {
															(v500, v501) = (v507, v515);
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
									v510 = bic_r(v477, v465);
									(v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537) = (v510, splat(0u32 as u32), v478, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
									'l84: loop {
										'b107: {
											v538 = any(&v524);
											if v538 {
												v556 = clt_r(v525, v474);
												v557 = and_r(v524, v556);
												v558 = any(&v557);
												if v558 {
													'b128: {
														v561 = add_r(v461, v525);
														v562 = (l64(v148)[first(&v557)] as u64);
														v564 = eq64(v148, splat64(v562 as u64));
														v565 = bic_r(v557, v564);
														v566 = any(&v565);
														if v566 {
															v569 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v557, v148, v561);
															v570 = bsl_w(v557, v569, v526);
															v575 = v570;
															break 'b128;
														} else {
															v572 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v557, v562, v561);
															v573 = bsl_w(v557, v572, v526);
															v575 = v573;
															break 'b128;
														}
													}
													'b152: {
														if v558 {
															(v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589) = (v557, splat(0u32 as u32), v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537);
															'l151: loop {
																v590 = (words8(v479)[first(&v577)] as u32);
																v591 = (words8(v578)[first(&v577)] as u32);
																v592 = v590.wrapping_add(v591);
																if ((v592 >= v61)) {
																	(v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605) = (v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																	break 'b152;
																} else {
																	'b193: {
																		v612 = any(&v577);
																		if v612 {
																			'b202: {
																				v617 = (((v11.wrapping_add((((v592 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v618 = (v617 & 255u32);
																				v619 = v617.wrapping_shr(8u32 as u32);
																				if ((v618 == 1u32)) {
																					v637 = lda_u16(v575, v577);
																					v640 = bsl_r(v577, ceq_r(v637, splat(v619 as u32)), v579);
																					(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v577, v640, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																					break 'b202;
																				} else {
																					if ((v618 == 2u32)) {
																						v659 = lda_u16(add64(v575, splat64(2u64 as u64)), v577);
																						v662 = bsl_r(v577, ceq_r(v659, splat(v619 as u32)), v579);
																						(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v577, v662, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																						break 'b202;
																					} else {
																						if ((v618 == 3u32)) {
																							v666 = (v619 & 255u32);
																							v667 = v619.wrapping_shr(8u32 as u32);
																							v668 = add64(v575, splat64(4u64 as u64));
																							v669 = lda_u8(v668, v577);
																							v672 = ceq_r(and_r(v669, splat(v666 as u32)), splat(v666 as u32));
																							v673 = v672;
																							v674 = and_r(v577, v673);
																							v675 = lda_u8(v668, v674);
																							v680 = bsl_r(v577, and_r(v672, ceq_r(and_r(v675, splat(v667 as u32)), splat(0u32 as u32))), v579);
																							(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v577, v680, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																							break 'b202;
																						} else {
																							if ((v618 == 18u32)) {
																								'b253: {
																									v684 = (l64(v148)[first(&v577)] as u64);
																									v686 = eq64(v148, splat64(v684 as u64));
																									v687 = bic_r(v577, v686);
																									v688 = any(&v687);
																									if v688 {
																										v692 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561);
																										v693 = bsl_r(v577, v692, v580);
																										v698 = v693;
																										break 'b253;
																									} else {
																										v695 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v684, v561);
																										v696 = bsl_r(v577, v695, v580);
																										v698 = v696;
																										break 'b253;
																									}
																								}
																								v700 = bsl_r(v577, cne_r(v698, splat(4294967295u32 as u32)), v579);
																								(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v577, v700, v698, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																								break 'b202;
																							} else {
																								if ((v618 == 22u32)) {
																									'b264: {
																										v702 = bsl_r(v577, splat(if false { u32::MAX } else { 0 }), v579);
																										v703 = (l64(v148)[first(&v577)] as u64);
																										v705 = eq64(v148, splat64(v703 as u64));
																										v706 = bic_r(v577, v705);
																										v707 = any(&v706);
																										if v707 {
																											v711 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561);
																											v712 = bsl_r(v577, v711, v581);
																											v717 = v712;
																											break 'b264;
																										} else {
																											v714 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v703, v561);
																											v715 = bsl_r(v577, v714, v581);
																											v717 = v715;
																											break 'b264;
																										}
																									}
																									'b289: {
																										if v707 {
																											v719 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561, v717);
																											v720 = bsl_r(v577, v719, v582);
																											v725 = v720;
																											break 'b289;
																										} else {
																											v722 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v703, v561, v717);
																											v723 = bsl_r(v577, v722, v582);
																											v725 = v723;
																											break 'b289;
																										}
																									}
																									(v727, v728, v729, v730, v731, v732) = (v577, v725, v583, v702, v28, v584);
																									'l302: loop {
																										'b323: {
																											v733 = any(&v727);
																											if v733 {
																												v740 = cne_r(v728, splat(4294967295u32 as u32));
																												v741 = and_r(v727, v740);
																												v742 = any(&v741);
																												if v742 {
																													'b338: {
																														v745 = (l64(v148)[first(&v741)] as u64);
																														v747 = eq64(v148, splat64(v745 as u64));
																														v748 = bic_r(v741, v747);
																														v749 = any(&v748);
																														if v749 {
																															v752 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v741, v148, v728);
																															v753 = bsl_r(v741, v752, v729);
																															v758 = v753;
																															break 'b338;
																														} else {
																															v755 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v741, v745, v728);
																															v756 = bsl_r(v741, v755, v729);
																															v758 = v756;
																															break 'b338;
																														}
																													}
																													v761 = cne_r(and_r(v758, splat(1u32 as u32)), splat(0u32 as u32));
																													v762 = and_r(v741, v761);
																													v763 = bsl_r(v762, splat(if true { u32::MAX } else { 0 }), v730);
																													v764 = orr_r(v731, v762);
																													v765 = bic_r(v741, v764);
																													v766 = bic_r(v765, v465);
																													v767 = any(&v766);
																													if v767 {
																														'b349: {
																															v769 = (l64(v148)[first(&v766)] as u64);
																															v771 = eq64(v148, splat64(v769 as u64));
																															v772 = bic_r(v766, v771);
																															v773 = any(&v772);
																															if v773 {
																																v776 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v766, v148, v728, v717);
																																v777 = bsl_r(v766, v776, v732);
																																v782 = v777;
																																break 'b349;
																															} else {
																																v779 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v766, v769, v728, v717);
																																v780 = bsl_r(v766, v779, v732);
																																v782 = v780;
																																break 'b349;
																															}
																														}
																														v783 = bsl_r(v766, v782, v728);
																														(v727, v728, v729, v730, v731, v732) = (v766, v783, v758, v763, v764, v782);
																														continue 'l302;
																													} else {
																														(v735, v736) = (v763, v758);
																														break 'b323;
																													}
																												} else {
																													(v735, v736) = (v730, v729);
																													break 'b323;
																												}
																											} else {
																												(v735, v736) = (v730, v729);
																												break 'b323;
																											}
																										}
																										v737 = bic_r(v577, v465);
																										(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v737, v735, v580, v717, v725, v736, v732, v585, v586, v587, v588, v589);
																										break 'b202;
																									}
																								} else {
																									if ((v618 == 21u32)) {
																										'b278: {
																											v785 = bsl_r(v577, splat(if false { u32::MAX } else { 0 }), v579);
																											v786 = (l64(v148)[first(&v577)] as u64);
																											v788 = eq64(v148, splat64(v786 as u64));
																											v789 = bic_r(v577, v788);
																											v790 = any(&v789);
																											if v790 {
																												v794 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561);
																												v795 = bsl_r(v577, v794, v585);
																												v800 = v795;
																												break 'b278;
																											} else {
																												v797 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v786, v561);
																												v798 = bsl_r(v577, v797, v585);
																												v800 = v798;
																												break 'b278;
																											}
																										}
																										'b303: {
																											if v790 {
																												v802 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561);
																												v803 = bsl_r(v577, v802, v586);
																												v808 = v803;
																												break 'b303;
																											} else {
																												v805 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v786, v561);
																												v806 = bsl_r(v577, v805, v586);
																												v808 = v806;
																												break 'b303;
																											}
																										}
																										(v810, v811, v812, v813, v814, v815) = (v577, v808, v587, v785, v28, v588);
																										'l313: loop {
																											'b334: {
																												v816 = any(&v810);
																												if v816 {
																													v823 = cne_r(v811, splat(4294967295u32 as u32));
																													v824 = and_r(v810, v823);
																													v825 = any(&v824);
																													if v825 {
																														'b344: {
																															v828 = (l64(v148)[first(&v824)] as u64);
																															v830 = eq64(v148, splat64(v828 as u64));
																															v831 = bic_r(v824, v830);
																															v832 = any(&v831);
																															if v832 {
																																v835 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v824, v148, v811);
																																v836 = bsl_r(v824, v835, v812);
																																v841 = v836;
																																break 'b344;
																															} else {
																																v838 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v824, v828, v811);
																																v839 = bsl_r(v824, v838, v812);
																																v841 = v839;
																																break 'b344;
																															}
																														}
																														v844 = cne_r(and_r(v841, splat(1u32 as u32)), splat(0u32 as u32));
																														v845 = and_r(v824, v844);
																														v846 = bsl_r(v845, splat(if true { u32::MAX } else { 0 }), v813);
																														v847 = orr_r(v814, v845);
																														v848 = bic_r(v824, v847);
																														v849 = bic_r(v848, v465);
																														v850 = any(&v849);
																														if v850 {
																															'b352: {
																																v852 = (l64(v148)[first(&v849)] as u64);
																																v854 = eq64(v148, splat64(v852 as u64));
																																v855 = bic_r(v849, v854);
																																v856 = any(&v855);
																																if v856 {
																																	v859 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v849, v148, v811, v800);
																																	v860 = bsl_r(v849, v859, v815);
																																	v865 = v860;
																																	break 'b352;
																																} else {
																																	v862 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v849, v852, v811, v800);
																																	v863 = bsl_r(v849, v862, v815);
																																	v865 = v863;
																																	break 'b352;
																																}
																															}
																															v866 = bsl_r(v849, v865, v811);
																															(v810, v811, v812, v813, v814, v815) = (v849, v866, v841, v846, v847, v865);
																															continue 'l313;
																														} else {
																															(v818, v819) = (v846, v841);
																															break 'b334;
																														}
																													} else {
																														(v818, v819) = (v813, v812);
																														break 'b334;
																													}
																												} else {
																													(v818, v819) = (v813, v812);
																													break 'b334;
																												}
																											}
																											v820 = bic_r(v577, v465);
																											(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v820, v818, v580, v581, v582, v583, v584, v800, v808, v819, v815, v589);
																											break 'b202;
																										}
																									} else {
																										if ((v618 == 19u32)) {
																											'b292: {
																												v868 = (l64(v148)[first(&v577)] as u64);
																												v870 = eq64(v148, splat64(v868 as u64));
																												v871 = bic_r(v577, v870);
																												v872 = any(&v871);
																												if v872 {
																													v876 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v148, v561);
																													v877 = bsl_r(v577, v876, v589);
																													v882 = v877;
																													break 'b292;
																												} else {
																													v879 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v577, v868, v561);
																													v880 = bsl_r(v577, v879, v589);
																													v882 = v880;
																													break 'b292;
																												}
																											}
																											v884 = bsl_r(v577, cgt_r(v882, splat(1u32 as u32)), v579);
																											(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v577, v884, v580, v581, v582, v583, v584, v585, v586, v587, v588, v882);
																											break 'b202;
																										} else {
																											v874 = bsl_r(v577, splat(if false { u32::MAX } else { 0 }), v579);
																											(v886, v887, v888, v889) = (v577, splat(0u32 as u32), v874, v28);
																											'l281: loop {
																												'b306: {
																													v890 = any(&v886);
																													if v890 {
																														v896 = lda_u8(add64(v575, splat64(5u64 as u64)), v886);
																														v899 = clt_r(v887, v896);
																														v900 = and_r(v886, v899);
																														v901 = any(&v900);
																														if v901 {
																															v904 = add64(v575, splat64(8u64 as u64));
																															v907 = add64(v904, mul64(cat_w(v887, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																															v908 = lda_u16(v907, v900);
																															v911 = ceq_r(v908, splat(v619 as u32));
																															v912 = and_r(v900, v911);
																															v913 = bsl_r(v912, splat(if true { u32::MAX } else { 0 }), v888);
																															v914 = orr_r(v889, v912);
																															v915 = bic_r(v900, v914);
																															v916 = bic_r(v915, v465);
																															v917 = lda_u16(v907, v916);
																															v920 = cgt_r(v917, splat(v619 as u32));
																															v921 = and_r(v916, v920);
																															v922 = orr_r(v914, v921);
																															v923 = bic_r(v900, v922);
																															v924 = bic_r(v923, v465);
																															v925 = any(&v924);
																															if v925 {
																																v929 = bsl_r(v924, add_r(v887, splat(1u32 as u32)), v887);
																																(v886, v887, v888, v889) = (v924, v929, v913, v922);
																																continue 'l281;
																															} else {
																																v892 = v913;
																																break 'b306;
																															}
																														} else {
																															v892 = v888;
																															break 'b306;
																														}
																													} else {
																														v892 = v888;
																														break 'b306;
																													}
																												}
																												v893 = bic_r(v577, v465);
																												(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v893, v892, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																												break 'b202;
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																			v656 = any(&v644);
																			if v656 {
																				v932 = fla(cx.fp as u64 + 35328, 32);
																				v935 = add64(v932, mul64(cat_w(v578, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																				v937 = R(core::array::from_fn(|r| vshlq_u32(and_r(v645, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v525.0[r], vdupq_n_u32(31))))));
																				v938 = lda_u32(v935, v644);
																				sta_u32(v935, v644, orr_r(v938, v937));
																				(v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655);
																				break 'b193;
																			} else {
																				(v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655);
																				break 'b193;
																			}
																		} else {
																			(v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589);
																			break 'b193;
																		}
																	}
																	v634 = bic_r(v577, v465);
																	v635 = any(&v634);
																	if v635 {
																		v944 = bsl_r(v634, add_r(v578, splat(1u32 as u32)), v578);
																		if v635 {
																			v947 = (words8(v944)[first(&v634)] as u32);
																			if ((v947 < 8u32)) {
																				(v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589) = (v634, v944, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
																				continue 'l151;
																			} else {
																				(v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605) = (v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
																				break 'b152;
																			}
																		} else {
																			(v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605) = (v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
																			break 'b152;
																		}
																	} else {
																		(v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605) = (v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
																		break 'b152;
																	}
																}
															}
														} else {
															(v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605) = (v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537);
															break 'b152;
														}
													}
													v606 = bic_r(v557, v465);
													v607 = any(&v606);
													if v607 {
														v954 = bsl_r(v606, add_r(v525, splat(1u32 as u32)), v525);
														(v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537) = (v606, v954, v575, v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605);
														continue 'l84;
													} else {
														(v540, v541, v542, v543, v544, v545, v546, v547, v548, v549, v550, v551) = (v575, v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605);
														break 'b107;
													}
												} else {
													(v540, v541, v542, v543, v544, v545, v546, v547, v548, v549, v550, v551) = (v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537);
													break 'b107;
												}
											} else {
												(v540, v541, v542, v543, v544, v545, v546, v547, v548, v549, v550, v551) = (v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537);
												break 'b107;
											}
										}
										'b131: {
											v552 = bic_r(v510, v465);
											v553 = any(&v552);
											if v553 {
												if v553 {
													v977 = (words8(v479)[first(&v552)] as u32);
													v982 = (words8(and_r(bsl_r(v552, splat(if ((v977.wrapping_add(0u32) < v61)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v552)] as i32);
													if ((v982 != 0)) {
														(v959, v960) = (v552, splat(0u32 as u32));
														'l153: loop {
															v964 = add_r(add_r(mul_r(add_r(v479, v960), splat(v63 as u32)), v228), v458);
															v967 = add64(splat64(v12 as u64), mul64(cat_w(v964, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v968 = fla(cx.fp as u64 + 35328, 32);
															v972 = lda_u32(add64(v968, mul64(cat_w(v960, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v959);
															{ let i = words8(v964); stj_u32(v959, v972, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v974 = bic_r(v959, v465);
															v975 = any(&v974);
															if v975 {
																v989 = bsl_r(v974, add_r(v960, splat(1u32 as u32)), v960);
																if v975 {
																	'b207: {
																		v992 = (words8(v989)[first(&v974)] as u32);
																		v993 = (v992 < 8u32);
																		if v993 {
																			v996 = (words8(v479)[first(&v974)] as u32);
																			v999 = bsl_r(v974, splat(if ((v996.wrapping_add(v992) < v61)) { u32::MAX } else { 0 }), splat(if v993 { u32::MAX } else { 0 }));
																			v1002 = v999;
																			break 'b207;
																		} else {
																			v1002 = splat(if v993 { u32::MAX } else { 0 });
																			break 'b207;
																		}
																	}
																	v1004 = (words8(and_r(v1002, splat(1)))[first(&v974)] as i32);
																	if ((v1004 != 0)) {
																		(v959, v960) = (v974, v989);
																		continue 'l153;
																	} else {
																		break 'b131;
																	}
																} else {
																	break 'b131;
																}
															} else {
																break 'b131;
															}
														}
													} else {
														break 'b131;
													}
												} else {
													break 'b131;
												}
											} else {
												break 'b131;
											}
										}
										v498 = any(&v510);
										if v498 {
											v1010 = bsl_r(v510, add_r(v479, splat(8u32 as u32)), v479);
											if v498 {
												v1013 = (words8(v1010)[first(&v510)] as u32);
												if ((v1013 < v61)) {
													(v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v510, v540, v1010, v541, v542, v543, v544, v545, v546, v547, v548, v549, v550, v551);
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
				v1581 = ld_u64(((cx.fp as u64 + 11776)) as *const u8, iota(0), 80);
				v1582 = (((cx.fp as u64 + 11776).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				v1583 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v1584 = (((cx.fp as u64 + 11776).wrapping_add(64u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				v1586 = (((v1584.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v1588 = v1582.wrapping_sub(((v1586 as u64)));
				v1589 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, v142, 136);
				{ let i = words8(iota(0)); stjf_u64(add64(splat64(v1588 as u64), cat_w(v1589, R([vdupq_n_u32(0); 8]))), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v1593 = fla(cx.fp as u64 + 44552, 152);
				v1595 = ld_u64(((cx.fp as u64 + 11776).wrapping_add(72u64)) as *const u8, iota(0), 80);
				v1596 = (((cx.fp as u64 + 11776).wrapping_add(72u64).wrapping_add(first(&v9) as u64 * 80)) as *const u64).read_unaligned();
				{ let i = words8(iota(0)); stjf_u64(splat64(v1596 as u64), |j| (((cx.fp as u64 + 44552)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				cpy(at((cx.fp as u64 + 44544).wrapping_add(16u64), iota(0), 152), at(0u64.wrapping_add((v10 as u64)), v142, 136), &v9, 136);
				v1600 = fla(cx.fp as u64 + 49664, 152);
				cpy(at((cx.fp as u64 + 49664), iota(0), 152), at((cx.fp as u64 + 44544), iota(0), 152), &v9, 152);
				v1602 = fla(cx.fp as u64 + 29184, 152);
				cpy(at((cx.fp as u64 + 29184), iota(0), 152), at((cx.fp as u64 + 49664), iota(0), 152), &v9, 152);
				cpy(at((cx.fp as u64 + 24320), iota(0), 152), at((cx.fp as u64 + 29184), iota(0), 152), &v9, 152);
				v1606 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(8u64)) as *const u8, v142, 136);
				v1607 = R(core::array::from_fn(|r| vshlq_u32(v1606.0[r], vdupq_n_s32(-5))));
				v1609 = add_r(v1607, mul_r(splat(2u32 as u32), v142));
				v1611 = clt_r(v94, v1609);
				v1612 = bic_r(v9, v1611);
				v1613 = any(&v1612);
				if v1613 {
					v1019 = sub_r(v94, v1609);
					v1021 = ld_u32((0u64.wrapping_add((v10 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v1612, v142), 136);
					v1022 = mul_r(v1019, splat(32u32 as u32));
					v1024 = cge_r(v1022, v1021);
					v1025 = and_r(v1612, v1024);
					v1026 = orr_r(v1611, v1025);
					v1027 = bic_r(v1612, v1026);
					v1028 = any(&v1027);
					if v1028 {
						v1031 = sub_r(v1021, v1022);
						v1033 = clt_r(splat(32u32 as u32), v1031);
						v1034 = bic_r(v1027, v1033);
						v1035 = bsl_r(v1034, v1031, splat(32u32 as u32));
						if v1028 {
							if ((0u32 < v61)) {
								(v1038, v1039, v1040, v1041, v1042, v1043, v1044, v1045, v1046, v1047, v1048, v1049, v1050, v1051) = (v1027, splat64(v32 as u64), splat(0u32 as u32), splat(if v57 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32), splat(v34 as u32));
								'l40: loop {
									'b51: {
										v1052 = any(&v1038);
										if v1052 {
											(v1061, v1062) = (v1038, splat(0u32 as u32));
											'l50: loop {
												v1063 = fla(cx.fp as u64 + 35328, 32);
												sta_u32(add64(v1063, mul64(cat_w(v1062, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v1061, splat(0u32 as u32));
												v1068 = bic_r(v1061, v1026);
												v1069 = any(&v1068);
												if v1069 {
													v1076 = bsl_r(v1068, add_r(v1062, splat(1u32 as u32)), v1062);
													if v1069 {
														v1079 = (words8(v1076)[first(&v1068)] as u32);
														if ((v1079 < 8u32)) {
															(v1061, v1062) = (v1068, v1076);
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
									v1071 = bic_r(v1038, v1026);
									(v1085, v1086, v1087, v1088, v1089, v1090, v1091, v1092, v1093, v1094, v1095, v1096, v1097, v1098) = (v1071, splat(0u32 as u32), v1039, v1041, v1042, v1043, v1044, v1045, v1046, v1047, v1048, v1049, v1050, v1051);
									'l58: loop {
										'b73: {
											v1099 = any(&v1085);
											if v1099 {
												v1117 = clt_r(v1086, v1035);
												v1118 = and_r(v1085, v1117);
												v1119 = any(&v1118);
												if v1119 {
													'b87: {
														v1122 = add_r(v1022, v1086);
														v1123 = (l64(v148)[first(&v1118)] as u64);
														v1125 = eq64(v148, splat64(v1123 as u64));
														v1126 = bic_r(v1118, v1125);
														v1127 = any(&v1126);
														if v1127 {
															v1130 = b1_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1118, v148, v1122);
															v1131 = bsl_w(v1118, v1130, v1087);
															v1136 = v1131;
															break 'b87;
														} else {
															v1133 = b13_tape_code(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1118, v1123, v1122);
															v1134 = bsl_w(v1118, v1133, v1087);
															v1136 = v1134;
															break 'b87;
														}
													}
													'b110: {
														if v1119 {
															(v1138, v1139, v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150) = (v1118, splat(0u32 as u32), v1088, v1089, v1090, v1091, v1092, v1093, v1094, v1095, v1096, v1097, v1098);
															'l109: loop {
																v1151 = (words8(v1040)[first(&v1138)] as u32);
																v1152 = (words8(v1139)[first(&v1138)] as u32);
																v1153 = v1151.wrapping_add(v1152);
																if ((v1153 >= v61)) {
																	(v1156, v1157, v1158, v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166) = (v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150);
																	break 'b110;
																} else {
																	'b148: {
																		v1173 = any(&v1138);
																		if v1173 {
																			'b157: {
																				v1178 = (((v11.wrapping_add((((v1153 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				v1179 = (v1178 & 255u32);
																				v1180 = v1178.wrapping_shr(8u32 as u32);
																				if ((v1179 == 1u32)) {
																					v1198 = lda_u16(v1136, v1138);
																					v1201 = bsl_r(v1138, ceq_r(v1198, splat(v1180 as u32)), v1140);
																					(v1205, v1206, v1207, v1208, v1209, v1210, v1211, v1212, v1213, v1214, v1215, v1216) = (v1138, v1201, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150);
																					break 'b157;
																				} else {
																					if ((v1179 == 2u32)) {
																						v1220 = lda_u16(add64(v1136, splat64(2u64 as u64)), v1138);
																						v1223 = bsl_r(v1138, ceq_r(v1220, splat(v1180 as u32)), v1140);
																						(v1205, v1206, v1207, v1208, v1209, v1210, v1211, v1212, v1213, v1214, v1215, v1216) = (v1138, v1223, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150);
																						break 'b157;
																					} else {
																						if ((v1179 == 3u32)) {
																							v1227 = (v1180 & 255u32);
																							v1228 = v1180.wrapping_shr(8u32 as u32);
																							v1229 = add64(v1136, splat64(4u64 as u64));
																							v1230 = lda_u8(v1229, v1138);
																							v1233 = ceq_r(and_r(v1230, splat(v1227 as u32)), splat(v1227 as u32));
																							v1234 = v1233;
																							v1235 = and_r(v1138, v1234);
																							v1236 = lda_u8(v1229, v1235);
																							v1241 = bsl_r(v1138, and_r(v1233, ceq_r(and_r(v1236, splat(v1228 as u32)), splat(0u32 as u32))), v1140);
																							(v1205, v1206, v1207, v1208, v1209, v1210, v1211, v1212, v1213, v1214, v1215, v1216) = (v1138, v1241, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150);
																							break 'b157;
																						} else {
																							if ((v1179 == 18u32)) {
																								'b209: {
																									v1245 = (l64(v148)[first(&v1138)] as u64);
																									v1247 = eq64(v148, splat64(v1245 as u64));
																									v1248 = bic_r(v1138, v1247);
																									v1249 = any(&v1248);
																									if v1249 {
																										v1253 = b2_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v148, v1122);
																										v1254 = bsl_r(v1138, v1253, v1141);
																										v1259 = v1254;
																										break 'b209;
																									} else {
																										v1256 = b14_tape_next(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v1245, v1122);
																										v1257 = bsl_r(v1138, v1256, v1141);
																										v1259 = v1257;
																										break 'b209;
																									}
																								}
																								v1261 = bsl_r(v1138, cne_r(v1259, splat(4294967295u32 as u32)), v1140);
																								(v1205, v1206, v1207, v1208, v1209, v1210, v1211, v1212, v1213, v1214, v1215, v1216) = (v1138, v1261, v1259, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150);
																								break 'b157;
																							} else {
																								if ((v1179 == 22u32)) {
																									'b224: {
																										v1263 = bsl_r(v1138, splat(if false { u32::MAX } else { 0 }), v1140);
																										v1264 = (l64(v148)[first(&v1138)] as u64);
																										v1266 = eq64(v148, splat64(v1264 as u64));
																										v1267 = bic_r(v1138, v1266);
																										v1268 = any(&v1267);
																										if v1268 {
																											v1272 = b3_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v148, v1122);
																											v1273 = bsl_r(v1138, v1272, v1142);
																											v1278 = v1273;
																											break 'b224;
																										} else {
																											v1275 = b15_tape_siblings_end(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v1264, v1122);
																											v1276 = bsl_r(v1138, v1275, v1142);
																											v1278 = v1276;
																											break 'b224;
																										}
																									}
																									'b247: {
																										if v1268 {
																											v1280 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v148, v1122, v1278);
																											v1281 = bsl_r(v1138, v1280, v1143);
																											v1286 = v1281;
																											break 'b247;
																										} else {
																											v1283 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v1264, v1122, v1278);
																											v1284 = bsl_r(v1138, v1283, v1143);
																											v1286 = v1284;
																											break 'b247;
																										}
																									}
																									(v1288, v1289, v1290, v1291, v1292, v1293) = (v1138, v1286, v1144, v1263, v28, v1145);
																									'l259: loop {
																										'b286: {
																											v1294 = any(&v1288);
																											if v1294 {
																												v1301 = cne_r(v1289, splat(4294967295u32 as u32));
																												v1302 = and_r(v1288, v1301);
																												v1303 = any(&v1302);
																												if v1303 {
																													'b308: {
																														v1306 = (l64(v148)[first(&v1302)] as u64);
																														v1308 = eq64(v148, splat64(v1306 as u64));
																														v1309 = bic_r(v1302, v1308);
																														v1310 = any(&v1309);
																														if v1310 {
																															v1313 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1302, v148, v1289);
																															v1314 = bsl_r(v1302, v1313, v1290);
																															v1319 = v1314;
																															break 'b308;
																														} else {
																															v1316 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1302, v1306, v1289);
																															v1317 = bsl_r(v1302, v1316, v1290);
																															v1319 = v1317;
																															break 'b308;
																														}
																													}
																													v1322 = cne_r(and_r(v1319, splat(1u32 as u32)), splat(0u32 as u32));
																													v1323 = and_r(v1302, v1322);
																													v1324 = bsl_r(v1323, splat(if true { u32::MAX } else { 0 }), v1291);
																													v1325 = orr_r(v1292, v1323);
																													v1326 = bic_r(v1302, v1325);
																													v1327 = bic_r(v1326, v1026);
																													v1328 = any(&v1327);
																													if v1328 {
																														'b335: {
																															v1330 = (l64(v148)[first(&v1327)] as u64);
																															v1332 = eq64(v148, splat64(v1330 as u64));
																															v1333 = bic_r(v1327, v1332);
																															v1334 = any(&v1333);
																															if v1334 {
																																v1337 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1327, v148, v1289, v1278);
																																v1338 = bsl_r(v1327, v1337, v1293);
																																v1343 = v1338;
																																break 'b335;
																															} else {
																																v1340 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1327, v1330, v1289, v1278);
																																v1341 = bsl_r(v1327, v1340, v1293);
																																v1343 = v1341;
																																break 'b335;
																															}
																														}
																														v1344 = bsl_r(v1327, v1343, v1289);
																														(v1288, v1289, v1290, v1291, v1292, v1293) = (v1327, v1344, v1319, v1324, v1325, v1343);
																														continue 'l259;
																													} else {
																														(v1296, v1297) = (v1324, v1319);
																														break 'b286;
																													}
																												} else {
																													(v1296, v1297) = (v1291, v1290);
																													break 'b286;
																												}
																											} else {
																												(v1296, v1297) = (v1291, v1290);
																												break 'b286;
																											}
																										}
																										v1298 = bic_r(v1138, v1026);
																										(v1205, v1206, v1207, v1208, v1209, v1210, v1211, v1212, v1213, v1214, v1215, v1216) = (v1298, v1296, v1141, v1278, v1286, v1297, v1293, v1146, v1147, v1148, v1149, v1150);
																										break 'b157;
																									}
																								} else {
																									if ((v1179 == 21u32)) {
																										'b237: {
																											v1346 = bsl_r(v1138, splat(if false { u32::MAX } else { 0 }), v1140);
																											v1347 = (l64(v148)[first(&v1138)] as u64);
																											v1349 = eq64(v148, splat64(v1347 as u64));
																											v1350 = bic_r(v1138, v1349);
																											v1351 = any(&v1350);
																											if v1351 {
																												v1355 = b6_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v148, v1122);
																												v1356 = bsl_r(v1138, v1355, v1146);
																												v1361 = v1356;
																												break 'b237;
																											} else {
																												v1358 = b18_tape_end_of(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v1347, v1122);
																												v1359 = bsl_r(v1138, v1358, v1146);
																												v1361 = v1359;
																												break 'b237;
																											}
																										}
																										'b260: {
																											if v1351 {
																												v1363 = b7_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v148, v1122);
																												v1364 = bsl_r(v1138, v1363, v1147);
																												v1369 = v1364;
																												break 'b260;
																											} else {
																												v1366 = b19_tape_first_child(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v1347, v1122);
																												v1367 = bsl_r(v1138, v1366, v1147);
																												v1369 = v1367;
																												break 'b260;
																											}
																										}
																										(v1371, v1372, v1373, v1374, v1375, v1376) = (v1138, v1369, v1148, v1346, v28, v1149);
																										'l273: loop {
																											'b301: {
																												v1377 = any(&v1371);
																												if v1377 {
																													v1384 = cne_r(v1372, splat(4294967295u32 as u32));
																													v1385 = and_r(v1371, v1384);
																													v1386 = any(&v1385);
																													if v1386 {
																														'b320: {
																															v1389 = (l64(v148)[first(&v1385)] as u64);
																															v1391 = eq64(v148, splat64(v1389 as u64));
																															v1392 = bic_r(v1385, v1391);
																															v1393 = any(&v1392);
																															if v1393 {
																																v1396 = b5_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1385, v148, v1372);
																																v1397 = bsl_r(v1385, v1396, v1373);
																																v1402 = v1397;
																																break 'b320;
																															} else {
																																v1399 = b17_tape_flags(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1385, v1389, v1372);
																																v1400 = bsl_r(v1385, v1399, v1373);
																																v1402 = v1400;
																																break 'b320;
																															}
																														}
																														v1405 = cne_r(and_r(v1402, splat(1u32 as u32)), splat(0u32 as u32));
																														v1406 = and_r(v1385, v1405);
																														v1407 = bsl_r(v1406, splat(if true { u32::MAX } else { 0 }), v1374);
																														v1408 = orr_r(v1375, v1406);
																														v1409 = bic_r(v1385, v1408);
																														v1410 = bic_r(v1409, v1026);
																														v1411 = any(&v1410);
																														if v1411 {
																															'b341: {
																																v1413 = (l64(v148)[first(&v1410)] as u64);
																																v1415 = eq64(v148, splat64(v1413 as u64));
																																v1416 = bic_r(v1410, v1415);
																																v1417 = any(&v1416);
																																if v1417 {
																																	v1420 = b4_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1410, v148, v1372, v1361);
																																	v1421 = bsl_r(v1410, v1420, v1376);
																																	v1426 = v1421;
																																	break 'b341;
																																} else {
																																	v1423 = b16_tape_next_in(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1410, v1413, v1372, v1361);
																																	v1424 = bsl_r(v1410, v1423, v1376);
																																	v1426 = v1424;
																																	break 'b341;
																																}
																															}
																															v1427 = bsl_r(v1410, v1426, v1372);
																															(v1371, v1372, v1373, v1374, v1375, v1376) = (v1410, v1427, v1402, v1407, v1408, v1426);
																															continue 'l273;
																														} else {
																															(v1379, v1380) = (v1407, v1402);
																															break 'b301;
																														}
																													} else {
																														(v1379, v1380) = (v1374, v1373);
																														break 'b301;
																													}
																												} else {
																													(v1379, v1380) = (v1374, v1373);
																													break 'b301;
																												}
																											}
																											v1381 = bic_r(v1138, v1026);
																											(v1205, v1206, v1207, v1208, v1209, v1210, v1211, v1212, v1213, v1214, v1215, v1216) = (v1381, v1379, v1141, v1142, v1143, v1144, v1145, v1361, v1369, v1380, v1376, v1150);
																											break 'b157;
																										}
																									} else {
																										if ((v1179 == 19u32)) {
																											'b250: {
																												v1429 = (l64(v148)[first(&v1138)] as u64);
																												v1431 = eq64(v148, splat64(v1429 as u64));
																												v1432 = bic_r(v1138, v1431);
																												v1433 = any(&v1432);
																												if v1433 {
																													v1437 = b8_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v148, v1122);
																													v1438 = bsl_r(v1138, v1437, v1150);
																													v1443 = v1438;
																													break 'b250;
																												} else {
																													v1440 = b20_tape_size(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v1138, v1429, v1122);
																													v1441 = bsl_r(v1138, v1440, v1150);
																													v1443 = v1441;
																													break 'b250;
																												}
																											}
																											v1445 = bsl_r(v1138, cgt_r(v1443, splat(1u32 as u32)), v1140);
																											(v1205, v1206, v1207, v1208, v1209, v1210, v1211, v1212, v1213, v1214, v1215, v1216) = (v1138, v1445, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1443);
																											break 'b157;
																										} else {
																											v1435 = bsl_r(v1138, splat(if false { u32::MAX } else { 0 }), v1140);
																											(v1447, v1448, v1449, v1450) = (v1138, splat(0u32 as u32), v1435, v28);
																											'l240: loop {
																												'b263: {
																													v1451 = any(&v1447);
																													if v1451 {
																														v1457 = lda_u8(add64(v1136, splat64(5u64 as u64)), v1447);
																														v1460 = clt_r(v1448, v1457);
																														v1461 = and_r(v1447, v1460);
																														v1462 = any(&v1461);
																														if v1462 {
																															v1465 = add64(v1136, splat64(8u64 as u64));
																															v1468 = add64(v1465, mul64(cat_w(v1448, R([vdupq_n_u32(0); 8])), splat64(2u64 as u64)));
																															v1469 = lda_u16(v1468, v1461);
																															v1472 = ceq_r(v1469, splat(v1180 as u32));
																															v1473 = and_r(v1461, v1472);
																															v1474 = bsl_r(v1473, splat(if true { u32::MAX } else { 0 }), v1449);
																															v1475 = orr_r(v1450, v1473);
																															v1476 = bic_r(v1461, v1475);
																															v1477 = bic_r(v1476, v1026);
																															v1478 = lda_u16(v1468, v1477);
																															v1481 = cgt_r(v1478, splat(v1180 as u32));
																															v1482 = and_r(v1477, v1481);
																															v1483 = orr_r(v1475, v1482);
																															v1484 = bic_r(v1461, v1483);
																															v1485 = bic_r(v1484, v1026);
																															v1486 = any(&v1485);
																															if v1486 {
																																v1490 = bsl_r(v1485, add_r(v1448, splat(1u32 as u32)), v1448);
																																(v1447, v1448, v1449, v1450) = (v1485, v1490, v1474, v1483);
																																continue 'l240;
																															} else {
																																v1453 = v1474;
																																break 'b263;
																															}
																														} else {
																															v1453 = v1449;
																															break 'b263;
																														}
																													} else {
																														v1453 = v1449;
																														break 'b263;
																													}
																												}
																												v1454 = bic_r(v1138, v1026);
																												(v1205, v1206, v1207, v1208, v1209, v1210, v1211, v1212, v1213, v1214, v1215, v1216) = (v1454, v1453, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150);
																												break 'b157;
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																			v1217 = any(&v1205);
																			if v1217 {
																				v1493 = fla(cx.fp as u64 + 35328, 32);
																				v1496 = add64(v1493, mul64(cat_w(v1139, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
																				v1498 = R(core::array::from_fn(|r| vshlq_u32(and_r(v1206, splat(1)).0[r], vreinterpretq_s32_u32(vandq_u32(v1086.0[r], vdupq_n_u32(31))))));
																				v1499 = lda_u32(v1496, v1205);
																				sta_u32(v1496, v1205, orr_r(v1499, v1498));
																				(v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191, v1192, v1193, v1194) = (v1206, v1207, v1208, v1209, v1210, v1211, v1212, v1213, v1214, v1215, v1216);
																				break 'b148;
																			} else {
																				(v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191, v1192, v1193, v1194) = (v1206, v1207, v1208, v1209, v1210, v1211, v1212, v1213, v1214, v1215, v1216);
																				break 'b148;
																			}
																		} else {
																			(v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191, v1192, v1193, v1194) = (v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150);
																			break 'b148;
																		}
																	}
																	v1195 = bic_r(v1138, v1026);
																	v1196 = any(&v1195);
																	if v1196 {
																		v1505 = bsl_r(v1195, add_r(v1139, splat(1u32 as u32)), v1139);
																		if v1196 {
																			v1508 = (words8(v1505)[first(&v1195)] as u32);
																			if ((v1508 < 8u32)) {
																				(v1138, v1139, v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150) = (v1195, v1505, v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191, v1192, v1193, v1194);
																				continue 'l109;
																			} else {
																				(v1156, v1157, v1158, v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166) = (v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191, v1192, v1193, v1194);
																				break 'b110;
																			}
																		} else {
																			(v1156, v1157, v1158, v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166) = (v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191, v1192, v1193, v1194);
																			break 'b110;
																		}
																	} else {
																		(v1156, v1157, v1158, v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166) = (v1184, v1185, v1186, v1187, v1188, v1189, v1190, v1191, v1192, v1193, v1194);
																		break 'b110;
																	}
																}
															}
														} else {
															(v1156, v1157, v1158, v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166) = (v1088, v1089, v1090, v1091, v1092, v1093, v1094, v1095, v1096, v1097, v1098);
															break 'b110;
														}
													}
													v1167 = bic_r(v1118, v1026);
													v1168 = any(&v1167);
													if v1168 {
														v1515 = bsl_r(v1167, add_r(v1086, splat(1u32 as u32)), v1086);
														(v1085, v1086, v1087, v1088, v1089, v1090, v1091, v1092, v1093, v1094, v1095, v1096, v1097, v1098) = (v1167, v1515, v1136, v1156, v1157, v1158, v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166);
														continue 'l58;
													} else {
														(v1101, v1102, v1103, v1104, v1105, v1106, v1107, v1108, v1109, v1110, v1111, v1112) = (v1136, v1156, v1157, v1158, v1159, v1160, v1161, v1162, v1163, v1164, v1165, v1166);
														break 'b73;
													}
												} else {
													(v1101, v1102, v1103, v1104, v1105, v1106, v1107, v1108, v1109, v1110, v1111, v1112) = (v1087, v1088, v1089, v1090, v1091, v1092, v1093, v1094, v1095, v1096, v1097, v1098);
													break 'b73;
												}
											} else {
												(v1101, v1102, v1103, v1104, v1105, v1106, v1107, v1108, v1109, v1110, v1111, v1112) = (v1087, v1088, v1089, v1090, v1091, v1092, v1093, v1094, v1095, v1096, v1097, v1098);
												break 'b73;
											}
										}
										'b90: {
											v1113 = bic_r(v1071, v1026);
											v1114 = any(&v1113);
											if v1114 {
												if v1114 {
													v1538 = (words8(v1040)[first(&v1113)] as u32);
													v1543 = (words8(and_r(bsl_r(v1113, splat(if ((v1538.wrapping_add(0u32) < v61)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v1113)] as i32);
													if ((v1543 != 0)) {
														(v1520, v1521) = (v1113, splat(0u32 as u32));
														'l111: loop {
															v1525 = add_r(add_r(mul_r(add_r(v1040, v1521), splat(v63 as u32)), v1609), v1019);
															v1528 = add64(splat64(v12 as u64), mul64(cat_w(v1525, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
															v1529 = fla(cx.fp as u64 + 35328, 32);
															v1533 = lda_u32(add64(v1529, mul64(cat_w(v1521, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64))), v1520);
															{ let i = words8(v1525); stj_u32(v1520, v1533, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v1535 = bic_r(v1520, v1026);
															v1536 = any(&v1535);
															if v1536 {
																v1550 = bsl_r(v1535, add_r(v1521, splat(1u32 as u32)), v1521);
																if v1536 {
																	'b162: {
																		v1553 = (words8(v1550)[first(&v1535)] as u32);
																		v1554 = (v1553 < 8u32);
																		if v1554 {
																			v1557 = (words8(v1040)[first(&v1535)] as u32);
																			v1560 = bsl_r(v1535, splat(if ((v1557.wrapping_add(v1553) < v61)) { u32::MAX } else { 0 }), splat(if v1554 { u32::MAX } else { 0 }));
																			v1563 = v1560;
																			break 'b162;
																		} else {
																			v1563 = splat(if v1554 { u32::MAX } else { 0 });
																			break 'b162;
																		}
																	}
																	v1565 = (words8(and_r(v1563, splat(1)))[first(&v1535)] as i32);
																	if ((v1565 != 0)) {
																		(v1520, v1521) = (v1535, v1550);
																		continue 'l111;
																	} else {
																		break 'b90;
																	}
																} else {
																	break 'b90;
																}
															} else {
																break 'b90;
															}
														}
													} else {
														break 'b90;
													}
												} else {
													break 'b90;
												}
											} else {
												break 'b90;
											}
										}
										v1059 = any(&v1071);
										if v1059 {
											v1571 = bsl_r(v1071, add_r(v1040, splat(8u32 as u32)), v1040);
											if v1059 {
												v1574 = (words8(v1571)[first(&v1071)] as u32);
												if ((v1574 < v61)) {
													(v1038, v1039, v1040, v1041, v1042, v1043, v1044, v1045, v1046, v1047, v1048, v1049, v1050, v1051) = (v1071, v1101, v1571, v1102, v1103, v1104, v1105, v1106, v1107, v1108, v1109, v1110, v1111, v1112);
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

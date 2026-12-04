//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_scan_items_inner`, called.
pub(super) unsafe fn ib3a61a1d51d6a623(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_count_items_n`, called.
pub(super) unsafe fn ib3c49887246f0c23(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `sw_of`, called.
pub(super) unsafe fn ib3cf90b7ab0e3e3d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v9: R<2>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v56: u32;
	let mut v57: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v72: u32;
	let mut v73: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v94: u32;
	let mut v96: R<4>;
	let mut v98: u32;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: u32;
	let mut v115: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v214: R<4>;
	v9 = k;
	v29 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v32 = fla(cx.fp as u64 + 7424, 104);
	{ let i = words2(iota(0)); stj_u64(v9, splat64(a0 as u64), |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 10752, 216);
	v35 = fla(cx.fp as u64 + 17664, 216);
	i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v9, a1);
	v37 = fla(cx.fp as u64 + 45568, 216);
	cpy(at((cx.fp as u64 + 17664), iota(0), 216), at((cx.fp as u64 + 45568), iota(0), 216), &v9, 216);
	cpy(at((cx.fp as u64 + 10752), iota(0), 216), at((cx.fp as u64 + 17664), iota(0), 216), &v9, 216);
	v40 = ld_u32(((cx.fp as u64 + 10752)) as *const u8, iota(0), 216);
	v41 = fla(cx.fp as u64 + 10760, 216);
	v42 = ld_u32(((cx.fp as u64 + 10760)) as *const u8, iota(0), 216);
	v44 = mul_r(add_r(v40, v42), splat(a2 as u32));
	v45 = (!63u32);
	v47 = ((383u32 & v45)).wrapping_add(4194304u32);
	v50 = v29.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v51 = fla(cx.fp as u64 + 7432, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v47 as u32), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v56 = (v47.wrapping_add(8u32.wrapping_mul(v29)).wrapping_add(63u32) & v45);
	v57 = fla(cx.fp as u64 + 7436, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64 + 7436)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v63 = (v56.wrapping_add(8u32.wrapping_mul(v50.wrapping_add(1u32))).wrapping_add(63u32) & v45);
	v64 = fla(cx.fp as u64 + 7440, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v63 as u32), |j| (((cx.fp as u64 + 7440)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = (v63.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v29.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v45);
	v73 = fla(cx.fp as u64 + 7444, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v72 as u32), |j| (((cx.fp as u64 + 7444)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v78 = and_r(add_r(add_r(splat(v72 as u32), mul_r(splat(8u32 as u32), v44)), splat(63u32 as u32)), splat(v45 as u32));
	v79 = fla(cx.fp as u64 + 7448, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v78, |j| (((cx.fp as u64 + 7448)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = mul_r(splat(4u32 as u32), v44);
	v84 = and_r(add_r(add_r(v78, v81), splat(63u32 as u32)), splat(v45 as u32));
	v85 = fla(cx.fp as u64 + 7452, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v84, |j| (((cx.fp as u64 + 7452)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v89 = and_r(add_r(add_r(v84, v81), splat(63u32 as u32)), splat(v45 as u32));
	v90 = fla(cx.fp as u64 + 7488, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(a2 as u32), |j| (((cx.fp as u64 + 7488)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v92 = fla(cx.fp as u64 + 7492, 104);
	v94 = (((v31.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v9, splat(v94 as u32), |j| (((cx.fp as u64 + 7492)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v96 = fla(cx.fp as u64 + 7496, 104);
	v98 = (((v31.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v9, splat(v98 as u32), |j| (((cx.fp as u64 + 7496)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v100 = fla(cx.fp as u64 + 7500, 104);
	v101 = fla(cx.fp as u64 + 10764, 216);
	v102 = ld_u32(((cx.fp as u64 + 10764)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v102, |j| (((cx.fp as u64 + 7500)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v104 = fla(cx.fp as u64 + 7504, 104);
	v105 = ld_u32(((cx.fp as u64 + 10760)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64 + 7504)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla(cx.fp as u64 + 7508, 104);
	v108 = ld_u32(((cx.fp as u64 + 10752)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v108, |j| (((cx.fp as u64 + 7508)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v110 = fla(cx.fp as u64 + 7512, 104);
	v111 = a2.wrapping_add(128u32);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v111.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0) as u32), |j| (((cx.fp as u64 + 7512)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v115 = fla(cx.fp as u64 + 7516, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v111.checked_div(128u32).unwrap_or(0) as u32), |j| (((cx.fp as u64 + 7516)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v118 = fla(cx.fp as u64 + 7520, 104);
	v119 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v121 = ceq_r(v119, splat(2u32 as u32));
	v122 = bic_r(v9, v121);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v122, splat(1u32 as u32), splat(a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32) as u32)), |j| (((cx.fp as u64 + 7520)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v128 = fla(cx.fp as u64 + 7524, 104);
	v129 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v131 = ceq_r(v129, splat(0u32 as u32));
	v132 = bic_r(v9, v131);
	v133 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v134 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v132, add_r(v133, mul_r(splat(2u32 as u32), v134)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 7524)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v139 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v141 = ceq_r(v139, splat(2u32 as u32));
	v142 = and_r(v9, v141);
	v143 = bic_r(v9, v141);
	v144 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v145 = mul_r(splat(2u32 as u32), v144);
	v146 = ld_u32(((cx.fp as u64 + 7520)) as *const u8, iota(0), 104);
	v147 = mul_r(v145, v146);
	v148 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v149 = mul_r(splat(4u32 as u32), v148);
	v150 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v153 = bsl_r(v143, add_r(v149, mul_r(splat(6u32 as u32), v150)), v147);
	v154 = fla(cx.fp as u64 + 7460, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v89, |j| (((cx.fp as u64 + 7460)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v156 = ld_u32(((cx.fp as u64 + 7524)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(384u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64 + 7512)) as *const u8, iota(0), 104);
	v162 = and_r(add_r(add_r(v89, mul_r(v157, v158)), splat(63u32 as u32)), splat(v45 as u32));
	v163 = fla(cx.fp as u64 + 7464, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v162, |j| (((cx.fp as u64 + 7464)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v165 = ld_u32(((cx.fp as u64 + 7524)) as *const u8, iota(0), 104);
	v166 = mul_r(splat(768u32 as u32), v165);
	v167 = ld_u32(((cx.fp as u64 + 7520)) as *const u8, iota(0), 104);
	v171 = and_r(add_r(add_r(v162, mul_r(v166, v167)), splat(63u32 as u32)), splat(v45 as u32));
	v172 = fla(cx.fp as u64 + 7468, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v171, |j| (((cx.fp as u64 + 7468)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v174 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v175 = mul_r(splat(128u32 as u32), v174);
	v176 = ld_u32(((cx.fp as u64 + 7516)) as *const u8, iota(0), 104);
	v180 = and_r(add_r(add_r(v171, mul_r(v175, v176)), splat(63u32 as u32)), splat(v45 as u32));
	v181 = fla(cx.fp as u64 + 7472, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v180, |j| (((cx.fp as u64 + 7472)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v183 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v187 = and_r(add_r(add_r(v180, mul_r(splat(256u32 as u32), v183)), splat(63u32 as u32)), splat(v45 as u32));
	v188 = fla(cx.fp as u64 + 7476, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v187, |j| (((cx.fp as u64 + 7476)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v190 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	v191 = mul_r(splat(4u32 as u32), v190);
	v196 = and_r(add_r(add_r(v187, mul_r(v191, splat(a2.wrapping_add(1u32) as u32))), splat(63u32 as u32)), splat(v45 as u32));
	v197 = fla(cx.fp as u64 + 7480, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v196, |j| (((cx.fp as u64 + 7480)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v199 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	v204 = and_r(add_r(add_r(v196, mul_r(mul_r(splat(8u32 as u32), v199), splat(a2 as u32))), splat(63u32 as u32)), splat(v45 as u32));
	v205 = fla(cx.fp as u64 + 7484, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v204, |j| (((cx.fp as u64 + 7484)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v207 = add_r(v204, splat(64u32 as u32));
	v211 = and_r(add_r(add_r(v207, mul_r(splat(32u32 as u32), v153)), splat(63u32 as u32)), splat(v45 as u32));
	v212 = fla(cx.fp as u64 + 7456, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v211, |j| (((cx.fp as u64 + 7456)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v214 = fla(cx.fp as u64 + 26112, 104);
	cpy(at((cx.fp as u64 + 26112), iota(0), 104), at((cx.fp as u64 + 7424), iota(0), 104), &v9, 104);
	return ;
}

/// `phase_encsum`, called.
pub(super) unsafe fn ib3d1bbc09559bae6(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v12 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v13 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v14 = bsl_r(v0, { let w0 = words2(v13); let w1 = words2(splat(v9 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v15 = bsl_r(v0, { let w0 = words2(v13); let w1 = words2(splat(v9 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v16 = a0.wrapping_add(248u64);
	v17 = i4e7329df8b97e8e7(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v0, v16, v11, v15);
	v19 = cge_r(v12, v17);
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v22 = any(&v21);
	if v22 {
		v24 = fla(cx.fp as u64 + 12544, 32);
		ifb796ac78ab0e6c0(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v21, v16, v15, v12, v14);
		v26 = fla(cx.fp as u64 + 19456, 32);
		cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 19456), iota(0), 32), &v21, 32);
		v28 = fla(cx.fp as u64 + 14336, 104);
		cpy(at((cx.fp as u64 + 14336), iota(0), 104), [(v16 as u64); 8], &v21, 104);
		v30 = fla(cx.fp as u64 + 14376, 104);
		v31 = ld_u32(((cx.fp as u64 + 14376)) as *const u8, iota(0), 104);
		v32 = fla(cx.fp as u64 + 14432, 104);
		v33 = ld_u32(((cx.fp as u64 + 14432)) as *const u8, iota(0), 104);
		i48659306cc8d114d(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v21, splat64(a0 as u64), v24, add_r(v31, mul_r(add_r(mul_r(add_r(mul_r(v15, v33), v14), splat(6u32 as u32)), v12), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `ch_rules`, called.
pub(super) unsafe fn ib3f8c26a5700b3a7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v0);
			v19 = eq64(v17, splat64(18446744073709551615u64 as u64));
			v20 = bic_r(v0, v19);
			v24 = ceq_r(bsl_r(v20, (lo::<2, 4>(v17)), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = lda_u64(a1, v25);
				v34 = eq64(v32, splat64(18446744073709551615u64 as u64));
				v35 = bic_r(v25, v34);
				v38 = i8752ad69ce110ddd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v25, a0, bsl_r(v35, (lo::<2, 4>(v32)), splat(4294967295u32 as u32)));
				v39 = bsl_r(v25, v38, splat(0u32 as u32));
				v30 = v39;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = ife0270256dbb7df6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `po_bound`, called.
pub(super) unsafe fn ib3fc8fdedd80f32b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: bool;
	let mut v20: u32;
	let mut v22: i64;
	let mut v24: i64;
	let mut v26: u32;
	let mut v29: i64;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v42: bool;
	let mut v36: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v88: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v46: R<2>;
	let mut v94: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v83: R<2>;
	let mut v118: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v130: bool;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v160: R<2>;
	let mut v138: R<4>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v156: R<2>;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v20 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v24 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v26 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v29 = ((-1i64 as i32) as i64);
			v30 = i81e8d376b1e67a8d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v4, a0, v22, v24, v29, v29);
			(v38, v39, v40, v41) = (v4, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v42 = any(&v38);
					if v42 {
						v49 = clt_r(v39, v30);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							'b18: {
								v54 = i77256d18b4394aa0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v50, a0, v22, v24, v29, v29, v39);
								v55 = cne_r(v54, splat(4294967295u32 as u32));
								v56 = v55;
								v57 = and_r(v50, v56);
								v58 = any(&v57);
								if v58 {
									v61 = cat_w(v54, R([vdupq_n_u32(0); 2]));
									v62 = fla(cx.fp as u64 + 10240, 8);
									v63 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v57, splat64(a0 as u64), splat64(v22 as u64), v61, v62);
									v65 = bsl_r(v57, ceq_r(v63, splat(1u32 as u32)), v55);
									v68 = v65;
									break 'b18;
								} else {
									v68 = v55;
									break 'b18;
								}
							}
							v69 = v68;
							v70 = and_r(v50, v69);
							v71 = fla(cx.fp as u64 + 10240, 8);
							v72 = ld64n((cx.fp as u64 + 10240) as u64);
							v75 = and_r(v68, eq64(v72, a2));
							v76 = and_r(v50, v75);
							v77 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), v40);
							v78 = orr_r(v41, v76);
							v79 = bic_r(v50, v78);
							v80 = any(&v79);
							if v80 {
								v83 = bsl_r(v79, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41) = (v79, v83, v77, v78);
								continue 'l3;
							} else {
								(v44, v45) = (v78, v77);
								break 'b11;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b11;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b11;
					}
				}
				v46 = bic_r(v4, v44);
				(v33, v34, v35) = (v46, v44, v45);
				break 'b4;
			}
		} else {
			(v33, v34, v35) = (v4, v14, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v36 = any(&v33);
		if v36 {
			(v90, v91, v92, v93) = (v33, splat(0u32 as u32), v34, v35);
			'l12: loop {
				'b21: {
					v94 = any(&v90);
					if v94 {
						v102 = clt_r(v91, splat(v26 as u32));
						v103 = and_r(v90, v102);
						v104 = any(&v103);
						if v104 {
							'b27: {
								v111 = eq64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v91, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v112 = and_r(v103, v111);
								v113 = bic_r(v103, v112);
								v114 = bic_r(v113, v92);
								v115 = any(&v114);
								if v115 {
									v118 = ib23190924cb69a87(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v114, a0, a1, v91);
									(v126, v127, v128, v129) = (v114, splat(0u32 as u32), v93, v92);
									'l26: loop {
										v130 = any(&v126);
										if v130 {
											v133 = clt_r(v127, v118);
											v134 = and_r(v126, v133);
											v135 = any(&v134);
											if v135 {
												v138 = fla(cx.fp as u64 + 10240, 8);
												v139 = (words2(v127)[first(&v134)] as u32);
												v140 = i1ed3d6c7ead5a5ac(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v134, splat64(a0 as u64), splat64(a1 as u64), v91, v139, v138);
												v141 = ceq_r(v140, splat(1u32 as u32));
												v142 = v141;
												v143 = and_r(v134, v142);
												v144 = ld64n((cx.fp as u64 + 10240) as u64);
												v147 = and_r(v141, eq64(v144, a2));
												v148 = and_r(v134, v147);
												v149 = bsl_r(v148, splat(if true { u32::MAX } else { 0 }), v128);
												v150 = orr_r(v129, v148);
												v151 = bic_r(v134, v150);
												v152 = any(&v151);
												if v152 {
													v156 = bsl_r(v151, add_r(v127, splat(1u32 as u32)), v127);
													(v126, v127, v128, v129) = (v151, v156, v149, v150);
													continue 'l26;
												} else {
													(v121, v122) = (v150, v149);
													break 'b27;
												}
											} else {
												(v121, v122) = (v129, v128);
												break 'b27;
											}
										} else {
											(v121, v122) = (v129, v128);
											break 'b27;
										}
									}
								} else {
									(v121, v122) = (v92, v93);
									break 'b27;
								}
							}
							v123 = bic_r(v103, v121);
							v124 = any(&v123);
							if v124 {
								v160 = bsl_r(v123, add_r(v91, splat(1u32 as u32)), v91);
								(v90, v91, v92, v93) = (v123, v160, v121, v122);
								continue 'l12;
							} else {
								(v96, v97) = (v121, v122);
								break 'b21;
							}
						} else {
							(v96, v97) = (v92, v93);
							break 'b21;
						}
					} else {
						(v96, v97) = (v92, v93);
						break 'b21;
					}
				}
				v98 = bic_r(v33, v96);
				v99 = bsl_r(v98, splat(if false { u32::MAX } else { 0 }), v97);
				v88 = v99;
				break 'b13;
			}
		} else {
			v88 = v35;
			break 'b13;
		}
	}
	return v88;
}

/// `chains_finish_items`'s chunk of every lane.
pub(super) unsafe fn ib40cc75cc9097dc8(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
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
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i4b808929178549cd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_cost`, called.
pub(super) unsafe fn ib4327c30f88ac589(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `clif_f16_parent`, called.
pub(super) unsafe fn ib48334f9c86f8e4d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v34: R<2>;
	'b4: {
		v3 = k;
		v8 = (l64(a0)[first(&v3)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = (l64(a1)[first(&v3)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v3)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = id32fd7eb1bbce1e9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
			(v30, v31) = (v3, v24);
			'l3: loop {
				'b9: {
					v32 = any(&v30);
					if v32 {
						v39 = ne64(and_r(v31, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v40 = and_r(v30, v39);
						v41 = any(&v40);
						if v41 {
							v45 = id32fd7eb1bbce1e9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v40, a0, a1, a2, (lo::<2, 4>(v31)));
							v46 = bsl_w(v40, v45, v31);
							(v30, v31) = (v40, v46);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v34 = lo::<2, 4>(v31);
				v28 = v34;
				break 'b4;
			}
		} else {
			v26 = ibaaed1bb500d8c7d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, v12, v17, a3);
			v28 = v26;
			break 'b4;
		}
	}
	return v28;
}

/// `k0_put`, called.
pub(super) unsafe fn ib493038df2a82502(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i64, a3: R<4>, a4: i64, a5: i64, a6: i64, a7: i64) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (cx.fp as u64 + 3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				id195acf8056f0fb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

/// `text_utf8`, called.
pub(super) unsafe fn ib4e53be7f67813ad(cx: Cx, k: R<2>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<2>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn ib52e7911f7a7e42a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `clif_bloom_may`, called.
pub(super) unsafe fn ib52f4a3264e78c49(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v30);
				v58 = i765e7fb11197545e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i3d8917cfaee6224f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `enc_region`, called.
pub(super) unsafe fn ib54a83291fb945e1(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v61: R<4>;
	let mut v66: R<4>;
	let mut v71: R<4>;
	let mut v76: R<4>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	v0 = k;
	v20 = (l64(a0)[first(&v0)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = any(&v23);
	if v24 {
		v26 = lda_u64(a0, v0);
		v27 = add64(a0, splat64(60u64 as u64));
		v28 = lda_u32(v27, v0);
		v31 = lda_u32(add64(v26, cat_w(v28, R([vdupq_n_u32(0); 2]))), v0);
		v32 = lda_u32(v27, v0);
		v33 = add_r(v32, splat(64u32 as u32));
		v35 = add_r(v33, mul_r(v31, splat(32u32 as u32)));
		v36 = lda_u64(a0, v0);
		sta_u32(add64(v36, cat_w(v35, R([vdupq_n_u32(0); 2]))), v0, splat(a1 as u32));
		v40 = lda_u64(a0, v0);
		sta_u32(add64(v40, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0, splat(a2 as u32));
		v45 = lda_u64(a0, v0);
		v48 = add64(v45, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
		v49 = lda_u64(a0, v0);
		v50 = lda_u32(v27, v0);
		v54 = lda_u32(add64(v49, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
		sta_u32(v48, v0, v54);
		v56 = lda_u64(a0, v0);
		sta_u32(add64(v56, cat_w(add_r(v35, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v0, splat(a3 as u32));
		v61 = lda_u64(a0, v0);
		sta_u32(add64(v61, cat_w(add_r(v35, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v0, splat(a4 as u32));
		v66 = lda_u64(a0, v0);
		sta_u32(add64(v66, cat_w(add_r(v35, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v0, splat(a5 as u32));
		v71 = lda_u64(a0, v0);
		sta_u32(add64(v71, cat_w(add_r(v35, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v0, splat(a6 as u32));
		v76 = lda_u64(a0, v0);
		sta_u32(add64(v76, cat_w(add_r(v35, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v0, splat(a7 as u32));
		v81 = lda_u64(a0, v0);
		v82 = lda_u32(v27, v0);
		v84 = add64(v81, cat_w(v82, R([vdupq_n_u32(0); 2])));
		sta_u32(v84, v0, add_r(v31, splat(1u32 as u32)));
		v87 = lda_u64(a0, v0);
		v88 = lda_u32(v27, v0);
		v91 = add64(v87, cat_w(add_r(v88, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
		v92 = lda_u32(v91, v0);
		sta_u32(v91, v0, add_r(v92, splat(a2 as u32)));
		return ;
	} else {
		i0bc5040a13468cb9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v20, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `wv_count_before`, called.
pub(super) unsafe fn ib55d8ca7fc11f7f6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v35 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
			v36 = i22b46bcbd4c282c1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, a2, a3, a4, v35);
			v38 = ceq_r(v36, splat(4294967295u32 as u32));
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				v46 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v39, a0, v35, v36, a4);
				v47 = bsl_w(v39, v46, splat64((0i64 as i64) as u64));
				v44 = v47;
				break 'b5;
			} else {
				v44 = splat64((0i64 as i64) as u64);
				break 'b5;
			}
		} else {
			v42 = i09015951aa0da24e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `wv_xval`, called.
pub(super) unsafe fn ib5d4c1073601cc1b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v56: R<4>;
	'b5: {
		v1 = k;
		v7 = 0i64;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(176u64 as u64));
				v17 = lda_u64(v16, v1);
				v20 = lda_u32(add64(v17, cat_w(a1, R([vdupq_n_u32(0); 2]))), v1);
				v22 = ceq_r(v20, splat(2u32 as u32));
				v23 = and_r(v1, v22);
				v24 = bic_r(v1, v22);
				v25 = any(&v23);
				if v25 {
					v31 = lda_u64(v16, v23);
					v35 = lda_u32(add64(v31, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v23);
					v36 = i742e7a3e65cef3e2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = any(&v24);
			if v40 {
				v42 = lda_u64(v16, v24);
				v46 = lda_u32(add64(v42, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
				v47 = cat_w(v46, R([vdupq_n_u32(0); 2]));
				v51 = lda_u32(add64(v42, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
				v56 = bsl_w(v24, orr_r(v47, shl64(cat_w(v51, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v39);
				v29 = v56;
				break 'b5;
			} else {
				v29 = v39;
				break 'b5;
			}
		} else {
			v27 = i2fa66f30d4d9f0ec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `probe_of`, called.
pub(super) unsafe fn ib5f08e89a291063b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	'b3: {
		v0 = k;
		v6 = fla(cx.fp as u64 + 6400, 368);
		v7 = fla(cx.fp as u64 + 18176, 368);
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			i16def05f881e01d2(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v0, a0, a1);
			v15 = fla(cx.fp as u64 + 59904, 368);
			cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 59904), iota(0), 368), &v0, 368);
			break 'b3;
		} else {
			i86a79ec3fb1deacf(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v0, v8, a1);
			v19 = fla(cx.fp as u64 + 59904, 368);
			cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 59904), iota(0), 368), &v0, 368);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
	v23 = fla(cx.fp as u64 + 6704, 368);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64 + 6704)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6680, 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64 + 6680)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 6664, 368);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 30208, 368);
	cpy(at((cx.fp as u64 + 30208), iota(0), 368), at((cx.fp as u64 + 6400), iota(0), 368), &v0, 368);
	return ;
}

/// `square_map_items`'s chunk of every lane.
pub(super) unsafe fn ib606803c2406a026(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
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
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i17dbcb5717bade9a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `bloom_x`, called.
pub(super) unsafe fn ib61c2624ba978b92(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v63: R<2>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(v23, v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, cat_w(add_r(splat(64u32 as u32), mul_r(v23, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, v23, v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v63 = bsl_r(v58, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25, v26) = (v58, v63, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = i909392f6eb458546(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wv_same`, called.
pub(super) unsafe fn ib61f34b8f50c893c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1)] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1)] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1)] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1)] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1)] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			'b6: {
				v57 = lda_u32(add64(a6, splat64(324u64 as u64)), v1);
				v64 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v57, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v65 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v64, splat(a11 as u32));
				v66 = i6d30cfdcc7677d7f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
				v67 = ceq_r(v66, a9);
				v68 = v67;
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v79 = lda_u32(add64(a1, cat_w(add_r(v65, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v69);
					v83 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v69);
					v85 = bsl_r(v69, ceq_r(v79, v83), v67);
					(v88, v89, v90) = (v1, splat(0u32 as u32), v85);
					break 'b6;
				} else {
					(v88, v89, v90) = (v1, splat(0u32 as u32), v67);
					break 'b6;
				}
			}
			'l6: loop {
				v91 = any(&v88);
				if v91 {
					v96 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v88);
					v99 = and_r(clt_r(v89, v96), v90);
					v100 = and_r(v88, v99);
					v101 = any(&v100);
					if v101 {
						v104 = (words2(v89)[first(&v100)] as u32);
						v105 = ic01dc1c3acbe2254(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v100, a0, a1, a2, a3, a4, a5, a6, a7, a8, v104);
						v106 = ic01dc1c3acbe2254(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v100, a0, a1, a2, a3, a4, a5, a6, a10, v65, v104);
						v108 = bsl_r(v100, eq64(v105, v106), v90);
						if v101 {
							v112 = bsl_r(v100, add_r(v89, splat(1u32 as u32)), v89);
							(v88, v89, v90) = (v100, v112, v108);
							continue 'l6;
						} else {
							v74 = v108;
							break 'b5;
						}
					} else {
						v74 = v90;
						break 'b5;
					}
				} else {
					v74 = v90;
					break 'b5;
				}
			}
		} else {
			v72 = i56e63b452d6b4ce5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9, a10, a11, a12);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `ch_view_of`, called.
pub(super) unsafe fn ib62d0b154d4782c4(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v25: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, splat(0u32 as u32), splat(v11 as u32), v6);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = clt_r(v18, splat(7u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v35 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v18));
						v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 2])));
						v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v35), 1);
						v40 = ne64(cat_w(v38, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
						v41 = v40;
						v42 = and_r(v30, v41);
						v43 = any(&v42);
						if v43 {
							v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v35), 1);
							v49 = bsl_r(v42, eq64(cat_w(v46, R([vdupq_n_u32(0); 2])), a1), v40);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v40;
							break 'b9;
						}
					}
					'b12: {
						v53 = v52;
						v54 = and_r(v30, v53);
						v55 = any(&v54);
						if v55 {
							v58 = ceq_r(v18, splat(0u32 as u32));
							v59 = bic_r(v54, v58);
							v60 = ceq_r(v18, splat(2u32 as u32));
							v63 = orr_r(v60, ceq_r(v18, splat(3u32 as u32)));
							v64 = bic_r(v59, v63);
							v68 = bsl_r(v54, ceq_r(bsl_r(v59, bsl_r(v64, splat(3u32 as u32), splat(4u32 as u32)), splat(5u32 as u32)), a2), v52);
							v71 = v68;
							break 'b12;
						} else {
							v71 = v52;
							break 'b12;
						}
					}
					v72 = v71;
					v73 = and_r(v30, v72);
					v74 = bsl_r(v73, v18, v19);
					v75 = orr_r(v20, v73);
					v76 = bic_r(v30, v75);
					v77 = any(&v76);
					if v77 {
						v80 = bsl_r(v76, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v76, v80, v74, v75);
						continue 'l1;
					} else {
						(v23, v24) = (v75, v74);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v1, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `chains_names`'s chunk of every lane.
pub(super) unsafe fn ib675a87d80fe00cd(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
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
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i09479889f3d665e3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_cols`, called.
pub(super) unsafe fn ib68cedc6b136146b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>, a4: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v19: R<2>;
	let mut v29: R<4>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v73: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	v0 = k;
	v11 = ib23190924cb69a87(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, a0, a1, a2);
	(((a4 as u64)) as *mut u32).write_unaligned(1u32);
	(v14, v15, v16) = (v0, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v21 = clt_r(v15, v11);
				v24 = and_r(v21, clt_r(v15, splat(16u32 as u32)));
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					'b11: {
						v29 = fla(cx.fp as u64 + 10496, 8);
						v30 = (words2(v15)[first(&v25)] as u32);
						v31 = i1ed3d6c7ead5a5ac(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v25, splat64(a0 as u64), splat64(a1 as u64), a2, v30, v29);
						v32 = ceq_r(v31, splat(4u32 as u32));
						v35 = orr_r(v32, ceq_r(v31, splat(5u32 as u32)));
						v36 = and_r(v25, v35);
						v37 = bic_r(v25, v35);
						v38 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))));
						v40 = bsl_r(v36, orr_r(v16, v38), v16);
						v41 = any(&v37);
						if v41 {
							'b12: {
								v44 = ceq_r(v31, splat(1u32 as u32));
								v45 = v44;
								v46 = and_r(v37, v45);
								v47 = any(&v46);
								if v47 {
									v52 = ld64n((cx.fp as u64 + 10496) as u64);
									v53 = ib3fc8fdedd80f32b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v46, a0, a1, v52, a3);
									v54 = bsl_r(v46, v53, v44);
									v57 = v54;
									break 'b12;
								} else {
									v57 = v44;
									break 'b12;
								}
							}
							v58 = v57;
							v59 = and_r(v37, v58);
							v60 = bic_r(v37, v58);
							v62 = bsl_r(v59, orr_r(v40, v38), v40);
							v63 = any(&v60);
							if v63 {
								v65 = and_r(v60, v45);
								v66 = any(&v65);
								if v66 {
									(((a4 as u64)) as *mut u32).write_unaligned(0u32);
									v50 = v62;
									break 'b11;
								} else {
									v50 = v62;
									break 'b11;
								}
							} else {
								v50 = v62;
								break 'b11;
							}
						} else {
							v50 = v40;
							break 'b11;
						}
					}
					if v26 {
						v73 = bsl_r(v25, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16) = (v25, v73, v50);
						continue 'l1;
					} else {
						v19 = v50;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return v19;
	}
}

/// `ic_get`, called.
pub(super) unsafe fn ib6bff79a7b7820e6(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v17: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<4>;
	let mut v44: u64;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v47: R<4>;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v77: R<4>;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v160: R<4>;
	let mut v155: u64;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: R<4>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: R<2>;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v231: u64;
	let mut v232: R<4>;
	let mut v233: u64;
	let mut v234: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v94: u64;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v97: R<4>;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: R<4>;
	let mut v165: i64;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v173: R<4>;
	let mut v177: R<4>;
	let mut v179: i64;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v121: u64;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v207: R<4>;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v260: R<4>;
	let mut v261: u64;
	let mut v263: R<4>;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v356: R<4>;
	let mut v357: R<2>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v368: R<4>;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: R<4>;
	let mut v374: u64;
	let mut v377: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v143: R<4>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v286: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v297: u64;
	let mut v298: R<4>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v303: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v314: R<4>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v326: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v334: R<4>;
	let mut v336: R<4>;
	let mut v338: R<4>;
	let mut v340: u64;
	let mut v343: u64;
	let mut v384: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v404: R<4>;
	let mut v406: u64;
	let mut v409: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = splat64(v36 as u64);
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
					v45 = cat_w(a1, R([vdupq_n_u32(0); 2]));
					v46 = (v32 as u64);
					v47 = mul64(v45, splat64(v46 as u64));
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = lo::<2, 4>(shr64(v47, (6u64 as u32) % 64));
				v59 = lo::<2, 4>(and_r(v47, splat64(63u64 as u64)));
				v60 = mul_r(splat(8u32 as u32), v57);
				v63 = ld_u64((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v60), 1);
				v64 = add_r(v60, splat(8u32 as u32));
				v67 = ld_u64((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v64), 1);
				v69 = shrv64(v63, and_r(lo::<2, 4>(cat_w(v59, R([vdupq_n_u32(0); 2]))), splat(63)));
				v70 = shl64(v67, (1u64 as u32) % 64);
				v77 = add64(splat64(v36 as u64), and_r(orr_r(v69, shlv64(v70, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v59), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v55 as u64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(v89, v90, v91) = (v17, splat(v85 as u32), splat(0u32 as u32));
					'l13: loop {
						'b24: {
							v92 = any(&v89);
							if v92 {
								v102 = cgt_r(sub_r(v90, v91), splat(1u32 as u32));
								v103 = and_r(v89, v102);
								v104 = any(&v103);
								if v104 {
									v108 = R(core::array::from_fn(|r| vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1))));
									v109 = i6931b22b62a7d35e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v103, splat64(a0 as u64), v108);
									v111 = cle_r(v109, a1);
									v112 = and_r(v103, v111);
									v113 = bic_r(v103, v111);
									v114 = bsl_r(v112, v108, v91);
									v115 = bsl_r(v113, v108, v90);
									(v89, v90, v91) = (v103, v115, v114);
									continue 'l13;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						'b43: {
							v94 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v95 = cat_w(v91, R([vdupq_n_u32(0); 2]));
							v96 = (v32 as u64);
							v97 = mul64(v95, splat64(v96 as u64));
							if ((v32 == 0u32)) {
								v121 = 0u64;
								break 'b43;
							} else {
								if ((v32 >= 64u32)) {
									v145 = (!0u64);
									v121 = v145;
									break 'b43;
								} else {
									v148 = 1u64.wrapping_shl(v96 as u32).wrapping_sub(1u64);
									v121 = v148;
									break 'b43;
								}
							}
						}
						v123 = lo::<2, 4>(shr64(v97, (6u64 as u32) % 64));
						v125 = lo::<2, 4>(and_r(v97, splat64(63u64 as u64)));
						v126 = mul_r(splat(8u32 as u32), v123);
						v129 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
						v135 = shrv64(v129, and_r(lo::<2, 4>(cat_w(v125, R([vdupq_n_u32(0); 2]))), splat(63)));
						v136 = shl64(v133, (1u64 as u32) % 64);
						v143 = add64(splat64(v36 as u64), and_r(orr_r(v135, shlv64(v136, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v125), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v121 as u64)));
						v42 = v143;
						break 'b3;
					}
				} else {
					if ((v30 == 3u32)) {
						'b25: {
							v150 = (v32 == 0u32);
							if v150 {
								v160 = splat64(0u64 as u64);
								break 'b25;
							} else {
								'b34: {
									v155 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
									v156 = cat_w(a1, R([vdupq_n_u32(0); 2]));
									v157 = (v32 as u64);
									v158 = mul64(v156, splat64(v157 as u64));
									if v150 {
										v187 = 0u64;
										break 'b34;
									} else {
										if ((v32 >= 64u32)) {
											v209 = (!0u64);
											v187 = v209;
											break 'b34;
										} else {
											v212 = 1u64.wrapping_shl(v157 as u32).wrapping_sub(1u64);
											v187 = v212;
											break 'b34;
										}
									}
								}
								v189 = lo::<2, 4>(shr64(v158, (6u64 as u32) % 64));
								v191 = lo::<2, 4>(and_r(v158, splat64(63u64 as u64)));
								v192 = mul_r(splat(8u32 as u32), v189);
								v195 = ld_u64((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v192), 1);
								v196 = add_r(v192, splat(8u32 as u32));
								v199 = ld_u64((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v196), 1);
								v201 = shrv64(v195, and_r(lo::<2, 4>(cat_w(v191, R([vdupq_n_u32(0); 2]))), splat(63)));
								v202 = shl64(v199, (1u64 as u32) % 64);
								v207 = and_r(orr_r(v201, shlv64(v202, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v191), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v187 as u64));
								v160 = v207;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = (v162 as u64);
						v164 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v165 = (v163 as i64);
						v168 = mul64(v164, splat64(((((v165 as u32)) as u64)) as u64));
						v169 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v173 = shl64(mul64(v169, splat64(v165.wrapping_shr((32i64 as i64) as u32) as u64)), (16u64 as u32) % 64);
						v177 = add64(splat64(v36 as u64), add64(v173, shr64(v168, (16u64 as u32) % 64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = add64(v177, splat64(v179 as u64));
						v182 = add64(v180, v160);
						v42 = v182;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v214 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v215 = (v214 as u64);
								v216 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = cat_w(v216, R([vdupq_n_u32(0); 2]));
								v228 = mul64(v227, splat64(v220 as u64));
								if ((v32 == 0u32)) {
									v240 = 0u64;
									break 'b37;
								} else {
									if ((v32 >= 64u32)) {
										v266 = (!0u64);
										v240 = v266;
										break 'b37;
									} else {
										v269 = 1u64.wrapping_shl(v220 as u32).wrapping_sub(1u64);
										v240 = v269;
										break 'b37;
									}
								}
							}
							'b50: {
								v242 = lo::<2, 4>(shr64(v228, (6u64 as u32) % 64));
								v244 = lo::<2, 4>(and_r(v228, splat64(63u64 as u64)));
								v245 = mul_r(splat(8u32 as u32), v242);
								v248 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v245), 1);
								v249 = add_r(v245, splat(8u32 as u32));
								v252 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v249), 1);
								v254 = shrv64(v248, and_r(lo::<2, 4>(cat_w(v244, R([vdupq_n_u32(0); 2]))), splat(63)));
								v255 = shl64(v252, (1u64 as u32) % 64);
								v260 = and_r(orr_r(v254, shlv64(v255, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v244), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v240 as u64));
								v261 = (v34 as u64);
								v263 = add64(splat64(v225 as u64), mul64(v227, splat64(v261 as u64)));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v340 = (!0u64);
										v274 = v340;
										break 'b50;
									} else {
										v343 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v343;
										break 'b50;
									}
								}
							}
							v276 = lo::<2, 4>(shr64(v263, (6u64 as u32) % 64));
							v278 = lo::<2, 4>(and_r(v263, splat64(63u64 as u64)));
							v279 = mul_r(splat(8u32 as u32), v276);
							v282 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v279), 1);
							v283 = add_r(v279, splat(8u32 as u32));
							v286 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v283), 1);
							v288 = shrv64(v282, and_r(lo::<2, 4>(cat_w(v278, R([vdupq_n_u32(0); 2]))), splat(63)));
							v289 = shl64(v286, (1u64 as u32) % 64);
							v294 = and_r(orr_r(v288, shlv64(v289, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v278), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v274 as u64));
							v296 = lo::<2, 4>(and_r(v294, splat64(127u64 as u64)));
							v297 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v298 = shr64(v294, (7u64 as u32) % 64);
							v300 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
							v301 = cat_w(v296, R([vdupq_n_u32(0); 2]));
							v303 = add64(v298, mul64(v300, v301));
							v305 = ceq_r(v296, splat(0u32 as u32));
							v306 = bic_r(v17, v305);
							v308 = cge_r(v296, splat(64u32 as u32));
							v309 = bic_r(v306, v308);
							v310 = (!0u64);
							v314 = bsl_w(v306, bsl_w(v309, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v301), splat(63))), splat64(1u64 as u64)), splat64(v310 as u64)), splat64(0u64 as u64));
							v316 = lo::<2, 4>(shr64(v303, (6u64 as u32) % 64));
							v318 = lo::<2, 4>(and_r(v303, splat64(63u64 as u64)));
							v319 = mul_r(splat(8u32 as u32), v316);
							v322 = ld_u64((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v319), 1);
							v323 = add_r(v319, splat(8u32 as u32));
							v326 = ld_u64((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v323), 1);
							v328 = shrv64(v322, and_r(lo::<2, 4>(cat_w(v318, R([vdupq_n_u32(0); 2]))), splat(63)));
							v329 = shl64(v326, (1u64 as u32) % 64);
							v334 = and_r(orr_r(v328, shlv64(v329, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v318), R([vdupq_n_u32(0); 2]))), splat(63)))), v314);
							v336 = add64(splat64(v36 as u64), v260);
							v338 = add64(v336, v334);
							v42 = v338;
							break 'b3;
						} else {
							'b40: {
								v231 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v232 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v233 = (v34 as u64);
								v234 = mul64(v232, splat64(v233 as u64));
								if ((v34 == 0u32)) {
									v348 = 0u64;
									break 'b40;
								} else {
									if ((v34 >= 64u32)) {
										v374 = (!0u64);
										v348 = v374;
										break 'b40;
									} else {
										v377 = 1u64.wrapping_shl(v233 as u32).wrapping_sub(1u64);
										v348 = v377;
										break 'b40;
									}
								}
							}
							'b53: {
								v350 = lo::<2, 4>(shr64(v234, (6u64 as u32) % 64));
								v352 = lo::<2, 4>(and_r(v234, splat64(63u64 as u64)));
								v353 = mul_r(splat(8u32 as u32), v350);
								v356 = ld_u64((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v353), 1);
								v357 = add_r(v353, splat(8u32 as u32));
								v360 = ld_u64((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v357), 1);
								v362 = shrv64(v356, and_r(lo::<2, 4>(cat_w(v352, R([vdupq_n_u32(0); 2]))), splat(63)));
								v363 = shl64(v360, (1u64 as u32) % 64);
								v368 = and_r(orr_r(v362, shlv64(v363, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v352), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v348 as u64));
								v369 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v370 = (v32 as u64);
								v371 = mul64(v368, splat64(v370 as u64));
								if ((v32 == 0u32)) {
									v382 = 0u64;
									break 'b53;
								} else {
									if ((v32 >= 64u32)) {
										v406 = (!0u64);
										v382 = v406;
										break 'b53;
									} else {
										v409 = 1u64.wrapping_shl(v370 as u32).wrapping_sub(1u64);
										v382 = v409;
										break 'b53;
									}
								}
							}
							v384 = lo::<2, 4>(shr64(v371, (6u64 as u32) % 64));
							v386 = lo::<2, 4>(and_r(v371, splat64(63u64 as u64)));
							v387 = mul_r(splat(8u32 as u32), v384);
							v390 = ld_u64((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v387), 1);
							v391 = add_r(v387, splat(8u32 as u32));
							v394 = ld_u64((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v391), 1);
							v396 = shrv64(v390, and_r(lo::<2, 4>(cat_w(v386, R([vdupq_n_u32(0); 2]))), splat(63)));
							v397 = shl64(v394, (1u64 as u32) % 64);
							v404 = add64(splat64(v36 as u64), and_r(orr_r(v396, shlv64(v397, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v386), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v382 as u64)));
							v42 = v404;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `enc_sizes`, called.
pub(super) unsafe fn ib712561489b58735(cx: Cx, k: R<2>, a0: R<4>, a1: u32) {
	let mut v9: R<2>;
	let mut v21: u64;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v99: R<4>;
	let mut v103: u64;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v141: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: u64;
	let mut v182: u64;
	let mut v183: bool;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v206: u64;
	let mut v209: u64;
	let mut v210: bool;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v220: R<4>;
	let mut v223: R<4>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	v9 = k;
	v21 = 0u64;
	v26 = fla(cx.fp as u64 + 3072, 248);
	cpy(at((cx.fp as u64 + 3072), iota(0), 248), l64(a0), &v9, 88);
	v28 = fla(cx.fp as u64 + 3160, 248);
	v29 = add64(a0, splat64(84u64 as u64));
	v30 = lda_u32(v29, v9);
	v31 = ceq_r(v30, splat(0u32 as u32));
	v32 = v31;
	v33 = bic_r(v9, v32);
	v34 = lda_u64(a0, v33);
	v35 = add64(a0, splat64(8u64 as u64));
	v36 = lda_u64(v35, v33);
	{ let i = words2(iota(0)); stj_u8(v9, and_r(orr_r(v31, eq64(v34, v36)), splat(1)), |j| (((cx.fp as u64 + 3160)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v40 = add64(v26, splat64(96u64 as u64));
	v41 = lda_u32(v29, v9);
	v42 = lda_u32(v29, v9);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = bic_r(v9, v44);
	v46 = lda_u64(a0, v45);
	v47 = bsl_w(v45, v46, splat64((0i64 as i64) as u64));
	v48 = fla(cx.fp as u64 + 24064, 64);
	{ let i = words2(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24064)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 24068, 64);
	{ let i = words2(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24068)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 24072, 64);
	{ let i = words2(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24072)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v54 = fla(cx.fp as u64 + 24076, 64);
	{ let i = words2(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24076)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v56 = fla(cx.fp as u64 + 24080, 64);
	{ let i = words2(iota(0)); stj_u32(v9, v41, |j| (((cx.fp as u64 + 24080)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 24088, 64);
	{ let i = words2(iota(0)); stj_u64(v9, v47, |j| (((cx.fp as u64 + 24088)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v60 = fla(cx.fp as u64 + 24096, 64);
	{ let i = words2(iota(0)); stj_u64(v9, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 24096)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 24104, 64);
	{ let i = words2(iota(0)); stj_u64(v9, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 24104)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 24112, 64);
	{ let i = words2(iota(0)); stj_u64(v9, splat64(1u64 as u64), |j| (((cx.fp as u64 + 24112)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 24120, 64);
	{ let i = words2(iota(0)); stj_u64(v9, splat64(0u64 as u64), |j| (((cx.fp as u64 + 24120)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v68 = fla(cx.fp as u64 + 26112, 64);
	cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 24064), iota(0), 64), &v9, 64);
	v70 = fla(cx.fp as u64 + 11008, 64);
	cpy(at((cx.fp as u64 + 11008), iota(0), 64), at((cx.fp as u64 + 26112), iota(0), 64), &v9, 64);
	cpy(at((cx.fp as u64 + 3072).wrapping_add(96u64), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 64), &v9, 64);
	v73 = cne_r(ld_u8(((cx.fp as u64 + 3160)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 2]));
	v74 = v73;
	v75 = and_r(v9, v74);
	v76 = fla(cx.fp as u64 + 15360, 248);
	cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v75, 248);
	v78 = bic_r(v9, v75);
	v79 = any(&v78);
	if v79 {
		'b5: {
			v81 = lda_u32(v29, v78);
			v82 = fla(cx.fp as u64 + 13312, 16);
			v83 = add64(a0, splat64(56u64 as u64));
			v84 = add64(a0, splat64(40u64 as u64));
			v85 = fla(cx.fp as u64 + 13824, 16);
			v86 = (l64(v83)[first(&v78)] as u64);
			v88 = eq64(v83, splat64(v86 as u64));
			v89 = bic_r(v78, v88);
			v90 = (l64(v84)[first(&v78)] as u64);
			v92 = eq64(v84, splat64(v90 as u64));
			v93 = bic_r(v78, v92);
			v94 = orr_r(v89, v93);
			v95 = any(&v94);
			if v95 {
				ib1e89630b36be985(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v83, v84);
				v99 = fla(cx.fp as u64 + 25088, 16);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v78, 16);
				break 'b5;
			} else {
				iaa1a8fc5fd27ffab(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v86, v90);
				v103 = (cx.fp as u64 + 25088);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), [(v103 as u64); 8], &v78, 16);
				break 'b5;
			}
		}
		'b8: {
			cpy(at((cx.fp as u64 + 13312), iota(0), 16), at((cx.fp as u64 + 13824), iota(0), 16), &v78, 16);
			v107 = lda_u64(v84, v78);
			v109 = sar64(v107, ((63i64 as i64) as u32) % 64);
			v111 = lda_u64(add64(a0, splat64(48u64 as u64)), v78);
			v112 = eq64(v109, v111);
			v113 = fla(cx.fp as u64 + 3304, 248);
			v114 = (!0u64);
			{ let i = words2(iota(0)); stj_u64(v78, splat64(v114 as u64), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v116 = fla(cx.fp as u64 + 3248, 248);
			{ let i = words2(iota(0)); stj_u32(v78, splat(64u32 as u32), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v118 = fla(cx.fp as u64 + 3256, 248);
			{ let i = words2(iota(0)); stj_u64(v78, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v120 = fla(cx.fp as u64 + 13320, 16);
			v121 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 16);
			v124 = and_r(eq64(v121, splat64((0i64 as i64) as u64)), v112);
			v125 = and_r(v78, v124);
			v126 = any(&v125);
			if v126 {
				v128 = ld_u64(((cx.fp as u64 + 13312)) as *const u8, iota(0), 16);
				v129 = { let w0 = l64(v128); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				{ let i = words2(iota(0)); stj_u32(v125, sub_r(splat(64u32 as u32), (lo::<2, 4>(v129))), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v133 = cat_w(v81, R([vdupq_n_u32(0); 2]));
				v134 = ld_u32(((cx.fp as u64 + 3248)) as *const u8, iota(0), 248);
				{ let i = words2(iota(0)); stj_u64(v125, add64(shr64(add64(mul64(v133, cat_w(v134, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v141 = lda_u64(v84, v125);
				{ let i = words2(iota(0)); stj_u64(v125, v141, |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v146 = fla(cx.fp as u64 + 3232, 248);
			v147 = lda_u64(v35, v78);
			v148 = v147;
			v149 = lda_u64(a0, v78);
			v151 = sub64(v148, v149);
			v152 = { let w0 = l64(v151); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			{ let i = words2(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<2, 4>(v152))), |j| (((cx.fp as u64 + 3232)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v156 = fla(cx.fp as u64 + 3264, 248);
			v157 = cat_w(v81, R([vdupq_n_u32(0); 2]));
			v158 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
			{ let i = words2(iota(0)); stj_u64(v78, add64(shr64(add64(mul64(v157, cat_w(v158, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3264)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v165 = fla(cx.fp as u64 + 3236, 248);
			v166 = { let w0 = l64(v157); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			{ let i = words2(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<2, 4>(v166))), |j| (((cx.fp as u64 + 3236)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v170 = fla(cx.fp as u64 + 3272, 248);
			v171 = add64(a0, splat64(80u64 as u64));
			v172 = lda_u32(v171, v78);
			v174 = cgt_r(v172, splat(a1 as u32));
			v175 = and_r(v78, v174);
			v176 = bic_r(v78, v174);
			v177 = any(&v175);
			if v177 {
				v179 = v114.checked_div(4u64).unwrap_or(0);
				v182 = v179;
				break 'b11;
			} else {
				v182 = v21;
				break 'b11;
			}
		}
		'b14: {
			v183 = any(&v176);
			if v183 {
				v185 = lda_u32(v171, v176);
				v186 = cat_w(v185, R([vdupq_n_u32(0); 2]));
				v187 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
				v193 = bsl_w(v176, add64(shr64(add64(mul64(v186, cat_w(v187, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(v182 as u64));
				v196 = v193;
				break 'b14;
			} else {
				v196 = splat64(v182 as u64);
				break 'b14;
			}
		}
		'b17: {
			{ let i = words2(iota(0)); stj_u64(v78, v196, |j| (((cx.fp as u64 + 3272)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v198 = fla(cx.fp as u64 + 3280, 248);
			v199 = lda_u32(v171, v78);
			v201 = cgt_r(v199, splat(a1 as u32));
			v202 = and_r(v78, v201);
			v203 = bic_r(v78, v201);
			v204 = any(&v202);
			if v204 {
				v206 = v114.checked_div(4u64).unwrap_or(0);
				v209 = v206;
				break 'b17;
			} else {
				v209 = v21;
				break 'b17;
			}
		}
		'b20: {
			v210 = any(&v203);
			if v210 {
				v212 = lda_u32(v171, v203);
				v213 = cat_w(v212, R([vdupq_n_u32(0); 2]));
				v214 = ld_u32(((cx.fp as u64 + 3236)) as *const u8, iota(0), 248);
				v220 = bsl_w(v203, add64(shr64(add64(mul64(v213, cat_w(v214, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(v209 as u64));
				v223 = v220;
				break 'b20;
			} else {
				v223 = splat64(v209 as u64);
				break 'b20;
			}
		}
		{ let i = words2(iota(0)); stj_u64(v78, v223, |j| (((cx.fp as u64 + 3280)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v227 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v81, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
		v228 = fla(cx.fp as u64 + 3240, 248);
		v230 = lda_u64(add64(a0, splat64(16u64 as u64)), v78);
		v231 = v230;
		v232 = lda_u64(a0, v78);
		v234 = sub64(v231, v232);
		v235 = { let w0 = l64(v234); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		{ let i = words2(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<2, 4>(v235))), |j| (((cx.fp as u64 + 3240)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v239 = fla(cx.fp as u64 + 3244, 248);
		v240 = add64(a0, splat64(72u64 as u64));
		v241 = lda_u64(v240, v78);
		v242 = { let w0 = l64(v241); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		{ let i = words2(iota(0)); stj_u32(v78, add_r(splat(7u32 as u32), sub_r(splat(64u32 as u32), (lo::<2, 4>(v242)))), |j| (((cx.fp as u64 + 3244)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v247 = fla(cx.fp as u64 + 3288, 248);
		v248 = lda_u64(v240, v78);
		{ let i = words2(iota(0)); stj_u64(v78, add64(shr64(v248, 6), splat64(2u64 as u64)), |j| (((cx.fp as u64 + 3288)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v252 = fla(cx.fp as u64 + 3296, 248);
		v253 = cat_w(v227, R([vdupq_n_u32(0); 2]));
		v254 = ld_u32(((cx.fp as u64 + 3240)) as *const u8, iota(0), 248);
		v259 = add64(shr64(add64(mul64(v253, cat_w(v254, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v260 = ld_u32(((cx.fp as u64 + 3244)) as *const u8, iota(0), 248);
		{ let i = words2(iota(0)); stj_u64(v78, add64(v259, add64(shr64(add64(mul64(v253, cat_w(v260, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64))), |j| (((cx.fp as u64 + 3296)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v268 = ld_u64(((cx.fp as u64 + 3264)) as *const u8, iota(0), 248);
		v269 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v270 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v273 = lt64(add64(v269, v270), v268);
		v274 = and_r(v78, v273);
		v275 = bic_r(v78, v273);
		v276 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v277 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v279 = bsl_w(v275, v268, add64(v276, v277));
		v280 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v282 = lt64(v280, v279);
		v283 = and_r(v78, v282);
		v284 = bic_r(v78, v282);
		v285 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v286 = bsl_w(v284, v279, v285);
		v287 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v288 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v291 = lt64(add64(v287, v288), v286);
		v292 = and_r(v78, v291);
		v293 = bic_r(v78, v291);
		v294 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v295 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v297 = bsl_w(v293, v286, add64(v294, v295));
		v298 = fla(cx.fp as u64 + 3312, 248);
		{ let i = words2(iota(0)); stj_u64(v78, v297, |j| (((cx.fp as u64 + 3312)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v78, 248);
		return ;
	} else {
		return ;
	}
}

/// `wv_step`, called.
pub(super) unsafe fn ib74899e5b7bf94cf(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v39: bool;
	let mut v42: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v37: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v49: bool;
	let mut v52: bool;
	let mut v55: bool;
	'b3: {
		v2 = k;
		v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = v17.wrapping_add(48u32);
		v23 = (0u32 < a2);
		if v23 {
			v39 = (0u32 < v21);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v23;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v25, v26) = (v22, 0u32);
			'l6: loop {
				v30 = (((a0.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v34 = v25.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v30))));
				v35 = any(&v2);
				if v35 {
					v46 = v26.wrapping_add(1u32);
					if v35 {
						'b14: {
							v49 = (v46 < a2);
							if v49 {
								v52 = (v46 < v21);
								v55 = v52;
								break 'b14;
							} else {
								v55 = v49;
								break 'b14;
							}
						}
						if v55 {
							(v25, v26) = (v34, v46);
							continue 'l6;
						} else {
							v37 = v34;
							break 'b7;
						}
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = v22;
			break 'b7;
		}
	}
	return v37;
}

/// `wv_rhead`, called.
pub(super) unsafe fn ib78626ddcbee4117(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v12: u32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v16 = (l64(a0)[first(&v0)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(184u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
				v32 = cne_r(v30, splat(4294967295u32 as u32));
				v33 = and_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v40 = lda_u64(v22, v33);
					v46 = lda_u32(add64(v40, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v33);
					(v49, v50) = (v33, v46);
					break 'b6;
				} else {
					(v49, v50) = (v5, splat(v12 as u32));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(208u64 as u64));
					v55 = fla(cx.fp as u64 + 10240, 48);
					cpy(at((cx.fp as u64 + 10240), iota(0), 48), l64(v54), &v51, 48);
					v57 = fla(cx.fp as u64 + 10272, 48);
					v58 = ld_u32(((cx.fp as u64 + 10272)) as *const u8, iota(0), 48);
					v59 = cle_r(v58, splat(1u32 as u32));
					v60 = v59;
					v61 = bic_r(v51, v60);
					v62 = fla(cx.fp as u64 + 10276, 48);
					v63 = ld_u32(((cx.fp as u64 + 10276)) as *const u8, iota(0), 48);
					v67 = ceq_r(orr_r(v59, ceq_r(v63, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v68 = and_r(v51, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(v22, v68);
						v78 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v68);
						v79 = bsl_r(v68, v78, v50);
						v80 = orr_r(v49, v68);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v49, v50);
						break 'b11;
					}
				}
				v85 = bic_r(v51, v83);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v22, v85);
					v89 = if0ea3b71e3914ba4(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v85, v88, a1, a2, a3);
					v90 = bsl_r(v85, v89, v84);
					v38 = v90;
					break 'b5;
				} else {
					v38 = v84;
					break 'b5;
				}
			} else {
				v38 = v50;
				break 'b5;
			}
		} else {
			v36 = i347be1b3fd0917c3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1, a2, a3);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}


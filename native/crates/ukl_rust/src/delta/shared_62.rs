//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_passes_items`'s chunk of every lane.
pub(super) unsafe fn ia8e5cd0b5cd9aff4(cx: Cx) {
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
	i4b4bd69d6481eb37(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_hash_inner`, called.
pub(super) unsafe fn ia9261c6f39683cf9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v128: u32;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v183: u32;
	let mut v184: R<4>;
	let mut v199: R<2>;
	let mut v202: u32;
	let mut v207: u32;
	let mut v209: R<2>;
	let mut v214: R<4>;
	let mut v216: u64;
	let mut v218: R<2>;
	let mut v220: u32;
	let mut v227: u32;
	let mut v235: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64 + 7936);
	v67 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64 + 40448);
	{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v67 as u64) as *mut u8, 176); }
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v66 as u64) as *mut u8, 176); }
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v7, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v7, v111);
		v113 = bic_r(v7, v112);
		v114 = any(&v113);
		if v114 {
			v125 = fla(cx.fp as u64 + 23808, 176);
			cpy(at((cx.fp as u64 + 23808), iota(0), 176), [(v66 as u64); 8], &v113, 176);
			v128 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v129 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v113, v125, splat(v128 as u32));
			v130 = (((v83 as u64)) as *const u64).read_unaligned();
			v132 = add64(v129, splat64(((v130 as u64)) as u64));
			v134 = lda_u32(add64(v132, splat64(336u64 as u64)), v113);
			v136 = lda_u32(add64(v132, splat64(332u64 as u64)), v113);
			v138 = clt_r(v134, v136);
			v139 = bic_r(v113, v138);
			v142 = cge_r(v94, bsl_r(v139, v136, v134));
			v143 = and_r(v113, v142);
			v144 = orr_r(v112, v143);
			v145 = bic_r(v113, v144);
			v146 = any(&v145);
			if v146 {
				v149 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v145, v132, v94, splat(0u32 as u32));
				v151 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v145, v66, (lo::<2, 4>(v149)));
				v152 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v145, v132, v94, splat(1u32 as u32));
				v153 = lo::<2, 4>(v152);
				v154 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v145, v132, v94, splat(2u32 as u32));
				v155 = lo::<2, 4>(v154);
				v156 = fla(cx.fp as u64 + 20992, 32);
				zro(at((cx.fp as u64 + 20992), iota(0), 32), &v145, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(1779033703u32 as u32), |j| (((cx.fp as u64 + 20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v159 = fla(cx.fp as u64 + 20996, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(3144134277u32 as u32), |j| (((cx.fp as u64 + 20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v161 = fla(cx.fp as u64 + 21000, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(1013904242u32 as u32), |j| (((cx.fp as u64 + 21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v163 = fla(cx.fp as u64 + 21004, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(2773480762u32 as u32), |j| (((cx.fp as u64 + 21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v165 = fla(cx.fp as u64 + 21008, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(1359893119u32 as u32), |j| (((cx.fp as u64 + 21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v167 = fla(cx.fp as u64 + 21012, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(2600822924u32 as u32), |j| (((cx.fp as u64 + 21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v169 = fla(cx.fp as u64 + 21016, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(528734635u32 as u32), |j| (((cx.fp as u64 + 21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v171 = fla(cx.fp as u64 + 21020, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(1541459225u32 as u32), |j| (((cx.fp as u64 + 21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v175 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v155, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v178, v179) = (v145, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v180 = any(&v178);
						if v180 {
							v187 = clt_r(v179, v175);
							v188 = and_r(v178, v187);
							v189 = any(&v188);
							if v189 {
								v192 = (words2(v179)[first(&v188)] as u32);
								i483c67b270f6ccc2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v188, v156, v151, v153, v155, v192);
								v194 = bic_r(v188, v144);
								v195 = any(&v194);
								if v195 {
									v199 = bsl_r(v194, add_r(v179, splat(1u32 as u32)), v179);
									(v178, v179) = (v194, v199);
									continue 'l13;
								} else {
									break 'b18;
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					v183 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v184 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v145, v66, splat(v183 as u32));
					if v146 {
						v202 = 0u32;
						'l23: loop {
							'b27: {
								if v146 {
									v207 = 0u32;
									'l26: loop {
										v209 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v94));
										v214 = add64(v184, cat_w(add_r(add_r(v209, splat(4u32.wrapping_mul(v202) as u32)), splat(v207 as u32)), R([vdupq_n_u32(0); 2])));
										v216 = ((v202 as u64)).wrapping_mul(4u64);
										v218 = ld_u32(((cx.fp as u64 + 20992).wrapping_add((v216 as u64))) as *const u8, iota(0), 32);
										v220 = 24u32.wrapping_sub(8u32.wrapping_mul(v207));
										sta_u8(v214, v145, and_r(R(core::array::from_fn(|r| vshlq_u32(v218.0[r], vdupq_n_s32(-(((v220 as u32) % 32) as i32))))), splat(0xff)));
										if v146 {
											v227 = v207.wrapping_add(1u32);
											if v146 {
												if ((v227 < 4u32)) {
													v207 = v227;
													continue 'l26;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							}
							if v146 {
								v235 = v202.wrapping_add(1u32);
								if v146 {
									if ((v235 < 8u32)) {
										v202 = v235;
										continue 'l23;
									} else {
										return ;
									}
								} else {
									return ;
								}
							} else {
								return ;
							}
						}
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_claim_inner`, called.
pub(super) unsafe fn ia9336a354d592923(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v17: R<2>;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v132: R<2>;
	let mut v135: u32;
	let mut v136: R<4>;
	let mut v138: u32;
	let mut v139: R<4>;
	let mut v141: u32;
	let mut v142: R<4>;
	let mut v144: u32;
	let mut v145: R<4>;
	let mut v147: u32;
	let mut v148: R<4>;
	let mut v150: u32;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v188: u32;
	let mut v189: R<4>;
	let mut v191: u32;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: u64;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v207: R<4>;
	let mut v211: u64;
	let mut v215: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v247: R<4>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v302: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v313: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<2>;
	let mut v293: R<2>;
	let mut v338: R<4>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v347: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v458: R<2>;
	let mut v357: R<2>;
	let mut v358: R<4>;
	let mut v359: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v368: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v378: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v456: R<2>;
	let mut v410: R<4>;
	let mut v412: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v416: R<2>;
	let mut v421: R<2>;
	let mut v422: R<4>;
	let mut v424: R<2>;
	let mut v426: R<4>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	v17 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 2]);
	v61 = false;
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64 + 7936);
	v76 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64 + 50176);
	{ let f = [(v78 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v76 as u64) as *mut u8, 176); }
	{ let f = [(v76 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v75 as u64) as *mut u8, 176); }
	v81 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v103 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v108 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v103, splat(v108 as u32));
			v110 = v109;
			v111 = bic_r(v17, v110);
			v112 = any(&v111);
			if v112 {
				'b8: {
					v115 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v116 = (v115 != 0u32);
					if v116 {
						v131 = splat(if v116 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v127 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v129 = bsl_r(v111, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
						v131 = v129;
						break 'b8;
					}
				}
				v132 = bsl_r(v111, v131, v109);
				v119 = v132;
				break 'b7;
			} else {
				v119 = v109;
				break 'b7;
			}
		}
		v120 = v119;
		v121 = and_r(v17, v120);
		v122 = bic_r(v17, v121);
		v123 = any(&v122);
		if v123 {
			v135 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v136 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, splat(v135 as u32));
			v138 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v139 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, splat(v138 as u32));
			v141 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, splat(v141 as u32));
			v144 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, splat(v144 as u32));
			v147 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v148 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, splat(v147 as u32));
			v150 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v151 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, splat(v150 as u32));
			v152 = add64(v148, splat64(324u64 as u64));
			v153 = lda_u32(v152, v122);
			v160 = lda_u32(add64(v148, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v153, v103), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v122);
			v163 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v164 = and_r(v122, v163);
			v165 = orr_r(v121, v164);
			v166 = bic_r(v122, v165);
			v167 = any(&v166);
			if v167 {
				'b15: {
					v170 = (((v92 as u64)) as *const u32).read_unaligned();
					v172 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v173 = i48c8abaeefbf47be(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v145, v148, v103, v170);
					v174 = lda_u32(v152, v166);
					v181 = lda_u32(add64(v148, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v174, v103), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v166);
					v182 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v181, splat(v170 as u32));
					v184 = lda_u32(add64(v151, splat64(320u64 as u64)), v166);
					v185 = sub_r(v184, splat(1u32 as u32));
					v186 = fla(cx.fp as u64 + 22784, 48);
					v188 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v189 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, splat(v188 as u32));
					v191 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v192 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, splat(v191 as u32));
					v193 = fla(cx.fp as u64 + 24320, 48);
					v194 = (l64(v189)[first(&v166)] as u64);
					v196 = eq64(v189, splat64(v194 as u64));
					v197 = bic_r(v166, v196);
					v198 = (l64(v192)[first(&v166)] as u64);
					v200 = eq64(v192, splat64(v198 as u64));
					v201 = bic_r(v166, v200);
					v202 = orr_r(v197, v201);
					v203 = any(&v202);
					if v203 {
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, v189, v192, 5u32, v172, 2u32);
						v207 = fla(cx.fp as u64 + 36352, 48);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 36352), iota(0), 48), &v166, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, v194, v198, 5u32, v172, 2u32);
						v211 = (cx.fp as u64 + 36352);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v211 as u64); 8], &v166, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v166, 48);
				v215 = lda_u32(v152, v166);
				v222 = lda_u32(add64(v148, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v215, v103), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v166);
				v223 = v222;
				v224 = i31a6af4c42edf975(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v145, v148, v103, v170);
				v225 = cne_r(v224, splat(4294967295u32 as u32));
				v226 = ide8a717e51fd6be6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v145, v148, v103, v170, v172);
				v227 = ifc4b11c16faa7602(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v75 as u64), v136, v139, v142, v145, v186, v148, v103, v182, v226);
				v228 = and_r(v227, v185);
				(v230, v231, v232, v233, v234, v235) = (v166, splat(0u32 as u32), v228, splat(v47 as u32), splat(if false { u32::MAX } else { 0 }), v49);
				'l16: loop {
					'b21: {
						v236 = any(&v230);
						if v236 {
							v242 = cle_r(v231, v185);
							v243 = and_r(v230, v242);
							v244 = any(&v243);
							if v244 {
								'b26: {
									v247 = add64(v151, splat64(384u64 as u64));
									v250 = add64(v247, cat_w(mul_r(splat(16u32 as u32), v232), R([vdupq_n_u32(0); 2])));
									v251 = { let a = l64(v250); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v243); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v252 = bsl_r(v243, v251, v233);
									v254 = ceq_r(v252, splat(0u32 as u32));
									v255 = and_r(v243, v254);
									v256 = any(&v255);
									if v256 {
										v260 = { let a = l64(v250); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v103, splat(1u32 as u32))); let b = bits(&v255); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
										v261 = bsl_r(v255, v260, v252);
										v264 = v261;
										break 'b26;
									} else {
										v264 = v252;
										break 'b26;
									}
								}
								'b32: {
									v266 = ceq_r(v264, splat(0u32 as u32));
									v267 = and_r(v243, v266);
									v268 = bsl_r(v267, splat(if true { u32::MAX } else { 0 }), v234);
									v269 = orr_r(v235, v267);
									v270 = bic_r(v243, v269);
									v271 = bic_r(v270, v165);
									v272 = any(&v271);
									if v272 {
										v275 = i66769ba0123af6fb(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v271, splat64(v75 as u64), v136, v139, v142, v145, v186, v148, v103, v182, v226, sub_r(v264, splat(1u32 as u32)), v170, v172);
										v276 = v275;
										v277 = and_r(v271, v276);
										v278 = orr_r(v269, v277);
										v279 = bic_r(v271, v278);
										v280 = bic_r(v279, v165);
										v283 = bsl_r(v280, and_r(add_r(v232, splat(1u32 as u32)), v185), v232);
										(v286, v287) = (v278, v283);
										break 'b32;
									} else {
										(v286, v287) = (v269, v232);
										break 'b32;
									}
								}
								v288 = bic_r(v243, v286);
								v289 = bic_r(v288, v165);
								v290 = any(&v289);
								if v290 {
									v293 = bsl_r(v289, add_r(v231, splat(1u32 as u32)), v231);
									(v230, v231, v232, v233, v234, v235) = (v289, v293, v287, v252, v268, v286);
									continue 'l16;
								} else {
									(v238, v239) = (v287, v268);
									break 'b21;
								}
							} else {
								(v238, v239) = (v232, v234);
								break 'b21;
							}
						} else {
							(v238, v239) = (v232, v234);
							break 'b21;
						}
					}
					if v167 {
						'b31: {
							v296 = v225;
							v297 = and_r(v166, v296);
							v298 = bic_r(v166, v296);
							v299 = any(&v297);
							if v299 {
								v302 = add64(v151, splat64(384u64 as u64));
								v307 = add64(v302, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v238), splat(1u32 as u32))), R([vdupq_n_u32(0); 2])));
								{ let a = l64(v307); let xs = words2(v223); let ys = [0; 8]; let b = bits(&v297); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v312 = v239;
								break 'b31;
							} else {
								v312 = splat(if v61 { u32::MAX } else { 0 });
								break 'b31;
							}
						}
						'b39: {
							v313 = any(&v298);
							if v313 {
								'b40: {
									v315 = and_r(v226, splat(2147483647u32 as u32));
									v317 = add_r(splat(v172.wrapping_mul(8u32) as u32), v315);
									v319 = lda_u32(add64(v145, splat64(324u64 as u64)), v298);
									v325 = lda_u32(add64(v145, cat_w(add_r(add_r(v319, mul_r(splat(128u32 as u32), v317)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v298);
									v326 = cne_r(v325, splat(0u32 as u32));
									v327 = v326;
									v328 = and_r(v298, v327);
									v329 = any(&v328);
									if v329 {
										v338 = add64(v151, splat64(384u64 as u64));
										v343 = add64(v338, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v238), splat(2u32 as u32))), R([vdupq_n_u32(0); 2])));
										v344 = i5f6ea726782a1f48(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v328, splat64(v75 as u64), v136, v145, v186, v148, v103);
										{ let a = l64(v343); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v344)))); let ys = [0; 8]; let b = bits(&v328); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v351 = ceq_r(v239, R([vdupq_n_u32(0); 2]));
								v352 = and_r(v298, v351);
								v353 = bic_r(v298, v351);
								v354 = bsl_r(v352, splat(if false { u32::MAX } else { 0 }), v312);
								v355 = any(&v353);
								if v355 {
									'b49: {
										v357 = and_r(v353, v327);
										v358 = fla(cx.fp as u64 + 22816, 48);
										v359 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
										v362 = and_r(v326, cne_r(v359, splat(0u32 as u32)));
										v363 = and_r(v353, v362);
										v364 = bic_r(v353, v362);
										v365 = any(&v363);
										if v365 {
											'b50: {
												v368 = fla(cx.fp as u64 + 27904, 128);
												v369 = i5c1831ce47a4c73f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v363, splat64(v75 as u64), v136, v139, v142, v145, v186, v148, v103, v182, v368);
												v370 = idf809ad8e639cc0e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v363, splat64(v75 as u64), v145, v186, v315, v368, v369);
												v371 = cne_r(v173, splat(4294967295u32 as u32));
												v372 = v371;
												v373 = and_r(v363, v372);
												v374 = any(&v373);
												if v374 {
													v380 = i357774e64467366d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v373, splat64(v75 as u64), v136, v139, v142, v145, v186, v148, v103, v182, v173);
													v382 = bsl_r(v373, cne_r(v380, splat(4294967295u32 as u32)), v371);
													v385 = v382;
													break 'b50;
												} else {
													v385 = v371;
													break 'b50;
												}
											}
											v387 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v223.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v388 = and_r(v363, v387);
											v389 = bic_r(v363, v387);
											v390 = ceq_r(v370, splat(0u32 as u32));
											v392 = bsl_r(v388, and_r(v390, v385), v354);
											v393 = any(&v389);
											if v393 {
												v395 = v390;
												v396 = and_r(v389, v395);
												v397 = bic_r(v389, v395);
												v399 = bsl_r(v396, ceq_r(v385, R([vdupq_n_u32(0); 2])), v392);
												v400 = any(&v397);
												if v400 {
													'b62: {
														v404 = ceq_r(and_r(v370, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v405 = v404;
														v406 = and_r(v397, v405);
														v407 = any(&v406);
														if v407 {
															v410 = fla(cx.fp as u64 + 33280, 176);
															cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v75 as u64); 8], &v406, 176);
															v412 = fla(cx.fp as u64 + 38912, 48);
															cpy(at((cx.fp as u64 + 38912), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v406, 48);
															v414 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
															v415 = fla(cx.fp as u64 + 38936, 48);
															v416 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
															v421 = lda_u32(add64(v414, mul64(cat_w(add_r(v416, v315), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v406);
															v422 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v406, v410, v421);
															v424 = sub_r(and_r(v370, splat(268435455u32 as u32)), splat(1u32 as u32));
															v426 = lda_u64(add64(v422, splat64(600u64 as u64)), v406);
															v432 = lda_u32(add64(v422, add64(v426, cat_w(mul_r(splat(4u32 as u32), v424), R([vdupq_n_u32(0); 2])))), v406);
															v434 = bsl_r(v406, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v432.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v404);
															v437 = v434;
															break 'b62;
														} else {
															v437 = v404;
															break 'b62;
														}
													}
													v438 = bsl_r(v397, v437, v399);
													v377 = v438;
													break 'b49;
												} else {
													v377 = v399;
													break 'b49;
												}
											} else {
												v377 = v392;
												break 'b49;
											}
										} else {
											v377 = v354;
											break 'b49;
										}
									}
									v378 = any(&v364);
									if v378 {
										'b59: {
											v440 = ceq_r(v173, splat(4294967295u32 as u32));
											v441 = v440;
											v442 = bic_r(v364, v441);
											v443 = any(&v442);
											if v443 {
												v446 = i357774e64467366d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v442, splat64(v75 as u64), v136, v139, v142, v145, v186, v148, v103, v182, v173);
												v447 = cne_r(v446, splat(4294967295u32 as u32));
												v448 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v223.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v449 = and_r(v447, splat(1));
												v452 = bsl_r(v442, ceq_r(v449, and_r(v448, splat(1))), v440);
												v455 = v452;
												break 'b59;
											} else {
												v455 = v440;
												break 'b59;
											}
										}
										v456 = bsl_r(v364, v455, v377);
										v332 = v456;
										break 'b39;
									} else {
										v332 = v377;
										break 'b39;
									}
								} else {
									v332 = v354;
									break 'b39;
								}
							} else {
								v332 = v312;
								break 'b39;
							}
						}
						v334 = ceq_r(v332, R([vdupq_n_u32(0); 2]));
						v335 = and_r(v166, v334);
						v336 = any(&v335);
						if v336 {
							v458 = lda_u32(v152, v335);
							sta_u32(add64(v148, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v458, v103), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v335, splat(1879048191u32 as u32));
							return ;
						} else {
							return ;
						}
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_scan_inner`, called.
pub(super) unsafe fn ia94070441233a7ea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v197: R<2>;
	let mut v202: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v206: R<2>;
	let mut v207: u32;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: u64;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v255: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v307: bool;
	let mut v270: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v343: R<2>;
	let mut v298: R<2>;
	let mut v302: R<2>;
	v13 = k;
	v58 = (l64(a3)[first(&v13)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v13, v60);
	v62 = any(&v61);
	if v62 {
		v64 = (cx.fp as u64 + 7936);
		v65 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v67 = (cx.fp as u64 + 42496);
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
		v70 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v13, v72);
		v74 = bic_r(v13, v73);
		v75 = any(&v74);
		if v75 {
			'b7: {
				v79 = (words2(v70)[first(&v74)] as u32);
				v80 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v74, a5, a3, v79);
				v82 = lda_u32(add64(a3, splat64(12u64 as u64)), v74);
				v87 = bsl_w(v74, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v70, v82), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v89 = lda_u32(add64(a3, splat64(16u64 as u64)), v74);
				v93 = bsl_w(v74, add64(splat64(a2 as u64), cat_w(mul_r(v70, v89), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v99 = mul64(cat_w(mul_r(v70, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v101 = bsl_w(v74, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v74, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v80), splat(8u32 as u32)), a28);
				v107 = lda_u32(a3, v74);
				v112 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(0u32 as u32), v107), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v74);
				v113 = cge_r(v106, v112);
				v114 = v113;
				v115 = bic_r(v74, v114);
				v116 = any(&v115);
				if v116 {
					v120 = lda_u32(add64(v103, splat64(360u64 as u64)), v115);
					v121 = cne_r(v120, splat(0u32 as u32));
					v122 = v121;
					v123 = bic_r(v115, v122);
					v125 = lda_u32(add64(v103, splat64(364u64 as u64)), v123);
					v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v113);
					v131 = v128;
					break 'b7;
				} else {
					v131 = v113;
					break 'b7;
				}
			}
			v132 = v131;
			v133 = and_r(v74, v132);
			v134 = orr_r(v73, v133);
			v135 = bic_r(v74, v134);
			v136 = any(&v135);
			if v136 {
				v139 = lda_u32(add64(v87, splat64(40u64 as u64)), v135);
				v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v64, v139);
				v141 = ib103b0be437e7320(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, splat64(v64 as u64), v93);
				(v144, v145, v146, v147, v148, v149) = (v135, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v150 = any(&v144);
						if v150 {
							v158 = clt_r(v145, v141);
							v159 = and_r(v144, v158);
							v160 = any(&v159);
							if v160 {
								v164 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v145));
								v168 = lda_u32(add64(v140, cat_w(add_r(v164, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v159);
								v172 = lda_u32(add64(v140, cat_w(add_r(v164, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v159);
								v174 = bsl_r(v159, add_r(v146, v168), v146);
								v177 = lda_u32(add64(v140, cat_w(v164, R([vdupq_n_u32(0); 2]))), v159);
								v180 = bsl_r(v159, add_r(v147, mul_r(v168, v177)), v147);
								v181 = cgt_r(v168, splat(0u32 as u32));
								v182 = and_r(v172, splat(65535u32 as u32));
								v185 = and_r(v181, cgt_r(v182, v148));
								v186 = and_r(v159, v185);
								v187 = bsl_r(v186, v182, v148);
								v191 = bsl_r(v159, add_r(v149, mul_r(v168, R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))), v149);
								v192 = bic_r(v159, v134);
								v193 = any(&v192);
								if v193 {
									v197 = bsl_r(v192, add_r(v145, splat(1u32 as u32)), v145);
									(v144, v145, v146, v147, v148, v149) = (v192, v197, v174, v180, v187, v191);
									continue 'l10;
								} else {
									(v152, v153, v154, v155) = (v191, v174, v180, v187);
									break 'b15;
								}
							} else {
								(v152, v153, v154, v155) = (v149, v146, v147, v148);
								break 'b15;
							}
						} else {
							(v152, v153, v154, v155) = (v149, v146, v147, v148);
							break 'b15;
						}
					}
					(v200, v201) = (v135, splat(16u32 as u32));
					'l18: loop {
						'b23: {
							v202 = any(&v200);
							if v202 {
								v230 = clt_r(v201, mul_r(splat(2u32 as u32), v152));
								v231 = and_r(v200, v230);
								v232 = any(&v231);
								if v232 {
									v236 = bsl_r(v231, mul_r(v201, splat(2u32 as u32)), v201);
									v237 = bic_r(v231, v134);
									(v200, v201) = (v237, v236);
									continue 'l18;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
						v206 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v141)), splat(7u32 as u32));
						v207 = (!7u32);
						v208 = and_r(v206, splat(v207 as u32));
						v210 = add_r(v208, mul_r(splat(8u32 as u32), v201));
						v211 = mul_r(splat(4u32 as u32), v153);
						v212 = add_r(v210, v211);
						v215 = and_r(add_r(add_r(v212, v211), splat(7u32 as u32)), splat(v207 as u32));
						v217 = add_r(v215, mul_r(splat(4u32 as u32), v154));
						v218 = cat_w(v217, R([vdupq_n_u32(0); 2]));
						v219 = (l64(v103)[first(&v135)] as u64);
						v220 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v219, 10u32, v218);
						v222 = ceq_r(v220, R([vdupq_n_u32(0); 2]));
						v223 = and_r(v135, v222);
						v224 = orr_r(v134, v223);
						v225 = bic_r(v135, v224);
						v226 = any(&v225);
						if v226 {
							(v242, v243, v244, v245) = (v225, splat(0u32 as u32), splat(0u32 as u32), v215);
							'l26: loop {
								'b31: {
									v246 = any(&v242);
									if v246 {
										v249 = clt_r(v243, v141);
										v250 = and_r(v242, v249);
										v251 = any(&v250);
										if v251 {
											v255 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v243));
											v257 = add64(v140, cat_w(v255, R([vdupq_n_u32(0); 2])));
											v258 = lda_u32(v257, v250);
											v262 = lda_u32(add64(v140, cat_w(add_r(v255, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v250);
											sta_u32(v257, v250, v244);
											(v266, v267, v268, v269) = (v250, splat(0u32 as u32), v244, v245);
											'l32: loop {
												'b42: {
													v270 = any(&v266);
													if v270 {
														v278 = clt_r(v267, v262);
														v279 = and_r(v266, v278);
														v280 = any(&v279);
														if v280 {
															sta_u32(add64(v140, cat_w(add_r(v210, mul_r(splat(4u32 as u32), v268)), R([vdupq_n_u32(0); 2]))), v279, v269);
															v289 = bsl_r(v279, add_r(v268, splat(1u32 as u32)), v268);
															v292 = bsl_r(v279, add_r(v269, mul_r(splat(4u32 as u32), v258)), v269);
															v293 = bic_r(v279, v224);
															v294 = any(&v293);
															if v294 {
																v298 = bsl_r(v293, add_r(v267, splat(1u32 as u32)), v267);
																(v266, v267, v268, v269) = (v293, v298, v289, v292);
																continue 'l32;
															} else {
																(v272, v273) = (v289, v292);
																break 'b42;
															}
														} else {
															(v272, v273) = (v268, v269);
															break 'b42;
														}
													} else {
														(v272, v273) = (v268, v269);
														break 'b42;
													}
												}
												v274 = bic_r(v250, v224);
												v275 = any(&v274);
												if v275 {
													v302 = bsl_r(v274, add_r(v243, splat(1u32 as u32)), v243);
													(v242, v243, v244, v245) = (v274, v302, v272, v273);
													continue 'l26;
												} else {
													(v305, v306) = (v225, splat(0u32 as u32));
													break 'b31;
												}
											}
										} else {
											(v305, v306) = (v225, splat(0u32 as u32));
											break 'b31;
										}
									} else {
										(v305, v306) = (v225, splat(0u32 as u32));
										break 'b31;
									}
								}
								'l31: loop {
									'b39: {
										v307 = any(&v305);
										if v307 {
											v328 = clt_r(v306, mul_r(splat(2u32 as u32), v201));
											v329 = and_r(v305, v328);
											v330 = any(&v329);
											if v330 {
												sta_u32(add64(v140, cat_w(add_r(v208, mul_r(splat(4u32 as u32), v306)), R([vdupq_n_u32(0); 2]))), v329, splat(0u32 as u32));
												v338 = bic_r(v329, v224);
												v339 = any(&v338);
												if v339 {
													v343 = bsl_r(v338, add_r(v306, splat(1u32 as u32)), v306);
													(v305, v306) = (v338, v343);
													continue 'l31;
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									}
									sta_u32(add64(v140, splat64(448u64 as u64)), v225, v141);
									sta_u32(add64(v140, splat64(452u64 as u64)), v225, v153);
									sta_u32(add64(v140, splat64(456u64 as u64)), v225, v155);
									sta_u32(add64(v140, splat64(480u64 as u64)), v225, v201);
									sta_u32(add64(v140, splat64(484u64 as u64)), v225, v208);
									sta_u32(add64(v140, splat64(488u64 as u64)), v225, v210);
									sta_u32(add64(v140, splat64(504u64 as u64)), v225, v212);
									sta_u32(add64(v140, splat64(492u64 as u64)), v225, v217);
									return ;
								}
							}
						} else {
							return ;
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i974682130a0d87df(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v58, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `layer_of`, called.
pub(super) unsafe fn ia986bba64b979f88(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v30 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla(cx.fp as u64 + 6216, 80);
		v32 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v32 as u64), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla(cx.fp as u64 + 6208, 80);
			{ let i = words2(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 6144, 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 6152, 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 6160, 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla(cx.fp as u64 + 6196, 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words2(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla(cx.fp as u64 + 6188, 80);
			v67 = ld_u32(((cx.fp as u64 + 6196)) as *const u8, iota(0), 80);
			v68 = i5c89057480834200(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words2(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla(cx.fp as u64 + 6192, 80);
			v71 = ld_u32(((cx.fp as u64 + 6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words2(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla(cx.fp as u64 + 6200, 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words2(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla(cx.fp as u64 + 6204, 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words2(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla(cx.fp as u64 + 6168, 80);
			{ let i = words2(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla(cx.fp as u64 + 6176, 80);
			{ let i = words2(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla(cx.fp as u64 + 6184, 80);
			{ let i = words2(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla(cx.fp as u64 + 8704, 80);
			cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla(cx.fp as u64 + 6208, 80);
		{ let i = words2(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla(cx.fp as u64 + 6144, 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 6152, 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla(cx.fp as u64 + 6160, 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla(cx.fp as u64 + 6188, 80);
		v126 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla(cx.fp as u64 + 6184, 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla(cx.fp as u64 + 6176, 80);
		v135 = ld_u32(((cx.fp as u64 + 6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words2(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla(cx.fp as u64 + 6192, 80);
		v152 = i6336cf74805ee103(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words2(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla(cx.fp as u64 + 6196, 80);
		v155 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words2(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla(cx.fp as u64 + 6200, 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words2(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla(cx.fp as u64 + 6204, 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_stmts_items_n`, called.
pub(super) unsafe fn ia9a19ff192e8c793(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v14: u64;
	let mut v16: R<4>;
	let mut v18: u32;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v29: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v12 as u32));
	v14 = (((a2 as u64)) as *const u64).read_unaligned();
	v16 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, splat(((v14 as u32)) as u32));
	v18 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v19 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v18 as u32));
	v21 = lda_u64(add64(v16, splat64(328u64 as u64)), v4);
	v22 = lo::<2, 4>(v21);
	(v24, v25, v26) = (v4, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v37 = clt_r(v25, v22);
				v38 = and_r(v24, v37);
				v39 = any(&v38);
				if v39 {
					v46 = lda_u32(add64(v13, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v25)), R([vdupq_n_u32(0); 2]))), v38);
					v48 = bsl_r(v38, add_r(v26, v46), v26);
					if v39 {
						v52 = bsl_r(v38, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v38, v52, v48);
						continue 'l1;
					} else {
						v29 = v48;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		sta_u32(add64(v13, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v22)), R([vdupq_n_u32(0); 2]))), v4, v29);
		return v22;
	}
}

/// `consolidate_xpasses_inner`, called.
pub(super) unsafe fn ia9b25624857e59e3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: R<4>;
	let mut v136: R<4>;
	let mut v140: u32;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: u32;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v215: u32;
	let mut v219: bool;
	let mut v221: R<4>;
	let mut v222: u64;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: u64;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v235: R<4>;
	let mut v239: R<4>;
	let mut v242: R<4>;
	let mut v243: u64;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: u64;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v256: R<4>;
	let mut v260: u64;
	let mut v263: R<4>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v270: bool;
	let mut v273: R<4>;
	let mut v277: R<4>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v284: R<4>;
	let mut v288: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 100352);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v66, v69, true);
				v114 = fla(cx.fp as u64 + 102912, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102912), iota(0), 208), &v99, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, splat(v119 as u32));
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v124 = (l64(v120)[first(&v99)] as u64);
				v126 = eq64(v120, splat64(v124 as u64));
				v127 = bic_r(v99, v126);
				v128 = any(&v127);
				if v128 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v120, v122);
					v132 = fla(cx.fp as u64 + 86528, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v124, v122);
					v136 = fla(cx.fp as u64 + 86528, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v99, 64);
				v140 = (((v118 as u64)) as *const u32).read_unaligned();
				v141 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, splat(v140 as u32));
				v142 = fla(cx.fp as u64 + 37632, 104);
				v144 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, splat(v144 as u32));
				v146 = fla(cx.fp as u64 + 83456, 64);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v148 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v150 = lda_u32(add64(v148, splat64(4u64 as u64)), v99);
				v151 = fla(cx.fp as u64 + 40960, 104);
				v152 = (l64(v145)[first(&v99)] as u64);
				v154 = eq64(v145, splat64(v152 as u64));
				v155 = bic_r(v99, v154);
				v156 = (l64(v111)[first(&v99)] as u64);
				v158 = eq64(v111, splat64(v156 as u64));
				v159 = bic_r(v99, v158);
				v160 = orr_r(v155, v159);
				v161 = any(&v160);
				if v161 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v145, v111, v150);
					v164 = fla(cx.fp as u64 + 109056, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v152, v156, v150);
					v168 = fla(cx.fp as u64 + 109056, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v99, 104);
				v172 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v174 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v176 = lda_u32(add64(v174, splat64(0u64 as u64)), v99);
				v178 = lda_u32(add64(v172, splat64(24u64 as u64)), v99);
				v180 = clt_r(v178, v176);
				v181 = bic_r(v99, v180);
				v182 = bsl_r(v181, splat(0u32 as u32), v176);
				v184 = clt_r(v80, v182);
				v185 = and_r(v99, v184);
				v186 = bic_r(v99, v184);
				v187 = any(&v185);
				if v187 {
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v185, 64);
					v190 = fla(cx.fp as u64 + 85504, 16);
					v191 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u64(v185, v191, |j| (((cx.fp as u64 + 85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v193 = fla(cx.fp as u64 + 85512, 16);
					v194 = fla(cx.fp as u64 + 83480, 64);
					v195 = ld_u32(((cx.fp as u64 + 83480)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v185, v195, |j| (((cx.fp as u64 + 85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v197 = fla(cx.fp as u64 + 85516, 16);
					v198 = fla(cx.fp as u64 + 83500, 64);
					v199 = ld_u32(((cx.fp as u64 + 83500)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v185, v199, |j| (((cx.fp as u64 + 85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v201 = fla(cx.fp as u64 + 86016, 16);
					cpy(at((cx.fp as u64 + 86016), iota(0), 16), at((cx.fp as u64 + 85504), iota(0), 16), &v185, 16);
					v203 = fla(cx.fp as u64 + 44544, 16);
					cpy(at((cx.fp as u64 + 44544), iota(0), 16), at((cx.fp as u64 + 86016), iota(0), 16), &v185, 16);
					v205 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v206 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v207 = fla(cx.fp as u64 + 33296, 64);
					v208 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
					v209 = fla(cx.fp as u64 + 33300, 64);
					v210 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v185, 64);
					v212 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v214 = lda_u32(add64(v212, splat64(0u64 as u64)), v185);
					v215 = (((cx.fp as u64 + 33296).wrapping_add(first(&v185) as u64 * 64)) as *const u32).read_unaligned();
					i6404743ca0d5f071(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v185, v203, v205, 24u32, v206, v215, v210, v214, v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v219 = any(&v186);
			if v219 {
				'b24: {
					v221 = fla(cx.fp as u64 + 54016, 472);
					v222 = (l64(v111)[first(&v186)] as u64);
					v224 = eq64(v111, splat64(v222 as u64));
					v225 = bic_r(v186, v224);
					v226 = (l64(v141)[first(&v186)] as u64);
					v228 = eq64(v141, splat64(v226 as u64));
					v229 = bic_r(v186, v228);
					v230 = orr_r(v225, v229);
					v231 = any(&v230);
					if v231 {
						if46ed5f0e2adeca3(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v111, v141);
						v235 = fla(cx.fp as u64 + 120320, 472);
						cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v186, 472);
						break 'b24;
					} else {
						idd525446a970c8c7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v222, v226);
						v239 = fla(cx.fp as u64 + 120320, 472);
						cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v186, 472);
						break 'b24;
					}
				}
				'b27: {
					v242 = fla(cx.fp as u64 + 45056, 280);
					v243 = (l64(v142)[first(&v186)] as u64);
					v245 = eq64(v142, splat64(v243 as u64));
					v246 = bic_r(v186, v245);
					v247 = (l64(v221)[first(&v186)] as u64);
					v249 = eq64(v221, splat64(v247 as u64));
					v250 = bic_r(v186, v249);
					v251 = orr_r(v246, v250);
					v252 = orr_r(v251, v229);
					v253 = any(&v252);
					if v253 {
						id50502d03de48862(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v142, v221, v141);
						v256 = fla(cx.fp as u64 + 111104, 280);
						cpy(at((cx.fp as u64 + 45056), iota(0), 280), at((cx.fp as u64 + 111104), iota(0), 280), &v186, 280);
						break 'b27;
					} else {
						i23287b9cb206c9c0(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v243, v247, v226);
						v260 = (cx.fp as u64 + 111104);
						cpy(at((cx.fp as u64 + 45056), iota(0), 280), [(v260 as u64); 8], &v186, 280);
						break 'b27;
					}
				}
				'b30: {
					v263 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v264 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
					v265 = fla(cx.fp as u64 + 37656, 104);
					v266 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v267 = fla(cx.fp as u64 + 37660, 104);
					v268 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v269 = fla(cx.fp as u64 + 69120, 216);
					v270 = any(&v225);
					if v270 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v111);
						v273 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v186, 216);
						break 'b30;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v222);
						v277 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v186, 216);
						break 'b30;
					}
				}
				'b33: {
					v280 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
					v281 = fla(cx.fp as u64 + 76032, 216);
					if v270 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v111);
						v284 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v186, 216);
						break 'b33;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v222);
						v288 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v186, 216);
						break 'b33;
					}
				}
				v292 = ld_u32(((cx.fp as u64 + 76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v293 = add_r(v280, v292);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v186, 64);
				v295 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v297 = lda_u32(add64(v295, splat64(4u64 as u64)), v186);
				v298 = mul_r(v293, v297);
				i21053631894584e7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v242, v263, 32u32, v264, v266, v268, v298, sub_r(v80, v182));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_group`, called.
pub(super) unsafe fn ia9baab9a11c13eb3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v16: u32;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v29: R<4>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<2, 4>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 2])));
}

/// `consolidate_encplan_inner`, called.
pub(super) unsafe fn ia9bdc9665273d3cc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v135: u32;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v139: u32;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: R<4>;
	let mut v163: R<4>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: R<4>;
	let mut v190: R<4>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73216);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 208);
				v107 = fla(cx.fp as u64 + 26624, 208);
				i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v94, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v94, 208);
				v112 = fla(cx.fp as u64 + 33280, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v114 as u32));
				v116 = fla(cx.fp as u64 + 20172, 208);
				v117 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v118 = fla(cx.fp as u64 + 35328, 64);
				v119 = (l64(v115)[first(&v94)] as u64);
				v121 = eq64(v115, splat64(v119 as u64));
				v122 = bic_r(v94, v121);
				v123 = any(&v122);
				if v123 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
					v127 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v119, v117);
					v131 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v94, 64);
				v135 = (((v113 as u64)) as *const u32).read_unaligned();
				v136 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v135 as u32));
				v137 = fla(cx.fp as u64 + 37632, 104);
				v139 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v139 as u32));
				v141 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v94, 64);
				v143 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v94);
				v146 = fla(cx.fp as u64 + 40960, 104);
				v147 = (l64(v140)[first(&v94)] as u64);
				v149 = eq64(v140, splat64(v147 as u64));
				v150 = bic_r(v94, v149);
				v151 = (l64(v106)[first(&v94)] as u64);
				v153 = eq64(v106, splat64(v151 as u64));
				v154 = bic_r(v94, v153);
				v155 = orr_r(v150, v154);
				v156 = any(&v155);
				if v156 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v140, v106, v145);
					v159 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v147, v151, v145);
					v163 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v94, 104);
				v167 = fla(cx.fp as u64 + 44288, 352);
				v168 = (l64(v112)[first(&v94)] as u64);
				v170 = eq64(v112, splat64(v168 as u64));
				v171 = bic_r(v94, v170);
				v172 = orr_r(v154, v171);
				v173 = (l64(v136)[first(&v94)] as u64);
				v175 = eq64(v136, splat64(v173 as u64));
				v176 = bic_r(v94, v175);
				v177 = orr_r(v172, v176);
				v178 = (l64(v137)[first(&v94)] as u64);
				v180 = eq64(v137, splat64(v178 as u64));
				v181 = bic_r(v94, v180);
				v182 = orr_r(v177, v181);
				v183 = any(&v182);
				if v183 {
					i49e2acac8d7d632d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, v136, v137);
					v186 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				} else {
					ia08e4c7fea374b0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v151, v168, v173, v178);
					v190 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				}
			}
			i3036588c6628882a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v167, v173, v72);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_rows_at`, called.
pub(super) unsafe fn ia9f6d1a3993440b7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v19 = add_r(a1, splat(24u32 as u32));
			v22 = lda_u32(add64(a0, cat_w(v19, R([vdupq_n_u32(0); 2]))), v1);
			v24 = v22;
			v26 = and_r(v19, splat(((18446744073709551608u64 as u32)) as u32));
			v28 = add_r(v26, mul_r(v24, splat(8u32 as u32)));
			v31 = i6d111386b919ba5f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v28, splat(a3.wrapping_mul(776u32) as u32)), v18, a2);
			v35 = v31;
			break 'b3;
		} else {
			v33 = iaa7767e12afeefe0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, a3);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `i128_sub`, called.
pub(super) unsafe fn iaa1a8fc5fd27ffab(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: i64;
	let mut v11: i64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v23: u32;
	let mut v28: u64;
	'b3: {
		v0 = k;
		v6 = (((a0 as u64)) as *const u64).read_unaligned();
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v12 = (cx.fp as u64 + 1024);
		(((v12 as u64)) as *mut u64).write_unaligned(v6.wrapping_sub(v7));
		v15 = (cx.fp as u64 + 1032);
		v16 = (v9 as u64);
		v18 = v16.wrapping_sub(((v11 as u64)));
		if ((v6 < v7)) {
			v23 = 1u32;
			break 'b3;
		} else {
			v23 = 0u32;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i64).write_unaligned(((v18.wrapping_sub(((v23 as u64))) as i64)));
	v28 = (cx.fp as u64 + 1536);
	{ let f = [(v12 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v28 as u64) as *mut u8, 16); }
	return ;
}

/// `atom_is`, called.
pub(super) unsafe fn iaa2457fd258cd316(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: i32;
	let mut v27: i32;
	let mut v29: i32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v53: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v78: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v82: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = false;
		v17 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v21 = v17.wrapping_add(88u32);
		v24 = (((v21 & ((!0u32)))) as i32);
		v27 = (((v18.wrapping_add(((v21 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = v24.wrapping_add(v27.wrapping_mul((1i64 as i32)));
		v30 = (v29 as u32);
		v32 = ceq_r(a1, splat(0u32 as u32));
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = i78cffbd15f5a8ecb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, sub_r(a1, splat(1u32 as u32)));
			v38 = bsl_r(v33, v37, splat(0u32 as u32));
			v41 = v38;
			break 'b3;
		} else {
			v41 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v42 = i78cffbd15f5a8ecb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
	v43 = fla(cx.fp as u64 + 2304, 4);
	{ let i = words2(iota(0)); stj_u32(v2, splat(v20 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v46, v47, v48, v49, v50) = (v2, splat(v10 as u32), v41, splat(if v15 { u32::MAX } else { 0 }), v8);
	'l4: loop {
		'b9: {
			v51 = any(&v46);
			if v51 {
				v60 = fla(cx.fp as u64 + 2560, 4);
				v61 = i2325ca63eec86b1c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v46, splat64(a2 as u64), v43, v60);
				v62 = bsl_r(v46, v61, v47);
				v63 = cne_r(v61, splat(0u32 as u32));
				v66 = and_r(v63, cne_r(v62, splat(4294967295u32 as u32)));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					(v73, v74, v75, v76, v77) = (v67, splat(0u32 as u32), v48, v49, v50);
					'l10: loop {
						'b15: {
							v78 = any(&v73);
							if v78 {
								v85 = clt_r(v74, v62);
								v86 = and_r(v73, v85);
								v87 = any(&v86);
								if v87 {
									v90 = cge_r(v75, v42);
									v91 = v90;
									v92 = bic_r(v86, v91);
									v93 = add_r(splat(v30 as u32), v75);
									v96 = ld_u8(base_on(&v92, 0u64.wrapping_add((v18 as u64))), ix_on(v92, v93), 1);
									v97 = v96;
									v98 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 2560)) as *const u32).add(4 * r))));
									v104 = orr_r(v90, cne_r(v97, and_r(R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v74).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32))));
									v105 = and_r(v86, v104);
									v106 = bsl_r(v105, splat(if false { u32::MAX } else { 0 }), v76);
									v107 = orr_r(v77, v105);
									v108 = bic_r(v86, v107);
									v109 = any(&v108);
									if v109 {
										v113 = bsl_r(v108, add_r(v74, splat(1u32 as u32)), v74);
										v115 = bsl_r(v108, add_r(v75, splat(1u32 as u32)), v75);
										(v73, v74, v75, v76, v77) = (v108, v113, v115, v106, v107);
										continue 'l10;
									} else {
										(v80, v81) = (v107, v106);
										break 'b15;
									}
								} else {
									(v80, v81) = (v77, v76);
									break 'b15;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b15;
							}
						}
						v82 = bic_r(v67, v80);
						(v46, v47, v48, v49, v50) = (v82, v62, v75, v81, v80);
						continue 'l4;
					}
				} else {
					v53 = v62;
					break 'b9;
				}
			} else {
				v53 = v47;
				break 'b9;
			}
		}
		v54 = bic_r(v2, v50);
		v55 = ceq_r(v53, splat(0u32 as u32));
		return bsl_r(v54, and_r(v55, ceq_r(v48, v42)), v49);
	}
}

/// `layer_get`, called.
pub(super) unsafe fn iaa2cc2556ec07405(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: i64;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v16 = (l64(a0)[first(&v2)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v23 = lda_u64(add64(a0, splat64(72u64 as u64)), v2);
				v25 = ne64(v23, splat64(0u64 as u64));
				v26 = and_r(v2, v25);
				v27 = any(&v26);
				if v27 {
					{ let a = l64(v23); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v26); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v37 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v2), R([vdupq_n_u32(0); 2]));
				v38 = v37;
				v39 = and_r(v2, v38);
				v40 = any(&v39);
				if v40 {
					v42 = lda_u64(a0, v39);
					v44 = lda_u32(add64(a0, splat64(44u64 as u64)), v39);
					v46 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v39, v42, sub_r(a1, v44), a2);
					(v49, v50) = (v39, v46);
					break 'b9;
				} else {
					(v49, v50) = (v6, splat64(v11 as u64));
					break 'b9;
				}
			}
			v51 = bic_r(v2, v49);
			v52 = any(&v51);
			if v52 {
				'b14: {
					v54 = add64(a0, splat64(32u64 as u64));
					v55 = lda_u64(v54, v51);
					v57 = eq64(v55, splat64(0u64 as u64));
					v58 = and_r(v51, v57);
					v59 = any(&v58);
					if v59 {
						v62 = lda_u64(a0, v58);
						v63 = i267b7ba2e63bfa08(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v58, v62, 0u32, a1, a2, 0u64);
						v65 = bsl_w(v58, v63, v50);
						v66 = orr_r(v49, v58);
						(v69, v70) = (v66, v65);
						break 'b14;
					} else {
						(v69, v70) = (v49, v50);
						break 'b14;
					}
				}
				v71 = bic_r(v51, v69);
				v72 = any(&v71);
				if v72 {
					'b19: {
						v75 = lda_u32(add64(a0, splat64(40u64 as u64)), v71);
						v77 = ceq_r(v75, splat(2u32 as u32));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							v83 = lda_u64(v54, v78);
							v85 = lda_u32(add64(a0, splat64(44u64 as u64)), v78);
							v87 = ie653b7013e528285(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v78, v83, sub_r(a1, v85), a2);
							v90 = v87;
							break 'b19;
						} else {
							v90 = splat64(v11 as u64);
							break 'b19;
						}
					}
					'b22: {
						v91 = any(&v79);
						if v91 {
							v93 = lda_u64(v54, v79);
							v95 = lda_u32(add64(a0, splat64(44u64 as u64)), v79);
							v97 = i2050a92f1c83dbb2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v79, v93, sub_r(a1, v95), a2);
							v98 = bsl_w(v79, v97, v90);
							v101 = v98;
							break 'b22;
						} else {
							v101 = v90;
							break 'b22;
						}
					}
					v102 = bsl_w(v71, v101, v70);
					v31 = v102;
					break 'b5;
				} else {
					v31 = v70;
					break 'b5;
				}
			} else {
				v31 = v50;
				break 'b5;
			}
		} else {
			v29 = ia81b413772c421d1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, a1, a2);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `wave_gate_pick_items_inner`, called.
pub(super) unsafe fn iaa3e6c545508b207(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i5639b492d278aebf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_passes`'s chunk of every lane.
pub(super) unsafe fn iaa58c6326b6c085d(cx: Cx) {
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
	i3e5120a3ec924bf8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_join_count_inner`, called.
pub(super) unsafe fn iaa738d48592caf72(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v87: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: u64;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u32;
	let mut v180: R<4>;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v187: u64;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v209: R<4>;
	v10 = k;
	v52 = (l64(a3)[first(&v10)] as u64);
	v54 = eq64(a3, splat64(v52 as u64));
	v55 = bic_r(v10, v54);
	v56 = any(&v55);
	if v56 {
		v58 = (cx.fp as u64 + 7936);
		v59 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v61 = (cx.fp as u64 + 41472);
		{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
		{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
		v64 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v10, v66);
		v68 = bic_r(v10, v67);
		v69 = any(&v68);
		if v69 {
			'b7: {
				v73 = (words2(v64)[first(&v68)] as u32);
				v74 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v68, a5, a3, v73);
				v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v68);
				v81 = bsl_w(v68, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v64, v76), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v83 = lda_u32(add64(a3, splat64(16u64 as u64)), v68);
				v87 = bsl_w(v68, add64(splat64(a2 as u64), cat_w(mul_r(v64, v83), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v93 = mul64(cat_w(mul_r(v64, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v95 = bsl_w(v68, add64(splat64(a4 as u64), v93), splat64(a4 as u64));
				v97 = bsl_w(v68, add64(splat64(a5 as u64), v93), splat64(a5 as u64));
				v100 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(8u32 as u32)), a28);
				v101 = lda_u32(a3, v68);
				v106 = lda_u32(add64(v95, mul64(cat_w(add_r(splat(0u32 as u32), v101), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v68);
				v107 = cge_r(v100, v106);
				v108 = v107;
				v109 = bic_r(v68, v108);
				v110 = any(&v109);
				if v110 {
					v114 = lda_u32(add64(v97, splat64(360u64 as u64)), v109);
					v115 = cne_r(v114, splat(0u32 as u32));
					v116 = v115;
					v117 = bic_r(v109, v116);
					v119 = lda_u32(add64(v97, splat64(364u64 as u64)), v117);
					v122 = bsl_r(v109, orr_r(v115, cne_r(v119, splat(0u32 as u32))), v107);
					v125 = v122;
					break 'b7;
				} else {
					v125 = v107;
					break 'b7;
				}
			}
			v126 = v125;
			v127 = and_r(v68, v126);
			v128 = orr_r(v67, v127);
			v129 = bic_r(v68, v128);
			v130 = any(&v129);
			if v130 {
				v133 = lda_u32(add64(v81, splat64(0u64 as u64)), v129);
				v134 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v133);
				v136 = lda_u32(add64(v81, splat64(4u64 as u64)), v129);
				v137 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v136);
				v138 = add64(v81, splat64(20u64 as u64));
				v139 = lda_u32(v138, v129);
				v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v139);
				v141 = lda_u32(v87, v129);
				v142 = (words2(v141)[first(&v129)] as u32);
				v143 = ib9b03858e4665080(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v134, v140, v137, v100, v142, 2u32);
				v145 = ceq_r(v143, splat(4294967295u32 as u32));
				v146 = and_r(v129, v145);
				v147 = orr_r(v128, v146);
				v148 = bic_r(v129, v147);
				v149 = any(&v148);
				if v149 {
					'b14: {
						v152 = fla(cx.fp as u64 + 20736, 48);
						v153 = add64(v81, splat64(24u64 as u64));
						v154 = lda_u32(v153, v148);
						v155 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v154);
						v157 = lda_u32(add64(v81, splat64(64u64 as u64)), v148);
						v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v157);
						v160 = lda_u32(add64(v87, splat64(12u64 as u64)), v148);
						v162 = lda_u32(add64(v87, splat64(8u64 as u64)), v148);
						v163 = fla(cx.fp as u64 + 22272, 48);
						v164 = (l64(v155)[first(&v148)] as u64);
						v166 = eq64(v155, splat64(v164 as u64));
						v167 = bic_r(v148, v166);
						v168 = (l64(v158)[first(&v148)] as u64);
						v170 = eq64(v158, splat64(v168 as u64));
						v171 = bic_r(v148, v170);
						v172 = orr_r(v167, v171);
						v173 = any(&v172);
						if v173 {
							v176 = (l64(v81)[first(&v148)] as u64);
							v177 = (words2(v160)[first(&v148)] as u32);
							v178 = (words2(v162)[first(&v148)] as u32);
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v176, v155, v158, 8u32, v177, v178);
							v180 = fla(cx.fp as u64 + 27648, 48);
							cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v148, 48);
							break 'b14;
						} else {
							v183 = (l64(v81)[first(&v148)] as u64);
							v184 = (words2(v160)[first(&v148)] as u32);
							v185 = (words2(v162)[first(&v148)] as u32);
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v183, v164, v168, 8u32, v184, v185);
							v187 = (cx.fp as u64 + 27648);
							cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v187 as u64); 8], &v148, 48);
							break 'b14;
						}
					}
					cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v148, 48);
					v192 = lda_u32(add64(v81, splat64(8u64 as u64)), v148);
					v193 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v192);
					v195 = lda_u32(add64(v81, splat64(12u64 as u64)), v148);
					v196 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v195);
					v197 = lda_u32(v138, v148);
					v198 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v197);
					v199 = lda_u32(v153, v148);
					v200 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v199);
					v201 = id1d37746055df4e4(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, splat64(v58 as u64), v134, v193, v196, v198, v200, v152, v137, v100, v143, 2u32, splat64(0u64 as u64), splat(0u32 as u32));
					v203 = lda_u32(add64(v137, splat64(324u64 as u64)), v148);
					v209 = add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v203, v100), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
					sta_u32(v209, v148, orr_r(splat(536870912u32 as u32), v201));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i1e700126e95b5f9f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v52, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_rows_at`, called.
pub(super) unsafe fn iaa7767e12afeefe0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn iab3781b81fc24e7c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ib90ed34ce4d37bfb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i61bb4fac79dbc5c6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}


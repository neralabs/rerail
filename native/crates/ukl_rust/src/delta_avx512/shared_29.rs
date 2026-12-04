//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ad8af7df260b477(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v171: R<1>;
	let mut v174: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v214: R<1>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v23 = fla(cx.fp as u64 + 9472, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v25 = fla(cx.fp as u64 + 9480, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v27 = fla(cx.fp as u64 + 9488, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v29 = fla(cx.fp as u64 + 9496, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v31 = fla(cx.fp as u64 + 9504, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v33 = fla(cx.fp as u64 + 9512, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v35 = fla(cx.fp as u64 + 9516, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v37 = i0e61412bf5ac12ff(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v38 = fla(cx.fp as u64 + 11264, 4);
		v39 = id89e75de3eea390e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2, a3, v38);
		v40 = add64(a1, splat64(16u64 as u64));
		v41 = lda_u64(v40, v3);
		v42 = add64(a1, splat64(56u64 as u64));
		v43 = lda_u32(v42, v3);
		v44 = add_r(v43, splat(1448u32 as u32));
		v49 = lda_u32(add64(v41, cat_w(add_r(v44, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
		v50 = ceq_r(v49, v39);
		v51 = lda_u64(v40, v3);
		v52 = lda_u32(v42, v3);
		v53 = add_r(v52, splat(936u32 as u32));
		v58 = lda_u64(add64(v51, cat_w(add_r(v53, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
		v59 = i0bf2f15f21f64387(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v60 = ceq_r(v59, R([vdupq_n_u32(0); 1]));
		v61 = v60;
		v62 = and_r(v3, v61);
		v63 = any(&v62);
		if v63 {
			v65 = i1841ad0137f65ced(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v62, a0, a1, a2);
			v66 = lda_u64(a1, v62);
			v68 = lda_u32(add64(v66, splat64(424u64 as u64)), v62);
			v71 = bsl_r(v62, eq64(v65, cat_w(v68, R([vdupq_n_u32(0); 1]))), v60);
			v74 = v71;
			break 'b3;
		} else {
			v74 = v60;
			break 'b3;
		}
	}
	'b6: {
		v75 = v74;
		v76 = and_r(v3, v75);
		v77 = any(&v76);
		if v77 {
			{ let i = words1(iota(0)); stj_u32(v76, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v80 = v50;
			v81 = and_r(v76, v80);
			v82 = bic_r(v76, v80);
			v84 = lt64(v58, splat64(65536u64 as u64));
			v85 = bic_r(v81, v84);
			{ let i = words1(iota(0)); stj_u64(v76, bsl_w(v82, splat64(65536u64 as u64), bsl_w(v85, splat64(65536u64 as u64), v58)), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v76, orr_r(bsl_r(v82, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v92 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
			{ let i = words1(iota(0)); stj_u64(v76, v92, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v94 = fla(cx.fp as u64 + 14336, 48);
			cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v76, 48);
			v98 = v76;
			break 'b6;
		} else {
			v98 = v15;
			break 'b6;
		}
	}
	v99 = bic_r(v3, v98);
	v100 = any(&v99);
	if v100 {
		'b11: {
			v102 = fla(cx.fp as u64 + 12544, 4);
			v103 = fla(cx.fp as u64 + 12800, 4);
			v104 = i28df8bc5e952ae6b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v99, a0, a1, a2, v102, v103);
			v105 = ceq_r(v104, splat(4294967295u32 as u32));
			v106 = v105;
			v107 = and_r(v99, v106);
			v108 = any(&v107);
			if v108 {
				v111 = lda_u64(a1, v107);
				v112 = ie73b6128039863da(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, a0, a1, a2);
				v113 = i0e61412bf5ac12ff(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, a0, a1, a2);
				v114 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, v111, v112, v113);
				v116 = bsl_r(v107, cne_r(v114, splat(4294967295u32 as u32)), v105);
				v119 = v116;
				break 'b11;
			} else {
				v119 = v105;
				break 'b11;
			}
		}
		v120 = v119;
		v121 = and_r(v99, v120);
		v122 = fla(cx.fp as u64 + 14336, 48);
		cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v121, 48);
		v124 = orr_r(v98, v121);
		v125 = bic_r(v99, v124);
		v126 = any(&v125);
		if v126 {
			'b18: {
				v128 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(16 * r))));
				v130 = cne_r(v128, splat(4294967295u32 as u32));
				v131 = and_r(v125, v130);
				v132 = bic_r(v125, v130);
				v133 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(16 * r))));
				v134 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12544)) as *const u32).add(16 * r))));
				v135 = bsl_r(v132, v134, v133);
				v136 = fla(cx.fp as u64 + 11520, 4);
				v137 = ic540a76b22ef250e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, v37, v39, v136);
				{ let i = words1(iota(0)); stj_u32(v125, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v139 = i0861ea2d4f103500(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, v135, splat64(0u64 as u64), splat(0u32 as u32));
				{ let i = words1(iota(0)); stj_u64(v125, v139, |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v141 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(16 * r))));
				v143 = iddd7d00387393eae(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, v135, v137, v141, add64(v23, splat64(32u64 as u64)));
				{ let i = words1(iota(0)); stj_u64(v125, v143, |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v145 = i0bf2f15f21f64387(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, a1, a2);
				v147 = ceq_r(v145, R([vdupq_n_u32(0); 1]));
				v148 = and_r(v125, v147);
				v149 = any(&v148);
				if v149 {
					'b19: {
						{ let i = words1(iota(0)); stj_u64(v148, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u32(v148, splat(5u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v154 = v50;
						v155 = and_r(v148, v154);
						v156 = any(&v155);
						if v156 {
							v164 = lt64(v58, splat64(65536u64 as u64));
							v165 = bic_r(v155, v164);
							{ let i = words1(iota(0)); stj_u64(v155, bsl_w(v165, splat64(65536u64 as u64), v58), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words1(iota(0)); stj_u32(v155, splat(7u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v171 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u32(v148, orr_r(v171, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v174 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v148, v174, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v148, 48);
					v177 = orr_r(v124, v148);
					v159 = v177;
					break 'b18;
				} else {
					v159 = v124;
					break 'b18;
				}
			}
			v160 = bic_r(v125, v159);
			v161 = any(&v160);
			if v161 {
				'b26: {
					v179 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 48);
					v180 = fla(cx.fp as u64 + 13568, 4);
					v181 = iea60d50c6c26b7b9(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v160, a0, a1, a2, v135, v39, v179, v180);
					v182 = v50;
					v183 = bic_r(v160, v182);
					{ let i = words1(iota(0)); stj_u64(v160, bsl_w(v183, v181, v58), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v186 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13568)) as *const u32).add(16 * r))));
					{ let i = words1(iota(0)); stj_u32(v160, bsl_r(v183, v186, splat(7u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v189 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(16 * r))));
					v191 = cne_r(v189, splat(0u32 as u32));
					v192 = and_r(v160, v191);
					v193 = any(&v192);
					if v193 {
						'b27: {
							v196 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
							v198 = lt64(splat64(65536u64 as u64), v196);
							v199 = and_r(v192, v198);
							v200 = any(&v199);
							if v200 {
								{ let i = words1(iota(0)); stj_u64(v199, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v214 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
						{ let i = words1(iota(0)); stj_u32(v192, orr_r(v214, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v203 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v160, v203, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v205 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(16 * r))));
					v207 = cne_r(v205, splat(0u32 as u32));
					v208 = bic_r(v160, v207);
					v209 = any(&v208);
					if v209 {
						v218 = ic728b1cfff3eaa05(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v208, a0, a1, a2, a3, v181);
						v219 = bsl_w(v208, v218, splat64(18446744073709551615u64 as u64));
						v222 = v219;
						break 'b30;
					} else {
						v222 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v224 = ne64(v222, splat64(18446744073709551615u64 as u64));
					v225 = and_r(v160, v224);
					v226 = any(&v225);
					if v226 {
						{ let i = words1(iota(0)); stj_u64(v225, v222, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v160, 48);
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
}

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b0998b2b5ed6cd4(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	iefbe278710d9435d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_first2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b20681ee6eeb5b9(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla(cx.fp as u64 + 6400, 368);
					v22 = fla(cx.fp as u64 + 18176, 368);
					if v12 {
						ia11ebbaf5b63f788(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
						v25 = fla(cx.fp as u64 + 61440, 368);
						cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
						break 'b8;
					} else {
						i1969e2bf190b1530(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v8, a1, 0u32, a2, 1u32, a3);
						v29 = fla(cx.fp as u64 + 61440, 368);
						cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
				v33 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v21);
				v18 = v33;
				break 'b5;
			}
		} else {
			v16 = ib2afc3f0eb986799(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `chains_names`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b553366c985839f(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i16e33731f1c24f3f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b6d8cb8aa8ef176(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bc0c499be68a5c1(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ia59ff324ed219979(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bf637f767ed5c55(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v140: u32;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v157: R<1>;
	let mut v163: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v177: u32;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v194: R<1>;
	let mut v200: u32;
	let mut v206: u32;
	let mut v207: u64;
	let mut v209: u32;
	let mut v210: u32;
	let mut v212: u32;
	let mut v214: u32;
	let mut v217: u32;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v229: u32;
	let mut v231: R<1>;
	let mut v237: u32;
	let mut v243: u32;
	let mut v244: u64;
	let mut v246: u32;
	let mut v247: u32;
	let mut v249: u32;
	let mut v251: u32;
	let mut v254: u32;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u32;
	let mut v268: R<1>;
	let mut v274: u32;
	let mut v280: u32;
	let mut v281: u64;
	let mut v283: u32;
	let mut v284: u32;
	let mut v286: u32;
	let mut v288: u32;
	let mut v291: u32;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v297: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u32;
	let mut v301: u64;
	let mut v303: u32;
	let mut v305: R<1>;
	let mut v311: u32;
	let mut v317: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v321: u32;
	let mut v323: u32;
	let mut v325: u32;
	let mut v328: u32;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v334: u64;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u32;
	let mut v338: u64;
	let mut v340: u32;
	let mut v342: R<1>;
	let mut v348: u32;
	let mut v354: u32;
	let mut v355: u64;
	let mut v357: u32;
	let mut v358: u32;
	let mut v360: u32;
	let mut v362: u32;
	let mut v365: u32;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v377: u32;
	let mut v379: R<1>;
	let mut v385: u32;
	let mut v391: u32;
	let mut v392: u64;
	let mut v394: u32;
	let mut v395: u32;
	let mut v397: u32;
	let mut v399: u32;
	let mut v402: u32;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v408: u64;
	let mut v409: u32;
	let mut v410: u64;
	let mut v411: u32;
	let mut v412: u64;
	let mut v414: u32;
	let mut v416: R<1>;
	let mut v422: u32;
	let mut v428: u32;
	let mut v429: u64;
	let mut v431: u32;
	let mut v432: u32;
	let mut v434: u32;
	let mut v436: u32;
	let mut v439: u32;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v445: u64;
	let mut v446: u32;
	let mut v447: u64;
	let mut v448: u32;
	let mut v449: u64;
	let mut v451: u32;
	let mut v453: R<1>;
	v14 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64 + 7936);
	v66 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64 + 37376);
	{ let f = [(v68 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v66 as u64) as *mut u8, 176); }
	{ let f = [(v66 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v65 as u64) as *mut u8, 176); }
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v14, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v14, v110);
		v112 = bic_r(v14, v111);
		v113 = any(&v112);
		if v113 {
			'b13: {
				v124 = v82.wrapping_add(20u64);
				v125 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v125.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v132 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v112, v65, v132);
					v135 = (((v133.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v136 = 320u32.wrapping_add(v135);
					v138 = (((v133.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v140 = v136.wrapping_sub(v138).checked_div(4u32).unwrap_or(0);
					v143 = v140;
					break 'b13;
				} else {
					v143 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v145 = clt_r(v93, splat(v143 as u32));
				v146 = and_r(v112, v145);
				v147 = any(&v146);
				if v147 {
					v149 = v79.wrapping_add(16u64);
					v150 = (((v149 as u64)) as *const u32).read_unaligned();
					v151 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v65, v150);
					v152 = (((v149 as u64)) as *const u32).read_unaligned();
					v153 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v65, v152);
					v155 = (((v153.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v157 = add_r(splat(v155 as u32), mul_r(splat(4u32 as u32), v93));
					{ let i = words1(v157); stj_u32(v146, splat(0u32 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v163 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v163.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v169 = (((v79.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v112, v65, v169);
					v172 = (((v170.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v173 = 320u32.wrapping_add(v172);
					v175 = (((v170.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v177 = v173.wrapping_sub(v175).checked_div(4u32).unwrap_or(0);
					v180 = v177;
					break 'b19;
				} else {
					v180 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v182 = clt_r(v93, splat(v180 as u32));
				v183 = and_r(v112, v182);
				v184 = any(&v183);
				if v184 {
					v186 = v79.wrapping_add(20u64);
					v187 = (((v186 as u64)) as *const u32).read_unaligned();
					v188 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v183, v65, v187);
					v189 = (((v186 as u64)) as *const u32).read_unaligned();
					v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v183, v65, v189);
					v192 = (((v190.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v194 = add_r(splat(v192 as u32), mul_r(splat(4u32 as u32), v93));
					{ let i = words1(v194); stj_u32(v183, splat(0u32 as u32), |j| ((0u64.wrapping_add((v188 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v200 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v200.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v206 = (((v79.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v112, v65, v206);
					v209 = (((v207.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v210 = 320u32.wrapping_add(v209);
					v212 = (((v207.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v214 = v210.wrapping_sub(v212).checked_div(4u32).unwrap_or(0);
					v217 = v214;
					break 'b25;
				} else {
					v217 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v219 = clt_r(v93, splat(v217 as u32));
				v220 = and_r(v112, v219);
				v221 = any(&v220);
				if v221 {
					v223 = v79.wrapping_add(24u64);
					v224 = (((v223 as u64)) as *const u32).read_unaligned();
					v225 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v220, v65, v224);
					v226 = (((v223 as u64)) as *const u32).read_unaligned();
					v227 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v220, v65, v226);
					v229 = (((v227.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v231 = add_r(splat(v229 as u32), mul_r(splat(4u32 as u32), v93));
					{ let i = words1(v231); stj_u32(v220, splat(0u32 as u32), |j| ((0u64.wrapping_add((v225 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v237 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v237.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v243 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v244 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v112, v65, v243);
					v246 = (((v244.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v247 = 320u32.wrapping_add(v246);
					v249 = (((v244.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v251 = v247.wrapping_sub(v249).checked_div(4u32).unwrap_or(0);
					v254 = v251;
					break 'b31;
				} else {
					v254 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v256 = clt_r(v93, splat(v254 as u32));
				v257 = and_r(v112, v256);
				v258 = any(&v257);
				if v258 {
					v260 = v79.wrapping_add(28u64);
					v261 = (((v260 as u64)) as *const u32).read_unaligned();
					v262 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v257, v65, v261);
					v263 = (((v260 as u64)) as *const u32).read_unaligned();
					v264 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v257, v65, v263);
					v266 = (((v264.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v268 = add_r(splat(v266 as u32), mul_r(splat(4u32 as u32), v93));
					{ let i = words1(v268); stj_u32(v257, splat(0u32 as u32), |j| ((0u64.wrapping_add((v262 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v274 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v274.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v280 = (((v79.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v281 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v112, v65, v280);
					v283 = (((v281.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v284 = 320u32.wrapping_add(v283);
					v286 = (((v281.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v288 = v284.wrapping_sub(v286).checked_div(4u32).unwrap_or(0);
					v291 = v288;
					break 'b37;
				} else {
					v291 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v293 = clt_r(v93, splat(v291 as u32));
				v294 = and_r(v112, v293);
				v295 = any(&v294);
				if v295 {
					v297 = v79.wrapping_add(32u64);
					v298 = (((v297 as u64)) as *const u32).read_unaligned();
					v299 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v294, v65, v298);
					v300 = (((v297 as u64)) as *const u32).read_unaligned();
					v301 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v294, v65, v300);
					v303 = (((v301.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v305 = add_r(splat(v303 as u32), mul_r(splat(4u32 as u32), v93));
					{ let i = words1(v305); stj_u32(v294, splat(0u32 as u32), |j| ((0u64.wrapping_add((v299 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v311 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v311.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v317 = (((v79.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v318 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v112, v65, v317);
					v320 = (((v318.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v321 = 320u32.wrapping_add(v320);
					v323 = (((v318.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v325 = v321.wrapping_sub(v323).checked_div(4u32).unwrap_or(0);
					v328 = v325;
					break 'b43;
				} else {
					v328 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v330 = clt_r(v93, splat(v328 as u32));
				v331 = and_r(v112, v330);
				v332 = any(&v331);
				if v332 {
					v334 = v79.wrapping_add(36u64);
					v335 = (((v334 as u64)) as *const u32).read_unaligned();
					v336 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v331, v65, v335);
					v337 = (((v334 as u64)) as *const u32).read_unaligned();
					v338 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v331, v65, v337);
					v340 = (((v338.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v342 = add_r(splat(v340 as u32), mul_r(splat(4u32 as u32), v93));
					{ let i = words1(v342); stj_u32(v331, splat(0u32 as u32), |j| ((0u64.wrapping_add((v336 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v348 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v348.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v354 = (((v79.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v355 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v112, v65, v354);
					v357 = (((v355.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v358 = 320u32.wrapping_add(v357);
					v360 = (((v355.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v362 = v358.wrapping_sub(v360).checked_div(4u32).unwrap_or(0);
					v365 = v362;
					break 'b49;
				} else {
					v365 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v367 = clt_r(v93, splat(v365 as u32));
				v368 = and_r(v112, v367);
				v369 = any(&v368);
				if v369 {
					v371 = v79.wrapping_add(40u64);
					v372 = (((v371 as u64)) as *const u32).read_unaligned();
					v373 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v368, v65, v372);
					v374 = (((v371 as u64)) as *const u32).read_unaligned();
					v375 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v368, v65, v374);
					v377 = (((v375.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v379 = add_r(splat(v377 as u32), mul_r(splat(4u32 as u32), v93));
					{ let i = words1(v379); stj_u32(v368, splat(0u32 as u32), |j| ((0u64.wrapping_add((v373 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v385 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v385.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v391 = (((v79.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v392 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v112, v65, v391);
					v394 = (((v392.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v395 = 320u32.wrapping_add(v394);
					v397 = (((v392.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v399 = v395.wrapping_sub(v397).checked_div(4u32).unwrap_or(0);
					v402 = v399;
					break 'b55;
				} else {
					v402 = 0u32;
					break 'b55;
				}
			}
			'b58: {
				v404 = clt_r(v93, splat(v402 as u32));
				v405 = and_r(v112, v404);
				v406 = any(&v405);
				if v406 {
					v408 = v79.wrapping_add(44u64);
					v409 = (((v408 as u64)) as *const u32).read_unaligned();
					v410 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v405, v65, v409);
					v411 = (((v408 as u64)) as *const u32).read_unaligned();
					v412 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v405, v65, v411);
					v414 = (((v412.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v416 = add_r(splat(v414 as u32), mul_r(splat(4u32 as u32), v93));
					{ let i = words1(v416); stj_u32(v405, splat(0u32 as u32), |j| ((0u64.wrapping_add((v410 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b58;
				} else {
					break 'b58;
				}
			}
			'b61: {
				v422 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v422.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
					v428 = (((v79.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v429 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v112, v65, v428);
					v431 = (((v429.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v432 = 320u32.wrapping_add(v431);
					v434 = (((v429.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v436 = v432.wrapping_sub(v434).checked_div(4u32).unwrap_or(0);
					v439 = v436;
					break 'b61;
				} else {
					v439 = 0u32;
					break 'b61;
				}
			}
			v441 = clt_r(v93, splat(v439 as u32));
			v442 = and_r(v112, v441);
			v443 = any(&v442);
			if v443 {
				v445 = v79.wrapping_add(48u64);
				v446 = (((v445 as u64)) as *const u32).read_unaligned();
				v447 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v442, v65, v446);
				v448 = (((v445 as u64)) as *const u32).read_unaligned();
				v449 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v442, v65, v448);
				v451 = (((v449.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v453 = add_r(splat(v451 as u32), mul_r(splat(4u32 as u32), v93));
				{ let i = words1(v453); stj_u32(v442, splat(0u32 as u32), |j| ((0u64.wrapping_add((v447 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c2166dc10c6ce3e(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v54: i64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v114: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: u64;
	let mut v133: u32;
	let mut v134: bool;
	let mut v148: R<1>;
	let mut v145: u32;
	let mut v146: bool;
	let mut v139: u32;
	let mut v140: bool;
	let mut v149: bool;
	let mut v157: R<1>;
	let mut v153: u32;
	let mut v155: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v165: u32;
	let mut v159: i32;
	let mut v161: R<1>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<2>;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: i64;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v328: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v380: R<2>;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v383: R<1>;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v399: R<2>;
	let mut v400: u32;
	let mut v350: bool;
	let mut v404: bool;
	let mut v353: R<1>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v411: R<2>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v474: R<2>;
	let mut v475: u32;
	let mut v476: R<2>;
	let mut v415: R<1>;
	let mut v418: R<2>;
	let mut v421: R<1>;
	let mut v424: R<2>;
	let mut v377: R<1>;
	let mut v477: R<1>;
	let mut v478: u32;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<2>;
	let mut v494: u32;
	let mut v432: u32;
	let mut v434: u64;
	let mut v436: u32;
	let mut v438: u64;
	let mut v441: u64;
	let mut v442: u32;
	let mut v461: u64;
	let mut v504: R<2>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v443: u32;
	let mut v448: u32;
	let mut v450: u64;
	let mut v454: u32;
	let mut v456: u64;
	let mut v457: i64;
	let mut v505: R<2>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v511: R<1>;
	let mut v514: R<2>;
	let mut v517: R<1>;
	let mut v520: R<2>;
	let mut v466: u64;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: u32;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v528: u32;
	let mut v530: u64;
	let mut v532: u32;
	let mut v534: u64;
	let mut v467: u32;
	let mut v537: u64;
	let mut v538: u32;
	let mut v557: u64;
	let mut v539: u32;
	let mut v544: u32;
	let mut v546: u64;
	let mut v550: u32;
	let mut v552: u64;
	let mut v553: i64;
	let mut v562: u64;
	let mut v563: u32;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = (cx.tg as u64 + 272);
		v43 = 0u32;
		v54 = 0i64;
		v57 = 0u64;
		v60 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v70 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v66 >= v70)) {
				return;
			} else {
				v75 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v80 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v75 >= v80)) {
					return;
				} else {
					v84 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v89 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v94 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v95 = iota(cx.lid0);
	v96 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v97 = (cx.fp as u64 + 16896);
	v98 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v100 = (cx.fp as u64 + 80896);
	{ let f = [(v100 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v98 as u64) as *mut u8, 176); }
	{ let f = [(v98 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v97 as u64) as *mut u8, 176); }
	v103 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v14, v12, v94);
	if ((v103 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v107 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v14, v12, v103);
			v111 = v10.wrapping_add((((v103.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v114 = v11.wrapping_add(((v103.wrapping_mul(v62) as u64)));
			v120 = ((v103.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v121 = v13.wrapping_add(v120);
			v122 = v14.wrapping_add(v120);
			v123 = v94.wrapping_sub(v107);
			v125 = ceq_r(v95, splat(0u32 as u32));
			v126 = any(&v125);
			if v126 {
				'b17: {
					v128 = v41.wrapping_add(0u64);
					v133 = (((v121.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v134 = (v123 >= v133);
					if v134 {
						v148 = splat(if v134 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v145 = (((v122.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v146 = (v145 != 0u32);
							if v146 {
								v157 = splat(if v146 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v153 = (((v122.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v125, splat(if ((v153 != 0u32)) { u32::MAX } else { 0 }), splat(if v146 { u32::MAX } else { 0 }));
								v157 = v155;
								break 'b24;
							}
						}
						v159 = (words1(and_r(v157, splat(1)))[first(&v125)] as i32);
						v161 = bsl_r(v125, splat(if ((v159 != 0)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v148 = v161;
						break 'b17;
					}
				}
				'b27: {
					v149 = (words1(v148)[first(&v125)] != 0);
					if v149 {
						v165 = 1u32;
						break 'b27;
					} else {
						v165 = 0u32;
						break 'b27;
					}
				}
				(((v128 as u64)) as *mut u32).write_unaligned(v165);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v139 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v140 = (v139 != 0u32);
		if v140 {
			return;
		} else {
			'b28: {
				v169 = fla(cx.fp as u64 + 29184, 216);
				v170 = fla(cx.fp as u64 + 36096, 216);
				i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v97, v111, v114, true);
				v172 = fla(cx.fp as u64 + 83968, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 83968), iota(0), 216), &v8, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v8, 216);
				v175 = fla(cx.fp as u64 + 43008, 64);
				v176 = v111.wrapping_add(4u64);
				v177 = (((v176 as u64)) as *const u32).read_unaligned();
				v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v97, v177);
				v179 = fla(cx.fp as u64 + 29396, 216);
				v180 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v181 = fla(cx.fp as u64 + 45056, 64);
				v183 = splat(if ((v178 == v178)) { u32::MAX } else { 0 });
				v184 = bic_r(v8, v183);
				v185 = any(&v184);
				if v185 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, splat64(v178 as u64), v180);
					v188 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v178, v180);
					v192 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v8, 64);
				v196 = (((v176 as u64)) as *const u32).read_unaligned();
				v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v97, v196);
				v198 = fla(cx.fp as u64 + 47360, 104);
				v200 = (((v111.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v97, v200);
				v202 = fla(cx.fp as u64 + 64000, 64);
				cpy(at((cx.fp as u64 + 64000), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v8, 64);
				v204 = ld_u64(((cx.fp as u64 + 64000)) as *const u8, iota(0), 64);
				v206 = lda_u32(add64(v204, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v207 = fla(cx.fp as u64 + 50688, 104);
				v209 = splat(if ((v201 == v201)) { u32::MAX } else { 0 });
				v210 = bic_r(v8, v209);
				v211 = (l64(v169)[first(&v8)] as u64);
				v213 = eq64(v169, splat64(v211 as u64));
				v214 = bic_r(v8, v213);
				v215 = orr_r(v210, v214);
				v216 = any(&v215);
				if v216 {
					i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, splat64(v201 as u64), v169, v206);
					v219 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v8, 104);
					break 'b31;
				} else {
					i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v201, v211, v206);
					v223 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v8, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v8, 104);
				v227 = fla(cx.fp as u64 + 54016, 288);
				v229 = splat(if ((v197 == v197)) { u32::MAX } else { 0 });
				v230 = bic_r(v8, v229);
				v231 = orr_r(v214, v230);
				v232 = any(&v231);
				if v232 {
					i1f6a6e7443c7653f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v169, splat64(v197 as u64));
					v235 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v8, 288);
					break 'b34;
				} else {
					i0297964fea36b903(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v211, v197);
					v239 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v8, 288);
					break 'b34;
				}
			}
			v242 = fla(cx.fp as u64 + 64256, 104);
			cpy(at((cx.fp as u64 + 64256), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v8, 104);
			v244 = fla(cx.fp as u64 + 67584, 288);
			cpy(at((cx.fp as u64 + 67584), iota(0), 288), at((cx.fp as u64 + 54016), iota(0), 288), &v8, 288);
			(v247, v248, v249) = (v8, splat(v123 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v250 = any(&v247);
					if v250 {
						v265 = add64(v244, splat64(12u64 as u64));
						v267 = mul64(cat_w(v249, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v268 = add64(v265, v267);
						v269 = lda_u32(v268, v247);
						v271 = add64(add64(v244, splat64(24u64 as u64)), v267);
						v272 = lda_u32(v271, v247);
						v275 = cge_r(v248, mul_r(v269, v272));
						v276 = and_r(v247, v275);
						v277 = any(&v276);
						if v277 {
							v280 = lda_u32(v268, v276);
							v281 = lda_u32(v271, v276);
							v284 = bsl_r(v276, sub_r(v248, mul_r(v280, v281)), v248);
							v286 = bsl_r(v276, add_r(v249, splat(1u32 as u32)), v249);
							(v247, v248, v249) = (v276, v284, v286);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v252 = add64(v244, splat64(24u64 as u64));
					v254 = mul64(cat_w(v249, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v255 = add64(v252, v254);
					v256 = lda_u32(v255, R([vdupq_n_u32(u32::MAX); 1]));
					v257 = { let w0 = words1(v248); let w1 = words1(v256); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v258 = lda_u32(v255, R([vdupq_n_u32(u32::MAX); 1]));
					v259 = { let w0 = words1(v248); let w1 = words1(v258); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v261 = ceq_r(v249, splat(0u32 as u32));
					v262 = bic_r(v8, v261);
					v263 = any(&v261);
					if v263 {
						v290 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v261, add64(v244, splat64(40u64 as u64)));
						v293 = v290;
						break 'b43;
					} else {
						v293 = splat(v43 as u32);
						break 'b43;
					}
				}
				'b46: {
					v294 = any(&v262);
					if v294 {
						v297 = lda_u32(add64(v244, v254), v262);
						v299 = add_r(add_r(v297, splat(40u32 as u32)), splat(0u32 as u32));
						v302 = ld_u32((0u64.wrapping_add((v197 as u64))) as *const u8, ix_on(v262, v299), 1);
						v303 = bsl_r(v262, v302, v293);
						v306 = v303;
						break 'b46;
					} else {
						v306 = v293;
						break 'b46;
					}
				}
				v308 = mul_r(add_r(v259, splat(1u32 as u32)), splat(1024u32 as u32));
				v310 = clt_r(v308, v306);
				v311 = bic_r(v8, v310);
				v312 = bsl_r(v311, v306, v308);
				v313 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v315 = add_r(mul_r(v259, splat(1024u32 as u32)), v95);
				(v317, v318, v319, v320, v321, v322, v323) = (v8, v315, splat64(v54 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v54 as u64), splat64(v313 as u64), splat64(v54 as u64));
				'l47: loop {
					'b52: {
						v324 = any(&v317);
						if v324 {
							v334 = clt_r(v318, v312);
							v335 = and_r(v317, v334);
							v336 = any(&v335);
							if v336 {
								'b56: {
									v339 = and_r(v335, v261);
									v340 = bic_r(v335, v261);
									v341 = any(&v339);
									if v341 {
										v345 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v339, add64(v244, splat64(40u64 as u64)), v318, v257);
										v346 = bsl_w(v339, v345, v319);
										v349 = v346;
										break 'b56;
									} else {
										v349 = v319;
										break 'b56;
									}
								}
								'b63: {
									v350 = any(&v340);
									if v350 {
										v353 = lda_u32(add64(v244, v254), v340);
										v355 = i12f46a0b3b36863d(Cx { fp: cx.fp.wrapping_add(82432), ..cx }, v340, splat64(v197 as u64), add_r(v353, splat(40u32 as u32)), v318, v257);
										v357 = bsl_w(v340, v355, v349);
										v360 = v357;
										break 'b63;
									} else {
										v360 = v349;
										break 'b63;
									}
								}
								v362 = lt64s(v360, v320);
								v363 = and_r(v335, v362);
								v364 = bic_r(v335, v362);
								v366 = bsl_w(v364, v320, bsl_w(v363, v360, v321));
								v367 = bsl_w(v335, v366, v320);
								v369 = lt64s(v322, v360);
								v370 = and_r(v335, v369);
								v371 = bic_r(v335, v369);
								v373 = bsl_w(v371, v322, bsl_w(v370, v360, v323));
								v374 = bsl_w(v335, v373, v322);
								if v336 {
									v377 = bsl_r(v335, add_r(v318, splat(v96 as u32)), v318);
									(v317, v318, v319, v320, v321, v322, v323) = (v335, v377, v360, v367, v366, v374, v373);
									continue 'l47;
								} else {
									(v326, v327) = (v367, v374);
									break 'b52;
								}
							} else {
								(v326, v327) = (v320, v322);
								break 'b52;
							}
						} else {
							(v326, v327) = (v320, v322);
							break 'b52;
						}
					}
					v328 = v326;
					v329 = and_r(v95, splat(15));
					v330 = R(core::array::from_fn(|r| vshlq_u32(v95.0[r], vdupq_n_s32(-4))));
					v331 = v96.checked_div(16u32).unwrap_or(0);
					(v380, v381, v382) = (v328, 1u32, splat64(v57 as u64));
					'l55: loop {
						v383 = lo::<1, 2>(v380);
						v384 = (v381 & 15u32);
						v385 = { let v = words1(v383); let l = words1(splat(v384 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v388 = { let v = words1((lo::<1, 2>(shr64(v380, (32u64 as u32) % 64)))); let l = words1(splat(v384 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v390 = shl64(cat_w(v388, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
						v392 = orr_r(v390, cat_w(v385, R([vdupq_n_u32(0); 1])));
						v393 = v380;
						v396 = lt64s(v393, v392);
						v397 = bic_r(v8, v396);
						v399 = bsl_w(v397, v392, bsl_w(v396, v380, v382));
						v400 = v381.wrapping_shl(1u32 as u32);
						if ((v400 < 16u32)) {
							(v380, v381, v382) = (v399, v400, v399);
							continue 'l55;
						} else {
							'b64: {
								v404 = (v331 <= 1u32);
								if v404 {
									v411 = v399;
									break 'b64;
								} else {
									'b70: {
										v408 = ceq_r(v329, splat(0u32 as u32));
										v409 = any(&v408);
										if v409 {
											v415 = mul_r(splat(2u32 as u32), v330);
											v418 = add64(splat64(v42 as u64), mul64(cat_w(v415, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v415); stj_u32(v408, (lo::<1, 2>(v399)), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v421 = add_r(v415, splat(1u32 as u32));
											v424 = add64(splat64(v42 as u64), mul64(cat_w(v421, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v421); stj_u32(v408, (lo::<1, 2>(shr64(v399, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v432 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v434 = ((v432 as u64)).wrapping_shl(32u64 as u32);
										v436 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v438 = (v434 | ((v436 as u64)));
										if ((1u32 < v331)) {
											(v441, v442) = (v438, 1u32);
											'l77: loop {
												'b87: {
													v443 = 2u32.wrapping_mul(v442);
													v448 = (((v42.wrapping_add((((v443.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v450 = ((v448 as u64)).wrapping_shl(32u64 as u32);
													v454 = (((v42.wrapping_add((((v443 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v456 = (v450 | ((v454 as u64)));
													v457 = (v441 as i64);
													if ((v457 < ((v456 as i64)))) {
														v466 = v441;
														break 'b87;
													} else {
														v466 = v456;
														break 'b87;
													}
												}
												v467 = v442.wrapping_add(1u32);
												if ((v467 < v331)) {
													(v441, v442) = (v466, v467);
													continue 'l77;
												} else {
													v461 = v466;
													break 'b78;
												}
											}
										} else {
											v461 = v438;
											break 'b78;
										}
									}
									v411 = splat64(v461 as u64);
									break 'b64;
								}
							}
							v412 = v411;
							v413 = v327;
							(v474, v475, v476) = (v413, 1u32, splat64(v57 as u64));
							'l69: loop {
								v477 = lo::<1, 2>(v474);
								v478 = (v475 & 15u32);
								v479 = { let v = words1(v477); let l = words1(splat(v478 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v482 = { let v = words1((lo::<1, 2>(shr64(v474, (32u64 as u32) % 64)))); let l = words1(splat(v478 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v484 = shl64(cat_w(v482, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
								v486 = orr_r(v484, cat_w(v479, R([vdupq_n_u32(0); 1])));
								v487 = v474;
								v490 = lt64s(v487, v486);
								v491 = bic_r(v8, v490);
								v493 = bsl_w(v491, v474, bsl_w(v490, v486, v476));
								v494 = v475.wrapping_shl(1u32 as u32);
								if ((v494 < 16u32)) {
									(v474, v475, v476) = (v493, v494, v493);
									continue 'l69;
								} else {
									'b79: {
										if v404 {
											v504 = v493;
											break 'b79;
										} else {
											'b86: {
												v501 = ceq_r(v329, splat(0u32 as u32));
												v502 = any(&v501);
												if v502 {
													v511 = mul_r(splat(2u32 as u32), v330);
													v514 = add64(splat64(v42 as u64), mul64(cat_w(v511, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v511); stj_u32(v501, (lo::<1, 2>(v493)), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v517 = add_r(v511, splat(1u32 as u32));
													v520 = add64(splat64(v42 as u64), mul64(cat_w(v517, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v517); stj_u32(v501, (lo::<1, 2>(shr64(v493, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v528 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v530 = ((v528 as u64)).wrapping_shl(32u64 as u32);
												v532 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v534 = (v530 | ((v532 as u64)));
												if ((1u32 < v331)) {
													(v537, v538) = (v534, 1u32);
													'l92: loop {
														'b96: {
															v539 = 2u32.wrapping_mul(v538);
															v544 = (((v42.wrapping_add((((v539.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v546 = ((v544 as u64)).wrapping_shl(32u64 as u32);
															v550 = (((v42.wrapping_add((((v539 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v552 = (v546 | ((v550 as u64)));
															v553 = (v537 as i64);
															if ((v553 < ((v552 as i64)))) {
																v562 = v552;
																break 'b96;
															} else {
																v562 = v537;
																break 'b96;
															}
														}
														v563 = v538.wrapping_add(1u32);
														if ((v563 < v331)) {
															(v537, v538) = (v562, v563);
															continue 'l92;
														} else {
															v557 = v562;
															break 'b93;
														}
													}
												} else {
													v557 = v534;
													break 'b93;
												}
											}
											v504 = splat64(v557 as u64);
											break 'b79;
										}
									}
									v505 = v504;
									v507 = cne_r(v95, splat(0u32 as u32));
									v508 = bic_r(v8, v507);
									v509 = any(&v508);
									if v509 {
										v570 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v571 = fla(cx.fp as u64 + 64272, 104);
										v572 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										v573 = 16u32.wrapping_mul(v123);
										sta_u64(add64(v570, cat_w(add_r(v572, splat(v573 as u32)), R([vdupq_n_u32(0); 1]))), v508, v412);
										v578 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v579 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										sta_u64(add64(v578, cat_w(add_r(add_r(v579, splat(v573 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v508, v505);
										return;
									} else {
										return;
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c36ca03f44db9be(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c5fed7401b6b61e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	v3 = k;
	v9 = fla(cx.fp as u64 + 5888, 368);
	cpy(at((cx.fp as u64 + 5888), iota(0), 368), [(a0 as u64); 16], &v3, 176);
	v11 = fla(cx.fp as u64 + 6196, 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 6200, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 6204, 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6192, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6208, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 6212, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 6216, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6220, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 6224, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 6228, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 6232, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6240, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 6248, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 6064, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 6184, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 6188, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6152, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 6160, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 6168, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 6176, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla(cx.fp as u64 + 17920, 368);
	cpy(at((cx.fp as u64 + 17920), iota(0), 368), at((cx.fp as u64 + 5888), iota(0), 368), &v3, 368);
	return ;
}

/// `ch_mark_groups`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cbc8452089af744(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v60: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v61: u32;
	let mut v62: bool;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v225: u32;
	let mut v73: u32;
	let mut v122: u32;
	let mut v123: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v218: u32;
	let mut v94: u32;
	let mut v97: u32;
	let mut v118: u32;
	let mut v125: u32;
	let mut v129: u32;
	let mut v127: u32;
	let mut v100: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: u32;
	let mut v140: u32;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v197: u32;
	let mut v201: u32;
	let mut v206: u32;
	let mut v209: u32;
	let mut v179: bool;
	let mut v186: u32;
	let mut v194: u32;
	v1 = k;
	v5 = 0u32;
	v24 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v25 = a1.wrapping_add(48u32);
	if ((0u32 < v24)) {
		(v28, v29, v30, v31) = (v25, v5, 0u32, v5);
		'l3: loop {
			'b8: {
				v34 = a0.wrapping_add(((v28.wrapping_add(8u32) as u64)));
				v35 = (((v34 as u64)) as *const u32).read_unaligned();
				v40 = if any(&v1) { v28.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v35)))) } else { v29 };
				v43 = (((a0.wrapping_add(((v28 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v43 == 2u32)) {
					'b11: {
						v48 = (((v34 as u64)) as *const u32).read_unaligned();
						v51 = a0.wrapping_add(((v28.wrapping_add(12u32) as u64)));
						v52 = (((v51 as u64)) as *const u32).read_unaligned();
						v56 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v57 = any(&v1);
						if v57 {
							if ((0u32 < v48)) {
								(v64, v65, v66) = (0u32, 0u32, 0u32);
								'l14: loop {
									'b26: {
										v73 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v64)))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v73 == 6u32)) {
											v86 = if any(&v1) { 1u32 } else { v65 };
											v89 = v86;
											break 'b26;
										} else {
											v89 = v65;
											break 'b26;
										}
									}
									'b35: {
										if ((v73 == 1u32)) {
											v94 = if any(&v1) { ((v66 | 1u32.wrapping_shl(v64 as u32))) } else { v66 };
											v97 = v94;
											break 'b35;
										} else {
											v97 = v66;
											break 'b35;
										}
									}
									if v57 {
										v100 = if any(&v1) { v64.wrapping_add(1u32) } else { v64 };
										if v57 {
											if ((v100 < v48)) {
												(v64, v65, v66) = (v100, v89, v97);
												continue 'l14;
											} else {
												(v76, v77) = (v89, v97);
												break 'b11;
											}
										} else {
											(v76, v77) = (v89, v97);
											break 'b11;
										}
									} else {
										(v76, v77) = (v89, v97);
										break 'b11;
									}
								}
							} else {
								(v76, v77) = (0u32, 0u32);
								break 'b11;
							}
						} else {
							(v76, v77) = (0u32, 0u32);
							break 'b11;
						}
					}
					'b23: {
						if ((((v52 & 255u32)) == 255u32)) {
							if ((v76 == 0u32)) {
								if ((v77 != 0u32)) {
									if ((v56 != 4294967295u32)) {
										'b40: {
											v118 = v24.wrapping_sub(1u32).wrapping_sub(v30);
											if ((v118 < 8u32)) {
												v125 = if any(&v1) { v118 } else { v31 };
												v129 = v125;
												break 'b40;
											} else {
												v127 = if any(&v1) { 8u32 } else { v31 };
												v129 = v127;
												break 'b40;
											}
										}
										if v57 {
											if ((1u32 <= v129)) {
												(v131, v132, v133) = (v40, 1u32, 0u32);
												'l49: loop {
													'b54: {
														v136 = (((a0.wrapping_add(((v131 as u64))) as u64)) as *const u32).read_unaligned();
														v140 = (((a0.wrapping_add(((v131.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v136 != 3u32)) {
															if ((v136 != 4u32)) {
																if ((v136 != 5u32)) {
																	(v122, v123) = (v133, v129);
																	break 'b23;
																} else {
																	break 'b54;
																}
															} else {
																break 'b54;
															}
														} else {
															break 'b54;
														}
													}
													'b61: {
														if v57 {
															'b64: {
																v160 = (((a0.wrapping_add(((v131.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																v161 = i042f65d905acc77c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v131, v56, 1u32);
																v163 = (v160 & ((!v161)));
																if ((v136 == 3u32)) {
																	if ((((v140.wrapping_shr(16u32 as u32) & 1u32)) == 0u32)) {
																		if ((((v140 & 255u32)) == 255u32)) {
																			v179 = i5659b862d0c5a37a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v131);
																			if ((!v179)) {
																				if ((v163 != 0u32)) {
																					v186 = i042f65d905acc77c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v131, v56, 0u32);
																					if ((((v186 & v77)) == v77)) {
																						v194 = if any(&v1) { ((v133 | 1u32.wrapping_shl(v132.wrapping_sub(1u32) as u32))) } else { v133 };
																						v197 = v194;
																						break 'b64;
																					} else {
																						v197 = v133;
																						break 'b64;
																					}
																				} else {
																					v197 = v133;
																					break 'b64;
																				}
																			} else {
																				v197 = v133;
																				break 'b64;
																			}
																		} else {
																			v197 = v133;
																			break 'b64;
																		}
																	} else {
																		v197 = v133;
																		break 'b64;
																	}
																} else {
																	v197 = v133;
																	break 'b64;
																}
															}
															v201 = (((a0.wrapping_add(((v131.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v206 = if any(&v1) { v131.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v201)))) } else { v131 };
															(v167, v168) = (v206, v197);
															break 'b61;
														} else {
															(v167, v168) = (v131, v133);
															break 'b61;
														}
													}
													if v57 {
														v209 = if any(&v1) { v132.wrapping_add(1u32) } else { v132 };
														if v57 {
															if ((v209 <= v129)) {
																(v131, v132, v133) = (v167, v209, v168);
																continue 'l49;
															} else {
																(v122, v123) = (v168, v129);
																break 'b23;
															}
														} else {
															(v122, v123) = (v168, v129);
															break 'b23;
														}
													} else {
														(v122, v123) = (v168, v129);
														break 'b23;
													}
												}
											} else {
												(v122, v123) = (0u32, v129);
												break 'b23;
											}
										} else {
											(v122, v123) = (0u32, v129);
											break 'b23;
										}
									} else {
										(v122, v123) = (0u32, v31);
										break 'b23;
									}
								} else {
									(v122, v123) = (0u32, v31);
									break 'b23;
								}
							} else {
								(v122, v123) = (0u32, v31);
								break 'b23;
							}
						} else {
							(v122, v123) = (0u32, v31);
							break 'b23;
						}
					}
					if v57 {
						v218 = (v52 & ((!33423360u32)));
						(((v51 as u64)) as *mut u32).write_unaligned(((v218 | v122.wrapping_shl(17u32 as u32))));
						v60 = v123;
						break 'b8;
					} else {
						v60 = v123;
						break 'b8;
					}
				} else {
					v60 = v31;
					break 'b8;
				}
			}
			v61 = if any(&v1) { v40 } else { v28 };
			v62 = any(&v1);
			if v62 {
				v225 = if any(&v1) { v30.wrapping_add(1u32) } else { v30 };
				if v62 {
					if ((v225 < v24)) {
						(v28, v29, v30, v31) = (v61, v40, v225, v60);
						continue 'l3;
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

/// `order_fences_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ccd0ecf23f661df(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	v4 = k;
	v44 = (l64(a3)[first(&v4)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v4, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7936);
		v51 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 47104);
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v56 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
		v58 = ceq_r(v56, splat(4294967295u32 as u32));
		v59 = and_r(v4, v58);
		v60 = bic_r(v4, v59);
		v61 = any(&v60);
		if v61 {
			'b7: {
				v65 = (words1(v56)[first(&v60)] as u32);
				v66 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v60, a5, a3, v65);
				v68 = lda_u32(add64(a3, splat64(12u64 as u64)), v60);
				v73 = bsl_w(v60, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v56, v68), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v75 = lda_u32(add64(a3, splat64(16u64 as u64)), v60);
				v79 = bsl_w(v60, add64(splat64(a2 as u64), cat_w(mul_r(v56, v75), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v85 = mul64(cat_w(mul_r(v56, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v87 = bsl_w(v60, add64(splat64(a4 as u64), v85), splat64(a4 as u64));
				v89 = bsl_w(v60, add64(splat64(a5 as u64), v85), splat64(a5 as u64));
				v92 = add_r(mul_r(sub_r(splat(a27 as u32), v66), splat(16u32 as u32)), a28);
				v93 = lda_u32(a3, v60);
				v98 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(0u32 as u32), v93), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60);
				v99 = cge_r(v92, v98);
				v100 = v99;
				v101 = bic_r(v60, v100);
				v102 = any(&v101);
				if v102 {
					v106 = lda_u32(add64(v89, splat64(360u64 as u64)), v101);
					v107 = cne_r(v106, splat(0u32 as u32));
					v108 = v107;
					v109 = bic_r(v101, v108);
					v111 = lda_u32(add64(v89, splat64(364u64 as u64)), v109);
					v114 = bsl_r(v101, orr_r(v107, cne_r(v111, splat(0u32 as u32))), v99);
					v117 = v114;
					break 'b7;
				} else {
					v117 = v99;
					break 'b7;
				}
			}
			v118 = v117;
			v119 = and_r(v60, v118);
			v120 = orr_r(v59, v119);
			v121 = bic_r(v60, v120);
			v122 = any(&v121);
			if v122 {
				v124 = fla(cx.fp as u64 + 19968, 144);
				v125 = fla(cx.fp as u64 + 24576, 144);
				v126 = (l64(v73)[first(&v121)] as u64);
				v127 = (l64(v79)[first(&v121)] as u64);
				i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v121, v50, v126, v127);
				v129 = fla(cx.fp as u64 + 44544, 144);
				cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v121, 144);
				cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v121, 144);
				v133 = lda_u32(add64(v73, splat64(4u64 as u64)), v121);
				v134 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v121, v50, v133);
				v135 = fla(cx.fp as u64 + 20092, 144);
				v136 = ld_u32(((cx.fp as u64 + 20092)) as *const u8, iota(0), 144);
				v140 = add64(v134, cat_w(add_r(v136, mul_r(splat(8u32 as u32), v92)), R([vdupq_n_u32(0); 1])));
				v141 = fla(cx.fp as u64 + 20088, 144);
				v142 = ld_u32(((cx.fp as u64 + 20088)) as *const u8, iota(0), 144);
				v148 = lda_u32(add64(v134, cat_w(add_r(v142, mul_r(mul_r(splat(4u32 as u32), v92), splat(64u32 as u32))), R([vdupq_n_u32(0); 1]))), v121);
				v149 = fla(cx.fp as u64 + 20048, 144);
				v150 = ld_u32(((cx.fp as u64 + 20048)) as *const u8, iota(0), 144);
				v151 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v121, v124, v148, v150);
				sta_u64(v140, v121, v151);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i18d5dd779241a891(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_filter_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d152051e4ebf252(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i4dcb4c48459b1c0c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d5531da03ad08ce(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v13: R<1>;
	let mut v17: i64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u32;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	'b3: {
		v1 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v17 = 0i64;
		v20 = a6.wrapping_add(324u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a7), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a1, v28);
		v31 = cne_r(v29, splat(0u32 as u32));
		v32 = and_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla(cx.fp as u64 + 9216, 280);
			i81f4a9d36bcc26ba(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v32, a0, a1, a4, a6, a7, a5);
			v37 = fla(cx.fp as u64 + 47104, 280);
			cpy(at((cx.fp as u64 + 9216), iota(0), 280), at((cx.fp as u64 + 47104), iota(0), 280), &v32, 280);
			v43 = i416d281aabd0b3b8(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v32, v35, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v46, v47) = (v32, v43);
			break 'b3;
		} else {
			(v46, v47) = (v13, splat64(v17 as u64));
			break 'b3;
		}
	}
	'b6: {
		v48 = bic_r(v1, v46);
		v49 = any(&v48);
		if v49 {
			v51 = (((v20 as u64)) as *const u32).read_unaligned();
			v55 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v51 as u32), a7), splat(1u32 as u32))));
			v58 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v48, v55), 1);
			v59 = fla(cx.fp as u64 + 18432, 168);
			v60 = fla(cx.fp as u64 + 23808, 168);
			ibd8570d63b2b4a36(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v48, a0, a2, v58, a3);
			v62 = fla(cx.fp as u64 + 41472, 168);
			cpy(at((cx.fp as u64 + 23808), iota(0), 168), at((cx.fp as u64 + 41472), iota(0), 168), &v48, 168);
			cpy(at((cx.fp as u64 + 18432), iota(0), 168), at((cx.fp as u64 + 23808), iota(0), 168), &v48, 168);
			v68 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v58), splat(0u32 as u32))));
			v71 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v48, v68), 1);
			v72 = v71;
			v77 = i2334cd2c266d7603(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v48, splat64(a1 as u64), v59, v72, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v78 = bsl_w(v48, v77, v47);
			v81 = v78;
			break 'b6;
		} else {
			v81 = v47;
			break 'b6;
		}
	}
	return v81;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d5cc4cb6bc44090(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i203b36e2834a7d44(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10 as u64), a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = i203b36e2834a7d44(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v17 as u64), a1);
			v20 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10.wrapping_add(8u64) as u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10.wrapping_add(72u64) as u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}


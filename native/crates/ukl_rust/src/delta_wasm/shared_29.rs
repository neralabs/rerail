//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `po_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i58f1e557444b2742(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v89: R<4>;
	let mut v93: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v142: u64;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v159: R<4>;
	let mut v163: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v187: R<4>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v215: R<2>;
	let mut v218: R<4>;
	let mut v221: R<2>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v240: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v258: R<2>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	'b5: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v24 = fla((cx.fp as u64).wrapping_add(9472), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(9480), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v28 = fla((cx.fp as u64).wrapping_add(9488), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(9496), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v32 = fla((cx.fp as u64).wrapping_add(9504), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v34 = fla((cx.fp as u64).wrapping_add(9512), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(9516), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v38 = i0b434530b43b987a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v39 = fla((cx.fp as u64).wrapping_add(11264), 4);
		v40 = i2f3a3e4fdb9a140b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2, a3, v39);
		v41 = add64(a1, splat64(16u64 as u64));
		v42 = lda_u64(v41, v2);
		v43 = add64(a1, splat64(56u64 as u64));
		v44 = lda_u32(v43, v2);
		v45 = add_r(v44, splat(1448u32 as u32));
		v50 = lda_u32(add64(v42, cat_w(add_r(v45, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v2);
		v51 = ceq_r(v50, v40);
		v52 = lda_u64(v41, v2);
		v53 = lda_u32(v43, v2);
		v54 = add_r(v53, splat(936u32 as u32));
		v59 = lda_u64(add64(v52, cat_w(add_r(v54, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v2);
		v60 = i4200cf5ebe95aede(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v61 = ceq_r(v60, R([vdupq_n_u32(0); 2]));
		v62 = v61;
		v63 = and_r(v2, v62);
		v64 = any(&v63);
		if v64 {
			'b6: {
				v66 = lda_u64(a1, v63);
				v68 = lda_u32(add64(a0, splat64(180u64 as u64)), v63);
				v70 = lda_u64(add64(a1, splat64(24u64 as u64)), v63);
				v72 = lda_u64(add64(a1, splat64(32u64 as u64)), v63);
				v73 = if415fbe86887d4b9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v63, a0, v70, v72, a2);
				v74 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v63, a0, v68, v73);
				v75 = fla((cx.fp as u64).wrapping_add(32000), 80);
				v76 = (l64(a0)[first(&v63) & 7] as u64);
				v78 = eq64(a0, splat64(v76 as u64));
				v79 = bic_r(v63, v78);
				v80 = any(&v79);
				if v80 {
					ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v63, a0, v74);
					v89 = fla((cx.fp as u64).wrapping_add(44032), 80);
					cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(44032), &v63, 80);
					break 'b6;
				} else {
					i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v63, v76, v74);
					v93 = fla((cx.fp as u64).wrapping_add(44032), 80);
					cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(44032), &v63, 80);
					break 'b6;
				}
			}
			v96 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v63, v75, v73, splat(4u32 as u32));
			v97 = if65833995c6fc834(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v63, v66, v96);
			v98 = bsl_r(v63, v97, v61);
			v83 = v98;
			break 'b5;
		} else {
			v83 = v61;
			break 'b5;
		}
	}
	'b9: {
		v84 = v83;
		v85 = and_r(v2, v84);
		v86 = any(&v85);
		if v86 {
			{ let i = words2(iota(0)); stj_u32(v85, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v101 = v51;
			v102 = and_r(v85, v101);
			v103 = bic_r(v85, v101);
			v105 = lt64(v59, splat64(65536u64 as u64));
			v106 = bic_r(v102, v105);
			{ let i = words2(iota(0)); stj_u64(v85, bsl_w(v103, splat64(65536u64 as u64), bsl_w(v106, splat64(65536u64 as u64), v59)), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v85, orr_r(bsl_r(v103, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v113 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			{ let i = words2(iota(0)); stj_u64(v85, v113, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v115 = fla((cx.fp as u64).wrapping_add(14336), 48);
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v85, 48);
			v119 = v85;
			break 'b9;
		} else {
			v119 = v14;
			break 'b9;
		}
	}
	v120 = bic_r(v2, v119);
	v121 = any(&v120);
	if v121 {
		'b16: {
			v123 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v124 = fla((cx.fp as u64).wrapping_add(12800), 4);
			v125 = iccd293caceb2e865(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v120, a0, a1, a2, v123, v124);
			v126 = ceq_r(v125, splat(4294967295u32 as u32));
			v127 = v126;
			v128 = and_r(v120, v127);
			v129 = any(&v128);
			if v129 {
				'b17: {
					v132 = lda_u64(a1, v128);
					v134 = lda_u32(add64(a0, splat64(180u64 as u64)), v128);
					v136 = lda_u64(add64(a1, splat64(24u64 as u64)), v128);
					v138 = lda_u64(add64(a1, splat64(32u64 as u64)), v128);
					v139 = if415fbe86887d4b9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v128, a0, v136, v138, a2);
					v140 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v128, a0, v134, v139);
					v141 = fla((cx.fp as u64).wrapping_add(32000), 80);
					v142 = (l64(a0)[first(&v128) & 7] as u64);
					v144 = eq64(a0, splat64(v142 as u64));
					v145 = bic_r(v128, v144);
					v146 = any(&v145);
					if v146 {
						ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v128, a0, v140);
						v159 = fla((cx.fp as u64).wrapping_add(44032), 80);
						cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(44032), &v128, 80);
						break 'b17;
					} else {
						i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v128, v142, v140);
						v163 = fla((cx.fp as u64).wrapping_add(44032), 80);
						cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(44032), &v128, 80);
						break 'b17;
					}
				}
				v166 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v128, v141, v139, splat(5u32 as u32));
				v167 = i0b434530b43b987a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v128, a0, a1, a2);
				v168 = iabe8cc8c17c29fb6(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v128, v132, v166, v167);
				v170 = bsl_r(v128, cne_r(v168, splat(4294967295u32 as u32)), v126);
				v149 = v170;
				break 'b16;
			} else {
				v149 = v126;
				break 'b16;
			}
		}
		v150 = v149;
		v151 = and_r(v120, v150);
		v152 = fla((cx.fp as u64).wrapping_add(14336), 48);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v151, 48);
		v154 = orr_r(v119, v151);
		v155 = bic_r(v120, v154);
		v156 = any(&v155);
		if v156 {
			'b24: {
				v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v174 = cne_r(v172, splat(4294967295u32 as u32));
				v175 = and_r(v155, v174);
				v176 = bic_r(v155, v174);
				v177 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v178 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
				v179 = bsl_r(v176, v178, v177);
				v180 = fla((cx.fp as u64).wrapping_add(11520), 4);
				v181 = i46c35b77b41b059a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v155, v38, v40, v180);
				{ let i = words2(iota(0)); stj_u32(v155, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v183 = i40d1819abed9017b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v155, a0, v179, 0u64, 0u32);
				{ let i = words2(iota(0)); stj_u64(v155, v183, |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v185 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
				v187 = i96e8ece5f9396a3b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v155, a0, v179, v181, v185, add64(v24, splat64(32u64 as u64)));
				{ let i = words2(iota(0)); stj_u64(v155, v187, |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v189 = i4200cf5ebe95aede(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v155, a0, a1, a2);
				v191 = ceq_r(v189, R([vdupq_n_u32(0); 2]));
				v192 = and_r(v155, v191);
				v193 = any(&v192);
				if v193 {
					'b25: {
						{ let i = words2(iota(0)); stj_u64(v192, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words2(iota(0)); stj_u32(v192, splat(5u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v198 = v51;
						v199 = and_r(v192, v198);
						v200 = any(&v199);
						if v200 {
							v208 = lt64(v59, splat64(65536u64 as u64));
							v209 = bic_r(v199, v208);
							{ let i = words2(iota(0)); stj_u64(v199, bsl_w(v209, splat64(65536u64 as u64), v59), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words2(iota(0)); stj_u32(v199, splat(7u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b25;
						} else {
							break 'b25;
						}
					}
					v215 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u32(v192, orr_r(v215, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v218 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v192, v218, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v192, 48);
					v221 = orr_r(v154, v192);
					v203 = v221;
					break 'b24;
				} else {
					v203 = v154;
					break 'b24;
				}
			}
			v204 = bic_r(v155, v203);
			v205 = any(&v204);
			if v205 {
				'b32: {
					v223 = ld_u64(((cx.fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v224 = fla((cx.fp as u64).wrapping_add(13568), 4);
					v225 = ib2ea959fba05b058(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v204, a0, a1, a2, v179, v40, v223, v224);
					v226 = v51;
					v227 = bic_r(v204, v226);
					{ let i = words2(iota(0)); stj_u64(v204, bsl_w(v227, v225, v59), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v230 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13568)) as *const u32).add(4 * r))));
					{ let i = words2(iota(0)); stj_u32(v204, bsl_r(v227, v230, splat(7u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v233 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v235 = cne_r(v233, splat(0u32 as u32));
					v236 = and_r(v204, v235);
					v237 = any(&v236);
					if v237 {
						'b33: {
							v240 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v242 = lt64(splat64(65536u64 as u64), v240);
							v243 = and_r(v236, v242);
							v244 = any(&v243);
							if v244 {
								{ let i = words2(iota(0)); stj_u64(v243, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v258 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						{ let i = words2(iota(0)); stj_u32(v236, orr_r(v258, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b36: {
					v247 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v204, v247, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v249 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v251 = cne_r(v249, splat(0u32 as u32));
					v252 = bic_r(v204, v251);
					v253 = any(&v252);
					if v253 {
						v262 = i74d9974b616b88ed(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v252, a0, a1, a2, a3, v225);
						v263 = bsl_w(v252, v262, splat64(18446744073709551615u64 as u64));
						v266 = v263;
						break 'b36;
					} else {
						v266 = splat64(18446744073709551615u64 as u64);
						break 'b36;
					}
				}
				'b39: {
					v268 = ne64(v266, splat64(18446744073709551615u64 as u64));
					v269 = and_r(v204, v268);
					v270 = any(&v269);
					if v270 {
						{ let i = words2(iota(0)); stj_u64(v269, v266, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b39;
					} else {
						break 'b39;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v204, 48);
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

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i58fa540c2080add8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v27: R<2>;
	let mut v58: R<2>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: R<2>;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v144: R<2>;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: u64;
	let mut v157: u64;
	let mut v160: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v171: R<2>;
	let mut v172: u32;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v182: u32;
	let mut v185: u32;
	let mut v189: u32;
	let mut v193: u32;
	let mut v194: bool;
	let mut v245: bool;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v295: R<2>;
	let mut v296: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v254: u32;
	let mut v257: u64;
	let mut v258: u32;
	let mut v260: bool;
	let mut v297: bool;
	let mut v210: u32;
	let mut v214: u32;
	let mut v215: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<2>;
	let mut v265: u32;
	let mut v270: u32;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v345: R<2>;
	let mut v346: u32;
	let mut v233: bool;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v224: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v306: u32;
	let mut v310: u32;
	let mut v311: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v317: u32;
	let mut v319: bool;
	let mut v347: bool;
	let mut v238: R<2>;
	let mut v240: u32;
	let mut v284: u32;
	let mut v322: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v380: R<2>;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v356: u32;
	let mut v360: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v387: bool;
	let mut v292: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v402: u32;
	let mut v405: u32;
	let mut v409: u32;
	let mut v413: u32;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v342: u32;
	let mut v377: u32;
	let mut v422: bool;
	let mut v433: R<2>;
	let mut v434: u32;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v562: u32;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v440: bool;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v575: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v550: u32;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v453: u32;
	let mut v457: u32;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v471: u32;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v477: u32;
	let mut v592: u32;
	let mut v595: u32;
	let mut v599: u32;
	let mut v603: u32;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v611: R<2>;
	let mut v612: u64;
	let mut v614: u32;
	let mut v615: u64;
	let mut v617: u64;
	let mut v619: i64;
	let mut v620: i32;
	let mut v622: u32;
	let mut v625: i64;
	let mut v626: u32;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v931: u64;
	let mut v932: u32;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: bool;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v650: bool;
	let mut v664: R<2>;
	let mut v665: u32;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v973: u64;
	let mut v975: u32;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: bool;
	let mut v547: u32;
	let mut v498: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v674: bool;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v983: u64;
	let mut v506: bool;
	let mut v509: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v928: u32;
	let mut v523: u32;
	let mut v527: u32;
	let mut v528: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v534: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v682: u32;
	let mut v687: u32;
	let mut v691: u32;
	let mut v692: u32;
	let mut v696: u32;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v710: u32;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v716: u32;
	let mut v540: bool;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v545: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v738: u64;
	let mut v739: u32;
	let mut v742: R<2>;
	let mut v743: u32;
	let mut v744: R<2>;
	let mut v925: u32;
	let mut v745: bool;
	let mut v773: bool;
	let mut v747: R<2>;
	let mut v777: R<2>;
	let mut v780: R<2>;
	let mut v748: R<2>;
	let mut v753: R<2>;
	let mut v754: bool;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v762: u64;
	let mut v763: u32;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: u32;
	let mut v768: R<2>;
	let mut v769: u32;
	let mut v771: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: bool;
	let mut v809: R<2>;
	let mut v811: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v785: bool;
	let mut v888: R<2>;
	let mut v889: u32;
	let mut v890: R<2>;
	let mut v825: R<2>;
	let mut v827: R<2>;
	let mut v832: bool;
	let mut v793: u32;
	let mut v795: R<2>;
	let mut v798: R<2>;
	let mut v891: bool;
	let mut v837: u32;
	let mut v838: u32;
	let mut v839: bool;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v845: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: bool;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: bool;
	let mut v893: R<2>;
	let mut v851: bool;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: bool;
	let mut v805: u32;
	let mut v901: R<2>;
	let mut v904: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: bool;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v861: R<2>;
	let mut v867: R<2>;
	let mut v914: u32;
	let mut v917: R<2>;
	let mut v919: R<4>;
	let mut v920: R<2>;
	let mut v868: bool;
	let mut v873: R<2>;
	let mut v875: R<2>;
	let mut v881: R<2>;
	let mut v883: R<2>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (cx.fp as u64).wrapping_add(7936);
	v89 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v91 = (cx.fp as u64).wrapping_add(61440);
	core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 176);
	core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v98 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v116 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
			v121 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v116, splat(v121 as u32));
			v123 = v122;
			v124 = bic_r(v27, v123);
			v125 = any(&v124);
			if v125 {
				'b8: {
					v128 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v129 = (v128 != 0u32);
					if v129 {
						v144 = splat(if v129 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v140 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v142 = bsl_r(v124, splat(if ((v140 != 0u32)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v144 = v142;
						break 'b8;
					}
				}
				v145 = bsl_r(v124, v144, v122);
				v132 = v145;
				break 'b7;
			} else {
				v132 = v122;
				break 'b7;
			}
		}
		v133 = v132;
		v134 = and_r(v27, v133);
		v135 = bic_r(v27, v134);
		v136 = any(&v135);
		if v136 {
			v148 = cne_r(v116, splat(0u32 as u32));
			v149 = and_r(v135, v148);
			v150 = orr_r(v134, v149);
			v151 = bic_r(v135, v150);
			v152 = any(&v151);
			if v152 {
				v155 = (cx.fp as u64).wrapping_add(26880);
				idca692cf6ee881ee(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v105);
				v157 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v157 as u64) as *const u8, (v155 as u64) as *mut u8, 216);
				v160 = (((v155.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v162 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v163 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v162);
				v164 = id6ef84928ce932ee(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v105);
				v166 = (((v163.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v167 = v163.wrapping_add(504u64);
				v168 = (((v167 as u64)) as *const u32).read_unaligned();
				(v171, v172) = (v151, 0u32);
				'l13: loop {
					'b18: {
						v173 = any(&v171);
						if v173 {
							v176 = splat(if ((v172 < v164)) { u32::MAX } else { 0 });
							v177 = and_r(v171, v176);
							v178 = any(&v177);
							if v178 {
								'b23: {
									v182 = 2784u32.wrapping_add(16u32.wrapping_mul(v172));
									v185 = (((v163.wrapping_add(((v182 as u64))) as u64)) as *const u32).read_unaligned();
									v189 = (((v163.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v193 = (((v163.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v194 = (v193 == 0u32);
									if v194 {
										v198 = bsl_r(v177, splat(if ((v189 > 0u32)) { u32::MAX } else { 0 }), splat(if v194 { u32::MAX } else { 0 }));
										v201 = v198;
										break 'b23;
									} else {
										v201 = splat(if v194 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								'b35: {
									v202 = v201;
									v203 = and_r(v177, v202);
									v204 = any(&v203);
									if v204 {
										'b40: {
											v210 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v185)) as u64))) as u64)) as *const u32).read_unaligned();
											v214 = (((v163.wrapping_add(((v210.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = (v214 != 0u32);
											v216 = splat(if v215 { u32::MAX } else { 0 });
											v217 = and_r(v203, v216);
											v218 = any(&v217);
											if v218 {
												v233 = i82956a2cc830246d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v217, v163, v210);
												v234 = bsl_r(v217, splat(if v233 { u32::MAX } else { 0 }), splat(if v215 { u32::MAX } else { 0 }));
												v237 = v234;
												break 'b40;
											} else {
												v237 = splat(if v215 { u32::MAX } else { 0 });
												break 'b40;
											}
										}
										v238 = bsl_r(v203, v237, splat(if false { u32::MAX } else { 0 }));
										v221 = v238;
										break 'b35;
									} else {
										v221 = splat(if false { u32::MAX } else { 0 });
										break 'b35;
									}
								}
								v224 = v163.wrapping_add(((v182.wrapping_add(8u32) as u64)));
								v225 = v221;
								v226 = bic_r(v177, v225);
								v228 = (words2(bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32)))[first(&v177) & 7] as u32);
								(((v224 as u64)) as *mut u32).write_unaligned(v228);
								v230 = bic_r(v177, v150);
								v231 = any(&v230);
								if v231 {
									v240 = v172.wrapping_add(1u32);
									(v171, v172) = (v230, v240);
									continue 'l13;
								} else {
									(v243, v244) = (v151, 0u32);
									break 'b18;
								}
							} else {
								(v243, v244) = (v151, 0u32);
								break 'b18;
							}
						} else {
							(v243, v244) = (v151, 0u32);
							break 'b18;
						}
					}
					'l18: loop {
						'b26: {
							v245 = any(&v243);
							if v245 {
								v248 = splat(if ((v244 < v164)) { u32::MAX } else { 0 });
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									'b36: {
										v254 = 2784u32.wrapping_add(16u32.wrapping_mul(v244));
										v257 = v163.wrapping_add(((v254.wrapping_add(8u32) as u64)));
										v258 = (((v257 as u64)) as *const u32).read_unaligned();
										v260 = (((v258 & 1u32)) != 0u32);
										if v260 {
											v265 = (((v163.wrapping_add(((v254 as u64))) as u64)) as *const u32).read_unaligned();
											v270 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v265)) as u64))) as u64)) as *const u32).read_unaligned();
											v274 = (((v163.wrapping_add(((v270.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v275 = i7f8808af1332058f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v249, v163, v164, v166, v274, v274);
											v276 = bsl_r(v249, splat(if v275 { u32::MAX } else { 0 }), splat(if v260 { u32::MAX } else { 0 }));
											v279 = v276;
											break 'b36;
										} else {
											v279 = splat(if v260 { u32::MAX } else { 0 });
											break 'b36;
										}
									}
									'b49: {
										v280 = v279;
										v281 = and_r(v249, v280);
										v282 = any(&v281);
										if v282 {
											v284 = (((v257 as u64)) as *const u32).read_unaligned();
											(((v257 as u64)) as *mut u32).write_unaligned(((v284 | 2u32)));
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v289 = bic_r(v249, v150);
									v290 = any(&v289);
									if v290 {
										v292 = v244.wrapping_add(1u32);
										(v243, v244) = (v289, v292);
										continue 'l18;
									} else {
										(v295, v296) = (v151, 0u32);
										break 'b26;
									}
								} else {
									(v295, v296) = (v151, 0u32);
									break 'b26;
								}
							} else {
								(v295, v296) = (v151, 0u32);
								break 'b26;
							}
						}
						'l26: loop {
							'b39: {
								v297 = any(&v295);
								if v297 {
									v300 = splat(if ((v296 < v164)) { u32::MAX } else { 0 });
									v301 = and_r(v295, v300);
									v302 = any(&v301);
									if v302 {
										'b50: {
											v306 = 2784u32.wrapping_add(16u32.wrapping_mul(v296));
											v310 = (((v163.wrapping_add(((v306.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v311 = (v310 == 0u32);
											v312 = splat(if v311 { u32::MAX } else { 0 });
											v313 = and_r(v301, v312);
											v317 = (((base_on(&v313, (v163.wrapping_add(((v306.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v319 = (v311 & ((v317 > 0u32)));
											if v319 {
												v322 = ieb31bae5a8fe2545(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v301, v163, v164, v166, v296);
												v323 = bsl_r(v301, splat(if v322 { u32::MAX } else { 0 }), splat(if v319 { u32::MAX } else { 0 }));
												v326 = v323;
												break 'b50;
											} else {
												v326 = splat(if v319 { u32::MAX } else { 0 });
												break 'b50;
											}
										}
										'b62: {
											v327 = v326;
											v328 = and_r(v301, v327);
											v329 = any(&v328);
											if v329 {
												v333 = v163.wrapping_add(((v306.wrapping_add(8u32) as u64)));
												v334 = (((v333 as u64)) as *const u32).read_unaligned();
												(((v333 as u64)) as *mut u32).write_unaligned(((v334 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v339 = bic_r(v301, v150);
										v340 = any(&v339);
										if v340 {
											v342 = v296.wrapping_add(1u32);
											(v295, v296) = (v339, v342);
											continue 'l26;
										} else {
											(v345, v346) = (v151, 0u32);
											break 'b39;
										}
									} else {
										(v345, v346) = (v151, 0u32);
										break 'b39;
									}
								} else {
									(v345, v346) = (v151, 0u32);
									break 'b39;
								}
							}
							'l39: loop {
								'b53: {
									v347 = any(&v345);
									if v347 {
										v350 = splat(if ((v346 < v164)) { u32::MAX } else { 0 });
										v351 = and_r(v345, v350);
										v352 = any(&v351);
										if v352 {
											'b63: {
												v356 = 2784u32.wrapping_add(16u32.wrapping_mul(v346));
												v360 = (((v163.wrapping_add(((v356.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v363 = splat(if ((((v360 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v364 = and_r(v351, v363);
												v365 = any(&v364);
												if v365 {
													(((v163.wrapping_add(((v356.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v374 = bic_r(v351, v150);
											v375 = any(&v374);
											if v375 {
												v377 = v346.wrapping_add(1u32);
												(v345, v346) = (v374, v377);
												continue 'l39;
											} else {
												(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v387 = any(&v380);
										if v387 {
											v396 = splat(if ((v381 < v164)) { u32::MAX } else { 0 });
											v397 = and_r(v380, v396);
											v398 = any(&v397);
											if v398 {
												'b76: {
													v402 = 2784u32.wrapping_add(16u32.wrapping_mul(v381));
													v405 = (((v163.wrapping_add(((v402 as u64))) as u64)) as *const u32).read_unaligned();
													v409 = (((v163.wrapping_add(((v402.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v413 = (((v163.wrapping_add(((v402.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v415 = splat(if ((v413 != 0u32)) { u32::MAX } else { 0 });
													v416 = and_r(v397, v415);
													v417 = bic_r(v397, v416);
													v418 = bic_r(v417, v150);
													v419 = any(&v418);
													if v419 {
														v422 = i2515cbbca9e2199f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v418, v163, v164, v166, v381);
														(v433, v434, v435, v436, v437, v438, v439) = (v418, 0u32, v382, v383, v384, v385, v386);
														'l75: loop {
															v440 = any(&v433);
															if v440 {
																v443 = splat(if ((v434 < v409)) { u32::MAX } else { 0 });
																v444 = and_r(v433, v443);
																v445 = any(&v444);
																if v445 {
																	'b101: {
																		'b97: {
																			v453 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v405.wrapping_add(v434))) as u64))) as u64)) as *const u32).read_unaligned();
																			v457 = (((v163.wrapping_add(((v453.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v459 = splat(if ((v457 == 0u32)) { u32::MAX } else { 0 });
																			v460 = and_r(v444, v459);
																			v461 = bic_r(v444, v460);
																			v463 = splat(if ((v457 == 2u32)) { u32::MAX } else { 0 });
																			v464 = and_r(v461, v463);
																			v465 = bsl_r(v464, splat(3u32 as u32), splat(0u32 as u32));
																			v466 = orr_r(v460, v464);
																			v467 = bic_r(v461, v466);
																			v471 = (((base_on(&v467, (v163.wrapping_add(((v453.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v473 = splat(if ((v471 == 4294967295u32)) { u32::MAX } else { 0 });
																			v474 = bic_r(v467, v473);
																			v477 = (words2(bsl_r(v467, bsl_r(v474, splat(2u32 as u32), splat(1u32 as u32)), v465))[first(&v444) & 7] as u32);
																			if v422 {
																				if ((v477 == 3u32)) {
																					(v486, v487, v488, v489, v490) = (v435, v436, v437, v438, v439);
																					break 'b101;
																				} else {
																					break 'b97;
																				}
																			} else {
																				break 'b97;
																			}
																		}
																		if v445 {
																			'b115: {
																				if ((v477 == 0u32)) {
																					v498 = bsl_r(v444, add_r(v435, splat(1u32 as u32)), v435);
																					(v502, v503, v504, v505) = (v498, v436, v437, v438);
																					break 'b115;
																				} else {
																					if ((v477 == 1u32)) {
																						v509 = bsl_r(v444, add_r(v436, splat(1u32 as u32)), v436);
																						(v502, v503, v504, v505) = (v435, v509, v437, v438);
																						break 'b115;
																					} else {
																						if ((v477 == 2u32)) {
																							v514 = bsl_r(v444, add_r(v437, splat(1u32 as u32)), v437);
																							(v502, v503, v504, v505) = (v435, v436, v514, v438);
																							break 'b115;
																						} else {
																							v517 = bsl_r(v444, add_r(v438, splat(1u32 as u32)), v438);
																							(v502, v503, v504, v505) = (v435, v436, v437, v517);
																							break 'b115;
																						}
																					}
																				}
																			}
																			'b130: {
																				v506 = (v477 == 2u32);
																				if v506 {
																					'b133: {
																						v523 = (((v163.wrapping_add(((v453.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v527 = (((v163.wrapping_add(((v453.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v528 = (v523 == v527);
																						v529 = splat(if v528 { u32::MAX } else { 0 });
																						v530 = bic_r(v444, v529);
																						v531 = any(&v530);
																						if v531 {
																							v540 = i7f8808af1332058f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v530, v163, v164, v166, v523, v527);
																							v541 = bsl_r(v530, splat(if v540 { u32::MAX } else { 0 }), splat(if v528 { u32::MAX } else { 0 }));
																							v544 = v541;
																							break 'b133;
																						} else {
																							v544 = splat(if v528 { u32::MAX } else { 0 });
																							break 'b133;
																						}
																					}
																					v545 = bsl_r(v444, v544, splat(if v506 { u32::MAX } else { 0 }));
																					v534 = v545;
																					break 'b130;
																				} else {
																					v534 = splat(if v506 { u32::MAX } else { 0 });
																					break 'b130;
																				}
																			}
																			v535 = v534;
																			v536 = and_r(v444, v535);
																			v538 = bsl_r(v536, add_r(v439, splat(1u32 as u32)), v439);
																			(v486, v487, v488, v489, v490) = (v502, v503, v504, v505, v538);
																			break 'b101;
																		} else {
																			(v486, v487, v488, v489, v490) = (v435, v436, v437, v438, v439);
																			break 'b101;
																		}
																	}
																	v491 = bic_r(v444, v150);
																	v492 = any(&v491);
																	if v492 {
																		v547 = v434.wrapping_add(1u32);
																		(v433, v434, v435, v436, v437, v438, v439) = (v491, v547, v486, v487, v488, v489, v490);
																		continue 'l75;
																	} else {
																		(v425, v426, v427, v428, v429) = (v486, v487, v488, v489, v490);
																		break 'b76;
																	}
																} else {
																	(v425, v426, v427, v428, v429) = (v435, v436, v437, v438, v439);
																	break 'b76;
																}
															} else {
																(v425, v426, v427, v428, v429) = (v435, v436, v437, v438, v439);
																break 'b76;
															}
														}
													} else {
														(v425, v426, v427, v428, v429) = (v382, v383, v384, v385, v386);
														break 'b76;
													}
												}
												v430 = bic_r(v397, v150);
												v431 = any(&v430);
												if v431 {
													v550 = v381.wrapping_add(1u32);
													(v380, v381, v382, v383, v384, v385, v386) = (v430, v550, v425, v426, v427, v428, v429);
													continue 'l53;
												} else {
													(v389, v390, v391, v392, v393) = (v425, v426, v427, v429, v428);
													break 'b66;
												}
											} else {
												(v389, v390, v391, v392, v393) = (v382, v383, v384, v386, v385);
												break 'b66;
											}
										} else {
											(v389, v390, v391, v392, v393) = (v382, v383, v384, v386, v385);
											break 'b66;
										}
									}
									if v152 {
										v554 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v389));
										v556 = add_r(v554, mul_r(splat(4u32 as u32), v390));
										v558 = add_r(v556, mul_r(splat(4u32 as u32), v391));
										(v561, v562, v563, v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v392, splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v575 = any(&v561);
												if v575 {
													v586 = splat(if ((v562 < v164)) { u32::MAX } else { 0 });
													v587 = and_r(v561, v586);
													v588 = any(&v587);
													if v588 {
														'b98: {
															v592 = 2784u32.wrapping_add(16u32.wrapping_mul(v562));
															v595 = (((v163.wrapping_add(((v592 as u64))) as u64)) as *const u32).read_unaligned();
															v599 = (((v163.wrapping_add(((v592.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v603 = (((v163.wrapping_add(((v592.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v605 = splat(if ((v603 != 0u32)) { u32::MAX } else { 0 });
															v606 = and_r(v587, v605);
															v607 = any(&v606);
															if v607 {
																v611 = bsl_r(v606, add_r(v563, splat(1u32 as u32)), v563);
																v612 = (cx.fp as u64).wrapping_add(44544);
																core::ptr::copy((v88 as u64) as *const u8, (v612 as u64) as *mut u8, 176);
																v614 = ib4fe5e86441cf403(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v160, v562);
																v615 = (cx.fp as u64).wrapping_add(50944);
																i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v614);
																v617 = (cx.fp as u64).wrapping_add(62976);
																core::ptr::copy((v617 as u64) as *const u8, (v615 as u64) as *mut u8, 80);
																v619 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v615, v562, 0u32);
																v620 = (v619 as i32);
																core::ptr::copy((v88 as u64) as *const u8, (v612 as u64) as *mut u8, 176);
																v622 = ib4fe5e86441cf403(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v160, v562);
																i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v622);
																core::ptr::copy((v617 as u64) as *const u8, (v615 as u64) as *mut u8, 80);
																v625 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v615, v562, 1u32);
																v626 = (v625 as u32);
																v627 = ceq_r(v564, splat(0u32 as u32));
																v629 = orr_r(v627, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v620 as u32).0[r]), vreinterpretq_s32_u32(v565.0[r])))));
																v630 = ceq_r(splat(v620 as u32), v565);
																v634 = orr_r(v629, and_r(v630, clt_r(splat(v626 as u32), v566)));
																v635 = and_r(v606, v634);
																v636 = bsl_r(v635, splat(v620 as u32), v565);
																v637 = bsl_r(v635, splat(v626 as u32), v566);
																v638 = bsl_r(v635, splat(v603 as u32), v564);
																(v641, v642, v643, v644, v645) = (v606, v611, v638, v636, v637);
																break 'b98;
															} else {
																(v641, v642, v643, v644, v645) = (v58, v563, v564, v565, v566);
																break 'b98;
															}
														}
														'b112: {
															v646 = bic_r(v587, v641);
															v647 = bic_r(v646, v150);
															v648 = any(&v647);
															if v648 {
																v650 = i2515cbbca9e2199f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v647, v163, v164, v166, v562);
																(v664, v665, v666, v667, v668, v669, v670, v671, v672, v673) = (v647, 0u32, v567, v568, v569, v570, v571, v572, v573, v574);
																'l111: loop {
																	v674 = any(&v664);
																	if v674 {
																		v677 = splat(if ((v665 < v599)) { u32::MAX } else { 0 });
																		v678 = and_r(v664, v677);
																		v679 = any(&v678);
																		if v679 {
																			'b137: {
																				'b136: {
																					v682 = v595.wrapping_add(v665);
																					v687 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v682)) as u64))) as u64)) as *const u32).read_unaligned();
																					v691 = (((v163.wrapping_add(((v687.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v692 = v687.wrapping_add(48u32);
																					v696 = (((v163.wrapping_add(((v687.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v698 = splat(if ((v696 == 0u32)) { u32::MAX } else { 0 });
																					v699 = and_r(v678, v698);
																					v700 = bic_r(v678, v699);
																					v702 = splat(if ((v696 == 2u32)) { u32::MAX } else { 0 });
																					v703 = and_r(v700, v702);
																					v704 = bsl_r(v703, splat(3u32 as u32), splat(0u32 as u32));
																					v705 = orr_r(v699, v703);
																					v706 = bic_r(v700, v705);
																					v710 = (((base_on(&v706, (v163.wrapping_add(((v687.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v712 = splat(if ((v710 == 4294967295u32)) { u32::MAX } else { 0 });
																					v713 = bic_r(v706, v712);
																					v716 = (words2(bsl_r(v706, bsl_r(v713, splat(2u32 as u32), splat(1u32 as u32)), v704))[first(&v678) & 7] as u32);
																					if v650 {
																						if ((v716 == 3u32)) {
																							(v725, v726, v727, v728, v729, v730, v731, v732) = (v666, v667, v668, v669, v670, v671, v672, v673);
																							break 'b137;
																						} else {
																							break 'b136;
																						}
																					} else {
																						break 'b136;
																					}
																				}
																				if v679 {
																					v738 = v163.wrapping_add(((v687.wrapping_add(8u32) as u64)));
																					v739 = (((v738 as u64)) as *const u32).read_unaligned();
																					(v742, v743, v744) = (v678, 0u32, splat(4294967295u32 as u32));
																					'l142: loop {
																						'b147: {
																							v745 = any(&v742);
																							if v745 {
																								'b148: {
																									v773 = (v743 < 8u32);
																									if v773 {
																										v777 = bsl_r(v742, ceq_r(v744, splat(4294967295u32 as u32)), splat(if v773 { u32::MAX } else { 0 }));
																										v780 = v777;
																										break 'b148;
																									} else {
																										v780 = splat(if v773 { u32::MAX } else { 0 });
																										break 'b148;
																									}
																								}
																								v781 = v780;
																								v782 = and_r(v742, v781);
																								v783 = any(&v782);
																								if v783 {
																									'b161: {
																										v785 = (v739 != 0u32);
																										if v785 {
																											v793 = (((v163.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v743))) as u64))) as u64)) as *const u32).read_unaligned();
																											v795 = bsl_r(v782, splat(if ((v793 == v739)) { u32::MAX } else { 0 }), splat(if v785 { u32::MAX } else { 0 }));
																											v798 = v795;
																											break 'b161;
																										} else {
																											v798 = splat(if v785 { u32::MAX } else { 0 });
																											break 'b161;
																										}
																									}
																									v799 = v798;
																									v800 = and_r(v782, v799);
																									v801 = bsl_r(v800, splat(v743 as u32), v744);
																									v802 = bic_r(v782, v150);
																									v803 = any(&v802);
																									if v803 {
																										v805 = v743.wrapping_add(1u32);
																										(v742, v743, v744) = (v802, v805, v801);
																										continue 'l142;
																									} else {
																										v747 = v801;
																										break 'b147;
																									}
																								} else {
																									v747 = v744;
																									break 'b147;
																								}
																							} else {
																								v747 = v744;
																								break 'b147;
																							}
																						}
																						'b153: {
																							v748 = bic_r(v678, v150);
																							if any(&v748) { (((v163.wrapping_add(((v687.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v747)[last(&v748)] as u32)); }
																							v753 = ceq_r(v747, splat(4294967295u32 as u32));
																							v754 = (v716 == 0u32);
																							v756 = and_r(v753, splat(if v754 { u32::MAX } else { 0 }));
																							v757 = and_r(v748, v756);
																							v759 = bsl_r(v757, add_r(v666, splat(1u32 as u32)), v666);
																							v762 = v163.wrapping_add(((v687.wrapping_add(28u32) as u64)));
																							v763 = (((base_on(&v748, (v762 as u64)) as u64)) as *const u32).read_unaligned();
																							v765 = cgt_r(splat(v763 as u32), v667);
																							v766 = and_r(v748, v765);
																							v767 = (((base_on(&v766, (v762 as u64)) as u64)) as *const u32).read_unaligned();
																							v768 = bsl_r(v766, splat(v767 as u32), v667);
																							v769 = if081202b281e0fbc(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v748, v163, v687);
																							v771 = bsl_r(v748, add_r(v668, splat(v769 as u32)), v668);
																							if v754 {
																								v809 = bsl_r(v748, add_r(v669, splat(1u32 as u32)), v669);
																								v811 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v669));
																								{ let i = words2(v811); stj_u32(v748, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v818, v819, v820, v821, v822) = (v809, v670, v671, v672, v673);
																								break 'b153;
																							} else {
																								if ((v716 == 1u32)) {
																									v825 = bsl_r(v748, add_r(v670, splat(1u32 as u32)), v670);
																									v827 = add_r(v554, mul_r(splat(4u32 as u32), v670));
																									{ let i = words2(v827); stj_u32(v748, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v818, v819, v820, v821, v822) = (v669, v825, v671, v672, v673);
																									break 'b153;
																								} else {
																									'b166: {
																										v832 = (v716 == 2u32);
																										if v832 {
																											'b172: {
																												v837 = (((base_on(&v748, (v163.wrapping_add(((v692.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v838 = (((base_on(&v748, (v738 as u64)) as u64)) as *const u32).read_unaligned();
																												v839 = (v837 == v838);
																												v840 = splat(if v839 { u32::MAX } else { 0 });
																												v841 = bic_r(v748, v840);
																												v842 = any(&v841);
																												if v842 {
																													v851 = i7f8808af1332058f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v841, v163, v164, v166, v837, v838);
																													v852 = bsl_r(v841, splat(if v851 { u32::MAX } else { 0 }), splat(if v839 { u32::MAX } else { 0 }));
																													v855 = v852;
																													break 'b172;
																												} else {
																													v855 = splat(if v839 { u32::MAX } else { 0 });
																													break 'b172;
																												}
																											}
																											v856 = bsl_r(v748, v855, splat(if v832 { u32::MAX } else { 0 }));
																											v845 = v856;
																											break 'b166;
																										} else {
																											v845 = splat(if v832 { u32::MAX } else { 0 });
																											break 'b166;
																										}
																									}
																									'b179: {
																										v846 = v845;
																										v847 = and_r(v748, v846);
																										v848 = bic_r(v748, v846);
																										v849 = any(&v847);
																										if v849 {
																											v859 = bsl_r(v847, add_r(v671, splat(1u32 as u32)), v671);
																											v861 = add_r(v556, mul_r(splat(4u32 as u32), v671));
																											{ let i = words2(v861); stj_u32(v847, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v867 = v859;
																											break 'b179;
																										} else {
																											v867 = v671;
																											break 'b179;
																										}
																									}
																									v868 = any(&v848);
																									if v868 {
																										if v832 {
																											v873 = bsl_r(v848, add_r(v672, splat(1u32 as u32)), v672);
																											v875 = add_r(v556, mul_r(splat(4u32 as u32), v672));
																											{ let i = words2(v875); stj_u32(v848, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v818, v819, v820, v821, v822) = (v669, v670, v867, v873, v673);
																											break 'b153;
																										} else {
																											v881 = bsl_r(v848, add_r(v673, splat(1u32 as u32)), v673);
																											v883 = add_r(v558, mul_r(splat(4u32 as u32), v673));
																											{ let i = words2(v883); stj_u32(v848, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v818, v819, v820, v821, v822) = (v669, v670, v867, v672, v881);
																											break 'b153;
																										}
																									} else {
																										(v818, v819, v820, v821, v822) = (v669, v670, v867, v672, v673);
																										break 'b153;
																									}
																								}
																							}
																						}
																						(v888, v889, v890) = (v748, 0u32, splat(v692 as u32));
																						'l158: loop {
																							'b171: {
																								v891 = any(&v888);
																								if v891 {
																									v896 = splat(if ((v889 < v691)) { u32::MAX } else { 0 });
																									v897 = and_r(v888, v896);
																									v898 = any(&v897);
																									if v898 {
																										v901 = add_r(v890, splat(8u32 as u32));
																										v904 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v897, v901), 1);
																										v909 = bsl_r(v897, add_r(v890, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v904)))), v890);
																										v910 = bic_r(v897, v150);
																										v911 = any(&v910);
																										if v911 {
																											v914 = v889.wrapping_add(1u32);
																											(v888, v889, v890) = (v910, v914, v909);
																											continue 'l158;
																										} else {
																											v893 = v909;
																											break 'b171;
																										}
																									} else {
																										v893 = v890;
																										break 'b171;
																									}
																								} else {
																									v893 = v890;
																									break 'b171;
																								}
																							}
																							if v650 {
																								v917 = add_r(v893, splat(12u32 as u32));
																								v919 = add64(splat64(v163 as u64), cat_w(v917, R([vdupq_n_u32(0); 2])));
																								v920 = ld_u32(base_on(&v748, 0u64.wrapping_add((v163 as u64))), ix_on(v748, v917), 1);
																								{ let i = words2(v917); stj_u32(v748, orr_r(v920, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v725, v726, v727, v728, v729, v730, v731, v732) = (v759, v768, v771, v818, v819, v820, v821, v822);
																								break 'b137;
																							} else {
																								(v725, v726, v727, v728, v729, v730, v731, v732) = (v759, v768, v771, v818, v819, v820, v821, v822);
																								break 'b137;
																							}
																						}
																					}
																				} else {
																					(v725, v726, v727, v728, v729, v730, v731, v732) = (v666, v667, v668, v669, v670, v671, v672, v673);
																					break 'b137;
																				}
																			}
																			v733 = bic_r(v678, v150);
																			v734 = any(&v733);
																			if v734 {
																				v925 = v665.wrapping_add(1u32);
																				(v664, v665, v666, v667, v668, v669, v670, v671, v672, v673) = (v733, v925, v725, v726, v727, v728, v729, v730, v731, v732);
																				continue 'l111;
																			} else {
																				(v653, v654, v655, v656, v657, v658, v659, v660) = (v725, v726, v727, v728, v729, v730, v731, v732);
																				break 'b112;
																			}
																		} else {
																			(v653, v654, v655, v656, v657, v658, v659, v660) = (v666, v667, v668, v669, v670, v671, v672, v673);
																			break 'b112;
																		}
																	} else {
																		(v653, v654, v655, v656, v657, v658, v659, v660) = (v666, v667, v668, v669, v670, v671, v672, v673);
																		break 'b112;
																	}
																}
															} else {
																(v653, v654, v655, v656, v657, v658, v659, v660) = (v567, v568, v569, v570, v571, v572, v573, v574);
																break 'b112;
															}
														}
														v661 = bic_r(v587, v150);
														v662 = any(&v661);
														if v662 {
															v928 = v562.wrapping_add(1u32);
															(v561, v562, v563, v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574) = (v661, v928, v642, v643, v644, v645, v653, v654, v655, v656, v657, v658, v659, v660);
															continue 'l77;
														} else {
															(v577, v578, v579, v580, v581, v582, v583) = (v642, v654, v653, v655, v643, v644, v645);
															break 'b88;
														}
													} else {
														(v577, v578, v579, v580, v581, v582, v583) = (v563, v568, v567, v569, v564, v565, v566);
														break 'b88;
													}
												} else {
													(v577, v578, v579, v580, v581, v582, v583) = (v563, v568, v567, v569, v564, v565, v566);
													break 'b88;
												}
											}
											if v152 {
												'b106: {
													v931 = v163.wrapping_add(476u64);
													v932 = id55172bcdb7215b7(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v163, v164);
													(((v931 as u64)) as *mut u32).write_unaligned(v932);
													(((v163.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v577)[last(&v151)] as u32));
													(((v163.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v578)[last(&v151)] as u32));
													(((v163.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v389)[last(&v151)] as u32));
													(((v167 as u64)) as *mut u32).write_unaligned(v168);
													(((v163.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v390)[last(&v151)] as u32));
													(((v163.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v554)[last(&v151)] as u32));
													(((v163.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v391)[last(&v151)] as u32));
													(((v163.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v556)[last(&v151)] as u32));
													(((v163.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v393)[last(&v151)] as u32));
													(((v163.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v558)[last(&v151)] as u32));
													(((v163.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v579)[last(&v151)] as u32));
													(((v163.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v392)[last(&v151)] as u32));
													(((v163.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v580)[last(&v151)] as u32));
													v960 = cne_r(v581, splat(0u32 as u32));
													v961 = and_r(v151, v960);
													v962 = any(&v961);
													if v962 {
														(((v163.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v581)[last(&v961)] as u32));
														(((v163.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v582)[last(&v961)] as i32));
														(((v163.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v583)[last(&v961)] as u32));
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v973 = v113.wrapping_add(412u64);
												v975 = (((v163.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v973 as u64)) as *mut u32).write_unaligned(v975.wrapping_sub(320u32));
												v979 = cne_r(v577, splat(0u32 as u32));
												v980 = and_r(v151, v979);
												v981 = any(&v980);
												if v981 {
													v983 = v113.wrapping_add(360u64);
													(((v983 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v581))[last(&v980)] as u32));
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
								}
							}
						}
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

/// `merge_stats_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i591d3715e886f023(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(72704);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v123 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i81444db4c39c0ee1(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(75776), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(75776), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			ief1b1165bfe1b058(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(58880), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(58880), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v53, v139);
			v141 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v53, v143);
			v145 = fla((cx.fp as u64).wrapping_add(55808), 64);
			cpyb((cx.fp as u64).wrapping_add(55808), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((cx.fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i84b44fb37cc81e53(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, splat64(v144 as u64), v122, v149);
			v152 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(81920), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			v155 = fla((cx.fp as u64).wrapping_add(45824), 288);
			ib373bfe992dac104(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v122, splat64(v140 as u64));
			v157 = fla((cx.fp as u64).wrapping_add(80896), 288);
			cpyb((cx.fp as u64).wrapping_add(45824), (cx.fp as u64).wrapping_add(80896), &v7, 288);
			ie2b07ee883f975dd(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, splat64(v140 as u64), v141, v155, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `same_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i59216f1c4df4246a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: i64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v41: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, a0, a1, a2);
				v20 = fla((cx.fp as u64).wrapping_add(14080), 80);
				i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, a0, v19);
				v22 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v15, 80);
				v24 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, v20, a2, splat(v16 as u32));
				v25 = i8803d78fb8fd4cba(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a3, a4, v16);
				v27 = ne64(v24, splat64(v25 as u64));
				v28 = and_r(v15, v27);
				v29 = bsl_r(v28, splat(if false { u32::MAX } else { 0 }), v17);
				v30 = orr_r(v18, v28);
				v31 = bic_r(v15, v30);
				v32 = any(&v31);
				if v32 {
					v41 = v16.wrapping_add(1u32);
					if v32 {
						if ((v41 < a5)) {
							(v15, v16, v17, v18) = (v31, v41, v29, v30);
							continue 'l3;
						} else {
							(v34, v35) = (v30, v29);
							break 'b4;
						}
					} else {
						(v34, v35) = (v30, v29);
						break 'b4;
					}
				} else {
					(v34, v35) = (v30, v29);
					break 'b4;
				}
			}
		} else {
			(v34, v35) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v36 = bic_r(v2, v34);
	return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
}

/// `enc_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i59760d2ea3be8be1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<2>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v120: R<2>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i03f1d06d70516d69(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, splat(0u32 as u32), 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i03f1d06d70516d69(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, splat(0u32 as u32), 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i0ea8af255f7529e4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				i03f1d06d70516d69(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v88, v99, v95, 8u32);
				i41799d1385c7a46d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						i03f1d06d70516d69(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						i41799d1385c7a46d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `probe_open`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5986d64cdea57dd4(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v12: R<2>;
	let mut v41: u64;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v147: R<4>;
	let mut v155: R<4>;
	let mut v158: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v181: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v283: R<2>;
	let mut v284: u32;
	let mut v285: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<4>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v286: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v292: bool;
	let mut v288: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v305: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v540: bool;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v323: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v334: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v341: u64;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v349: R<4>;
	let mut v353: R<4>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v389: R<2>;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v385: R<2>;
	let mut v358: R<4>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v392: bool;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v524: u32;
	let mut v400: R<4>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v424: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v432: R<2>;
	let mut v449: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<4>;
	let mut v458: u64;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v468: u32;
	let mut v473: R<2>;
	let mut v479: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v484: R<2>;
	let mut v485: u32;
	let mut v486: R<4>;
	let mut v521: u32;
	let mut v487: bool;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v489: R<4>;
	let mut v510: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v490: R<4>;
	let mut v497: R<2>;
	let mut v501: R<2>;
	let mut v518: u32;
	'b3: {
		v12 = k;
		v41 = 0u64;
		v52 = fla((cx.fp as u64).wrapping_add(512), 80);
		v53 = fla((cx.fp as u64).wrapping_add(3072), 80);
		v54 = (l64(a0)[first(&v12) & 7] as u64);
		v56 = eq64(a0, splat64(v54 as u64));
		v57 = bic_r(v12, v56);
		v58 = any(&v57);
		if v58 {
			ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
			v61 = fla((cx.fp as u64).wrapping_add(17408), 80);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
			break 'b3;
		} else {
			i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v54, a1);
			v65 = fla((cx.fp as u64).wrapping_add(17408), 80);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v12, 80);
	v70 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
	v72 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
	v74 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
	v76 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
	v78 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v80 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v82 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
	v84 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
	v86 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
	cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(512), iota(0), 80), &v12, 80);
	sta_u32(add64(a0, splat64(312u64 as u64)), v12, a1);
	sta_u32(add64(a0, splat64(316u64 as u64)), v12, v82);
	v93 = add64(a0, splat64(328u64 as u64));
	sta_u32(v93, v12, v78);
	v95 = add64(a0, splat64(332u64 as u64));
	sta_u32(v95, v12, v80);
	v97 = add64(a0, splat64(320u64 as u64));
	sta_u32(v97, v12, splat(2u32 as u32));
	v99 = ceq_r(v80, v78);
	v100 = v99;
	v101 = bic_r(v12, v100);
	v102 = add64(a0, splat64(304u64 as u64));
	v103 = lda_u32(v102, v101);
	v104 = ceq_r(v103, splat(0u32 as u32));
	v105 = v104;
	v106 = and_r(v101, v105);
	v108 = lda_u32(add64(a0, splat64(352u64 as u64)), v106);
	v112 = orr_r(v99, and_r(v104, ceq_r(v108, splat(4294967295u32 as u32))));
	v113 = and_r(v12, v112);
	v114 = bic_r(v12, v113);
	v115 = any(&v114);
	if v115 {
		'b10: {
			v117 = v86;
			v118 = and_r(v114, v117);
			v119 = any(&v118);
			if v119 {
				v122 = lda_u32(v102, v118);
				v124 = ceq_r(v122, splat(0u32 as u32));
				v125 = and_r(v118, v124);
				v126 = orr_r(v113, v125);
				v127 = bic_r(v118, v126);
				v128 = any(&v127);
				if v128 {
					'b15: {
						v135 = add64(a0, splat64(280u64 as u64));
						v136 = lda_u64(v135, v127);
						v141 = clt_r(and_r((lo::<2, 4>(shr64(v136, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
						v142 = and_r(v127, v141);
						v143 = bic_r(v127, v141);
						v144 = any(&v142);
						if v144 {
							v147 = lda_u64(v135, v142);
							v155 = lda_u64(add64(v70, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v147, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v142);
							v158 = v155;
							break 'b15;
						} else {
							v158 = splat64(v41 as u64);
							break 'b15;
						}
					}
					v159 = bsl_w(v143, splat64(0u64 as u64), v158);
					v161 = eq64(v159, splat64(0u64 as u64));
					v162 = and_r(v127, v161);
					v163 = orr_r(v126, v162);
					v164 = bic_r(v127, v163);
					v165 = any(&v164);
					if v165 {
						v168 = lda_u32(add64(v70, splat64(632u64 as u64)), v164);
						sta_u32(v97, v164, splat(3u32 as u32));
						v170 = add64(a0, splat64(344u64 as u64));
						v172 = v159;
						sta_u64(v170, v164, mul64(shr64(add64(add64(v172, mul64(splat64(4u64 as u64), add64(cat_w(v168, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
						v181 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v164, a0, 0u32);
						v194 = lda_u32(add64(v70, add64(v159, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v181, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v168)), R([vdupq_n_u32(0); 2])))), v164);
						sta_u32(v93, v164, v194);
						sta_u32(v95, v164, splat(0u32 as u32));
						v197 = orr_r(v163, v164);
						v131 = v197;
						break 'b10;
					} else {
						v131 = v163;
						break 'b10;
					}
				} else {
					v131 = v126;
					break 'b10;
				}
			} else {
				v131 = v113;
				break 'b10;
			}
		}
		v132 = bic_r(v114, v131);
		v133 = any(&v132);
		if v133 {
			'b20: {
				v200 = lda_u32(v102, v132);
				v201 = cne_r(v200, splat(0u32 as u32));
				v202 = v201;
				v203 = and_r(v132, v202);
				v204 = any(&v203);
				if v204 {
					v207 = i22cbd4c4ff7cc2c0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v203, a0, a1);
					v209 = bsl_r(v203, ceq_r(v207, R([vdupq_n_u32(0); 2])), v201);
					v212 = v209;
					break 'b20;
				} else {
					v212 = v201;
					break 'b20;
				}
			}
			'b23: {
				v213 = v212;
				v214 = and_r(v132, v213);
				v215 = any(&v214);
				if v215 {
					v217 = lda_u32(v93, v214);
					sta_u32(v95, v214, v217);
					v219 = orr_r(v131, v214);
					v222 = v219;
					break 'b23;
				} else {
					v222 = v131;
					break 'b23;
				}
			}
			v223 = bic_r(v132, v222);
			v224 = any(&v223);
			if v224 {
				v226 = i26b0ae57e1604746(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v223, a0, v52);
				v227 = v226;
				v228 = and_r(v223, v227);
				v229 = orr_r(v222, v228);
				v230 = bic_r(v223, v229);
				v231 = any(&v230);
				if v231 {
					v234 = lda_u32(v102, v230);
					v236 = ceq_r(v234, splat(0u32 as u32));
					v237 = and_r(v230, v236);
					v238 = orr_r(v229, v237);
					v239 = bic_r(v230, v238);
					v240 = any(&v239);
					if v240 {
						(v245, v246) = (v239, splat(0u32 as u32));
						'l30: loop {
							'b35: {
								v247 = any(&v245);
								if v247 {
									'b36: {
										v249 = lda_u32(v102, v245);
										v250 = clt_r(v246, v249);
										v252 = and_r(v250, clt_r(v246, v84));
										v253 = v252;
										v254 = and_r(v245, v253);
										v255 = any(&v254);
										if v255 {
											v260 = lda_u8(add64(v72, cat_w(v246, R([vdupq_n_u32(0); 2]))), v254);
											v261 = v260;
											v263 = lda_u64(add64(a0, splat64(280u64 as u64)), v254);
											v270 = bsl_r(v254, ceq_r(v261, and_r((lo::<2, 4>(shrv64(v263, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v246), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v252);
											v273 = v270;
											break 'b36;
										} else {
											v273 = v252;
											break 'b36;
										}
									}
									v274 = v273;
									v275 = and_r(v245, v274);
									v276 = any(&v275);
									if v276 {
										v279 = bsl_r(v275, add_r(v246, splat(1u32 as u32)), v246);
										v280 = bic_r(v275, v238);
										(v245, v246) = (v280, v279);
										continue 'l30;
									} else {
										(v283, v284, v285) = (v239, 0u32, v238);
										break 'b35;
									}
								} else {
									(v283, v284, v285) = (v239, 0u32, v238);
									break 'b35;
								}
							}
							'l35: loop {
								'b43: {
									v286 = any(&v283);
									if v286 {
										'b44: {
											v292 = (v284 < 2u32);
											if v292 {
												v295 = lda_u32(v102, v283);
												v297 = bsl_r(v283, clt_r(v246, v295), splat(if v292 { u32::MAX } else { 0 }));
												v300 = v297;
												break 'b44;
											} else {
												v300 = splat(if v292 { u32::MAX } else { 0 });
												break 'b44;
											}
										}
										v301 = v300;
										v302 = and_r(v283, v301);
										v303 = any(&v302);
										if v303 {
											'b54: {
												v305 = (v284 == 1u32);
												if v305 {
													v308 = lda_u32(v102, v302);
													v310 = bsl_r(v302, ceq_r(v308, splat(1u32 as u32)), splat(if v305 { u32::MAX } else { 0 }));
													v313 = v310;
													break 'b54;
												} else {
													v313 = splat(if v305 { u32::MAX } else { 0 });
													break 'b54;
												}
											}
											'b64: {
												v315 = and_r(v313, ne64(v74, splat64(0u64 as u64)));
												v318 = and_r(v315, cne_r(v76, splat(2u32 as u32)));
												v319 = and_r(v302, v318);
												v320 = any(&v319);
												if v320 {
													v323 = lda_u64(add64(a0, splat64(280u64 as u64)), v319);
													v327 = id5857985c94ee1b0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v319, v74, and_r((lo::<2, 4>(shr64(v323, (0u64 as u32) % 64))), splat(15u32 as u32)));
													v329 = ne64(v327, splat64(0u64 as u64));
													v330 = and_r(v319, v329);
													v331 = any(&v330);
													if v331 {
														'b69: {
															v338 = fla((cx.fp as u64).wrapping_add(6400), 8);
															v339 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, a0, 0u32);
															v340 = fla((cx.fp as u64).wrapping_add(6656), 8);
															v341 = (l64(v327)[first(&v330) & 7] as u64);
															v343 = eq64(v327, splat64(v341 as u64));
															v344 = bic_r(v330, v343);
															v345 = any(&v344);
															if v345 {
																i398580042e012710(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, v327, v339);
																v349 = fla((cx.fp as u64).wrapping_add(10240), 8);
																cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v330, 8);
																break 'b69;
															} else {
																ie55896b3758c9146(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, v341, v339);
																v353 = fla((cx.fp as u64).wrapping_add(10240), 8);
																cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v330, 8);
																break 'b69;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v330, 8);
														sta_u32(v97, v330, splat(5u32 as u32));
														v358 = add64(a0, splat64(340u64 as u64));
														v360 = add64(v327, splat64(136u64 as u64));
														v362 = sub64(v360, v74);
														sta_u32(v358, v330, (lo::<2, 4>(({ let w0 = l64(v362); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
														v366 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
														sta_u32(v93, v330, v366);
														v368 = fla((cx.fp as u64).wrapping_add(6404), 8);
														v369 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
														sta_u32(v95, v330, v369);
														v371 = orr_r(v285, v330);
														v334 = v371;
														break 'b64;
													} else {
														v334 = v285;
														break 'b64;
													}
												} else {
													v334 = v285;
													break 'b64;
												}
											}
											'b71: {
												v335 = bic_r(v302, v334);
												v336 = any(&v335);
												if v336 {
													v373 = fla((cx.fp as u64).wrapping_add(8704), 80);
													cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v335, 80);
													v375 = fla((cx.fp as u64).wrapping_add(8768), 80);
													v376 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v377 = v376;
													v378 = bic_r(v335, v377);
													v379 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
													v381 = lda_u32(add64(v379, splat64(36u64 as u64)), v378);
													v382 = bsl_r(v378, v381, splat(0u32 as u32));
													(v389, v390, v391) = (v335, 0u32, v334);
													'l70: loop {
														v392 = any(&v389);
														if v392 {
															v395 = clt_r(splat(v390 as u32), v382);
															v396 = and_r(v389, v395);
															v397 = any(&v396);
															if v397 {
																'b80: {
																	v400 = i510445097ca77c33(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v396, v52, v390);
																	v402 = lda_u32(add64(v400, splat64(0u64 as u64)), v396);
																	v404 = lda_u32(add64(v400, splat64(4u64 as u64)), v396);
																	v405 = (v284 == 0u32);
																	if v405 {
																		v408 = ceq_r(v404, splat(2u32 as u32));
																		v409 = v408;
																		v410 = and_r(v396, v409);
																		v411 = lda_u32(v102, v410);
																		v414 = and_r(and_r(v408, cge_r(v402, v411)), splat(1));
																		v424 = v414;
																		break 'b80;
																	} else {
																		v416 = ceq_r(v404, splat(0u32 as u32));
																		v417 = v416;
																		v418 = and_r(v396, v417);
																		v419 = lda_u32(v102, v418);
																		v422 = and_r(and_r(v416, ceq_r(v402, v419)), splat(1));
																		v424 = v422;
																		break 'b80;
																	}
																}
																v425 = cne_r(v424, R([vdupq_n_u32(0); 2]));
																(v427, v428, v429) = (v396, 0u32, v425);
																'l81: loop {
																	'b86: {
																		v430 = any(&v427);
																		if v430 {
																			v441 = lda_u32(v102, v427);
																			v444 = and_r(clt_r(splat(v428 as u32), v441), v429);
																			v445 = and_r(v427, v444);
																			v446 = any(&v445);
																			if v446 {
																				v449 = add64(v400, splat64(8u64 as u64));
																				v453 = lda_u16(add64(v449, splat64(((2u32.wrapping_mul(v428) as u64)) as u64)), v445);
																				v454 = v453;
																				v456 = lda_u64(add64(a0, splat64(280u64 as u64)), v445);
																				v458 = (4u32.wrapping_mul(v428) as u64);
																				v463 = bsl_r(v445, ceq_r(v454, and_r((lo::<2, 4>(shr64(v456, (v458 as u32) % 64))), splat(15u32 as u32))), v429);
																				v464 = bic_r(v445, v391);
																				v465 = any(&v464);
																				if v465 {
																					v468 = v428.wrapping_add(1u32);
																					(v427, v428, v429) = (v464, v468, v463);
																					continue 'l81;
																				} else {
																					v432 = v463;
																					break 'b86;
																				}
																			} else {
																				v432 = v429;
																				break 'b86;
																			}
																		} else {
																			v432 = v429;
																			break 'b86;
																		}
																	}
																	'b93: {
																		v433 = bic_r(v396, v391);
																		v435 = ceq_r(v432, R([vdupq_n_u32(0); 2]));
																		v436 = and_r(v433, v435);
																		v437 = bic_r(v433, v436);
																		v438 = bic_r(v437, v391);
																		v439 = any(&v438);
																		if v439 {
																			if v405 {
																				sta_u32(v97, v438, splat(4u32 as u32));
																				ia6e0c29305e126d4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v438, a0, v400);
																				v479 = orr_r(v391, v438);
																				v473 = v479;
																				break 'b93;
																			} else {
																				if v439 {
																					(v484, v485, v486) = (v438, 0u32, splat64(2611923443488327891u64 as u64));
																					'l98: loop {
																						'b103: {
																							v487 = any(&v484);
																							if v487 {
																								v503 = lda_u32(v102, v484);
																								v505 = clt_r(splat(v485 as u32), v503);
																								v506 = and_r(v484, v505);
																								v507 = any(&v506);
																								if v507 {
																									v510 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, a0, v485);
																									v512 = i5a7d6956e4d7ee6c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, v70, 0u32, v486, v510);
																									v513 = bsl_w(v506, v512, v486);
																									v514 = bic_r(v506, v391);
																									v515 = any(&v514);
																									if v515 {
																										v518 = v485.wrapping_add(1u32);
																										(v484, v485, v486) = (v514, v518, v513);
																										continue 'l98;
																									} else {
																										v489 = v513;
																										break 'b103;
																									}
																								} else {
																									v489 = v486;
																									break 'b103;
																								}
																							} else {
																								v489 = v486;
																								break 'b103;
																							}
																						}
																						v490 = id76d4e68c49b1dbd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v438, v70, 0u32, v390, v489);
																						sta_u32(v97, v438, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v438, splat(v390 as u32));
																						sta_u32(v93, v438, (lo::<2, 4>(shr64(v490, (32u64 as u32) % 64))));
																						v497 = lda_u32(v93, v438);
																						sta_u32(v95, v438, add_r(v497, (lo::<2, 4>(v490))));
																						v501 = orr_r(v391, v438);
																						v473 = v501;
																						break 'b93;
																					}
																				} else {
																					v473 = v391;
																					break 'b93;
																				}
																			}
																		} else {
																			v473 = v391;
																			break 'b93;
																		}
																	}
																	v474 = bic_r(v396, v473);
																	v475 = any(&v474);
																	if v475 {
																		v521 = v390.wrapping_add(1u32);
																		(v389, v390, v391) = (v474, v521, v473);
																		continue 'l70;
																	} else {
																		v385 = v473;
																		break 'b71;
																	}
																}
															} else {
																v385 = v391;
																break 'b71;
															}
														} else {
															v385 = v391;
															break 'b71;
														}
													}
												} else {
													v385 = v334;
													break 'b71;
												}
											}
											v386 = bic_r(v302, v385);
											v387 = any(&v386);
											if v387 {
												v524 = v284.wrapping_add(1u32);
												(v283, v284, v285) = (v386, v524, v385);
												continue 'l35;
											} else {
												v288 = v385;
												break 'b43;
											}
										} else {
											v288 = v285;
											break 'b43;
										}
									} else {
										v288 = v285;
										break 'b43;
									}
								}
								v289 = bic_r(v239, v288);
								v290 = any(&v289);
								if v290 {
									v528 = ceq_r(v246, splat(0u32 as u32));
									v529 = and_r(v289, v528);
									v530 = orr_r(v288, v529);
									v531 = bic_r(v289, v530);
									v532 = any(&v531);
									if v532 {
										(v537, v538, v539) = (v531, v78, v80);
										'l53: loop {
											'b61: {
												v540 = any(&v537);
												if v540 {
													v548 = clt_r(v538, v539);
													v549 = and_r(v537, v548);
													v550 = any(&v549);
													if v550 {
														v554 = R(core::array::from_fn(|r| vshlq_u32(add_r(v538, v539).0[r], vdupq_n_s32(-1))));
														v555 = i348df074822073c2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v549, a0, v52, v554, v246);
														v557 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v555.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v558 = and_r(v549, v557);
														v559 = bic_r(v549, v557);
														v561 = bsl_r(v558, add_r(v554, splat(1u32 as u32)), v538);
														v562 = bsl_r(v559, v554, v539);
														v563 = bic_r(v549, v530);
														(v537, v538, v539) = (v563, v561, v562);
														continue 'l53;
													} else {
														break 'b61;
													}
												} else {
													break 'b61;
												}
											}
											sta_u32(v97, v531, splat(0u32 as u32));
											sta_u32(add64(a0, splat64(336u64 as u64)), v531, v246);
											sta_u32(v93, v531, v538);
											return ;
										}
									} else {
										return ;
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
				return ;
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `row_before`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i59ac58c5b9d841e9(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v21: R<2>;
	let mut v50: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v11 = false;
	(v13, v14, v15, v16) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = lda_u32(add64(a0, splat64(56u64 as u64)), v13);
				v27 = clt_r(splat(v14 as u32), v25);
				v28 = and_r(v13, v27);
				v29 = any(&v28);
				if v29 {
					v33 = lda_u64(add64(a0, splat64(24u64 as u64)), v28);
					v36 = lda_u8(add64(v33, splat64(((v14 as u64)) as u64)), v28);
					v37 = v36;
					v38 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a0, a1, v37);
					v39 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a2, a3, v37);
					v41 = ne64(v38, v39);
					v42 = and_r(v28, v41);
					v44 = bsl_r(v42, lt64s(v38, v39), v15);
					v45 = orr_r(v16, v42);
					v46 = bic_r(v28, v45);
					v47 = any(&v46);
					if v47 {
						v50 = v14.wrapping_add(1u32);
						(v13, v14, v15, v16) = (v46, v50, v44, v45);
						continue 'l1;
					} else {
						(v19, v20) = (v45, v44);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v1, v19);
		return bsl_r(v21, splat(if false { u32::MAX } else { 0 }), v20);
	}
}

/// `own_len`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i59d8b5744049e18f(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	'b3: {
		v1 = k;
		v9 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v10 = v9;
		v11 = and_r(v1, v10);
		v12 = bic_r(v1, v10);
		v14 = lda_u64(add64(a0, splat64(8u64 as u64)), v11);
		v16 = lda_u32(add64(v14, splat64(4u64 as u64)), v11);
		v17 = any(&v12);
		if v17 {
			v19 = lda_u64(a0, v12);
			v21 = lda_u32(add64(a0, splat64(16u64 as u64)), v12);
			v26 = lda_u32(add64(v19, cat_w(add_r(add_r(v21, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			v27 = bsl_r(v12, v26, v16);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v16;
			break 'b3;
		}
	}
	return v30;
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5a135a51faba11d7(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i62f47f527bc27ad1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}


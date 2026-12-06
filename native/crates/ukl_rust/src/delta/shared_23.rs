//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xbound`, called.
pub(super) unsafe extern "C" fn i40c80d2f7b634dad(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v67: bool;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v203: R<4>;
	let mut v204: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v224: R<4>;
	let mut v225: u64;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v159: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v253: R<4>;
	let mut v257: R<4>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: u64;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v189: R<4>;
	let mut v193: R<4>;
	let mut v289: R<4>;
	let mut v293: R<4>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v311: R<2>;
	let mut v322: R<4>;
	let mut v323: u64;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v330: R<2>;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v334: R<4>;
	let mut v338: R<4>;
	let mut v331: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v349: bool;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v368: R<4>;
	let mut v369: u64;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v377: R<4>;
	let mut v381: R<4>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v394: bool;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v406: u64;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v396: R<2>;
	let mut v414: R<4>;
	let mut v418: R<4>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	'b5: {
		v1 = k;
		v13 = 0u32;
		v25 = add64(a0, splat64(184u64 as u64));
		v26 = lda_u64(v25, v1);
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v32 = lda_u32_o(add64(v28, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v33 = id283bf94ed8b0df3(cx, fp.wrapping_add(35840), v1[0], v1[1], v26[0], v26[1], v26[2], v26[3], v32[0], v32[1]);
		v34 = lda_u64(v27, v1);
		v36 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
		v38 = lda_u32_o(add64(v34, v36), v1);
		v40 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v42 = ceq_r(v33, splat(4294967295u32 as u32));
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v48 = ceq_r(v40, splat(2u32 as u32));
				v49 = and_r(v44, v48);
				v50 = bic_r(v44, v48);
				v51 = any(&v49);
				if v51 {
					'b9: {
						v56 = lda_u64(v25, v49);
						v57 = add64(a0, splat64(200u64 as u64));
						v58 = iffb9066a4485eb9e(cx, fp.wrapping_add(35840), v49[0], v49[1], v56[0], v56[1], v56[2], v56[3], v57[0], v57[1], v57[2], v57[3], v33[0], v33[1]);
						v60 = cne_r(v58, splat(4294967295u32 as u32));
						v61 = and_r(v49, v60);
						v62 = any(&v61);
						if v62 {
							v69 = fla((fp as u64).wrapping_add(35840), 56);
							cpy(at((fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v61, 56);
							v71 = fla((fp as u64).wrapping_add(35848), 56);
							v72 = ld_u64(((fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
							v77 = lda_u32_o(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 2]))), v61);
							v78 = id2ebeb2a956237c6(cx, fp.wrapping_add(35840), v61[0], v61[1], v57[0], v57[1], v57[2], v57[3], v58[0], v58[1]);
							v80 = clt_r(v77, v78);
							v81 = bic_r(v61, v80);
							v84 = bsl_r(v61, bsl_r(v81, splat(0u32 as u32), sub_r(v78, v77)), splat(0u32 as u32));
							v85 = orr_r(v43, v61);
							(v88, v89) = (v85, v84);
							break 'b9;
						} else {
							(v88, v89) = (v43, splat(0u32 as u32));
							break 'b9;
						}
					}
					v90 = bic_r(v49, v88);
					v91 = any(&v90);
					if v91 {
						v93 = fla((fp as u64).wrapping_add(35840), 56);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v90, 56);
						v95 = fla((fp as u64).wrapping_add(35880), 56);
						v96 = ld_u32(((fp as u64).wrapping_add(35880)) as *const u8, iota(0), 56);
						v97 = cle_r(v96, splat(1u32 as u32));
						v98 = v97;
						v99 = bic_r(v90, v98);
						v100 = fla((fp as u64).wrapping_add(35884), 56);
						v101 = ld_u32(((fp as u64).wrapping_add(35884)) as *const u8, iota(0), 56);
						v105 = ceq_r(orr_r(v97, ceq_r(v101, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v106 = and_r(v90, v105);
						v107 = bsl_r(v106, splat(0u32 as u32), v89);
						v108 = orr_r(v88, v106);
						(v65, v66) = (v107, v108);
						break 'b8;
					} else {
						(v65, v66) = (v89, v88);
						break 'b8;
					}
				} else {
					(v65, v66) = (splat(0u32 as u32), v43);
					break 'b8;
				}
			}
			'b16: {
				v67 = any(&v50);
				if v67 {
					'b17: {
						v111 = add64(a0, splat64(192u64 as u64));
						v112 = lda_u64(v111, v50);
						v113 = lda_u64(v111, v50);
						v115 = lda_u32_o(add64(v113, splat64(324u64 as u64)), v50);
						v122 = lda_u32_o(add64(v112, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v115, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
						v124 = i135cd9dedcf65d97(cx, fp.wrapping_add(35840), v50[0], v50[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v33[0], v33[1], v40[0], v40[1], v122[0], v122[1]);
						v125 = lda_u64(v25, v50);
						v127 = { let c0: R<4> = add64(a0, splat64(200u64 as u64)); i1676ee59f066ab98(cx, fp.wrapping_add(35840), v50[0], v50[1], v125[0], v125[1], v125[2], v125[3], c0[0], c0[1], c0[2], c0[3], v33[0], v33[1]) };
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v50, v129);
						v131 = bic_r(v50, v129);
						v132 = any(&v130);
						if v132 {
							v140 = ib057e999a4e5e1b9(cx, fp.wrapping_add(35840), v130[0], v130[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v127[0], v127[1]);
							v143 = v140;
							break 'b17;
						} else {
							v143 = splat(v13 as u32);
							break 'b17;
						}
					}
					v144 = bsl_r(v131, splat(0u32 as u32), v143);
					v146 = ceq_r(v124, splat(4294967295u32 as u32));
					v147 = and_r(v50, v146);
					v148 = bsl_r(v147, v144, v65);
					v149 = orr_r(v66, v147);
					v150 = bic_r(v50, v149);
					v151 = any(&v150);
					if v151 {
						'b29: {
							v153 = ceq_r(v40, splat(4u32 as u32));
							v154 = v153;
							v155 = and_r(v150, v154);
							v156 = any(&v155);
							if v156 {
								v159 = lda_u64(v25, v155);
								v166 = lda_u32_o(add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v155);
								v168 = bsl_r(v155, ceq_r(v166, splat(4294967295u32 as u32)), v153);
								v171 = v168;
								break 'b29;
							} else {
								v171 = v153;
								break 'b29;
							}
						}
						v172 = v171;
						v173 = and_r(v150, v172);
						v174 = bsl_r(v173, splat(0u32 as u32), v148);
						v175 = orr_r(v149, v173);
						v176 = bic_r(v150, v175);
						v177 = any(&v176);
						if v177 {
							'b44: {
								v179 = fla((fp as u64).wrapping_add(10752), 368);
								v180 = fla((fp as u64).wrapping_add(22528), 368);
								v181 = (l64(a0)[first(&v176) & 7] as u64);
								v183 = eq64(a0, splat64(v181 as u64));
								v184 = bic_r(v176, v183);
								v185 = any(&v184);
								if v185 {
									ia9192ed34dc50697(cx, fp.wrapping_add(35840), v176[0], v176[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v33[0], v33[1], v124[0], v124[1]);
									v189 = fla((fp as u64).wrapping_add(70656), 368);
									cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(70656), &v176, 368);
									break 'b44;
								} else {
									i1c2f53115c7fd0c9(cx, fp.wrapping_add(35840), v176[0], v176[1], v181, a1[0], a1[1], a2[0], a2[1], v33[0], v33[1], v124[0], v124[1]);
									v193 = fla((fp as u64).wrapping_add(70656), 368);
									cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(70656), &v176, 368);
									break 'b44;
								}
							}
							cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(22528), &v176, 368);
							i5869af68183b4f48(cx, fp.wrapping_add(35840), v176[0], v176[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v179[0], v179[1], v179[2], v179[3], v33[0], v33[1], v127[0], v127[1]);
							v198 = iaab5683b82e6d2f5(cx, fp.wrapping_add(35840), v176[0], v176[1], v179[0], v179[1], v179[2], v179[3]);
							v200 = bsl_r(v176, add_r(v198, v144), v174);
							v201 = orr_r(v175, v176);
							(v135, v136) = (v201, v200);
							break 'b16;
						} else {
							(v135, v136) = (v175, v174);
							break 'b16;
						}
					} else {
						(v135, v136) = (v149, v148);
						break 'b16;
					}
				} else {
					(v135, v136) = (v66, v65);
					break 'b16;
				}
			}
			v137 = bic_r(v44, v135);
			v138 = any(&v137);
			if v138 {
				'b28: {
					v203 = lda_u64(v25, v137);
					v204 = mul_r(splat(8u32 as u32), v33);
					v210 = lda_u32_o(add64(v203, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v204, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v137);
					v211 = lda_u64(v25, v137);
					v217 = lda_u32_o(add64(v211, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v204, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v137);
					v218 = ceq_r(v210, splat(4294967295u32 as u32));
					v219 = v218;
					v220 = bic_r(v137, v219);
					v221 = any(&v220);
					if v221 {
						'b30: {
							v224 = fla((fp as u64).wrapping_add(41728), 80);
							v225 = (l64(a0)[first(&v220) & 7] as u64);
							v227 = eq64(a0, splat64(v225 as u64));
							v228 = bic_r(v220, v227);
							v229 = any(&v228);
							if v229 {
								iad622de0e857b3e1(cx, fp.wrapping_add(45056), v220[0], v220[1], a0[0], a0[1], a0[2], a0[3], v210[0], v210[1]);
								v253 = fla((fp as u64).wrapping_add(53760), 80);
								cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(53760), &v220, 80);
								break 'b30;
							} else {
								icca6e903cb52d6e0(cx, fp.wrapping_add(45056), v220[0], v220[1], v225, v210[0], v210[1]);
								v257 = fla((fp as u64).wrapping_add(53760), 80);
								cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(53760), &v220, 80);
								break 'b30;
							}
						}
						v261 = ld_u32(((fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v262 = bsl_r(v220, v261, splat(0u32 as u32));
						v232 = v262;
						break 'b28;
					} else {
						v232 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b37: {
					v233 = lda_u64(v27, v137);
					v235 = lda_u32_o(add64(v233, v36), v137);
					v239 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v235.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
					v240 = bic_r(v137, v239);
					v241 = bsl_r(v240, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v242 = i1b73302785496f87(cx, fp.wrapping_add(35840), v137[0], v137[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
					v243 = add64(a0, splat64(200u64 as u64));
					v244 = i3624dab4ea02ca78(cx, fp.wrapping_add(35840), v137[0], v137[1], v243[0], v243[1], v243[2], v243[3], v241[0], v241[1], v242[0], v242[1]);
					v246 = { let c0: R<2> = sub_r(R([vdupq_n_u32(0); 2]), v241); i3624dab4ea02ca78(cx, fp.wrapping_add(35840), v137[0], v137[1], v243[0], v243[1], v243[2], v243[3], c0[0], c0[1], v242[0], v242[1]) };
					v248 = ceq_r(v217, splat(4294967295u32 as u32));
					v249 = and_r(v137, v248);
					v250 = any(&v249);
					if v250 {
						v266 = orr_r(v218, ceq_r(v246, R([vdupq_n_u32(0); 2])));
						v267 = and_r(v249, v266);
						v268 = bsl_r(v267, splat(0u32 as u32), v136);
						v269 = orr_r(v135, v267);
						v270 = bic_r(v249, v269);
						v271 = any(&v270);
						if v271 {
							'b45: {
								v279 = fla((fp as u64).wrapping_add(11776), 368);
								v280 = fla((fp as u64).wrapping_add(23552), 368);
								v281 = (l64(a0)[first(&v270) & 7] as u64);
								v283 = eq64(a0, splat64(v281 as u64));
								v284 = bic_r(v270, v283);
								v285 = any(&v284);
								if v285 {
									i9de714c5cdc11f9d(cx, fp.wrapping_add(35840), v270[0], v270[1], a0[0], a0[1], a0[2], a0[3], v210[0], v210[1]);
									v289 = fla((fp as u64).wrapping_add(53760), 368);
									cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(53760), &v270, 368);
									break 'b45;
								} else {
									i96dfc4286e812e5a(cx, fp.wrapping_add(35840), v270[0], v270[1], v281, v210[0], v210[1]);
									v293 = fla((fp as u64).wrapping_add(53760), 368);
									cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(53760), &v270, 368);
									break 'b45;
								}
							}
							cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v270, 368);
							v297 = iaab5683b82e6d2f5(cx, fp.wrapping_add(35840), v270[0], v270[1], v279[0], v279[1], v279[2], v279[3]);
							v298 = bsl_r(v270, v297, v268);
							v299 = orr_r(v269, v270);
							(v274, v275) = (v299, v298);
							break 'b37;
						} else {
							(v274, v275) = (v269, v268);
							break 'b37;
						}
					} else {
						(v274, v275) = (v135, v136);
						break 'b37;
					}
				}
				v276 = bic_r(v137, v274);
				v277 = any(&v276);
				if v277 {
					'b50: {
						v301 = v244;
						v302 = and_r(v276, v301);
						v303 = bic_r(v276, v301);
						v304 = any(&v302);
						if v304 {
							'b53: {
								v307 = bic_r(v302, v248);
								v308 = any(&v307);
								if v308 {
									'b56: {
										v322 = fla((fp as u64).wrapping_add(41728), 80);
										v323 = (l64(a0)[first(&v307) & 7] as u64);
										v325 = eq64(a0, splat64(v323 as u64));
										v326 = bic_r(v307, v325);
										v327 = any(&v326);
										if v327 {
											iad622de0e857b3e1(cx, fp.wrapping_add(45056), v307[0], v307[1], a0[0], a0[1], a0[2], a0[3], v217[0], v217[1]);
											v334 = fla((fp as u64).wrapping_add(53760), 80);
											cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(53760), &v307, 80);
											break 'b56;
										} else {
											icca6e903cb52d6e0(cx, fp.wrapping_add(45056), v307[0], v307[1], v323, v217[0], v217[1]);
											v338 = fla((fp as u64).wrapping_add(53760), 80);
											cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(53760), &v307, 80);
											break 'b56;
										}
									}
									v342 = ld_u32(((fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v343 = bsl_r(v307, v342, splat(0u32 as u32));
									v330 = v343;
									break 'b53;
								} else {
									v330 = splat(0u32 as u32);
									break 'b53;
								}
							}
							v331 = sub_r(v330, v232);
							v311 = v331;
							break 'b50;
						} else {
							v311 = splat(v13 as u32);
							break 'b50;
						}
					}
					v312 = bsl_r(v303, splat(0u32 as u32), v311);
					v315 = orr_r(v218, ceq_r(v246, R([vdupq_n_u32(0); 2])));
					v316 = and_r(v276, v315);
					v317 = bsl_r(v316, v312, v275);
					v318 = orr_r(v274, v316);
					v319 = bic_r(v276, v318);
					v320 = any(&v319);
					if v320 {
						(v347, v348) = (v319, v217);
						'l57: loop {
							'b62: {
								v349 = any(&v347);
								if v349 {
									v360 = cne_r(v348, splat(4294967295u32 as u32));
									v363 = and_r(v360, cne_r(v348, v210));
									v364 = and_r(v347, v363);
									v365 = any(&v364);
									if v365 {
										'b67: {
											v368 = fla((fp as u64).wrapping_add(12288), 80);
											v369 = (l64(a0)[first(&v364) & 7] as u64);
											v371 = eq64(a0, splat64(v369 as u64));
											v372 = bic_r(v364, v371);
											v373 = any(&v372);
											if v373 {
												iad622de0e857b3e1(cx, fp.wrapping_add(35840), v364[0], v364[1], a0[0], a0[1], a0[2], a0[3], v348[0], v348[1]);
												v377 = fla((fp as u64).wrapping_add(44544), 80);
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(44544), &v364, 80);
												break 'b67;
											} else {
												icca6e903cb52d6e0(cx, fp.wrapping_add(35840), v364[0], v364[1], v369, v348[0], v348[1]);
												v381 = fla((fp as u64).wrapping_add(44544), 80);
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(44544), &v364, 80);
												break 'b67;
											}
										}
										v385 = ld_u32(((fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v386 = bsl_r(v364, v385, v348);
										v387 = bic_r(v364, v318);
										(v347, v348) = (v387, v386);
										continue 'l57;
									} else {
										break 'b62;
									}
								} else {
									break 'b62;
								}
							}
							v352 = cne_r(v348, v210);
							v353 = and_r(v319, v352);
							v355 = bsl_r(v353, add_r(v312, v232), v317);
							v356 = orr_r(v318, v353);
							v357 = bic_r(v319, v356);
							v358 = any(&v357);
							if v358 {
								(v391, v392, v393) = (v357, v217, v312);
								'l68: loop {
									'b73: {
										v394 = any(&v391);
										if v394 {
											v399 = cne_r(v392, v210);
											v400 = and_r(v391, v399);
											v401 = any(&v400);
											if v401 {
												'b76: {
													v404 = fla((fp as u64).wrapping_add(12288), 80);
													v405 = fla((fp as u64).wrapping_add(14848), 80);
													v406 = (l64(a0)[first(&v400) & 7] as u64);
													v408 = eq64(a0, splat64(v406 as u64));
													v409 = bic_r(v400, v408);
													v410 = any(&v409);
													if v410 {
														iad622de0e857b3e1(cx, fp.wrapping_add(35840), v400[0], v400[1], a0[0], a0[1], a0[2], a0[3], v392[0], v392[1]);
														v414 = fla((fp as u64).wrapping_add(44544), 80);
														cpyb((fp as u64).wrapping_add(14848), (fp as u64).wrapping_add(44544), &v400, 80);
														break 'b76;
													} else {
														icca6e903cb52d6e0(cx, fp.wrapping_add(35840), v400[0], v400[1], v406, v392[0], v392[1]);
														v418 = fla((fp as u64).wrapping_add(44544), 80);
														cpyb((fp as u64).wrapping_add(14848), (fp as u64).wrapping_add(44544), &v400, 80);
														break 'b76;
													}
												}
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(14848), &v400, 80);
												v423 = ld_u32(((fp as u64).wrapping_add(14848).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v424 = ibdef143e38c1715e(cx, fp.wrapping_add(35840), v400[0], v400[1], v404[0], v404[1], v404[2], v404[3]);
												v426 = bsl_r(v400, add_r(v393, v424), v393);
												v427 = bsl_r(v400, v423, v392);
												v428 = bic_r(v400, v356);
												(v391, v392, v393) = (v428, v427, v426);
												continue 'l68;
											} else {
												break 'b73;
											}
										} else {
											break 'b73;
										}
									}
									v396 = bsl_r(v357, v393, v355);
									v54 = v396;
									break 'b5;
								}
							} else {
								v54 = v355;
								break 'b5;
							}
						}
					} else {
						v54 = v317;
						break 'b5;
					}
				} else {
					v54 = v275;
					break 'b5;
				}
			} else {
				v54 = v136;
				break 'b5;
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v54;
}

/// `wave_gate_pick_inner`, called.
pub(super) unsafe extern "C" fn i410942a0de018b99(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(24576), v7[0], v7[1]);
	v56 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(24576), v7[0], v7[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(24576), v7[0], v7[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v7, v100);
			v102 = bic_r(v7, v101);
			v103 = any(&v102);
			if v103 {
				v105 = (fp as u64).wrapping_add(19968);
				v107 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v108 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v102[0], v102[1], v53, v107);
				v110 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v111 = (((v70 as u64)) as *const u32).read_unaligned();
				v112 = (fp as u64).wrapping_add(21760);
				i18dec6e21a19207b(cx, fp.wrapping_add(24576), v102[0], v102[1], v67, v108, 0u64, 2u32, v110, v111, 0u64);
				v114 = (fp as u64).wrapping_add(28160);
				core::ptr::copy((v114 as u64) as *const u8, (v105 as u64) as *mut u8, 56);
				v117 = i64a683c0bfef4bdd(cx, fp.wrapping_add(24576), v102[0], v102[1], v105, v93[0], v93[1]);
				v119 = ceq_r(v117, R([vdupq_n_u32(0); 2]));
				v120 = and_r(v102, v119);
				v121 = orr_r(v101, v120);
				v122 = bic_r(v102, v121);
				v123 = any(&v122);
				if v123 {
					v127 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v128 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v122[0], v122[1], v53, v127);
					v130 = { let b = bits(&v122); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v128.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v130));
					stg_u32_o((0u64.wrapping_add((v128 as u64))) as *mut u8, v132, 1, v122, v93);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `bloom_x`, called.
pub(super) unsafe extern "C" fn i412eecac046176e0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: u32;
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
	let mut v62: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(splat(v23 as u32), v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64)) as u64)), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, splat(v23 as u32), v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25, v26) = (v58, v62, v51, v56, v57);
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
			v18 = i63afc867738b5961(cx, fp.wrapping_add(0), v1[0], v1[1], v11, a1[0], a1[1]);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `rl_head`, called.
pub(super) unsafe extern "C" fn i41d43a8cd57a9cdc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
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
					v50 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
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
					v61 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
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

/// `wv_rhead`, called.
pub(super) unsafe extern "C" fn i41d9729b8d830cb5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: i32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v22: u32;
	let mut v30: u32;
	let mut v39: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v46: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v54: u32;
	let mut v56: u32;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = 8u32.wrapping_mul(a2);
		v22 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v22 != 4294967295u32)) {
			v30 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v30;
			break 'b3;
		} else {
			'b6: {
				v32 = a0.wrapping_add(200u64);
				v33 = (fp as u64).wrapping_add(10752);
				core::ptr::copy((v32 as u64) as *const u8, (v33 as u64) as *mut u8, 56);
				v35 = (fp as u64).wrapping_add(10792);
				v36 = (((v35 as u64)) as *const u32).read_unaligned();
				v37 = (v36 <= 1u32);
				if v37 {
					v46 = v37;
					break 'b6;
				} else {
					v42 = (fp as u64).wrapping_add(10796);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v43 == 2u32);
					v46 = v44;
					break 'b6;
				}
			}
			if ((!v46)) {
				v54 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v39 = v54;
				break 'b3;
			} else {
				v56 = i8bf95a65c6be5f55(cx, fp.wrapping_add(10752), v0[0], v0[1], v15, a2, a3, a4);
				v39 = v56;
				break 'b3;
			}
		}
	}
	return v39;
}

/// `wave_head_claim_inner`, called.
pub(super) unsafe extern "C" fn i4207930cf1e222e5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v59: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v100: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: u32;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v193: R<2>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: u64;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: u64;
	let mut v220: u32;
	let mut v222: R<4>;
	let mut v225: u64;
	let mut v226: u32;
	let mut v228: u64;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: u32;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v266: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v364: R<4>;
	let mut v369: R<4>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v305: R<2>;
	let mut v306: u32;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v375: bool;
	let mut v307: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v394: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v335: R<2>;
	let mut v336: u32;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v400: R<4>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v409: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v325: R<4>;
	let mut v326: R<4>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v542: R<2>;
	let mut v332: u32;
	let mut v355: u32;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v427: R<4>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v440: bool;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v454: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v457: u64;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v455: bool;
	let mut v520: R<2>;
	let mut v521: u64;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v536: R<2>;
	let mut v539: R<2>;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v540: R<2>;
	let mut v481: u64;
	let mut v483: R<4>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v487: R<2>;
	let mut v492: R<2>;
	let mut v493: R<4>;
	let mut v495: R<2>;
	let mut v497: R<4>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v59 = false;
	v71 = (fp as u64).wrapping_add(7936);
	v72 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(33792), v17[0], v17[1]);
	v74 = (fp as u64).wrapping_add(50688);
	core::ptr::copy((v74 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v77 = i0521637286ba8265(cx, fp.wrapping_add(33792), v17[0], v17[1], a3[0], a3[1], a3[2], a3[3], a27);
	v79 = ceq_r(v77, splat(4294967295u32 as u32));
	v80 = and_r(v17, v79);
	v81 = bic_r(v17, v80);
	v82 = any(&v81);
	if v82 {
		v84 = (words2(v77)[first(&v81) & 7] as u32);
		v85 = ib2c8daa93f6f3f3d(cx, fp.wrapping_add(33792), v81[0], v81[1], a3[0], a3[1], a3[2], a3[3], v84);
		v87 = lda_u32(add64(a3, splat64(12u64 as u64)), v81);
		v88 = mul_r(v77, v87);
		v91 = add64(splat64(a1 as u64), mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v93 = lda_u32(add64(a3, splat64(16u64 as u64)), v81);
		v94 = mul_r(v77, v93);
		v96 = add64(splat64(a2 as u64), cat_w(v94, R([vdupq_n_u32(0); 2])));
		v100 = mul_r(v77, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v102 = mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v103 = add64(splat64(a4 as u64), v102);
		v104 = add64(splat64(a5 as u64), v102);
		v106 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v81, v100), 4);
		v107 = cne_r(v106, splat(0u32 as u32));
		v108 = v107;
		v109 = bic_r(v81, v108);
		v111 = ld_u32(base_on(&v109, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v109, v100), 4);
		v114 = orr_r(v107, cne_r(v111, splat(0u32 as u32)));
		v115 = and_r(v81, v114);
		v116 = orr_r(v80, v115);
		v117 = bic_r(v81, v116);
		v118 = any(&v117);
		if v118 {
			v123 = add_r(mul_r(sub_r(splat(a27 as u32), v85), splat(8u32 as u32)), a28);
			v124 = lda_u32(a3, v117);
			v129 = lda_u32_o(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v124), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v117);
			v131 = cge_r(v123, v129);
			v132 = and_r(v117, v131);
			v133 = orr_r(v116, v132);
			v134 = bic_r(v117, v133);
			v135 = any(&v134);
			if v135 {
				v139 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v134, v88), 4);
				v140 = if29bf7ac1a461212(cx, fp.wrapping_add(33792), v134[0], v134[1], v71, v139[0], v139[1]);
				v142 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v134, v88), 4);
				v143 = if29bf7ac1a461212(cx, fp.wrapping_add(33792), v134[0], v134[1], v71, v142[0], v142[1]);
				v145 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v134, v88), 4);
				v146 = if29bf7ac1a461212(cx, fp.wrapping_add(33792), v134[0], v134[1], v71, v145[0], v145[1]);
				v148 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(52u64)) as *const u8, ix_on(v134, v88), 4);
				v149 = if29bf7ac1a461212(cx, fp.wrapping_add(33792), v134[0], v134[1], v71, v148[0], v148[1]);
				v151 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v134, v88), 4);
				v152 = if29bf7ac1a461212(cx, fp.wrapping_add(33792), v134[0], v134[1], v71, v151[0], v151[1]);
				v154 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v134, v88), 4);
				v155 = if29bf7ac1a461212(cx, fp.wrapping_add(33792), v134[0], v134[1], v71, v154[0], v154[1]);
				v156 = add64(v152, splat64(324u64 as u64));
				v157 = lda_u32(v156, v134);
				v164 = lda_u32_o(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v157, v123), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v134);
				v167 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v164.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v168 = and_r(v134, v167);
				v169 = orr_r(v133, v168);
				v170 = bic_r(v134, v169);
				v171 = any(&v170);
				if v171 {
					'b11: {
						v174 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v170, v94), 1);
						v176 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v170, v94), 1);
						v177 = (words2(v174)[first(&v170) & 7] as u32);
						v178 = if98ea4d7127efea6(cx, fp.wrapping_add(33792), v170[0], v170[1], v140[0], v140[1], v140[2], v140[3], v149[0], v149[1], v149[2], v149[3], v152[0], v152[1], v152[2], v152[3], v123[0], v123[1], v177);
						v179 = lda_u32(v156, v170);
						v186 = lda_u32_o(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v179, v123), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v170);
						v187 = ia34608639fe1a06c(cx, fp.wrapping_add(33792), v170[0], v170[1], v140[0], v140[1], v140[2], v140[3], v186[0], v186[1], v174[0], v174[1]);
						v188 = add64(v155, splat64(320u64 as u64));
						v189 = lda_u32(v188, v170);
						v190 = sub_r(v189, splat(1u32 as u32));
						v191 = fla((fp as u64).wrapping_add(22784), 56);
						v193 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v170, v88), 4);
						v194 = if29bf7ac1a461212(cx, fp.wrapping_add(33792), v170[0], v170[1], v71, v193[0], v193[1]);
						v196 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(60u64)) as *const u8, ix_on(v170, v88), 4);
						v197 = if29bf7ac1a461212(cx, fp.wrapping_add(33792), v170[0], v170[1], v71, v196[0], v196[1]);
						v199 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v170, v88), 4);
						v200 = if29bf7ac1a461212(cx, fp.wrapping_add(33792), v170[0], v170[1], v71, v199[0], v199[1]);
						v201 = fla((fp as u64).wrapping_add(24576), 56);
						v202 = (l64(v194)[first(&v170) & 7] as u64);
						v204 = eq64(v194, splat64(v202 as u64));
						v205 = bic_r(v170, v204);
						v206 = (l64(v197)[first(&v170) & 7] as u64);
						v208 = eq64(v197, splat64(v206 as u64));
						v209 = bic_r(v170, v208);
						v210 = orr_r(v205, v209);
						v211 = (l64(v200)[first(&v170) & 7] as u64);
						v213 = eq64(v200, splat64(v211 as u64));
						v214 = bic_r(v170, v213);
						v215 = orr_r(v210, v214);
						v216 = any(&v215);
						if v216 {
							v219 = (l64(v91)[first(&v170) & 7] as u64);
							v220 = (words2(v176)[first(&v170) & 7] as u32);
							ia7e7beeea35c886d(cx, fp.wrapping_add(33792), v170[0], v170[1], v219, v194[0], v194[1], v194[2], v194[3], v197[0], v197[1], v197[2], v197[3], 5u32, v220, 2u32, v200[0], v200[1], v200[2], v200[3]);
							v222 = fla((fp as u64).wrapping_add(37376), 56);
							cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(37376), &v170, 56);
							break 'b11;
						} else {
							v225 = (l64(v91)[first(&v170) & 7] as u64);
							v226 = (words2(v176)[first(&v170) & 7] as u32);
							i18dec6e21a19207b(cx, fp.wrapping_add(33792), v170[0], v170[1], v225, v202, v206, 5u32, v226, 2u32, v211);
							v228 = (fp as u64).wrapping_add(37376);
							cpy(at((fp as u64).wrapping_add(24576), iota(0), 56), [(v228 as u64); 8], &v170, 56);
							break 'b11;
						}
					}
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(24576), &v170, 56);
					v233 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(40u64)) as *const u8, iota(0), 56);
					v234 = lda_u32(v156, v170);
					v241 = lda_u32_o(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v234, v123), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v170);
					v242 = v241;
					v243 = i7efeb049534c8b96(cx, fp.wrapping_add(33792), v170[0], v170[1], v140[0], v140[1], v140[2], v140[3], v149[0], v149[1], v149[2], v149[3], v152[0], v152[1], v152[2], v152[3], v123[0], v123[1], v177);
					v244 = cne_r(v243, splat(4294967295u32 as u32));
					v245 = (words2(v176)[first(&v170) & 7] as u32);
					v246 = ieaf3b3f82c104726(cx, fp.wrapping_add(33792), v170[0], v170[1], v140[0], v140[1], v140[2], v140[3], v149[0], v149[1], v149[2], v149[3], v152[0], v152[1], v152[2], v152[3], v123[0], v123[1], v177, v245);
					v247 = { let c0: R<4> = splat64(v71 as u64); ia72b217825194064(cx, fp.wrapping_add(33792), v170[0], v170[1], c0[0], c0[1], c0[2], c0[3], v140[0], v140[1], v140[2], v140[3], v143[0], v143[1], v143[2], v143[3], v146[0], v146[1], v146[2], v146[3], v149[0], v149[1], v149[2], v149[3], v191[0], v191[1], v191[2], v191[3], v152[0], v152[1], v152[2], v152[3], v123[0], v123[1], v187[0], v187[1], v246[0], v246[1]) };
					v248 = and_r(v247, v190);
					(v250, v251, v252, v253, v254) = (v170, 0u32, v248, splat(if false { u32::MAX } else { 0 }), v48);
					'l12: loop {
						'b17: {
							v255 = any(&v250);
							if v255 {
								v261 = cle_r(splat(v251 as u32), v190);
								v262 = and_r(v250, v261);
								v263 = any(&v262);
								if v263 {
									'b22: {
										v266 = add64(v155, splat64(384u64 as u64));
										v269 = add64(v266, cat_w(mul_r(splat(16u32 as u32), v252), R([vdupq_n_u32(0); 2])));
										v270 = { let mut b = bits(&v262); let mut o = [0; 8]; if b != 0 { let a = l64(v269);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v272 = ceq_r(v270, splat(0u32 as u32));
										v273 = and_r(v262, v272);
										v274 = any(&v273);
										if v274 {
											v278 = { let mut b = bits(&v273); let mut o = [0; 8]; if b != 0 { let a = l64(v269); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v123, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
											v279 = bsl_r(v273, v278, v270);
											v282 = v279;
											break 'b22;
										} else {
											v282 = v270;
											break 'b22;
										}
									}
									'b29: {
										v284 = ceq_r(v282, splat(0u32 as u32));
										v285 = and_r(v262, v284);
										v286 = any(&v285);
										if v286 {
											v288 = bsl_r(v285, splat(if true { u32::MAX } else { 0 }), v253);
											v289 = lda_u32(v188, v285);
											v291 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v289));
											v293 = lda_u32(add64(v155, splat64(324u64 as u64)), v285);
											v296 = add_r(v291, mul_r(mul_r(splat(8u32 as u32), v293), v252));
											(v305, v306) = (v285, 0u32);
											'l28: loop {
												'b41: {
													v307 = any(&v305);
													if v307 {
														v315 = lda_u32(add64(v140, cat_w(add_r(v187, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v305);
														v317 = clt_r(splat(v306 as u32), v315);
														v318 = and_r(v305, v317);
														v319 = any(&v318);
														if v319 {
															v325 = add64(v155, cat_w(add_r(v296, splat(8u32.wrapping_mul(v306) as u32)), R([vdupq_n_u32(0); 2])));
															v326 = { let c0: R<4> = splat64(v71 as u64); ie7d0534fe5f78c5f(cx, fp.wrapping_add(33792), v318[0], v318[1], c0[0], c0[1], c0[2], c0[3], v140[0], v140[1], v140[2], v140[3], v143[0], v143[1], v143[2], v143[3], v146[0], v146[1], v146[2], v146[3], v149[0], v149[1], v149[2], v149[3], v191[0], v191[1], v191[2], v191[3], v152[0], v152[1], v152[2], v152[3], v123[0], v123[1], v187[0], v187[1], v306) };
															sta_u64(v325, v318, v326);
															v328 = bic_r(v318, v169);
															v329 = any(&v328);
															if v329 {
																v332 = v306.wrapping_add(1u32);
																(v305, v306) = (v328, v332);
																continue 'l28;
															} else {
																break 'b41;
															}
														} else {
															break 'b41;
														}
													} else {
														break 'b41;
													}
												}
												v309 = bic_r(v285, v169);
												v310 = orr_r(v254, v309);
												(v299, v300) = (v310, v288);
												break 'b29;
											}
										} else {
											(v299, v300) = (v254, v253);
											break 'b29;
										}
									}
									'b42: {
										v301 = bic_r(v262, v299);
										v302 = bic_r(v301, v169);
										v303 = any(&v302);
										if v303 {
											v335 = sub_r(v282, splat(1u32 as u32));
											v336 = (words2(v174)[first(&v302) & 7] as u32);
											v337 = (words2(v176)[first(&v302) & 7] as u32);
											v338 = { let c0: R<4> = splat64(v71 as u64); i5dddac9a308f66fa(cx, fp.wrapping_add(33792), v302[0], v302[1], c0[0], c0[1], c0[2], c0[3], v140[0], v140[1], v140[2], v140[3], v143[0], v143[1], v143[2], v143[3], v146[0], v146[1], v146[2], v146[3], v149[0], v149[1], v149[2], v149[3], v191[0], v191[1], v191[2], v191[3], v152[0], v152[1], v152[2], v152[3], v123[0], v123[1], v187[0], v187[1], v246[0], v246[1], v335[0], v335[1], v336, v337) };
											v339 = v338;
											v340 = and_r(v302, v339);
											v341 = orr_r(v299, v340);
											v342 = bic_r(v302, v341);
											v343 = bic_r(v342, v169);
											v346 = bsl_r(v343, and_r(add_r(v252, splat(1u32 as u32)), v190), v252);
											(v349, v350) = (v341, v346);
											break 'b42;
										} else {
											(v349, v350) = (v299, v252);
											break 'b42;
										}
									}
									v351 = bic_r(v262, v349);
									v352 = bic_r(v351, v169);
									v353 = any(&v352);
									if v353 {
										v355 = v251.wrapping_add(1u32);
										(v250, v251, v252, v253, v254) = (v352, v355, v350, v300, v349);
										continue 'l12;
									} else {
										(v257, v258) = (v350, v300);
										break 'b17;
									}
								} else {
									(v257, v258) = (v252, v253);
									break 'b17;
								}
							} else {
								(v257, v258) = (v252, v253);
								break 'b17;
							}
						}
						if v171 {
							'b27: {
								v358 = v244;
								v359 = and_r(v170, v358);
								v360 = bic_r(v170, v358);
								v361 = any(&v359);
								if v361 {
									v364 = add64(v155, splat64(384u64 as u64));
									v369 = add64(v364, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v257), splat(1u32 as u32))), R([vdupq_n_u32(0); 2])));
									{ let mut b = bits(&v359); if b != 0 { let a = l64(v369); let xs = words2(v242);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
									v374 = v258;
									break 'b27;
								} else {
									v374 = splat(if v59 { u32::MAX } else { 0 });
									break 'b27;
								}
							}
							'b38: {
								v375 = any(&v360);
								if v375 {
									'b43: {
										v377 = and_r(v246, splat(2147483647u32 as u32));
										v379 = add_r(mul_r(v176, splat(8u32 as u32)), v377);
										v381 = lda_u32_o(add64(v149, splat64(324u64 as u64)), v360);
										v387 = lda_u32_o(add64(v149, cat_w(add_r(add_r(v381, mul_r(splat(128u32 as u32), v379)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v360);
										v388 = cne_r(v387, splat(0u32 as u32));
										v389 = v388;
										v390 = and_r(v360, v389);
										v391 = any(&v390);
										if v391 {
											v400 = add64(v155, splat64(384u64 as u64));
											v405 = add64(v400, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v257), splat(2u32 as u32))), R([vdupq_n_u32(0); 2])));
											v406 = { let c0: R<4> = splat64(v71 as u64); idb8de7925f3709d2(cx, fp.wrapping_add(33792), v390[0], v390[1], c0[0], c0[1], c0[2], c0[3], v140[0], v140[1], v140[2], v140[3], v149[0], v149[1], v149[2], v149[3], v191[0], v191[1], v191[2], v191[3], v152[0], v152[1], v152[2], v152[3], v123[0], v123[1]) };
											{ let mut b = bits(&v390); if b != 0 { let a = l64(v405); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v406))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b43;
										} else {
											break 'b43;
										}
									}
									v413 = ceq_r(v258, R([vdupq_n_u32(0); 2]));
									v414 = and_r(v360, v413);
									v415 = bic_r(v360, v413);
									v416 = bsl_r(v414, splat(if false { u32::MAX } else { 0 }), v374);
									v417 = any(&v415);
									if v417 {
										'b56: {
											v421 = and_r(v388, cne_r(v233, splat(0u32 as u32)));
											v422 = and_r(v415, v421);
											v423 = bic_r(v415, v421);
											v424 = any(&v422);
											if v424 {
												v427 = fla((fp as u64).wrapping_add(28416), 128);
												v428 = { let c0: R<4> = splat64(v71 as u64); ic585aaf5efa15807(cx, fp.wrapping_add(33792), v422[0], v422[1], c0[0], c0[1], c0[2], c0[3], v140[0], v140[1], v140[2], v140[3], v143[0], v143[1], v143[2], v143[3], v146[0], v146[1], v146[2], v146[3], v149[0], v149[1], v149[2], v149[3], v191[0], v191[1], v191[2], v191[3], v152[0], v152[1], v152[2], v152[3], v123[0], v123[1], v187[0], v187[1], v427[0], v427[1], v427[2], v427[3]) };
												v429 = { let c0: R<4> = splat64(v71 as u64); i8e53a3ae63075eb5(cx, fp.wrapping_add(33792), v422[0], v422[1], c0[0], c0[1], c0[2], c0[3], v149[0], v149[1], v149[2], v149[3], v191[0], v191[1], v191[2], v191[3], v377[0], v377[1], v427[0], v427[1], v427[2], v427[3], v428[0], v428[1]) };
												v431 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v242.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v432 = and_r(v422, v431);
												v433 = bic_r(v422, v431);
												v434 = ceq_r(v429, splat(0u32 as u32));
												v435 = bsl_r(v432, v434, v416);
												v436 = any(&v433);
												if v436 {
													'b63: {
														v442 = v434;
														v443 = and_r(v433, v442);
														v444 = bic_r(v433, v442);
														v445 = any(&v443);
														if v445 {
															'b66: {
																v448 = ceq_r(v178, splat(4294967295u32 as u32));
																v449 = v448;
																v450 = bic_r(v443, v449);
																v451 = any(&v450);
																if v451 {
																	v457 = (fp as u64).wrapping_add(33792);
																	core::ptr::copy((v71 as u64) as *const u8, (v457 as u64) as *mut u8, 176);
																	v465 = lda_u32_o(add64(v149, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v450);
																	v466 = { let c0: R<4> = splat64(v457 as u64); idfb642d0370db2d2(cx, fp.wrapping_add(41472), v450[0], v450[1], c0[0], c0[1], c0[2], c0[3], v155[0], v155[1], v155[2], v155[3], v257[0], v257[1], v428[0], v428[1], v465[0], v465[1]) };
																	v468 = bsl_r(v450, ceq_r(v466, splat(4294967295u32 as u32)), v448);
																	v471 = v468;
																	break 'b66;
																} else {
																	v471 = v448;
																	break 'b66;
																}
															}
															v472 = bsl_r(v443, v471, v435);
															v454 = v472;
															break 'b63;
														} else {
															v454 = v435;
															break 'b63;
														}
													}
													v455 = any(&v444);
													if v455 {
														'b72: {
															v475 = ceq_r(and_r(v429, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v476 = v475;
															v477 = and_r(v444, v476);
															v478 = any(&v477);
															if v478 {
																v481 = (fp as u64).wrapping_add(33792);
																core::ptr::copy((v71 as u64) as *const u8, (v481 as u64) as *mut u8, 176);
																v483 = fla((fp as u64).wrapping_add(39424), 56);
																cpyb((fp as u64).wrapping_add(39424), (fp as u64).wrapping_add(22784), &v477, 56);
																v485 = ld_u64(((fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
																v486 = fla((fp as u64).wrapping_add(39456), 56);
																v487 = ld_u32(((fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
																v492 = lda_u32_o(add64(v485, mul64(cat_w(add_r(v487, v377), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v477);
																v493 = if29bf7ac1a461212(cx, fp.wrapping_add(41984), v477[0], v477[1], v481, v492[0], v492[1]);
																v495 = sub_r(and_r(v429, splat(268435455u32 as u32)), splat(1u32 as u32));
																v497 = lda_u64_o(add64(v493, splat64(600u64 as u64)), v477);
																v503 = lda_u32_o(add64(v493, add64(v497, cat_w(mul_r(splat(4u32 as u32), v495), R([vdupq_n_u32(0); 2])))), v477);
																v505 = bsl_r(v477, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v503.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v475);
																v508 = v505;
																break 'b72;
															} else {
																v508 = v475;
																break 'b72;
															}
														}
														v509 = bsl_r(v444, v508, v454);
														v439 = v509;
														break 'b56;
													} else {
														v439 = v454;
														break 'b56;
													}
												} else {
													v439 = v435;
													break 'b56;
												}
											} else {
												v439 = v416;
												break 'b56;
											}
										}
										v440 = any(&v423);
										if v440 {
											'b69: {
												v511 = ceq_r(v178, splat(4294967295u32 as u32));
												v512 = v511;
												v513 = bic_r(v423, v512);
												v514 = any(&v513);
												if v514 {
													v520 = lda_u32_o(add64(v140, cat_w(add_r(v187, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v513);
													v521 = (fp as u64).wrapping_add(33792);
													core::ptr::copy((v71 as u64) as *const u8, (v521 as u64) as *mut u8, 176);
													v529 = lda_u32_o(add64(v149, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v513);
													v530 = { let c0: R<4> = splat64(v521 as u64); idfb642d0370db2d2(cx, fp.wrapping_add(41472), v513[0], v513[1], c0[0], c0[1], c0[2], c0[3], v155[0], v155[1], v155[2], v155[3], v257[0], v257[1], v520[0], v520[1], v529[0], v529[1]) };
													v531 = cne_r(v530, splat(4294967295u32 as u32));
													v532 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v242.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
													v533 = and_r(v531, splat(1));
													v536 = bsl_r(v513, ceq_r(v533, and_r(v532, splat(1))), v511);
													v539 = v536;
													break 'b69;
												} else {
													v539 = v511;
													break 'b69;
												}
											}
											v540 = bsl_r(v423, v539, v439);
											v394 = v540;
											break 'b38;
										} else {
											v394 = v439;
											break 'b38;
										}
									} else {
										v394 = v416;
										break 'b38;
									}
								} else {
									v394 = v374;
									break 'b38;
								}
							}
							v396 = ceq_r(v394, R([vdupq_n_u32(0); 2]));
							v397 = and_r(v170, v396);
							v398 = any(&v397);
							if v398 {
								v542 = lda_u32(v156, v397);
								sta_u32_o(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v542, v123), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v397, splat(1879048191u32 as u32));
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
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `semi_change_clear`'s chunk of every lane.
pub(super) unsafe fn i422b27b344a6f39b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i033fc77f2e643245(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `enc_resid`, called.
pub(super) unsafe extern "C" fn i422e78deaeac895b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	v1 = k;
	v10 = a1;
	v11 = sar64(a1, ((63i64 as i64) as u32) % 64);
	v12 = fla((fp as u64).wrapping_add(6144), 4);
	v13 = add64(v12, splat64(0u64 as u64));
	{ let v: R<4> = v10; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v15 = add64(v12, splat64(256u64 as u64));
	{ let v: R<4> = v11; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v17 = fla((fp as u64).wrapping_add(1536), 4);
	cpyw((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(6144), &v1, 16);
	v20 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v22 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v23 = fla((fp as u64).wrapping_add(2560), 4);
	i16c2f4ed3b4e8445(cx, fp.wrapping_add(5120), v1[0], v1[1], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3]);
	v25 = fla((fp as u64).wrapping_add(6656), 4);
	cpyw((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(6656), &v1, 16);
	v28 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2560).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2560).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v30 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2560).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2560).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v31 = fla((fp as u64).wrapping_add(3072), 4);
	v32 = add64(v20, v28);
	{ let v: R<4> = v32; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v34 = fla((fp as u64).wrapping_add(3328), 4);
	v35 = v22;
	v37 = add64(v35, v30);
	v39 = lt64(v32, v20);
	v40 = bic_r(v1, v39);
	{ let v: R<4> = add64(v37, cat_w(bsl_r(v40, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v46 = a0;
	v47 = sar64(a0, ((63i64 as i64) as u32) % 64);
	{ let v: R<4> = v46; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v: R<4> = v47; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v50 = fla((fp as u64).wrapping_add(4096), 4);
	v52 = fla((fp as u64).wrapping_add(5120), 4);
	cpyw((fp as u64).wrapping_add(5120), (fp as u64).wrapping_add(6144), &v1, 16);
	v54 = fla((fp as u64).wrapping_add(5632), 4);
	cpyw((fp as u64).wrapping_add(5632), (fp as u64).wrapping_add(3072), &v1, 16);
	v56 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v57 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5632)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5632)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v58 = sub64(v56, v57);
	v59 = fla((fp as u64).wrapping_add(5376), 4);
	v60 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5376)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5376)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v61 = v60;
	v62 = fla((fp as u64).wrapping_add(5888), 4);
	v63 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5888)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5888)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v65 = sub64(v61, v63);
	v66 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v67 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5632)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5632)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v69 = lt64(v66, v67);
	v70 = bic_r(v1, v69);
	v74 = sub64(v65, cat_w(bsl_r(v70, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
	v75 = fla((fp as u64).wrapping_add(6656), 4);
	{ let v: R<4> = v58; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v: R<4> = v74; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v80 = fla((fp as u64).wrapping_add(3584), 4);
	v82 = fla((fp as u64).wrapping_add(4608), 4);
	cpyw((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(6656), &v1, 16);
	return ;
}

/// `semi_change_clear_items_n`, called.
pub(super) unsafe extern "C" fn i424a2b8e5cc3adbc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = ifb64803d849ff25c(cx, fp.wrapping_add(8704), v5[0], v5[1], a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = ifb64803d849ff25c(cx, fp.wrapping_add(8704), v5[0], v5[1], a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `clif_f17_group`, called.
pub(super) unsafe extern "C" fn i427126a955b2d47f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v34: u32;
	v2 = k;
	v11 = (a3 as u64);
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = (v11.wrapping_mul(((v16 as u64))).wrapping_shr(35u64 as u32) as u32);
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = ((v25.wrapping_add(v20.wrapping_mul(64u32)) as u64)).wrapping_shl(32u64 as u32);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v29 | ((a3.wrapping_sub(v20.wrapping_mul(v34)) as u64))));
}

/// `ic_data`, called.
#[inline]
pub(super) unsafe extern "C" fn i42c062d588453db8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `consolidate_digests_items_inner`, called.
pub(super) unsafe extern "C" fn i42c9c6a19fd84db5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = ia4980a029be49252(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `text_hex`, called.
pub(super) unsafe extern "C" fn i42e924d422c18ab2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v4: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v37: R<2>;
	let mut v44: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v95: R<2>;
	'b4: {
		v4 = k;
		v16 = clt_r(a1, a2);
		v17 = v16;
		v18 = and_r(v4, v17);
		v21 = lda_u8_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v18);
		v25 = and_r(v16, ceq_r(v21, splat((43i64 as i32) as u32)));
		v26 = and_r(v4, v25);
		v28 = bsl_r(v26, add_r(a1, splat(1u32 as u32)), a1);
		v30 = ceq_r(v28, a2);
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43) = (v32, v28, splat(4294967295u32 as u32), v31, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v54 = clt_r(v40, a2);
						v55 = and_r(v39, v54);
						v56 = any(&v55);
						if v56 {
							v61 = lda_u8(add64(a0, cat_w(v40, R([vdupq_n_u32(0); 2]))), v55);
							v62 = v61;
							v63 = sub_r(v62, splat(48u32 as u32));
							v65 = clt_r(v63, splat(10u32 as u32));
							v66 = bic_r(v55, v65);
							v68 = sub_r(orr_r(v62, splat(32u32 as u32)), splat(97u32 as u32));
							v70 = clt_r(v68, splat(6u32 as u32));
							v71 = bic_r(v66, v70);
							v74 = bsl_r(v66, bsl_r(v71, splat(16u32 as u32), add_r(v68, splat(10u32 as u32))), v63);
							v76 = ceq_r(v74, splat(16u32 as u32));
							v77 = and_r(v55, v76);
							v78 = bsl_r(v77, splat(4294967295u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v55, v79);
							v81 = mul64(v43, splat64(16u64 as u64));
							v84 = bsl_w(v80, add64(v81, cat_w(v74, R([vdupq_n_u32(0); 2]))), v43);
							v86 = lt64(splat64(4294967295u64 as u64), v84);
							v87 = and_r(v80, v86);
							v88 = bsl_r(v87, splat(4294967295u32 as u32), v78);
							v89 = orr_r(v79, v87);
							v90 = bic_r(v55, v89);
							v91 = any(&v90);
							if v91 {
								v95 = bsl_r(v90, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v90, v95, v88, v89, v84);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v89, v84, v88);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v42, v43, v41);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v42, v43, v41);
						break 'b9;
					}
				}
				v49 = bic_r(v32, v46);
				v51 = bsl_r(v49, (lo::<2, 4>(v47)), v48);
				v37 = v51;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `cache_hash`, called.
pub(super) unsafe extern "C" fn i430f0037dedd57b3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v39: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 2]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<2, 4>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = id8b520fa8fea28e1(cx, fp.wrapping_add(0), v4[0], v4[1], a0[0], a0[1], a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}


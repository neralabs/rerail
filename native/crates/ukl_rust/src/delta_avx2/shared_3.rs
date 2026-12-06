//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xbound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05e0cf0b135bce42(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v67: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v224: R<2>;
	let mut v225: u64;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<1>;
	let mut v159: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: u64;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v322: R<2>;
	let mut v323: u64;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v331: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v349: bool;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v368: R<2>;
	let mut v369: u64;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v377: R<2>;
	let mut v381: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v394: bool;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: u64;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v396: R<1>;
	let mut v414: R<2>;
	let mut v418: R<2>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	'b5: {
		v1 = k;
		v13 = 0u32;
		v25 = add64(a0, splat64(184u64 as u64));
		v26 = lda_u64(v25, v1);
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v32 = lda_u32_o(add64(v28, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v33 = idebbd5fad8a1e61e(cx, fp.wrapping_add(35840), v1, v26, v32);
		v34 = lda_u64(v27, v1);
		v36 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
		v38 = lda_u32_o(add64(v34, v36), v1);
		v40 = and_r(R(core::array::from_fn(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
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
						v58 = i5d583e901cbdaf14(cx, fp.wrapping_add(35840), v49, v56, v57, v33);
						v60 = cne_r(v58, splat(4294967295u32 as u32));
						v61 = and_r(v49, v60);
						v62 = any(&v61);
						if v62 {
							v69 = fla((fp as u64).wrapping_add(35840), 56);
							cpy(at((fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v61, 56);
							v71 = fla((fp as u64).wrapping_add(35848), 56);
							v72 = ld_u64(((fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
							v77 = lda_u32_o(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 1]))), v61);
							v78 = i912142b582c92c20(cx, fp.wrapping_add(35840), v61, v57, v58);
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
						v105 = ceq_r(orr_r(v97, ceq_r(v101, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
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
						v122 = lda_u32_o(add64(v112, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v115, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
						v124 = i27cd8a26c8187e5d(cx, fp.wrapping_add(35840), v50, a0, a1, v33, v40, v122);
						v125 = lda_u64(v25, v50);
						v127 = if46f4198d99b8321(cx, fp.wrapping_add(35840), v50, v125, add64(a0, splat64(200u64 as u64)), v33);
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v50, v129);
						v131 = bic_r(v50, v129);
						v132 = any(&v130);
						if v132 {
							v140 = i41e44a9647e22dde(cx, fp.wrapping_add(35840), v130, a0, a1, a2, v127);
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
								v166 = lda_u32_o(add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v155);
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
									i6bb886342847d0f0(cx, fp.wrapping_add(35840), v176, a0, a1, a2, v33, v124);
									v189 = fla((fp as u64).wrapping_add(70656), 368);
									cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(70656), &v176, 368);
									break 'b44;
								} else {
									i6aa45b1ac82375c6(cx, fp.wrapping_add(35840), v176, v181, a1, a2, v33, v124);
									v193 = fla((fp as u64).wrapping_add(70656), 368);
									cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(70656), &v176, 368);
									break 'b44;
								}
							}
							cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(22528), &v176, 368);
							ifedd88c1629030f6(cx, fp.wrapping_add(35840), v176, a0, a1, v179, v33, v127);
							v198 = ie1d46afe3ce4e938(cx, fp.wrapping_add(35840), v176, v179);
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
					v210 = lda_u32_o(add64(v203, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v204, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v137);
					v211 = lda_u64(v25, v137);
					v217 = lda_u32_o(add64(v211, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v204, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v137);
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
								ibf8242a6f9f59cd7(cx, fp.wrapping_add(45056), v220, a0, v210);
								v253 = fla((fp as u64).wrapping_add(53760), 80);
								cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(53760), &v220, 80);
								break 'b30;
							} else {
								iab01d58d32b19110(cx, fp.wrapping_add(45056), v220, v225, v210);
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
					v239 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v235.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v240 = bic_r(v137, v239);
					v241 = bsl_r(v240, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v242 = i47ea6a4079302792(cx, fp.wrapping_add(35840), v137, a0, a1);
					v243 = add64(a0, splat64(200u64 as u64));
					v244 = i12a4f5b57a0cb01b(cx, fp.wrapping_add(35840), v137, v243, v241, v242);
					v246 = i12a4f5b57a0cb01b(cx, fp.wrapping_add(35840), v137, v243, sub_r(R([vdupq_n_u32(0); 1]), v241), v242);
					v248 = ceq_r(v217, splat(4294967295u32 as u32));
					v249 = and_r(v137, v248);
					v250 = any(&v249);
					if v250 {
						v266 = orr_r(v218, ceq_r(v246, R([vdupq_n_u32(0); 1])));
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
									i12b1d164e3362e19(cx, fp.wrapping_add(35840), v270, a0, v210);
									v289 = fla((fp as u64).wrapping_add(53760), 368);
									cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(53760), &v270, 368);
									break 'b45;
								} else {
									i2038aa69780055a3(cx, fp.wrapping_add(35840), v270, v281, v210);
									v293 = fla((fp as u64).wrapping_add(53760), 368);
									cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(53760), &v270, 368);
									break 'b45;
								}
							}
							cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v270, 368);
							v297 = ie1d46afe3ce4e938(cx, fp.wrapping_add(35840), v270, v279);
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
											ibf8242a6f9f59cd7(cx, fp.wrapping_add(45056), v307, a0, v217);
											v334 = fla((fp as u64).wrapping_add(53760), 80);
											cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(53760), &v307, 80);
											break 'b56;
										} else {
											iab01d58d32b19110(cx, fp.wrapping_add(45056), v307, v323, v217);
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
					v315 = orr_r(v218, ceq_r(v246, R([vdupq_n_u32(0); 1])));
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
												ibf8242a6f9f59cd7(cx, fp.wrapping_add(35840), v364, a0, v348);
												v377 = fla((fp as u64).wrapping_add(44544), 80);
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(44544), &v364, 80);
												break 'b67;
											} else {
												iab01d58d32b19110(cx, fp.wrapping_add(35840), v364, v369, v348);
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
														ibf8242a6f9f59cd7(cx, fp.wrapping_add(35840), v400, a0, v392);
														v414 = fla((fp as u64).wrapping_add(44544), 80);
														cpyb((fp as u64).wrapping_add(14848), (fp as u64).wrapping_add(44544), &v400, 80);
														break 'b76;
													} else {
														iab01d58d32b19110(cx, fp.wrapping_add(35840), v400, v406, v392);
														v418 = fla((fp as u64).wrapping_add(44544), 80);
														cpyb((fp as u64).wrapping_add(14848), (fp as u64).wrapping_add(44544), &v400, 80);
														break 'b76;
													}
												}
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(14848), &v400, 80);
												v423 = ld_u32(((fp as u64).wrapping_add(14848).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v424 = i13888049e247ea3d(cx, fp.wrapping_add(35840), v400, v404);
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

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0658372e5d29e166(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v9: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: R<1>;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u64;
	let mut v169: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v181: u64;
	let mut v183: u32;
	let mut v187: u32;
	v9 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(38912), v9);
	v59 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(38912), v9, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(38912), v9, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = v81.wrapping_add(360u64);
			v83 = (((v82 as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v9, v103);
			v105 = bic_r(v9, v104);
			v106 = any(&v105);
			if v106 {
				v109 = cne_r(v96, splat(0u32 as u32));
				v110 = and_r(v105, v109);
				v111 = orr_r(v104, v110);
				v112 = bic_r(v105, v111);
				v113 = any(&v112);
				if v113 {
					'b14: {
						v116 = (fp as u64).wrapping_add(19968);
						v117 = (fp as u64).wrapping_add(26880);
						ic8dff97a8b583b75(cx, fp.wrapping_add(38912), v112, v56, v70, v73, true);
						v119 = (fp as u64).wrapping_add(58880);
						core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 216);
						core::ptr::copy((v119 as u64) as *const u8, (v116 as u64) as *mut u8, 216);
						v123 = (((v117.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
						v125 = (((v117.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v126 = (fp as u64).wrapping_add(33792);
						v127 = v70.wrapping_add(4u64);
						v128 = (((v127 as u64)) as *const u32).read_unaligned();
						v129 = i3da52405010071fc(cx, fp.wrapping_add(38912), v112, v56, v128);
						v130 = (fp as u64).wrapping_add(35840);
						i2aad52c6f8475174(cx, fp.wrapping_add(38912), v112, v129, v125);
						v132 = (fp as u64).wrapping_add(41984);
						core::ptr::copy((v132 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
						core::ptr::copy((v132 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
						v136 = (((v130.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v137 = (((v127 as u64)) as *const u32).read_unaligned();
						v138 = i3da52405010071fc(cx, fp.wrapping_add(38912), v112, v56, v137);
						v140 = (((v123.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
						if ((v140 != 0u32)) {
							v144 = (fp as u64).wrapping_add(38912);
							core::ptr::copy((v126 as u64) as *const u8, (v144 as u64) as *mut u8, 64);
							v146 = (((v144 as u64)) as *const u64).read_unaligned();
							{ let a = [(v146.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v112); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						v151 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
						v153 = (((v151 as u64)) as *const u64).read_unaligned();
						v155 = (((v153.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v155 != 0u32)))) {
							i8e86d46ebd35eb03(cx, fp.wrapping_add(38912), v112, v116, v138);
							break 'b17;
						} else {
							break 'b17;
						}
					}
					'b20: {
						v163 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v164 = i3da52405010071fc(cx, fp.wrapping_add(38912), v112, v56, v163);
						i892d79f1031dc721(cx, fp.wrapping_add(38912), v112, v116, v126, v138, v164);
						core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
						v167 = (((v151 as u64)) as *const u64).read_unaligned();
						v169 = (((v167.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v169 != 0u32)))) {
							v173 = v81.wrapping_add(372u64);
							v175 = (((v138.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v173 as u64)) as *mut u32).write_unaligned(((v175 as u32)));
							break 'b20;
						} else {
							break 'b20;
						}
					}
					core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
					v181 = (((v151 as u64)) as *const u64).read_unaligned();
					v183 = (((v181.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v183 != 0u32)) {
						v187 = (((v136.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v82 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v187)));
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
	}
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i067df48eef16ca5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: bool;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v46: R<1>;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v63: R<1>;
	let mut v70: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v29: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, 0u32, splat(v11 as u32), v6);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v18)) as u64)));
			v25 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((v25 as i64)) != (0i64 as i64));
			if v27 {
				v32 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
				v35 = bsl_r(v17, eq64(splat64(((v32 as i64)) as u64), a1), splat(if v27 { u32::MAX } else { 0 }));
				v38 = v35;
				break 'b4;
			} else {
				v38 = splat(if v27 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b9: {
			v39 = v38;
			v40 = and_r(v17, v39);
			v41 = any(&v40);
			if v41 {
				'b10: {
					if ((v18 == 0u32)) {
						v57 = splat(5u32 as u32);
						break 'b10;
					} else {
						'b15: {
							v55 = (v18 == 2u32);
							if v55 {
								v65 = splat(if v55 { u32::MAX } else { 0 });
								break 'b15;
							} else {
								v63 = bsl_r(v40, splat(if ((v18 == 3u32)) { u32::MAX } else { 0 }), splat(if v55 { u32::MAX } else { 0 }));
								v65 = v63;
								break 'b15;
							}
						}
						v66 = v65;
						v67 = bic_r(v40, v66);
						v68 = bsl_r(v67, splat(3u32 as u32), splat(4u32 as u32));
						v57 = v68;
						break 'b10;
					}
				}
				v59 = bsl_r(v40, ceq_r(v57, a2), v38);
				v46 = v59;
				break 'b9;
			} else {
				v46 = v38;
				break 'b9;
			}
		}
		'b18: {
			v47 = v46;
			v48 = and_r(v17, v47);
			v49 = bsl_r(v48, splat(v18 as u32), v19);
			v50 = orr_r(v20, v48);
			v51 = bic_r(v17, v50);
			v52 = any(&v51);
			if v52 {
				v70 = v18.wrapping_add(1u32);
				if v52 {
					if ((v70 < 7u32)) {
						(v17, v18, v19, v20) = (v51, v70, v49, v50);
						continue 'l1;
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
		v29 = bic_r(v1, v50);
		return bsl_r(v29, splat(4294967295u32 as u32), v49);
	}
}

/// `enc_slope`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06cf24d52f1bff2f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	'b3: {
		v6 = k;
		v17 = clt_r(a2, splat(2u32 as u32));
		v18 = and_r(v6, v17);
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			v22 = fla((fp as u64).wrapping_add(768), 4);
			v23 = fla((fp as u64).wrapping_add(7424), 4);
			{ let v: R<2> = a1; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v26 = fla((fp as u64).wrapping_add(7680), 4);
			{ let v: R<2> = sar64(a1, ((63i64 as i64) as u32) % 64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v29 = fla((fp as u64).wrapping_add(8192), 4);
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v31 = fla((fp as u64).wrapping_add(1792), 4);
			cpyw((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(7424), &v19, 16);
			{ let v: R<2> = a0; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			{ let v: R<2> = sar64(a0, ((63i64 as i64) as u32) % 64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v38 = fla((fp as u64).wrapping_add(2304), 4);
			cpyw((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(7424), &v19, 16);
			v40 = fla((fp as u64).wrapping_add(7168), 4);
			cpyw((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(1792), &v19, 16);
			v42 = fla((fp as u64).wrapping_add(7680), 4);
			cpyw((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(2304), &v19, 16);
			v44 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v45 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v46 = sub64(v44, v45);
			v47 = fla((fp as u64).wrapping_add(7424), 4);
			v48 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v49 = v48;
			v50 = fla((fp as u64).wrapping_add(7936), 4);
			v51 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v53 = sub64(v49, v51);
			v54 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v55 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v57 = lt64(v54, v55);
			v58 = bic_r(v19, v57);
			v62 = sub64(v53, cat_w(bsl_r(v58, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])));
			v63 = fla((fp as u64).wrapping_add(8704), 4);
			v64 = add64(v63, splat64(0u64 as u64));
			{ let v: R<2> = v46; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v66 = add64(v63, splat64(256u64 as u64));
			{ let v: R<2> = v62; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v68 = fla((fp as u64).wrapping_add(1280), 4);
			cpyw((fp as u64).wrapping_add(1280), (fp as u64).wrapping_add(8704), &v19, 16);
			cpyw((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(8704), &v19, 16);
			v72 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v73 = lt64s(v72, splat64((0i64 as i64) as u64));
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v77 = fla((fp as u64).wrapping_add(4096), 4);
			cpyw((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(7424), &v19, 16);
			cpyw((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(768), &v19, 16);
			v81 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v82 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v83 = sub64(v81, v82);
			v84 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v85 = v84;
			v86 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v88 = sub64(v85, v86);
			v89 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v90 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v92 = lt64(v89, v90);
			v93 = bic_r(v19, v92);
			v97 = sub64(v88, cat_w(bsl_r(v93, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])));
			{ let v: R<2> = v83; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			{ let v: R<2> = v97; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v100 = fla((fp as u64).wrapping_add(3584), 4);
			cpyw((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(8704), &v19, 16);
			v103 = fla((fp as u64).wrapping_add(7936), 4);
			cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(768), &v19, 16);
			v105 = v73;
			v106 = and_r(v19, v105);
			v107 = bic_r(v19, v105);
			v108 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v109 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v111 = bsl_w(v107, v109, v108);
			v112 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v113 = fla((fp as u64).wrapping_add(8192), 4);
			v114 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v115 = bsl_w(v107, v114, v112);
			v116 = fla((fp as u64).wrapping_add(9216), 4);
			v117 = v111;
			{ let v: R<2> = v117; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			{ let v: R<2> = v115; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v122 = fla((fp as u64).wrapping_add(3072), 4);
			cpyw((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(9216), &v19, 16);
			cpyw((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(9216), &v19, 16);
			v126 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v128 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
			v129 = shl64(v126, (16u64 as u32) % 64);
			v130 = shr64(v126, (48u64 as u32) % 64);
			v132 = shl64(bsl_w(v19, { let w0 = l64(v130); let w1 = l64(v128); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v134 = orr_r(v132, shr64(v129, (32u64 as u32) % 64));
			v135 = bsl_w(v19, { let w0 = l64(v134); let w1 = l64(v128); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2]));
			v137 = shl64(bsl_w(v19, { let w0 = l64(v134); let w1 = l64(v128); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v140 = orr_r(v137, and_r(v129, splat64(((4294967295u32 as u64)) as u64)));
			v141 = shl64(v135, (32u64 as u32) % 64);
			v143 = orr_r(v141, bsl_w(v19, { let w0 = l64(v140); let w1 = l64(v128); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v145 = sub64(splat64(0u64 as u64), v143);
			v148 = bsl_w(v19, bsl_w(v107, v143, v145), splat64((0i64 as i64) as u64));
			v151 = v148;
			break 'b3;
		} else {
			v151 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v151;
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06d7d04b0f30365b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<1>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i872bb6dcec45ae12(cx, fp.wrapping_add(8192), v1, v61);
	return;
}

/// `fx_wants`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06f53402dd01b713(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `merge_digests_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i070aa883ed654581(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v7: R<1>;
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
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	i2a65e354c8445799(cx, fp.wrapping_add(46592), v7);
	v56 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(46592), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(46592), v7, v59);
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
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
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
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			ic2e5853667289005(cx, fp.wrapping_add(46592), v7, v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(66560), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i3da52405010071fc(cx, fp.wrapping_add(46592), v7, v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 4);
			i111923976bd307b7(cx, fp.wrapping_add(46592), v7, v133, v129);
			v136 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(49664), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i3da52405010071fc(cx, fp.wrapping_add(46592), v7, v53, v139);
			v141 = fla((fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = i3da52405010071fc(cx, fp.wrapping_add(46592), v7, v53, v143);
			v145 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32_o(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((fp as u64).wrapping_add(42496), 4);
			i790cf73dd786f7c2(cx, fp.wrapping_add(46592), v7, splat64(v144 as u64), v122, v149);
			v152 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(72704), &v7, 104);
			id62806e293a3e538(cx, fp.wrapping_add(46592), v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i070da822ba42a6b5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v13: R<1>;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v49: bool;
	let mut v56: u32;
	let mut v57: u64;
	let mut v62: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v71: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v78: u32;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v95: u32;
	v2 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v20 = (fp as u64).wrapping_add(7680);
	v21 = (fp as u64).wrapping_add(10240);
	i67c6cb7ce43562bb(cx, fp.wrapping_add(18944), v2, a0, v17);
	v23 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 80);
	core::ptr::copy((v23 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
	v27 = (((v21.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v29 = (((v21.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v31 = (((v21.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v33 = (((v21.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v35, v36, v37, v38, v39, v40, v41) = (v31, v29, a1, 0u32, v27, v13, v33);
	'l1: loop {
		'b9: {
			'b4: {
				v42 = v35.wrapping_sub(v36);
				v43 = i6a55ed9f059009bf(cx, fp.wrapping_add(18944), v2, v20);
				v44 = v42.wrapping_add(v43);
				if ((v37 < v44)) {
					break 'b4;
				} else {
					if ((v38.wrapping_add(1u32) == v19)) {
						break 'b4;
					} else {
						v56 = v37.wrapping_sub(v44);
						v57 = (fp as u64).wrapping_add(13568);
						i67c6cb7ce43562bb(cx, fp.wrapping_add(18944), v2, a0, v41);
						core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 80);
						core::ptr::copy((v23 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
						v62 = (((v57.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
						v64 = (((v57.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v66 = (((v57.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v57.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						(v86, v87, v88, v89, v90, v91) = (v40, v66, v64, v56, v62, v68);
						break 'b9;
					}
				}
			}
			'b10: {
				(((a3 as u64)) as *mut u8).write_unaligned((((v37 >= v42)) as u8));
				v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
				if v49 {
					v71 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v74 = i0ab8d8ba84b44132(cx, fp.wrapping_add(20480), v2, v39, 0u32, v71.wrapping_add(v37).wrapping_sub(v42), 1u32, 0u64);
					v76 = (((v74 as i64)) as u32);
					v80 = v76;
					break 'b10;
				} else {
					v78 = v36.wrapping_add(v37);
					v80 = v78;
					break 'b10;
				}
			}
			(((a2 as u64)) as *mut u32).write_unaligned(v80);
			v82 = (fp as u64).wrapping_add(16384);
			core::ptr::copy((v20 as u64) as *const u8, (v82 as u64) as *mut u8, 80);
			v84 = orr_r(v40, v2);
			(v86, v87, v88, v89, v90, v91) = (v84, v35, v36, v37, v39, v41);
			break 'b9;
		}
		v92 = bic_r(v2, v86);
		v93 = any(&v92);
		if v93 {
			v95 = v38.wrapping_add(1u32);
			if v93 {
				(v35, v36, v37, v38, v39, v40, v41) = (v87, v88, v89, v95, v90, v86, v91);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07100f8dc364e74a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v63: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(14336);
		ic8dff97a8b583b75(cx, fp.wrapping_add(39936), v2, a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i3da52405010071fc(cx, fp.wrapping_add(39936), v2, a0, v21);
		v23 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(39936), v2, v22, v18);
		v25 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v25 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = i3da52405010071fc(cx, fp.wrapping_add(39936), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			v38 = (fp as u64).wrapping_add(39936);
			core::ptr::copy((v11 as u64) as *const u8, (v38 as u64) as *mut u8, 216);
			v40 = (fp as u64).wrapping_add(40120);
			v41 = (((v40 as u64)) as *const u64).read_unaligned();
			v43 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v43.wrapping_add(8u32);
			v45 = (fp as u64).wrapping_add(25600);
			i51982775fbd0472d(cx, fp.wrapping_add(39936), v2, v11);
			v47 = (fp as u64).wrapping_add(55808);
			core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 216);
			v49 = (((v45 as u64)) as *const u32).read_unaligned();
			v50 = (fp as u64).wrapping_add(32512);
			i51982775fbd0472d(cx, fp.wrapping_add(39936), v2, v11);
			core::ptr::copy((v47 as u64) as *const u8, (v50 as u64) as *mut u8, 216);
			v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v55 = v49.wrapping_add(v54);
			core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v57 = (((v30 as u64)) as *const u64).read_unaligned();
			v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v60 = v55.wrapping_mul(v59);
			if ((v44 > v60)) {
				v63 = v44;
				break 'b3;
			} else {
				v63 = v60;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i076a4156262815cd(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v57: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: u32;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v216: u32;
	let mut v218: R<1>;
	let mut v220: u32;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v273: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v298: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v447: u32;
	let mut v451: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v340: R<1>;
	let mut v344: R<1>;
	let mut v347: R<1>;
	let mut v349: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v311: R<2>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v369: R<1>;
	let mut v370: u32;
	let mut v363: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v317: u32;
	let mut v320: R<2>;
	let mut v371: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v476: u32;
	let mut v477: u64;
	let mut v478: u64;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v497: R<1>;
	let mut v503: R<1>;
	let mut v509: R<1>;
	let mut v515: R<1>;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v523: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v408: R<1>;
	let mut v409: u32;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v533: R<1>;
	let mut v535: R<2>;
	let mut v536: R<1>;
	let mut v539: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v395: R<2>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v373: R<1>;
	let mut v375: u32;
	let mut v377: R<2>;
	let mut v382: R<2>;
	let mut v383: i32;
	let mut v387: R<1>;
	let mut v410: bool;
	let mut v406: R<1>;
	let mut v544: R<1>;
	let mut v546: R<2>;
	let mut v551: R<1>;
	let mut v557: R<1>;
	let mut v574: R<1>;
	let mut v578: R<1>;
	let mut v579: R<2>;
	let mut v582: R<1>;
	let mut v583: u32;
	let mut v401: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v562: u32;
	let mut v563: u64;
	let mut v564: R<2>;
	let mut v566: R<1>;
	let mut v584: bool;
	let mut v430: R<2>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v412: R<1>;
	let mut v415: R<2>;
	let mut v572: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v436: u32;
	let mut v596: R<2>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v602: u32;
	let mut v608: R<1>;
	let mut v611: R<1>;
	let mut v617: R<1>;
	let mut v619: R<2>;
	let mut v624: R<2>;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v631: u32;
	let mut v632: u64;
	let mut v633: R<2>;
	let mut v634: u64;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v657: u32;
	let mut v658: u64;
	let mut v659: u32;
	let mut v660: u64;
	let mut v662: u32;
	v14 = k;
	v57 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (fp as u64).wrapping_add(7936);
	v79 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(33280), v14);
	v81 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v81 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = i1589d6829c219f01(cx, fp.wrapping_add(33280), v14, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v88 = i31c96e1c255d59d3(cx, fp.wrapping_add(33280), v14, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v76) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v105 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 != 0u32);
			if v106 {
				v113 = v106;
				break 'b5;
			} else {
				v110 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v111 = (v110 != 0u32);
				v113 = v111;
				break 'b5;
			}
		}
		if v113 {
			return ;
		} else {
			v118 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(8u32) as u32), a28);
			v123 = (((v102.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v14, v125);
			v127 = bic_r(v14, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i3da52405010071fc(cx, fp.wrapping_add(33280), v127, v78, v131);
				v134 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = i3da52405010071fc(cx, fp.wrapping_add(33280), v127, v78, v134);
				v137 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = i3da52405010071fc(cx, fp.wrapping_add(33280), v127, v78, v137);
				v140 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v141 = i3da52405010071fc(cx, fp.wrapping_add(33280), v127, v78, v140);
				v143 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = i3da52405010071fc(cx, fp.wrapping_add(33280), v127, v78, v143);
				v146 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v147 = i3da52405010071fc(cx, fp.wrapping_add(33280), v127, v78, v146);
				v148 = v144.wrapping_add(324u64);
				v149 = (((v148 as u64)) as *const u32).read_unaligned();
				v153 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v149 as u32), v118), splat(3u32 as u32))));
				v156 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v127, v153), 1);
				v159 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v160 = and_r(v127, v159);
				v161 = orr_r(v126, v160);
				v162 = bic_r(v127, v161);
				v163 = any(&v162);
				if v163 {
					v166 = (((v95 as u64)) as *const u32).read_unaligned();
					v168 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v169 = i4d335cc41ee28926(cx, fp.wrapping_add(33280), v162, v132, v141, v144, v118, v166);
					v170 = ia34b43c7b80f9176(cx, fp.wrapping_add(33280), v162, v132, v141, v144, v118, v166, v168);
					v171 = cne_r(v170, splat(4294967295u32 as u32));
					v173 = and_r(v171, cne_r(v170, splat(4294967294u32 as u32)));
					v175 = and_r(v173, cne_r(v170, splat(4294967293u32 as u32)));
					v179 = ceq_r(and_r(v175, cne_r(v170, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v180 = and_r(v162, v179);
					v181 = orr_r(v161, v180);
					v182 = bic_r(v162, v181);
					v183 = any(&v182);
					if v183 {
						'b18: {
							v186 = (((v148 as u64)) as *const u32).read_unaligned();
							v190 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v186 as u32), v118), splat(0u32 as u32))));
							v193 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v182, v190), 1);
							v194 = iea754ffa438d9f03(cx, fp.wrapping_add(33280), v182, v132, v193, v166);
							v195 = and_r(v156, splat(268435455u32 as u32));
							v196 = add_r(v194, splat(8u32 as u32));
							v199 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v182, v196), 1);
							v200 = (fp as u64).wrapping_add(23552);
							v201 = v92.wrapping_add(56u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = i3da52405010071fc(cx, fp.wrapping_add(33280), v182, v78, v202);
							v204 = v92.wrapping_add(60u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = i3da52405010071fc(cx, fp.wrapping_add(33280), v182, v78, v205);
							v208 = (((v92.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v209 = i3da52405010071fc(cx, fp.wrapping_add(33280), v182, v78, v208);
							v210 = (fp as u64).wrapping_add(25344);
							i6ae44a80434143d0(cx, fp.wrapping_add(33280), v182, v92, v203, v206, 5u32, v168, 2u32, v209);
							v212 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v212 as u64) as *const u8, (v210 as u64) as *mut u8, 56);
							core::ptr::copy((v212 as u64) as *const u8, (v200 as u64) as *mut u8, 56);
							v216 = (((v210.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v218 = add_r(splat(v168.wrapping_mul(8u32) as u32), v170);
							v220 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v223 = add_r(add_r(splat(v220 as u32), mul_r(splat(128u32 as u32), v218)), splat(8u32 as u32));
							v226 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v182, v223), 1);
							v227 = cne_r(v226, splat(0u32 as u32));
							v228 = ia9f95d7cc8b66d90(cx, fp.wrapping_add(33280), v182, splat64(v132 as u64), v141, v144, v118, v166);
							v230 = cne_r(v228, splat(4294967295u32 as u32));
							v231 = and_r(v182, v230);
							v232 = any(&v231);
							if v232 {
								v235 = ifb1933220106920e(cx, fp.wrapping_add(33280), v231, v78, v132, v135, v138, v141, v200, v144, v147, v118, v166, v168);
								v237 = ceq_r(v235, splat(4294967295u32 as u32));
								v238 = and_r(v231, v237);
								v239 = orr_r(v181, v238);
								v240 = bic_r(v231, v239);
								v241 = any(&v240);
								if v241 {
									'b24: {
										v248 = mul_r(splat(4u32 as u32), v235);
										v251 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(2u32 as u32))));
										v254 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v251), 1);
										v255 = cat_w(v254, R([vdupq_n_u32(0); 1]));
										v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(1u32 as u32))));
										v261 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v258), 1);
										v264 = add64(v255, sx64(v261));
										v265 = cne_r(v195, splat(268435455u32 as u32));
										v268 = and_r(v265, cne_r(v195, splat(268435454u32 as u32)));
										v269 = and_r(v240, v268);
										v270 = any(&v269);
										if v270 {
											v273 = add_r(splat(5u32 as u32), v170);
											v277 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v273.0[r], v269.0[r])));
											v278 = i26aa269383ae28bc(cx, fp.wrapping_add(33280), v269, v78, v277);
											(v296, v297) = (v269, 0u32);
											'l23: loop {
												'b35: {
													v298 = any(&v296);
													if v298 {
														v306 = clt_r(splat(v297 as u32), v199);
														v307 = and_r(v296, v306);
														v308 = any(&v307);
														if v308 {
															v311 = i357a1d577a365933(cx, fp.wrapping_add(33280), v307, v78, v132, v135, v138, v141, v200, v144, v118, v194, v297);
															i85863e8d580394d4(cx, fp.wrapping_add(33280), v307, v278, v195, splat(v297 as u32), v311);
															v313 = bic_r(v307, v239);
															v314 = any(&v313);
															if v314 {
																v317 = v297.wrapping_add(1u32);
																(v296, v297) = (v313, v317);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v300 = bic_r(v269, v239);
													v301 = v227;
													v302 = and_r(v300, v301);
													v303 = any(&v302);
													if v303 {
														v320 = i437a17a93109d23c(cx, fp.wrapping_add(33280), v302, v78, v132, v141, v200, v144, v118);
														i85863e8d580394d4(cx, fp.wrapping_add(33280), v302, v278, v195, v199, v320);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v325 = eq64(v255, splat64((0i64 as i64) as u64));
												v326 = bic_r(v300, v325);
												v328 = bsl_r(v326, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v330 = lda_u64_o(add64(v278, splat64(600u64 as u64)), v300);
												v335 = add64(v278, add64(v330, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 1]))));
												v336 = v328;
												sta_u32_o(v335, v300, v336);
												i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(34816), v300, v278, v195, v336);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v283 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(3u32 as u32))));
									v286 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v283), 1);
									v287 = eq64(v255, v264);
									v290 = orr_r(v287, ceq_r(v286, splat(268435455u32 as u32)));
									v291 = and_r(v240, v290);
									v292 = orr_r(v239, v291);
									v293 = bic_r(v240, v292);
									v294 = any(&v293);
									if v294 {
										'b44: {
											v340 = ia9f95d7cc8b66d90(cx, fp.wrapping_add(35328), v293, splat64(v132 as u64), v141, v144, v118, v166);
											v344 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v340), splat(4u32 as u32))));
											v347 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v293, v344), 1);
											v349 = add_r(splat(5u32 as u32), and_r(v347, splat(7)));
											v353 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v349.0[r], v293.0[r])));
											v354 = i26aa269383ae28bc(cx, fp.wrapping_add(33280), v293, v78, v353);
											v356 = lt64s(splat64((0i64 as i64) as u64), v255);
											v357 = and_r(v293, v356);
											v358 = any(&v357);
											if v358 {
												(v369, v370) = (v357, 0u32);
												'l43: loop {
													'b57: {
														v371 = any(&v369);
														if v371 {
															v390 = clt_r(splat(v370 as u32), v199);
															v391 = and_r(v369, v390);
															v392 = any(&v391);
															if v392 {
																v395 = i357a1d577a365933(cx, fp.wrapping_add(33280), v391, v78, v132, v135, v138, v141, v200, v144, v118, v194, v370);
																i85863e8d580394d4(cx, fp.wrapping_add(33280), v391, v354, v286, splat(v370 as u32), v395);
																v397 = bic_r(v391, v292);
																v398 = any(&v397);
																if v398 {
																	v401 = v370.wrapping_add(1u32);
																	(v369, v370) = (v397, v401);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v373 = bic_r(v357, v292);
													i85863e8d580394d4(cx, fp.wrapping_add(33280), v373, v354, v286, v199, v255);
													v375 = ((-1i64 as i32) as u32);
													v377 = lda_u64(add64(v354, splat64(600u64 as u64)), v373);
													v382 = add64(v354, add64(v377, cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 1]))));
													v383 = (v375 as i32);
													sta_u32_o(v382, v373, splat(v383 as u32));
													i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(34816), v373, v354, v286, splat(v383 as u32));
													v387 = bsl_r(v373, add_r(v286, splat(1u32 as u32)), v286);
													v363 = v387;
													break 'b44;
												}
											} else {
												v363 = v286;
												break 'b44;
											}
										}
										'b59: {
											v365 = lt64s(splat64((0i64 as i64) as u64), v264);
											v366 = and_r(v293, v365);
											v367 = any(&v366);
											if v367 {
												(v408, v409) = (v366, 0u32);
												'l58: loop {
													'b72: {
														v410 = any(&v408);
														if v410 {
															v425 = clt_r(splat(v409 as u32), v199);
															v426 = and_r(v408, v425);
															v427 = any(&v426);
															if v427 {
																v430 = i357a1d577a365933(cx, fp.wrapping_add(33280), v426, v78, v132, v135, v138, v141, v200, v144, v118, v194, v409);
																i85863e8d580394d4(cx, fp.wrapping_add(33280), v426, v354, v363, splat(v409 as u32), v430);
																v432 = bic_r(v426, v292);
																v433 = any(&v432);
																if v433 {
																	v436 = v409.wrapping_add(1u32);
																	(v408, v409) = (v432, v436);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v412 = bic_r(v366, v292);
													i85863e8d580394d4(cx, fp.wrapping_add(33280), v412, v354, v363, v199, v264);
													v415 = lda_u64(add64(v354, splat64(600u64 as u64)), v412);
													sta_u32_o(add64(v354, add64(v415, cat_w(mul_r(splat(4u32 as u32), v363), R([vdupq_n_u32(0); 1])))), v412, splat((1i64 as i32) as u32));
													i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(34816), v412, v354, v363, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v406 = orr_r(v292, v293);
										v244 = v406;
										break 'b18;
									} else {
										v244 = v292;
										break 'b18;
									}
								} else {
									v244 = v239;
									break 'b18;
								}
							} else {
								v244 = v181;
								break 'b18;
							}
						}
						v245 = bic_r(v182, v244);
						v246 = any(&v245);
						if v246 {
							v440 = ceq_r(v195, splat(268435455u32 as u32));
							v441 = and_r(v245, v440);
							v442 = orr_r(v244, v441);
							v443 = bic_r(v245, v442);
							v444 = any(&v443);
							if v444 {
								'b38: {
									v447 = (((v148 as u64)) as *const u32).read_unaligned();
									v451 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v447 as u32), v118), splat(2u32 as u32))));
									v454 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v443, v451), 1);
									v456 = v454;
									v457 = iff8707fa4504244b(cx, fp.wrapping_add(33280), v443, v132, v141, v144, v118, v166, v168);
									v458 = i401b56530690720b(cx, fp.wrapping_add(33280), v443, v78, v132, v135, v138, v141, v200, v144, v147, v118, v194, v457, v166, v168);
									v460 = and_r(v227, splat(if ((v216 != 0u32)) { u32::MAX } else { 0 }));
									v461 = v460;
									v462 = and_r(v443, v461);
									v463 = any(&v462);
									if v463 {
										v466 = fla((fp as u64).wrapping_add(28160), 128);
										v467 = i57d37aa183e4458b(cx, fp.wrapping_add(33280), v462, splat64(v78 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v144 as u64), v118, v194, v466);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v470 = v456;
									v472 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v470.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v473 = and_r(v443, v472);
									v474 = any(&v473);
									if v474 {
										'b60: {
											v476 = (((v201 as u64)) as *const u32).read_unaligned();
											v477 = i3da52405010071fc(cx, fp.wrapping_add(33280), v473, v78, v476);
											v478 = (fp as u64).wrapping_add(33280);
											core::ptr::copy((v78 as u64) as *const u8, (v478 as u64) as *mut u8, 176);
											v480 = mul_r(splat(8u32 as u32), v169);
											v483 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(2u32 as u32))));
											v485 = add64(splat64(v141 as u64), cat_w(v483, R([vdupq_n_u32(0); 1])));
											v486 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v473, v483), 1);
											v487 = ia1bd71e57531c966(cx, fp.wrapping_add(40960), v473, v478, v147, v458, v199, v486);
											v488 = mul_r(splat(8u32 as u32), v195);
											v491 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v491, 1, v473, v169);
											v497 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v497, 1, v473, v487);
											v503 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v503, 1, v473, splat(0u32 as u32));
											v509 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v509, 1, v473, splat(268435455u32 as u32));
											v515 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(4u32 as u32))));
											v517 = add64(splat64(v477 as u64), cat_w(v515, R([vdupq_n_u32(0); 1])));
											v518 = and_r(v473, v461);
											v519 = bic_r(v473, v461);
											v520 = any(&v518);
											if v520 {
												v527 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v518, v483), 1);
												v530 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(1u32 as u32))));
												v533 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v518, v530), 1);
												v535 = i71f9f898b0451e24(cx, fp.wrapping_add(33280), v518, v78, v527, v487, sub_r(v533, splat(1u32 as u32)));
												v536 = lo::<1, 2>(v535);
												v539 = v536;
												break 'b60;
											} else {
												v539 = splat(v57 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v515, 1, v473, bsl_r(v519, splat(0u32 as u32), v539));
											v544 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(5u32 as u32))));
											v546 = add64(splat64(v477 as u64), cat_w(v544, R([vdupq_n_u32(0); 1])));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v544, 1, v473, bsl_r(v519, splat(0u32 as u32), splat(1u32 as u32)));
											v551 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v551, 1, v473, splat(0u32 as u32));
											v557 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v557, 1, v473, splat(0u32 as u32));
											if v520 {
												v562 = (((v204 as u64)) as *const u32).read_unaligned();
												v563 = i3da52405010071fc(cx, fp.wrapping_add(33280), v518, v78, v562);
												v564 = fla((fp as u64).wrapping_add(28160), 128);
												v566 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i58f580ba8846a5ba(cx, fp.wrapping_add(33280), v518, splat64(v78 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v563 as u64), v170, v564, v199, splat(if false { u32::MAX } else { 0 }), orr_r(v566, add_r(v195, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v572 = orr_r(v442, v473);
										v523 = v572;
										break 'b54;
									} else {
										v523 = v442;
										break 'b54;
									}
								}
								v524 = bic_r(v443, v523);
								v525 = any(&v524);
								if v525 {
									v574 = add_r(splat(5u32 as u32), v170);
									v578 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v574.0[r], v524.0[r])));
									v579 = i26aa269383ae28bc(cx, fp.wrapping_add(33280), v524, v78, v578);
									(v582, v583) = (v524, 0u32);
									'l69: loop {
										'b80: {
											v584 = any(&v582);
											if v584 {
												v591 = clt_r(splat(v583 as u32), v199);
												v592 = and_r(v582, v591);
												v593 = any(&v592);
												if v593 {
													v596 = i357a1d577a365933(cx, fp.wrapping_add(33280), v592, v78, v132, v135, v138, v141, v200, v144, v118, v194, v583);
													i85863e8d580394d4(cx, fp.wrapping_add(33280), v592, v579, v195, splat(v583 as u32), v596);
													v598 = bic_r(v592, v523);
													v599 = any(&v598);
													if v599 {
														v602 = v583.wrapping_add(1u32);
														(v582, v583) = (v598, v602);
														continue 'l69;
													} else {
														break 'b80;
													}
												} else {
													break 'b80;
												}
											} else {
												break 'b80;
											}
										}
										'b85: {
											v586 = v227;
											v587 = and_r(v524, v586);
											v588 = any(&v587);
											if v588 {
												v608 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v458), splat(2u32 as u32))));
												v611 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v587, v608), 1);
												i85863e8d580394d4(cx, fp.wrapping_add(33280), v587, v579, v195, v199, cat_w(sub_r(splat(4294967295u32 as u32), v611), R([vdupq_n_u32(0); 1])));
												break 'b85;
											} else {
												break 'b85;
											}
										}
										'b88: {
											v617 = v470;
											v619 = lda_u64_o(add64(v579, splat64(600u64 as u64)), v524);
											v624 = add64(v579, add64(v619, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 1]))));
											v625 = v617;
											sta_u32_o(v624, v524, v625);
											i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(34816), v524, v579, v195, v625);
											v628 = and_r(v524, v461);
											v629 = any(&v628);
											if v629 {
												v631 = (((v204 as u64)) as *const u32).read_unaligned();
												v632 = i3da52405010071fc(cx, fp.wrapping_add(33280), v628, v78, v631);
												v633 = fla((fp as u64).wrapping_add(28160), 128);
												v634 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v78 as u64) as *const u8, (v634 as u64) as *mut u8, 176);
												v639 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(2u32 as u32))));
												v642 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v628, v639), 1);
												v643 = ia1bd71e57531c966(cx, fp.wrapping_add(40960), v628, v634, v147, v458, v199, v642);
												v644 = cne_r(v643, splat(4294967295u32 as u32));
												v645 = R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i58f580ba8846a5ba(cx, fp.wrapping_add(33280), v628, splat64(v78 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v632 as u64), v170, v633, v199, v644, orr_r(v645, add_r(v195, splat(1u32 as u32))));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										v653 = and_r(v460, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v470.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v654 = and_r(v524, v653);
										v655 = any(&v654);
										if v655 {
											v657 = (((v204 as u64)) as *const u32).read_unaligned();
											v658 = i3da52405010071fc(cx, fp.wrapping_add(33280), v654, v78, v657);
											v659 = (((v201 as u64)) as *const u32).read_unaligned();
											v660 = i3da52405010071fc(cx, fp.wrapping_add(33280), v654, v78, v659);
											v662 = (((v660.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i4227ef1a68b7d81c(cx, fp.wrapping_add(33280), v654, splat64(v658 as u64), splat(v662 as u32), v170, v579, v195);
											return ;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0786f67a863a73fe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla((fp as u64).wrapping_add(2816), 4);
		zrow((fp as u64).wrapping_add(2816), &v1, 8);
		{ let v = splat(v15 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v27 = fla((fp as u64).wrapping_add(2944), 4);
		{ let v = splat(v17 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = i848f86f4a92885af(cx, fp.wrapping_add(4096), v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(8 * r))));
						{ let v = v43; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v40, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v45 = fla((fp as u64).wrapping_add(3584), 4);
						cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = i4779da3d6f952a06(cx, fp.wrapping_add(5632), v50, v23, 0u32, v37, 4u32, 0u64);
					{ let v = add_r(splat(v15 as u32), (lo::<1, 2>(v53))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v50, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v58 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(8 * r))));
					v59 = i4779da3d6f952a06(cx, fp.wrapping_add(5632), v50, v23, 0u32, v37, 2u32, 0u64);
					{ let v = add_r(v58, (lo::<1, 2>(v59))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v50, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v64 = fla((fp as u64).wrapping_add(3584), 4);
					cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla((fp as u64).wrapping_add(3584), 4);
	cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i078b69a15b9cde15(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v117: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(30208), v5);
	v53 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v53 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i1589d6829c219f01(cx, fp.wrapping_add(30208), v5, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i31c96e1c255d59d3(cx, fp.wrapping_add(30208), v5, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(24576), 144);
				if9ca19688572816d(cx, fp.wrapping_add(30208), v99, v50, v64, v67);
				v104 = fla((fp as u64).wrapping_add(44544), 144);
				cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(44544), &v99, 144);
				v107 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
				v109 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v111 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v112 = i3da52405010071fc(cx, fp.wrapping_add(30208), v99, v50, v111);
				v113 = v112.wrapping_add(352u64);
				(((v113 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v109, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v99)] as u64));
				v117 = (((fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v99) as u64 * 144)) as *const u32).read_unaligned();
				i9034cff5125b3161(cx, fp.wrapping_add(30208), v99, v112, v117);
				return ;
			} else {
				return ;
			}
		}
	}
}


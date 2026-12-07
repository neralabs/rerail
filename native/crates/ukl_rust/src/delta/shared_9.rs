//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_word`, called.
pub(super) unsafe extern "C" fn i16b0bc4d76a833d2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v7: R<2>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v111: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v198: bool;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v138: R<4>;
	let mut v143: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v200: R<4>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v244: R<4>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v158: R<2>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v223: R<4>;
	let mut v258: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v261: R<2>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v225: R<4>;
	let mut v228: R<4>;
	let mut v230: R<4>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v270: bool;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: bool;
	let mut v234: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v591: R<4>;
	let mut v593: R<2>;
	let mut v595: R<4>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v601: R<4>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v608: R<2>;
	let mut v609: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v272: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v438: R<2>;
	let mut v439: R<4>;
	let mut v441: R<4>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<4>;
	let mut v450: R<4>;
	let mut v614: R<4>;
	let mut v615: R<4>;
	let mut v617: R<2>;
	let mut v618: R<4>;
	let mut v620: R<4>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v626: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<4>;
	let mut v629: R<2>;
	let mut v630: R<4>;
	let mut v631: R<4>;
	let mut v610: R<2>;
	let mut v611: R<4>;
	let mut v306: bool;
	let mut v472: bool;
	let mut v451: R<4>;
	let mut v457: R<4>;
	let mut v459: R<4>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v638: bool;
	let mut v632: R<2>;
	let mut v633: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v308: R<4>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v640: R<4>;
	let mut v671: R<4>;
	let mut v672: R<4>;
	let mut v674: R<2>;
	let mut v675: R<4>;
	let mut v677: R<4>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v683: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<4>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v327: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v309: R<4>;
	let mut v310: R<2>;
	let mut v481: R<4>;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v494: R<4>;
	let mut v496: R<4>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v511: R<4>;
	let mut v512: R<4>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v652: R<4>;
	let mut v656: R<4>;
	let mut v657: R<4>;
	let mut v660: R<4>;
	let mut v662: R<4>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v641: R<2>;
	let mut v642: R<4>;
	let mut v643: R<2>;
	let mut v689: bool;
	let mut v340: R<4>;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v366: R<4>;
	let mut v501: R<2>;
	let mut v518: R<2>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<4>;
	let mut v667: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v691: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v533: bool;
	let mut v701: R<4>;
	let mut v702: R<4>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v692: R<4>;
	let mut v693: R<2>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v425: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v535: R<4>;
	let mut v708: bool;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<4>;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v554: R<4>;
	let mut v555: R<4>;
	let mut v558: R<4>;
	let mut v560: R<4>;
	let mut v561: R<4>;
	let mut v563: R<2>;
	let mut v567: R<4>;
	let mut v568: R<4>;
	let mut v570: R<4>;
	let mut v574: R<4>;
	let mut v576: R<4>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v536: R<4>;
	let mut v537: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: bool;
	let mut v400: bool;
	let mut v581: R<2>;
	let mut v726: R<2>;
	let mut v730: R<4>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v710: R<2>;
	let mut v712: R<4>;
	let mut v714: R<4>;
	let mut v716: R<4>;
	let mut v717: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v742: R<2>;
	let mut v409: R<4>;
	let mut v411: R<4>;
	let mut v415: R<4>;
	let mut v417: R<4>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v422: R<2>;
	'b5: {
		v7 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v45 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v49 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v53 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v57 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v61 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v65 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v69 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 2]));
				v94 = lo::<2, 4>(({ let w0 = l64(v91); let w1 = l64(v92); let mut _o = [0u64; 8]; let mut _m = bits(&v80); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(({ let w0 = l64(v95); let w1 = l64(v92); let mut _o = [0u64; 8]; let mut _m = bits(&v80); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 2])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<2, 4>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = i9aa4254c60060aff(cx, fp.wrapping_add(20480), v117[0], v117[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], a3[2], a3[3], v107[0], v107[1]);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v133 = mul64(v130, cat_w((lo::<2, 4>(v65)), R([vdupq_n_u32(0); 2])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v138 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v143 = sub64(v124, add64(v138, shr64(v133, (16u64 as u32) % 64)));
										v146 = bsl_w(v126, sub64(v143, v69), v124);
										v149 = v146;
										break 'b25;
									} else {
										v149 = v124;
										break 'b25;
									}
								}
								v152 = { let c0: R<4> = mul64(cat_w(v107, R([vdupq_n_u32(0); 2])), v92); ie96af418edae099d(cx, fp.wrapping_add(20480), v117[0], v117[1], c0[0], c0[1], c0[2], c0[3], v45[0], v45[1], v149[0], v149[1], v149[2], v149[3], a6[0], a6[1]) };
								v154 = bsl_w(v117, orr_r(v108, v152), v108);
								v155 = bic_r(v117, v79);
								v156 = any(&v155);
								if v156 {
									v158 = add_r(v107, splat(1u32 as u32));
									(v106, v107, v108) = (v155, v158, v154);
									continue 'l6;
								} else {
									v111 = v154;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v162 = ceq_r(v41, splat(2u32 as u32));
				v163 = and_r(v87, v162);
				v164 = any(&v163);
				if v164 {
					v170 = ceq_r(a4, splat(0u32 as u32));
					v171 = bic_r(v163, v170);
					v172 = bsl_r(v171, v53, v45);
					v174 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v175 = cat_w(v172, R([vdupq_n_u32(0); 2]));
					v177 = lo::<2, 4>(({ let w0 = l64(v174); let w1 = l64(v175); let mut _o = [0u64; 8]; let mut _m = bits(&v163); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
					v178 = add64(v174, splat64(63u64 as u64));
					v180 = add64(({ let w0 = l64(v178); let w1 = l64(v175); let mut _o = [0u64; 8]; let mut _m = bits(&v163); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
					v183 = lt64(v180, cat_w(v57, R([vdupq_n_u32(0); 2])));
					v184 = bic_r(v163, v183);
					v186 = bsl_r(v184, v57, (lo::<2, 4>(v180)));
					(v195, v196, v197) = (v163, v177, v85);
					'l17: loop {
						'b28: {
							v198 = any(&v195);
							if v198 {
								v206 = clt_r(v196, v186);
								v207 = and_r(v195, v206);
								v208 = any(&v207);
								if v208 {
									'b38: {
										v211 = ibdba4f1a3d0b5d88(cx, fp.wrapping_add(20480), v207[0], v207[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], a3[2], a3[3], v196[0], v196[1]);
										v212 = and_r(v207, v170);
										v213 = bic_r(v207, v170);
										v214 = any(&v212);
										if v214 {
											v217 = i9aa4254c60060aff(cx, fp.wrapping_add(20480), v212[0], v212[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], a3[2], a3[3], v211[0], v211[1]);
											v218 = v217;
											v220 = sub64(v218, v61);
											v223 = v220;
											break 'b38;
										} else {
											v223 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v225 = bsl_w(v213, cat_w(v211, R([vdupq_n_u32(0); 2])), v223);
									v228 = { let c0: R<4> = mul64(cat_w(v196, R([vdupq_n_u32(0); 2])), v175); ie96af418edae099d(cx, fp.wrapping_add(20480), v207[0], v207[1], c0[0], c0[1], c0[2], c0[3], v172[0], v172[1], v225[0], v225[1], v225[2], v225[3], a6[0], a6[1]) };
									v230 = bsl_w(v207, orr_r(v197, v228), v197);
									v231 = bic_r(v207, v84);
									v232 = any(&v231);
									if v232 {
										v234 = add_r(v196, splat(1u32 as u32));
										(v195, v196, v197) = (v231, v234, v230);
										continue 'l17;
									} else {
										v200 = v230;
										break 'b28;
									}
								} else {
									v200 = v197;
									break 'b28;
								}
							} else {
								v200 = v197;
								break 'b28;
							}
						}
						v201 = bic_r(v163, v84);
						v202 = bsl_w(v201, v200, v86);
						v203 = orr_r(v84, v201);
						(v189, v190, v191) = (v203, v200, v202);
						break 'b18;
					}
				} else {
					(v189, v190, v191) = (v84, v85, v86);
					break 'b18;
				}
			}
			v192 = bic_r(v87, v189);
			v193 = any(&v192);
			if v193 {
				'b37: {
					v238 = ceq_r(v41, splat(4u32 as u32));
					v239 = and_r(v192, v238);
					v240 = any(&v239);
					if v240 {
						'b40: {
							v244 = lda_u64(add64(a0, splat64(248u64 as u64)), v239);
							v246 = ceq_r(a4, splat(0u32 as u32));
							v247 = and_r(v239, v246);
							v248 = any(&v247);
							if v248 {
								v258 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								(v267, v268, v269) = (v247, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v270 = any(&v267);
										if v270 {
											v276 = cgt_r(sub_r(v268, v269), splat(1u32 as u32));
											v277 = and_r(v267, v276);
											v278 = any(&v277);
											if v278 {
												v282 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v269, v268).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
												v284 = lda_u32(add64(a3, splat64(24u64 as u64)), v277);
												v286 = lda_u32(add64(a3, splat64(28u64 as u64)), v277);
												v292 = lda_u64(add64(v244, cat_w(add_r(add_r(v284, mul_r(v282, v286)), splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v277);
												v294 = ge64(v258, v292);
												v295 = and_r(v277, v294);
												v296 = bic_r(v277, v294);
												v297 = bsl_r(v295, v282, v269);
												v298 = bsl_r(v296, v282, v268);
												v299 = bic_r(v277, v189);
												(v267, v268, v269) = (v299, v298, v297);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v272 = bic_r(v247, v189);
									(v302, v303, v304, v305) = (v272, v269, v24, v190);
									'l59: loop {
										'b76: {
											v306 = any(&v302);
											if v306 {
												v313 = clt_r(v303, v57);
												v314 = and_r(v302, v313);
												v315 = any(&v314);
												if v315 {
													'b96: {
														v319 = lda_u32(add64(a3, splat64(24u64 as u64)), v314);
														v321 = lda_u32(add64(a3, splat64(28u64 as u64)), v314);
														v323 = add_r(v319, mul_r(v303, v321));
														v327 = lda_u64(add64(v244, cat_w(add_r(v323, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v314);
														v330 = ge64(v327, add64(v258, splat64(64u64 as u64)));
														v331 = and_r(v314, v330);
														v332 = orr_r(v304, v331);
														v333 = bic_r(v314, v332);
														v334 = bic_r(v333, v189);
														v335 = any(&v334);
														if v335 {
															v340 = lda_u64(add64(v244, cat_w(v323, R([vdupq_n_u32(0); 2]))), v334);
															v344 = lda_u64(add64(v244, cat_w(add_r(v323, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v334);
															v345 = v344;
															v346 = v340;
															v347 = sub64(v345, v346);
															v348 = { let w0 = l64(v347); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
															v350 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v348)));
															v351 = mul_r(v303, splat(128u32 as u32));
															v352 = sub_r(v49, v351);
															v354 = clt_r(splat(128u32 as u32), v352);
															v355 = bic_r(v334, v354);
															v356 = bsl_r(v355, v352, splat(128u32 as u32));
															v358 = ceq_r(v350, splat(0u32 as u32));
															v359 = and_r(v334, v358);
															v360 = bic_r(v334, v332);
															v361 = bic_r(v360, v359);
															v362 = bic_r(v361, v189);
															v363 = any(&v362);
															if v363 {
																'b108: {
																	v369 = ge64(v327, v258);
																	v370 = bic_r(v362, v369);
																	v371 = any(&v370);
																	if v371 {
																		v374 = sub64(v258, v327);
																		v375 = cat_w(v350, R([vdupq_n_u32(0); 2]));
																		v378 = bsl_r(v370, (lo::<2, 4>(({ let w0 = l64(v374); let w1 = l64(v375); let mut _o = [0u64; 8]; let mut _m = bits(&v370); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(0u32 as u32));
																		v381 = v378;
																		break 'b108;
																	} else {
																		v381 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v382 = add64(v258, splat64(63u64 as u64));
																v383 = sub64(v382, v327);
																v384 = cat_w(v350, R([vdupq_n_u32(0); 2]));
																v387 = add_r((lo::<2, 4>(({ let w0 = l64(v383); let w1 = l64(v384); let mut _o = [0u64; 8]; let mut _m = bits(&v362); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(1u32 as u32));
																v389 = clt_r(v356, v387);
																v390 = bic_r(v362, v389);
																v391 = bsl_r(v390, v387, v356);
																v393 = lt64(v382, v327);
																v394 = and_r(v362, v393);
																v395 = bsl_r(v394, splat(0u32 as u32), v391);
																(v397, v398, v399) = (v362, v381, v305);
																'l114: loop {
																	v400 = any(&v397);
																	if v400 {
																		v403 = clt_r(v398, v395);
																		v404 = and_r(v397, v403);
																		v405 = any(&v404);
																		if v405 {
																			v409 = { let c0: R<2> = add_r(v351, v398); i9aa4254c60060aff(cx, fp.wrapping_add(20480), v404[0], v404[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], a3[2], a3[3], c0[0], c0[1]) };
																			v411 = sub64(v409, v346);
																			v415 = { let c0: R<4> = add64(v327, mul64(cat_w(v398, R([vdupq_n_u32(0); 2])), v384)); ie96af418edae099d(cx, fp.wrapping_add(20480), v404[0], v404[1], c0[0], c0[1], c0[2], c0[3], v350[0], v350[1], v411[0], v411[1], v411[2], v411[3], a6[0], a6[1]) };
																			v417 = bsl_w(v404, orr_r(v399, v415), v399);
																			v418 = bic_r(v404, v189);
																			v419 = any(&v418);
																			if v419 {
																				v422 = add_r(v398, splat(1u32 as u32));
																				(v397, v398, v399) = (v418, v422, v417);
																				continue 'l114;
																			} else {
																				v366 = v417;
																				break 'b96;
																			}
																		} else {
																			v366 = v399;
																			break 'b96;
																		}
																	} else {
																		v366 = v399;
																		break 'b96;
																	}
																}
															} else {
																v366 = v305;
																break 'b96;
															}
														} else {
															v366 = v305;
															break 'b96;
														}
													}
													if v335 {
														v425 = add_r(v303, splat(1u32 as u32));
														(v302, v303, v304, v305) = (v334, v425, v332, v366);
														continue 'l59;
													} else {
														v308 = v366;
														break 'b76;
													}
												} else {
													v308 = v305;
													break 'b76;
												}
											} else {
												v308 = v305;
												break 'b76;
											}
										}
										v309 = bsl_w(v272, v308, v191);
										v310 = orr_r(v189, v272);
										(v261, v262, v263) = (v310, v308, v309);
										break 'b40;
									}
								}
							} else {
								(v261, v262, v263) = (v189, v190, v191);
								break 'b40;
							}
						}
						v264 = bic_r(v239, v261);
						v265 = any(&v264);
						if v265 {
							'b61: {
								v429 = cgt_r(v45, splat(0u32 as u32));
								v430 = and_r(v264, v429);
								v431 = any(&v430);
								if v431 {
									v435 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v436 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v438 = lo::<2, 4>(({ let w0 = l64(v435); let w1 = l64(v436); let mut _o = [0u64; 8]; let mut _m = bits(&v430); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
									v439 = add64(v435, splat64(63u64 as u64));
									v441 = add64(({ let w0 = l64(v439); let w1 = l64(v436); let mut _o = [0u64; 8]; let mut _m = bits(&v430); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
									v444 = lt64(v441, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v445 = bic_r(v430, v444);
									v447 = bsl_r(v445, v57, (lo::<2, 4>(v441)));
									(v469, v470, v471) = (v430, v438, v262);
									'l60: loop {
										v472 = any(&v469);
										if v472 {
											v475 = clt_r(v470, v447);
											v476 = and_r(v469, v475);
											v477 = any(&v476);
											if v477 {
												v481 = mul64(cat_w(v470, R([vdupq_n_u32(0); 2])), v436);
												v483 = lda_u32(add64(a3, splat64(24u64 as u64)), v476);
												v485 = lda_u32(add64(a3, splat64(28u64 as u64)), v476);
												v490 = lda_u64(add64(v244, cat_w(add_r(v483, mul_r(v470, v485)), R([vdupq_n_u32(0); 2]))), v476);
												v491 = v490;
												v494 = { let c0: R<4> = sub64(v491, v61); ie96af418edae099d(cx, fp.wrapping_add(20480), v476[0], v476[1], v481[0], v481[1], v481[2], v481[3], v45[0], v45[1], c0[0], c0[1], c0[2], c0[3], a6[0], a6[1]) };
												v496 = bsl_w(v476, orr_r(v471, v494), v471);
												v497 = bic_r(v476, v261);
												v498 = any(&v497);
												if v498 {
													v501 = add_r(v470, splat(1u32 as u32));
													(v469, v470, v471) = (v497, v501, v496);
													continue 'l60;
												} else {
													v450 = v496;
													break 'b61;
												}
											} else {
												v450 = v471;
												break 'b61;
											}
										} else {
											v450 = v471;
											break 'b61;
										}
									}
								} else {
									v450 = v262;
									break 'b61;
								}
							}
							v451 = cat_w(v57, R([vdupq_n_u32(0); 2]));
							v457 = mul64(add64(shr64(add64(mul64(v451, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v459 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
							v462 = ge64(v457, add64(v459, splat64(64u64 as u64)));
							v463 = and_r(v264, v462);
							v464 = bsl_w(v463, v450, v263);
							v465 = orr_r(v261, v463);
							v466 = bic_r(v264, v465);
							v467 = any(&v466);
							if v467 {
								'b89: {
									v505 = lt64(v457, v459);
									v506 = and_r(v466, v505);
									v507 = bic_r(v466, v505);
									v508 = any(&v506);
									if v508 {
										v511 = sub64(v459, v457);
										v512 = cat_w(v53, R([vdupq_n_u32(0); 2]));
										v514 = lo::<2, 4>(({ let w0 = l64(v511); let w1 = l64(v512); let mut _o = [0u64; 8]; let mut _m = bits(&v506); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
										v517 = v514;
										break 'b89;
									} else {
										v517 = splat(v28 as u32);
										break 'b89;
									}
								}
								v518 = bsl_r(v507, splat(0u32 as u32), v517);
								v520 = sub64(add64(v459, splat64(63u64 as u64)), v457);
								v521 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v524 = add_r((lo::<2, 4>(({ let w0 = l64(v520); let w1 = l64(v521); let mut _o = [0u64; 8]; let mut _m = bits(&v466); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(1u32 as u32));
								v526 = clt_r(v57, v524);
								v527 = bic_r(v466, v526);
								v528 = bsl_r(v527, v524, v57);
								(v530, v531, v532) = (v466, v518, v450);
								'l97: loop {
									'b111: {
										v533 = any(&v530);
										if v533 {
											v540 = clt_r(v531, v528);
											v541 = and_r(v530, v540);
											v542 = any(&v541);
											if v542 {
												v546 = lda_u32(add64(a3, splat64(24u64 as u64)), v541);
												v548 = lda_u32(add64(a3, splat64(28u64 as u64)), v541);
												v550 = add_r(v546, mul_r(v531, v548));
												v554 = lda_u64(add64(v244, cat_w(add_r(v550, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v541);
												v555 = v554;
												v558 = lda_u64(add64(v244, cat_w(v550, R([vdupq_n_u32(0); 2]))), v541);
												v560 = sub64(v555, v558);
												v561 = { let w0 = l64(v560); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
												v563 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v561)));
												v567 = lda_u64(add64(v244, cat_w(add_r(v550, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v541);
												v568 = shl64(v567, (7u64 as u32) % 64);
												v570 = orr_r(v568, cat_w(v563, R([vdupq_n_u32(0); 2])));
												v574 = { let c0: R<4> = add64(v457, mul64(cat_w(v531, R([vdupq_n_u32(0); 2])), v521)); ie96af418edae099d(cx, fp.wrapping_add(20480), v541[0], v541[1], c0[0], c0[1], c0[2], c0[3], v53[0], v53[1], v570[0], v570[1], v570[2], v570[3], a6[0], a6[1]) };
												v576 = bsl_w(v541, orr_r(v532, v574), v532);
												v577 = bic_r(v541, v465);
												v578 = any(&v577);
												if v578 {
													v581 = add_r(v531, splat(1u32 as u32));
													(v530, v531, v532) = (v577, v581, v576);
													continue 'l97;
												} else {
													v535 = v576;
													break 'b111;
												}
											} else {
												v535 = v532;
												break 'b111;
											}
										} else {
											v535 = v532;
											break 'b111;
										}
									}
									v536 = bsl_w(v466, v535, v464);
									v537 = orr_r(v465, v466);
									(v251, v252, v253) = (v537, v535, v536);
									break 'b37;
								}
							} else {
								(v251, v252, v253) = (v465, v450, v464);
								break 'b37;
							}
						} else {
							(v251, v252, v253) = (v261, v262, v263);
							break 'b37;
						}
					} else {
						(v251, v252, v253) = (v189, v190, v191);
						break 'b37;
					}
				}
				v254 = bic_r(v192, v251);
				v255 = any(&v254);
				if v255 {
					'b58: {
						v585 = ceq_r(v41, splat(5u32 as u32));
						v586 = and_r(v254, v585);
						v587 = any(&v586);
						if v587 {
							'b63: {
								v591 = lda_u64(add64(a0, splat64(248u64 as u64)), v586);
								v593 = lda_u32(add64(a0, splat64(304u64 as u64)), v586);
								v595 = add64(v591, cat_w(v593, R([vdupq_n_u32(0); 2])));
								v596 = mul_r(splat(8u32 as u32), a5);
								v598 = lda_u32(add64(a0, splat64(312u64 as u64)), v586);
								v601 = add64(v595, cat_w(mul_r(v596, v598), R([vdupq_n_u32(0); 2])));
								v603 = ceq_r(a4, splat(1u32 as u32));
								v604 = and_r(v586, v603);
								v605 = any(&v604);
								if v605 {
									v614 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v615 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v617 = lo::<2, 4>(({ let w0 = l64(v614); let w1 = l64(v615); let mut _o = [0u64; 8]; let mut _m = bits(&v604); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
									v618 = add64(v614, splat64(63u64 as u64));
									v620 = add64(({ let w0 = l64(v618); let w1 = l64(v615); let mut _o = [0u64; 8]; let mut _m = bits(&v604); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
									v623 = lt64(v620, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v624 = bic_r(v604, v623);
									v626 = bsl_r(v624, v57, (lo::<2, 4>(v620)));
									(v635, v636, v637) = (v604, v617, v252);
									'l62: loop {
										'b83: {
											v638 = any(&v635);
											if v638 {
												v646 = clt_r(v636, v626);
												v647 = and_r(v635, v646);
												v648 = any(&v647);
												if v648 {
													v652 = mul64(cat_w(v636, R([vdupq_n_u32(0); 2])), v615);
													v656 = lda_u64(add64(v601, cat_w(mul_r(splat(8u32 as u32), v636), R([vdupq_n_u32(0); 2]))), v647);
													v657 = v656;
													v660 = { let c0: R<4> = sub64(v657, v61); ie96af418edae099d(cx, fp.wrapping_add(20480), v647[0], v647[1], v652[0], v652[1], v652[2], v652[3], v45[0], v45[1], c0[0], c0[1], c0[2], c0[3], a6[0], a6[1]) };
													v662 = bsl_w(v647, orr_r(v637, v660), v637);
													v663 = bic_r(v647, v251);
													v664 = any(&v663);
													if v664 {
														v667 = add_r(v636, splat(1u32 as u32));
														(v635, v636, v637) = (v663, v667, v662);
														continue 'l62;
													} else {
														v640 = v662;
														break 'b83;
													}
												} else {
													v640 = v637;
													break 'b83;
												}
											} else {
												v640 = v637;
												break 'b83;
											}
										}
										v641 = bic_r(v604, v251);
										v642 = bsl_w(v641, v640, v253);
										v643 = orr_r(v251, v641);
										(v629, v630, v631) = (v643, v640, v642);
										break 'b63;
									}
								} else {
									(v629, v630, v631) = (v251, v252, v253);
									break 'b63;
								}
							}
							v632 = bic_r(v586, v629);
							v633 = any(&v632);
							if v633 {
								v671 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v672 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v674 = lo::<2, 4>(({ let w0 = l64(v671); let w1 = l64(v672); let mut _o = [0u64; 8]; let mut _m = bits(&v632); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
								v675 = add64(v671, splat64(63u64 as u64));
								v677 = add64(({ let w0 = l64(v675); let w1 = l64(v672); let mut _o = [0u64; 8]; let mut _m = bits(&v632); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
								v680 = lt64(v677, cat_w(v49, R([vdupq_n_u32(0); 2])));
								v681 = bic_r(v632, v680);
								v683 = bsl_r(v681, v49, (lo::<2, 4>(v677)));
								(v686, v687, v688) = (v632, v674, v630);
								'l84: loop {
									'b100: {
										v689 = any(&v686);
										if v689 {
											v696 = clt_r(v687, v683);
											v697 = and_r(v686, v696);
											v698 = any(&v697);
											if v698 {
												v701 = i9aa4254c60060aff(cx, fp.wrapping_add(20480), v697[0], v697[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], a3[2], a3[3], v687[0], v687[1]);
												v702 = v701;
												(v705, v706, v707) = (v697, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v708 = any(&v705);
														if v708 {
															v720 = clt_r(v706, v707);
															v721 = and_r(v705, v720);
															v722 = any(&v721);
															if v722 {
																v726 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v706, v707).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																v730 = lda_u64(add64(v601, cat_w(mul_r(splat(8u32 as u32), v726), R([vdupq_n_u32(0); 2]))), v721);
																v733 = lt64s(v730, v702);
																v734 = and_r(v721, v733);
																v735 = bic_r(v721, v733);
																v737 = bsl_r(v734, add_r(v726, splat(1u32 as u32)), v706);
																v738 = bsl_r(v735, v726, v707);
																v739 = bic_r(v721, v629);
																(v705, v706, v707) = (v739, v737, v738);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v710 = bic_r(v697, v629);
													v712 = mul64(cat_w(v687, R([vdupq_n_u32(0); 2])), v672);
													v714 = { let c0: R<4> = cat_w(v706, R([vdupq_n_u32(0); 2])); ie96af418edae099d(cx, fp.wrapping_add(20480), v710[0], v710[1], v712[0], v712[1], v712[2], v712[3], v53[0], v53[1], c0[0], c0[1], c0[2], c0[3], a6[0], a6[1]) };
													v716 = bsl_w(v710, orr_r(v688, v714), v688);
													v717 = any(&v710);
													if v717 {
														v742 = add_r(v687, splat(1u32 as u32));
														(v686, v687, v688) = (v710, v742, v716);
														continue 'l84;
													} else {
														v691 = v716;
														break 'b100;
													}
												}
											} else {
												v691 = v688;
												break 'b100;
											}
										} else {
											v691 = v688;
											break 'b100;
										}
									}
									v692 = bsl_w(v632, v691, v631);
									v693 = orr_r(v629, v632);
									(v608, v609) = (v693, v692);
									break 'b58;
								}
							} else {
								(v608, v609) = (v629, v631);
								break 'b58;
							}
						} else {
							(v608, v609) = (v251, v253);
							break 'b58;
						}
					}
					v610 = bic_r(v254, v608);
					v611 = bsl_w(v610, splat64(0u64 as u64), v609);
					v167 = v611;
					break 'b13;
				} else {
					v167 = v253;
					break 'b13;
				}
			} else {
				v167 = v191;
				break 'b13;
			}
		} else {
			v167 = v86;
			break 'b13;
		}
	}
	return v167;
}

/// `replace_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i17204b45dfcf3e39(cx: Cx) {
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
	ib1e1e4b4ee510ddc(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wave_semi_write_inner`, called.
pub(super) unsafe extern "C" fn i17618b3a33a6d31b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v11: R<2>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v101: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v110: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v123: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: bool;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: R<2>;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<2>;
	v11 = k;
	v53 = 0u32;
	v55 = 0u64;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(44032);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(27136), v11[0], v11[1], v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(7936), 176);
	v67 = (l64(v66)[first(&v11) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = i21caf6f2fed31640(cx, fp.wrapping_add(27136), v11[0], v11[1], a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27136), v11[0], v11[1], v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v60) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v101 = v77.wrapping_add(24u64);
			v102 = (((v101 as u64)) as *const u32).read_unaligned();
			v103 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v11[0], v11[1], v62, v102);
			v105 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v106 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v11[0], v11[1], v62, v105);
			v108 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v110 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v112 = (((v77.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v113 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v11[0], v11[1], v62, v112);
			v114 = (fp as u64).wrapping_add(19712);
			v115 = (fp as u64).wrapping_add(30720);
			i03e130c56ffe4eeb(cx, fp.wrapping_add(27136), v11[0], v11[1], v77, v103, v106, 8u32, v108, v110, v113, v114.wrapping_sub(v115));
			v118 = fla((fp as u64).wrapping_add(19712), 56);
			v119 = (l64(v118)[first(&v11) & 7] as u64);
			core::ptr::copy((v119 as u64) as *const u8, (v114 as u64) as *mut u8, 56);
			v123 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v128 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v123, splat(v128 as u32));
			v131 = and_r(v11, v130);
			v132 = bic_r(v11, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v132[0], v132[1], v62, v136);
				v139 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v132[0], v132[1], v62, v139);
				v142 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v146 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v142 as u32), v123), splat(3u32 as u32))));
				v149 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v132, v146), 1);
				v150 = (((v80 as u64)) as *const u32).read_unaligned();
				v153 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v149.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v154 = and_r(v132, v153);
				v155 = orr_r(v131, v154);
				v156 = bic_r(v132, v155);
				v157 = any(&v156);
				if v157 {
					v160 = v77.wrapping_add(20u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					v162 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v156[0], v156[1], v62, v161);
					v163 = { let c0: R<4> = splat64(v137 as u64); i5361d1fdcd9d73cf(cx, fp.wrapping_add(27136), v156[0], v156[1], c0[0], c0[1], c0[2], c0[3], v162, v140, v123[0], v123[1], v150, 3u32) };
					v165 = ceq_r(v163, splat(4294967295u32 as u32));
					v166 = and_r(v156, v165);
					v167 = orr_r(v155, v166);
					v168 = bic_r(v156, v167);
					v169 = any(&v168);
					if v169 {
						'b16: {
							v172 = { let c0: R<4> = splat64(v137 as u64); i854c4450b3257660(cx, fp.wrapping_add(27136), v168[0], v168[1], c0[0], c0[1], c0[2], c0[3], v140, v123[0], v123[1], v150) };
							v173 = v172;
							v174 = and_r(v168, v173);
							v175 = bic_r(v168, v173);
							v176 = any(&v174);
							if v176 {
								v180 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v181 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v62, v180);
								v184 = v181;
								break 'b16;
							} else {
								v184 = v55;
								break 'b16;
							}
						}
						'b19: {
							v185 = any(&v175);
							if v185 {
								v188 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v189 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v62, v188);
								v190 = bsl_w(v175, splat64(v189 as u64), splat64(v184 as u64));
								v193 = v190;
								break 'b19;
							} else {
								v193 = splat64(v184 as u64);
								break 'b19;
							}
						}
						'b22: {
							v194 = and_r(v149, splat(268435455u32 as u32));
							v195 = v77.wrapping_add(8u64);
							v196 = (((v195 as u64)) as *const u32).read_unaligned();
							v197 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v62, v196);
							v198 = v77.wrapping_add(12u64);
							v199 = (((v198 as u64)) as *const u32).read_unaligned();
							v200 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v62, v199);
							v201 = (((v160 as u64)) as *const u32).read_unaligned();
							v202 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v62, v201);
							v203 = (((v101 as u64)) as *const u32).read_unaligned();
							v204 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v62, v203);
							v205 = { let c0: R<4> = splat64(v62 as u64); let c1: R<4> = splat64(v197 as u64); i5e8ae9c2e01b6130(cx, fp.wrapping_add(27136), v168[0], v168[1], c0[0], c0[1], c0[2], c0[3], v137, c1[0], c1[1], c1[2], c1[3], v200, v202, v204, v114, v140, v123[0], v123[1], v163[0], v163[1], 3u32) };
							if v176 {
								v207 = (((v195 as u64)) as *const u32).read_unaligned();
								v208 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v62, v207);
								v209 = (((v198 as u64)) as *const u32).read_unaligned();
								v210 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v62, v209);
								v211 = (((v160 as u64)) as *const u32).read_unaligned();
								v212 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v62, v211);
								v213 = (((v101 as u64)) as *const u32).read_unaligned();
								v214 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v62, v213);
								v216 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v217 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v62, v216);
								v218 = { let c0: R<4> = splat64(v62 as u64); let c1: R<4> = splat64(v208 as u64); ied9f51426e87a97a(cx, fp.wrapping_add(27136), v174[0], v174[1], c0[0], c0[1], c0[2], c0[3], v137, c1[0], c1[1], c1[2], c1[3], v210, v212, v214, v114, v140, v123[0], v123[1], v163[0], v163[1], 3u32, v217, v194[0], v194[1]) };
								v221 = v218;
								break 'b22;
							} else {
								v221 = splat(v53 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v185 {
								v223 = (((v195 as u64)) as *const u32).read_unaligned();
								v224 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v62, v223);
								v225 = (((v198 as u64)) as *const u32).read_unaligned();
								v226 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v62, v225);
								v227 = (((v160 as u64)) as *const u32).read_unaligned();
								v228 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v62, v227);
								v229 = (((v101 as u64)) as *const u32).read_unaligned();
								v230 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v62, v229);
								v232 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v233 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v62, v232);
								v234 = { let c0: R<4> = splat64(v62 as u64); let c1: R<4> = splat64(v224 as u64); ied9f51426e87a97a(cx, fp.wrapping_add(27136), v175[0], v175[1], c0[0], c0[1], c0[2], c0[3], v137, c1[0], c1[1], c1[2], c1[3], v226, v228, v230, v114, v140, v123[0], v123[1], v163[0], v163[1], 3u32, v233, v194[0], v194[1]) };
								v235 = bsl_r(v175, v234, v221);
								v238 = v235;
								break 'b25;
							} else {
								v238 = v221;
								break 'b25;
							}
						}
						v239 = add_r(v194, v238);
						(v241, v242) = (v168, v239);
						'l26: loop {
							v243 = any(&v241);
							if v243 {
								v247 = clt_r(v242, add_r(v194, v205));
								v248 = and_r(v241, v247);
								v249 = any(&v248);
								if v249 {
									ic540c2343c6ee2da(cx, fp.wrapping_add(27136), v248[0], v248[1], v193[0], v193[1], v193[2], v193[3], v242[0], v242[1]);
									v253 = bic_r(v248, v167);
									v254 = any(&v253);
									if v254 {
										v257 = add_r(v242, splat(1u32 as u32));
										(v241, v242) = (v253, v257);
										continue 'l26;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `text_unicode`, called.
pub(super) unsafe extern "C" fn i1793284f64c6b869(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v91: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8_o(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 2]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 2]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						}
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = i23e139da53a5a1d9(cx, fp.wrapping_add(3584), v46[0], v46[1], v95[0], v95[1], v95[2], v95[3], v31[0], v31[1], v96[0], v96[1], 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v8);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i42e924d422c18ab2(cx, fp.wrapping_add(3584), v110[0], v110[1], v113[0], v113[1], v113[2], v113[3], v106[0], v106[1], v107[0], v107[1]);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8_o(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 2]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8_o(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 2]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = i23e139da53a5a1d9(cx, fp.wrapping_add(3584), v153[0], v153[1], v157[0], v157[1], v157[2], v157[3], v158[0], v158[1], v159[0], v159[1], 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i42e924d422c18ab2(cx, fp.wrapping_add(3584), v163[0], v163[1], v172[0], v172[1], v172[2], v172[3], v158[0], v158[1], v160[0], v160[1]);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = i922f73b7a6a72c87(cx, fp.wrapping_add(0), v1[0], v1[1], v20, v24);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `ukl_stc_window`, called.
pub(super) unsafe extern "C" fn i17a7ca81ab5cd051(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u32) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `cache_find`, called.
pub(super) unsafe extern "C" fn i185331572a537aab(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v45: u32;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v61: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = 4294967295u32;
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i3c841a5c99f964e7(cx, fp.wrapping_add(2560), v1[0], v1[1], a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = (v32 & v33);
			(v38, v39, v40) = (v34, v6, v13);
			'l7: loop {
				'b10: {
					v45 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v38)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v45 == 0u32)) {
						v48 = orr_r(v39, v1);
						(v52, v53) = (v48, 4294967295u32);
						break 'b10;
					} else {
						v50 = i795130e9bf784594(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, v45, a1, a2, a3);
						if v50 {
							v57 = orr_r(v39, v1);
							(v52, v53) = (v57, v45);
							break 'b10;
						} else {
							(v52, v53) = (v39, v40);
							break 'b10;
						}
					}
				}
				v54 = bic_r(v1, v52);
				v55 = any(&v54);
				if v55 {
					v61 = (v38.wrapping_add(1u32) & v33);
					if v55 {
						(v38, v39, v40) = (v61, v52, v53);
						continue 'l7;
					} else {
						v36 = v53;
						break 'b6;
					}
				} else {
					v36 = v53;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `text_next`, called.
pub(super) unsafe extern "C" fn i1894aefb19cf4cdc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v73: bool;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v108: u32;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v144: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v175: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v153: bool;
	let mut v157: bool;
	let mut v165: bool;
	let mut v161: bool;
	let mut v169: bool;
	let mut v173: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	'b5: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v22 = lda_u32(a1, v5);
		v23 = add64(a0, splat64(12u64 as u64));
		v24 = lda_u32(v23, v5);
		v26 = cge_r(v22, v24);
		v27 = and_r(v5, v26);
		v28 = bic_r(v5, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u64(a0, v28);
				v32 = lda_u32(a1, v28);
				sta_u32(a1, v28, add_r(v32, splat(1u32 as u32)));
				v37 = lda_u8_o(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 2]))), v28);
				v38 = v37;
				v40 = cne_r(lda_u8(add64(a0, splat64(16u64 as u64)), v28), R([vdupq_n_u32(0); 2]));
				v41 = ceq_r(v40, R([vdupq_n_u32(0); 2]));
				v44 = orr_r(v41, cne_r(v38, splat(92u32 as u32)));
				v45 = and_r(v28, v44);
				v46 = any(&v45);
				if v46 {
					v52 = clt_r(v38, splat(128u32 as u32));
					v53 = bic_r(v45, v52);
					v55 = clt_r(v38, splat(224u32 as u32));
					v56 = bic_r(v53, v55);
					v58 = clt_r(v38, splat(240u32 as u32));
					v59 = bic_r(v56, v58);
					v62 = bsl_r(v53, bsl_r(v56, bsl_r(v59, splat(4u32 as u32), splat(3u32 as u32)), splat(2u32 as u32)), splat(1u32 as u32));
					sta_u32(a2, v45, v38);
					(v71, v72) = (v45, 1u32);
					'l6: loop {
						'b14: {
							v73 = any(&v71);
							if v73 {
								v79 = clt_r(splat(v72 as u32), v62);
								v80 = v79;
								v81 = and_r(v71, v80);
								v82 = lda_u32(a1, v81);
								v83 = lda_u32(v23, v81);
								v86 = and_r(v79, clt_r(v82, v83));
								v87 = and_r(v71, v86);
								v88 = any(&v87);
								if v88 {
									v91 = lda_u64(a0, v87);
									v92 = lda_u32(a1, v87);
									sta_u32(a1, v87, add_r(v92, splat(1u32 as u32)));
									v97 = lda_u8(add64(v91, cat_w(v92, R([vdupq_n_u32(0); 2]))), v87);
									v98 = v97;
									v99 = 8u32.wrapping_mul(v72);
									v100 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v98.0[r], vdupq_n_s32((((v99 as u32) % 32) as i32))); r += 1; } R(_o) };
									v101 = lda_u32(a2, v87);
									sta_u32(a2, v87, orr_r(v101, v100));
									v104 = bic_r(v87, v27);
									v105 = any(&v104);
									if v105 {
										v108 = v72.wrapping_add(1u32);
										(v71, v72) = (v104, v108);
										continue 'l6;
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						}
						v75 = bic_r(v45, v27);
						v76 = bsl_r(v75, v62, splat(0u32 as u32));
						v77 = orr_r(v27, v75);
						(v66, v67) = (v77, v76);
						break 'b7;
					}
				} else {
					(v66, v67) = (v27, splat(0u32 as u32));
					break 'b7;
				}
			}
			v68 = bic_r(v28, v66);
			v69 = any(&v68);
			if v69 {
				'b19: {
					v111 = lda_u32(a1, v68);
					v112 = lda_u32(v23, v68);
					v114 = cge_r(v111, v112);
					v115 = and_r(v68, v114);
					v116 = any(&v115);
					if v116 {
						v119 = { let c0: R<2> = splat(92u32 as u32); id2f71507df02b562(cx, fp.wrapping_add(2560), v115[0], v115[1], c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
						v120 = bsl_r(v115, v119, v67);
						v121 = orr_r(v66, v115);
						(v124, v125) = (v121, v120);
						break 'b19;
					} else {
						(v124, v125) = (v66, v67);
						break 'b19;
					}
				}
				v126 = bic_r(v68, v124);
				v127 = any(&v126);
				if v127 {
					v129 = lda_u64(a0, v126);
					v130 = lda_u32(a1, v126);
					sta_u32(a1, v126, add_r(v130, splat(1u32 as u32)));
					v135 = lda_u8_o(add64(v129, cat_w(v130, R([vdupq_n_u32(0); 2]))), v126);
					v136 = v135;
					(v139, v140, v141) = (v126, v126, v125);
					'l22: loop {
						v142 = any(&v139);
						if v142 {
							'b39: {
								'b38: {
									'b36: {
										'b37: {
											'b35: {
												'b34: {
													v144 = (words2(v136)[first(&v139) & 7] as u32);
													v146 = ceq_r(v136, splat(v144 as u32));
													v147 = and_r(v139, v146);
													v148 = bic_r(v139, v147);
													match v144 {
														34u32 => {
															v175 = any(&v147);
															if v175 {
																v183 = { let c0: R<2> = splat(34u32 as u32); id2f71507df02b562(cx, fp.wrapping_add(2560), v147[0], v147[1], c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
																v184 = bsl_r(v147, v183, v141);
																(v151, v152) = (v10, v184);
																break 'b34;
															} else {
																(v139, v140, v141) = (v148, v147, v141);
																continue 'l22;
															}
														}
														92u32 => {
															(v151, v152) = (v147, v141);
															break 'b34;
														}
														110u32 => {
															(v155, v156) = (v147, v141);
															break 'b35;
														}
														114u32 => {
															(v163, v164) = (v147, v141);
															break 'b36;
														}
														116u32 => {
															(v159, v160) = (v147, v141);
															break 'b37;
														}
														117u32 => {
															(v167, v168) = (v147, v141);
															break 'b38;
														}
														_ => {
															(v171, v172) = (v147, v141);
															break 'b39;
														}
													}
												}
												v153 = any(&v151);
												if v153 {
													v187 = { let c0: R<2> = splat(92u32 as u32); id2f71507df02b562(cx, fp.wrapping_add(2560), v151[0], v151[1], c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
													v188 = bsl_r(v151, v187, v152);
													(v155, v156) = (v10, v188);
													break 'b35;
												} else {
													(v139, v140, v141) = (v148, v151, v152);
													continue 'l22;
												}
											}
											v157 = any(&v155);
											if v157 {
												v191 = { let c0: R<2> = splat(10u32 as u32); id2f71507df02b562(cx, fp.wrapping_add(2560), v155[0], v155[1], c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
												v192 = bsl_r(v155, v191, v156);
												(v159, v160) = (v10, v192);
												break 'b37;
											} else {
												(v139, v140, v141) = (v148, v155, v156);
												continue 'l22;
											}
										}
										v161 = any(&v159);
										if v161 {
											v195 = { let c0: R<2> = splat(9u32 as u32); id2f71507df02b562(cx, fp.wrapping_add(2560), v159[0], v159[1], c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
											v196 = bsl_r(v159, v195, v160);
											(v163, v164) = (v10, v196);
											break 'b36;
										} else {
											(v139, v140, v141) = (v148, v159, v160);
											continue 'l22;
										}
									}
									v165 = any(&v163);
									if v165 {
										v199 = { let c0: R<2> = splat(13u32 as u32); id2f71507df02b562(cx, fp.wrapping_add(2560), v163[0], v163[1], c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
										v200 = bsl_r(v163, v199, v164);
										(v167, v168) = (v10, v200);
										break 'b38;
									} else {
										(v139, v140, v141) = (v148, v163, v164);
										continue 'l22;
									}
								}
								v169 = any(&v167);
								if v169 {
									'b54: {
										v203 = i1793284f64c6b869(cx, fp.wrapping_add(2560), v167[0], v167[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3]);
										v205 = ceq_r(v203, splat(4294967295u32 as u32));
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											v210 = id2f71507df02b562(cx, fp.wrapping_add(2560), v206[0], v206[1], v203[0], v203[1], a2[0], a2[1], a2[2], a2[3]);
											v211 = bsl_r(v206, v210, splat(4294967295u32 as u32));
											v214 = v211;
											break 'b54;
										} else {
											v214 = splat(4294967295u32 as u32);
											break 'b54;
										}
									}
									v215 = bsl_r(v167, v214, v168);
									(v171, v172) = (v10, v215);
									break 'b39;
								} else {
									(v139, v140, v141) = (v148, v167, v168);
									continue 'l22;
								}
							}
							v173 = any(&v171);
							if v173 {
								v217 = lda_u32(a1, v171);
								sta_u32(a1, v171, sub_r(v217, splat(1u32 as u32)));
								v220 = { let c0: R<2> = splat(92u32 as u32); id2f71507df02b562(cx, fp.wrapping_add(2560), v171[0], v171[1], c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
								v221 = bsl_r(v171, v220, v172);
								(v139, v140, v141) = (v148, v10, v221);
								continue 'l22;
							} else {
								(v139, v140, v141) = (v148, v171, v172);
								continue 'l22;
							}
						} else {
							v49 = v141;
							break 'b5;
						}
					}
				} else {
					v49 = v125;
					break 'b5;
				}
			} else {
				v49 = v67;
				break 'b5;
			}
		} else {
			v49 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v49;
}

/// `phase_sketch`, called.
pub(super) unsafe extern "C" fn i18cd41e3971cf3ac(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32, a6: u64, a7: u64, a8: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v6: R<2>;
	let mut v28: u64;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v162: u64;
	let mut v163: u64;
	let mut v167: u64;
	let mut v168: u64;
	let mut v157: R<2>;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v185: u32;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v194: i64;
	let mut v197: i32;
	let mut v201: u32;
	'b5: {
		v6 = k;
		v28 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v31 = v28.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		v32 = add64(a0, splat64(208u64 as u64));
		v33 = lda_u32(v32, v6);
		v35 = cne_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v6, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = lda_u32(v32, v36);
				v40 = iac68457e1027d9d1(cx, fp.wrapping_add(19456), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], v39[0], v39[1]);
				v41 = bsl_w(v36, v40, splat64(0u64 as u64));
				v43 = lda_u64_o(add64(v41, splat64(336u64 as u64)), v36);
				v45 = add_r((lo::<2, 4>(v43)), splat(216u32 as u32));
				v46 = (!0u32);
				v48 = cat_w(and_r(v45, splat(v46 as u32)), R([vdupq_n_u32(0); 2]));
				v51 = lda_u32_o(add64(v41, cat_w(v45, R([vdupq_n_u32(0); 2]))), v36);
				v55 = lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((1i64 as i64) as u64))));
				v59 = lda_u32_o(add64(v41, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
				v60 = 8u32.wrapping_mul(a3);
				v61 = cgt_r(v59, splat(v60 as u32));
				v62 = v61;
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v79 = lda_u32_o(add64(v41, cat_w(add_r(add_r(v55, splat(v60 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v63);
					v81 = bsl_r(v63, cgt_r(v79, splat(0u32 as u32)), v61);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v61;
					break 'b6;
				}
			}
			v85 = v84;
			v86 = and_r(v36, v85);
			v87 = any(&v86);
			if v87 {
				v89 = add_r(v55, splat(v60 as u32));
				v91 = cat_w(and_r(v89, splat(v46 as u32)), R([vdupq_n_u32(0); 2]));
				v94 = lda_u32_o(add64(v41, cat_w(v89, R([vdupq_n_u32(0); 2]))), v86);
				v99 = bsl_r(v86, (lo::<2, 4>(add64(v91, mul64(sx64(v94), splat64((1i64 as i64) as u64))))), splat(4294967295u32 as u32));
				v103 = lda_u32_o(add64(v41, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
				v105 = bsl_r(v86, add_r(v99, v103), splat(0u32 as u32));
				(v67, v68, v69) = (v99, v41, v105);
				break 'b5;
			} else {
				(v67, v68, v69) = (splat(4294967295u32 as u32), v41, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v67, v68, v69) = (splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = cne_r(v67, splat(4294967295u32 as u32));
		v71 = v70;
		v72 = and_r(v6, v71);
		v73 = any(&v72);
		if v73 {
			v108 = (l64(v68)[first(&v72) & 7] as u64);
			v109 = (words2(v67)[first(&v72) & 7] as u32);
			v110 = (words2(v69)[first(&v72) & 7] as u32);
			i43705724450354a0(cx, fp.wrapping_add(19456), v72[0], v72[1], v31, v108, v109, v110, a4[0], a4[1], a5);
			break 'b11;
		} else {
			break 'b11;
		}
	}
	'b16: {
		v116 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v117 = (v116 as u32);
		v119 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v120 = (v119 as u32);
		v122 = ceq_r(a4, splat(0u32 as u32));
		v123 = and_r(v6, v122);
		v124 = any(&v123);
		if v124 {
			'b19: {
				i4d453f075af469d0(cx, fp.wrapping_add(19456), v123[0], v123[1], v31);
				v127 = and_r(v123, v71);
				v128 = any(&v127);
				if v128 {
					'b22: {
						v139 = (l64(v68)[first(&v127) & 7] as u64);
						v140 = (words2(v67)[first(&v127) & 7] as u32);
						v141 = (words2(v69)[first(&v127) & 7] as u32);
						v142 = ib5f0520c1db30142(cx, fp.wrapping_add(21504), v127[0], v127[1], v31, v139, v140, v141, true);
						v143 = ceq_r(v142, R([vdupq_n_u32(0); 2]));
						v144 = v143;
						v145 = and_r(v127, v144);
						v146 = any(&v145);
						if v146 {
							i4d453f075af469d0(cx, fp.wrapping_add(21504), v145[0], v145[1], v31);
							break 'b22;
						} else {
							break 'b22;
						}
					}
					v157 = bsl_r(v127, v143, v70);
					v149 = v157;
					break 'b19;
				} else {
					v149 = v70;
					break 'b19;
				}
			}
			v150 = v149;
			v151 = and_r(v123, v150);
			v152 = any(&v151);
			if v152 {
				i4d453f075af469d0(cx, fp.wrapping_add(19456), v151[0], v151[1], v31);
				break 'b16;
			} else {
				break 'b16;
			}
		} else {
			break 'b16;
		}
	}
	'b25: {
		v132 = fla((fp as u64).wrapping_add(10496), 248);
		v133 = (l64(a0)[first(&v6) & 7] as u64);
		v135 = eq64(a0, splat64(v133 as u64));
		v136 = bic_r(v6, v135);
		v137 = any(&v136);
		if v137 {
			v162 = (fp as u64).wrapping_add(10496);
			v163 = (fp as u64).wrapping_add(36864);
			{ let c0: R<4> = splat64(a1 as u64); i3cc8fc6f58bd703d(cx, fp.wrapping_add(19456), v6[0], v6[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], v162.wrapping_sub(v163)) };
			break 'b25;
		} else {
			v167 = (fp as u64).wrapping_add(10496);
			v168 = (fp as u64).wrapping_add(36864);
			i3e9ffc84448d4dc9(cx, fp.wrapping_add(19456), v6[0], v6[1], v133, a1, v167.wrapping_sub(v168));
			break 'b25;
		}
	}
	'b28: {
		ieb5752c14e0c439b(cx, fp.wrapping_add(19456), v6[0], v6[1], v31, v132[0], v132[1], v132[2], v132[3], a3, a4[0], a4[1], a5, a6);
		v173 = lda_u32(v32, v6);
		v174 = (words2(v173)[first(&v6) & 7] as u32);
		i794681d2cff2a626(cx, fp.wrapping_add(19456), v6[0], v6[1], v31, a0[0], a0[1], a0[2], a0[3], v174, a1, v120, a3, a4[0], a4[1], a5, a6);
		v176 = i7e41385389797ac9(cx, fp.wrapping_add(19456), v6[0], v6[1], v31, 0u64, 0u32, a4[0], a4[1], a5, a6);
		if v124 {
			v178 = a7.wrapping_add(0u64);
			v179 = i4ea2373f728da1bc(cx, fp.wrapping_add(19456), v123[0], v123[1], a8, 1u32, v176[0], v176[1], 8u32);
			(((v178 as u64)) as *mut u32).write_unaligned((words2(v179)[last(&v123)] as u32));
			break 'b28;
		} else {
			break 'b28;
		}
	}
	v185 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v185 == 4294967295u32)) {
		return ;
	} else {
		v189 = i7e41385389797ac9(cx, fp.wrapping_add(19456), v6[0], v6[1], v31, a1, v185, a4[0], a4[1], a5, a6);
		if v124 {
			v191 = v117.wrapping_add(216u32);
			v194 = (((v191 & ((!0u32)))) as i64);
			v197 = (((a1.wrapping_add(((v191 as u64))) as u64)) as *const i32).read_unaligned();
			v201 = (v194.wrapping_add((((v197 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			{ let c0: R<2> = splat(v185 as u32); ie93a93e75340710b(cx, fp.wrapping_add(19456), v123[0], v123[1], a1, v201.wrapping_add(8u32.wrapping_mul(a3)), c0[0], c0[1], v176[0], v176[1], 1u32) };
			return ;
		} else {
			return ;
		}
	}
}


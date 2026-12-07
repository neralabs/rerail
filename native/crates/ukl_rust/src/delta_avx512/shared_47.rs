//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `enc_word`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b1d288659220954(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v24: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v111: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v198: bool;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v200: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v244: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v158: R<1>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v258: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v270: bool;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v234: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v591: R<2>;
	let mut v593: R<1>;
	let mut v595: R<2>;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v601: R<2>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v608: R<1>;
	let mut v609: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v272: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<2>;
	let mut v450: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v617: R<1>;
	let mut v618: R<2>;
	let mut v620: R<2>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v626: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<2>;
	let mut v629: R<1>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v306: bool;
	let mut v472: bool;
	let mut v451: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v638: bool;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v308: R<2>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v640: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v674: R<1>;
	let mut v675: R<2>;
	let mut v677: R<2>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v327: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v481: R<2>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v652: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v641: R<1>;
	let mut v642: R<2>;
	let mut v643: R<1>;
	let mut v689: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v366: R<2>;
	let mut v501: R<1>;
	let mut v518: R<1>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v667: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v691: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v533: bool;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v692: R<2>;
	let mut v693: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v425: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v535: R<2>;
	let mut v708: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v563: R<1>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v536: R<2>;
	let mut v537: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v400: bool;
	let mut v581: R<1>;
	let mut v726: R<1>;
	let mut v730: R<2>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v710: R<1>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v717: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v742: R<1>;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v422: R<1>;
	'b5: {
		v7 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v45 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v49 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v53 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v57 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v61 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v65 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v69 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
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
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 1]));
				v94 = lo::<1, 2>(({ let w0 = l64(v91); let w1 = l64(v92); let mut _o = [0u64; 16]; let mut _m = bits(&v80); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(({ let w0 = l64(v95); let w1 = l64(v92); let mut _o = [0u64; 16]; let mut _m = bits(&v80); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 1])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<1, 2>(v97)));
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
									v121 = idf4ff1a58b454802(cx, fp.wrapping_add(20480), v117, a0, a3, v107);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 1]));
										v133 = mul64(v130, cat_w((lo::<1, 2>(v65)), R([vdupq_n_u32(0); 1])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 1]));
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
								v152 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v117, mul64(cat_w(v107, R([vdupq_n_u32(0); 1])), v92), v45, v149, a6);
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
					v174 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v175 = cat_w(v172, R([vdupq_n_u32(0); 1]));
					v177 = lo::<1, 2>(({ let w0 = l64(v174); let w1 = l64(v175); let mut _o = [0u64; 16]; let mut _m = bits(&v163); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
					v178 = add64(v174, splat64(63u64 as u64));
					v180 = add64(({ let w0 = l64(v178); let w1 = l64(v175); let mut _o = [0u64; 16]; let mut _m = bits(&v163); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
					v183 = lt64(v180, cat_w(v57, R([vdupq_n_u32(0); 1])));
					v184 = bic_r(v163, v183);
					v186 = bsl_r(v184, v57, (lo::<1, 2>(v180)));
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
										v211 = i60fe3b6c5dcd855f(cx, fp.wrapping_add(20480), v207, a0, a3, v196);
										v212 = and_r(v207, v170);
										v213 = bic_r(v207, v170);
										v214 = any(&v212);
										if v214 {
											v217 = idf4ff1a58b454802(cx, fp.wrapping_add(20480), v212, a0, a3, v211);
											v218 = v217;
											v220 = sub64(v218, v61);
											v223 = v220;
											break 'b38;
										} else {
											v223 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v225 = bsl_w(v213, cat_w(v211, R([vdupq_n_u32(0); 1])), v223);
									v228 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v207, mul64(cat_w(v196, R([vdupq_n_u32(0); 1])), v175), v172, v225, a6);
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
								v258 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v267, v268, v269) = (v247, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v270 = any(&v267);
										if v270 {
											v276 = cgt_r(sub_r(v268, v269), splat(1u32 as u32));
											v277 = and_r(v267, v276);
											v278 = any(&v277);
											if v278 {
												v282 = R([{ let r = 0usize; vshlq_u32(add_r(v269, v268).0[r], vdupq_n_s32(-1)) }]);
												v284 = lda_u32(add64(a3, splat64(24u64 as u64)), v277);
												v286 = lda_u32(add64(a3, splat64(28u64 as u64)), v277);
												v292 = lda_u64(add64(v244, cat_w(add_r(add_r(v284, mul_r(v282, v286)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v277);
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
														v327 = lda_u64(add64(v244, cat_w(add_r(v323, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v314);
														v330 = ge64(v327, add64(v258, splat64(64u64 as u64)));
														v331 = and_r(v314, v330);
														v332 = orr_r(v304, v331);
														v333 = bic_r(v314, v332);
														v334 = bic_r(v333, v189);
														v335 = any(&v334);
														if v335 {
															v340 = lda_u64(add64(v244, cat_w(v323, R([vdupq_n_u32(0); 1]))), v334);
															v344 = lda_u64(add64(v244, cat_w(add_r(v323, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v334);
															v345 = v344;
															v346 = v340;
															v347 = sub64(v345, v346);
															v348 = { let w0 = l64(v347); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
															v350 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v348)));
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
																		v375 = cat_w(v350, R([vdupq_n_u32(0); 1]));
																		v378 = bsl_r(v370, (lo::<1, 2>(({ let w0 = l64(v374); let w1 = l64(v375); let mut _o = [0u64; 16]; let mut _m = bits(&v370); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(0u32 as u32));
																		v381 = v378;
																		break 'b108;
																	} else {
																		v381 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v382 = add64(v258, splat64(63u64 as u64));
																v383 = sub64(v382, v327);
																v384 = cat_w(v350, R([vdupq_n_u32(0); 1]));
																v387 = add_r((lo::<1, 2>(({ let w0 = l64(v383); let w1 = l64(v384); let mut _o = [0u64; 16]; let mut _m = bits(&v362); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(1u32 as u32));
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
																			v409 = idf4ff1a58b454802(cx, fp.wrapping_add(20480), v404, a0, a3, add_r(v351, v398));
																			v411 = sub64(v409, v346);
																			v415 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v404, add64(v327, mul64(cat_w(v398, R([vdupq_n_u32(0); 1])), v384)), v350, v411, a6);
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
									v435 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v436 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v438 = lo::<1, 2>(({ let w0 = l64(v435); let w1 = l64(v436); let mut _o = [0u64; 16]; let mut _m = bits(&v430); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
									v439 = add64(v435, splat64(63u64 as u64));
									v441 = add64(({ let w0 = l64(v439); let w1 = l64(v436); let mut _o = [0u64; 16]; let mut _m = bits(&v430); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
									v444 = lt64(v441, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v445 = bic_r(v430, v444);
									v447 = bsl_r(v445, v57, (lo::<1, 2>(v441)));
									(v469, v470, v471) = (v430, v438, v262);
									'l60: loop {
										v472 = any(&v469);
										if v472 {
											v475 = clt_r(v470, v447);
											v476 = and_r(v469, v475);
											v477 = any(&v476);
											if v477 {
												v481 = mul64(cat_w(v470, R([vdupq_n_u32(0); 1])), v436);
												v483 = lda_u32(add64(a3, splat64(24u64 as u64)), v476);
												v485 = lda_u32(add64(a3, splat64(28u64 as u64)), v476);
												v490 = lda_u64(add64(v244, cat_w(add_r(v483, mul_r(v470, v485)), R([vdupq_n_u32(0); 1]))), v476);
												v491 = v490;
												v494 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v476, v481, v45, sub64(v491, v61), a6);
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
							v451 = cat_w(v57, R([vdupq_n_u32(0); 1]));
							v457 = mul64(add64(shr64(add64(mul64(v451, cat_w(v45, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v459 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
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
										v512 = cat_w(v53, R([vdupq_n_u32(0); 1]));
										v514 = lo::<1, 2>(({ let w0 = l64(v511); let w1 = l64(v512); let mut _o = [0u64; 16]; let mut _m = bits(&v506); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
										v517 = v514;
										break 'b89;
									} else {
										v517 = splat(v28 as u32);
										break 'b89;
									}
								}
								v518 = bsl_r(v507, splat(0u32 as u32), v517);
								v520 = sub64(add64(v459, splat64(63u64 as u64)), v457);
								v521 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v524 = add_r((lo::<1, 2>(({ let w0 = l64(v520); let w1 = l64(v521); let mut _o = [0u64; 16]; let mut _m = bits(&v466); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(1u32 as u32));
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
												v554 = lda_u64(add64(v244, cat_w(add_r(v550, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v541);
												v555 = v554;
												v558 = lda_u64(add64(v244, cat_w(v550, R([vdupq_n_u32(0); 1]))), v541);
												v560 = sub64(v555, v558);
												v561 = { let w0 = l64(v560); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
												v563 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v561)));
												v567 = lda_u64(add64(v244, cat_w(add_r(v550, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v541);
												v568 = shl64(v567, (7u64 as u32) % 64);
												v570 = orr_r(v568, cat_w(v563, R([vdupq_n_u32(0); 1])));
												v574 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v541, add64(v457, mul64(cat_w(v531, R([vdupq_n_u32(0); 1])), v521)), v53, v570, a6);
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
								v595 = add64(v591, cat_w(v593, R([vdupq_n_u32(0); 1])));
								v596 = mul_r(splat(8u32 as u32), a5);
								v598 = lda_u32(add64(a0, splat64(312u64 as u64)), v586);
								v601 = add64(v595, cat_w(mul_r(v596, v598), R([vdupq_n_u32(0); 1])));
								v603 = ceq_r(a4, splat(1u32 as u32));
								v604 = and_r(v586, v603);
								v605 = any(&v604);
								if v605 {
									v614 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v615 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v617 = lo::<1, 2>(({ let w0 = l64(v614); let w1 = l64(v615); let mut _o = [0u64; 16]; let mut _m = bits(&v604); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
									v618 = add64(v614, splat64(63u64 as u64));
									v620 = add64(({ let w0 = l64(v618); let w1 = l64(v615); let mut _o = [0u64; 16]; let mut _m = bits(&v604); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
									v623 = lt64(v620, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v624 = bic_r(v604, v623);
									v626 = bsl_r(v624, v57, (lo::<1, 2>(v620)));
									(v635, v636, v637) = (v604, v617, v252);
									'l62: loop {
										'b83: {
											v638 = any(&v635);
											if v638 {
												v646 = clt_r(v636, v626);
												v647 = and_r(v635, v646);
												v648 = any(&v647);
												if v648 {
													v652 = mul64(cat_w(v636, R([vdupq_n_u32(0); 1])), v615);
													v656 = lda_u64(add64(v601, cat_w(mul_r(splat(8u32 as u32), v636), R([vdupq_n_u32(0); 1]))), v647);
													v657 = v656;
													v660 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v647, v652, v45, sub64(v657, v61), a6);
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
								v671 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v672 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v674 = lo::<1, 2>(({ let w0 = l64(v671); let w1 = l64(v672); let mut _o = [0u64; 16]; let mut _m = bits(&v632); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
								v675 = add64(v671, splat64(63u64 as u64));
								v677 = add64(({ let w0 = l64(v675); let w1 = l64(v672); let mut _o = [0u64; 16]; let mut _m = bits(&v632); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
								v680 = lt64(v677, cat_w(v49, R([vdupq_n_u32(0); 1])));
								v681 = bic_r(v632, v680);
								v683 = bsl_r(v681, v49, (lo::<1, 2>(v677)));
								(v686, v687, v688) = (v632, v674, v630);
								'l84: loop {
									'b100: {
										v689 = any(&v686);
										if v689 {
											v696 = clt_r(v687, v683);
											v697 = and_r(v686, v696);
											v698 = any(&v697);
											if v698 {
												v701 = idf4ff1a58b454802(cx, fp.wrapping_add(20480), v697, a0, a3, v687);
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
																v726 = R([{ let r = 0usize; vshlq_u32(add_r(v706, v707).0[r], vdupq_n_s32(-1)) }]);
																v730 = lda_u64(add64(v601, cat_w(mul_r(splat(8u32 as u32), v726), R([vdupq_n_u32(0); 1]))), v721);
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
													v712 = mul64(cat_w(v687, R([vdupq_n_u32(0); 1])), v672);
													v714 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v710, v712, v53, cat_w(v706, R([vdupq_n_u32(0); 1])), a6);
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

/// `wv_value`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b26b81766adabac(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v17 = and_r(a5, splat(255u32 as u32));
		v19 = and_r(R([{ let r = 0usize; vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v21 = and_r(R([{ let r = 0usize; vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v23 = ceq_r(v19, splat(255u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = ceq_r(v19, splat(253u32 as u32));
				v30 = and_r(v25, v29);
				v31 = any(&v30);
				if v31 {
					v37 = lda_u64_o(add64(a1, splat64(32u64 as u64)), v30);
					v38 = add_r(splat(4u32 as u32), v17);
					v40 = lda_u32(add64(a3, splat64(324u64 as u64)), v30);
					v47 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v40, a4), v38))), R([vdupq_n_u32(0); 1]))), v30);
					v52 = lda_u64_o(add64(v37, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v47)), R([vdupq_n_u32(0); 1]))), v30);
					v54 = bsl_w(v30, v52, a2);
					v55 = orr_r(v24, v30);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v24, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v25, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = ceq_r(v19, splat(6u32 as u32));
					v66 = orr_r(v63, ceq_r(v17, splat(255u32 as u32)));
					v67 = bic_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = add_r(splat(4u32 as u32), v17);
						v73 = lda_u32(add64(a3, splat64(324u64 as u64)), v67);
						v80 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v73, a4), v71))), R([vdupq_n_u32(0); 1]))), v67);
						v81 = bsl_r(v67, v80, splat(0u32 as u32));
						v84 = v81;
						break 'b11;
					} else {
						v84 = splat(0u32 as u32);
						break 'b11;
					}
				}
				v85 = i85ad5bc76cf1b884(cx, fp.wrapping_add(3072), v60, a0, a1, a2, v19, v84, v21);
				v86 = bsl_w(v60, v85, v59);
				v34 = v86;
				break 'b5;
			} else {
				v34 = v59;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b484c7688adedca(cx: Cx) {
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
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	icd5c294a5071b5b0(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b4b3f9e34d9e902(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i9a3cd2b254c082e2(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i9a3cd2b254c082e2(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `house_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ba07ee01454aa95(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v36: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: bool;
	let mut v124: bool;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: R<1>;
	let mut v134: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: u32;
	let mut v143: u64;
	let mut v147: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v287: u64;
	v36 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (fp as u64).wrapping_add(7936);
	v87 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v36, v86.wrapping_sub(v87));
	v90 = fla((fp as u64).wrapping_add(7936), 176);
	v91 = (l64(v90)[first(&v36) & 15] as u64);
	core::ptr::copy((v91 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v94 = (((v86.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v95 = iaa5f307f01ec3341(cx, fp.wrapping_add(20480), v36, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v99 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20480), v36, v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v84) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v116 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v117 = (v116 != 0u32);
			if v117 {
				v124 = v117;
				break 'b5;
			} else {
				v121 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v122 = (v121 != 0u32);
				v124 = v122;
				break 'b5;
			}
		}
		if v124 {
			return ;
		} else {
			v129 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(16u32) as u32), a28);
			v134 = (((v113.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v136 = cge_r(v129, splat(v134 as u32));
			v137 = and_r(v36, v136);
			v138 = bic_r(v36, v137);
			v139 = any(&v138);
			if v139 {
				v142 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v142);
				ieda091863b38b6e0(cx, fp.wrapping_add(20480), v138, v143, v106.wrapping_add(16u64), 16u32);
				v147 = (((v106.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v147.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v153 = v103.wrapping_add(8u64);
					v154 = (((v153 as u64)) as *const u32).read_unaligned();
					v155 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v154);
					(((v155.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v158 = (((v153 as u64)) as *const u32).read_unaligned();
					v159 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v158);
					(((v159.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v162 = (((v153 as u64)) as *const u32).read_unaligned();
					v163 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v162);
					(((v163.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v166 = (((v153 as u64)) as *const u32).read_unaligned();
					v167 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v166);
					(((v167.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v170 = (((v153 as u64)) as *const u32).read_unaligned();
					v171 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v170);
					(((v171.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v153 as u64)) as *const u32).read_unaligned();
					v175 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v174);
					(((v175.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v153 as u64)) as *const u32).read_unaligned();
					v179 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v178);
					(((v179.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v153 as u64)) as *const u32).read_unaligned();
					v183 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v182);
					(((v183.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v153 as u64)) as *const u32).read_unaligned();
					v187 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v186);
					(((v187.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v190 = (((v153 as u64)) as *const u32).read_unaligned();
					v191 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v190);
					(((v191.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v194 = (((v153 as u64)) as *const u32).read_unaligned();
					v195 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v194);
					(((v195.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v153 as u64)) as *const u32).read_unaligned();
					v199 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v198);
					(((v199.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v153 as u64)) as *const u32).read_unaligned();
					v203 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v202);
					(((v203.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v206 = (((v153 as u64)) as *const u32).read_unaligned();
					v207 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v206);
					(((v207.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v210 = (((v153 as u64)) as *const u32).read_unaligned();
					v211 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v210);
					(((v211.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v214 = (((v153 as u64)) as *const u32).read_unaligned();
					v215 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v214);
					(((v215.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v218 = (((v153 as u64)) as *const u32).read_unaligned();
					v219 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v218);
					(((v219.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v153 as u64)) as *const u32).read_unaligned();
					v223 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v222);
					(((v223.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v153 as u64)) as *const u32).read_unaligned();
					v227 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v226);
					(((v227.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v153 as u64)) as *const u32).read_unaligned();
					v231 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v230);
					(((v231.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v153 as u64)) as *const u32).read_unaligned();
					v235 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v234);
					(((v235.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v153 as u64)) as *const u32).read_unaligned();
					v239 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v238);
					(((v239.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v153 as u64)) as *const u32).read_unaligned();
					v243 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v242);
					(((v243.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v153 as u64)) as *const u32).read_unaligned();
					v247 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v246);
					(((v247.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v153 as u64)) as *const u32).read_unaligned();
					v251 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v250);
					(((v251.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v153 as u64)) as *const u32).read_unaligned();
					v255 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v254);
					(((v255.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v153 as u64)) as *const u32).read_unaligned();
					v259 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v258);
					(((v259.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v153 as u64)) as *const u32).read_unaligned();
					v263 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v262);
					(((v263.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v153 as u64)) as *const u32).read_unaligned();
					v267 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v266);
					(((v267.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v153 as u64)) as *const u32).read_unaligned();
					v271 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v270);
					(((v271.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v153 as u64)) as *const u32).read_unaligned();
					v275 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v274);
					(((v275.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v153 as u64)) as *const u32).read_unaligned();
					v279 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v278);
					(((v279.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v153 as u64)) as *const u32).read_unaligned();
					v283 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v138, v86, v282);
					v284 = (((v153 as u64)) as *const u32).read_unaligned();
					v285 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v138, v94, v284);
					v287 = (((v285.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v138, v283, v287);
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

/// `drop_parts_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c0f958078b60b03(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i69bb0c54529c180e(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c23f3fe453369fb(cx: Cx) {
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
	i1911d57145230287(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c2b6f9e51659e84(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	'b3: {
		v2 = k;
		v7 = shr64(a0, (32u64 as u32) % 64);
		v8 = and_r(a0, splat64(4294967295u64 as u64));
		v9 = a1.wrapping_shr(32u64 as u32);
		v10 = (a1 & 4294967295u64);
		v11 = ne64(v7, splat64(0u64 as u64));
		v14 = and_r(v11, splat(if ((v9 != 0u64)) { u32::MAX } else { 0 }));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = mul64(v7, splat64(v10 as u64));
			v21 = add64(v19, mul64(v8, splat64(v9 as u64)));
			v23 = lt64(splat64(4294967295u64 as u64), v21);
			v24 = and_r(v16, v23);
			v25 = orr_r(v15, v24);
			v26 = bic_r(v16, v25);
			v27 = mul64(v8, splat64(v10 as u64));
			v29 = add64(v27, shl64(v21, (32u64 as u32) % 64));
			v31 = lt64(v29, v27);
			v32 = bic_r(v26, v31);
			v34 = bsl_w(v26, bsl_w(v32, v29, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
			v37 = v34;
			break 'b3;
		} else {
			v37 = splat64(18446744073709551615u64 as u64);
			break 'b3;
		}
	}
	return v37;
}

/// `semi_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c4710a7fbee0980(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: bool, a3: R<1>, a4: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: R<2>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v41: u32;
	let mut v43: i32;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u32;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v78: R<1>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v92: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v116: R<1>;
	let mut v103: u32;
	let mut v105: u32;
	let mut v106: u32;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v114: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	'b5: {
		v0 = k;
		v163 = fla((fp as u64).wrapping_add(0), 4);
		v164 = (fp as u64).wrapping_add(0);
		v165 = a4.wrapping_sub(v164);
		v166 = add64(v163, splat64(v165 as u64));
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (fp as u64).wrapping_add(6656);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 8);
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v19 as u64)) as *mut u32).write_unaligned(((v21 as u32)));
		v24 = (fp as u64).wrapping_add(6660);
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v24 as u64)) as *mut u32).write_unaligned(((v26 as u32)));
		v29 = (fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v29 as u64) as *mut u8, 0, 8);
		v32 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v29 as u64)) as *mut u32).write_unaligned(((v32 as u32)));
		v35 = (fp as u64).wrapping_add(7172);
		v37 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v41 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v43 = (((v41 != 0u32)) as i32);
		v44 = (((v19 as u64)) as *const u32).read_unaligned();
		v45 = i8d21bf0ee841ce90(cx, fp.wrapping_add(9728), v0, a0, splat(v44 as u32), a3);
		v46 = (((v24 as u64)) as *const u32).read_unaligned();
		v47 = i8d21bf0ee841ce90(cx, fp.wrapping_add(9728), v0, a0, splat(v46 as u32), a3);
		v50 = and_r(v45, ceq_r(v47, R([vdupq_n_u32(0); 1])));
		v51 = and_r(v0, v50);
		v52 = any(&v51);
		if v52 {
			'b6: {
				v54 = (((v19 as u64)) as *const u32).read_unaligned();
				{ let v = splat(v54 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v51, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v56 = (!a2);
				if v56 {
					v78 = splat(if v56 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v65 = (((v29 as u64)) as *const u32).read_unaligned();
					v67 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v68 = (((v19 as u64)) as *const u32).read_unaligned();
					v70 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v71 = id9ebca369a132131(cx, fp.wrapping_add(9728), v51, a0, splat(v68 as u32), a3, splat(v70 as u32));
					v72 = i6717185fc5596f84(cx, fp.wrapping_add(16896), v51, a0, v65, v67, v71);
					v76 = bsl_r(v51, cne_r(and_r(cne_r(v72, splat(4294967295u32 as u32)), splat(1)), splat(v43 as u32)), splat(if v56 { u32::MAX } else { 0 }));
					v78 = v76;
					break 'b6;
				}
			}
			v79 = v78;
			v80 = bic_r(v51, v79);
			v81 = bsl_r(v80, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v59, v60) = (v51, v81);
			break 'b5;
		} else {
			(v59, v60) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b11: {
		v61 = bic_r(v0, v59);
		v62 = any(&v61);
		if v62 {
			'b14: {
				v83 = ceq_r(v45, R([vdupq_n_u32(0); 1]));
				v85 = and_r(v47, v83);
				v86 = and_r(v61, v85);
				v87 = any(&v86);
				if v87 {
					'b15: {
						v92 = (((v24 as u64)) as *const u32).read_unaligned();
						{ let v = splat(v92 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v86, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v94 = (!a2);
						if v94 {
							v116 = splat(if v94 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v103 = (((v35 as u64)) as *const u32).read_unaligned();
							v105 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v106 = (((v24 as u64)) as *const u32).read_unaligned();
							v108 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v109 = id9ebca369a132131(cx, fp.wrapping_add(9728), v86, a0, splat(v106 as u32), a3, splat(v108 as u32));
							v110 = i6717185fc5596f84(cx, fp.wrapping_add(16896), v86, a0, v103, v105, v109);
							v114 = bsl_r(v86, cne_r(and_r(cne_r(v110, splat(4294967295u32 as u32)), splat(1)), splat(v43 as u32)), splat(if v94 { u32::MAX } else { 0 }));
							v116 = v114;
							break 'b15;
						}
					}
					v117 = v116;
					v118 = bic_r(v86, v117);
					v120 = bsl_r(v86, bsl_r(v118, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v60);
					v121 = orr_r(v59, v86);
					(v97, v98) = (v121, v120);
					break 'b14;
				} else {
					(v97, v98) = (v59, v60);
					break 'b14;
				}
			}
			v99 = bic_r(v61, v97);
			v100 = any(&v99);
			if v100 {
				v125 = orr_r(v83, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v126 = and_r(v99, v125);
				v127 = bsl_r(v126, splat((0i64 as i32) as u32), v98);
				v128 = orr_r(v97, v126);
				v129 = bic_r(v99, v128);
				v130 = any(&v129);
				if v130 {
					v133 = (((v24 as u64)) as *const u32).read_unaligned();
					{ let v = splat(v133 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v129, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v135 = (((v24 as u64)) as *const u32).read_unaligned();
					v137 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v138 = id9ebca369a132131(cx, fp.wrapping_add(9728), v129, a0, splat(v135 as u32), a3, splat(v137 as u32));
					v139 = (((v29 as u64)) as *const u32).read_unaligned();
					v140 = a1.wrapping_add(44u64);
					v141 = (((v140 as u64)) as *const u32).read_unaligned();
					v142 = i6717185fc5596f84(cx, fp.wrapping_add(16896), v129, a0, v139, v141, v138);
					v144 = and_r(cne_r(v142, splat(4294967295u32 as u32)), splat(1));
					v145 = (((v35 as u64)) as *const u32).read_unaligned();
					v146 = (((v140 as u64)) as *const u32).read_unaligned();
					v147 = i6717185fc5596f84(cx, fp.wrapping_add(16896), v129, a0, v145, v146, v138);
					v149 = and_r(cne_r(v147, splat(4294967295u32 as u32)), splat(1));
					v151 = ceq_r(v149, v144);
					v152 = and_r(v129, v151);
					v153 = bsl_r(v152, splat((0i64 as i32) as u32), v127);
					v154 = orr_r(v128, v152);
					v155 = bic_r(v129, v154);
					v157 = cne_r(v149, splat(v43 as u32));
					v158 = bic_r(v155, v157);
					v160 = bsl_r(v155, bsl_r(v158, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v153);
					v90 = v160;
					break 'b11;
				} else {
					v90 = v127;
					break 'b11;
				}
			} else {
				v90 = v98;
				break 'b11;
			}
		} else {
			v90 = v60;
			break 'b11;
		}
	}
	return v90;
}

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c477f10d04ad103(cx: Cx) {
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
	ia34355c4f8fc23dc(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ca4b22116afee7b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i285a3d2e285e9e64(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ca931d6208c150d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v42: bool;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v40: bool;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		v13 = (fp as u64).wrapping_add(46080);
		i7133b8dc8b2b8d1f(cx, fp.wrapping_add(26112), v3, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i69bb0c54529c180e(cx, fp.wrapping_add(26112), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(23296);
		v22 = (fp as u64).wrapping_add(29184);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(26112), v3, v20, v17, v21.wrapping_sub(v22));
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = i69bb0c54529c180e(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = v26.wrapping_add(12u64);
		v30 = (((v29 as u64)) as *const u32).read_unaligned();
		if ((v30 >= v17)) {
			v42 = false;
			break 'b3;
		} else {
			v34 = 16u32.wrapping_mul(v30);
			(((v29 as u64)) as *mut u32).write_unaligned(v34);
			v36 = v26.wrapping_add(16u64);
			v37 = (((v36 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(((v37 ^ 1u32)));
			v40 = (v34 < v17);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cd8186002a13633(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v17: u32;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41) = (v30, v11, 0u64, v17);
					'l11: loop {
						'b15: {
							v44 = (((a0.wrapping_add(((v38 as u64))) as u64)) as *const u8).read_unaligned();
							v45 = (v44 as u32);
							v46 = v45.wrapping_sub(48u32);
							if ((v46 < 10u32)) {
								v63 = v46;
								break 'b15;
							} else {
								v60 = ((v45 | 32u32)).wrapping_sub(97u32);
								if ((v60 < 6u32)) {
									v66 = v60.wrapping_add(10u32);
									v63 = v66;
									break 'b15;
								} else {
									v63 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v63 == 16u32)) {
								v69 = orr_r(v39, v4);
								(v76, v77, v78) = (v69, v40, 4294967295u32);
								break 'b20;
							} else {
								v71 = v40.wrapping_mul(16u64);
								v73 = v71.wrapping_add(((v63 as u64)));
								if ((v73 > 4294967295u64)) {
									v82 = orr_r(v39, v4);
									(v76, v77, v78) = (v82, v73, 4294967295u32);
									break 'b20;
								} else {
									(v76, v77, v78) = (v39, v73, v41);
									break 'b20;
								}
							}
						}
						v79 = bic_r(v4, v76);
						v80 = any(&v79);
						if v80 {
							v86 = if any(&v79) { v38.wrapping_add(1u32) } else { v38 };
							if v80 {
								if ((v86 < a2)) {
									(v38, v39, v40, v41) = (v86, v76, v77, v78);
									continue 'l11;
								} else {
									(v49, v50, v51) = (v76, v77, v78);
									break 'b12;
								}
							} else {
								(v49, v50, v51) = (v76, v77, v78);
								break 'b12;
							}
						} else {
							(v49, v50, v51) = (v76, v77, v78);
							break 'b12;
						}
					}
				} else {
					(v49, v50, v51) = (v11, 0u64, v17);
					break 'b12;
				}
			}
			v52 = bic_r(v4, v49);
			v54 = if any(&v52) { ((v50 as u32)) } else { v51 };
			v36 = v54;
			break 'b8;
		}
	}
	return v36;
}

/// `state_count`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ced248838ae163a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v89: R<2>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v7: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v25: R<1>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v93: u64;
	let mut v67: R<2>;
	let mut v94: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	v1 = k;
	v89 = fla((fp as u64).wrapping_add(0), 4);
	v90 = (fp as u64).wrapping_add(0);
	v92 = add64(v89, splat64(a4.wrapping_sub(v90) as u64));
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0u64;
	v13 = 0u32;
	v14 = false;
	(v16, v17, v18, v19, v20, v21, v22) = (v1, a1, splat64(v12 as u64), splat(v13 as u32), splat(if v14 { u32::MAX } else { 0 }), splat(if v14 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v23 = any(&v16);
			if v23 {
				v29 = cne_r(v17, splat(4294967295u32 as u32));
				v30 = and_r(v16, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v34 = fla((fp as u64).wrapping_add(6912), 80);
						v35 = (l64(a0)[first(&v30) & 15] as u64);
						v37 = eq64(a0, splat64(v35 as u64));
						v38 = bic_r(v30, v37);
						v39 = any(&v38);
						if v39 {
							v42 = (fp as u64).wrapping_add(6912);
							v43 = (fp as u64).wrapping_add(22016);
							i86478f4adad072ea(cx, fp.wrapping_add(13312), v30, a0, v17, v42.wrapping_sub(v43));
							break 'b9;
						} else {
							v47 = (fp as u64).wrapping_add(6912);
							v48 = (fp as u64).wrapping_add(22016);
							ie549eebd2846b22d(cx, fp.wrapping_add(13312), v30, v35, v17, v47.wrapping_sub(v48));
							break 'b9;
						}
					}
					'b14: {
						v53 = ld_u64(((fp as u64).wrapping_add(6912).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v55 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v57 = cne_r(ld_u8(((fp as u64).wrapping_add(6912).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v58 = bsl_w(v30, v53, v18);
						v59 = bsl_r(v30, v55, v19);
						v60 = bsl_r(v30, v57, v20);
						v62 = ceq_r(v60, R([vdupq_n_u32(0); 1]));
						v63 = and_r(v30, v62);
						v64 = any(&v63);
						if v64 {
							'b15: {
								v66 = fla((fp as u64).wrapping_add(12032), 4);
								v93 = (fp as u64).wrapping_add(12032);
								v67 = fla((fp as u64).wrapping_add(12288), 4);
								v94 = (fp as u64).wrapping_add(12288);
								v68 = i8c25bcb9d4f3fbe6(cx, fp.wrapping_add(13312), v63, v34, a2, v93, v94);
								v69 = v68;
								v70 = and_r(v63, v69);
								v71 = any(&v70);
								if v71 {
									v79 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v80 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v81 = i9d8221b2a515fd62(cx, fp.wrapping_add(13312), v70, v58, v79, v80, a3, a4);
									v82 = bsl_r(v70, v81, v68);
									v85 = v82;
									break 'b15;
								} else {
									v85 = v68;
									break 'b15;
								}
							}
							v86 = bsl_r(v63, v85, v21);
							v87 = orr_r(v22, v63);
							(v74, v75) = (v87, v86);
							break 'b14;
						} else {
							(v74, v75) = (v22, v21);
							break 'b14;
						}
					}
					v76 = bic_r(v30, v74);
					v77 = bsl_r(v76, v59, v17);
					(v16, v17, v18, v19, v20, v21, v22) = (v76, v77, v58, v59, v60, v75, v74);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = bic_r(v1, v22);
		return bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `enc_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d0db9eb9ec63078(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v19: R<1>;
	let mut v24: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v26: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v50: u8;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: u8;
	let mut v59: u32;
	let mut v64: u32;
	let mut v66: R<1>;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, 0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v36 = clt_r(a1, splat(8u32 as u32));
						v37 = bic_r(v21, v36);
						v40 = clt_r(splat(v22 as u32), bsl_r(v37, splat(8u32 as u32), a1));
						v41 = and_r(v21, v40);
						v42 = any(&v41);
						if v42 {
							v45 = v23;
							v46 = bic_r(v41, v45);
							v50 = (((base_on(&v46, (a0.wrapping_add(((48u32.wrapping_add(v22) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v54 = bsl_r(v41, orr_r(v23, ceq_r(splat(((v50 as u32)) as u32), a2)), v23);
							v55 = bic_r(v41, v13);
							v56 = any(&v55);
							if v56 {
								v59 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v55, v59, v54);
								continue 'l3;
							} else {
								v26 = v54;
								break 'b9;
							}
						} else {
							v26 = v23;
							break 'b9;
						}
					} else {
						v26 = v23;
						break 'b9;
					}
				}
				'b14: {
					v28 = ceq_r(v26, R([vdupq_n_u32(0); 1]));
					v29 = bic_r(v14, v28);
					v31 = (((base_on(&v29, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v31 as u32)) == 0u32)) {
						v64 = 1u32;
						break 'b14;
					} else {
						v64 = 0u32;
						break 'b14;
					}
				}
				v66 = bsl_r(v14, bsl_r(v29, splat(v64 as u32), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v66;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `made_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d4404b214b59b19(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v43: bool;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	'b3: {
		v3 = k;
		v14 = 384u32.wrapping_add(16u32.wrapping_mul(a2));
		v18 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v14.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v43 = false;
			break 'b3;
		} else {
			v26 = 328u32.wrapping_add(v18);
			v27 = v26.wrapping_add(v22);
			v28 = (fp as u64).wrapping_add(3840);
			core::ptr::write_bytes((v28 as u64) as *mut u8, 0, 24);
			(((v28 as u64)) as *mut u64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(3848);
			(((v31 as u64)) as *mut u32).write_unaligned(v26);
			v33 = (fp as u64).wrapping_add(3852);
			(((v33 as u64)) as *mut u32).write_unaligned(v27);
			v35 = (fp as u64).wrapping_add(3856);
			(((v35 as u64)) as *mut u8).write_unaligned((false as u8));
			v37 = (fp as u64).wrapping_add(4608);
			v39 = (fp as u64).wrapping_add(1792);
			core::ptr::copy((v28 as u64) as *const u8, (a3 as u64) as *mut u8, 24);
			v43 = true;
			break 'b3;
		}
	}
	return v43;
}

/// `same_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d592b12e8aec6e2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i9a52019e73eb9697(cx, fp.wrapping_add(7680), v15, a0, a1, a2, v16);
				v20 = ide2349571c0550cb(cx, fp.wrapping_add(7680), v15, a3, a4, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < a5)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v2, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d8221b2a515fd62(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: u64;
	let mut v88: R<2>;
	let mut v83: R<2>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v142: R<2>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v117: u64;
	let mut v149: bool;
	let mut v143: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v236: R<1>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v192: R<2>;
	let mut v180: u64;
	let mut v198: bool;
	let mut v193: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: u64;
	'b5: {
		v4 = k;
		v239 = fla((fp as u64).wrapping_add(0), 4);
		v240 = (fp as u64).wrapping_add(0);
		v241 = a4.wrapping_sub(v240);
		v242 = add64(v239, splat64(v241 as u64));
		v15 = fla((fp as u64).wrapping_add(1280), 24);
		stj_u64(v4, a0, |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 24)) as *mut u8);
		v17 = fla((fp as u64).wrapping_add(1288), 24);
		stj_u32(v4, a1, |j| (((fp as u64).wrapping_add(1288)).wrapping_add(j as u64 * 24)) as *mut u8);
		v19 = fla((fp as u64).wrapping_add(1292), 24);
		stj_u32(v4, a2, |j| (((fp as u64).wrapping_add(1292)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(1296), 24);
		stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1296)).wrapping_add(j as u64 * 24)) as *mut u8);
		v23 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(4608), v4, v15);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(4608), v28, v15);
				v32 = v31;
				v33 = i954aa980acc44301(cx, fp.wrapping_add(4608), v28, v15);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = i954aa980acc44301(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			v55 = i954aa980acc44301(cx, fp.wrapping_add(4608), v28, v15);
			v56 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, 0u64, splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(splat64(v87 as u64), v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = i954aa980acc44301(cx, fp.wrapping_add(4608), v97, v15);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 2]), and_r(v101, splat64(1u64 as u64))));
									v108 = i954aa980acc44301(cx, fp.wrapping_add(4608), v97, v15);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v117 = v87.wrapping_add(1u64);
										(v86, v87, v88) = (v113, v117, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v121 = ceq_r(v32, splat(1u32 as u32));
							v122 = and_r(v77, v121);
							v123 = bic_r(v77, v121);
							v124 = any(&v122);
							if v124 {
								v132 = i954aa980acc44301(cx, fp.wrapping_add(4608), v122, v15);
								v134 = shr64(v132, (1u64 as u32) % 64);
								v139 = eor_r(v134, sub64(R([vdupq_n_u32(0); 2]), and_r(v132, splat64(1u64 as u64))));
								(v145, v146, v147, v148) = (v122, 0u64, splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v149 = any(&v145);
									if v149 {
										v151 = lt64(splat64(v146 as u64), v55);
										v152 = v151;
										v153 = and_r(v145, v152);
										v154 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v156 = and_r(v151, v154);
										v157 = and_r(v145, v156);
										v158 = any(&v157);
										if v158 {
											v161 = i954aa980acc44301(cx, fp.wrapping_add(4608), v157, v15);
											v165 = bsl_w(v157, add64(v147, v161), v147);
											v166 = i954aa980acc44301(cx, fp.wrapping_add(4608), v157, v15);
											v168 = v139;
											v173 = eq64(add64(v168, v165), a3);
											v174 = and_r(v157, v173);
											v175 = bsl_w(v174, v166, v148);
											v176 = bic_r(v157, v60);
											v177 = any(&v176);
											if v177 {
												v180 = v146.wrapping_add(1u64);
												(v145, v146, v147, v148) = (v176, v180, v165, v175);
												continue 'l41;
											} else {
												v142 = v175;
												break 'b42;
											}
										} else {
											v142 = v148;
											break 'b42;
										}
									} else {
										v142 = v148;
										break 'b42;
									}
								}
							} else {
								v142 = v83;
								break 'b42;
							}
						}
						v143 = any(&v123);
						if v143 {
							'b58: {
								v184 = ceq_r(v32, splat(2u32 as u32));
								v185 = and_r(v123, v184);
								v186 = bic_r(v123, v184);
								v187 = any(&v185);
								if v187 {
									(v195, v196, v197) = (v185, 0u64, v142);
									'l57: loop {
										v198 = any(&v195);
										if v198 {
											v200 = lt64(splat64(v196 as u64), v55);
											v201 = v200;
											v202 = and_r(v195, v201);
											v203 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v205 = and_r(v200, v203);
											v206 = and_r(v195, v205);
											v207 = any(&v206);
											if v207 {
												v210 = i954aa980acc44301(cx, fp.wrapping_add(4608), v206, v15);
												v211 = v210;
												v212 = i954aa980acc44301(cx, fp.wrapping_add(4608), v206, v15);
												v216 = eq64(v211, a3);
												v217 = and_r(v206, v216);
												v218 = bsl_w(v217, v212, v197);
												v219 = bic_r(v206, v60);
												v220 = any(&v219);
												if v220 {
													v223 = v196.wrapping_add(1u64);
													(v195, v196, v197) = (v219, v223, v218);
													continue 'l57;
												} else {
													v192 = v218;
													break 'b58;
												}
											} else {
												v192 = v197;
												break 'b58;
											}
										} else {
											v192 = v197;
											break 'b58;
										}
									}
								} else {
									v192 = v142;
									break 'b58;
								}
							}
							v193 = orr_r(v60, v186);
							(v127, v128) = (v193, v192);
							break 'b38;
						} else {
							(v127, v128) = (v60, v142);
							break 'b38;
						}
					} else {
						(v127, v128) = (v60, v83);
						break 'b38;
					}
				}
				v129 = bic_r(v61, v127);
				v130 = any(&v129);
				if v130 {
					v226 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v228 = ceq_r(v226, R([vdupq_n_u32(0); 1]));
					v229 = and_r(v129, v228);
					v230 = orr_r(v127, v229);
					v231 = bic_r(v129, v230);
					v232 = any(&v231);
					if v232 {
						{ let v: R<2> = v128; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v241 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v231, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v241 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v241 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v231, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v241 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v236 = bsl_r(v231, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v236;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d9a34b3af6bb742(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v5 = lda_u32_o(a0, v0);
	(v7, v8, v9) = (v0, v5, v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let mut b = bits(&v14); let mut o = [0; 16]; if b != 0 { let a = l64(a0); let xs = words1(v8); let ys = words1(sub_r(v8, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_freeze`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dc25aeee11e7bac(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (fp as u64).wrapping_add(7168);
	v19 = (fp as u64).wrapping_add(26112);
	icdfed237f59a7203(cx, fp.wrapping_add(16384), v4, a0, v18.wrapping_sub(v19));
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	i5513f7287cf89637(cx, fp.wrapping_add(16384), v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (fp as u64).wrapping_add(7936);
	v30 = (fp as u64).wrapping_add(33792);
	i56eb558026a52ee4(cx, fp.wrapping_add(16384), v4, a0, a1, v29.wrapping_sub(v30));
	v33 = iadadb7d63f025492(cx, fp.wrapping_add(16384), v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	i5513f7287cf89637(cx, fp.wrapping_add(16384), v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	i5513f7287cf89637(cx, fp.wrapping_add(16384), v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `atom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dca1f2c3efc2d4f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v93: R<2>;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: u32;
	let mut v84: R<1>;
	v2 = k;
	v12 = 0u32;
	v13 = fla((fp as u64).wrapping_add(1280), 4);
	v15 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
	{ let p = ((fp as u64).wrapping_add(1280)) as *mut u32; let v: R<1> = v15; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v18, v19, v20, v21, v22) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((fp as u64).wrapping_add(1536), 4);
				v32 = ia04f8ccc812ebf23(cx, fp.wrapping_add(3072), v18, a0, v13, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, 0u32, v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(splat(v45 as u32), v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)) as *const u32).add(16 * r)) }]);
									v58 = 8u32.wrapping_mul(v45);
									v61 = cat_w(and_r(R([{ let r = 0usize; vshlq_u32(v57.0[r], vdupq_n_s32(-(((v58 as u32) % 32) as i32))) }]), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 1]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = iba3b2a210bf2c6f2(cx, fp.wrapping_add(4096), v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v82 = v45.wrapping_add(1u32);
									v84 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v82, v84, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v87 = iba3b2a210bf2c6f2(cx, fp.wrapping_add(4096), v28, 0u64, 0u32, v22, v21);
				v88 = bsl_w(v28, v87, v22);
				v91 = v88;
				break 'b12;
			} else {
				v91 = v22;
				break 'b12;
			}
		}
		v93 = iba3b2a210bf2c6f2(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v91, cat_w(v20, R([vdupq_n_u32(0); 1])));
		return v93;
	}
}


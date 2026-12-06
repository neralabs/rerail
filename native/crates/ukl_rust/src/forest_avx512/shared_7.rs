//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if87f9be2da38a565(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: R<1>;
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
	let mut v35: u32;
	let mut v41: R<1>;
	let mut v64: bool;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v93: u32;
	let mut v98: u32;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v333: bool;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v342: R<2>;
	let mut v344: R<1>;
	let mut v508: bool;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v736: R<1>;
	let mut v741: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: u32;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v517: R<2>;
	let mut v519: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: f32;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v371: R<1>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v376: u64;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v480: R<2>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: u32;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v413: R<1>;
	let mut v494: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: f32;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v426: R<2>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v436: R<1>;
	let mut v442: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v421: R<1>;
	let mut v445: u32;
	let mut v546: R<1>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v551: u64;
	let mut v553: R<2>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v719: R<2>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: bool;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v564: R<1>;
	let mut v568: R<1>;
	let mut v573: R<1>;
	let mut v578: R<1>;
	let mut v583: R<1>;
	let mut v587: R<1>;
	let mut v634: R<1>;
	let mut v589: R<1>;
	let mut v593: R<1>;
	let mut v598: R<1>;
	let mut v603: R<1>;
	let mut v608: R<1>;
	let mut v613: R<1>;
	let mut v618: R<1>;
	let mut v623: R<1>;
	let mut v628: R<1>;
	let mut v632: R<1>;
	let mut v733: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v684: u32;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v652: R<1>;
	let mut v665: R<2>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v675: R<1>;
	let mut v681: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v660: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	'b5: {
		v20 = k;
		v21 = (*cx.argv.add(0) as u64);
		v22 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v41 = R([vdupq_n_u32(0); 1]);
		v64 = false;
		v66 = (((v21 as u64)) as *const u32).read_unaligned();
		v68 = (((v21.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v21.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v75 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v79 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v75 >= v79)) {
				return;
			} else {
				v84 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v89 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v84 >= v89)) {
					return;
				} else {
					v93 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v98 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v93 >= v98)) {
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
	v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v104 = iota(cx.lid0);
	v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v106 = and_r(v104, splat(0xffff));
	v109 = v103.wrapping_mul(((((v105 as u16)) as u32)));
	v111 = add_r(splat(v109 as u32), v106);
	v113 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v114 = v66.checked_div(v68).unwrap_or(0);
	v115 = bsl_r(v20, { let w0 = words1(v111); let w1 = words1(splat(v114 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
	v117 = sub_r(v111, mul_r(v115, splat(v114 as u32)));
	v118 = cge_r(v111, splat(v66 as u32));
	v121 = orr_r(v118, cge_r(v117, splat(v113 as u32)));
	v122 = and_r(v20, v121);
	v123 = bic_r(v20, v122);
	v124 = any(&v123);
	if v124 {
		'b14: {
			v127 = add_r(mul_r(v117, splat(v68 as u32)), v115);
			v128 = (v70 <= 8u32);
			if ((0u32 < v70)) {
				v133 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(0u64), v117);
				v136 = v133;
				break 'b14;
			} else {
				v136 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v70)) {
				v140 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(32u64), v117);
				v143 = v140;
				break 'b17;
			} else {
				v143 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v70)) {
				v147 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(64u64), v117);
				v150 = v147;
				break 'b20;
			} else {
				v150 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v70)) {
				v154 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(96u64), v117);
				v157 = v154;
				break 'b23;
			} else {
				v157 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v70)) {
				v161 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(128u64), v117);
				v164 = v161;
				break 'b26;
			} else {
				v164 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v70)) {
				v168 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(160u64), v117);
				v171 = v168;
				break 'b29;
			} else {
				v171 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v70)) {
				v175 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(192u64), v117);
				v178 = v175;
				break 'b32;
			} else {
				v178 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v70)) {
				v182 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(224u64), v117);
				v185 = v182;
				break 'b35;
			} else {
				v185 = splat(0u32 as u32);
				break 'b35;
			}
		}
		'b38: {
			if v128 {
				v195 = bsl_r(v123, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v136, v143), v150), v157), v164), v171), v178), v185), splat(256u32 as u32)), splat(if v128 { u32::MAX } else { 0 }));
				v198 = v195;
				break 'b38;
			} else {
				v198 = splat(if v128 { u32::MAX } else { 0 });
				break 'b38;
			}
		}
		'b43: {
			v199 = v198;
			v200 = and_r(v123, v199);
			v201 = bic_r(v123, v199);
			v203 = orr_r(v136, R([{ let r = 0usize; vshlq_u32(v143.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
			v205 = orr_r(v203, R([{ let r = 0usize; vshlq_u32(v150.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
			v208 = bsl_r(v200, orr_r(v205, R([{ let r = 0usize; vshlq_u32(v157.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
			v210 = orr_r(v164, R([{ let r = 0usize; vshlq_u32(v171.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
			v212 = orr_r(v210, R([{ let r = 0usize; vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
			v215 = bsl_r(v200, orr_r(v212, R([{ let r = 0usize; vshlq_u32(v185.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
			v216 = any(&v201);
			if v216 {
				v220 = bsl_r(v201, orr_r(v136, R([{ let r = 0usize; vshlq_u32(v143.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v223 = bsl_r(v201, orr_r(v150, R([{ let r = 0usize; vshlq_u32(v157.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v226 = bsl_r(v201, orr_r(v164, R([{ let r = 0usize; vshlq_u32(v171.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v229 = bsl_r(v201, orr_r(v178, R([{ let r = 0usize; vshlq_u32(v185.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				if ((!v128)) {
					'b48: {
						if ((8u32 < v70)) {
							v256 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(256u64), v117);
							v259 = v256;
							break 'b48;
						} else {
							v259 = splat(0u32 as u32);
							break 'b48;
						}
					}
					'b57: {
						if ((9u32 < v70)) {
							v263 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(288u64), v117);
							v266 = v263;
							break 'b57;
						} else {
							v266 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b70: {
						if ((10u32 < v70)) {
							v270 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(320u64), v117);
							v273 = v270;
							break 'b70;
						} else {
							v273 = splat(0u32 as u32);
							break 'b70;
						}
					}
					'b83: {
						if ((11u32 < v70)) {
							v277 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(352u64), v117);
							v280 = v277;
							break 'b83;
						} else {
							v280 = splat(0u32 as u32);
							break 'b83;
						}
					}
					'b102: {
						if ((12u32 < v70)) {
							v284 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(384u64), v117);
							v287 = v284;
							break 'b102;
						} else {
							v287 = splat(0u32 as u32);
							break 'b102;
						}
					}
					'b122: {
						if ((13u32 < v70)) {
							v291 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(416u64), v117);
							v294 = v291;
							break 'b122;
						} else {
							v294 = splat(0u32 as u32);
							break 'b122;
						}
					}
					'b134: {
						if ((14u32 < v70)) {
							v298 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(448u64), v117);
							v301 = v298;
							break 'b134;
						} else {
							v301 = splat(0u32 as u32);
							break 'b134;
						}
					}
					'b142: {
						if ((15u32 < v70)) {
							v305 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(480u64), v117);
							v308 = v305;
							break 'b142;
						} else {
							v308 = splat(0u32 as u32);
							break 'b142;
						}
					}
					v311 = bsl_r(v201, orr_r(v259, R([{ let r = 0usize; vshlq_u32(v266.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v314 = bsl_r(v201, orr_r(v273, R([{ let r = 0usize; vshlq_u32(v280.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v317 = bsl_r(v201, orr_r(v287, R([{ let r = 0usize; vshlq_u32(v294.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v320 = bsl_r(v201, orr_r(v301, R([{ let r = 0usize; vshlq_u32(v308.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					(v233, v234, v235, v236, v237, v238, v239, v240) = (v220, v223, v226, v229, v311, v314, v317, v320);
					break 'b43;
				} else {
					(v233, v234, v235, v236, v237, v238, v239, v240) = (v220, v223, v226, v229, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b43;
				}
			} else {
				(v233, v234, v235, v236, v237, v238, v239, v240) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b43;
			}
		}
		'b50: {
			v244 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v115.0[r], v123.0[r]) }]);
			v245 = add_r(v115, splat(1u32 as u32));
			v249 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v245.0[r], v123.0[r]) }]);
			v250 = any(&v200);
			if v250 {
				(v327, v328, v329, v330, v331, v332) = (v200, v244, v41, splat(if v64 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l49: loop {
					v333 = any(&v327);
					if v333 {
						v336 = clt_r(v328, v249);
						v337 = and_r(v327, v336);
						v338 = any(&v337);
						if v338 {
							'b73: {
								v342 = mul64(cat_w(v328, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v344 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v328.0[r], v337.0[r]) }]);
								if v338 {
									if ((0u32 < v72)) {
										(v347, v348, v349, v350, v351) = (v337, v344, v41, v330, 0u32);
										'l78: loop {
											'b96: {
												v353 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v348.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v354 = and_r(v347, v353);
												v355 = orr_r(v349, v354);
												v356 = bic_r(v347, v355);
												v357 = bic_r(v356, v122);
												v358 = any(&v357);
												if v358 {
													'b105: {
														v371 = mul_r(v348, splat(2u32 as u32));
														v373 = mul64(cat_w(v371, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v375 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v357, v371), 8);
														v376 = v27.wrapping_add(8u64);
														v378 = ld_u64((0u64.wrapping_add((v376 as u64))) as *const u8, ix_on(v357, v371), 8);
														v379 = lo::<1, 2>(v375);
														v381 = lo::<1, 2>(shr64(v375, (32u64 as u32) % 64));
														v382 = and_r(v379, splat(65535u32 as u32));
														v383 = R([{ let r = 0usize; vshlq_u32(v379.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														v385 = clt_r(v382, splat(4u32 as u32));
														v386 = bic_r(v357, v385);
														v387 = bsl_r(v386, v215, v208);
														v391 = and_r(R([{ let r = 0usize; vshlq_u32(v387.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v382, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
														v393 = ceq_r(v383, splat(1u32 as u32));
														v394 = and_r(v357, v393);
														v395 = bic_r(v357, v393);
														v397 = bsl_r(v394, clt_r(v391, v381), v350);
														v398 = any(&v395);
														if v398 {
															v405 = ceq_r(v383, splat(0u32 as u32));
															v406 = and_r(v395, v405);
															v407 = bic_r(v395, v405);
															v409 = bsl_r(v406, ceq_r(v391, v381), v397);
															v410 = any(&v407);
															if v410 {
																v426 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v381, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v428 = and_r(v391, splat(0xffff));
																v429 = clt_r(v428, splat(512u32 as u32));
																v430 = v429;
																v431 = and_r(v407, v430);
																v436 = lda_u32(add64(v426, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v428.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v431);
																v442 = bsl_r(v407, and_r(v429, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v436.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v428, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v409);
																v413 = v442;
																break 'b105;
															} else {
																v413 = v409;
																break 'b105;
															}
														} else {
															v413 = v397;
															break 'b105;
														}
													}
													v414 = v413;
													v415 = bic_r(v357, v414);
													v416 = lo::<1, 2>(v378);
													v421 = bsl_r(v357, bsl_r(v415, (lo::<1, 2>(shr64(v378, (32u64 as u32) % 64))), v416), v348);
													(v401, v402) = (v421, v413);
													break 'b96;
												} else {
													(v401, v402) = (v348, v350);
													break 'b96;
												}
											}
											if v358 {
												v445 = v351.wrapping_add(1u32);
												if v358 {
													if ((v445 < v72)) {
														(v347, v348, v349, v350, v351) = (v357, v401, v355, v402, v445);
														continue 'l78;
													} else {
														(v360, v361) = (v401, v402);
														break 'b73;
													}
												} else {
													(v360, v361) = (v401, v402);
													break 'b73;
												}
											} else {
												(v360, v361) = (v401, v402);
												break 'b73;
											}
										}
									} else {
										(v360, v361) = (v344, v330);
										break 'b73;
									}
								} else {
									(v360, v361) = (v344, v330);
									break 'b73;
								}
							}
							'b88: {
								v362 = bic_r(v337, v122);
								v363 = any(&v362);
								if v363 {
									v454 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v360.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v455 = and_r(v362, v454);
									v456 = f32::from_bits(2143289344u32 as u32);
									v457 = bsl_r(v455, splat(v456.to_bits()), v331);
									v458 = bsl_r(v455, splat(v456.to_bits()), v332);
									v459 = orr_r(v329, v455);
									v460 = bic_r(v362, v459);
									v461 = bic_r(v460, v122);
									v462 = any(&v461);
									if v462 {
										v474 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v360, splat((1i64 as i32) as u32)));
										v476 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v328.0[r], v461.0[r]) }]);
										v480 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v461, v474), 8);
										v483 = ((lo::<1, 2>(v480)));
										v484 = R([{ let r = 0usize; vfmaq_f32_bits(v476.0[r], v483.0[r], v458.0[r]) }]);
										v485 = bsl_r(v461, v484, v458);
										v489 = ((lo::<1, 2>(shr64(v480, (32u64 as u32) % 64))));
										v490 = R([{ let r = 0usize; vfmaq_f32_bits(v476.0[r], v489.0[r], v457.0[r]) }]);
										v491 = bsl_r(v461, v490, v457);
										(v465, v466, v467) = (v459, v491, v485);
										break 'b88;
									} else {
										(v465, v466, v467) = (v459, v457, v458);
										break 'b88;
									}
								} else {
									(v465, v466, v467) = (v329, v331, v332);
									break 'b88;
								}
							}
							v468 = bic_r(v337, v465);
							v469 = bic_r(v468, v122);
							v470 = any(&v469);
							if v470 {
								v494 = add_r(v328, splat(1u32 as u32));
								(v327, v328, v329, v330, v331, v332) = (v469, v494, v465, v361, v466, v467);
								continue 'l49;
							} else {
								(v324, v325) = (v466, v467);
								break 'b50;
							}
						} else {
							(v324, v325) = (v331, v332);
							break 'b50;
						}
					} else {
						(v324, v325) = (v331, v332);
						break 'b50;
					}
				}
			} else {
				(v324, v325) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b50;
			}
		}
		'b61: {
			if v216 {
				(v502, v503, v504, v505, v506, v507) = (v201, v244, v41, splat(if v64 { u32::MAX } else { 0 }), v324, v325);
				'l60: loop {
					v508 = any(&v502);
					if v508 {
						v511 = clt_r(v503, v249);
						v512 = and_r(v502, v511);
						v513 = any(&v512);
						if v513 {
							'b91: {
								v517 = mul64(cat_w(v503, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v519 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v503.0[r], v512.0[r]) }]);
								if v513 {
									if ((0u32 < v72)) {
										(v522, v523, v524, v525, v526) = (v512, v519, v41, v505, 0u32);
										'l99: loop {
											'b119: {
												v528 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v523.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v529 = and_r(v522, v528);
												v530 = orr_r(v524, v529);
												v531 = bic_r(v522, v530);
												v532 = bic_r(v531, v122);
												v533 = any(&v532);
												if v533 {
													'b125: {
														v546 = mul_r(v523, splat(2u32 as u32));
														v548 = mul64(cat_w(v546, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v550 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v532, v546), 8);
														v551 = v27.wrapping_add(8u64);
														v553 = ld_u64((0u64.wrapping_add((v551 as u64))) as *const u8, ix_on(v532, v546), 8);
														v554 = lo::<1, 2>(v550);
														v556 = lo::<1, 2>(shr64(v550, (32u64 as u32) % 64));
														v557 = and_r(v554, splat(65535u32 as u32));
														v558 = R([{ let r = 0usize; vshlq_u32(v554.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														if v128 {
															v564 = R([{ let r = 0usize; vshlq_u32(v557.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
															v568 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v564, splat(0u32 as u32)), splat(1))), v233);
															v573 = orr_r(v568, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v564, splat(1u32 as u32)), splat(1))), v234));
															v578 = orr_r(v573, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v564, splat(2u32 as u32)), splat(1))), v235));
															v583 = orr_r(v578, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v564, splat(3u32 as u32)), splat(1))), v236));
															v587 = and_r(R([{ let r = 0usize; vshlq_u32(v583.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v557, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
															v634 = v587;
															break 'b125;
														} else {
															v589 = R([{ let r = 0usize; vshlq_u32(v557.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
															v593 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v589, splat(0u32 as u32)), splat(1))), v233);
															v598 = orr_r(v593, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v589, splat(1u32 as u32)), splat(1))), v234));
															v603 = orr_r(v598, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v589, splat(2u32 as u32)), splat(1))), v235));
															v608 = orr_r(v603, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v589, splat(3u32 as u32)), splat(1))), v236));
															v613 = orr_r(v608, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v589, splat(4u32 as u32)), splat(1))), v237));
															v618 = orr_r(v613, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v589, splat(5u32 as u32)), splat(1))), v238));
															v623 = orr_r(v618, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v589, splat(6u32 as u32)), splat(1))), v239));
															v628 = orr_r(v623, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v589, splat(7u32 as u32)), splat(1))), v240));
															v632 = and_r(R([{ let r = 0usize; vshlq_u32(v628.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v557, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
															v634 = v632;
															break 'b125;
														}
													}
													'b137: {
														v636 = ceq_r(v558, splat(1u32 as u32));
														v637 = and_r(v532, v636);
														v638 = bic_r(v532, v636);
														v640 = bsl_r(v637, clt_r(v634, v556), v525);
														v641 = any(&v638);
														if v641 {
															v644 = ceq_r(v558, splat(0u32 as u32));
															v645 = and_r(v638, v644);
															v646 = bic_r(v638, v644);
															v648 = bsl_r(v645, ceq_r(v634, v556), v640);
															v649 = any(&v646);
															if v649 {
																v665 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v556, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v667 = and_r(v634, splat(0xffff));
																v668 = clt_r(v667, splat(512u32 as u32));
																v669 = v668;
																v670 = and_r(v646, v669);
																v675 = lda_u32(add64(v665, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v667.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v670);
																v681 = bsl_r(v646, and_r(v668, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v675.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v667, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v648);
																v652 = v681;
																break 'b137;
															} else {
																v652 = v648;
																break 'b137;
															}
														} else {
															v652 = v640;
															break 'b137;
														}
													}
													v653 = v652;
													v654 = bic_r(v532, v653);
													v655 = lo::<1, 2>(v553);
													v660 = bsl_r(v532, bsl_r(v654, (lo::<1, 2>(shr64(v553, (32u64 as u32) % 64))), v655), v523);
													(v561, v562) = (v660, v652);
													break 'b119;
												} else {
													(v561, v562) = (v523, v525);
													break 'b119;
												}
											}
											if v533 {
												v684 = v526.wrapping_add(1u32);
												if v533 {
													if ((v684 < v72)) {
														(v522, v523, v524, v525, v526) = (v532, v561, v530, v562, v684);
														continue 'l99;
													} else {
														(v535, v536) = (v561, v562);
														break 'b91;
													}
												} else {
													(v535, v536) = (v561, v562);
													break 'b91;
												}
											} else {
												(v535, v536) = (v561, v562);
												break 'b91;
											}
										}
									} else {
										(v535, v536) = (v519, v505);
										break 'b91;
									}
								} else {
									(v535, v536) = (v519, v505);
									break 'b91;
								}
							}
							'b112: {
								v537 = bic_r(v512, v122);
								v538 = any(&v537);
								if v538 {
									v693 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v535.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v694 = and_r(v537, v693);
									v695 = f32::from_bits(2143289344u32 as u32);
									v696 = bsl_r(v694, splat(v695.to_bits()), v506);
									v697 = bsl_r(v694, splat(v695.to_bits()), v507);
									v698 = orr_r(v504, v694);
									v699 = bic_r(v537, v698);
									v700 = bic_r(v699, v122);
									v701 = any(&v700);
									if v701 {
										v713 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v535, splat((1i64 as i32) as u32)));
										v715 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v503.0[r], v700.0[r]) }]);
										v719 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v700, v713), 8);
										v722 = ((lo::<1, 2>(v719)));
										v723 = R([{ let r = 0usize; vfmaq_f32_bits(v715.0[r], v722.0[r], v697.0[r]) }]);
										v724 = bsl_r(v700, v723, v697);
										v728 = ((lo::<1, 2>(shr64(v719, (32u64 as u32) % 64))));
										v729 = R([{ let r = 0usize; vfmaq_f32_bits(v715.0[r], v728.0[r], v696.0[r]) }]);
										v730 = bsl_r(v700, v729, v696);
										(v704, v705, v706) = (v698, v730, v724);
										break 'b112;
									} else {
										(v704, v705, v706) = (v698, v696, v697);
										break 'b112;
									}
								} else {
									(v704, v705, v706) = (v504, v506, v507);
									break 'b112;
								}
							}
							v707 = bic_r(v512, v704);
							v708 = bic_r(v707, v122);
							v709 = any(&v708);
							if v709 {
								v733 = add_r(v503, splat(1u32 as u32));
								(v502, v503, v504, v505, v506, v507) = (v708, v733, v704, v536, v705, v706);
								continue 'l60;
							} else {
								(v499, v500) = (v706, v705);
								break 'b61;
							}
						} else {
							(v499, v500) = (v507, v506);
							break 'b61;
						}
					} else {
						(v499, v500) = (v507, v506);
						break 'b61;
					}
				}
			} else {
				(v499, v500) = (v325, v324);
				break 'b61;
			}
		}
		if v124 {
			v736 = mul_r(splat(2u32 as u32), v127);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v499, v736, v123); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v741 = add_r(v736, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v500, v741, v123); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `scanFlatTreesKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifca8701f5cf63748(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v80: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u32).read_unaligned();
		v14 = (((v1 as u64)) as *const u32).read_unaligned();
		if ((v3 != 0)) {
			v17 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v21 = (((v3.wrapping_add((((v4 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 >= v21)) {
				return;
			} else {
				v26 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v31 = (((v3.wrapping_add((((v4.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v26 >= v31)) {
					return;
				} else {
					v35 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v40 = (((v3.wrapping_add((((v4.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 >= v40)) {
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
	v45 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v0, v47);
	v49 = any(&v48);
	if v49 {
		if v49 {
			if ((0u32 < v14)) {
				(v53, v54, v55, v56) = (0u32, 0u32, 0u32, 0u32);
				'l16: loop {
					v59 = v2.wrapping_add((((v53 as u64)).wrapping_mul(32u64)));
					(((v59 as u64)) as *mut u32).write_unaligned(v54);
					(((v59.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v55);
					(((v59.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v56);
					v66 = (((v59.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v67 = v54.wrapping_add(v66);
					v69 = (((v59.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v70 = v55.wrapping_add(v69);
					v72 = (((v59.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v73 = v56.wrapping_add(v72);
					if v49 {
						v80 = v53.wrapping_add(1u32);
						if v49 {
							if ((v80 < v14)) {
								(v53, v54, v55, v56) = (v80, v67, v70, v73);
								continue 'l16;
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


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
pub(super) unsafe fn icdc794e94bd56411(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: R<2>;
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
	let mut v41: R<2>;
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
	let mut v104: R<2>;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v93: u32;
	let mut v98: u32;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v333: bool;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v342: R<4>;
	let mut v344: R<2>;
	let mut v508: bool;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v736: R<2>;
	let mut v741: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: u32;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v517: R<4>;
	let mut v519: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: f32;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v371: R<2>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v376: u64;
	let mut v378: R<4>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v480: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: u32;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v413: R<2>;
	let mut v494: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: bool;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: f32;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v426: R<4>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v436: R<2>;
	let mut v442: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v421: R<2>;
	let mut v445: u32;
	let mut v546: R<2>;
	let mut v548: R<4>;
	let mut v550: R<4>;
	let mut v551: u64;
	let mut v553: R<4>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v719: R<4>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: bool;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v564: R<2>;
	let mut v568: R<2>;
	let mut v573: R<2>;
	let mut v578: R<2>;
	let mut v583: R<2>;
	let mut v587: R<2>;
	let mut v634: R<2>;
	let mut v589: R<2>;
	let mut v593: R<2>;
	let mut v598: R<2>;
	let mut v603: R<2>;
	let mut v608: R<2>;
	let mut v613: R<2>;
	let mut v618: R<2>;
	let mut v623: R<2>;
	let mut v628: R<2>;
	let mut v632: R<2>;
	let mut v733: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v684: u32;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v652: R<2>;
	let mut v665: R<4>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v675: R<2>;
	let mut v681: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v660: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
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
		v41 = R([vdupq_n_u32(0); 2]);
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
	v115 = bsl_r(v20, { let w0 = words2(v111); let w1 = words2(splat(v114 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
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
				v133 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v123[0], v123[1], v22.wrapping_add(0u64), v117[0], v117[1]);
				v136 = v133;
				break 'b14;
			} else {
				v136 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v70)) {
				v140 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v123[0], v123[1], v22.wrapping_add(32u64), v117[0], v117[1]);
				v143 = v140;
				break 'b17;
			} else {
				v143 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v70)) {
				v147 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v123[0], v123[1], v22.wrapping_add(64u64), v117[0], v117[1]);
				v150 = v147;
				break 'b20;
			} else {
				v150 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v70)) {
				v154 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v123[0], v123[1], v22.wrapping_add(96u64), v117[0], v117[1]);
				v157 = v154;
				break 'b23;
			} else {
				v157 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v70)) {
				v161 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v123[0], v123[1], v22.wrapping_add(128u64), v117[0], v117[1]);
				v164 = v161;
				break 'b26;
			} else {
				v164 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v70)) {
				v168 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v123[0], v123[1], v22.wrapping_add(160u64), v117[0], v117[1]);
				v171 = v168;
				break 'b29;
			} else {
				v171 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v70)) {
				v175 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v123[0], v123[1], v22.wrapping_add(192u64), v117[0], v117[1]);
				v178 = v175;
				break 'b32;
			} else {
				v178 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v70)) {
				v182 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v123[0], v123[1], v22.wrapping_add(224u64), v117[0], v117[1]);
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
			v203 = orr_r(v136, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v143.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v205 = orr_r(v203, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v150.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v208 = bsl_r(v200, orr_r(v205, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v157.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v210 = orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v212 = orr_r(v210, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v215 = bsl_r(v200, orr_r(v212, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v185.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v216 = any(&v201);
			if v216 {
				v220 = bsl_r(v201, orr_r(v136, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v143.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v223 = bsl_r(v201, orr_r(v150, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v157.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v226 = bsl_r(v201, orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v229 = bsl_r(v201, orr_r(v178, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v185.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				if ((!v128)) {
					'b48: {
						if ((8u32 < v70)) {
							v256 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v201[0], v201[1], v22.wrapping_add(256u64), v117[0], v117[1]);
							v259 = v256;
							break 'b48;
						} else {
							v259 = splat(0u32 as u32);
							break 'b48;
						}
					}
					'b57: {
						if ((9u32 < v70)) {
							v263 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v201[0], v201[1], v22.wrapping_add(288u64), v117[0], v117[1]);
							v266 = v263;
							break 'b57;
						} else {
							v266 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b70: {
						if ((10u32 < v70)) {
							v270 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v201[0], v201[1], v22.wrapping_add(320u64), v117[0], v117[1]);
							v273 = v270;
							break 'b70;
						} else {
							v273 = splat(0u32 as u32);
							break 'b70;
						}
					}
					'b83: {
						if ((11u32 < v70)) {
							v277 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v201[0], v201[1], v22.wrapping_add(352u64), v117[0], v117[1]);
							v280 = v277;
							break 'b83;
						} else {
							v280 = splat(0u32 as u32);
							break 'b83;
						}
					}
					'b102: {
						if ((12u32 < v70)) {
							v284 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v201[0], v201[1], v22.wrapping_add(384u64), v117[0], v117[1]);
							v287 = v284;
							break 'b102;
						} else {
							v287 = splat(0u32 as u32);
							break 'b102;
						}
					}
					'b122: {
						if ((13u32 < v70)) {
							v291 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v201[0], v201[1], v22.wrapping_add(416u64), v117[0], v117[1]);
							v294 = v291;
							break 'b122;
						} else {
							v294 = splat(0u32 as u32);
							break 'b122;
						}
					}
					'b134: {
						if ((14u32 < v70)) {
							v298 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v201[0], v201[1], v22.wrapping_add(448u64), v117[0], v117[1]);
							v301 = v298;
							break 'b134;
						} else {
							v301 = splat(0u32 as u32);
							break 'b134;
						}
					}
					'b142: {
						if ((15u32 < v70)) {
							v305 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v201[0], v201[1], v22.wrapping_add(480u64), v117[0], v117[1]);
							v308 = v305;
							break 'b142;
						} else {
							v308 = splat(0u32 as u32);
							break 'b142;
						}
					}
					v311 = bsl_r(v201, orr_r(v259, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v266.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v314 = bsl_r(v201, orr_r(v273, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v280.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v317 = bsl_r(v201, orr_r(v287, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v294.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v320 = bsl_r(v201, orr_r(v301, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v308.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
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
			v244 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v123, v115), 4);
			v245 = add_r(v115, splat(1u32 as u32));
			v249 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v123, v245), 4);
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
								v342 = mul64(cat_w(v328, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v344 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v337, v328), 4);
								if v338 {
									if ((0u32 < v72)) {
										(v347, v348, v349, v350, v351) = (v337, v344, v41, v330, 0u32);
										'l78: loop {
											'b96: {
												v353 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v348.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v354 = and_r(v347, v353);
												v355 = orr_r(v349, v354);
												v356 = bic_r(v347, v355);
												v357 = bic_r(v356, v122);
												v358 = any(&v357);
												if v358 {
													'b105: {
														v371 = mul_r(v348, splat(2u32 as u32));
														v373 = mul64(cat_w(v371, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v375 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v357, v371), 8);
														v376 = v27.wrapping_add(8u64);
														v378 = ld_u64((0u64.wrapping_add((v376 as u64))) as *const u8, ix_on(v357, v371), 8);
														v379 = lo::<2, 4>(v375);
														v381 = lo::<2, 4>(shr64(v375, (32u64 as u32) % 64));
														v382 = and_r(v379, splat(65535u32 as u32));
														v383 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v379.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v385 = clt_r(v382, splat(4u32 as u32));
														v386 = bic_r(v357, v385);
														v387 = bsl_r(v386, v215, v208);
														v391 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v387.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v382, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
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
																v426 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v381, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v428 = and_r(v391, splat(0xffff));
																v429 = clt_r(v428, splat(512u32 as u32));
																v430 = v429;
																v431 = and_r(v407, v430);
																v436 = lda_u32(add64(v426, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v428.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v431);
																v442 = bsl_r(v407, and_r(v429, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v436.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v428, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v409);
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
													v416 = lo::<2, 4>(v378);
													v421 = bsl_r(v357, bsl_r(v415, (lo::<2, 4>(shr64(v378, (32u64 as u32) % 64))), v416), v348);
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
									v454 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v360.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v455 = and_r(v362, v454);
									v456 = f32::from_bits(2143289344u32 as u32);
									v457 = bsl_r(v455, splat(v456.to_bits()), v331);
									v458 = bsl_r(v455, splat(v456.to_bits()), v332);
									v459 = orr_r(v329, v455);
									v460 = bic_r(v362, v459);
									v461 = bic_r(v460, v122);
									v462 = any(&v461);
									if v462 {
										v474 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v360, splat((1i64 as i32) as u32)));
										v476 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v461, v328), 4);
										v480 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v461, v474), 8);
										v483 = ((lo::<2, 4>(v480)));
										v484 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v476.0[r], v483.0[r], v458.0[r]); r += 1; } R(_o) };
										v485 = bsl_r(v461, v484, v458);
										v489 = ((lo::<2, 4>(shr64(v480, (32u64 as u32) % 64))));
										v490 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v476.0[r], v489.0[r], v457.0[r]); r += 1; } R(_o) };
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
								v517 = mul64(cat_w(v503, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v519 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v512, v503), 4);
								if v513 {
									if ((0u32 < v72)) {
										(v522, v523, v524, v525, v526) = (v512, v519, v41, v505, 0u32);
										'l99: loop {
											'b119: {
												v528 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v523.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v529 = and_r(v522, v528);
												v530 = orr_r(v524, v529);
												v531 = bic_r(v522, v530);
												v532 = bic_r(v531, v122);
												v533 = any(&v532);
												if v533 {
													'b125: {
														v546 = mul_r(v523, splat(2u32 as u32));
														v548 = mul64(cat_w(v546, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v550 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v532, v546), 8);
														v551 = v27.wrapping_add(8u64);
														v553 = ld_u64((0u64.wrapping_add((v551 as u64))) as *const u8, ix_on(v532, v546), 8);
														v554 = lo::<2, 4>(v550);
														v556 = lo::<2, 4>(shr64(v550, (32u64 as u32) % 64));
														v557 = and_r(v554, splat(65535u32 as u32));
														v558 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v554.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v128 {
															v564 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v557.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v568 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v564, splat(0u32 as u32)), splat(1))), v233);
															v573 = orr_r(v568, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v564, splat(1u32 as u32)), splat(1))), v234));
															v578 = orr_r(v573, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v564, splat(2u32 as u32)), splat(1))), v235));
															v583 = orr_r(v578, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v564, splat(3u32 as u32)), splat(1))), v236));
															v587 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v583.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v557, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v634 = v587;
															break 'b125;
														} else {
															v589 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v557.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v593 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(0u32 as u32)), splat(1))), v233);
															v598 = orr_r(v593, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(1u32 as u32)), splat(1))), v234));
															v603 = orr_r(v598, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(2u32 as u32)), splat(1))), v235));
															v608 = orr_r(v603, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(3u32 as u32)), splat(1))), v236));
															v613 = orr_r(v608, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(4u32 as u32)), splat(1))), v237));
															v618 = orr_r(v613, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(5u32 as u32)), splat(1))), v238));
															v623 = orr_r(v618, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(6u32 as u32)), splat(1))), v239));
															v628 = orr_r(v623, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(7u32 as u32)), splat(1))), v240));
															v632 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v628.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v557, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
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
																v665 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v556, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v667 = and_r(v634, splat(0xffff));
																v668 = clt_r(v667, splat(512u32 as u32));
																v669 = v668;
																v670 = and_r(v646, v669);
																v675 = lda_u32(add64(v665, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v667.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v670);
																v681 = bsl_r(v646, and_r(v668, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v675.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v667, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v648);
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
													v655 = lo::<2, 4>(v553);
													v660 = bsl_r(v532, bsl_r(v654, (lo::<2, 4>(shr64(v553, (32u64 as u32) % 64))), v655), v523);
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
									v693 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v535.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v694 = and_r(v537, v693);
									v695 = f32::from_bits(2143289344u32 as u32);
									v696 = bsl_r(v694, splat(v695.to_bits()), v506);
									v697 = bsl_r(v694, splat(v695.to_bits()), v507);
									v698 = orr_r(v504, v694);
									v699 = bic_r(v537, v698);
									v700 = bic_r(v699, v122);
									v701 = any(&v700);
									if v701 {
										v713 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v535, splat((1i64 as i32) as u32)));
										v715 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v700, v503), 4);
										v719 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v700, v713), 8);
										v722 = ((lo::<2, 4>(v719)));
										v723 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v715.0[r], v722.0[r], v697.0[r]); r += 1; } R(_o) };
										v724 = bsl_r(v700, v723, v697);
										v728 = ((lo::<2, 4>(shr64(v719, (32u64 as u32) % 64))));
										v729 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v715.0[r], v728.0[r], v696.0[r]); r += 1; } R(_o) };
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
			{ let i = words2(v736); stj_u32(v123, v499, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v741 = add_r(v736, splat(1u32 as u32));
			{ let i = words2(v741); stj_u32(v123, v500, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictForest1LaneKernel`'s chunk of some lanes.
pub(super) unsafe fn id2d59efa75775306(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v17: R<2>;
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
	let mut v29: u32;
	let mut v35: R<2>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v90: u32;
	let mut v95: u32;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v122: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v170: u64;
	let mut v172: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v449: bool;
	let mut v441: bool;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v458: R<4>;
	let mut v460: R<2>;
	let mut v624: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v863: R<2>;
	let mut v868: R<2>;
	let mut v198: u64;
	let mut v200: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: u32;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v633: R<4>;
	let mut v635: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: f32;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v212: u64;
	let mut v214: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v487: R<2>;
	let mut v489: R<4>;
	let mut v491: R<4>;
	let mut v492: u64;
	let mut v494: R<4>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v590: R<2>;
	let mut v592: R<2>;
	let mut v596: R<4>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: u32;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v529: R<2>;
	let mut v610: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: f32;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v542: R<4>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v552: R<2>;
	let mut v558: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v537: R<2>;
	let mut v561: u32;
	let mut v662: R<2>;
	let mut v664: R<4>;
	let mut v666: R<4>;
	let mut v667: u64;
	let mut v669: R<4>;
	let mut v670: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v840: R<2>;
	let mut v842: R<2>;
	let mut v846: R<4>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v680: R<2>;
	let mut v684: R<2>;
	let mut v689: R<2>;
	let mut v694: R<2>;
	let mut v699: R<2>;
	let mut v703: R<2>;
	let mut v706: R<2>;
	let mut v860: R<2>;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v713: bool;
	let mut v715: R<2>;
	let mut v719: R<2>;
	let mut v724: R<2>;
	let mut v729: R<2>;
	let mut v734: R<2>;
	let mut v739: R<2>;
	let mut v744: R<2>;
	let mut v749: R<2>;
	let mut v754: R<2>;
	let mut v758: R<2>;
	let mut v763: R<4>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v811: u32;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v779: R<2>;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v792: R<4>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v802: R<2>;
	let mut v808: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v787: R<2>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v317: u64;
	let mut v319: u32;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v331: u64;
	let mut v333: u32;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v359: u64;
	let mut v361: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v367: R<2>;
	let mut v373: u64;
	let mut v375: u32;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v401: u64;
	let mut v403: u32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v409: R<2>;
	let mut v415: u64;
	let mut v417: u32;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	'b5: {
		v17 = k;
		v18 = (*cx.argv.add(0) as u64);
		v19 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v35 = R([vdupq_n_u32(0); 2]);
		v59 = false;
		v61 = (((v18 as u64)) as *const u32).read_unaligned();
		v63 = (((v18.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v18.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v28 != 0)) {
			v72 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v76 = (((v28.wrapping_add((((v29 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v72 >= v76)) {
				return;
			} else {
				v81 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v86 = (((v28.wrapping_add((((v29.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v81 >= v86)) {
					return;
				} else {
					v90 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v95 = (((v28.wrapping_add((((v29.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v90 >= v95)) {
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
	v100 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v101 = iota(cx.lid0);
	v102 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v103 = and_r(v101, splat(0xffff));
	v106 = v100.wrapping_mul(((((v102 as u16)) as u32)));
	v108 = add_r(splat(v106 as u32), v103);
	v110 = cge_r(v108, splat(v61 as u32));
	v111 = and_r(v17, v110);
	v112 = bic_r(v17, v111);
	v113 = any(&v112);
	if v113 {
		'b16: {
			v115 = v61.checked_div(v63).unwrap_or(0);
			v116 = bsl_r(v112, { let w0 = words2(v108); let w1 = words2(splat(v115 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			v118 = sub_r(v108, mul_r(v116, splat(v115 as u32)));
			v120 = add_r(mul_r(v118, splat(v63 as u32)), v116);
			v121 = (v65 <= 8u32);
			v122 = (v65 <= 16u32);
			if v122 {
				'b17: {
					if ((0u32 < v65)) {
						v156 = v19.wrapping_add((((0u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v158 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v160 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v112[0], v112[1], v156, ((v158 as u16)), v118[0], v118[1]);
						v161 = v160;
						v164 = v161;
						break 'b17;
					} else {
						v164 = splat(0u32 as u32);
						break 'b17;
					}
				}
				'b24: {
					if ((1u32 < v65)) {
						v170 = v19.wrapping_add((((1u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v172 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v174 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v112[0], v112[1], v170, ((v172 as u16)), v118[0], v118[1]);
						v175 = v174;
						v178 = v175;
						break 'b24;
					} else {
						v178 = splat(0u32 as u32);
						break 'b24;
					}
				}
				'b35: {
					if ((2u32 < v65)) {
						v184 = v19.wrapping_add((((2u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v186 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v188 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v112[0], v112[1], v184, ((v186 as u16)), v118[0], v118[1]);
						v189 = v188;
						v192 = v189;
						break 'b35;
					} else {
						v192 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b49: {
					if ((3u32 < v65)) {
						v198 = v19.wrapping_add((((3u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v200 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v202 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v112[0], v112[1], v198, ((v200 as u16)), v118[0], v118[1]);
						v203 = v202;
						v206 = v203;
						break 'b49;
					} else {
						v206 = splat(0u32 as u32);
						break 'b49;
					}
				}
				'b65: {
					if ((4u32 < v65)) {
						v212 = v19.wrapping_add((((4u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v214 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v216 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v112[0], v112[1], v212, ((v214 as u16)), v118[0], v118[1]);
						v217 = v216;
						v220 = v217;
						break 'b65;
					} else {
						v220 = splat(0u32 as u32);
						break 'b65;
					}
				}
				'b86: {
					if ((5u32 < v65)) {
						v226 = v19.wrapping_add((((5u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v228 = (((v20.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v230 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v112[0], v112[1], v226, ((v228 as u16)), v118[0], v118[1]);
						v231 = v230;
						v234 = v231;
						break 'b86;
					} else {
						v234 = splat(0u32 as u32);
						break 'b86;
					}
				}
				'b103: {
					if ((6u32 < v65)) {
						v240 = v19.wrapping_add((((6u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v242 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v244 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v112[0], v112[1], v240, ((v242 as u16)), v118[0], v118[1]);
						v245 = v244;
						v248 = v245;
						break 'b103;
					} else {
						v248 = splat(0u32 as u32);
						break 'b103;
					}
				}
				'b115: {
					if ((7u32 < v65)) {
						v254 = v19.wrapping_add((((7u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v256 = (((v20.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v258 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v112[0], v112[1], v254, ((v256 as u16)), v118[0], v118[1]);
						v259 = v258;
						v262 = v259;
						break 'b115;
					} else {
						v262 = splat(0u32 as u32);
						break 'b115;
					}
				}
				'b118: {
					if v121 {
						v272 = bsl_r(v112, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v164, v178), v192), v206), v220), v234), v248), v262), splat(256u32 as u32)), splat(if v121 { u32::MAX } else { 0 }));
						v275 = v272;
						break 'b118;
					} else {
						v275 = splat(if v121 { u32::MAX } else { 0 });
						break 'b118;
					}
				}
				v276 = v275;
				v277 = and_r(v112, v276);
				v278 = bic_r(v112, v276);
				v279 = bsl_r(v277, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v281 = orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v283 = orr_r(v281, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v286 = bsl_r(v277, orr_r(v283, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v206.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v288 = orr_r(v220, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v234.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v290 = orr_r(v288, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v293 = bsl_r(v277, orr_r(v290, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v262.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v294 = any(&v278);
				if v294 {
					v298 = bsl_r(v278, orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v301 = bsl_r(v278, orr_r(v192, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v206.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v304 = bsl_r(v278, orr_r(v220, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v307 = bsl_r(v278, orr_r(v248, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					if ((!v121)) {
						'b125: {
							if ((8u32 < v65)) {
								v317 = v19.wrapping_add((((8u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v319 = (((v20.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v321 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v278[0], v278[1], v317, ((v319 as u16)), v118[0], v118[1]);
								v322 = v321;
								v325 = v322;
								break 'b125;
							} else {
								v325 = splat(0u32 as u32);
								break 'b125;
							}
						}
						'b128: {
							if ((9u32 < v65)) {
								v331 = v19.wrapping_add((((9u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v333 = (((v20.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v335 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v278[0], v278[1], v331, ((v333 as u16)), v118[0], v118[1]);
								v336 = v335;
								v339 = v336;
								break 'b128;
							} else {
								v339 = splat(0u32 as u32);
								break 'b128;
							}
						}
						'b131: {
							if ((10u32 < v65)) {
								v345 = v19.wrapping_add((((10u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v347 = (((v20.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v349 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v278[0], v278[1], v345, ((v347 as u16)), v118[0], v118[1]);
								v350 = v349;
								v353 = v350;
								break 'b131;
							} else {
								v353 = splat(0u32 as u32);
								break 'b131;
							}
						}
						'b134: {
							if ((11u32 < v65)) {
								v359 = v19.wrapping_add((((11u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v361 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v363 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v278[0], v278[1], v359, ((v361 as u16)), v118[0], v118[1]);
								v364 = v363;
								v367 = v364;
								break 'b134;
							} else {
								v367 = splat(0u32 as u32);
								break 'b134;
							}
						}
						'b137: {
							if ((12u32 < v65)) {
								v373 = v19.wrapping_add((((12u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v375 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v377 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v278[0], v278[1], v373, ((v375 as u16)), v118[0], v118[1]);
								v378 = v377;
								v381 = v378;
								break 'b137;
							} else {
								v381 = splat(0u32 as u32);
								break 'b137;
							}
						}
						'b140: {
							if ((13u32 < v65)) {
								v387 = v19.wrapping_add((((13u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v389 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v391 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v278[0], v278[1], v387, ((v389 as u16)), v118[0], v118[1]);
								v392 = v391;
								v395 = v392;
								break 'b140;
							} else {
								v395 = splat(0u32 as u32);
								break 'b140;
							}
						}
						'b143: {
							if ((14u32 < v65)) {
								v401 = v19.wrapping_add((((14u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v403 = (((v20.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v405 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v278[0], v278[1], v401, ((v403 as u16)), v118[0], v118[1]);
								v406 = v405;
								v409 = v406;
								break 'b143;
							} else {
								v409 = splat(0u32 as u32);
								break 'b143;
							}
						}
						'b146: {
							if ((15u32 < v65)) {
								v415 = v19.wrapping_add((((15u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v417 = (((v20.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v419 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v278[0], v278[1], v415, ((v417 as u16)), v118[0], v118[1]);
								v420 = v419;
								v423 = v420;
								break 'b146;
							} else {
								v423 = splat(0u32 as u32);
								break 'b146;
							}
						}
						v426 = bsl_r(v278, orr_r(v325, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v339.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v429 = bsl_r(v278, orr_r(v353, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v367.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v432 = bsl_r(v278, orr_r(v381, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v395.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v435 = bsl_r(v278, orr_r(v409, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v423.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, v298, v301, v304, v307, v426, v429, v432, v435);
						break 'b16;
					} else {
						(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, v298, v301, v304, v307, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b16;
					}
				} else {
					(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b16;
				}
			} else {
				(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b16;
			}
		}
		'b23: {
			v142 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v112, v116), 4);
			v143 = add_r(v116, splat(1u32 as u32));
			v147 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v112, v143), 4);
			v148 = v128;
			v149 = and_r(v112, v148);
			v150 = bic_r(v112, v148);
			v151 = any(&v149);
			if v151 {
				(v443, v444, v445, v446, v447, v448) = (v149, v142, v35, splat(if v59 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l22: loop {
					v449 = any(&v443);
					if v449 {
						v452 = clt_r(v444, v147);
						v453 = and_r(v443, v452);
						v454 = any(&v453);
						if v454 {
							'b46: {
								v458 = mul64(cat_w(v444, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v460 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v453, v444), 4);
								if v454 {
									if ((0u32 < v67)) {
										(v463, v464, v465, v466, v467) = (v453, v460, v35, v446, 0u32);
										'l50: loop {
											'b68: {
												v469 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v464.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v470 = and_r(v463, v469);
												v471 = orr_r(v465, v470);
												v472 = bic_r(v463, v471);
												v473 = bic_r(v472, v111);
												v474 = any(&v473);
												if v474 {
													'b78: {
														v487 = mul_r(v464, splat(2u32 as u32));
														v489 = mul64(cat_w(v487, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v491 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v473, v487), 8);
														v492 = v21.wrapping_add(8u64);
														v494 = ld_u64((0u64.wrapping_add((v492 as u64))) as *const u8, ix_on(v473, v487), 8);
														v495 = lo::<2, 4>(v491);
														v497 = lo::<2, 4>(shr64(v491, (32u64 as u32) % 64));
														v498 = and_r(v495, splat(65535u32 as u32));
														v499 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v495.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v501 = clt_r(v498, splat(4u32 as u32));
														v502 = bic_r(v473, v501);
														v503 = bsl_r(v502, v130, v129);
														v507 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v503.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v498, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v509 = ceq_r(v499, splat(1u32 as u32));
														v510 = and_r(v473, v509);
														v511 = bic_r(v473, v509);
														v513 = bsl_r(v510, clt_r(v507, v497), v466);
														v514 = any(&v511);
														if v514 {
															v521 = ceq_r(v499, splat(0u32 as u32));
															v522 = and_r(v511, v521);
															v523 = bic_r(v511, v521);
															v525 = bsl_r(v522, ceq_r(v507, v497), v513);
															v526 = any(&v523);
															if v526 {
																v542 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v497, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v544 = and_r(v507, splat(0xffff));
																v545 = clt_r(v544, splat(512u32 as u32));
																v546 = v545;
																v547 = and_r(v523, v546);
																v552 = lda_u32(add64(v542, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v544.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v547);
																v558 = bsl_r(v523, and_r(v545, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v552.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v544, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v525);
																v529 = v558;
																break 'b78;
															} else {
																v529 = v525;
																break 'b78;
															}
														} else {
															v529 = v513;
															break 'b78;
														}
													}
													v530 = v529;
													v531 = bic_r(v473, v530);
													v532 = lo::<2, 4>(v494);
													v537 = bsl_r(v473, bsl_r(v531, (lo::<2, 4>(shr64(v494, (32u64 as u32) % 64))), v532), v464);
													(v517, v518) = (v537, v529);
													break 'b68;
												} else {
													(v517, v518) = (v464, v466);
													break 'b68;
												}
											}
											if v474 {
												v561 = v467.wrapping_add(1u32);
												if v474 {
													if ((v561 < v67)) {
														(v463, v464, v465, v466, v467) = (v473, v517, v471, v518, v561);
														continue 'l50;
													} else {
														(v476, v477) = (v517, v518);
														break 'b46;
													}
												} else {
													(v476, v477) = (v517, v518);
													break 'b46;
												}
											} else {
												(v476, v477) = (v517, v518);
												break 'b46;
											}
										}
									} else {
										(v476, v477) = (v460, v446);
										break 'b46;
									}
								} else {
									(v476, v477) = (v460, v446);
									break 'b46;
								}
							}
							'b61: {
								v478 = bic_r(v453, v111);
								v479 = any(&v478);
								if v479 {
									v570 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v476.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v571 = and_r(v478, v570);
									v572 = f32::from_bits(2143289344u32 as u32);
									v573 = bsl_r(v571, splat(v572.to_bits()), v447);
									v574 = bsl_r(v571, splat(v572.to_bits()), v448);
									v575 = orr_r(v445, v571);
									v576 = bic_r(v478, v575);
									v577 = bic_r(v576, v111);
									v578 = any(&v577);
									if v578 {
										v590 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v476, splat((1i64 as i32) as u32)));
										v592 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v577, v444), 4);
										v596 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v577, v590), 8);
										v599 = ((lo::<2, 4>(v596)));
										v600 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v592.0[r], v599.0[r], v574.0[r]); r += 1; } R(_o) };
										v601 = bsl_r(v577, v600, v574);
										v605 = ((lo::<2, 4>(shr64(v596, (32u64 as u32) % 64))));
										v606 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v592.0[r], v605.0[r], v573.0[r]); r += 1; } R(_o) };
										v607 = bsl_r(v577, v606, v573);
										(v581, v582, v583) = (v575, v607, v601);
										break 'b61;
									} else {
										(v581, v582, v583) = (v575, v573, v574);
										break 'b61;
									}
								} else {
									(v581, v582, v583) = (v445, v447, v448);
									break 'b61;
								}
							}
							v584 = bic_r(v453, v581);
							v585 = bic_r(v584, v111);
							v586 = any(&v585);
							if v586 {
								v610 = add_r(v444, splat(1u32 as u32));
								(v443, v444, v445, v446, v447, v448) = (v585, v610, v581, v477, v582, v583);
								continue 'l22;
							} else {
								(v439, v440) = (v582, v583);
								break 'b23;
							}
						} else {
							(v439, v440) = (v447, v448);
							break 'b23;
						}
					} else {
						(v439, v440) = (v447, v448);
						break 'b23;
					}
				}
			} else {
				(v439, v440) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b23;
			}
		}
		'b34: {
			v441 = any(&v150);
			if v441 {
				(v618, v619, v620, v621, v622, v623) = (v150, v142, v35, splat(if v59 { u32::MAX } else { 0 }), v439, v440);
				'l33: loop {
					v624 = any(&v618);
					if v624 {
						v627 = clt_r(v619, v147);
						v628 = and_r(v618, v627);
						v629 = any(&v628);
						if v629 {
							'b64: {
								v633 = mul64(cat_w(v619, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v635 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v628, v619), 4);
								if v629 {
									if ((0u32 < v67)) {
										(v638, v639, v640, v641, v642) = (v628, v635, v35, v621, 0u32);
										'l71: loop {
											'b91: {
												v644 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v645 = and_r(v638, v644);
												v646 = orr_r(v640, v645);
												v647 = bic_r(v638, v646);
												v648 = bic_r(v647, v111);
												v649 = any(&v648);
												if v649 {
													'b98: {
														v662 = mul_r(v639, splat(2u32 as u32));
														v664 = mul64(cat_w(v662, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v666 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v648, v662), 8);
														v667 = v21.wrapping_add(8u64);
														v669 = ld_u64((0u64.wrapping_add((v667 as u64))) as *const u8, ix_on(v648, v662), 8);
														v670 = lo::<2, 4>(v666);
														v672 = lo::<2, 4>(shr64(v666, (32u64 as u32) % 64));
														v673 = and_r(v670, splat(65535u32 as u32));
														v674 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v670.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v121 {
															v680 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v673.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v684 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v680, splat(0u32 as u32)), splat(1))), v131);
															v689 = orr_r(v684, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v680, splat(1u32 as u32)), splat(1))), v132));
															v694 = orr_r(v689, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v680, splat(2u32 as u32)), splat(1))), v133));
															v699 = orr_r(v694, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v680, splat(3u32 as u32)), splat(1))), v134));
															v703 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v699.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v673, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v706 = v703;
															break 'b98;
														} else {
															if v122 {
																v715 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v673.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v719 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(0u32 as u32)), splat(1))), v131);
																v724 = orr_r(v719, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(1u32 as u32)), splat(1))), v132));
																v729 = orr_r(v724, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(2u32 as u32)), splat(1))), v133));
																v734 = orr_r(v729, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(3u32 as u32)), splat(1))), v134));
																v739 = orr_r(v734, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(4u32 as u32)), splat(1))), v135));
																v744 = orr_r(v739, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(5u32 as u32)), splat(1))), v136));
																v749 = orr_r(v744, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(6u32 as u32)), splat(1))), v137));
																v754 = orr_r(v749, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(7u32 as u32)), splat(1))), v138));
																v758 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v754.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v673, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
																v706 = v758;
																break 'b98;
															} else {
																v763 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v673, splat(v69 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v767 = { let c0: R<2> = and_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v670.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)); i954419ca805ea526(cx, fp.wrapping_add(27136), v648[0], v648[1], v763[0], v763[1], v763[2], v763[3], c0[0], c0[1], v118[0], v118[1]) };
																v768 = v767;
																v706 = v768;
																break 'b98;
															}
														}
													}
													'b112: {
														v708 = ceq_r(v674, splat(1u32 as u32));
														v709 = and_r(v648, v708);
														v710 = bic_r(v648, v708);
														v712 = bsl_r(v709, clt_r(v706, v672), v641);
														v713 = any(&v710);
														if v713 {
															v771 = ceq_r(v674, splat(0u32 as u32));
															v772 = and_r(v710, v771);
															v773 = bic_r(v710, v771);
															v775 = bsl_r(v772, ceq_r(v706, v672), v712);
															v776 = any(&v773);
															if v776 {
																v792 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v672, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v794 = and_r(v706, splat(0xffff));
																v795 = clt_r(v794, splat(512u32 as u32));
																v796 = v795;
																v797 = and_r(v773, v796);
																v802 = lda_u32(add64(v792, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v794.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v797);
																v808 = bsl_r(v773, and_r(v795, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v802.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v794, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v775);
																v779 = v808;
																break 'b112;
															} else {
																v779 = v775;
																break 'b112;
															}
														} else {
															v779 = v712;
															break 'b112;
														}
													}
													v780 = v779;
													v781 = bic_r(v648, v780);
													v782 = lo::<2, 4>(v669);
													v787 = bsl_r(v648, bsl_r(v781, (lo::<2, 4>(shr64(v669, (32u64 as u32) % 64))), v782), v639);
													(v677, v678) = (v787, v779);
													break 'b91;
												} else {
													(v677, v678) = (v639, v641);
													break 'b91;
												}
											}
											if v649 {
												v811 = v642.wrapping_add(1u32);
												if v649 {
													if ((v811 < v67)) {
														(v638, v639, v640, v641, v642) = (v648, v677, v646, v678, v811);
														continue 'l71;
													} else {
														(v651, v652) = (v677, v678);
														break 'b64;
													}
												} else {
													(v651, v652) = (v677, v678);
													break 'b64;
												}
											} else {
												(v651, v652) = (v677, v678);
												break 'b64;
											}
										}
									} else {
										(v651, v652) = (v635, v621);
										break 'b64;
									}
								} else {
									(v651, v652) = (v635, v621);
									break 'b64;
								}
							}
							'b85: {
								v653 = bic_r(v628, v111);
								v654 = any(&v653);
								if v654 {
									v820 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v651.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v821 = and_r(v653, v820);
									v822 = f32::from_bits(2143289344u32 as u32);
									v823 = bsl_r(v821, splat(v822.to_bits()), v622);
									v824 = bsl_r(v821, splat(v822.to_bits()), v623);
									v825 = orr_r(v620, v821);
									v826 = bic_r(v653, v825);
									v827 = bic_r(v826, v111);
									v828 = any(&v827);
									if v828 {
										v840 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v651, splat((1i64 as i32) as u32)));
										v842 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v827, v619), 4);
										v846 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v827, v840), 8);
										v849 = ((lo::<2, 4>(v846)));
										v850 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v842.0[r], v849.0[r], v824.0[r]); r += 1; } R(_o) };
										v851 = bsl_r(v827, v850, v824);
										v855 = ((lo::<2, 4>(shr64(v846, (32u64 as u32) % 64))));
										v856 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v842.0[r], v855.0[r], v823.0[r]); r += 1; } R(_o) };
										v857 = bsl_r(v827, v856, v823);
										(v831, v832, v833) = (v825, v857, v851);
										break 'b85;
									} else {
										(v831, v832, v833) = (v825, v823, v824);
										break 'b85;
									}
								} else {
									(v831, v832, v833) = (v620, v622, v623);
									break 'b85;
								}
							}
							v834 = bic_r(v628, v831);
							v835 = bic_r(v834, v111);
							v836 = any(&v835);
							if v836 {
								v860 = add_r(v619, splat(1u32 as u32));
								(v618, v619, v620, v621, v622, v623) = (v835, v860, v831, v652, v832, v833);
								continue 'l33;
							} else {
								(v615, v616) = (v833, v832);
								break 'b34;
							}
						} else {
							(v615, v616) = (v623, v622);
							break 'b34;
						}
					} else {
						(v615, v616) = (v623, v622);
						break 'b34;
					}
				}
			} else {
				(v615, v616) = (v440, v439);
				break 'b34;
			}
		}
		if v113 {
			v863 = mul_r(splat(2u32 as u32), v120);
			{ let i = words2(v863); stj_u32(v112, v615, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v868 = add_r(v863, splat(1u32 as u32));
			{ let i = words2(v868); stj_u32(v112, v616, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `emitFlatTreesBatchKernel`'s chunk of every lane.
pub(super) unsafe fn id67d98006b44db28(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<2>;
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
	let mut v20: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v55: u32;
	let mut v60: u32;
	let mut v65: u32;
	let mut v79: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: i32;
	let mut v122: f32;
	let mut v123: u64;
	let mut v124: i32;
	let mut v126: f32;
	let mut v127: f32;
	let mut v128: u32;
	let mut v132: u64;
	let mut v135: u32;
	let mut v140: u64;
	let mut v143: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: i32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: u8;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u8;
	let mut v184: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v193: i16;
	let mut v197: u32;
	let mut v199: u16;
	let mut v202: u8;
	let mut v205: u8;
	let mut v206: u64;
	let mut v207: i16;
	let mut v208: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u32;
	let mut v259: u32;
	let mut v230: u32;
	let mut v231: u32;
	let mut v427: u64;
	let mut v428: u64;
	let mut v430: u64;
	let mut v433: u32;
	let mut v435: u64;
	let mut v437: u64;
	let mut v439: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: i32;
	let mut v218: u32;
	let mut v263: u64;
	let mut v268: u32;
	let mut v270: u32;
	let mut v232: u32;
	let mut v233: u32;
	let mut v234: u32;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u64;
	let mut v243: u64;
	let mut v245: u64;
	let mut v247: u64;
	let mut v249: u64;
	let mut v253: u64;
	let mut v443: u64;
	let mut v444: i16;
	let mut v461: bool;
	let mut v462: u32;
	let mut v274: u32;
	let mut v276: i32;
	let mut v288: i32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v284: u8;
	let mut v449: u64;
	let mut v452: u64;
	let mut v454: i16;
	let mut v455: u32;
	let mut v456: u64;
	let mut v457: u32;
	let mut v290: u64;
	let mut v292: u64;
	let mut v294: u32;
	let mut v300: u64;
	let mut v307: u64;
	let mut v464: u32;
	let mut v465: i16;
	let mut v467: u32;
	let mut v470: u64;
	let mut v471: u64;
	let mut v473: u64;
	let mut v474: u32;
	let mut v516: u64;
	let mut v517: u64;
	let mut v522: u64;
	let mut v527: u32;
	let mut v529: u32;
	let mut v530: u32;
	let mut v531: u32;
	let mut v532: u64;
	let mut v533: i32;
	let mut v535: f32;
	let mut v536: u64;
	let mut v537: i32;
	let mut v539: f32;
	let mut v540: f32;
	let mut v541: u32;
	let mut v544: u64;
	let mut v550: u64;
	let mut v556: u64;
	let mut v311: i16;
	let mut v328: bool;
	let mut v329: u32;
	let mut v479: u64;
	let mut v480: i16;
	let mut v316: u64;
	let mut v319: u64;
	let mut v321: i16;
	let mut v322: u32;
	let mut v323: u64;
	let mut v324: u32;
	let mut v485: u64;
	let mut v486: i16;
	let mut v331: u32;
	let mut v332: i16;
	let mut v334: u32;
	let mut v337: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v341: u32;
	let mut v383: u64;
	let mut v384: u64;
	let mut v389: u64;
	let mut v394: u32;
	let mut v396: u32;
	let mut v397: u32;
	let mut v398: u32;
	let mut v399: u64;
	let mut v400: i32;
	let mut v402: f32;
	let mut v403: u64;
	let mut v404: i32;
	let mut v406: f32;
	let mut v407: f32;
	let mut v408: u32;
	let mut v411: u64;
	let mut v417: u64;
	let mut v420: u64;
	let mut v491: u64;
	let mut v492: i32;
	let mut v493: u64;
	let mut v494: i32;
	let mut v346: u64;
	let mut v347: i16;
	let mut v499: u64;
	let mut v500: i32;
	let mut v501: u64;
	let mut v502: i32;
	let mut v352: u64;
	let mut v353: i16;
	let mut v507: u64;
	let mut v508: i32;
	let mut v509: u64;
	let mut v510: i32;
	let mut v358: u64;
	let mut v359: i32;
	let mut v360: u64;
	let mut v361: i32;
	let mut v366: u64;
	let mut v367: i32;
	let mut v368: u64;
	let mut v369: i32;
	let mut v374: u64;
	let mut v375: i32;
	let mut v376: u64;
	let mut v377: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 2]);
		v7 = (*cx.argv.add(0) as u64);
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v26 = (cx.tg as u64).wrapping_add(0);
		v27 = (cx.tg as u64).wrapping_add(128);
		v28 = (cx.tg as u64).wrapping_add(256);
		v29 = (cx.tg as u64).wrapping_add(288);
		v44 = (((v7 as u64)) as *const u32).read_unaligned();
		v46 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v51 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v55 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v51 >= v55)) {
				return;
			} else {
				v60 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v65 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v60 >= v65)) {
					return;
				} else {
					v69 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v74 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v69 >= v74)) {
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
	v79 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v79 >= v44)) {
		return;
	} else {
		v83 = (fp as u64).wrapping_add(14080);
		v84 = (v79 as u64);
		v86 = v15.wrapping_add(v84.wrapping_mul(32u64));
		core::ptr::copy((v86 as u64) as *const u8, (v83 as u64) as *mut u8, 32);
		v88 = (fp as u64).wrapping_add(14108);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		if ((((v89 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v98 = v15.wrapping_add((((v79.checked_div(v46).unwrap_or(0).wrapping_mul(v46) as u64)).wrapping_mul(32u64)));
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v101 = (((v98.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v103 = (((v98.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v83 as u64)) as *const u32).read_unaligned();
			v105 = v104.wrapping_sub(v99);
			v106 = (fp as u64).wrapping_add(14088);
			v107 = (((v106 as u64)) as *const u32).read_unaligned();
			v108 = v107.wrapping_sub(v101);
			v109 = (fp as u64).wrapping_add(14096);
			v110 = (((v109 as u64)) as *const u32).read_unaligned();
			v111 = v110.wrapping_sub(v103);
			v112 = (fp as u64).wrapping_add(14084);
			v113 = (((v112 as u64)) as *const u32).read_unaligned();
			if ((v113 == 0u32)) {
				v116 = (fp as u64).wrapping_add(17152);
				v118 = v10.wrapping_add(v84.wrapping_mul(12u64));
				core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 12);
				v120 = (((v116 as u64)) as *const i32).read_unaligned();
				v122 = (((v120 as f32)) * f32::from_bits(813694976u32));
				v123 = (fp as u64).wrapping_add(17156);
				v124 = (((v123 as u64)) as *const i32).read_unaligned();
				v126 = (((v124 as f32)) * f32::from_bits(813694976u32));
				v127 = (v122 + v126);
				v128 = (((v106 as u64)) as *const u32).read_unaligned();
				v132 = v17.wrapping_add((((v128.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v132 as u64)) as *mut f32).write_unaligned(((v122 / v127)));
				v135 = (((v106 as u64)) as *const u32).read_unaligned();
				v140 = v17.wrapping_add((((v135.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v140 as u64)) as *mut f32).write_unaligned(((v126 / v127)));
				v143 = v86.wrapping_add(24u64);
				(((v143 as u64)) as *mut i32).write_unaligned(((((v108 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v149 = (fp as u64).wrapping_add(17152);
				v151 = v9.wrapping_add(v84.wrapping_mul(28u64));
				core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 28);
				v156 = v11.wrapping_add((((v79.wrapping_mul(v48) as u64)).wrapping_mul(8u64)));
				v157 = (((v149 as u64)) as *const u32).read_unaligned();
				v158 = v26.wrapping_add(0u64);
				v160 = (((v156.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v158 as u64)) as *mut u32).write_unaligned(v160);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v169, v170, v171, v172, v173) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b27: {
						v174 = v169.wrapping_sub(1u32);
						v175 = (v174 as u64);
						v176 = v175.wrapping_mul(4u64);
						v178 = (((v26.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
						v180 = (((v28.wrapping_add(v175) as u64)) as *const u8).read_unaligned();
						v181 = (v180 as u32);
						v182 = v29.wrapping_add(v175);
						v183 = (((v182 as u64)) as *const u8).read_unaligned();
						v184 = (v183 as u32);
						if ((v184 == 0u32)) {
							'b24: {
								v187 = (fp as u64).wrapping_add(21248);
								v188 = (v178 as u64);
								v190 = v12.wrapping_add(v188.wrapping_mul(40u64));
								core::ptr::copy((v190 as u64) as *const u8, (v187 as u64) as *mut u8, 40);
								v192 = (fp as u64).wrapping_add(21252);
								v193 = (((v192 as u64)) as *const i16).read_unaligned();
								v197 = (((v8.wrapping_add((((v193 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v199 = (((v197 & 65535u32)) as u16);
								v202 = (((v197.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v205 = (((v197.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v206 = (fp as u64).wrapping_add(21254);
								v207 = (((v206 as u64)) as *const i16).read_unaligned();
								v208 = (v207 as u32);
								if ((((v205 as u32)) == 2u32)) {
									v221 = v111.wrapping_add(v170);
									v222 = (((v109 as u64)) as *const u32).read_unaligned();
									v224 = v222.wrapping_add(v170).wrapping_mul(16u32);
									v225 = (fp as u64).wrapping_add(21284);
									v226 = (((v225 as u64)) as *const u32).read_unaligned();
									v227 = v226.wrapping_mul(16u32);
									v259 = 0u32;
									'l23: loop {
										v263 = v18.wrapping_add((((v224.wrapping_add(v259) as u64)).wrapping_mul(4u64)));
										v268 = (((v13.wrapping_add((((v227.wrapping_add(v259) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										(((v263 as u64)) as *mut u32).write_unaligned(v268);
										v270 = v259.wrapping_add(1u32);
										if ((v270 < 16u32)) {
											v259 = v270;
											continue 'l23;
										} else {
											v274 = v170.wrapping_add(1u32);
											(v230, v231) = (v221, v274);
											break 'b24;
										}
									}
								} else {
									(v230, v231) = (v208, v170);
									break 'b24;
								}
							}
							'b37: {
								v232 = v171.wrapping_add(1u32);
								v233 = (((v83 as u64)) as *const u32).read_unaligned();
								v234 = v233.wrapping_add(v171);
								v237 = (((v105.wrapping_add(v171) as i32)) as u32);
								v238 = (fp as u64).wrapping_add(24576);
								core::ptr::write_bytes((v238 as u64) as *mut u8, 0, 16);
								(((v238 as u64)) as *mut u16).write_unaligned(v199);
								v241 = (fp as u64).wrapping_add(24578);
								(((v241 as u64)) as *mut u8).write_unaligned(v202);
								v243 = (fp as u64).wrapping_add(24579);
								(((v243 as u64)) as *mut u8).write_unaligned(v205);
								v245 = (fp as u64).wrapping_add(24580);
								(((v245 as u64)) as *mut u32).write_unaligned(v230);
								v247 = (fp as u64).wrapping_add(24584);
								(((v247 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v249 = (fp as u64).wrapping_add(24588);
								(((v249 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v253 = v16.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v238 as u64) as *const u8, (v253 as u64) as *mut u8, 16);
								(((v27.wrapping_add(v176) as u64)) as *mut u32).write_unaligned(v234);
								if ((v169 == 1u32)) {
									v276 = (v237 as i32);
									v288 = v276;
									break 'b37;
								} else {
									v279 = (v174.wrapping_sub(1u32) as u64);
									v282 = (((v27.wrapping_add(v279.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									v284 = (((v29.wrapping_add(v279) as u64)) as *const u8).read_unaligned();
									if ((((v284 as u32)) == 1u32)) {
										v300 = v16.wrapping_add((((v282 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										(((v300 as u64)) as *mut i32).write_unaligned(((v237 as i32)));
										v288 = v172;
										break 'b37;
									} else {
										v307 = v16.wrapping_add((((v282 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										(((v307 as u64)) as *mut i32).write_unaligned(((v237 as i32)));
										v288 = v172;
										break 'b37;
									}
								}
							}
							'b50: {
								(((v182 as u64)) as *mut u8).write_unaligned(1u8);
								v290 = (fp as u64).wrapping_add(25344);
								v292 = v14.wrapping_add(v188.wrapping_mul(4u64));
								core::ptr::copy((v292 as u64) as *const u8, (v290 as u64) as *mut u8, 4);
								v294 = v181.wrapping_add(1u32);
								if ((v294 < v157)) {
									v311 = (((v290 as u64)) as *const i16).read_unaligned();
									if ((((v311 as i32)) >= (0i64 as i32))) {
										v316 = (fp as u64).wrapping_add(26112);
										v319 = v156.wrapping_add((((v294 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v319 as u64) as *const u8, (v316 as u64) as *mut u8, 8);
										v321 = (((v290 as u64)) as *const i16).read_unaligned();
										v322 = (v321 as u32);
										v323 = (fp as u64).wrapping_add(26116);
										v324 = (((v323 as u64)) as *const u32).read_unaligned();
										if ((v322 < v324)) {
											v331 = (((v316 as u64)) as *const u32).read_unaligned();
											v332 = (((v290 as u64)) as *const i16).read_unaligned();
											v334 = v331.wrapping_add(((v332 as u32)));
											v337 = v12.wrapping_add((((v334 as u64)).wrapping_mul(40u64)));
											v338 = (fp as u64).wrapping_add(28160);
											core::ptr::copy((v337 as u64) as *const u8, (v338 as u64) as *mut u8, 40);
											v340 = (fp as u64).wrapping_add(28192);
											v341 = (((v340 as u64)) as *const u32).read_unaligned();
											if ((v341 == 0u32)) {
												(v328, v329) = (false, v334);
												break 'b50;
											} else {
												v346 = (fp as u64).wrapping_add(28164);
												v347 = (((v346 as u64)) as *const i16).read_unaligned();
												if ((((v347 as i32)) < (0i64 as i32))) {
													(v328, v329) = (false, v334);
													break 'b50;
												} else {
													v352 = (fp as u64).wrapping_add(28166);
													v353 = (((v352 as u64)) as *const i16).read_unaligned();
													if ((((v353 as i32)) < (0i64 as i32))) {
														(v328, v329) = (false, v334);
														break 'b50;
													} else {
														v358 = (fp as u64).wrapping_add(28176);
														v359 = (((v358 as u64)) as *const i32).read_unaligned();
														v360 = (fp as u64).wrapping_add(28188);
														v361 = (((v360 as u64)) as *const i32).read_unaligned();
														if ((v359.wrapping_add(v361) == (0i64 as i32))) {
															(v328, v329) = (false, v334);
															break 'b50;
														} else {
															v366 = (fp as u64).wrapping_add(28168);
															v367 = (((v366 as u64)) as *const i32).read_unaligned();
															v368 = (fp as u64).wrapping_add(28180);
															v369 = (((v368 as u64)) as *const i32).read_unaligned();
															if ((v367.wrapping_add(v369) == (0i64 as i32))) {
																(v328, v329) = (false, v334);
																break 'b50;
															} else {
																v374 = (fp as u64).wrapping_add(28172);
																v375 = (((v374 as u64)) as *const i32).read_unaligned();
																v376 = (fp as u64).wrapping_add(28184);
																v377 = (((v376 as u64)) as *const i32).read_unaligned();
																if ((v375.wrapping_add(v377) == (0i64 as i32))) {
																	(v328, v329) = (false, v334);
																	break 'b50;
																} else {
																	(v328, v329) = (true, v334);
																	break 'b50;
																}
															}
														}
													}
												}
											}
										} else {
											(v328, v329) = (false, 0u32);
											break 'b50;
										}
									} else {
										(v328, v329) = (false, 0u32);
										break 'b50;
									}
								} else {
									(v328, v329) = (false, 0u32);
									break 'b50;
								}
							}
							if v328 {
								v383 = (v169 as u64);
								v384 = v383.wrapping_mul(4u64);
								(((v26.wrapping_add(v384) as u64)) as *mut u32).write_unaligned(v329);
								(((v27.wrapping_add(v384) as u64)) as *mut u32).write_unaligned(0u32);
								v389 = v28.wrapping_add(v383);
								(((v389 as u64)) as *mut u8).write_unaligned(((v294 as u8)));
								(((v29.wrapping_add(v383) as u64)) as *mut u8).write_unaligned(0u8);
								v394 = v169.wrapping_add(1u32);
								(v214, v215, v216, v217, v218) = (v394, v231, v232, v288, v173);
								break 'b27;
							} else {
								v396 = v173.wrapping_add(1u32);
								v397 = (((v106 as u64)) as *const u32).read_unaligned();
								v398 = v397.wrapping_add(v173);
								v399 = (fp as u64).wrapping_add(21256);
								v400 = (((v399 as u64)) as *const i32).read_unaligned();
								v402 = (((v400 as f32)) * f32::from_bits(813694976u32));
								v403 = (fp as u64).wrapping_add(21260);
								v404 = (((v403 as u64)) as *const i32).read_unaligned();
								v406 = (((v404 as f32)) * f32::from_bits(813694976u32));
								v407 = (v402 + v406);
								v408 = v398.wrapping_mul(2u32);
								v411 = v17.wrapping_add((((v408 as u64)).wrapping_mul(4u64)));
								(((v411 as u64)) as *mut f32).write_unaligned(((v402 / v407)));
								v417 = v17.wrapping_add((((v408.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v417 as u64)) as *mut f32).write_unaligned(((v406 / v407)));
								v420 = v253.wrapping_add(8u64);
								(((v420 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v214, v215, v216, v217, v218) = (v169, v231, v232, v288, v396);
								break 'b27;
							}
						} else {
							if ((v184 == 1u32)) {
								'b34: {
									v427 = (fp as u64).wrapping_add(21248);
									v428 = (v178 as u64);
									v430 = v12.wrapping_add(v428.wrapping_mul(40u64));
									core::ptr::copy((v430 as u64) as *const u8, (v427 as u64) as *mut u8, 40);
									v433 = (((v27.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
									(((v182 as u64)) as *mut u8).write_unaligned(2u8);
									v435 = (fp as u64).wrapping_add(24576);
									v437 = v14.wrapping_add(v428.wrapping_mul(4u64));
									core::ptr::copy((v437 as u64) as *const u8, (v435 as u64) as *mut u8, 4);
									v439 = v181.wrapping_add(1u32);
									if ((v439 < v157)) {
										v443 = (fp as u64).wrapping_add(24578);
										v444 = (((v443 as u64)) as *const i16).read_unaligned();
										if ((((v444 as i32)) >= (0i64 as i32))) {
											v449 = (fp as u64).wrapping_add(25344);
											v452 = v156.wrapping_add((((v439 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v452 as u64) as *const u8, (v449 as u64) as *mut u8, 8);
											v454 = (((v443 as u64)) as *const i16).read_unaligned();
											v455 = (v454 as u32);
											v456 = (fp as u64).wrapping_add(25348);
											v457 = (((v456 as u64)) as *const u32).read_unaligned();
											if ((v455 < v457)) {
												v464 = (((v449 as u64)) as *const u32).read_unaligned();
												v465 = (((v443 as u64)) as *const i16).read_unaligned();
												v467 = v464.wrapping_add(((v465 as u32)));
												v470 = v12.wrapping_add((((v467 as u64)).wrapping_mul(40u64)));
												v471 = (fp as u64).wrapping_add(28160);
												core::ptr::copy((v470 as u64) as *const u8, (v471 as u64) as *mut u8, 40);
												v473 = (fp as u64).wrapping_add(28192);
												v474 = (((v473 as u64)) as *const u32).read_unaligned();
												if ((v474 == 0u32)) {
													(v461, v462) = (false, v467);
													break 'b34;
												} else {
													v479 = (fp as u64).wrapping_add(28164);
													v480 = (((v479 as u64)) as *const i16).read_unaligned();
													if ((((v480 as i32)) < (0i64 as i32))) {
														(v461, v462) = (false, v467);
														break 'b34;
													} else {
														v485 = (fp as u64).wrapping_add(28166);
														v486 = (((v485 as u64)) as *const i16).read_unaligned();
														if ((((v486 as i32)) < (0i64 as i32))) {
															(v461, v462) = (false, v467);
															break 'b34;
														} else {
															v491 = (fp as u64).wrapping_add(28176);
															v492 = (((v491 as u64)) as *const i32).read_unaligned();
															v493 = (fp as u64).wrapping_add(28188);
															v494 = (((v493 as u64)) as *const i32).read_unaligned();
															if ((v492.wrapping_add(v494) == (0i64 as i32))) {
																(v461, v462) = (false, v467);
																break 'b34;
															} else {
																v499 = (fp as u64).wrapping_add(28168);
																v500 = (((v499 as u64)) as *const i32).read_unaligned();
																v501 = (fp as u64).wrapping_add(28180);
																v502 = (((v501 as u64)) as *const i32).read_unaligned();
																if ((v500.wrapping_add(v502) == (0i64 as i32))) {
																	(v461, v462) = (false, v467);
																	break 'b34;
																} else {
																	v507 = (fp as u64).wrapping_add(28172);
																	v508 = (((v507 as u64)) as *const i32).read_unaligned();
																	v509 = (fp as u64).wrapping_add(28184);
																	v510 = (((v509 as u64)) as *const i32).read_unaligned();
																	if ((v508.wrapping_add(v510) == (0i64 as i32))) {
																		(v461, v462) = (false, v467);
																		break 'b34;
																	} else {
																		(v461, v462) = (true, v467);
																		break 'b34;
																	}
																}
															}
														}
													}
												}
											} else {
												(v461, v462) = (false, 0u32);
												break 'b34;
											}
										} else {
											(v461, v462) = (false, 0u32);
											break 'b34;
										}
									} else {
										(v461, v462) = (false, 0u32);
										break 'b34;
									}
								}
								if v461 {
									v516 = (v169 as u64);
									v517 = v516.wrapping_mul(4u64);
									(((v26.wrapping_add(v517) as u64)) as *mut u32).write_unaligned(v462);
									(((v27.wrapping_add(v517) as u64)) as *mut u32).write_unaligned(0u32);
									v522 = v28.wrapping_add(v516);
									(((v522 as u64)) as *mut u8).write_unaligned(((v439 as u8)));
									(((v29.wrapping_add(v516) as u64)) as *mut u8).write_unaligned(0u8);
									v527 = v169.wrapping_add(1u32);
									(v214, v215, v216, v217, v218) = (v527, v170, v171, v172, v173);
									break 'b27;
								} else {
									v529 = v173.wrapping_add(1u32);
									v530 = (((v106 as u64)) as *const u32).read_unaligned();
									v531 = v530.wrapping_add(v173);
									v532 = (fp as u64).wrapping_add(21268);
									v533 = (((v532 as u64)) as *const i32).read_unaligned();
									v535 = (((v533 as f32)) * f32::from_bits(813694976u32));
									v536 = (fp as u64).wrapping_add(21272);
									v537 = (((v536 as u64)) as *const i32).read_unaligned();
									v539 = (((v537 as f32)) * f32::from_bits(813694976u32));
									v540 = (v535 + v539);
									v541 = v531.wrapping_mul(2u32);
									v544 = v17.wrapping_add((((v541 as u64)).wrapping_mul(4u64)));
									(((v544 as u64)) as *mut f32).write_unaligned(((v535 / v540)));
									v550 = v17.wrapping_add((((v541.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v550 as u64)) as *mut f32).write_unaligned(((v539 / v540)));
									v556 = v16.wrapping_add((((v433 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v556 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v214, v215, v216, v217, v218) = (v169, v170, v171, v172, v529);
									break 'b27;
								}
							} else {
								(v214, v215, v216, v217, v218) = (v174, v170, v171, v172, v173);
								break 'b27;
							}
						}
					}
					if ((v214 > 0u32)) {
						(v169, v170, v171, v172, v173) = (v214, v215, v216, v217, v218);
						continue 'l16;
					} else {
						(((v86.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v217);
						return;
					}
				}
			}
		}
	}
}


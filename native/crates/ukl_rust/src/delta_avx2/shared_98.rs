//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeaf68d969b64e70(cx: Cx) {
	let mut v12: R<1>;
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
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v101: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: u64;
	let mut v131: u32;
	let mut v132: bool;
	let mut v146: R<1>;
	let mut v143: u32;
	let mut v144: bool;
	let mut v137: u32;
	let mut v138: bool;
	let mut v147: bool;
	let mut v155: R<1>;
	let mut v151: u32;
	let mut v153: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v179: u32;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v163: u32;
	let mut v157: i32;
	let mut v159: R<1>;
	let mut v187: R<2>;
	let mut v191: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v223: u64;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v233: u32;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v263: u32;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v271: R<2>;
	let mut v276: R<1>;
	let mut v277: u32;
	let mut v278: R<1>;
	let mut v274: R<2>;
	let mut v316: R<1>;
	let mut v317: u32;
	let mut v318: R<1>;
	let mut v482: R<2>;
	let mut v483: u64;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v486: u32;
	let mut v492: R<2>;
	let mut v493: u64;
	let mut v497: u64;
	let mut v499: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v508: u64;
	let mut v510: u32;
	let mut v513: u32;
	let mut v294: R<1>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v303: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v516: u32;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: u64;
	let mut v541: u64;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v314: bool;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: u32;
	let mut v545: R<2>;
	let mut v546: u32;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v567: R<1>;
	let mut v569: R<2>;
	let mut v570: u32;
	let mut v667: R<2>;
	let mut v668: u64;
	let mut v669: R<2>;
	let mut v670: R<1>;
	let mut v671: u32;
	let mut v675: u64;
	let mut v676: u64;
	let mut v678: R<2>;
	let mut v679: u64;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v449: R<2>;
	let mut v450: R<1>;
	let mut v451: u32;
	let mut v452: u32;
	let mut v453: u32;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v367: R<1>;
	let mut v368: u32;
	let mut v369: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v473: R<2>;
	let mut v474: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v578: R<1>;
	let mut v581: R<2>;
	let mut v584: R<1>;
	let mut v587: R<2>;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v424: u32;
	let mut v399: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v408: R<2>;
	let mut v412: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v415: u32;
	let mut v416: u32;
	let mut v596: u32;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: u64;
	let mut v624: R<2>;
	let mut v625: u64;
	let mut v626: R<2>;
	let mut v419: u64;
	let mut v420: u32;
	let mut v422: u32;
	let mut v600: u32;
	let mut v605: u32;
	let mut v607: u64;
	let mut v611: u32;
	let mut v613: u64;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: u64;
	let mut v621: u32;
	let mut v628: R<2>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v639: bool;
	let mut v435: u32;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v649: R<2>;
	let mut v650: u64;
	let mut v651: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: u64;
	let mut v661: u64;
	let mut v662: u32;
	'b5: {
		v12 = R([vdupq_n_u32(u32::MAX); 1]);
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(3) as u64);
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v45 = (cx.tg as u64 + 0);
		v46 = (cx.tg as u64 + 528);
		v47 = 0u32;
		v56 = 0u64;
		v58 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v40 != 0)) {
			v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v68 = (((v40.wrapping_add((((v41 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v64 >= v68)) {
				return;
			} else {
				v73 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v78 = (((v40.wrapping_add((((v41.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v73 >= v78)) {
					return;
				} else {
					v82 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v87 = (((v40.wrapping_add((((v41.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v82 >= v87)) {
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
	v92 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v93 = iota(cx.lid0);
	v94 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v95 = (cx.fp as u64 + 16896);
	v96 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v13, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39);
	v98 = (cx.fp as u64 + 71168);
	{ let f = [(v98 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v96 as u64) as *mut u8, 176); }
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v95 as u64) as *mut u8, 176); }
	v101 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v18, v16, v92);
	if ((v101 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v105 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v18, v16, v101);
			v109 = v14.wrapping_add((((v101.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v112 = v15.wrapping_add(((v101.wrapping_mul(v60) as u64)));
			v118 = ((v101.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v119 = v17.wrapping_add(v118);
			v120 = v18.wrapping_add(v118);
			v121 = v92.wrapping_sub(v105);
			v123 = ceq_r(v93, splat(0u32 as u32));
			v124 = any(&v123);
			if v124 {
				'b17: {
					v126 = v45.wrapping_add(0u64);
					v131 = (((v119.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = (v121 >= v131);
					if v132 {
						v146 = splat(if v132 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v143 = (((v120.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v144 = (v143 != 0u32);
							if v144 {
								v155 = splat(if v144 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v151 = (((v120.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v153 = bsl_r(v123, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), splat(if v144 { u32::MAX } else { 0 }));
								v155 = v153;
								break 'b24;
							}
						}
						v157 = (words1(and_r(v155, splat(1)))[first(&v123)] as i32);
						v159 = bsl_r(v123, splat(if ((v157 != 0)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
						v146 = v159;
						break 'b17;
					}
				}
				'b27: {
					v147 = (words1(v146)[first(&v123)] != 0);
					if v147 {
						v163 = 1u32;
						break 'b27;
					} else {
						v163 = 0u32;
						break 'b27;
					}
				}
				(((v126 as u64)) as *mut u32).write_unaligned(v163);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v137 = (((v45.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v138 = (v137 != 0u32);
		if v138 {
			return;
		} else {
			'b28: {
				v167 = fla(cx.fp as u64 + 29184, 208);
				v168 = fla(cx.fp as u64 + 35840, 208);
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v95, v109, v112, true);
				v170 = fla(cx.fp as u64 + 73728, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 73728), &v12, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v12, 208);
				v173 = fla(cx.fp as u64 + 42496, 64);
				v174 = v109.wrapping_add(4u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				v176 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v95, v175);
				v177 = fla(cx.fp as u64 + 29388, 208);
				v178 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v179 = (((cx.fp as u64 + 29388).wrapping_add(first(&v12) as u64 * 208)) as *const u32).read_unaligned();
				v180 = fla(cx.fp as u64 + 44544, 64);
				v182 = splat(if ((v176 == v176)) { u32::MAX } else { 0 });
				v183 = bic_r(v12, v182);
				v184 = any(&v183);
				if v184 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, splat64(v176 as u64), splat(v179 as u32));
					v187 = fla(cx.fp as u64 + 57344, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 57344), &v12, 64);
					break 'b28;
				} else {
					if0673af4fd783d13(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v176, v179);
					v191 = (cx.fp as u64 + 57344);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v191 as u64); 8], &v12, 64);
					break 'b28;
				}
			}
			'b31: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v12, 64);
				v195 = (((v174 as u64)) as *const u32).read_unaligned();
				v196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v95, v195);
				v197 = fla(cx.fp as u64 + 46848, 104);
				v199 = (((v109.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v200 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v95, v199);
				v201 = fla(cx.fp as u64 + 54272, 64);
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v12, 64);
				v203 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v204 = (((cx.fp as u64 + 54272).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v206 = (((v204.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v207 = fla(cx.fp as u64 + 50176, 104);
				v209 = splat(if ((v200 == v200)) { u32::MAX } else { 0 });
				v210 = bic_r(v12, v209);
				v211 = (l64(v167)[first(&v12)] as u64);
				v213 = eq64(v167, splat64(v211 as u64));
				v214 = bic_r(v12, v213);
				v215 = orr_r(v210, v214);
				v216 = any(&v215);
				if v216 {
					i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, splat64(v200 as u64), v167, splat(v206 as u32));
					v219 = fla(cx.fp as u64 + 79872, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 79872), &v12, 104);
					break 'b31;
				} else {
					i8cd61860242afed6(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v200, v211, v206);
					v223 = (cx.fp as u64 + 79872);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), [(v223 as u64); 8], &v12, 104);
					break 'b31;
				}
			}
			'b35: {
				cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v12, 104);
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v12, 64);
				v228 = fla(cx.fp as u64 + 59904, 64);
				cpyb((cx.fp as u64 + 59904), (cx.fp as u64 + 54272), &v12, 64);
				v230 = ld_u64(((cx.fp as u64 + 59904)) as *const u8, iota(0), 64);
				v231 = (((cx.fp as u64 + 59904).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v233 = (((v231.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v233)) {
					(v236, v237, v238, v239, v240, v241, v242) = (0u32, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32);
					'l34: loop {
						'b49: {
							v243 = add_r(splat(v236 as u32), v93);
							v245 = clt_r(v243, splat(v233 as u32));
							v246 = bic_r(v12, v245);
							v247 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v248 = fla(cx.fp as u64 + 54324, 64);
							v249 = ld_u32(((cx.fp as u64 + 54324)) as *const u8, iota(0), 64);
							v250 = mul_r(splat(4u32 as u32), v243);
							v254 = lda_u32(add64(v247, cat_w(add_r(v249, v250), R([vdupq_n_u32(0); 1]))), v245);
							v256 = bsl_r(v246, splat(0u32 as u32), bsl_r(v245, v254, v237));
							v257 = fla(cx.fp as u64 + 58880, 8);
							v258 = and_r(v93, splat(7));
							v259 = R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-3))));
							v260 = v94.checked_div(8u32).unwrap_or(0);
							if ((v260 <= 1u32)) {
								v271 = fla(cx.fp as u64 + 61952, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
								(v276, v277, v278) = (v256, 1u32, v238);
								'l40: loop {
									v279 = { let v = words1(v276); let l = words1(splat(v277 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v280 = iota(cx.lid0 % 32);
									v282 = cge_r(v280, splat(v277 as u32));
									v283 = bic_r(v12, v282);
									v285 = bsl_r(v283, v276, bsl_r(v282, v279, v278));
									v287 = cge_r(v258, splat(v277 as u32));
									v289 = bsl_r(v287, add_r(v276, v285), v276);
									v290 = v277.wrapping_shl(1u32 as u32);
									if ((v290 < 8u32)) {
										(v276, v277, v278) = (v289, v290, v285);
										continue 'l40;
									} else {
										v294 = { let v = words1(v289); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v294; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
										v296 = fla(cx.fp as u64 + 61696, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v289, v256), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v299 = fla(cx.fp as u64 + 61700, 8);
										v300 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
										v301 = (((cx.fp as u64 + 61952).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v301 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v303 = fla(cx.fp as u64 + 62976, 8);
										cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 61696), &v12, 8);
										(v306, v307, v308, v309) = (v285, v239, v240, v241);
										break 'b49;
									}
								}
							} else {
								v274 = fla(cx.fp as u64 + 61952, 4);
								(v316, v317, v318) = (v256, 1u32, v239);
								'l41: loop {
									v319 = { let v = words1(v316); let l = words1(splat(v317 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v320 = iota(cx.lid0 % 32);
									v322 = cge_r(v320, splat(v317 as u32));
									v323 = bic_r(v12, v322);
									v325 = bsl_r(v323, v316, bsl_r(v322, v319, v318));
									v327 = cge_r(v258, splat(v317 as u32));
									v329 = bsl_r(v327, add_r(v316, v325), v316);
									v330 = v317.wrapping_shl(1u32 as u32);
									if ((v330 < 8u32)) {
										(v316, v317, v318) = (v329, v330, v325);
										continue 'l41;
									} else {
										'b56: {
											{ let v: R<1> = v329; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
											v336 = ceq_r(v258, splat(7u32 as u32));
											v337 = any(&v336);
											if v337 {
												v341 = add64(splat64(v45 as u64), mul64(cat_w(v259, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v342 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
												{ let i = words1(v259); stj_u32(v336, v342, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b81: {
											if ((v260 <= 8u32)) {
												v350 = clt_r(v258, splat(v260 as u32));
												v351 = bic_r(v12, v350);
												v355 = ld_u32(base_on(&v350, 0u64.wrapping_add((v45 as u64))), ix_on(v350, v258), 4);
												v357 = bsl_r(v351, splat(0u32 as u32), bsl_r(v350, v355, v240));
												(v367, v368, v369) = (v357, 1u32, v241);
												'l70: loop {
													v370 = { let v = words1(v367); let l = words1(splat(v368 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v372 = cge_r(v320, splat(v368 as u32));
													v373 = bic_r(v12, v372);
													v375 = bsl_r(v373, v367, bsl_r(v372, v370, v369));
													v377 = cge_r(v258, splat(v368 as u32));
													v379 = bsl_r(v377, add_r(v367, v375), v367);
													v380 = v368.wrapping_shl(1u32 as u32);
													if ((v380 < 8u32)) {
														(v367, v368, v369) = (v379, v380, v375);
														continue 'l70;
													} else {
														v384 = fla(cx.fp as u64 + 61696, 8);
														v385 = sub_r(v379, v357);
														v387 = { let v = words1(v385); let l = words1(and_r(v259, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v388 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v387, v388), v256), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v392 = fla(cx.fp as u64 + 61700, 8);
														v393 = { let v = words1(v379); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v393, |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v360, v361) = (v357, v375);
														break 'b81;
													}
												}
											} else {
												'b79: {
													if v124 {
														'b84: {
															if v124 {
																if ((0u32 < v260)) {
																	(v415, v416) = (0u32, 0u32);
																	'l87: loop {
																		v419 = v45.wrapping_add((((v415 as u64)).wrapping_mul(4u64)));
																		v420 = (((v419 as u64)) as *const u32).read_unaligned();
																		(((v419 as u64)) as *mut u32).write_unaligned(v416);
																		v422 = v416.wrapping_add(v420);
																		if v124 {
																			v435 = v415.wrapping_add(1u32);
																			if v124 {
																				if ((v435 < v260)) {
																					(v415, v416) = (v435, v422);
																					continue 'l87;
																				} else {
																					v424 = v422;
																					break 'b84;
																				}
																			} else {
																				v424 = v422;
																				break 'b84;
																			}
																		} else {
																			v424 = v422;
																			break 'b84;
																		}
																	}
																} else {
																	v424 = 0u32;
																	break 'b84;
																}
															} else {
																v424 = 0u32;
																break 'b84;
															}
														}
														(((v45.wrapping_add((((v260 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v424);
														break 'b79;
													} else {
														break 'b79;
													}
												}
												v399 = fla(cx.fp as u64 + 61696, 8);
												v403 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v259, 4);
												v404 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v403, v404), v256), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v408 = fla(cx.fp as u64 + 61700, 8);
												v412 = (((v45.wrapping_add((((v260 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v412 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v360, v361) = (v240, v241);
												break 'b81;
											}
										}
										v363 = fla(cx.fp as u64 + 61696, 8);
										v364 = fla(cx.fp as u64 + 62976, 8);
										cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 61696), &v12, 8);
										(v306, v307, v308, v309) = (v238, v325, v360, v361);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v310 = fla(cx.fp as u64 + 62976, 8);
							v311 = fla(cx.fp as u64 + 59136, 8);
							cpyb((cx.fp as u64 + 59136), (cx.fp as u64 + 62976), &v12, 8);
							cpyb((cx.fp as u64 + 58880), (cx.fp as u64 + 59136), &v12, 8);
							v314 = any(&v245);
							if v314 {
								'b67: {
									v444 = cne_r(v256, splat(0u32 as u32));
									v445 = and_r(v245, v444);
									v446 = any(&v445);
									if v446 {
										v456 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
										v457 = fla(cx.fp as u64 + 54328, 64);
										v458 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
										v459 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
										sta_u32(add64(v456, cat_w(add_r(v458, mul_r(splat(4u32 as u32), add_r(splat(v242 as u32), v459))), R([vdupq_n_u32(0); 1]))), v445, v243);
										break 'b67;
									} else {
										break 'b67;
									}
								}
								v468 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v469 = fla(cx.fp as u64 + 54296, 64);
								v470 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
								v473 = add64(v468, cat_w(add_r(v470, v250), R([vdupq_n_u32(0); 1])));
								v474 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
								sta_u32(v473, v245, sub_r(add_r(add_r(splat(v242 as u32), v474), v256), splat(1u32 as u32)));
								break 'b62;
							} else {
								break 'b62;
							}
						}
						v449 = fla(cx.fp as u64 + 58884, 8);
						v450 = ld_u32(((cx.fp as u64 + 58884)) as *const u8, iota(0), 8);
						v451 = (((cx.fp as u64 + 58884).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
						v452 = v242.wrapping_add(v451);
						v453 = v236.wrapping_add(v94);
						if ((v453 < v233)) {
							(v236, v237, v238, v239, v240, v241, v242) = (v453, v256, v306, v307, v308, v309, v452);
							continue 'l34;
						} else {
							v263 = v452;
							break 'b35;
						}
					}
				} else {
					v263 = 0u32;
					break 'b35;
				}
			}
			'b42: {
				v265 = cne_r(v93, splat(0u32 as u32));
				v266 = bic_r(v12, v265);
				v267 = any(&v266);
				if v267 {
					v482 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v483 = (((cx.fp as u64 + 54272).wrapping_add(first(&v266) as u64 * 64)) as *const u64).read_unaligned();
					v484 = fla(cx.fp as u64 + 54328, 64);
					v485 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
					v486 = (((cx.fp as u64 + 54328).wrapping_add(first(&v266) as u64 * 64)) as *const u32).read_unaligned();
					(((v483.wrapping_add(((v486.wrapping_add(4u32.wrapping_mul(v263)) as u64))) as u64)) as *mut u32).write_unaligned(v233);
					v492 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v493 = (((cx.fp as u64 + 54272).wrapping_add(first(&v266) as u64 * 64)) as *const u64).read_unaligned();
					(((v493.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v263);
					v497 = (((v196.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v499 = i1899f3445df6aa08(Cx { fp: cx.fp.wrapping_add(59904), ..cx }, v266, v196, v120, 1u32, ((v497 as u32)), v263);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v12, 64);
				v503 = fla(cx.fp as u64 + 56320, 104);
				cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 46848), &v12, 104);
				v505 = fla(cx.fp as u64 + 63488, 64);
				cpyb((cx.fp as u64 + 63488), (cx.fp as u64 + 54272), &v12, 64);
				v507 = ld_u64(((cx.fp as u64 + 63488)) as *const u8, iota(0), 64);
				v508 = (((cx.fp as u64 + 63488).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v510 = (((v508.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v513 = v510.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v513)) {
					(v516, v517, v518, v519, v520, v521) = (0u32, splat64(v56 as u64), splat(v47 as u32), splat(v47 as u32), splat64(v56 as u64), 0u64);
					'l52: loop {
						v522 = add_r(splat(v516 as u32), v93);
						v524 = clt_r(v522, splat(v513 as u32));
						v525 = bic_r(v12, v524);
						v526 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
						v527 = fla(cx.fp as u64 + 56332, 104);
						v528 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
						v529 = mul_r(splat(8u32 as u32), v522);
						v533 = lda_u64(add64(v526, cat_w(add_r(v528, v529), R([vdupq_n_u32(0); 1]))), v524);
						v535 = bsl_w(v525, splat64(0u64 as u64), bsl_w(v524, v533, v517));
						v536 = fla(cx.fp as u64 + 61696, 16);
						v537 = and_r(v93, splat(7));
						v538 = R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-3))));
						v539 = v94.checked_div(8u32).unwrap_or(0);
						(v545, v546, v547, v548) = (v535, 1u32, v518, v519);
						'l57: loop {
							v549 = lo::<1, 2>(v545);
							v550 = { let v = words1(v549); let l = words1(splat(v546 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v551 = iota(cx.lid0 % 32);
							v553 = cge_r(v551, splat(v546 as u32));
							v554 = bic_r(v12, v553);
							v556 = bsl_r(v554, v549, bsl_r(v553, v550, v547));
							v558 = lo::<1, 2>(shr64(v545, (32u64 as u32) % 64));
							v559 = { let v = words1(v558); let l = words1(splat(v546 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v561 = bsl_r(v554, v558, bsl_r(v553, v559, v548));
							v563 = shl64(cat_w(v561, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
							v565 = orr_r(v563, cat_w(v556, R([vdupq_n_u32(0); 1])));
							v567 = cge_r(v537, splat(v546 as u32));
							v569 = bsl_w(v567, add64(v545, v565), v545);
							v570 = v546.wrapping_shl(1u32 as u32);
							if ((v570 < 8u32)) {
								(v545, v546, v547, v548) = (v569, v570, v556, v561);
								continue 'l57;
							} else {
								'b80: {
									v575 = ceq_r(v537, splat(7u32 as u32));
									v576 = any(&v575);
									if v576 {
										v578 = mul_r(splat(2u32 as u32), v538);
										v581 = add64(splat64(v46 as u64), mul64(cat_w(v578, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v578); stj_u32(v575, (lo::<1, 2>(v569)), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v584 = add_r(v578, splat(1u32 as u32));
										v587 = add64(splat64(v46 as u64), mul64(cat_w(v584, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v584); stj_u32(v575, (lo::<1, 2>(shr64(v569, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b80;
									} else {
										break 'b80;
									}
								}
								'b89: {
									if ((0u32 < v539)) {
										(v596, v597, v598, v599) = (0u32, v520, splat64(0u64 as u64), 0u64);
										'l88: loop {
											v600 = 2u32.wrapping_mul(v596);
											v605 = (((v46.wrapping_add((((v600.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v607 = ((v605 as u64)).wrapping_shl(32u64 as u32);
											v611 = (((v46.wrapping_add((((v600 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v613 = (v607 | ((v611 as u64)));
											v615 = clt_r(splat(v596 as u32), v538);
											v616 = bic_r(v12, v615);
											v618 = bsl_w(v616, splat64(0u64 as u64), bsl_w(v615, splat64(v613 as u64), v597));
											v619 = add64(v598, v618);
											v620 = v599.wrapping_add(v613);
											v621 = v596.wrapping_add(1u32);
											if ((v621 < v539)) {
												(v596, v597, v598, v599) = (v621, v618, v619, v620);
												continue 'l88;
											} else {
												(v624, v625, v626) = (v619, v620, v618);
												break 'b89;
											}
										}
									} else {
										(v624, v625, v626) = (splat64(0u64 as u64), 0u64, v520);
										break 'b89;
									}
								}
								'b98: {
									v628 = fla(cx.fp as u64 + 66048, 16);
									{ let i = words1(iota(0)); stjf_u64(sub64(add64(v624, v569), v535), |j| (((cx.fp as u64 + 66048)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v632 = fla(cx.fp as u64 + 66056, 16);
									{ let i = words1(iota(0)); stjf_u64(splat64(v625 as u64), |j| (((cx.fp as u64 + 66056)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v634 = fla(cx.fp as u64 + 66560, 16);
									cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 66048), &v12, 16);
									v636 = fla(cx.fp as u64 + 62208, 16);
									cpyb((cx.fp as u64 + 62208), (cx.fp as u64 + 66560), &v12, 16);
									cpyb((cx.fp as u64 + 61696), (cx.fp as u64 + 62208), &v12, 16);
									v639 = any(&v524);
									if v639 {
										v645 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
										v646 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
										v649 = add64(v645, cat_w(add_r(v646, v529), R([vdupq_n_u32(0); 1])));
										v650 = (v521 as u64);
										v651 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 16);
										sta_u64(v649, v524, add64(splat64(v650 as u64), v651));
										break 'b98;
									} else {
										break 'b98;
									}
								}
								v656 = fla(cx.fp as u64 + 61704, 16);
								v657 = ld_u64(((cx.fp as u64 + 61704)) as *const u8, iota(0), 16);
								v658 = (((cx.fp as u64 + 61704).wrapping_add(first(&v12) as u64 * 16)) as *const u64).read_unaligned();
								v661 = ((((v521 as u64)).wrapping_add(v658)) as u64);
								v662 = v516.wrapping_add(v94);
								if ((v662 < v513)) {
									(v516, v517, v518, v519, v520, v521) = (v662, v535, v556, v561, v626, v661);
									continue 'l52;
								} else {
									v541 = v661;
									break 'b53;
								}
							}
						}
					}
				} else {
					v541 = 0u64;
					break 'b53;
				}
			}
			if v267 {
				v667 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
				v668 = (((cx.fp as u64 + 56320).wrapping_add(first(&v266) as u64 * 104)) as *const u64).read_unaligned();
				v669 = fla(cx.fp as u64 + 56332, 104);
				v670 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
				v671 = (((cx.fp as u64 + 56332).wrapping_add(first(&v266) as u64 * 104)) as *const u32).read_unaligned();
				v675 = v668.wrapping_add(((v671.wrapping_add(8u32.wrapping_mul(v513)) as u64)));
				v676 = (v541 as u64);
				(((v675 as u64)) as *mut u64).write_unaligned(v676);
				v678 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v679 = (((cx.fp as u64 + 54272).wrapping_add(first(&v266) as u64 * 64)) as *const u64).read_unaligned();
				(((v679.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v676);
				return;
			} else {
				return;
			}
		}
	}
}

/// `text_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeb350b00630e423(cx: Cx, k: R<1>, a0: u64) -> i32 {
	let mut v0: R<1>;
	let mut v8: i32;
	let mut v9: R<1>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v31: i32;
	let mut v35: u32;
	let mut v32: bool;
	let mut v40: i32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v51: i32;
	'b10: {
		'b5: {
			v0 = k;
			v8 = 0i32;
			v9 = R([vdupq_n_u32(0); 1]);
			v15 = a0.wrapping_add(36u64);
			v16 = (((v15 as u64)) as *const u32).read_unaligned();
			v17 = a0.wrapping_add(32u64);
			v18 = (((v17 as u64)) as *const u32).read_unaligned();
			if ((v16 == v18)) {
				v21 = a0.wrapping_add(24u64);
				v23 = i4b87baa63414af86(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, a0, v21, a0.wrapping_add(28u64));
				(((v17 as u64)) as *mut u32).write_unaligned((words1(v23)[last(&v0)] as u32));
				(((v15 as u64)) as *mut u32).write_unaligned(0u32);
				v26 = (((v17 as u64)) as *const u32).read_unaligned();
				if ((v26 == 0u32)) {
					(v30, v31) = (v9, (-1i64 as i32));
					break 'b5;
				} else {
					v35 = (((v17 as u64)) as *const u32).read_unaligned();
					if ((v35 == 4294967295u32)) {
						v40 = (-2i64 as i32);
						break 'b10;
					} else {
						(v30, v31) = (v0, v8);
						break 'b5;
					}
				}
			} else {
				(v30, v31) = (v0, v8);
				break 'b5;
			}
		}
		v32 = any(&v30);
		if v32 {
			v43 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v15 as u64)) as *const u32).read_unaligned();
			(((v15 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
			v51 = if any(&v30) { ((((v43.wrapping_shr(8u32.wrapping_mul(v44) as u32) & 255u32)) as i32)) } else { v31 };
			v40 = v51;
			break 'b10;
		} else {
			v40 = v31;
			break 'b10;
		}
	}
	return v40;
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieef0ac403bdfc1d6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
			v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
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
			v54 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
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
			v77 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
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
			v100 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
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
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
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
			v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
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
			v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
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
			v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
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

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief0453d77d9ac769(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `ch_first2`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief0feec27a8945a9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v19 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla(cx.fp as u64 + 6400, 352);
			v12 = fla(cx.fp as u64 + 17664, 352);
			if986ce9ee5d585f6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
			v14 = fla(cx.fp as u64 + 59392, 352);
			cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 59392), &v0, 352);
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 17664), &v0, 352);
			v17 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v11);
			v19 = v17;
			break 'b3;
		}
	}
	return v19;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief137c3967594e58(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = fla(cx.fp as u64 + 9728, 48);
				cpy(at((cx.fp as u64 + 9728), iota(0), 48), [(v43 as u64); 8], &v40, 48);
				v46 = fla(cx.fp as u64 + 9760, 48);
				v47 = ld_u32(((cx.fp as u64 + 9760)) as *const u8, iota(0), 48);
				v48 = cle_r(v47, splat(1u32 as u32));
				v49 = v48;
				v50 = bic_r(v40, v49);
				v51 = fla(cx.fp as u64 + 9764, 48);
				v52 = ld_u32(((cx.fp as u64 + 9764)) as *const u8, iota(0), 48);
				v56 = ceq_r(orr_r(v48, ceq_r(v52, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					v65 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v68 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v57, v65), 1);
					v69 = bsl_r(v57, v68, v39);
					v70 = orr_r(v38, v57);
					(v73, v74) = (v70, v69);
					break 'b9;
				} else {
					(v73, v74) = (v38, v39);
					break 'b9;
				}
			}
			v75 = bic_r(v40, v73);
			v76 = any(&v75);
			if v76 {
				v78 = ia3a61c4f80751619(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v75, v17, a1, a2, a3);
				v79 = bsl_r(v75, v78, v74);
				v61 = v79;
				break 'b8;
			} else {
				v61 = v74;
				break 'b8;
			}
		} else {
			v61 = v39;
			break 'b8;
		}
	}
	return v61;
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief44711e1af2c529(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief4f0b6d3379ca5e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: R<1>;
	let mut v57: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v80: R<1>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words1(v34); stj_u32(v2, mul_r(v44, a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words1(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `merge_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief53be6236314821(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: u32;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 55296);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 208);
					v124 = fla(cx.fp as u64 + 26624, 208);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 57856, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v120, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v120, 208);
					v131 = fla(cx.fp as u64 + 33280, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20172, 208);
					v136 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v137 = fla(cx.fp as u64 + 35328, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 41472, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v120, 64);
						break 'b12;
					} else {
						i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 41472, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v120, 64);
						break 'b12;
					}
				}
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v120, 64);
				v154 = lda_u32(v132, v120);
				v155 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v154);
				v156 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v157 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v158 = fla(cx.fp as u64 + 33296, 64);
				v159 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
				v160 = fla(cx.fp as u64 + 33300, 64);
				v161 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
				v162 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v163 = (((cx.fp as u64 + 33296).wrapping_add(first(&v120) as u64 * 64)) as *const u32).read_unaligned();
				i1065b67dd26c0c3f(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v123, v156, 12u32, v157, v163, v161, v162, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ib38fe8d314b9c1ca(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief9724c92dae93b4(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v120: u64;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v131: u64;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	'b5: {
		v7 = k;
		v19 = (l64(a0)[first(&v7)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v7, v21);
		v23 = (l64(a3)[first(&v7)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v7, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = fla(cx.fp as u64 + 7424, 208);
				v31 = fla(cx.fp as u64 + 14080, 208);
				v32 = any(&v22);
				if v32 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, a1, a2, true);
					v39 = fla(cx.fp as u64 + 59392, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 59392), &v7, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v19, a1, a2, true);
					v43 = fla(cx.fp as u64 + 59392, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 59392), &v7, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v7, 208);
				v47 = fla(cx.fp as u64 + 20736, 64);
				v48 = a1.wrapping_add(4u64);
				v49 = (((v48 as u64)) as *const u32).read_unaligned();
				v50 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, splat(v49 as u32));
				v51 = fla(cx.fp as u64 + 7628, 208);
				v52 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v53 = fla(cx.fp as u64 + 22784, 64);
				v54 = (l64(v50)[first(&v7)] as u64);
				v56 = eq64(v50, splat64(v54 as u64));
				v57 = bic_r(v7, v56);
				v58 = any(&v57);
				if v58 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v50, v52);
					v61 = fla(cx.fp as u64 + 43008, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 43008), &v7, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v54, v52);
					v65 = fla(cx.fp as u64 + 43008, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 43008), &v7, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v7, 64);
			v69 = (((v48 as u64)) as *const u32).read_unaligned();
			v70 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, splat(v69 as u32));
			v71 = fla(cx.fp as u64 + 39936, 64);
			cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 20736), &v7, 64);
			v73 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v75 = lda_u32(add64(v73, splat64(8u64 as u64)), v7);
			v77 = cne_r(v75, splat(0u32 as u32));
			v78 = and_r(v7, v77);
			v79 = bic_r(v7, v78);
			v80 = any(&v79);
			if v80 {
				'b14: {
					v82 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 20736), &v79, 64);
					v84 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v86 = lda_u32(add64(v84, splat64(0u64 as u64)), v79);
					v87 = add64(v82, splat64(24u64 as u64));
					v88 = lda_u32(v87, v79);
					v90 = cge_r(v88, v86);
					v91 = and_r(v79, v90);
					v92 = bic_r(v79, v91);
					v93 = any(&v92);
					if v93 {
						v96 = mul_r(splat(16u32 as u32), v88);
						sta_u32(v87, v92, v96);
						v98 = add64(v82, splat64(28u64 as u64));
						v99 = lda_u32(v98, v92);
						sta_u32(v98, v92, eor_r(v99, splat(1u32 as u32)));
						v103 = bsl_r(v92, clt_r(v96, v86), splat(if false { u32::MAX } else { 0 }));
						v106 = v103;
						break 'b14;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b14;
					}
				}
				'b17: {
					v107 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v108 = fla(cx.fp as u64 + 25600, 216);
					v109 = (l64(v30)[first(&v79)] as u64);
					v111 = eq64(v30, splat64(v109 as u64));
					v112 = bic_r(v79, v111);
					v113 = any(&v112);
					if v113 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v30);
						v116 = fla(cx.fp as u64 + 55296, 216);
						cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 55296), &v79, 216);
						break 'b17;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v109);
						v120 = (cx.fp as u64 + 55296);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), [(v120 as u64); 8], &v79, 216);
						break 'b17;
					}
				}
				'b20: {
					v123 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v124 = fla(cx.fp as u64 + 32512, 216);
					if v113 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v30);
						v127 = fla(cx.fp as u64 + 55296, 216);
						cpyb((cx.fp as u64 + 32512), (cx.fp as u64 + 55296), &v79, 216);
						break 'b20;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v109);
						v131 = (cx.fp as u64 + 55296);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), [(v131 as u64); 8], &v79, 216);
						break 'b20;
					}
				}
				'b23: {
					v135 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v136 = add_r(v123, v135);
					cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 20736), &v79, 64);
					v138 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v140 = lda_u32(add64(v138, splat64(4u64 as u64)), v79);
					v141 = mul_r(v136, v140);
					v142 = add64(v107, splat64(32u64 as u64));
					v143 = lda_u32(v142, v79);
					v145 = cge_r(v143, v141);
					v146 = and_r(v79, v145);
					v147 = bic_r(v79, v146);
					v148 = any(&v147);
					if v148 {
						v150 = mul_r(splat(16u32 as u32), v143);
						sta_u32(v142, v147, v150);
						v152 = add64(v107, splat64(36u64 as u64));
						v153 = lda_u32(v152, v147);
						sta_u32(v152, v147, eor_r(v153, splat(1u32 as u32)));
						v157 = bsl_r(v147, clt_r(v150, v141), splat(if false { u32::MAX } else { 0 }));
						v160 = v157;
						break 'b23;
					} else {
						v160 = splat(if false { u32::MAX } else { 0 });
						break 'b23;
					}
				}
				v162 = bsl_r(v79, orr_r(v106, v160), splat(if false { u32::MAX } else { 0 }));
				v36 = v162;
				break 'b5;
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = i55185ac3ce0e8f68(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v19, a1, a2, v23, a4, a5);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefbe33b77541400f(cx: Cx) {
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
	ib38fe8d314b9c1ca(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefcd9f53875c21b6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: R<1>, a8: u64, a9: R<1>, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v36: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v55: R<1>;
	let mut v59: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v61: u32;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v69: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v82: u32;
	let mut v102: R<1>;
	let mut v109: R<1>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla(cx.fp as u64 + 8192, 352);
	v24 = fla(cx.fp as u64 + 19456, 352);
	i972a413b442f535d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v22, a2, a4);
	v26 = fla(cx.fp as u64 + 61440, 352);
	cpyb((cx.fp as u64 + 19456), (cx.fp as u64 + 61440), &v2, 352);
	cpyb((cx.fp as u64 + 8192), (cx.fp as u64 + 19456), &v2, 352);
	v29 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v23);
	(v31, v32, v33) = (v2, v29, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = cne_r(v32, splat(4294967295u32 as u32));
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b11: {
						v44 = icfd90cba3497794e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, a0, a1, v32);
						v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
						v47 = and_r(v40, v46);
						v48 = bic_r(v40, v47);
						v49 = any(&v48);
						if v49 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v49 {
											if ((0u32 < a3)) {
												v61 = 0u32;
												'l22: loop {
													v62 = add_r(a7, v33);
													v63 = i440d407ab6ad1878(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, a0, v22, v32, v61);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, splat64(a6 as u64), v62, splat(v61 as u32), v63);
													if v49 {
														v82 = v61.wrapping_add(1u32);
														if v49 {
															if ((v82 < a3)) {
																v61 = v82;
																continue 'l22;
															} else {
																break 'b19;
															}
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v66 = add_r(a7, v33);
									v68 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v66);
									{ let i = words1(v69); stj_u32(v48, a5, |j| ((0u64.wrapping_add((v68 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v48, splat64(a6 as u64), v66, a5);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b23: {
								v59 = (a8 != 0u64);
								if v59 {
									v92 = bsl_r(v48, ceq_r(a5, splat(a10 as u32)), splat(if v59 { u32::MAX } else { 0 }));
									v95 = v92;
									break 'b23;
								} else {
									v95 = splat(if v59 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v96 = v95;
								v97 = and_r(v48, v96);
								v98 = any(&v97);
								if v98 {
									v102 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v33)));
									{ let i = words1(v102); stj_u64(v97, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v109 = bsl_r(v48, add_r(v33, splat(1u32 as u32)), v33);
							v55 = v109;
							break 'b11;
						} else {
							v55 = v33;
							break 'b11;
						}
					}
					if v41 {
						v111 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, v23);
						v112 = bsl_r(v40, v111, v32);
						(v31, v32, v33) = (v40, v112, v55);
						continue 'l1;
					} else {
						v36 = v55;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefd5c3f2215ee702(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefd6070c59ce8ce2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u32;
	let mut v156: u64;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	v7 = k;
	v49 = (l64(a3)[first(&v7)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v7, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 40960);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v7, v63);
		v65 = bic_r(v7, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(8u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v129 = fla(cx.fp as u64 + 19968, 48);
					v131 = lda_u32(add64(v78, splat64(4u64 as u64)), v126);
					v132 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v126, v55, v131);
					v134 = lda_u32(add64(v84, splat64(12u64 as u64)), v126);
					v136 = lda_u32(add64(v84, splat64(8u64 as u64)), v126);
					v137 = fla(cx.fp as u64 + 21504, 48);
					v138 = (l64(v132)[first(&v126)] as u64);
					v140 = eq64(v132, splat64(v138 as u64));
					v141 = bic_r(v126, v140);
					v142 = any(&v141);
					if v142 {
						v145 = (l64(v78)[first(&v126)] as u64);
						v146 = (words1(v134)[first(&v126)] as u32);
						v147 = (words1(v136)[first(&v126)] as u32);
						i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v126, v145, v132, splat64(0u64 as u64), 2u32, v146, v147);
						v149 = fla(cx.fp as u64 + 27136, 48);
						cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 27136), &v126, 48);
						break 'b12;
					} else {
						v152 = (l64(v78)[first(&v126)] as u64);
						v153 = (words1(v134)[first(&v126)] as u32);
						v154 = (words1(v136)[first(&v126)] as u32);
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v126, v152, v138, 0u64, 2u32, v153, v154);
						v156 = (cx.fp as u64 + 27136);
						cpy(at((cx.fp as u64 + 21504), iota(0), 48), [(v156 as u64); 8], &v126, 48);
						break 'b12;
					}
				}
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 21504), &v126, 48);
				v160 = if611ac99791f9739(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v126, v129, v97);
				v162 = ceq_r(v160, R([vdupq_n_u32(0); 1]));
				v163 = and_r(v126, v162);
				v164 = orr_r(v125, v163);
				v165 = bic_r(v126, v164);
				v166 = any(&v165);
				if v166 {
					v169 = lda_u32(add64(v78, splat64(40u64 as u64)), v165);
					v170 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v165, v55, v169);
					v172 = { let a = l64(add64(v170, splat64(320u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v165); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					sta_u32(add64(v170, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v172)), R([vdupq_n_u32(0); 1]))), v165, v97);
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
		i896d48fffbb4c817(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `atoms_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefec81c5030ed38a(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v19: i32;
	let mut v20: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v19 = v14.wrapping_add(v17.wrapping_mul((8i64 as i32)));
	v20 = (v19 as u32);
	v22 = add_r(splat(v20 as u32), mul_r(splat(8u32 as u32), a1));
	v25 = ld_u32((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v22), 1);
	return v25;
}

/// `work_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0673af4fd783d13(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v67: u32;
	let mut v68: u64;
	let mut v71: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v79: u32;
	let mut v80: u64;
	let mut v84: u32;
	let mut v85: u64;
	let mut v87: u64;
	v1 = k;
	v8 = (cx.fp as u64 + 512);
	v9 = (!63u32);
	(((v8 as u64)) as *mut u64).write_unaligned(a0.wrapping_add(((((623u32 & v9)) as u64))));
	v14 = (cx.fp as u64 + 520);
	(((v14 as u64)) as *mut u32).write_unaligned(a1);
	v16 = (cx.fp as u64 + 524);
	(((v16 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	v21 = (cx.fp as u64 + 528);
	(((v21 as u64)) as *mut u32).write_unaligned(64u32);
	v23 = 4u32.wrapping_mul(a1);
	v26 = (64u32.wrapping_add(v23).wrapping_add(63u32) & v9);
	v27 = (cx.fp as u64 + 532);
	(((v27 as u64)) as *mut u32).write_unaligned(v26);
	v31 = (v26.wrapping_add(v23).wrapping_add(63u32) & v9);
	v32 = (cx.fp as u64 + 536);
	(((v32 as u64)) as *mut u32).write_unaligned(v31);
	v36 = (v31.wrapping_add(v23).wrapping_add(63u32) & v9);
	v37 = (cx.fp as u64 + 540);
	(((v37 as u64)) as *mut u32).write_unaligned(v36);
	v39 = (((v16 as u64)) as *const u32).read_unaligned();
	v44 = (v36.wrapping_add(4u32.wrapping_mul(v39.wrapping_add(1u32))).wrapping_add(63u32) & v9);
	v45 = (cx.fp as u64 + 544);
	(((v45 as u64)) as *mut u32).write_unaligned(v44);
	v47 = (((v16 as u64)) as *const u32).read_unaligned();
	v52 = (v44.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))).wrapping_add(63u32) & v9);
	v53 = (cx.fp as u64 + 548);
	(((v53 as u64)) as *mut u32).write_unaligned(v52);
	v57 = (v52.wrapping_add(v23).wrapping_add(63u32) & v9);
	v58 = (cx.fp as u64 + 552);
	(((v58 as u64)) as *mut u32).write_unaligned(v57);
	v62 = (v57.wrapping_add(v23).wrapping_add(63u32) & v9);
	v63 = (cx.fp as u64 + 556);
	(((v63 as u64)) as *mut u32).write_unaligned(v62);
	v67 = (v62.wrapping_add(v23).wrapping_add(63u32) & v9);
	v68 = (cx.fp as u64 + 560);
	(((v68 as u64)) as *mut u32).write_unaligned(v67);
	v71 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v74 = (v67.wrapping_add(v71).wrapping_add(63u32) & v9);
	v75 = (cx.fp as u64 + 564);
	(((v75 as u64)) as *mut u32).write_unaligned(v74);
	v79 = (v74.wrapping_add(v23).wrapping_add(63u32) & v9);
	v80 = (cx.fp as u64 + 568);
	(((v80 as u64)) as *mut u32).write_unaligned(v79);
	v84 = (v79.wrapping_add(v71).wrapping_add(63u32) & v9);
	v85 = (cx.fp as u64 + 572);
	(((v85 as u64)) as *mut u32).write_unaligned(v84);
	v87 = (cx.fp as u64 + 3072);
	{ let f = [(v8 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v87 as u64) as *mut u8, 64); }
	return ;
}

/// `drop_parts_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0722583c234fe3d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b5: {
		v4 = k;
		v15 = (l64(a0)[first(&v4)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v4, v17);
		v19 = (l64(a3)[first(&v4)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				if ((((v27.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v37 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v38 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v37 as u32));
					v40 = lda_u32(add64(v38, splat64(320u64 as u64)), v4);
					v41 = add_r(splat(320u32 as u32), v40);
					v43 = lda_u32(add64(v38, splat64(616u64 as u64)), v4);
					v45 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v41, v43).0[r], vdupq_n_s32(-2))));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = cgt_r(v48, splat(0u32 as u32));
			v51 = and_r(v4, v50);
			v52 = bsl_r(v51, v48, splat(0u32 as u32));
			v34 = v52;
			break 'b5;
		} else {
			v32 = if9352e0f58893e3a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v15, a1, a2, v19, a4, a5);
			v34 = splat(v32 as u32);
			break 'b5;
		}
	}
	return v34;
}

/// `runs_net`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0a3fd1da431a65b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32(add64(a0, add64(v12, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v1);
			v19 = if5e2d9be170ab347(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v18);
			v23 = v19;
			break 'b3;
		} else {
			v21 = i3273add54b1f5b3e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `ord_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0cc82349fdd52a5(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	'b4: {
		v1 = k;
		v7 = 0u32;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = and_r(a2, splat(((!63u32)) as u32));
			v18 = add_r(v17, splat(64u32 as u32));
			v20 = clt_r(v18, splat(a1 as u32));
			v21 = bic_r(v1, v20);
			v22 = bsl_r(v21, splat(a1 as u32), v18);
			(v28, v29, v30, v31) = (v1, v17, splat(v7 as u32), v17);
			'l3: loop {
				v32 = any(&v28);
				if v32 {
					v35 = clt_r(v29, v22);
					v36 = and_r(v28, v35);
					v37 = any(&v36);
					if v37 {
						'b11: {
							v40 = cne_r(v29, a2);
							v41 = v40;
							v42 = and_r(v36, v41);
							v43 = any(&v42);
							if v43 {
								v46 = add64(a0, splat64(44u64 as u64));
								v47 = lda_u32(v46, v42);
								v48 = add_r(v47, v29);
								v49 = lda_u32(v46, v42);
								v51 = i5c05f390daba6824(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v42, a0, v48, add_r(v49, a2));
								v52 = bsl_r(v42, v51, v40);
								v55 = v52;
								break 'b11;
							} else {
								v55 = v40;
								break 'b11;
							}
						}
						v56 = v55;
						v57 = and_r(v36, v56);
						v58 = bic_r(v36, v56);
						v60 = bsl_r(v58, splat(0u32 as u32), bsl_r(v57, splat(1u32 as u32), v30));
						v62 = bsl_r(v36, add_r(v31, v60), v31);
						if v37 {
							v65 = bsl_r(v36, add_r(v29, splat(1u32 as u32)), v29);
							(v28, v29, v30, v31) = (v36, v65, v60, v62);
							continue 'l3;
						} else {
							v26 = v62;
							break 'b4;
						}
					} else {
						v26 = v31;
						break 'b4;
					}
				} else {
					v26 = v31;
					break 'b4;
				}
			}
		} else {
			v24 = i8133ea3b586955e1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `wave_source_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0ce8397a05e42b7(cx: Cx) {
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
	i51a529620de04c3e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_count_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0db60c69d12bb91(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 208);
				v21 = fla(cx.fp as u64 + 14080, 208);
				v22 = any(&v12);
				if v22 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v1, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, false);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v1, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v1, 208);
				v37 = fla(cx.fp as u64 + 20736, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = fla(cx.fp as u64 + 20748, 64);
			v62 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
			v26 = v62;
			break 'b5;
		} else {
			v24 = icc22d37e7ff4568d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `cache_index_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0e275549d887948(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v4 = k;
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
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64 + 1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i9e8955a00d9091ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `replace_rows_replace_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if131d38a3dba9d1b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if19c5866b68d99b7(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v47 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = i1a0a0d277da17bd8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}


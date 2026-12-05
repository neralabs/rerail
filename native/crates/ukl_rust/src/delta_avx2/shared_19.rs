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
pub(super) unsafe fn i3ab3f5cd96e43695(cx: Cx) {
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
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v218: u32;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: u32;
	let mut v248: u32;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v256: R<2>;
	let mut v261: R<1>;
	let mut v262: u32;
	let mut v263: R<1>;
	let mut v259: R<2>;
	let mut v301: R<1>;
	let mut v302: u32;
	let mut v303: R<1>;
	let mut v467: R<2>;
	let mut v468: u64;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v471: u32;
	let mut v477: R<2>;
	let mut v478: u64;
	let mut v482: u64;
	let mut v484: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v493: u64;
	let mut v495: u32;
	let mut v498: u32;
	let mut v279: R<1>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v286: u32;
	let mut v288: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v501: u32;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v506: u64;
	let mut v526: u64;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v299: bool;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: u32;
	let mut v530: R<2>;
	let mut v531: u32;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v554: R<2>;
	let mut v555: u32;
	let mut v652: R<2>;
	let mut v653: u64;
	let mut v654: R<2>;
	let mut v655: R<1>;
	let mut v656: u32;
	let mut v660: u64;
	let mut v661: u64;
	let mut v663: R<2>;
	let mut v664: u64;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v434: R<2>;
	let mut v435: R<1>;
	let mut v436: u32;
	let mut v437: u32;
	let mut v438: u32;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v352: R<1>;
	let mut v353: u32;
	let mut v354: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<1>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: u32;
	let mut v563: R<1>;
	let mut v566: R<2>;
	let mut v569: R<1>;
	let mut v572: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v409: u32;
	let mut v384: R<2>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v393: R<2>;
	let mut v397: u32;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v400: u32;
	let mut v401: u32;
	let mut v581: u32;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: u64;
	let mut v609: R<2>;
	let mut v610: u64;
	let mut v611: R<2>;
	let mut v404: u64;
	let mut v405: u32;
	let mut v407: u32;
	let mut v585: u32;
	let mut v590: u32;
	let mut v592: u64;
	let mut v596: u32;
	let mut v598: u64;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: u64;
	let mut v606: u32;
	let mut v613: R<2>;
	let mut v617: R<2>;
	let mut v619: R<2>;
	let mut v621: R<2>;
	let mut v624: bool;
	let mut v420: u32;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v634: R<2>;
	let mut v635: u64;
	let mut v636: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: u64;
	let mut v646: u64;
	let mut v647: u32;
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
				ic7ae3f4e95abbb5a(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, v95, v109, v112, true);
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
			'b32: {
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
				i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v12, splat64(v200 as u64), v167, splat(v206 as u32));
				v209 = fla(cx.fp as u64 + 79872, 104);
				cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 79872), &v12, 104);
				cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v12, 104);
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v12, 64);
				v213 = fla(cx.fp as u64 + 59904, 64);
				cpyb((cx.fp as u64 + 59904), (cx.fp as u64 + 54272), &v12, 64);
				v215 = ld_u64(((cx.fp as u64 + 59904)) as *const u8, iota(0), 64);
				v216 = (((cx.fp as u64 + 59904).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v218 = (((v216.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v218)) {
					(v221, v222, v223, v224, v225, v226, v227) = (0u32, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32);
					'l31: loop {
						'b46: {
							v228 = add_r(splat(v221 as u32), v93);
							v230 = clt_r(v228, splat(v218 as u32));
							v231 = bic_r(v12, v230);
							v232 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v233 = fla(cx.fp as u64 + 54324, 64);
							v234 = ld_u32(((cx.fp as u64 + 54324)) as *const u8, iota(0), 64);
							v235 = mul_r(splat(4u32 as u32), v228);
							v239 = lda_u32(add64(v232, cat_w(add_r(v234, v235), R([vdupq_n_u32(0); 1]))), v230);
							v241 = bsl_r(v231, splat(0u32 as u32), bsl_r(v230, v239, v222));
							v242 = fla(cx.fp as u64 + 58880, 8);
							v243 = and_r(v93, splat(7));
							v244 = R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-3))));
							v245 = v94.checked_div(8u32).unwrap_or(0);
							if ((v245 <= 1u32)) {
								v256 = fla(cx.fp as u64 + 61952, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
								(v261, v262, v263) = (v241, 1u32, v223);
								'l37: loop {
									v264 = { let v = words1(v261); let l = words1(splat(v262 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v265 = iota(cx.lid0 % 32);
									v267 = cge_r(v265, splat(v262 as u32));
									v268 = bic_r(v12, v267);
									v270 = bsl_r(v268, v261, bsl_r(v267, v264, v263));
									v272 = cge_r(v243, splat(v262 as u32));
									v274 = bsl_r(v272, add_r(v261, v270), v261);
									v275 = v262.wrapping_shl(1u32 as u32);
									if ((v275 < 8u32)) {
										(v261, v262, v263) = (v274, v275, v270);
										continue 'l37;
									} else {
										v279 = { let v = words1(v274); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v279; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
										v281 = fla(cx.fp as u64 + 61696, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v274, v241), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v284 = fla(cx.fp as u64 + 61700, 8);
										v285 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
										v286 = (((cx.fp as u64 + 61952).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v286 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v288 = fla(cx.fp as u64 + 62976, 8);
										cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 61696), &v12, 8);
										(v291, v292, v293, v294) = (v270, v224, v225, v226);
										break 'b46;
									}
								}
							} else {
								v259 = fla(cx.fp as u64 + 61952, 4);
								(v301, v302, v303) = (v241, 1u32, v224);
								'l38: loop {
									v304 = { let v = words1(v301); let l = words1(splat(v302 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v305 = iota(cx.lid0 % 32);
									v307 = cge_r(v305, splat(v302 as u32));
									v308 = bic_r(v12, v307);
									v310 = bsl_r(v308, v301, bsl_r(v307, v304, v303));
									v312 = cge_r(v243, splat(v302 as u32));
									v314 = bsl_r(v312, add_r(v301, v310), v301);
									v315 = v302.wrapping_shl(1u32 as u32);
									if ((v315 < 8u32)) {
										(v301, v302, v303) = (v314, v315, v310);
										continue 'l38;
									} else {
										'b53: {
											{ let v: R<1> = v314; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(8 * r), v.0[r]); } }
											v321 = ceq_r(v243, splat(7u32 as u32));
											v322 = any(&v321);
											if v322 {
												v326 = add64(splat64(v45 as u64), mul64(cat_w(v244, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v327 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
												{ let i = words1(v244); stj_u32(v321, v327, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b53;
											} else {
												break 'b53;
											}
										}
										'b78: {
											if ((v245 <= 8u32)) {
												v335 = clt_r(v243, splat(v245 as u32));
												v336 = bic_r(v12, v335);
												v340 = ld_u32(base_on(&v335, 0u64.wrapping_add((v45 as u64))), ix_on(v335, v243), 4);
												v342 = bsl_r(v336, splat(0u32 as u32), bsl_r(v335, v340, v225));
												(v352, v353, v354) = (v342, 1u32, v226);
												'l67: loop {
													v355 = { let v = words1(v352); let l = words1(splat(v353 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v357 = cge_r(v305, splat(v353 as u32));
													v358 = bic_r(v12, v357);
													v360 = bsl_r(v358, v352, bsl_r(v357, v355, v354));
													v362 = cge_r(v243, splat(v353 as u32));
													v364 = bsl_r(v362, add_r(v352, v360), v352);
													v365 = v353.wrapping_shl(1u32 as u32);
													if ((v365 < 8u32)) {
														(v352, v353, v354) = (v364, v365, v360);
														continue 'l67;
													} else {
														v369 = fla(cx.fp as u64 + 61696, 8);
														v370 = sub_r(v364, v342);
														v372 = { let v = words1(v370); let l = words1(and_r(v244, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v373 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v372, v373), v241), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v377 = fla(cx.fp as u64 + 61700, 8);
														v378 = { let v = words1(v364); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v378, |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v345, v346) = (v342, v360);
														break 'b78;
													}
												}
											} else {
												'b76: {
													if v124 {
														'b81: {
															if v124 {
																if ((0u32 < v245)) {
																	(v400, v401) = (0u32, 0u32);
																	'l84: loop {
																		v404 = v45.wrapping_add((((v400 as u64)).wrapping_mul(4u64)));
																		v405 = (((v404 as u64)) as *const u32).read_unaligned();
																		(((v404 as u64)) as *mut u32).write_unaligned(v401);
																		v407 = v401.wrapping_add(v405);
																		if v124 {
																			v420 = v400.wrapping_add(1u32);
																			if v124 {
																				if ((v420 < v245)) {
																					(v400, v401) = (v420, v407);
																					continue 'l84;
																				} else {
																					v409 = v407;
																					break 'b81;
																				}
																			} else {
																				v409 = v407;
																				break 'b81;
																			}
																		} else {
																			v409 = v407;
																			break 'b81;
																		}
																	}
																} else {
																	v409 = 0u32;
																	break 'b81;
																}
															} else {
																v409 = 0u32;
																break 'b81;
															}
														}
														(((v45.wrapping_add((((v245 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v409);
														break 'b76;
													} else {
														break 'b76;
													}
												}
												v384 = fla(cx.fp as u64 + 61696, 8);
												v388 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v244, 4);
												v389 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v388, v389), v241), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v393 = fla(cx.fp as u64 + 61700, 8);
												v397 = (((v45.wrapping_add((((v245 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v397 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v345, v346) = (v225, v226);
												break 'b78;
											}
										}
										v348 = fla(cx.fp as u64 + 61696, 8);
										v349 = fla(cx.fp as u64 + 62976, 8);
										cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 61696), &v12, 8);
										(v291, v292, v293, v294) = (v223, v310, v345, v346);
										break 'b46;
									}
								}
							}
						}
						'b59: {
							v295 = fla(cx.fp as u64 + 62976, 8);
							v296 = fla(cx.fp as u64 + 59136, 8);
							cpyb((cx.fp as u64 + 59136), (cx.fp as u64 + 62976), &v12, 8);
							cpyb((cx.fp as u64 + 58880), (cx.fp as u64 + 59136), &v12, 8);
							v299 = any(&v230);
							if v299 {
								'b64: {
									v429 = cne_r(v241, splat(0u32 as u32));
									v430 = and_r(v230, v429);
									v431 = any(&v430);
									if v431 {
										v441 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
										v442 = fla(cx.fp as u64 + 54328, 64);
										v443 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
										v444 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
										sta_u32(add64(v441, cat_w(add_r(v443, mul_r(splat(4u32 as u32), add_r(splat(v227 as u32), v444))), R([vdupq_n_u32(0); 1]))), v430, v228);
										break 'b64;
									} else {
										break 'b64;
									}
								}
								v453 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v454 = fla(cx.fp as u64 + 54296, 64);
								v455 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
								v458 = add64(v453, cat_w(add_r(v455, v235), R([vdupq_n_u32(0); 1])));
								v459 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
								sta_u32(v458, v230, sub_r(add_r(add_r(splat(v227 as u32), v459), v241), splat(1u32 as u32)));
								break 'b59;
							} else {
								break 'b59;
							}
						}
						v434 = fla(cx.fp as u64 + 58884, 8);
						v435 = ld_u32(((cx.fp as u64 + 58884)) as *const u8, iota(0), 8);
						v436 = (((cx.fp as u64 + 58884).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
						v437 = v227.wrapping_add(v436);
						v438 = v221.wrapping_add(v94);
						if ((v438 < v218)) {
							(v221, v222, v223, v224, v225, v226, v227) = (v438, v241, v291, v292, v293, v294, v437);
							continue 'l31;
						} else {
							v248 = v437;
							break 'b32;
						}
					}
				} else {
					v248 = 0u32;
					break 'b32;
				}
			}
			'b39: {
				v250 = cne_r(v93, splat(0u32 as u32));
				v251 = bic_r(v12, v250);
				v252 = any(&v251);
				if v252 {
					v467 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v468 = (((cx.fp as u64 + 54272).wrapping_add(first(&v251) as u64 * 64)) as *const u64).read_unaligned();
					v469 = fla(cx.fp as u64 + 54328, 64);
					v470 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
					v471 = (((cx.fp as u64 + 54328).wrapping_add(first(&v251) as u64 * 64)) as *const u32).read_unaligned();
					(((v468.wrapping_add(((v471.wrapping_add(4u32.wrapping_mul(v248)) as u64))) as u64)) as *mut u32).write_unaligned(v218);
					v477 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v478 = (((cx.fp as u64 + 54272).wrapping_add(first(&v251) as u64 * 64)) as *const u64).read_unaligned();
					(((v478.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v248);
					v482 = (((v196.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v484 = i1899f3445df6aa08(Cx { fp: cx.fp.wrapping_add(59904), ..cx }, v251, v196, v120, 1u32, ((v482 as u32)), v248);
					break 'b39;
				} else {
					break 'b39;
				}
			}
			'b50: {
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v12, 64);
				v488 = fla(cx.fp as u64 + 56320, 104);
				cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 46848), &v12, 104);
				v490 = fla(cx.fp as u64 + 63488, 64);
				cpyb((cx.fp as u64 + 63488), (cx.fp as u64 + 54272), &v12, 64);
				v492 = ld_u64(((cx.fp as u64 + 63488)) as *const u8, iota(0), 64);
				v493 = (((cx.fp as u64 + 63488).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v495 = (((v493.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v498 = v495.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v498)) {
					(v501, v502, v503, v504, v505, v506) = (0u32, splat64(v56 as u64), splat(v47 as u32), splat(v47 as u32), splat64(v56 as u64), 0u64);
					'l49: loop {
						v507 = add_r(splat(v501 as u32), v93);
						v509 = clt_r(v507, splat(v498 as u32));
						v510 = bic_r(v12, v509);
						v511 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
						v512 = fla(cx.fp as u64 + 56332, 104);
						v513 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
						v514 = mul_r(splat(8u32 as u32), v507);
						v518 = lda_u64(add64(v511, cat_w(add_r(v513, v514), R([vdupq_n_u32(0); 1]))), v509);
						v520 = bsl_w(v510, splat64(0u64 as u64), bsl_w(v509, v518, v502));
						v521 = fla(cx.fp as u64 + 61696, 16);
						v522 = and_r(v93, splat(7));
						v523 = R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-3))));
						v524 = v94.checked_div(8u32).unwrap_or(0);
						(v530, v531, v532, v533) = (v520, 1u32, v503, v504);
						'l54: loop {
							v534 = lo::<1, 2>(v530);
							v535 = { let v = words1(v534); let l = words1(splat(v531 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v536 = iota(cx.lid0 % 32);
							v538 = cge_r(v536, splat(v531 as u32));
							v539 = bic_r(v12, v538);
							v541 = bsl_r(v539, v534, bsl_r(v538, v535, v532));
							v543 = lo::<1, 2>(shr64(v530, (32u64 as u32) % 64));
							v544 = { let v = words1(v543); let l = words1(splat(v531 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v546 = bsl_r(v539, v543, bsl_r(v538, v544, v533));
							v548 = shl64(cat_w(v546, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
							v550 = orr_r(v548, cat_w(v541, R([vdupq_n_u32(0); 1])));
							v552 = cge_r(v522, splat(v531 as u32));
							v554 = bsl_w(v552, add64(v530, v550), v530);
							v555 = v531.wrapping_shl(1u32 as u32);
							if ((v555 < 8u32)) {
								(v530, v531, v532, v533) = (v554, v555, v541, v546);
								continue 'l54;
							} else {
								'b77: {
									v560 = ceq_r(v522, splat(7u32 as u32));
									v561 = any(&v560);
									if v561 {
										v563 = mul_r(splat(2u32 as u32), v523);
										v566 = add64(splat64(v46 as u64), mul64(cat_w(v563, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v563); stj_u32(v560, (lo::<1, 2>(v554)), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v569 = add_r(v563, splat(1u32 as u32));
										v572 = add64(splat64(v46 as u64), mul64(cat_w(v569, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v569); stj_u32(v560, (lo::<1, 2>(shr64(v554, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b77;
									} else {
										break 'b77;
									}
								}
								'b86: {
									if ((0u32 < v524)) {
										(v581, v582, v583, v584) = (0u32, v505, splat64(0u64 as u64), 0u64);
										'l85: loop {
											v585 = 2u32.wrapping_mul(v581);
											v590 = (((v46.wrapping_add((((v585.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v592 = ((v590 as u64)).wrapping_shl(32u64 as u32);
											v596 = (((v46.wrapping_add((((v585 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v598 = (v592 | ((v596 as u64)));
											v600 = clt_r(splat(v581 as u32), v523);
											v601 = bic_r(v12, v600);
											v603 = bsl_w(v601, splat64(0u64 as u64), bsl_w(v600, splat64(v598 as u64), v582));
											v604 = add64(v583, v603);
											v605 = v584.wrapping_add(v598);
											v606 = v581.wrapping_add(1u32);
											if ((v606 < v524)) {
												(v581, v582, v583, v584) = (v606, v603, v604, v605);
												continue 'l85;
											} else {
												(v609, v610, v611) = (v604, v605, v603);
												break 'b86;
											}
										}
									} else {
										(v609, v610, v611) = (splat64(0u64 as u64), 0u64, v505);
										break 'b86;
									}
								}
								'b95: {
									v613 = fla(cx.fp as u64 + 66048, 16);
									{ let i = words1(iota(0)); stjf_u64(sub64(add64(v609, v554), v520), |j| (((cx.fp as u64 + 66048)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v617 = fla(cx.fp as u64 + 66056, 16);
									{ let i = words1(iota(0)); stjf_u64(splat64(v610 as u64), |j| (((cx.fp as u64 + 66056)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v619 = fla(cx.fp as u64 + 66560, 16);
									cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 66048), &v12, 16);
									v621 = fla(cx.fp as u64 + 62208, 16);
									cpyb((cx.fp as u64 + 62208), (cx.fp as u64 + 66560), &v12, 16);
									cpyb((cx.fp as u64 + 61696), (cx.fp as u64 + 62208), &v12, 16);
									v624 = any(&v509);
									if v624 {
										v630 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
										v631 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
										v634 = add64(v630, cat_w(add_r(v631, v514), R([vdupq_n_u32(0); 1])));
										v635 = (v506 as u64);
										v636 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 16);
										sta_u64(v634, v509, add64(splat64(v635 as u64), v636));
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v641 = fla(cx.fp as u64 + 61704, 16);
								v642 = ld_u64(((cx.fp as u64 + 61704)) as *const u8, iota(0), 16);
								v643 = (((cx.fp as u64 + 61704).wrapping_add(first(&v12) as u64 * 16)) as *const u64).read_unaligned();
								v646 = ((((v506 as u64)).wrapping_add(v643)) as u64);
								v647 = v501.wrapping_add(v94);
								if ((v647 < v498)) {
									(v501, v502, v503, v504, v505, v506) = (v647, v520, v541, v546, v611, v646);
									continue 'l49;
								} else {
									v526 = v646;
									break 'b50;
								}
							}
						}
					}
				} else {
					v526 = 0u64;
					break 'b50;
				}
			}
			if v252 {
				v652 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
				v653 = (((cx.fp as u64 + 56320).wrapping_add(first(&v251) as u64 * 104)) as *const u64).read_unaligned();
				v654 = fla(cx.fp as u64 + 56332, 104);
				v655 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
				v656 = (((cx.fp as u64 + 56332).wrapping_add(first(&v251) as u64 * 104)) as *const u32).read_unaligned();
				v660 = v653.wrapping_add(((v656.wrapping_add(8u32.wrapping_mul(v498)) as u64)));
				v661 = (v526 as u64);
				(((v660 as u64)) as *mut u64).write_unaligned(v661);
				v663 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v664 = (((cx.fp as u64 + 54272).wrapping_add(first(&v251) as u64 * 64)) as *const u64).read_unaligned();
				(((v664.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v661);
				return;
			} else {
				return;
			}
		}
	}
}

/// `text_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3acbde4079f80eac(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v12: u32;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v92: bool;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v128: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v165: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v197: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v174: bool;
	let mut v178: bool;
	let mut v186: bool;
	let mut v182: bool;
	let mut v190: bool;
	let mut v195: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = (l64(a0)[first(&v5)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v5, v25);
		v27 = (l64(a1)[first(&v5)] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v5, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v5)] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v5, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			v39 = lda_u32(a1, v5);
			v40 = add64(a0, splat64(12u64 as u64));
			v41 = lda_u32(v40, v5);
			v43 = cge_r(v39, v41);
			v44 = and_r(v5, v43);
			v45 = bic_r(v5, v44);
			v46 = any(&v45);
			if v46 {
				'b9: {
					v52 = lda_u64(a0, v45);
					v53 = lda_u32(a1, v45);
					sta_u32(a1, v45, add_r(v53, splat(1u32 as u32)));
					v58 = lda_u8(add64(v52, cat_w(v53, R([vdupq_n_u32(0); 1]))), v45);
					v59 = v58;
					v61 = cne_r(lda_u8(add64(a0, splat64(16u64 as u64)), v45), R([vdupq_n_u32(0); 1]));
					v62 = ceq_r(v61, R([vdupq_n_u32(0); 1]));
					v65 = orr_r(v62, cne_r(v59, splat(92u32 as u32)));
					v66 = and_r(v45, v65);
					v67 = any(&v66);
					if v67 {
						v71 = clt_r(v59, splat(128u32 as u32));
						v72 = bic_r(v66, v71);
						v74 = clt_r(v59, splat(224u32 as u32));
						v75 = bic_r(v72, v74);
						v77 = clt_r(v59, splat(240u32 as u32));
						v78 = bic_r(v75, v77);
						v81 = bsl_r(v72, bsl_r(v75, bsl_r(v78, splat(4u32 as u32), splat(3u32 as u32)), splat(2u32 as u32)), splat(1u32 as u32));
						sta_u32(a2, v66, v59);
						(v90, v91) = (v66, splat(1u32 as u32));
						'l8: loop {
							'b16: {
								v92 = any(&v90);
								if v92 {
									v98 = clt_r(v91, v81);
									v99 = v98;
									v100 = and_r(v90, v99);
									v101 = lda_u32(a1, v100);
									v102 = lda_u32(v40, v100);
									v105 = and_r(v98, clt_r(v101, v102));
									v106 = and_r(v90, v105);
									v107 = any(&v106);
									if v107 {
										v110 = lda_u64(a0, v106);
										v111 = lda_u32(a1, v106);
										sta_u32(a1, v106, add_r(v111, splat(1u32 as u32)));
										v116 = lda_u8(add64(v110, cat_w(v111, R([vdupq_n_u32(0); 1]))), v106);
										v117 = v116;
										v119 = R(core::array::from_fn(|r| vshlq_u32(v117.0[r], vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v91).0[r], vdupq_n_u32(31))))));
										v120 = lda_u32(a2, v106);
										sta_u32(a2, v106, orr_r(v120, v119));
										v123 = bic_r(v106, v44);
										v124 = any(&v123);
										if v124 {
											v128 = bsl_r(v123, add_r(v91, splat(1u32 as u32)), v91);
											(v90, v91) = (v123, v128);
											continue 'l8;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								} else {
									break 'b16;
								}
							}
							v94 = bic_r(v66, v44);
							v95 = bsl_r(v94, v81, splat(0u32 as u32));
							v96 = orr_r(v44, v94);
							(v85, v86) = (v96, v95);
							break 'b9;
						}
					} else {
						(v85, v86) = (v44, splat(0u32 as u32));
						break 'b9;
					}
				}
				v87 = bic_r(v45, v85);
				v88 = any(&v87);
				if v88 {
					'b21: {
						v131 = lda_u32(a1, v87);
						v132 = lda_u32(v40, v87);
						v134 = cge_r(v131, v132);
						v135 = and_r(v87, v134);
						v136 = any(&v135);
						if v136 {
							v139 = ibe3d04c85a3142ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v135, splat(92u32 as u32), a2);
							v140 = bsl_r(v135, v139, v86);
							v141 = orr_r(v85, v135);
							(v144, v145) = (v141, v140);
							break 'b21;
						} else {
							(v144, v145) = (v85, v86);
							break 'b21;
						}
					}
					v146 = bic_r(v87, v144);
					v147 = any(&v146);
					if v147 {
						v149 = lda_u64(a0, v146);
						v150 = lda_u32(a1, v146);
						sta_u32(a1, v146, add_r(v150, splat(1u32 as u32)));
						v155 = lda_u8(add64(v149, cat_w(v150, R([vdupq_n_u32(0); 1]))), v146);
						v156 = v155;
						(v159, v160, v161, v162) = (v146, v146, v145, splat(v12 as u32));
						'l24: loop {
							v163 = any(&v159);
							if v163 {
								'b41: {
									'b40: {
										'b38: {
											'b39: {
												'b37: {
													'b36: {
														v165 = (words1(v156)[first(&v159)] as u32);
														v167 = ceq_r(v156, splat(v165 as u32));
														v168 = and_r(v159, v167);
														v169 = bic_r(v159, v168);
														match v165 {
															34u32 => {
																v197 = any(&v168);
																if v197 {
																	v205 = ibe3d04c85a3142ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v168, splat(34u32 as u32), a2);
																	v206 = bsl_r(v168, v205, v161);
																	(v172, v173) = (v9, v206);
																	break 'b36;
																} else {
																	(v159, v160, v161, v162) = (v169, v168, v161, v162);
																	continue 'l24;
																}
															}
															92u32 => {
																(v172, v173) = (v168, v161);
																break 'b36;
															}
															110u32 => {
																(v176, v177) = (v168, v161);
																break 'b37;
															}
															114u32 => {
																(v184, v185) = (v168, v161);
																break 'b38;
															}
															116u32 => {
																(v180, v181) = (v168, v161);
																break 'b39;
															}
															117u32 => {
																(v188, v189) = (v168, v161);
																break 'b40;
															}
															_ => {
																(v192, v193, v194) = (v168, v161, v162);
																break 'b41;
															}
														}
													}
													v174 = any(&v172);
													if v174 {
														v209 = ibe3d04c85a3142ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v172, splat(92u32 as u32), a2);
														v210 = bsl_r(v172, v209, v173);
														(v176, v177) = (v9, v210);
														break 'b37;
													} else {
														(v159, v160, v161, v162) = (v169, v172, v173, v162);
														continue 'l24;
													}
												}
												v178 = any(&v176);
												if v178 {
													v213 = ibe3d04c85a3142ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, splat(10u32 as u32), a2);
													v214 = bsl_r(v176, v213, v177);
													(v180, v181) = (v9, v214);
													break 'b39;
												} else {
													(v159, v160, v161, v162) = (v169, v176, v177, v162);
													continue 'l24;
												}
											}
											v182 = any(&v180);
											if v182 {
												v217 = ibe3d04c85a3142ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, splat(9u32 as u32), a2);
												v218 = bsl_r(v180, v217, v181);
												(v184, v185) = (v9, v218);
												break 'b38;
											} else {
												(v159, v160, v161, v162) = (v169, v180, v181, v162);
												continue 'l24;
											}
										}
										v186 = any(&v184);
										if v186 {
											v221 = ibe3d04c85a3142ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v184, splat(13u32 as u32), a2);
											v222 = bsl_r(v184, v221, v185);
											(v188, v189) = (v9, v222);
											break 'b40;
										} else {
											(v159, v160, v161, v162) = (v169, v184, v185, v162);
											continue 'l24;
										}
									}
									v190 = any(&v188);
									if v190 {
										'b56: {
											v225 = i5f85d1ec0108910c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v188, a0, a1);
											v227 = ceq_r(v225, splat(4294967295u32 as u32));
											v228 = and_r(v188, v227);
											v229 = bic_r(v188, v227);
											v230 = bsl_r(v228, splat(4294967295u32 as u32), v162);
											v231 = any(&v229);
											if v231 {
												v234 = ibe3d04c85a3142ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v229, v225, a2);
												v235 = bsl_r(v229, v234, v230);
												v238 = v235;
												break 'b56;
											} else {
												v238 = v230;
												break 'b56;
											}
										}
										v239 = bsl_r(v188, v238, v189);
										(v192, v193, v194) = (v9, v239, v238);
										break 'b41;
									} else {
										(v159, v160, v161, v162) = (v169, v188, v189, v162);
										continue 'l24;
									}
								}
								v195 = any(&v192);
								if v195 {
									v241 = lda_u32(a1, v192);
									sta_u32(a1, v192, sub_r(v241, splat(1u32 as u32)));
									v244 = ibe3d04c85a3142ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v192, splat(92u32 as u32), a2);
									v245 = bsl_r(v192, v244, v193);
									(v159, v160, v161, v162) = (v169, v9, v245, v194);
									continue 'l24;
								} else {
									(v159, v160, v161, v162) = (v169, v192, v193, v194);
									continue 'l24;
								}
							} else {
								v50 = v161;
								break 'b5;
							}
						}
					} else {
						v50 = v145;
						break 'b5;
					}
				} else {
					v50 = v86;
					break 'b5;
				}
			} else {
				v50 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v48 = i4b87baa63414af86(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v23, v27, v32);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `due_to_merge`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3af596bf2cc5dae8(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v2, splat(a1 as u32), splat(a2 as u32), v6, splat(1u32 as u32));
			'l3: loop {
				v27 = any(&v22);
				if v27 {
					v30 = cne_r(v23, splat(4294967295u32 as u32));
					v31 = and_r(v22, v30);
					v32 = any(&v31);
					if v32 {
						v35 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, v23);
						v37 = lda_u32(add64(v35, splat64(360u64 as u64)), v31);
						v39 = lda_u32(add64(v35, splat64(364u64 as u64)), v31);
						v40 = add_r(v37, v39);
						v43 = cle_r(v24, R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-1)))));
						v44 = and_r(v31, v43);
						v45 = orr_r(v25, v44);
						v46 = bic_r(v31, v45);
						v47 = any(&v46);
						if v47 {
							'b13: {
								v51 = bsl_r(v46, add_r(v24, v40), v24);
								v53 = bsl_r(v46, add_r(v26, splat(1u32 as u32)), v26);
								v54 = fla(cx.fp as u64 + 7424, 80);
								v55 = (l64(a0)[first(&v46)] as u64);
								v57 = eq64(a0, splat64(v55 as u64));
								v58 = bic_r(v46, v57);
								v59 = any(&v58);
								if v59 {
									ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a0, v23);
									v63 = fla(cx.fp as u64 + 19456, 80);
									cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 19456), &v46, 80);
									break 'b13;
								} else {
									ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, v55, v23);
									v67 = fla(cx.fp as u64 + 19456, 80);
									cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 19456), &v46, 80);
									break 'b13;
								}
							}
							v71 = ld_u32(((cx.fp as u64 + 7424).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v72 = bsl_r(v46, v71, v23);
							(v22, v23, v24, v25, v26) = (v46, v72, v51, v45, v53);
							continue 'l3;
						} else {
							(v22, v23, v24, v25, v26) = (v46, v23, v24, v45, v26);
							continue 'l3;
						}
					} else {
						v20 = v26;
						break 'b4;
					}
				} else {
					v20 = v26;
					break 'b4;
				}
			}
		} else {
			v18 = i21ac3dd67e70dc17(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3afdca7933ad336a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v21: i64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v38: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v77: R<2>;
	let mut v63: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v78: R<1>;
	let mut v80: u64;
	let mut v81: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v94: u32;
	let mut v114: R<1>;
	let mut v121: R<1>;
	v2 = k;
	v21 = 0i64;
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = fla(cx.fp as u64 + 8192, 352);
	v25 = fla(cx.fp as u64 + 19456, 352);
	i972a413b442f535d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v23, a2, a4);
	v27 = fla(cx.fp as u64 + 61440, 352);
	cpyb((cx.fp as u64 + 19456), (cx.fp as u64 + 61440), &v2, 352);
	cpyb((cx.fp as u64 + 8192), (cx.fp as u64 + 19456), &v2, 352);
	v30 = ica8681224a3ae36d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v24);
	(v32, v33, v34, v35) = (v2, v30, splat(0u32 as u32), splat64(v21 as u64));
	'l1: loop {
		'b6: {
			v36 = any(&v32);
			if v36 {
				v41 = cne_r(v33, splat(4294967295u32 as u32));
				v42 = and_r(v32, v41);
				v43 = any(&v42);
				if v43 {
					'b11: {
						v46 = icfd90cba3497794e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, a0, a1, v33);
						v48 = ceq_r(v46, R([vdupq_n_u32(0); 1]));
						v49 = and_r(v42, v48);
						v50 = bic_r(v42, v49);
						v51 = any(&v50);
						if v51 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v51 {
											if ((0u32 < a3)) {
												(v65, v66) = (0u32, v35);
												'l22: loop {
													v67 = add_r(splat(a7 as u32), v34);
													v68 = i81773d5625caefbd(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, a0, v23, v33);
													v69 = fla(cx.fp as u64 + 38656, 80);
													ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, a0, v68);
													v71 = fla(cx.fp as u64 + 50688, 80);
													cpyb((cx.fp as u64 + 38656), (cx.fp as u64 + 50688), &v50, 80);
													v73 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, v69, v33, splat(v65 as u32));
													v74 = bsl_w(v50, v73, v66);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, splat64(a6 as u64), v67, splat(v65 as u32), v74);
													if v51 {
														v94 = v65.wrapping_add(1u32);
														if v51 {
															if ((v94 < a3)) {
																(v65, v66) = (v94, v74);
																continue 'l22;
															} else {
																v77 = v74;
																break 'b19;
															}
														} else {
															v77 = v74;
															break 'b19;
														}
													} else {
														v77 = v74;
														break 'b19;
													}
												}
											} else {
												v77 = v35;
												break 'b19;
											}
										} else {
											v77 = v35;
											break 'b19;
										}
									}
									v78 = add_r(splat(a7 as u32), v34);
									v80 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v81 = mul_r(splat(4u32 as u32), v78);
									{ let i = words1(v81); stj_u32(v50, a5, |j| ((0u64.wrapping_add((v80 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v50, splat64(a6 as u64), v78, a5);
									v62 = v77;
									break 'b14;
								} else {
									v62 = v35;
									break 'b14;
								}
							}
							'b23: {
								v63 = (a8 != 0u64);
								if v63 {
									v104 = bsl_r(v50, ceq_r(a5, splat(a10 as u32)), splat(if v63 { u32::MAX } else { 0 }));
									v107 = v104;
									break 'b23;
								} else {
									v107 = splat(if v63 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v108 = v107;
								v109 = and_r(v50, v108);
								v110 = any(&v109);
								if v110 {
									v114 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v34)));
									{ let i = words1(v114); stj_u64(v109, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v121 = bsl_r(v50, add_r(v34, splat(1u32 as u32)), v34);
							(v57, v58) = (v121, v62);
							break 'b11;
						} else {
							(v57, v58) = (v34, v35);
							break 'b11;
						}
					}
					if v43 {
						v123 = ica8681224a3ae36d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, v24);
						v124 = bsl_r(v42, v123, v33);
						(v32, v33, v34, v35) = (v42, v124, v57, v58);
						continue 'l1;
					} else {
						v38 = v57;
						break 'b6;
					}
				} else {
					v38 = v34;
					break 'b6;
				}
			} else {
				v38 = v34;
				break 'b6;
			}
		}
		return v38;
	}
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b1bb70f21dc2bf5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v127: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v170: u64;
	let mut v174: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v183: u32;
	let mut v185: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v266: bool;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v251: u32;
	let mut v252: bool;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v239: R<1>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v326: bool;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v301: bool;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v382: bool;
	let mut v311: R<1>;
	let mut v355: u32;
	let mut v356: bool;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v425: bool;
	let mut v320: R<1>;
	let mut v365: R<1>;
	let mut v367: R<2>;
	let mut v368: R<1>;
	let mut v403: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v377: R<1>;
	let mut v413: R<1>;
	let mut v460: u32;
	let mut v461: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v607: R<1>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v483: bool;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v632: bool;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v603: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v649: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v660: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v526: R<1>;
	let mut v529: R<1>;
	let mut v668: R<1>;
	let mut v669: R<2>;
	let mut v670: R<1>;
	let mut v671: R<2>;
	let mut v673: R<1>;
	let mut v674: R<2>;
	let mut v676: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: bool;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v714: u32;
	let mut v715: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v1112: u64;
	let mut v1114: u32;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: bool;
	let mut v569: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v583: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v743: bool;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v1122: u64;
	let mut v589: u32;
	let mut v590: u32;
	let mut v591: bool;
	let mut v592: R<1>;
	let mut v595: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v599: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v1070: R<1>;
	let mut v596: R<1>;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v765: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v791: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v801: R<1>;
	let mut v803: R<2>;
	let mut v804: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v821: bool;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v849: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v823: R<1>;
	let mut v1066: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v862: R<1>;
	let mut v865: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v824: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v837: R<2>;
	let mut v838: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v876: R<1>;
	let mut v880: R<1>;
	let mut v882: R<1>;
	let mut v888: R<1>;
	let mut v889: bool;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v912: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v913: bool;
	let mut v989: bool;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: bool;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: bool;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v932: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1021: R<1>;
	let mut v1024: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: bool;
	let mut v938: u32;
	let mut v939: u32;
	let mut v940: bool;
	let mut v941: R<1>;
	let mut v944: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: bool;
	let mut v1033: R<1>;
	let mut v1034: u32;
	let mut v1035: u32;
	let mut v1036: bool;
	let mut v1037: R<1>;
	let mut v1040: R<1>;
	let mut v1057: R<1>;
	let mut v1059: R<2>;
	let mut v1060: R<1>;
	let mut v945: R<1>;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v956: R<1>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1044: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: bool;
	let mut v957: bool;
	let mut v1054: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: bool;
	let mut v965: R<1>;
	let mut v967: R<1>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v977: R<1>;
	let mut v979: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64 + 7936);
	v95 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64 + 62464);
	{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v95 as u64) as *mut u8, 176); }
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	v100 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(8u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				'b15: {
					v161 = fla(cx.fp as u64 + 19968, 208);
					v162 = fla(cx.fp as u64 + 26624, 208);
					v164 = splat(if ((v111 == v111)) { u32::MAX } else { 0 });
					v165 = bic_r(v157, v164);
					v166 = any(&v165);
					if v166 {
						ia31befaf92bbd0f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
						v170 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v170 as u64); 8], &v157, 208);
						break 'b15;
					} else {
						ia31befaf92bbd0f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
						v174 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v174 as u64); 8], &v157, 208);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v157, 208);
				v179 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v179);
				v181 = ic5186d2f72b71be0(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v183 = (((v180.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v185 = (((v180.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v187 = (((v180.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v188 = v180.wrapping_add(504u64);
				v189 = (((v188 as u64)) as *const u32).read_unaligned();
				(v191, v192, v193) = (v157, splat(0u32 as u32), splat(v58 as u32));
				'l16: loop {
					'b21: {
						v194 = any(&v191);
						if v194 {
							v197 = clt_r(v192, splat(v181 as u32));
							v198 = and_r(v191, v197);
							v199 = any(&v198);
							if v199 {
								'b28: {
									v203 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v192));
									v206 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v198, v203), 1);
									v207 = add_r(v203, splat(4u32 as u32));
									v210 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v198, v207), 1);
									v211 = add_r(v203, splat(12u32 as u32));
									v214 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v198, v211), 1);
									v215 = ceq_r(v214, splat(0u32 as u32));
									v218 = and_r(v215, cgt_r(v210, splat(0u32 as u32)));
									v219 = and_r(v198, v218);
									v220 = any(&v219);
									if v220 {
										'b32: {
											v224 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), v206));
											v227 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v219, v224), 1);
											v228 = add_r(v227, splat(20u32 as u32));
											v231 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v219, v228), 1);
											v232 = cne_r(v231, splat(0u32 as u32));
											v233 = v232;
											v234 = and_r(v219, v233);
											v235 = any(&v234);
											if v235 {
												v251 = (words1(v227)[first(&v234)] as u32);
												v252 = i2a0c3f557608b1c6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v234, v180, v251);
												v253 = bsl_r(v234, splat(if v252 { u32::MAX } else { 0 }), v232);
												v256 = v253;
												break 'b32;
											} else {
												v256 = v232;
												break 'b32;
											}
										}
										v257 = bsl_r(v219, v256, splat(if false { u32::MAX } else { 0 }));
										v238 = v257;
										break 'b28;
									} else {
										v238 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v239 = add_r(v203, splat(8u32 as u32));
								v241 = add64(splat64(v180 as u64), cat_w(v239, R([vdupq_n_u32(0); 1])));
								v242 = v238;
								v243 = and_r(v198, v242);
								v244 = bic_r(v198, v242);
								v246 = bsl_r(v244, splat(0u32 as u32), bsl_r(v243, splat(1u32 as u32), v193));
								{ let i = words1(v239); stj_u32(v198, v246, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v248 = bic_r(v198, v156);
								v249 = any(&v248);
								if v249 {
									v260 = bsl_r(v248, add_r(v192, splat(1u32 as u32)), v192);
									(v191, v192, v193) = (v248, v260, v246);
									continue 'l16;
								} else {
									(v263, v264, v265) = (v157, splat(0u32 as u32), splat(v58 as u32));
									break 'b21;
								}
							} else {
								(v263, v264, v265) = (v157, splat(0u32 as u32), splat(v58 as u32));
								break 'b21;
							}
						} else {
							(v263, v264, v265) = (v157, splat(0u32 as u32), splat(v58 as u32));
							break 'b21;
						}
					}
					'l21: loop {
						'b31: {
							v266 = any(&v263);
							if v266 {
								v269 = clt_r(v264, splat(v181 as u32));
								v270 = and_r(v263, v269);
								v271 = any(&v270);
								if v271 {
									'b39: {
										v275 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v264));
										v276 = add_r(v275, splat(8u32 as u32));
										v278 = add64(splat64(v180 as u64), cat_w(v276, R([vdupq_n_u32(0); 1])));
										v279 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v270, v276), 1);
										v281 = cne_r(and_r(v279, splat(1u32 as u32)), splat(0u32 as u32));
										v282 = v281;
										v283 = and_r(v270, v282);
										v284 = any(&v283);
										if v284 {
											v289 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v283, v275), 1);
											v291 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), v289));
											v294 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v283, v291), 1);
											v295 = add_r(v294, splat(8u32 as u32));
											v298 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v283, v295), 1);
											v299 = bsl_r(v283, v298, v265);
											v300 = (words1(v299)[first(&v283)] as u32);
											v301 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v283, v180, v181, v187, v300, v300);
											v302 = bsl_r(v283, splat(if v301 { u32::MAX } else { 0 }), v281);
											(v305, v306) = (v302, v299);
											break 'b39;
										} else {
											(v305, v306) = (v281, v265);
											break 'b39;
										}
									}
									'b49: {
										v307 = v305;
										v308 = and_r(v270, v307);
										v309 = any(&v308);
										if v309 {
											v311 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v308, v276), 1);
											{ let i = words1(v276); stj_u32(v308, orr_r(v311, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v316 = bic_r(v270, v156);
									v317 = any(&v316);
									if v317 {
										v320 = bsl_r(v316, add_r(v264, splat(1u32 as u32)), v264);
										(v263, v264, v265) = (v316, v320, v306);
										continue 'l21;
									} else {
										(v323, v324, v325) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b31;
									}
								} else {
									(v323, v324, v325) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b31;
								}
							} else {
								(v323, v324, v325) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b31;
							}
						}
						'l31: loop {
							'b42: {
								v326 = any(&v323);
								if v326 {
									v329 = clt_r(v324, splat(v181 as u32));
									v330 = and_r(v323, v329);
									v331 = any(&v330);
									if v331 {
										'b50: {
											v335 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v324));
											v336 = add_r(v335, splat(12u32 as u32));
											v339 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v330, v336), 1);
											v340 = ceq_r(v339, splat(0u32 as u32));
											v341 = v340;
											v342 = and_r(v330, v341);
											v343 = add_r(v335, splat(4u32 as u32));
											v346 = ld_u32(base_on(&v342, 0u64.wrapping_add((v180 as u64))), ix_on(v342, v343), 1);
											v349 = bsl_r(v330, and_r(v340, cgt_r(v346, splat(0u32 as u32))), v325);
											v350 = v349;
											v351 = and_r(v330, v350);
											v352 = any(&v351);
											if v352 {
												v355 = (words1(v324)[first(&v351)] as u32);
												v356 = i36bb80b3bc7cc456(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v351, v180, v181, v187, v355);
												v357 = bsl_r(v351, splat(if v356 { u32::MAX } else { 0 }), v349);
												v360 = v357;
												break 'b50;
											} else {
												v360 = v349;
												break 'b50;
											}
										}
										'b62: {
											v361 = v360;
											v362 = and_r(v330, v361);
											v363 = any(&v362);
											if v363 {
												v365 = add_r(v335, splat(8u32 as u32));
												v367 = add64(splat64(v180 as u64), cat_w(v365, R([vdupq_n_u32(0); 1])));
												v368 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v362, v365), 1);
												{ let i = words1(v365); stj_u32(v362, orr_r(v368, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v373 = bic_r(v330, v156);
										v374 = any(&v373);
										if v374 {
											v377 = bsl_r(v373, add_r(v324, splat(1u32 as u32)), v324);
											(v323, v324, v325) = (v373, v377, v349);
											continue 'l31;
										} else {
											(v380, v381) = (v157, splat(0u32 as u32));
											break 'b42;
										}
									} else {
										(v380, v381) = (v157, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v380, v381) = (v157, splat(0u32 as u32));
									break 'b42;
								}
							}
							'l42: loop {
								'b53: {
									v382 = any(&v380);
									if v382 {
										v385 = clt_r(v381, splat(v181 as u32));
										v386 = and_r(v380, v385);
										v387 = any(&v386);
										if v387 {
											'b63: {
												v391 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v381));
												v392 = add_r(v391, splat(8u32 as u32));
												v395 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v386, v392), 1);
												v398 = cne_r(and_r(v395, splat(8u32 as u32)), splat(0u32 as u32));
												v399 = and_r(v386, v398);
												v400 = any(&v399);
												if v400 {
													v403 = add_r(v391, splat(12u32 as u32));
													{ let i = words1(v403); stj_u32(v399, splat(9u32 as u32), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v409 = bic_r(v386, v156);
											v410 = any(&v409);
											if v410 {
												v413 = bsl_r(v409, add_r(v381, splat(1u32 as u32)), v381);
												(v380, v381) = (v409, v413);
												continue 'l42;
											} else {
												(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v425 = any(&v416);
										if v425 {
											v434 = clt_r(v417, splat(v181 as u32));
											v435 = and_r(v416, v434);
											v436 = any(&v435);
											if v436 {
												'b76: {
													v440 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v417));
													v443 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v435, v440), 1);
													v444 = add_r(v440, splat(4u32 as u32));
													v447 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v435, v444), 1);
													v448 = add_r(v440, splat(12u32 as u32));
													v451 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v435, v448), 1);
													v453 = cne_r(v451, splat(0u32 as u32));
													v454 = and_r(v435, v453);
													v455 = bic_r(v435, v454);
													v456 = bic_r(v455, v156);
													v457 = any(&v456);
													if v457 {
														v460 = (words1(v417)[first(&v456)] as u32);
														v461 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v456, v180, v181, v187, v460);
														(v474, v475, v476, v477, v478, v479, v480, v481, v482) = (v456, splat(0u32 as u32), v418, v419, v420, v421, v422, v423, v424);
														'l75: loop {
															v483 = any(&v474);
															if v483 {
																v486 = clt_r(v475, v447);
																v487 = and_r(v474, v486);
																v488 = any(&v487);
																if v488 {
																	'b95: {
																		v493 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), add_r(v443, v475)));
																		v496 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v487, v493), 1);
																		v497 = add_r(v496, splat(20u32 as u32));
																		v500 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v487, v497), 1);
																		v502 = ceq_r(v500, splat(0u32 as u32));
																		v503 = and_r(v487, v502);
																		v504 = bsl_r(v503, splat(0u32 as u32), v476);
																		v505 = bic_r(v487, v503);
																		v507 = ceq_r(v500, splat(2u32 as u32));
																		v508 = and_r(v505, v507);
																		v509 = bsl_r(v508, splat(3u32 as u32), v504);
																		v510 = orr_r(v503, v508);
																		v511 = bic_r(v505, v510);
																		v512 = add_r(v496, splat(16u32 as u32));
																		v515 = ld_u32(base_on(&v511, 0u64.wrapping_add((v180 as u64))), ix_on(v511, v512), 1);
																		v517 = ceq_r(v515, splat(4294967295u32 as u32));
																		v518 = and_r(v511, v517);
																		v519 = bic_r(v511, v517);
																		v521 = bsl_r(v519, splat(2u32 as u32), bsl_r(v518, splat(1u32 as u32), v477));
																		v522 = bsl_r(v511, v521, v509);
																		if v461 {
																			v526 = bsl_r(v487, ceq_r(v522, splat(3u32 as u32)), splat(if v461 { u32::MAX } else { 0 }));
																			v529 = v526;
																			break 'b95;
																		} else {
																			v529 = splat(if v461 { u32::MAX } else { 0 });
																			break 'b95;
																		}
																	}
																	'b106: {
																		v530 = v529;
																		v531 = and_r(v487, v530);
																		v532 = bic_r(v487, v531);
																		v533 = bic_r(v532, v156);
																		v534 = any(&v533);
																		if v534 {
																			'b113: {
																				v537 = ceq_r(v522, splat(0u32 as u32));
																				v538 = and_r(v533, v537);
																				v539 = bic_r(v533, v537);
																				v541 = bsl_r(v538, add_r(v478, splat(1u32 as u32)), v478);
																				v543 = ceq_r(v522, splat(1u32 as u32));
																				v544 = and_r(v539, v543);
																				v545 = bic_r(v539, v543);
																				v547 = bsl_r(v544, add_r(v479, splat(1u32 as u32)), v479);
																				v548 = ceq_r(v522, splat(2u32 as u32));
																				v549 = v548;
																				v550 = and_r(v545, v549);
																				v551 = bic_r(v545, v549);
																				v553 = bsl_r(v550, add_r(v480, splat(1u32 as u32)), v480);
																				v555 = bsl_r(v551, add_r(v481, splat(1u32 as u32)), v481);
																				v556 = and_r(v533, v549);
																				v557 = any(&v556);
																				if v557 {
																					'b120: {
																						v569 = add_r(add_r(v496, splat(48u32 as u32)), splat(4u32 as u32));
																						v572 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v556, v569), 1);
																						v573 = add_r(v496, splat(8u32 as u32));
																						v576 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v556, v573), 1);
																						v577 = ceq_r(v572, v576);
																						v578 = v577;
																						v579 = bic_r(v556, v578);
																						v580 = any(&v579);
																						if v580 {
																							v589 = (words1(v572)[first(&v579)] as u32);
																							v590 = (words1(v576)[first(&v579)] as u32);
																							v591 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v579, v180, v181, v187, v589, v590);
																							v592 = bsl_r(v579, splat(if v591 { u32::MAX } else { 0 }), v577);
																							v595 = v592;
																							break 'b120;
																						} else {
																							v595 = v577;
																							break 'b120;
																						}
																					}
																					v596 = bsl_r(v556, v595, v548);
																					v583 = v596;
																					break 'b113;
																				} else {
																					v583 = v548;
																					break 'b113;
																				}
																			}
																			v584 = v583;
																			v585 = and_r(v533, v584);
																			v587 = bsl_r(v585, add_r(v482, splat(1u32 as u32)), v482);
																			(v560, v561, v562, v563, v564) = (v541, v547, v553, v555, v587);
																			break 'b106;
																		} else {
																			(v560, v561, v562, v563, v564) = (v478, v479, v480, v481, v482);
																			break 'b106;
																		}
																	}
																	v565 = bic_r(v487, v156);
																	v566 = any(&v565);
																	if v566 {
																		v599 = bsl_r(v565, add_r(v475, splat(1u32 as u32)), v475);
																		(v474, v475, v476, v477, v478, v479, v480, v481, v482) = (v565, v599, v522, v521, v560, v561, v562, v563, v564);
																		continue 'l75;
																	} else {
																		(v464, v465, v466, v467, v468, v469, v470) = (v522, v521, v560, v561, v562, v563, v564);
																		break 'b76;
																	}
																} else {
																	(v464, v465, v466, v467, v468, v469, v470) = (v476, v477, v478, v479, v480, v481, v482);
																	break 'b76;
																}
															} else {
																(v464, v465, v466, v467, v468, v469, v470) = (v476, v477, v478, v479, v480, v481, v482);
																break 'b76;
															}
														}
													} else {
														(v464, v465, v466, v467, v468, v469, v470) = (v418, v419, v420, v421, v422, v423, v424);
														break 'b76;
													}
												}
												v471 = bic_r(v435, v156);
												v472 = any(&v471);
												if v472 {
													v603 = bsl_r(v471, add_r(v417, splat(1u32 as u32)), v417);
													(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v471, v603, v464, v465, v466, v467, v468, v469, v470);
													continue 'l53;
												} else {
													(v427, v428, v429, v430, v431) = (v466, v467, v468, v470, v469);
													break 'b66;
												}
											} else {
												(v427, v428, v429, v430, v431) = (v420, v421, v422, v424, v423);
												break 'b66;
											}
										} else {
											(v427, v428, v429, v430, v431) = (v420, v421, v422, v424, v423);
											break 'b66;
										}
									}
									if v158 {
										v607 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v427));
										v609 = add_r(v607, mul_r(splat(4u32 as u32), v428));
										v611 = add_r(v609, mul_r(splat(4u32 as u32), v429));
										(v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631) = (v157, splat(0u32 as u32), splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v430, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v632 = any(&v614);
												if v632 {
													v643 = clt_r(v615, splat(v181 as u32));
													v644 = and_r(v614, v643);
													v645 = any(&v644);
													if v645 {
														'b96: {
															v649 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v615));
															v652 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v644, v649), 1);
															v653 = add_r(v649, splat(4u32 as u32));
															v656 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v644, v653), 1);
															v657 = add_r(v649, splat(12u32 as u32));
															v660 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v644, v657), 1);
															v662 = cne_r(v660, splat(0u32 as u32));
															v663 = and_r(v644, v662);
															v664 = any(&v663);
															if v664 {
																v668 = bsl_r(v663, add_r(v616, splat(1u32 as u32)), v616);
																v669 = fla(cx.fp as u64 + 20144, 208);
																v670 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v671 = fla(cx.fp as u64 + 45568, 176);
																cpy(at((cx.fp as u64 + 45568), iota(0), 176), [(v94 as u64); 8], &v663, 176);
																v673 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v670, v615);
																v674 = fla(cx.fp as u64 + 51968, 80);
																ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v673);
																v676 = fla(cx.fp as u64 + 64000, 80);
																cpyb((cx.fp as u64 + 51968), (cx.fp as u64 + 64000), &v663, 80);
																v678 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v674, v615, splat(0u32 as u32));
																v679 = bsl_w(v663, v678, v617);
																v680 = lo::<1, 2>(v679);
																v681 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																cpy(at((cx.fp as u64 + 45568), iota(0), 176), [(v94 as u64); 8], &v663, 176);
																v683 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v681, v615);
																ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v683);
																cpyb((cx.fp as u64 + 51968), (cx.fp as u64 + 64000), &v663, 80);
																v686 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v674, v615, splat(1u32 as u32));
																v687 = bsl_w(v663, v686, v618);
																v688 = lo::<1, 2>(v687);
																v689 = ceq_r(v619, splat(0u32 as u32));
																v691 = orr_r(v689, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v680.0[r]), vreinterpretq_s32_u32(v620.0[r])))));
																v692 = ceq_r(v680, v620);
																v696 = orr_r(v691, and_r(v692, clt_r(v688, v621)));
																v697 = and_r(v663, v696);
																v698 = bsl_r(v697, v680, v620);
																v699 = bsl_r(v697, v688, v621);
																v700 = bsl_r(v697, v660, v619);
																(v703, v704, v705, v706, v707, v708, v709) = (v663, v668, v679, v687, v700, v698, v699);
																break 'b96;
															} else {
																(v703, v704, v705, v706, v707, v708, v709) = (v60, v616, v617, v618, v619, v620, v621);
																break 'b96;
															}
														}
														'b108: {
															v710 = bic_r(v644, v703);
															v711 = bic_r(v710, v156);
															v712 = any(&v711);
															if v712 {
																v714 = (words1(v615)[first(&v711)] as u32);
																v715 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v711, v180, v181, v187, v714);
																(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v711, splat(0u32 as u32), v622, v623, v624, v625, v626, v627, v628, v629, v630, v631);
																'l107: loop {
																	v743 = any(&v731);
																	if v743 {
																		v746 = clt_r(v732, v656);
																		v747 = and_r(v731, v746);
																		v748 = any(&v747);
																		if v748 {
																			'b125: {
																				v751 = add_r(v652, v732);
																				v753 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), v751));
																				v756 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v747, v753), 1);
																				v757 = add_r(v756, splat(24u32 as u32));
																				v760 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v747, v757), 1);
																				v761 = add_r(v756, splat(48u32 as u32));
																				v762 = add_r(v756, splat(20u32 as u32));
																				v765 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v747, v762), 1);
																				v767 = ceq_r(v765, splat(0u32 as u32));
																				v768 = and_r(v747, v767);
																				v769 = bsl_r(v768, splat(0u32 as u32), v733);
																				v770 = bic_r(v747, v768);
																				v772 = ceq_r(v765, splat(2u32 as u32));
																				v773 = and_r(v770, v772);
																				v774 = bsl_r(v773, splat(3u32 as u32), v769);
																				v775 = orr_r(v768, v773);
																				v776 = bic_r(v770, v775);
																				v777 = add_r(v756, splat(16u32 as u32));
																				v780 = ld_u32(base_on(&v776, 0u64.wrapping_add((v180 as u64))), ix_on(v776, v777), 1);
																				v782 = ceq_r(v780, splat(4294967295u32 as u32));
																				v783 = and_r(v776, v782);
																				v784 = bic_r(v776, v782);
																				v786 = bsl_r(v784, splat(2u32 as u32), bsl_r(v783, splat(1u32 as u32), v734));
																				v787 = bsl_r(v776, v786, v774);
																				if v715 {
																					v791 = bsl_r(v747, ceq_r(v787, splat(3u32 as u32)), splat(if v715 { u32::MAX } else { 0 }));
																					v794 = v791;
																					break 'b125;
																				} else {
																					v794 = splat(if v715 { u32::MAX } else { 0 });
																					break 'b125;
																				}
																			}
																			'b129: {
																				v795 = v794;
																				v796 = and_r(v747, v795);
																				v797 = bic_r(v747, v796);
																				v798 = bic_r(v797, v156);
																				v799 = any(&v798);
																				if v799 {
																					v801 = add_r(v756, splat(8u32 as u32));
																					v803 = add64(splat64(v180 as u64), cat_w(v801, R([vdupq_n_u32(0); 1])));
																					v804 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v798, v801), 1);
																					(v818, v819, v820) = (v798, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l128: loop {
																						'b136: {
																							v821 = any(&v818);
																							if v821 {
																								v849 = clt_r(v819, splat(8u32 as u32));
																								v852 = and_r(v849, ceq_r(v820, splat(4294967295u32 as u32)));
																								v853 = and_r(v818, v852);
																								v854 = any(&v853);
																								if v854 {
																									v857 = cne_r(v804, splat(0u32 as u32));
																									v858 = v857;
																									v859 = and_r(v853, v858);
																									v862 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v819)));
																									v865 = ld_u32(base_on(&v859, 0u64.wrapping_add((v180 as u64))), ix_on(v859, v862), 1);
																									v868 = and_r(v857, ceq_r(v865, v804));
																									v869 = and_r(v853, v868);
																									v870 = bsl_r(v869, v819, v820);
																									v871 = bic_r(v853, v156);
																									v872 = any(&v871);
																									if v872 {
																										v876 = bsl_r(v871, add_r(v819, splat(1u32 as u32)), v819);
																										(v818, v819, v820) = (v871, v876, v870);
																										continue 'l128;
																									} else {
																										v823 = v870;
																										break 'b136;
																									}
																								} else {
																									v823 = v820;
																									break 'b136;
																								}
																							} else {
																								v823 = v820;
																								break 'b136;
																							}
																						}
																						'b141: {
																							v824 = add_r(v756, splat(44u32 as u32));
																							{ let i = words1(v824); stj_u32(v798, v823, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v828 = ceq_r(v823, splat(4294967295u32 as u32));
																							v829 = ceq_r(v787, splat(0u32 as u32));
																							v831 = and_r(v828, v829);
																							v832 = and_r(v798, v831);
																							v834 = bsl_r(v832, add_r(v735, splat(1u32 as u32)), v735);
																							v835 = add_r(v756, splat(28u32 as u32));
																							v837 = add64(splat64(v180 as u64), cat_w(v835, R([vdupq_n_u32(0); 1])));
																							v838 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v798, v835), 1);
																							v840 = cgt_r(v838, v736);
																							v841 = and_r(v798, v840);
																							v842 = ld_u32(base_on(&v841, 0u64.wrapping_add((v180 as u64))), ix_on(v841, v835), 1);
																							v843 = bsl_r(v841, v842, v736);
																							v844 = v829;
																							v845 = and_r(v798, v844);
																							v846 = bic_r(v798, v844);
																							v847 = any(&v845);
																							if v847 {
																								v880 = bsl_r(v845, add_r(v737, splat(1u32 as u32)), v737);
																								v882 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v737));
																								{ let i = words1(v882); stj_u32(v845, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v888 = v880;
																								break 'b141;
																							} else {
																								v888 = v737;
																								break 'b141;
																							}
																						}
																						'b146: {
																							v889 = any(&v846);
																							if v889 {
																								'b147: {
																									v892 = ceq_r(v787, splat(1u32 as u32));
																									v893 = and_r(v846, v892);
																									v894 = bic_r(v846, v892);
																									v895 = any(&v893);
																									if v895 {
																										v904 = bsl_r(v893, add_r(v738, splat(1u32 as u32)), v738);
																										v906 = add_r(v607, mul_r(splat(4u32 as u32), v738));
																										{ let i = words1(v906); stj_u32(v893, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v912 = v904;
																										break 'b147;
																									} else {
																										v912 = v738;
																										break 'b147;
																									}
																								}
																								v913 = any(&v894);
																								if v913 {
																									'b160: {
																										v915 = ceq_r(v787, splat(2u32 as u32));
																										v916 = v915;
																										v917 = and_r(v894, v916);
																										v918 = any(&v917);
																										if v918 {
																											'b165: {
																												v921 = add_r(v761, splat(4u32 as u32));
																												v924 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v917, v921), 1);
																												v925 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v917, v801), 1);
																												v926 = ceq_r(v924, v925);
																												v927 = v926;
																												v928 = bic_r(v917, v927);
																												v929 = any(&v928);
																												if v929 {
																													v938 = (words1(v924)[first(&v928)] as u32);
																													v939 = (words1(v925)[first(&v928)] as u32);
																													v940 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v928, v180, v181, v187, v938, v939);
																													v941 = bsl_r(v928, splat(if v940 { u32::MAX } else { 0 }), v926);
																													v944 = v941;
																													break 'b165;
																												} else {
																													v944 = v926;
																													break 'b165;
																												}
																											}
																											v945 = bsl_r(v917, v944, v915);
																											v932 = v945;
																											break 'b160;
																										} else {
																											v932 = v915;
																											break 'b160;
																										}
																									}
																									'b169: {
																										v933 = v932;
																										v934 = and_r(v894, v933);
																										v935 = bic_r(v894, v933);
																										v936 = any(&v934);
																										if v936 {
																											v948 = bsl_r(v934, add_r(v739, splat(1u32 as u32)), v739);
																											v950 = add_r(v609, mul_r(splat(4u32 as u32), v739));
																											{ let i = words1(v950); stj_u32(v934, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v956 = v948;
																											break 'b169;
																										} else {
																											v956 = v739;
																											break 'b169;
																										}
																									}
																									v957 = any(&v935);
																									if v957 {
																										'b176: {
																											v959 = and_r(v935, v916);
																											v960 = bic_r(v935, v916);
																											v961 = any(&v959);
																											if v961 {
																												v965 = bsl_r(v959, add_r(v740, splat(1u32 as u32)), v740);
																												v967 = add_r(v609, mul_r(splat(4u32 as u32), v740));
																												{ let i = words1(v967); stj_u32(v959, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v973 = v965;
																												break 'b176;
																											} else {
																												v973 = v740;
																												break 'b176;
																											}
																										}
																										v974 = any(&v960);
																										if v974 {
																											v977 = bsl_r(v960, add_r(v741, splat(1u32 as u32)), v741);
																											v979 = add_r(v611, mul_r(splat(4u32 as u32), v741));
																											{ let i = words1(v979); stj_u32(v960, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v898, v899, v900, v901) = (v912, v956, v973, v977);
																											break 'b146;
																										} else {
																											(v898, v899, v900, v901) = (v912, v956, v973, v741);
																											break 'b146;
																										}
																									} else {
																										(v898, v899, v900, v901) = (v912, v956, v740, v741);
																										break 'b146;
																									}
																								} else {
																									(v898, v899, v900, v901) = (v912, v739, v740, v741);
																									break 'b146;
																								}
																							} else {
																								(v898, v899, v900, v901) = (v738, v739, v740, v741);
																								break 'b146;
																							}
																						}
																						(v985, v986, v987, v988) = (v798, splat(0u32 as u32), v761, v742);
																						'l148: loop {
																							'b157: {
																								v989 = any(&v985);
																								if v989 {
																									v995 = clt_r(v986, v760);
																									v996 = and_r(v985, v995);
																									v997 = any(&v996);
																									if v997 {
																										'b168: {
																											v1002 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v987), 1);
																											v1003 = add_r(v987, splat(4u32 as u32));
																											v1006 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1003), 1);
																											v1007 = add_r(v987, splat(8u32 as u32));
																											v1010 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1007), 1);
																											v1011 = add_r(v987, splat(12u32 as u32));
																											v1014 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1011), 1);
																											v1015 = add_r(v987, splat(28u32 as u32));
																											v1018 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1015), 1);
																											v1019 = cne_r(v1002, splat(5u32 as u32));
																											v1021 = and_r(v1019, cne_r(v1002, splat(7u32 as u32)));
																											v1024 = and_r(v1021, ceq_r(and_r(v1014, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1026 = and_r(v1024, cne_r(v1018, splat(0u32 as u32)));
																											v1027 = v1026;
																											v1028 = and_r(v996, v1027);
																											v1029 = any(&v1028);
																											if v1029 {
																												v1033 = orr_r(v1010, R(core::array::from_fn(|r| vshlq_u32(v1018.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1034 = (words1(v1006)[first(&v1028)] as u32);
																												v1035 = (words1(v1033)[first(&v1028)] as u32);
																												v1036 = i002a1e15ec7d22af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1028, v180, v183, v185, v1034, v1035);
																												v1037 = bsl_r(v1028, splat(if v1036 { u32::MAX } else { 0 }), v1026);
																												v1040 = v1037;
																												break 'b168;
																											} else {
																												v1040 = v1026;
																												break 'b168;
																											}
																										}
																										v1041 = v1040;
																										v1042 = and_r(v996, v1041);
																										v1044 = bsl_r(v1042, add_r(v988, splat(1u32 as u32)), v988);
																										v1049 = bsl_r(v996, add_r(v987, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1010)))), v987);
																										v1050 = bic_r(v996, v156);
																										v1051 = any(&v1050);
																										if v1051 {
																											v1054 = bsl_r(v1050, add_r(v986, splat(1u32 as u32)), v986);
																											(v985, v986, v987, v988) = (v1050, v1054, v1049, v1044);
																											continue 'l148;
																										} else {
																											(v991, v992) = (v1049, v1044);
																											break 'b157;
																										}
																									} else {
																										(v991, v992) = (v987, v988);
																										break 'b157;
																									}
																								} else {
																									(v991, v992) = (v987, v988);
																									break 'b157;
																								}
																							}
																							if v715 {
																								v1057 = add_r(v991, splat(12u32 as u32));
																								v1059 = add64(splat64(v180 as u64), cat_w(v1057, R([vdupq_n_u32(0); 1])));
																								v1060 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v798, v1057), 1);
																								{ let i = words1(v1057); stj_u32(v798, orr_r(v1060, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v807, v808, v809, v810, v811, v812, v813, v814) = (v834, v843, v888, v898, v899, v900, v901, v992);
																								break 'b129;
																							} else {
																								(v807, v808, v809, v810, v811, v812, v813, v814) = (v834, v843, v888, v898, v899, v900, v901, v992);
																								break 'b129;
																							}
																						}
																					}
																				} else {
																					(v807, v808, v809, v810, v811, v812, v813, v814) = (v735, v736, v737, v738, v739, v740, v741, v742);
																					break 'b129;
																				}
																			}
																			v815 = bic_r(v747, v156);
																			v816 = any(&v815);
																			if v816 {
																				v1066 = bsl_r(v815, add_r(v732, splat(1u32 as u32)), v732);
																				(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v815, v1066, v787, v786, v807, v808, v809, v810, v811, v812, v813, v814);
																				continue 'l107;
																			} else {
																				(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v787, v786, v807, v808, v809, v810, v811, v812, v813, v814);
																				break 'b108;
																			}
																		} else {
																			(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742);
																			break 'b108;
																		}
																	} else {
																		(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742);
																		break 'b108;
																	}
																}
															} else {
																(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v622, v623, v624, v625, v626, v627, v628, v629, v630, v631);
																break 'b108;
															}
														}
														v728 = bic_r(v644, v156);
														v729 = any(&v728);
														if v729 {
															v1070 = bsl_r(v728, add_r(v615, splat(1u32 as u32)), v615);
															(v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631) = (v728, v1070, v704, v705, v706, v707, v708, v709, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727);
															continue 'l77;
														} else {
															(v634, v635, v636, v637, v638, v639, v640) = (v727, v704, v721, v720, v707, v708, v709);
															break 'b88;
														}
													} else {
														(v634, v635, v636, v637, v638, v639, v640) = (v631, v616, v625, v624, v619, v620, v621);
														break 'b88;
													}
												} else {
													(v634, v635, v636, v637, v638, v639, v640) = (v631, v616, v625, v624, v619, v620, v621);
													break 'b88;
												}
											}
											if v158 {
												'b103: {
													(((v180.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v634)[last(&v157)] as u32));
													(((v180.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v635)[last(&v157)] as u32));
													(((v180.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v636)[last(&v157)] as u32));
													(((v180.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v427)[last(&v157)] as u32));
													(((v188 as u64)) as *mut u32).write_unaligned(v189);
													(((v180.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v428)[last(&v157)] as u32));
													(((v180.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v607)[last(&v157)] as u32));
													(((v180.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v157)] as u32));
													(((v180.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v609)[last(&v157)] as u32));
													(((v180.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v431)[last(&v157)] as u32));
													(((v180.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v611)[last(&v157)] as u32));
													(((v180.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v637)[last(&v157)] as u32));
													(((v180.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v157)] as u32));
													v1099 = cne_r(v638, splat(0u32 as u32));
													v1100 = and_r(v157, v1099);
													v1101 = any(&v1100);
													if v1101 {
														(((v180.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v638)[last(&v1100)] as u32));
														(((v180.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v639)[last(&v1100)] as i32));
														(((v180.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v640)[last(&v1100)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1112 = v119.wrapping_add(408u64);
												v1114 = (((v180.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1112 as u64)) as *mut u32).write_unaligned(v1114.wrapping_sub(320u32));
												v1118 = cne_r(v635, splat(0u32 as u32));
												v1119 = and_r(v157, v1118);
												v1120 = any(&v1119);
												if v1120 {
													v1122 = v119.wrapping_add(360u64);
													(((v1122 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v638))[last(&v1119)] as u32));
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


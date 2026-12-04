//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_open`'s chunk of every lane.
pub(super) unsafe fn i38aa12216db35cef(cx: Cx) {
	let mut v8: R<2>;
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
	let mut v42: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v140: R<2>;
	let mut v137: u32;
	let mut v138: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v141: bool;
	let mut v149: R<2>;
	let mut v145: u32;
	let mut v147: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<2>;
	let mut v181: R<4>;
	let mut v185: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v194: u64;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: u32;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: u32;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: u32;
	let mut v227: u32;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: u32;
	let mut v228: R<4>;
	let mut v229: u64;
	let mut v230: R<4>;
	let mut v231: R<2>;
	let mut v232: u32;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v239: R<4>;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v242: R<4>;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v286: R<2>;
	let mut v425: u32;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: u32;
	let mut v449: u32;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: u32;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: u32;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v439: R<4>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: u32;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v262: R<2>;
	let mut v264: R<4>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v269: u32;
	let mut v271: R<4>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v457: R<4>;
	let mut v462: R<2>;
	let mut v463: u32;
	let mut v464: R<2>;
	let mut v460: R<4>;
	let mut v502: R<2>;
	let mut v503: u32;
	let mut v504: R<2>;
	let mut v643: R<4>;
	let mut v644: u64;
	let mut v645: R<2>;
	let mut v646: u32;
	let mut v647: R<2>;
	let mut v648: u32;
	let mut v654: R<4>;
	let mut v655: u64;
	let mut v656: R<2>;
	let mut v657: u32;
	let mut v658: R<2>;
	let mut v659: u32;
	let mut v665: R<4>;
	let mut v666: u64;
	let mut v669: R<4>;
	let mut v670: u64;
	let mut v673: R<4>;
	let mut v674: u64;
	let mut v675: R<4>;
	let mut v676: R<2>;
	let mut v677: u32;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v282: bool;
	let mut v309: R<4>;
	let mut v310: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v476: u32;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v516: u32;
	let mut v411: R<2>;
	let mut v480: R<2>;
	let mut v482: R<4>;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v489: R<4>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v687: R<4>;
	let mut v688: u64;
	let mut v690: u32;
	let mut v692: R<2>;
	let mut v695: R<2>;
	let mut v416: R<4>;
	let mut v417: R<2>;
	let mut v418: u32;
	let mut v419: u32;
	let mut v420: u32;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v335: R<2>;
	let mut v336: u32;
	let mut v337: R<2>;
	let mut v496: R<4>;
	let mut v497: R<4>;
	let mut v500: bool;
	let mut v527: R<4>;
	let mut v528: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v348: u32;
	let mut v629: R<2>;
	let mut v700: R<4>;
	let mut v702: u32;
	let mut v703: u64;
	let mut v705: R<4>;
	let mut v706: u64;
	let mut v708: u32;
	let mut v709: R<4>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: u64;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v392: u32;
	let mut v367: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v376: R<4>;
	let mut v380: u32;
	let mut v634: R<4>;
	let mut v635: R<2>;
	let mut v636: u32;
	let mut v637: u32;
	let mut v638: u32;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v553: R<2>;
	let mut v554: u32;
	let mut v555: R<2>;
	let mut v722: R<4>;
	let mut v726: u64;
	let mut v331: R<4>;
	let mut v332: R<4>;
	let mut v383: u32;
	let mut v384: u32;
	let mut v556: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v566: u32;
	let mut v731: u64;
	let mut v732: u32;
	let mut v733: bool;
	let mut v387: u64;
	let mut v388: u32;
	let mut v390: u32;
	let mut v570: R<4>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v578: R<4>;
	let mut v579: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v610: u32;
	let mut v585: R<4>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v594: R<4>;
	let mut v598: u32;
	let mut v741: R<2>;
	let mut v737: u32;
	let mut v739: R<2>;
	let mut v403: u32;
	let mut v549: R<4>;
	let mut v550: R<4>;
	let mut v601: u32;
	let mut v602: u32;
	let mut v743: i32;
	let mut v605: u64;
	let mut v606: u32;
	let mut v608: u32;
	let mut v747: R<4>;
	let mut v748: bool;
	let mut v621: u32;
	let mut v755: R<4>;
	let mut v759: u64;
	let mut v751: u32;
	let mut v752: bool;
	let mut v770: R<2>;
	let mut v766: u32;
	let mut v768: R<2>;
	let mut v772: i32;
	let mut v776: R<4>;
	let mut v777: bool;
	let mut v781: R<4>;
	let mut v785: u64;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v42 = 0u32;
		v52 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v76 >= v81)) {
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
	v86 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v87 = iota(cx.lid0);
	v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v89 = (cx.fp as u64 + 16896);
	v90 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v92 = (cx.fp as u64 + 101376);
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v95);
			v103 = v10.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v11.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v13.wrapping_add(v112);
			v114 = v14.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v41.wrapping_add(0u64);
					v125 = (((v113.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v115 >= v125);
					if v126 {
						v140 = splat(if v126 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v137 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v138 = (v137 != 0u32);
							if v138 {
								v149 = splat(if v138 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v145 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v117, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
								v149 = v147;
								break 'b24;
							}
						}
						v151 = (words2(and_r(v149, splat(1)))[first(&v117)] as i32);
						v153 = bsl_r(v117, splat(if ((v151 != 0)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v140 = v153;
						break 'b17;
					}
				}
				'b27: {
					v141 = (words2(v140)[first(&v117)] != 0);
					if v141 {
						v157 = 1u32;
						break 'b27;
					} else {
						v157 = 0u32;
						break 'b27;
					}
				}
				(((v120 as u64)) as *mut u32).write_unaligned(v157);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = fla(cx.fp as u64 + 29184, 208);
				v162 = fla(cx.fp as u64 + 35840, 208);
				ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v89, v103, v106, true);
				v164 = fla(cx.fp as u64 + 103936, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 103936), iota(0), 208), &v8, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v8, 208);
				v167 = fla(cx.fp as u64 + 42496, 64);
				v168 = v103.wrapping_add(4u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v89, v169);
				v171 = fla(cx.fp as u64 + 29388, 208);
				v172 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v173 = (((cx.fp as u64 + 29388).wrapping_add(first(&v8) as u64 * 208)) as *const u32).read_unaligned();
				v174 = fla(cx.fp as u64 + 44544, 64);
				v176 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v177 = bic_r(v8, v176);
				v178 = any(&v177);
				if v178 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, splat64(v170 as u64), splat(v173 as u32));
					v181 = fla(cx.fp as u64 + 87552, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 87552), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					ic16d842278ce6572(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v170, v173);
					v185 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v185 as u64); 8], &v8, 64);
					break 'b28;
				}
			}
			'b32: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v8, 64);
				v189 = (((v168 as u64)) as *const u32).read_unaligned();
				v190 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v89, v189);
				v191 = fla(cx.fp as u64 + 84480, 64);
				cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v8, 64);
				v193 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v194 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v195 = fla(cx.fp as u64 + 84508, 64);
				v196 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
				v197 = (((cx.fp as u64 + 84508).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v198 = fla(cx.fp as u64 + 84492, 64);
				v199 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v200 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v200)) {
					(v203, v204, v205, v206, v207, v208, v209) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l31: loop {
						'b49: {
							v210 = add_r(splat(v203 as u32), v87);
							v212 = clt_r(v210, splat(v200 as u32));
							v213 = bic_r(v8, v212);
							v215 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v210));
							v217 = add64(splat64(v194 as u64), cat_w(v215, R([vdupq_n_u32(0); 2])));
							v218 = ld_u32(base_on(&v212, 0u64.wrapping_add((v194 as u64))), ix_on(v212, v215), 1);
							v220 = bsl_r(v213, splat(0u32 as u32), bsl_r(v212, v218, v204));
							v221 = fla(cx.fp as u64 + 91136, 8);
							v222 = and_r(v87, splat(7));
							v223 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
							v224 = v88.checked_div(8u32).unwrap_or(0);
							if ((v224 <= 1u32)) {
								v239 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
								(v244, v245, v246) = (v220, 1u32, v205);
								'l37: loop {
									v247 = { let v = words2(v244); let l = words2(splat(v245 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v248 = iota(cx.lid0 % 32);
									v250 = cge_r(v248, splat(v245 as u32));
									v251 = bic_r(v8, v250);
									v253 = bsl_r(v251, v244, bsl_r(v250, v247, v246));
									v255 = cge_r(v222, splat(v245 as u32));
									v257 = bsl_r(v255, add_r(v244, v253), v244);
									v258 = v245.wrapping_shl(1u32 as u32);
									if ((v258 < 8u32)) {
										(v244, v245, v246) = (v257, v258, v253);
										continue 'l37;
									} else {
										v262 = { let v = words2(v257); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v262; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
										v264 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v257, v220), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v267 = fla(cx.fp as u64 + 93956, 8);
										v268 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
										v269 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v269 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v271 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v8, 8);
										(v274, v275, v276, v277) = (v253, v206, v207, v208);
										break 'b49;
									}
								}
							} else {
								v242 = fla(cx.fp as u64 + 94208, 4);
								(v284, v285, v286) = (v220, 1u32, v206);
								'l38: loop {
									v287 = { let v = words2(v284); let l = words2(splat(v285 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v288 = iota(cx.lid0 % 32);
									v290 = cge_r(v288, splat(v285 as u32));
									v291 = bic_r(v8, v290);
									v293 = bsl_r(v291, v284, bsl_r(v290, v287, v286));
									v295 = cge_r(v222, splat(v285 as u32));
									v297 = bsl_r(v295, add_r(v284, v293), v284);
									v298 = v285.wrapping_shl(1u32 as u32);
									if ((v298 < 8u32)) {
										(v284, v285, v286) = (v297, v298, v293);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<2> = v297; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
											v304 = ceq_r(v222, splat(7u32 as u32));
											v305 = any(&v304);
											if v305 {
												v309 = add64(splat64(v41 as u64), mul64(cat_w(v223, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v310 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(v223); stj_u32(v304, v310, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v224 <= 8u32)) {
												v318 = clt_r(v222, splat(v224 as u32));
												v319 = bic_r(v8, v318);
												v323 = ld_u32(base_on(&v318, 0u64.wrapping_add((v41 as u64))), ix_on(v318, v222), 4);
												v325 = bsl_r(v319, splat(0u32 as u32), bsl_r(v318, v323, v207));
												(v335, v336, v337) = (v325, 1u32, v208);
												'l73: loop {
													v338 = { let v = words2(v335); let l = words2(splat(v336 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v340 = cge_r(v288, splat(v336 as u32));
													v341 = bic_r(v8, v340);
													v343 = bsl_r(v341, v335, bsl_r(v340, v338, v337));
													v345 = cge_r(v222, splat(v336 as u32));
													v347 = bsl_r(v345, add_r(v335, v343), v335);
													v348 = v336.wrapping_shl(1u32 as u32);
													if ((v348 < 8u32)) {
														(v335, v336, v337) = (v347, v348, v343);
														continue 'l73;
													} else {
														v352 = fla(cx.fp as u64 + 93952, 8);
														v353 = sub_r(v347, v325);
														v355 = { let v = words2(v353); let l = words2(and_r(v223, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v356 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v355, v356), v220), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v360 = fla(cx.fp as u64 + 93956, 8);
														v361 = { let v = words2(v347); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v361, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v328, v329) = (v325, v343);
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v118 {
														'b94: {
															if v118 {
																if ((0u32 < v224)) {
																	(v383, v384) = (0u32, 0u32);
																	'l101: loop {
																		v387 = v41.wrapping_add((((v383 as u64)).wrapping_mul(4u64)));
																		v388 = (((v387 as u64)) as *const u32).read_unaligned();
																		(((v387 as u64)) as *mut u32).write_unaligned(v384);
																		v390 = v384.wrapping_add(v388);
																		if v118 {
																			v403 = v383.wrapping_add(1u32);
																			if v118 {
																				if ((v403 < v224)) {
																					(v383, v384) = (v403, v390);
																					continue 'l101;
																				} else {
																					v392 = v390;
																					break 'b94;
																				}
																			} else {
																				v392 = v390;
																				break 'b94;
																			}
																		} else {
																			v392 = v390;
																			break 'b94;
																		}
																	}
																} else {
																	v392 = 0u32;
																	break 'b94;
																}
															} else {
																v392 = 0u32;
																break 'b94;
															}
														}
														(((v41.wrapping_add((((v224 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v392);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v367 = fla(cx.fp as u64 + 93952, 8);
												v371 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v223, 4);
												v372 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v371, v372), v220), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v376 = fla(cx.fp as u64 + 93956, 8);
												v380 = (((v41.wrapping_add((((v224 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v380 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v328, v329) = (v207, v208);
												break 'b91;
											}
										}
										v331 = fla(cx.fp as u64 + 93952, 8);
										v332 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v8, 8);
										(v274, v275, v276, v277) = (v205, v293, v328, v329);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v278 = fla(cx.fp as u64 + 95232, 8);
							v279 = fla(cx.fp as u64 + 91392, 8);
							cpy(at((cx.fp as u64 + 91392), iota(0), 8), at((cx.fp as u64 + 95232), iota(0), 8), &v8, 8);
							cpy(at((cx.fp as u64 + 91136), iota(0), 8), at((cx.fp as u64 + 91392), iota(0), 8), &v8, 8);
							v282 = any(&v212);
							if v282 {
								v411 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words2(v215); stj_u32(v212, add_r(splat(v209 as u32), v411), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v416 = fla(cx.fp as u64 + 91140, 8);
						v417 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v418 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v419 = v209.wrapping_add(v418);
						v420 = v203.wrapping_add(v88);
						if ((v420 < v200)) {
							(v203, v204, v205, v206, v207, v208, v209) = (v420, v220, v274, v275, v276, v277, v419);
							continue 'l31;
						} else {
							v227 = v419;
							break 'b32;
						}
					}
				} else {
					v227 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v228 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v229 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v230 = fla(cx.fp as u64 + 84512, 64);
				v231 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
				v232 = (((cx.fp as u64 + 84512).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v233 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v234 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v234)) {
					(v425, v426, v427, v428, v429, v430, v431) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l39: loop {
						'b67: {
							v432 = add_r(splat(v425 as u32), v87);
							v434 = clt_r(v432, splat(v234 as u32));
							v435 = bic_r(v8, v434);
							v437 = add_r(splat(v232 as u32), mul_r(splat(4u32 as u32), v432));
							v439 = add64(splat64(v229 as u64), cat_w(v437, R([vdupq_n_u32(0); 2])));
							v440 = ld_u32(base_on(&v434, 0u64.wrapping_add((v229 as u64))), ix_on(v434, v437), 1);
							v442 = bsl_r(v435, splat(0u32 as u32), bsl_r(v434, v440, v426));
							v443 = fla(cx.fp as u64 + 91136, 8);
							v444 = and_r(v87, splat(7));
							v445 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
							v446 = v88.checked_div(8u32).unwrap_or(0);
							if ((v446 <= 1u32)) {
								v457 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
								(v462, v463, v464) = (v442, 1u32, v427);
								'l52: loop {
									v465 = { let v = words2(v462); let l = words2(splat(v463 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v466 = iota(cx.lid0 % 32);
									v468 = cge_r(v466, splat(v463 as u32));
									v469 = bic_r(v8, v468);
									v471 = bsl_r(v469, v462, bsl_r(v468, v465, v464));
									v473 = cge_r(v444, splat(v463 as u32));
									v475 = bsl_r(v473, add_r(v462, v471), v462);
									v476 = v463.wrapping_shl(1u32 as u32);
									if ((v476 < 8u32)) {
										(v462, v463, v464) = (v475, v476, v471);
										continue 'l52;
									} else {
										v480 = { let v = words2(v475); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v480; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
										v482 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v475, v442), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v485 = fla(cx.fp as u64 + 93956, 8);
										v486 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
										v487 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v487 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v489 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v8, 8);
										(v492, v493, v494, v495) = (v471, v428, v429, v430);
										break 'b67;
									}
								}
							} else {
								v460 = fla(cx.fp as u64 + 94208, 4);
								(v502, v503, v504) = (v442, 1u32, v428);
								'l53: loop {
									v505 = { let v = words2(v502); let l = words2(splat(v503 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v506 = iota(cx.lid0 % 32);
									v508 = cge_r(v506, splat(v503 as u32));
									v509 = bic_r(v8, v508);
									v511 = bsl_r(v509, v502, bsl_r(v508, v505, v504));
									v513 = cge_r(v444, splat(v503 as u32));
									v515 = bsl_r(v513, add_r(v502, v511), v502);
									v516 = v503.wrapping_shl(1u32 as u32);
									if ((v516 < 8u32)) {
										(v502, v503, v504) = (v515, v516, v511);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<2> = v515; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
											v522 = ceq_r(v444, splat(7u32 as u32));
											v523 = any(&v522);
											if v523 {
												v527 = add64(splat64(v41 as u64), mul64(cat_w(v445, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v528 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(v445); stj_u32(v522, v528, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b111: {
											if ((v446 <= 8u32)) {
												v536 = clt_r(v444, splat(v446 as u32));
												v537 = bic_r(v8, v536);
												v541 = ld_u32(base_on(&v536, 0u64.wrapping_add((v41 as u64))), ix_on(v536, v444), 4);
												v543 = bsl_r(v537, splat(0u32 as u32), bsl_r(v536, v541, v429));
												(v553, v554, v555) = (v543, 1u32, v430);
												'l97: loop {
													v556 = { let v = words2(v553); let l = words2(splat(v554 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v558 = cge_r(v506, splat(v554 as u32));
													v559 = bic_r(v8, v558);
													v561 = bsl_r(v559, v553, bsl_r(v558, v556, v555));
													v563 = cge_r(v444, splat(v554 as u32));
													v565 = bsl_r(v563, add_r(v553, v561), v553);
													v566 = v554.wrapping_shl(1u32 as u32);
													if ((v566 < 8u32)) {
														(v553, v554, v555) = (v565, v566, v561);
														continue 'l97;
													} else {
														v570 = fla(cx.fp as u64 + 93952, 8);
														v571 = sub_r(v565, v543);
														v573 = { let v = words2(v571); let l = words2(and_r(v445, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v574 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v573, v574), v442), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v578 = fla(cx.fp as u64 + 93956, 8);
														v579 = { let v = words2(v565); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v579, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v546, v547) = (v543, v561);
														break 'b111;
													}
												}
											} else {
												'b106: {
													if v118 {
														'b114: {
															if v118 {
																if ((0u32 < v446)) {
																	(v601, v602) = (0u32, 0u32);
																	'l118: loop {
																		v605 = v41.wrapping_add((((v601 as u64)).wrapping_mul(4u64)));
																		v606 = (((v605 as u64)) as *const u32).read_unaligned();
																		(((v605 as u64)) as *mut u32).write_unaligned(v602);
																		v608 = v602.wrapping_add(v606);
																		if v118 {
																			v621 = v601.wrapping_add(1u32);
																			if v118 {
																				if ((v621 < v446)) {
																					(v601, v602) = (v621, v608);
																					continue 'l118;
																				} else {
																					v610 = v608;
																					break 'b114;
																				}
																			} else {
																				v610 = v608;
																				break 'b114;
																			}
																		} else {
																			v610 = v608;
																			break 'b114;
																		}
																	}
																} else {
																	v610 = 0u32;
																	break 'b114;
																}
															} else {
																v610 = 0u32;
																break 'b114;
															}
														}
														(((v41.wrapping_add((((v446 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v610);
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v585 = fla(cx.fp as u64 + 93952, 8);
												v589 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v445, 4);
												v590 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v589, v590), v442), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v594 = fla(cx.fp as u64 + 93956, 8);
												v598 = (((v41.wrapping_add((((v446 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v598 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v546, v547) = (v429, v430);
												break 'b111;
											}
										}
										v549 = fla(cx.fp as u64 + 93952, 8);
										v550 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v8, 8);
										(v492, v493, v494, v495) = (v427, v511, v546, v547);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v496 = fla(cx.fp as u64 + 95232, 8);
							v497 = fla(cx.fp as u64 + 91392, 8);
							cpy(at((cx.fp as u64 + 91392), iota(0), 8), at((cx.fp as u64 + 95232), iota(0), 8), &v8, 8);
							cpy(at((cx.fp as u64 + 91136), iota(0), 8), at((cx.fp as u64 + 91392), iota(0), 8), &v8, 8);
							v500 = any(&v434);
							if v500 {
								v629 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words2(v437); stj_u32(v434, add_r(splat(v431 as u32), v629), |j| ((0u64.wrapping_add((v229 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v634 = fla(cx.fp as u64 + 91140, 8);
						v635 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v636 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v637 = v431.wrapping_add(v636);
						v638 = v425.wrapping_add(v88);
						if ((v638 < v234)) {
							(v425, v426, v427, v428, v429, v430, v431) = (v638, v442, v492, v493, v494, v495, v637);
							continue 'l39;
						} else {
							v449 = v637;
							break 'b40;
						}
					}
				} else {
					v449 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v450 = cne_r(v87, splat(0u32 as u32));
				v451 = v450;
				v452 = bic_r(v8, v451);
				v453 = any(&v452);
				if v453 {
					v643 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v644 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					v645 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
					v646 = (((cx.fp as u64 + 84508).wrapping_add(first(&v452) as u64 * 64)) as *const u32).read_unaligned();
					v647 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v648 = (((cx.fp as u64 + 84492).wrapping_add(first(&v452) as u64 * 64)) as *const u32).read_unaligned();
					(((v644.wrapping_add(((v646.wrapping_add(4u32.wrapping_mul(v648)) as u64))) as u64)) as *mut u32).write_unaligned(v227);
					v654 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v655 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					v656 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
					v657 = (((cx.fp as u64 + 84512).wrapping_add(first(&v452) as u64 * 64)) as *const u32).read_unaligned();
					v658 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v659 = (((cx.fp as u64 + 84492).wrapping_add(first(&v452) as u64 * 64)) as *const u32).read_unaligned();
					(((v655.wrapping_add(((v657.wrapping_add(4u32.wrapping_mul(v659)) as u64))) as u64)) as *mut u32).write_unaligned(v449);
					v665 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v666 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					(((v666.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v227);
					v669 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v670 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					(((v670.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v449);
					v673 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v674 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					v675 = fla(cx.fp as u64 + 84528, 64);
					v676 = ld_u32(((cx.fp as u64 + 84528)) as *const u8, iota(0), 64);
					v677 = (((cx.fp as u64 + 84528).wrapping_add(first(&v452) as u64 * 64)) as *const u32).read_unaligned();
					(((v674.wrapping_add(((v677.wrapping_add(4u32.wrapping_mul(v227)) as u64))) as u64)) as *mut u32).write_unaligned(v449);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v453 {
					cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v452, 64);
					v687 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v688 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					v690 = (((v688.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v692 = bsl_r(v452, splat(if ((v690 != 0u32)) { u32::MAX } else { 0 }), v450);
					v695 = v692;
					break 'b70;
				} else {
					v695 = v450;
					break 'b70;
				}
			}
			v696 = v695;
			v697 = bic_r(v8, v696);
			v698 = any(&v697);
			if v698 {
				'b100: {
					v700 = fla(cx.fp as u64 + 46848, 104);
					v702 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v703 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v89, v702);
					cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v697, 64);
					v705 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v706 = (((cx.fp as u64 + 84480).wrapping_add(first(&v697) as u64 * 64)) as *const u64).read_unaligned();
					v708 = (((v706.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v709 = fla(cx.fp as u64 + 50176, 104);
					v711 = splat(if ((v703 == v703)) { u32::MAX } else { 0 });
					v712 = bic_r(v697, v711);
					v713 = (l64(v161)[first(&v697)] as u64);
					v715 = eq64(v161, splat64(v713 as u64));
					v716 = bic_r(v697, v715);
					v717 = orr_r(v712, v716);
					v718 = any(&v717);
					if v718 {
						ia2f658618473226e(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, splat64(v703 as u64), v161, splat(v708 as u32));
						v722 = fla(cx.fp as u64 + 110080, 104);
						cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v697, 104);
						break 'b100;
					} else {
						icd19500903a878d0(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v703, v713, v708);
						v726 = (cx.fp as u64 + 110080);
						cpy(at((cx.fp as u64 + 50176), iota(0), 104), [(v726 as u64); 8], &v697, 104);
						break 'b100;
					}
				}
				'b115: {
					cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v697, 104);
					i3f2c0aebc2c28958(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v161, v167, v190, v700, 3u32, v114);
					v731 = v114.wrapping_add(360u64);
					v732 = (((v731 as u64)) as *const u32).read_unaligned();
					v733 = (v732 != 0u32);
					if v733 {
						v741 = splat(if v733 { u32::MAX } else { 0 });
						break 'b115;
					} else {
						v737 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v739 = bsl_r(v697, splat(if ((v737 != 0u32)) { u32::MAX } else { 0 }), splat(if v733 { u32::MAX } else { 0 }));
						v741 = v739;
						break 'b115;
					}
				}
				'b127: {
					v743 = (words2(and_r(v741, splat(1)))[first(&v697)] as i32);
					if ((!((v743 != 0)))) {
						'b130: {
							v747 = fla(cx.fp as u64 + 53504, 472);
							v748 = any(&v716);
							if v748 {
								iee19c1017bf1e8f1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v161, splat64(v190 as u64));
								v755 = fla(cx.fp as u64 + 121344, 472);
								cpy(at((cx.fp as u64 + 53504), iota(0), 472), at((cx.fp as u64 + 121344), iota(0), 472), &v697, 472);
								break 'b130;
							} else {
								i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v713, v190);
								v759 = (cx.fp as u64 + 121344);
								cpy(at((cx.fp as u64 + 53504), iota(0), 472), [(v759 as u64); 8], &v697, 472);
								break 'b130;
							}
						}
						i33184a7fbfd6c087(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v190, v747, v114);
						break 'b127;
					} else {
						break 'b127;
					}
				}
				'b135: {
					v751 = (((v731 as u64)) as *const u32).read_unaligned();
					v752 = (v751 != 0u32);
					if v752 {
						v770 = splat(if v752 { u32::MAX } else { 0 });
						break 'b135;
					} else {
						v766 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v768 = bsl_r(v697, splat(if ((v766 != 0u32)) { u32::MAX } else { 0 }), splat(if v752 { u32::MAX } else { 0 }));
						v770 = v768;
						break 'b135;
					}
				}
				v772 = (words2(and_r(v770, splat(1)))[first(&v697)] as i32);
				if ((!((v772 != 0)))) {
					'b140: {
						v776 = fla(cx.fp as u64 + 68608, 472);
						v777 = any(&v716);
						if v777 {
							iee19c1017bf1e8f1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v161, splat64(v190 as u64));
							v781 = fla(cx.fp as u64 + 121344, 472);
							cpy(at((cx.fp as u64 + 68608), iota(0), 472), at((cx.fp as u64 + 121344), iota(0), 472), &v697, 472);
							break 'b140;
						} else {
							i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v713, v190);
							v785 = (cx.fp as u64 + 121344);
							cpy(at((cx.fp as u64 + 68608), iota(0), 472), [(v785 as u64); 8], &v697, 472);
							break 'b140;
						}
					}
					i5a96d648e8103f87(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v161, v190, v776, v114);
					return;
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

/// `runs_set`, called.
pub(super) unsafe fn i38ac87805eb4f2d8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v33: R<4>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words2(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 2]))));
		{ let i = words2(v29); stj_u32(v0, (lo::<2, 4>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i38ba5c14884cd26d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<4>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i67b4eb5f18b84580(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `wave_retract_clear_items`'s chunk of every lane.
pub(super) unsafe fn i38d35c15304d5693(cx: Cx) {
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
	i0b0e560baf9b58a9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_clear_items_n`, called.
pub(super) unsafe fn i38ea60f592ff8f1c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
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
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `phase_bloom_open`, called.
pub(super) unsafe fn i3906c9c7ad4f1d3a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: u32;
	let mut v44: u32;
	let mut v41: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v42: u32;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v80: R<2>;
	v0 = k;
	v6 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a2.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
	v22 = i7ca2e0a95151121e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v0, v19);
	(v24, v25, v26, v27) = (v0, splat(0u32 as u32), splat(v6 as u32), v8);
	'l1: loop {
		v28 = any(&v24);
		if v28 {
			v31 = clt_r(v25, splat(v22 as u32));
			v32 = and_r(v24, v31);
			v33 = any(&v32);
			if v33 {
				'b10: {
					v38 = v21.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v33 {
						if ((1u32 < v38)) {
							v41 = 1u32;
							'l11: loop {
								v42 = v41.wrapping_mul(2u32);
								if v33 {
									if ((v42 < v38)) {
										v41 = v42;
										continue 'l11;
									} else {
										v44 = v42;
										break 'b10;
									}
								} else {
									v44 = v42;
									break 'b10;
								}
							}
						} else {
							v44 = 1u32;
							break 'b10;
						}
					} else {
						v44 = 1u32;
						break 'b10;
					}
				}
				'b16: {
					v45 = bsl_r(v32, splat(v44 as u32), v26);
					v46 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v32, a3, 1u32, 64u32, 64u32);
					v48 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v32, a3, 1u32, mul_r(splat(8u32 as u32), v45), 64u32);
					v49 = ceq_r(v46, splat(4294967295u32 as u32));
					v52 = orr_r(v49, ceq_r(v48, splat(4294967295u32 as u32)));
					v53 = and_r(v32, v52);
					v54 = orr_r(v27, v53);
					v55 = bic_r(v32, v54);
					v56 = any(&v55);
					if v56 {
						i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v55, a1, v46, v48, v45, 8u32);
						v69 = ie7a688e623432f08(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v55, v19, v25);
						v71 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v69));
						v73 = add64(splat64(a1 as u64), cat_w(v71, R([vdupq_n_u32(0); 2])));
						{ let i = words2(v71); stj_u64(v55, cat_w(v46, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b16;
					} else {
						break 'b16;
					}
				}
				if v56 {
					v80 = bsl_r(v55, add_r(v25, splat(1u32 as u32)), v25);
					(v24, v25, v26, v27) = (v55, v80, v45, v54);
					continue 'l1;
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

/// `clif_t_ld`, called.
pub(super) unsafe fn i3922d14068969d21(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<4>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 2]));
			v18 = i9f1c2144d8eaee1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
			if ((a3 >= 8u32)) {
				v23 = v18;
				break 'b5;
			} else {
				'b8: {
					v26 = 8u32.wrapping_mul(a3);
					if ((v26 >= 64u32)) {
						v29 = (!0u64);
						v35 = v29;
						break 'b8;
					} else {
						v33 = 1u64.wrapping_shl(((v26 as u64)) as u32).wrapping_sub(1u64);
						v35 = v33;
						break 'b8;
					}
				}
				v36 = and_r(v18, splat64(v35 as u64));
				v23 = v36;
				break 'b5;
			}
		} else {
			v21 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `order_passes_items`'s chunk of every lane.
pub(super) unsafe fn i3944ee2d9528a783(cx: Cx) {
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
	i119598a1f540ed70(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_ours`, called.
pub(super) unsafe fn i3977ec945cbe651d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = add64(a2, splat64(324u64 as u64));
				v30 = lda_u32(v29, v1);
				v37 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v38 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v37, splat(a4 as u32));
				v39 = (a5 == 6u32);
				if v39 {
					v49 = splat(if v39 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v46 = ie3181095266de55a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v38);
					v47 = cne_r(v46, splat(a5 as u32));
					v49 = v47;
					break 'b6;
				}
			}
			'b9: {
				v50 = v49;
				v51 = bic_r(v1, v50);
				v52 = any(&v51);
				if v52 {
					v54 = lda_u32(v29, v51);
					v61 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v54, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v51);
					v62 = i26f779de2a59e232(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v51, a0, a1, v61);
					v64 = bsl_r(v51, ceq_r(v62, R([vdupq_n_u32(0); 2])), v49);
					v67 = v64;
					break 'b9;
				} else {
					v67 = v49;
					break 'b9;
				}
			}
			v68 = v67;
			v69 = and_r(v1, v68);
			v70 = bic_r(v1, v69);
			v71 = bsl_r(v70, v38, splat(4294967295u32 as u32));
			v43 = v71;
			break 'b5;
		} else {
			v41 = i065208ac41c5e400(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3, a4, a5);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `replaced_one`, called.
pub(super) unsafe fn i39873e2fbd319a09(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<2>, a4: u32, a5: u32, a6: R<4>, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: u64;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v93: R<4>;
	let mut v97: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: u64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v192: bool;
	let mut v188: R<2>;
	let mut v236: R<4>;
	let mut v240: R<4>;
	let mut v106: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v108: R<2>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v194: R<2>;
	let mut v196: R<4>;
	let mut v250: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v218: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v142: bool;
	let mut v138: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v279: R<4>;
	let mut v280: u64;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: u64;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v300: R<4>;
	let mut v304: R<4>;
	let mut v382: bool;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v293: R<2>;
	let mut v170: R<2>;
	let mut v313: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v402: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v455: bool;
	let mut v451: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v413: bool;
	let mut v409: R<2>;
	let mut v445: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v475: R<2>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v460: R<4>;
	let mut v344: bool;
	let mut v340: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v433: R<2>;
	let mut v434: R<4>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v418: R<4>;
	let mut v483: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v441: R<2>;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<4>;
	let mut v372: R<2>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a6)[first(&v2)] as u64);
		v29 = eq64(a6, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add64(a2, splat64(600u64 as u64));
			v35 = lda_u64(v34, v2);
			v37 = cat_w(mul_r(splat(4u32 as u32), a3), R([vdupq_n_u32(0); 2]));
			v41 = lda_u32(add64(a2, add64(v35, v37)), v2);
			v43 = ceq_r(v41, splat((0i64 as i32) as u32));
			v44 = and_r(v2, v43);
			v45 = bic_r(v2, v44);
			v46 = any(&v45);
			if v46 {
				'b10: {
					v52 = lda_u64(v34, v45);
					v56 = lda_u32(add64(a2, add64(v52, v37)), v45);
					v58 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v56.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v59 = and_r(v45, v58);
					v60 = any(&v59);
					if v60 {
						'b11: {
							if ((a1 == 4294967295u32)) {
								break 'b11;
							} else {
								if ((a5 == 0u32)) {
									break 'b11;
								} else {
									if v60 {
										'b26: {
											v78 = fla(cx.fp as u64 + 7680, 352);
											v79 = fla(cx.fp as u64 + 18944, 352);
											v80 = (l64(a0)[first(&v59)] as u64);
											v82 = eq64(a0, splat64(v80 as u64));
											v83 = bic_r(v59, v82);
											v84 = (l64(a2)[first(&v59)] as u64);
											v86 = eq64(a2, splat64(v84 as u64));
											v87 = bic_r(v59, v86);
											v88 = orr_r(v83, v87);
											v89 = any(&v88);
											if v89 {
												ibcfb186f8762bf36(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
												v93 = fla(cx.fp as u64 + 60928, 352);
												cpy(at((cx.fp as u64 + 18944), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v59, 352);
												break 'b26;
											} else {
												ib93a58be82757a7e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v80, a1, v84, a3, a5);
												v97 = fla(cx.fp as u64 + 60928, 352);
												cpy(at((cx.fp as u64 + 18944), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v59, 352);
												break 'b26;
											}
										}
										cpy(at((cx.fp as u64 + 7680), iota(0), 352), at((cx.fp as u64 + 18944), iota(0), 352), &v59, 352);
										v101 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v78);
										(v103, v104, v105) = (v59, v101, splat(0u32 as u32));
										'l31: loop {
											'b43: {
												v106 = any(&v103);
												if v106 {
													v114 = cne_r(v104, splat(4294967295u32 as u32));
													v115 = and_r(v103, v114);
													v116 = any(&v115);
													if v116 {
														'b55: {
															v119 = ief86be926cc1e57a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v115, a0, a1, v104, a2, a3, a5);
															v120 = v119;
															v121 = and_r(v115, v120);
															v122 = any(&v121);
															if v122 {
																'b61: {
																	v126 = ne64(a6, splat64(0u64 as u64));
																	v127 = and_r(v121, v126);
																	v128 = any(&v127);
																	if v128 {
																		(v140, v141) = (v127, splat(0u32 as u32));
																		'l60: loop {
																			'b73: {
																				v142 = any(&v140);
																				if v142 {
																					v157 = clt_r(v141, splat(a4 as u32));
																					v158 = and_r(v140, v157);
																					v159 = any(&v158);
																					if v159 {
																						v162 = add_r(a7, v105);
																						v163 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a0, splat(a1 as u32), v104, v141);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a6, v162, v141, v163);
																						v165 = bic_r(v158, v44);
																						v166 = any(&v165);
																						if v166 {
																							v170 = bsl_r(v165, add_r(v141, splat(1u32 as u32)), v141);
																							(v140, v141) = (v165, v170);
																							continue 'l60;
																						} else {
																							break 'b73;
																						}
																					} else {
																						break 'b73;
																					}
																				} else {
																					break 'b73;
																				}
																			}
																			v144 = bic_r(v127, v44);
																			v145 = add_r(a7, v105);
																			v147 = lda_u64(add64(a6, splat64(600u64 as u64)), v144);
																			sta_u32(add64(a6, add64(v147, cat_w(mul_r(splat(4u32 as u32), v145), R([vdupq_n_u32(0); 2])))), v144, splat((-1i64 as i32) as u32));
																			ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v144, a6, v145, splat((-1i64 as i32) as u32));
																			break 'b61;
																		}
																	} else {
																		break 'b61;
																	}
																}
																v138 = bsl_r(v121, add_r(v105, splat(1u32 as u32)), v105);
																v131 = v138;
																break 'b55;
															} else {
																v131 = v105;
																break 'b55;
															}
														}
														v132 = bic_r(v115, v44);
														v133 = any(&v132);
														if v133 {
															v173 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v132, v78);
															v174 = bsl_r(v132, v173, v104);
															(v103, v104, v105) = (v132, v174, v131);
															continue 'l31;
														} else {
															v108 = v131;
															break 'b43;
														}
													} else {
														v108 = v105;
														break 'b43;
													}
												} else {
													v108 = v105;
													break 'b43;
												}
											}
											v109 = bic_r(v59, v44);
											v110 = bsl_r(v109, v108, splat(0u32 as u32));
											v111 = orr_r(v44, v109);
											(v66, v67) = (v111, v110);
											break 'b10;
										}
									} else {
										(v66, v67) = (v44, splat(0u32 as u32));
										break 'b10;
									}
								}
							}
						}
						v71 = orr_r(v44, v59);
						(v66, v67) = (v71, splat(0u32 as u32));
						break 'b10;
					} else {
						(v66, v67) = (v44, splat(0u32 as u32));
						break 'b10;
					}
				}
				v68 = bic_r(v45, v66);
				v69 = any(&v68);
				if v69 {
					if ((a1 == 4294967295u32)) {
						'b28: {
							v181 = ne64(a6, splat64(0u64 as u64));
							v182 = and_r(v68, v181);
							v183 = any(&v182);
							if v183 {
								(v190, v191) = (v182, splat(0u32 as u32));
								'l27: loop {
									'b39: {
										v192 = any(&v190);
										if v192 {
											v206 = clt_r(v191, splat(a4 as u32));
											v207 = and_r(v190, v206);
											v208 = any(&v207);
											if v208 {
												v211 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a2, a3, v191);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a6, a7, v191, v211);
												v213 = bic_r(v207, v66);
												v214 = any(&v213);
												if v214 {
													v218 = bsl_r(v213, add_r(v191, splat(1u32 as u32)), v191);
													(v190, v191) = (v213, v218);
													continue 'l27;
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									}
									v194 = bic_r(v182, v66);
									v196 = lda_u64(add64(a6, splat64(600u64 as u64)), v194);
									sta_u32(add64(a6, add64(v196, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 2])))), v194, splat((1i64 as i32) as u32));
									ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v194, a6, a7, splat((1i64 as i32) as u32));
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v188 = bsl_r(v68, splat(1u32 as u32), v67);
						v50 = v188;
						break 'b5;
					} else {
						if v69 {
							'b34: {
								v221 = fla(cx.fp as u64 + 7424, 352);
								v222 = fla(cx.fp as u64 + 18688, 352);
								v223 = (l64(a0)[first(&v68)] as u64);
								v225 = eq64(a0, splat64(v223 as u64));
								v226 = bic_r(v68, v225);
								v227 = (l64(a2)[first(&v68)] as u64);
								v229 = eq64(a2, splat64(v227 as u64));
								v230 = bic_r(v68, v229);
								v231 = orr_r(v226, v230);
								v232 = any(&v231);
								if v232 {
									ibcfb186f8762bf36(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
									v236 = fla(cx.fp as u64 + 60928, 352);
									cpy(at((cx.fp as u64 + 18688), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v68, 352);
									break 'b34;
								} else {
									ib93a58be82757a7e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v223, a1, v227, a3, a5);
									v240 = fla(cx.fp as u64 + 60928, 352);
									cpy(at((cx.fp as u64 + 18688), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v68, 352);
									break 'b34;
								}
							}
							cpy(at((cx.fp as u64 + 7424), iota(0), 352), at((cx.fp as u64 + 18688), iota(0), 352), &v68, 352);
							v244 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v221);
							(v246, v247, v248, v249) = (v68, v244, v67, v66);
							'l40: loop {
								'b52: {
									v250 = any(&v246);
									if v250 {
										v258 = cne_r(v247, splat(4294967295u32 as u32));
										v259 = and_r(v246, v258);
										v260 = any(&v259);
										if v260 {
											v263 = ief86be926cc1e57a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v259, a0, a1, v247, a2, a3, a4);
											v264 = v263;
											v265 = and_r(v259, v264);
											v266 = bsl_r(v265, splat(0u32 as u32), v248);
											v267 = orr_r(v249, v265);
											v268 = bic_r(v259, v267);
											v269 = any(&v268);
											if v269 {
												v272 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v268, v221);
												v273 = bsl_r(v268, v272, v247);
												(v246, v247, v248, v249) = (v268, v273, v266, v267);
												continue 'l40;
											} else {
												(v252, v253) = (v267, v266);
												break 'b52;
											}
										} else {
											(v252, v253) = (v249, v248);
											break 'b52;
										}
									} else {
										(v252, v253) = (v249, v248);
										break 'b52;
									}
								}
								v254 = bic_r(v68, v252);
								v255 = any(&v254);
								if v255 {
									'b82: {
										if ((a5 > 0u32)) {
											'b74: {
												v279 = fla(cx.fp as u64 + 30208, 352);
												v280 = (l64(a0)[first(&v254)] as u64);
												v282 = eq64(a0, splat64(v280 as u64));
												v283 = bic_r(v254, v282);
												v284 = (l64(a2)[first(&v254)] as u64);
												v286 = eq64(a2, splat64(v284 as u64));
												v287 = bic_r(v254, v286);
												v288 = orr_r(v283, v287);
												v289 = any(&v288);
												if v289 {
													ibcfb186f8762bf36(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
													v300 = fla(cx.fp as u64 + 60928, 352);
													cpy(at((cx.fp as u64 + 30208), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v254, 352);
													break 'b74;
												} else {
													ib93a58be82757a7e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v280, a1, v284, a3, a5);
													v304 = fla(cx.fp as u64 + 60928, 352);
													cpy(at((cx.fp as u64 + 30208), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v254, 352);
													break 'b74;
												}
											}
											cpy(at((cx.fp as u64 + 7424), iota(0), 352), at((cx.fp as u64 + 30208), iota(0), 352), &v254, 352);
											v308 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v221);
											(v310, v311, v312) = (v254, v308, splat(0u32 as u32));
											'l79: loop {
												v313 = any(&v310);
												if v313 {
													v316 = cne_r(v311, splat(4294967295u32 as u32));
													v317 = and_r(v310, v316);
													v318 = any(&v317);
													if v318 {
														'b106: {
															v321 = ief86be926cc1e57a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v317, a0, a1, v311, a2, a3, a5);
															v322 = v321;
															v323 = and_r(v317, v322);
															v324 = any(&v323);
															if v324 {
																'b113: {
																	v328 = ne64(a6, splat64(0u64 as u64));
																	v329 = and_r(v323, v328);
																	v330 = any(&v329);
																	if v330 {
																		(v342, v343) = (v329, splat(0u32 as u32));
																		'l112: loop {
																			'b127: {
																				v344 = any(&v342);
																				if v344 {
																					v359 = clt_r(v343, splat(a4 as u32));
																					v360 = and_r(v342, v359);
																					v361 = any(&v360);
																					if v361 {
																						v364 = add_r(a7, v312);
																						v365 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a0, splat(a1 as u32), v311, v343);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a6, v364, v343, v365);
																						v367 = bic_r(v360, v252);
																						v368 = any(&v367);
																						if v368 {
																							v372 = bsl_r(v367, add_r(v343, splat(1u32 as u32)), v343);
																							(v342, v343) = (v367, v372);
																							continue 'l112;
																						} else {
																							break 'b127;
																						}
																					} else {
																						break 'b127;
																					}
																				} else {
																					break 'b127;
																				}
																			}
																			v346 = bic_r(v329, v252);
																			v347 = add_r(a7, v312);
																			v349 = lda_u64(add64(a6, splat64(600u64 as u64)), v346);
																			sta_u32(add64(a6, add64(v349, cat_w(mul_r(splat(4u32 as u32), v347), R([vdupq_n_u32(0); 2])))), v346, splat((-1i64 as i32) as u32));
																			ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v346, a6, v347, splat((-1i64 as i32) as u32));
																			break 'b113;
																		}
																	} else {
																		break 'b113;
																	}
																}
																v340 = bsl_r(v323, add_r(v312, splat(1u32 as u32)), v312);
																v333 = v340;
																break 'b106;
															} else {
																v333 = v312;
																break 'b106;
															}
														}
														v334 = bic_r(v317, v252);
														v335 = any(&v334);
														if v335 {
															v375 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v334, v221);
															v376 = bsl_r(v334, v375, v311);
															(v310, v311, v312) = (v334, v376, v333);
															continue 'l79;
														} else {
															v293 = v333;
															break 'b82;
														}
													} else {
														v293 = v312;
														break 'b82;
													}
												} else {
													v293 = v312;
													break 'b82;
												}
											}
										} else {
											v291 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32));
											(v379, v380, v381) = (v254, splat(0u32 as u32), splat(0u32 as u32));
											'l70: loop {
												v382 = any(&v379);
												if v382 {
													v385 = clt_r(v380, v291);
													v386 = and_r(v379, v385);
													v387 = any(&v386);
													if v387 {
														'b93: {
															v390 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v386, a0, splat(a1 as u32), v380);
															v391 = v390;
															v392 = and_r(v386, v391);
															v393 = any(&v392);
															if v393 {
																'b99: {
																	v397 = ne64(a6, splat64(0u64 as u64));
																	v398 = and_r(v392, v397);
																	v399 = any(&v398);
																	if v399 {
																		(v411, v412) = (v398, splat(0u32 as u32));
																		'l98: loop {
																			'b118: {
																				v413 = any(&v411);
																				if v413 {
																					v428 = clt_r(v412, splat(a4 as u32));
																					v429 = and_r(v411, v428);
																					v430 = any(&v429);
																					if v430 {
																						v433 = add_r(a7, v381);
																						v434 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a0, splat(a1 as u32), v380, v412);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a6, v433, v412, v434);
																						v436 = bic_r(v429, v252);
																						v437 = any(&v436);
																						if v437 {
																							v441 = bsl_r(v436, add_r(v412, splat(1u32 as u32)), v412);
																							(v411, v412) = (v436, v441);
																							continue 'l98;
																						} else {
																							break 'b118;
																						}
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			}
																			v415 = bic_r(v398, v252);
																			v416 = add_r(a7, v381);
																			v418 = lda_u64(add64(a6, splat64(600u64 as u64)), v415);
																			sta_u32(add64(a6, add64(v418, cat_w(mul_r(splat(4u32 as u32), v416), R([vdupq_n_u32(0); 2])))), v415, splat((-1i64 as i32) as u32));
																			ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v415, a6, v416, splat((-1i64 as i32) as u32));
																			break 'b99;
																		}
																	} else {
																		break 'b99;
																	}
																}
																v409 = bsl_r(v392, add_r(v381, splat(1u32 as u32)), v381);
																v402 = v409;
																break 'b93;
															} else {
																v402 = v381;
																break 'b93;
															}
														}
														v403 = bic_r(v386, v252);
														v404 = any(&v403);
														if v404 {
															v445 = bsl_r(v403, add_r(v380, splat(1u32 as u32)), v380);
															(v379, v380, v381) = (v403, v445, v402);
															continue 'l70;
														} else {
															v293 = v402;
															break 'b82;
														}
													} else {
														v293 = v381;
														break 'b82;
													}
												} else {
													v293 = v381;
													break 'b82;
												}
											}
										}
									}
									'b95: {
										v295 = ne64(a6, splat64(0u64 as u64));
										v296 = and_r(v254, v295);
										v297 = any(&v296);
										if v297 {
											(v453, v454) = (v296, splat(0u32 as u32));
											'l94: loop {
												'b111: {
													v455 = any(&v453);
													if v455 {
														v470 = clt_r(v454, splat(a4 as u32));
														v471 = and_r(v453, v470);
														v472 = any(&v471);
														if v472 {
															v475 = add_r(a7, v293);
															v476 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a2, a3, v454);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a6, v475, v454, v476);
															v478 = bic_r(v471, v252);
															v479 = any(&v478);
															if v479 {
																v483 = bsl_r(v478, add_r(v454, splat(1u32 as u32)), v454);
																(v453, v454) = (v478, v483);
																continue 'l94;
															} else {
																break 'b111;
															}
														} else {
															break 'b111;
														}
													} else {
														break 'b111;
													}
												}
												v457 = bic_r(v296, v252);
												v458 = add_r(a7, v293);
												v460 = lda_u64(add64(a6, splat64(600u64 as u64)), v457);
												sta_u32(add64(a6, add64(v460, cat_w(mul_r(splat(4u32 as u32), v458), R([vdupq_n_u32(0); 2])))), v457, splat((1i64 as i32) as u32));
												ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v457, a6, v458, splat((1i64 as i32) as u32));
												break 'b95;
											}
										} else {
											break 'b95;
										}
									}
									v451 = bsl_r(v254, add_r(v293, splat(1u32 as u32)), v253);
									v50 = v451;
									break 'b5;
								} else {
									v50 = v253;
									break 'b5;
								}
							}
						} else {
							v50 = v67;
							break 'b5;
						}
					}
				} else {
					v50 = v67;
					break 'b5;
				}
			} else {
				v50 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v48 = i23f5b357bf919da9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, v27, a7);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `phase_ixopen`, called.
pub(super) unsafe fn i39b3666f666d5bfa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: u64;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v94: R<2>;
	let mut v97: u64;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v173: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u32;
	let mut v182: u16;
	let mut v183: u32;
	let mut v184: u64;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v264: R<2>;
	let mut v213: u64;
	let mut v214: u32;
	let mut v217: R<2>;
	let mut v218: u64;
	let mut v219: u32;
	let mut v223: u32;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v241: R<2>;
	let mut v243: R<4>;
	let mut v244: u32;
	let mut v248: R<2>;
	let mut v249: u32;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v259: u32;
	v2 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v26 = (cx.fp as u64 + 256);
	{ let f = [(a1 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v26 as u64) as *mut u8, 472); }
	(v29, v30, v31, v32, v33, v34) = (v2, splat(0u32 as u32), v8, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v35 = any(&v29);
		if v35 {
			v37 = (((v26 as u64)) as *const u32).read_unaligned();
			v39 = clt_r(v30, splat(v37 as u32));
			v40 = and_r(v29, v39);
			v41 = any(&v40);
			if v41 {
				v44 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v40, splat64(a0 as u64), splat64(v26 as u64), v30);
				v45 = v26.wrapping_add(16u64);
				v46 = cat_w(v30, R([vdupq_n_u32(0); 2]));
				v47 = mul64(v46, splat64(4u64 as u64));
				v49 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v40, v30), 4);
				v50 = add_r(v44, splat(0u32 as u32));
				{ let i = words2(v50); stj_u32(v40, v49, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v56, v57) = (v40, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v58 = any(&v56);
						if v58 {
							v69 = clt_r(v57, v49);
							v70 = and_r(v56, v69);
							v71 = any(&v70);
							if v71 {
								v76 = add64(add64(splat64(a0 as u64), cat_w(v44, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
								v79 = add64(v76, cat_w(mul_r(splat(2u32 as u32), v57), R([vdupq_n_u32(0); 2])));
								v80 = v26.wrapping_add(56u64);
								v82 = add64(splat64(v80 as u64), mul64(v46, splat64(32u64 as u64)));
								v86 = lda_u32(add64(v82, mul64(cat_w(v57, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v70);
								sta_u16(v79, v70, and_r(v86, splat(0xffff)));
								v89 = bic_r(v70, v31);
								v90 = any(&v89);
								if v90 {
									v94 = bsl_r(v89, add_r(v57, splat(1u32 as u32)), v57);
									(v56, v57) = (v89, v94);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v60 = bic_r(v40, v31);
						v61 = (cx.fp as u64 + 260);
						v62 = (((base_on(&v60, (v61 as u64)) as u64)) as *const u32).read_unaligned();
						v64 = cge_r(v30, splat(v62 as u32));
						v65 = and_r(v60, v64);
						v66 = any(&v65);
						if v66 {
							'b19: {
								v97 = v26.wrapping_add(36u64);
								v99 = ld_u32((0u64.wrapping_add((v97 as u64))) as *const u8, ix_on(v65, v30), 4);
								v102 = cne_r(and_r(v99, splat(2u32 as u32)), splat(0u32 as u32));
								v103 = and_r(v65, v102);
								v104 = bic_r(v65, v102);
								v105 = any(&v103);
								if v105 {
									v116 = (cx.fp as u64 + 476);
									v117 = (((v116 as u64)) as *const u32).read_unaligned();
									v121 = bsl_r(v103, splat(v117.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0) as u32), v32);
									v124 = v121;
									break 'b19;
								} else {
									v124 = v32;
									break 'b19;
								}
							}
							v125 = bsl_r(v104, splat(0u32 as u32), v124);
							v128 = cne_r(and_r(v99, splat(4u32 as u32)), splat(0u32 as u32));
							v129 = and_r(v65, v128);
							v130 = bic_r(v65, v128);
							v131 = (cx.fp as u64 + 476);
							v132 = (((base_on(&v129, (v131 as u64)) as u64)) as *const u32).read_unaligned();
							v134 = bsl_r(v130, splat(0u32 as u32), bsl_r(v129, splat(v132 as u32), v33));
							v135 = (((v131 as u64)) as *const u32).read_unaligned();
							v137 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, splat(4u32.wrapping_mul(v135) as u32), splat(8u32 as u32));
							v139 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, mul_r(splat(8u32 as u32), v125), 8u32);
							v140 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, v134, 8u32);
							v141 = ceq_r(v137, splat(4294967295u32 as u32));
							v143 = orr_r(v141, ceq_r(v139, splat(4294967295u32 as u32)));
							v146 = orr_r(v143, ceq_r(v140, splat(4294967295u32 as u32)));
							v147 = and_r(v65, v146);
							v148 = orr_r(v31, v147);
							v149 = bic_r(v65, v148);
							v150 = any(&v149);
							if v150 {
								v152 = add_r(v44, splat(4u32 as u32));
								{ let i = words2(v152); stj_u32(v149, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v156 = add_r(v44, splat(40u32 as u32));
								v157 = (((v131 as u64)) as *const u32).read_unaligned();
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, v156, v137, splat(v157 as u32), 4u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, add_r(v44, splat(56u32 as u32)), v139, v125, 8u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, add_r(v44, splat(72u32 as u32)), v140, v134, 1u32);
								(v108, v109, v110, v111) = (v149, v148, v125, v134);
								break 'b18;
							} else {
								(v108, v109, v110, v111) = (v8, v148, v125, v134);
								break 'b18;
							}
						} else {
							(v108, v109, v110, v111) = (v8, v31, v32, v33);
							break 'b18;
						}
					}
					'b26: {
						v112 = bic_r(v60, v108);
						v113 = bic_r(v112, v109);
						v114 = any(&v113);
						if v114 {
							'b27: {
								v165 = ceq_r(v49, splat(1u32 as u32));
								v166 = v165;
								v167 = and_r(v113, v166);
								v168 = (cx.fp as u64 + 472);
								v169 = (((base_on(&v167, (v168 as u64)) as u64)) as *const u32).read_unaligned();
								v173 = (((base_on(&v167, (a0.wrapping_add(((v169.wrapping_add(32u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v175 = and_r(v165, splat(if ((v173 == 1u32)) { u32::MAX } else { 0 }));
								v176 = v175;
								v177 = and_r(v113, v176);
								v178 = (((base_on(&v177, (v168 as u64)) as u64)) as *const u32).read_unaligned();
								v182 = (((base_on(&v177, (a0.wrapping_add(((v178 as u64))).wrapping_add(16u64) as u64)) as u64)) as *const u16).read_unaligned();
								v183 = (v182 as u32);
								v184 = v26.wrapping_add(56u64);
								v188 = ld_u32(base_on(&v177, 0u64.wrapping_add((v184 as u64)).wrapping_add(0u64)), ix_on(v177, v30), 32);
								v191 = and_r(v175, ceq_r(splat(v183 as u32), v188));
								v192 = and_r(v113, v191);
								v193 = any(&v192);
								if v193 {
									v201 = add_r(v44, splat(4u32 as u32));
									{ let i = words2(v201); stj_u32(v192, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v205 = orr_r(v108, v192);
									v208 = v205;
									break 'b27;
								} else {
									v208 = v108;
									break 'b27;
								}
							}
							v209 = bic_r(v113, v208);
							v210 = bic_r(v209, v109);
							v211 = any(&v210);
							if v211 {
								'b34: {
									v213 = (cx.fp as u64 + 484);
									v214 = (((v213 as u64)) as *const u32).read_unaligned();
									v217 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v210, a2, 1u32, splat(4u32.wrapping_mul(v214.wrapping_add(1u32)) as u32), splat(8u32 as u32));
									v218 = (cx.fp as u64 + 476);
									v219 = (((v218 as u64)) as *const u32).read_unaligned();
									if ((v219 > 1u32)) {
										v223 = (((v218 as u64)) as *const u32).read_unaligned();
										v224 = bsl_r(v210, splat(v223 as u32), v34);
										v228 = v224;
										break 'b34;
									} else {
										v226 = bsl_r(v210, splat(1u32 as u32), v34);
										v228 = v226;
										break 'b34;
									}
								}
								v230 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v210, a2, 1u32, mul_r(splat(8u32 as u32), v228), 8u32);
								v231 = ceq_r(v217, splat(4294967295u32 as u32));
								v234 = orr_r(v231, ceq_r(v230, splat(4294967295u32 as u32)));
								v235 = and_r(v210, v234);
								v236 = orr_r(v109, v235);
								v237 = bic_r(v210, v208);
								v238 = bic_r(v237, v236);
								v239 = any(&v238);
								if v239 {
									v241 = add_r(v44, splat(24u32 as u32));
									v243 = add64(splat64(a0 as u64), cat_w(v241, R([vdupq_n_u32(0); 2])));
									v244 = (((v213 as u64)) as *const u32).read_unaligned();
									{ let i = words2(v241); stj_u64(v238, splat64(((v244.wrapping_sub(1u32) as u64)) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v248 = add_r(v44, splat(32u32 as u32));
									v249 = (((v213 as u64)) as *const u32).read_unaligned();
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v238, a0, v248, v217, splat(v249.wrapping_add(1u32) as u32), 4u32);
									v252 = add_r(v44, splat(40u32 as u32));
									v253 = (((v218 as u64)) as *const u32).read_unaligned();
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v238, a0, v252, v230, splat(v253 as u32), 4u32);
									v255 = add_r(v44, splat(48u32 as u32));
									v256 = (((v218 as u64)) as *const u32).read_unaligned();
									v258 = add_r(v230, splat(4u32.wrapping_mul(v256) as u32));
									v259 = (((v218 as u64)) as *const u32).read_unaligned();
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v238, a0, v255, v258, splat(v259 as u32), 4u32);
									(v196, v197) = (v236, v228);
									break 'b26;
								} else {
									(v196, v197) = (v236, v228);
									break 'b26;
								}
							} else {
								(v196, v197) = (v109, v34);
								break 'b26;
							}
						} else {
							(v196, v197) = (v109, v34);
							break 'b26;
						}
					}
					v198 = bic_r(v40, v196);
					v199 = any(&v198);
					if v199 {
						v264 = bsl_r(v198, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31, v32, v33, v34) = (v198, v264, v196, v110, v111, v197);
						continue 'l1;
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
	}
}

/// `delta_first`, called.
pub(super) unsafe fn i39ce0dab43b7ecfd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `consolidate_sketch_items_inner`, called.
pub(super) unsafe fn i3a2d39f546afe15c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = if96c11f5e6e95738(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9628aff795da6479(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_cout`, called.
pub(super) unsafe fn i3a2fa25f0677b4a6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v35: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = if3f7b09633e15388(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3, a4);
			v32 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v25), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
			v33 = and_r(v32, splat(7));
			v37 = v33;
			break 'b3;
		} else {
			v35 = if5947bdbb58436e0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `enc_sampled`, called.
pub(super) unsafe fn i3a40ebde172c7f2e(cx: Cx, k: R<2>, a0: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = add_r(v8, splat(v18.wrapping_sub(v7) as u32));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v12;
}


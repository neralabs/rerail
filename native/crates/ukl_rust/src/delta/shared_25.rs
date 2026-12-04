//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `anti_rows_anti`'s chunk of every lane.
pub(super) unsafe fn i45decc8c8b4c58ce(cx: Cx) {
	let mut v9: R<2>;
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
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v49: u32;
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
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<2>;
	let mut v193: u32;
	let mut v185: u32;
	let mut v187: u32;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: bool;
	let mut v202: bool;
	let mut v199: u32;
	let mut v200: bool;
	let mut v204: bool;
	let mut v207: bool;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: R<4>;
	let mut v249: bool;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v236: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v251: R<2>;
	let mut v240: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: u32;
	let mut v255: bool;
	let mut v243: R<2>;
	let mut v273: R<2>;
	let mut v276: u32;
	let mut v283: u32;
	let mut v278: u32;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v322: u64;
	let mut v323: R<2>;
	let mut v292: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v329: u32;
	let mut v330: u32;
	let mut v297: bool;
	let mut v333: u32;
	let mut v334: u32;
	let mut v548: R<2>;
	let mut v549: u32;
	let mut v550: u32;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v551: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v299: R<2>;
	let mut v300: u32;
	let mut v343: u64;
	let mut v344: u32;
	let mut v345: u32;
	let mut v346: R<4>;
	let mut v351: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v319: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v360: R<4>;
	let mut v365: R<2>;
	let mut v366: u32;
	let mut v363: R<4>;
	let mut v403: R<2>;
	let mut v404: u32;
	let mut v567: u64;
	let mut v568: u32;
	let mut v569: u64;
	let mut v570: u32;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: u32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v415: u32;
	let mut v575: R<2>;
	let mut v576: R<4>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: u32;
	let mut v381: R<2>;
	let mut v383: R<4>;
	let mut v386: R<4>;
	let mut v387: R<2>;
	let mut v388: u32;
	let mut v390: R<4>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v582: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v426: R<4>;
	let mut v427: R<2>;
	let mut v586: R<2>;
	let mut v587: u32;
	let mut v600: R<2>;
	let mut v634: R<4>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v525: u32;
	let mut v526: u32;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<4>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v601: R<2>;
	let mut v603: R<4>;
	let mut v606: R<4>;
	let mut v607: R<2>;
	let mut v608: u32;
	let mut v610: R<4>;
	let mut v637: R<2>;
	let mut v638: u32;
	let mut v651: R<2>;
	let mut v623: R<4>;
	let mut v624: R<4>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v542: R<2>;
	let mut v544: R<2>;
	let mut v534: R<4>;
	let mut v535: R<2>;
	let mut v536: u32;
	let mut v537: u32;
	let mut v538: u32;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v449: R<2>;
	let mut v450: u32;
	let mut v615: u32;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v780: u64;
	let mut v781: u32;
	let mut v782: u64;
	let mut v783: u32;
	let mut v784: u32;
	let mut v785: R<2>;
	let mut v787: R<2>;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v460: u32;
	let mut v660: u32;
	let mut v670: R<4>;
	let mut v671: R<2>;
	let mut v790: R<4>;
	let mut v791: R<2>;
	let mut v792: u32;
	let mut v794: u32;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v504: u32;
	let mut v479: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v488: R<4>;
	let mut v492: u32;
	let mut v797: u32;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v495: u32;
	let mut v496: u32;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v499: u64;
	let mut v500: u32;
	let mut v502: u32;
	let mut v696: R<2>;
	let mut v697: u32;
	let mut v710: R<2>;
	let mut v515: u32;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v711: R<4>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v719: R<4>;
	let mut v720: R<2>;
	let mut v761: u32;
	let mut v736: R<4>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v745: R<4>;
	let mut v749: u32;
	let mut v725: u32;
	let mut v692: R<4>;
	let mut v693: R<4>;
	let mut v752: u32;
	let mut v753: u32;
	let mut v756: u64;
	let mut v757: u32;
	let mut v759: u32;
	let mut v772: u32;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 2]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 528);
		v49 = 0u32;
		v52 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v92 = (cx.fp as u64 + 47616);
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v15, v13, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v15, v13, v95);
			v103 = v11.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v12.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v14.wrapping_add(v112);
			v114 = v15.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v42.wrapping_add(0u64);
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
		v131 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = (cx.fp as u64 + 29184);
				{ let f = [(v106 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v161 as u64) as *mut u8, 32); }
				v164 = (((v103.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v165 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v89, v164);
				v166 = (cx.fp as u64 + 29192);
				v167 = (((v166 as u64)) as *const u64).read_unaligned();
				v169 = v165.wrapping_add(((v167 as u64)));
				v171 = (((v103.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v172 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v89, v171);
				v173 = (cx.fp as u64 + 30720);
				{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v173 as u64) as *mut u8, 176); }
				v175 = (cx.fp as u64 + 36352);
				{ let f = [(v161 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v175 as u64) as *mut u8, 32); }
				v177 = (((v175 as u64)) as *const u64).read_unaligned();
				v178 = (v177 as u32);
				v179 = (cx.fp as u64 + 36380);
				v180 = (((v179 as u64)) as *const u32).read_unaligned();
				if ((v180 != 0u32)) {
					v193 = 0u32;
					break 'b28;
				} else {
					v185 = (((v169.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v187 = (((v169.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					v189 = splat(if ((v185 < v187)) { u32::MAX } else { 0 });
					v190 = bic_r(v9, v189);
					v191 = if any(&v190) { v187 } else { v185 };
					v193 = v191;
					break 'b28;
				}
			}
			'b31: {
				v194 = (cx.fp as u64 + 36376);
				v195 = (((v194 as u64)) as *const u32).read_unaligned();
				v196 = (v195 != 0u32);
				if v196 {
					v202 = v196;
					break 'b31;
				} else {
					v199 = (((v179 as u64)) as *const u32).read_unaligned();
					v200 = (v199 != 0u32);
					v202 = v200;
					break 'b31;
				}
			}
			'b34: {
				if v202 {
					v204 = (v178 != 4294967295u32);
					v207 = v204;
					break 'b34;
				} else {
					v207 = v202;
					break 'b34;
				}
			}
			'b37: {
				if v207 {
					v209 = i14bbab4b666cc2d3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v9, v173, v178);
					v212 = v209;
					break 'b37;
				} else {
					v212 = splat(0u32 as u32);
					break 'b37;
				}
			}
			(v214, v215, v216) = (v9, v87, splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v217 = any(&v214);
					if v217 {
						v220 = clt_r(v215, v212);
						v221 = and_r(v214, v220);
						v222 = any(&v221);
						if v222 {
							'b48: {
								v225 = (cx.fp as u64 + 36368);
								v226 = (((v225 as u64)) as *const u32).read_unaligned();
								v227 = (((v179 as u64)) as *const u32).read_unaligned();
								v228 = fla(cx.fp as u64 + 42496, 176);
								cpy(at((cx.fp as u64 + 42496), iota(0), 176), [(v173 as u64); 8], &v221, 176);
								if ((v227 != 0u32)) {
									v234 = i4e517b9e7dc23def(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v221, v228, v178, v215, splat64(v169 as u64), v226, v227.wrapping_sub(1u32), splat64(0u64 as u64), splat(0u32 as u32));
									v238 = v234;
									break 'b48;
								} else {
									v236 = iefef9b83c8602184(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v221, v228, v178, v215, splat64(v169 as u64), v226, splat64(0u64 as u64), splat(0u32 as u32));
									v238 = v236;
									break 'b48;
								}
							}
							v240 = bsl_r(v221, add_r(v216, v238), v216);
							if v222 {
								v243 = bsl_r(v221, add_r(v215, splat(v88 as u32)), v215);
								(v214, v215, v216) = (v221, v243, v240);
								continue 'l38;
							} else {
								(v246, v247, v248) = (v9, v87, v240);
								break 'b43;
							}
						} else {
							(v246, v247, v248) = (v9, v87, v216);
							break 'b43;
						}
					} else {
						(v246, v247, v248) = (v9, v87, v216);
						break 'b43;
					}
				}
				'l43: loop {
					'b51: {
						v249 = any(&v246);
						if v249 {
							v258 = clt_r(v247, splat(v193 as u32));
							v259 = and_r(v246, v258);
							v260 = any(&v259);
							if v260 {
								v263 = (cx.fp as u64 + 36368);
								v264 = (((v263 as u64)) as *const u32).read_unaligned();
								v265 = (cx.fp as u64 + 36372);
								v266 = (((v265 as u64)) as *const u32).read_unaligned();
								v267 = i25a38fe42e60ec98(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v259, splat64(v173 as u64), v178, splat64(v169 as u64), v247, v264, v266, splat64(0u64 as u64), splat(0u32 as u32));
								v269 = bsl_r(v259, add_r(v248, v267), v248);
								if v260 {
									v273 = bsl_r(v259, add_r(v247, splat(v88 as u32)), v247);
									(v246, v247, v248) = (v259, v273, v269);
									continue 'l43;
								} else {
									v251 = v269;
									break 'b51;
								}
							} else {
								v251 = v248;
								break 'b51;
							}
						} else {
							v251 = v248;
							break 'b51;
						}
					}
					'b58: {
						v252 = and_r(v87, splat(7));
						v253 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
						v254 = v88.checked_div(8u32).unwrap_or(0);
						v255 = (v254 <= 1u32);
						if v255 {
							v276 = { let v = words2(v251); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v283 = v276;
							break 'b58;
						} else {
							'b63: {
								v278 = { let v = words2(v251); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v280 = ceq_r(v252, splat(0u32 as u32));
								v281 = any(&v280);
								if v281 {
									{ let i = words2(v253); stj_u32(v280, splat(v278 as u32), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b63;
								} else {
									break 'b63;
								}
							}
							v292 = fla(cx.fp as u64 + 44544, 4);
							{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(4 * r), v.0[r]); } }
							(v295, v296) = (v9, v252);
							'l65: loop {
								'b74: {
									v297 = any(&v295);
									if v297 {
										v304 = clt_r(v296, splat(v254 as u32));
										v305 = and_r(v295, v304);
										v306 = any(&v305);
										if v306 {
											v312 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v305, v296), 4);
											v313 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
											{ let i = words2(iota(0)); stj_u32(v305, add_r(v313, v312), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v306 {
												v319 = bsl_r(v305, add_r(v296, splat(8u32 as u32)), v296);
												(v295, v296) = (v305, v319);
												continue 'l65;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									} else {
										break 'b74;
									}
								}
								v299 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
								v300 = { let v = words2(v299); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v283 = v300;
								break 'b58;
							}
						}
					}
					'b64: {
						if v118 {
							v322 = v43.wrapping_add(0u64);
							v323 = i7d74189e460cf18f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v117, splat64(v172 as u64), v283);
							(((v322 as u64)) as *mut u32).write_unaligned((words2(v323)[last(&v117)] as u32));
							break 'b64;
						} else {
							break 'b64;
						}
					}
					'b71: {
						v329 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v330 = (words2(v212)[first(&v9)] as u32);
						if ((0u32 < v330)) {
							(v333, v334) = (0u32, 0u32);
							'l70: loop {
								'b83: {
									v335 = add_r(splat(v333 as u32), v87);
									v337 = clt_r(v335, v212);
									v338 = bic_r(v9, v337);
									v339 = any(&v337);
									if v339 {
										v343 = (cx.fp as u64 + 36368);
										v344 = (((v343 as u64)) as *const u32).read_unaligned();
										v345 = (((v179 as u64)) as *const u32).read_unaligned();
										v346 = fla(cx.fp as u64 + 42496, 176);
										cpy(at((cx.fp as u64 + 42496), iota(0), 176), [(v173 as u64); 8], &v337, 176);
										if ((v345 != 0u32)) {
											v356 = i4e517b9e7dc23def(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v337, v346, v178, v335, splat64(v169 as u64), v344, v345.wrapping_sub(1u32), splat64(0u64 as u64), splat(0u32 as u32));
											v351 = v356;
											break 'b83;
										} else {
											v358 = iefef9b83c8602184(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v337, v346, v178, v335, splat64(v169 as u64), v344, splat64(0u64 as u64), splat(0u32 as u32));
											v351 = v358;
											break 'b83;
										}
									} else {
										v351 = splat(v49 as u32);
										break 'b83;
									}
								}
								'b99: {
									v352 = bsl_r(v338, splat(0u32 as u32), v351);
									v353 = fla(cx.fp as u64 + 41216, 8);
									if v255 {
										v360 = fla(cx.fp as u64 + 44544, 4);
										{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(4 * r), v.0[r]); } }
										(v365, v366) = (v352, 1u32);
										'l90: loop {
											v367 = { let v = words2(v365); let l = words2(splat(v366 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v368 = iota(cx.lid0 % 32);
											v370 = cge_r(v368, splat(v366 as u32));
											v371 = bic_r(v9, v370);
											v372 = bsl_r(v371, v365, v367);
											v374 = cge_r(v252, splat(v366 as u32));
											v376 = bsl_r(v374, add_r(v365, v372), v365);
											v377 = v366.wrapping_shl(1u32 as u32);
											if ((v377 < 8u32)) {
												(v365, v366) = (v376, v377);
												continue 'l90;
											} else {
												v381 = { let v = words2(v376); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let v: R<2> = v381; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(4 * r), v.0[r]); } }
												v383 = fla(cx.fp as u64 + 44288, 8);
												{ let i = words2(iota(0)); stjf_u32(sub_r(v376, v352), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v386 = fla(cx.fp as u64 + 44292, 8);
												v387 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
												v388 = (((cx.fp as u64 + 44544).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v388 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v390 = fla(cx.fp as u64 + 45568, 8);
												cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v9, 8);
												break 'b99;
											}
										}
									} else {
										v363 = fla(cx.fp as u64 + 44544, 4);
										(v403, v404) = (v352, 1u32);
										'l91: loop {
											v405 = { let v = words2(v403); let l = words2(splat(v404 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v406 = iota(cx.lid0 % 32);
											v408 = cge_r(v406, splat(v404 as u32));
											v409 = bic_r(v9, v408);
											v410 = bsl_r(v409, v403, v405);
											v412 = cge_r(v252, splat(v404 as u32));
											v414 = bsl_r(v412, add_r(v403, v410), v403);
											v415 = v404.wrapping_shl(1u32 as u32);
											if ((v415 < 8u32)) {
												(v403, v404) = (v414, v415);
												continue 'l91;
											} else {
												'b108: {
													{ let v: R<2> = v414; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(4 * r), v.0[r]); } }
													v421 = ceq_r(v252, splat(7u32 as u32));
													v422 = any(&v421);
													if v422 {
														v426 = add64(splat64(v42 as u64), mul64(cat_w(v253, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v427 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
														{ let i = words2(v253); stj_u32(v421, v427, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b108;
													} else {
														break 'b108;
													}
												}
												'b149: {
													if ((v254 <= 8u32)) {
														v435 = clt_r(v252, splat(v254 as u32));
														v436 = bic_r(v9, v435);
														v440 = ld_u32(base_on(&v435, 0u64.wrapping_add((v42 as u64))), ix_on(v435, v252), 4);
														v441 = bsl_r(v436, splat(0u32 as u32), v440);
														(v449, v450) = (v441, 1u32);
														'l127: loop {
															v451 = { let v = words2(v449); let l = words2(splat(v450 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
															v453 = cge_r(v406, splat(v450 as u32));
															v454 = bic_r(v9, v453);
															v455 = bsl_r(v454, v449, v451);
															v457 = cge_r(v252, splat(v450 as u32));
															v459 = bsl_r(v457, add_r(v449, v455), v449);
															v460 = v450.wrapping_shl(1u32 as u32);
															if ((v460 < 8u32)) {
																(v449, v450) = (v459, v460);
																continue 'l127;
															} else {
																v464 = fla(cx.fp as u64 + 44288, 8);
																v465 = sub_r(v459, v441);
																v467 = { let v = words2(v465); let l = words2(and_r(v253, splat(7u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																v468 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
																{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v467, v468), v352), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v472 = fla(cx.fp as u64 + 44292, 8);
																v473 = { let v = words2(v459); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																{ let i = words2(iota(0)); stjf_u32(v473, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b149;
															}
														}
													} else {
														'b141: {
															if v118 {
																'b152: {
																	if v118 {
																		if ((0u32 < v254)) {
																			(v495, v496) = (0u32, 0u32);
																			'l157: loop {
																				v499 = v42.wrapping_add((((v495 as u64)).wrapping_mul(4u64)));
																				v500 = (((v499 as u64)) as *const u32).read_unaligned();
																				(((v499 as u64)) as *mut u32).write_unaligned(v496);
																				v502 = v496.wrapping_add(v500);
																				if v118 {
																					v515 = v495.wrapping_add(1u32);
																					if v118 {
																						if ((v515 < v254)) {
																							(v495, v496) = (v515, v502);
																							continue 'l157;
																						} else {
																							v504 = v502;
																							break 'b152;
																						}
																					} else {
																						v504 = v502;
																						break 'b152;
																					}
																				} else {
																					v504 = v502;
																					break 'b152;
																				}
																			}
																		} else {
																			v504 = 0u32;
																			break 'b152;
																		}
																	} else {
																		v504 = 0u32;
																		break 'b152;
																	}
																}
																(((v42.wrapping_add((((v254 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v504);
																break 'b141;
															} else {
																break 'b141;
															}
														}
														v479 = fla(cx.fp as u64 + 44288, 8);
														v483 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v253, 4);
														v484 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v483, v484), v352), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v488 = fla(cx.fp as u64 + 44292, 8);
														v492 = (((v42.wrapping_add((((v254 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words2(iota(0)); stjf_u32(splat(v492 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b149;
													}
												}
												v445 = fla(cx.fp as u64 + 44288, 8);
												v446 = fla(cx.fp as u64 + 45568, 8);
												cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v9, 8);
												break 'b99;
											}
										}
									}
								}
								'b116: {
									v393 = fla(cx.fp as u64 + 45568, 8);
									v394 = fla(cx.fp as u64 + 41472, 8);
									cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 45568), iota(0), 8), &v9, 8);
									cpy(at((cx.fp as u64 + 41216), iota(0), 8), at((cx.fp as u64 + 41472), iota(0), 8), &v9, 8);
									v397 = cne_r(v352, splat(0u32 as u32));
									v400 = and_r(v397, splat(if ((v329 != 4294967295u32)) { u32::MAX } else { 0 }));
									v401 = any(&v400);
									if v401 {
										v523 = (cx.fp as u64 + 36368);
										v524 = (((v523 as u64)) as *const u32).read_unaligned();
										v525 = (((v179 as u64)) as *const u32).read_unaligned();
										v526 = v329.wrapping_add(v334);
										v527 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v528 = add_r(splat(v526 as u32), v527);
										v529 = fla(cx.fp as u64 + 42496, 176);
										cpy(at((cx.fp as u64 + 42496), iota(0), 176), [(v173 as u64); 8], &v400, 176);
										if ((v525 != 0u32)) {
											v542 = i4e517b9e7dc23def(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v400, v529, v178, v335, splat64(v169 as u64), v524, v525.wrapping_sub(1u32), splat64(v172 as u64), v528);
											break 'b116;
										} else {
											v544 = iefef9b83c8602184(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v400, v529, v178, v335, splat64(v169 as u64), v524, splat64(v172 as u64), v528);
											break 'b116;
										}
									} else {
										break 'b116;
									}
								}
								v534 = fla(cx.fp as u64 + 41220, 8);
								v535 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v536 = (((cx.fp as u64 + 41220).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
								v537 = v334.wrapping_add(v536);
								v538 = v333.wrapping_add(v88);
								if ((v538 < v330)) {
									(v333, v334) = (v538, v537);
									continue 'l70;
								} else {
									(v548, v549, v550) = (v9, 0u32, v537);
									break 'b71;
								}
							}
						} else {
							(v548, v549, v550) = (v9, 0u32, 0u32);
							break 'b71;
						}
					}
					'l71: loop {
						v551 = any(&v548);
						if v551 {
							v554 = splat(if ((v549 < v193)) { u32::MAX } else { 0 });
							v555 = and_r(v548, v554);
							v556 = any(&v555);
							if v556 {
								'b92: {
									v559 = add_r(splat(v549 as u32), v87);
									v561 = clt_r(v559, splat(v193 as u32));
									v562 = and_r(v555, v561);
									v563 = bic_r(v555, v561);
									v564 = any(&v562);
									if v564 {
										v567 = (cx.fp as u64 + 36368);
										v568 = (((v567 as u64)) as *const u32).read_unaligned();
										v569 = (cx.fp as u64 + 36372);
										v570 = (((v569 as u64)) as *const u32).read_unaligned();
										v571 = i25a38fe42e60ec98(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v562, splat64(v173 as u64), v178, splat64(v169 as u64), v559, v568, v570, splat64(0u64 as u64), splat(0u32 as u32));
										v574 = v571;
										break 'b92;
									} else {
										v574 = splat(v49 as u32);
										break 'b92;
									}
								}
								'b113: {
									v575 = bsl_r(v563, splat(0u32 as u32), v574);
									v576 = fla(cx.fp as u64 + 41216, 8);
									v577 = and_r(v87, splat(7));
									v578 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
									v579 = v88.checked_div(8u32).unwrap_or(0);
									if ((v579 <= 1u32)) {
										'b110: {
											v582 = fla(cx.fp as u64 + 44544, 4);
											{ let i = words2(iota(0)); stj_u32(v555, splat(0u32 as u32), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v556 {
												(v586, v587) = (v575, 1u32);
												'l109: loop {
													v588 = { let v = words2(v586); let l = words2(splat(v587 as u32)); let b = bits(&v555); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v589 = iota(cx.lid0 % 32);
													v591 = cge_r(v589, splat(v587 as u32));
													v592 = bic_r(v555, v591);
													v593 = bsl_r(v592, v586, v588);
													v595 = cge_r(v577, splat(v587 as u32));
													v596 = and_r(v555, v595);
													v598 = bsl_r(v596, add_r(v586, v593), v586);
													if v556 {
														v615 = v587.wrapping_shl(1u32 as u32);
														if v556 {
															if ((v615 < 8u32)) {
																(v586, v587) = (v598, v615);
																continue 'l109;
															} else {
																v600 = v598;
																break 'b110;
															}
														} else {
															v600 = v598;
															break 'b110;
														}
													} else {
														v600 = v598;
														break 'b110;
													}
												}
											} else {
												v600 = v575;
												break 'b110;
											}
										}
										v601 = { let v = words2(v600); let l = words2(splat(7u32 as u32)); let b = bits(&v555); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let i = words2(iota(0)); stj_u32(v555, v601, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v603 = fla(cx.fp as u64 + 44288, 8);
										{ let i = words2(iota(0)); stj_u32(v555, sub_r(v600, v575), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v606 = fla(cx.fp as u64 + 44292, 8);
										v607 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
										v608 = (((cx.fp as u64 + 44544).wrapping_add(first(&v555) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stj_u32(v555, splat(v608 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v610 = fla(cx.fp as u64 + 45568, 8);
										cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v555, 8);
										break 'b113;
									} else {
										if v556 {
											'b122: {
												v634 = fla(cx.fp as u64 + 44544, 4);
												if v556 {
													(v637, v638) = (v575, 1u32);
													'l121: loop {
														v639 = { let v = words2(v637); let l = words2(splat(v638 as u32)); let b = bits(&v555); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
														v640 = iota(cx.lid0 % 32);
														v642 = cge_r(v640, splat(v638 as u32));
														v643 = bic_r(v555, v642);
														v644 = bsl_r(v643, v637, v639);
														v646 = cge_r(v577, splat(v638 as u32));
														v647 = and_r(v555, v646);
														v649 = bsl_r(v647, add_r(v637, v644), v637);
														if v556 {
															v660 = v638.wrapping_shl(1u32 as u32);
															if v556 {
																if ((v660 < 8u32)) {
																	(v637, v638) = (v649, v660);
																	continue 'l121;
																} else {
																	v651 = v649;
																	break 'b122;
																}
															} else {
																v651 = v649;
																break 'b122;
															}
														} else {
															v651 = v649;
															break 'b122;
														}
													}
												} else {
													v651 = v575;
													break 'b122;
												}
											}
											'b146: {
												{ let i = words2(iota(0)); stj_u32(v555, v651, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v654 = ceq_r(v577, splat(7u32 as u32));
												v655 = and_r(v555, v654);
												v656 = any(&v655);
												if v656 {
													v670 = add64(splat64(v42 as u64), mul64(cat_w(v578, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v671 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
													{ let i = words2(v578); stj_u32(v655, v671, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b146;
												} else {
													break 'b146;
												}
											}
											'b173: {
												if ((v579 <= 8u32)) {
													'b165: {
														v679 = clt_r(v577, splat(v579 as u32));
														v680 = and_r(v555, v679);
														v681 = bic_r(v555, v679);
														v685 = ld_u32(base_on(&v680, 0u64.wrapping_add((v42 as u64))), ix_on(v680, v577), 4);
														v686 = bsl_r(v681, splat(0u32 as u32), v685);
														if v556 {
															(v696, v697) = (v686, 1u32);
															'l164: loop {
																v698 = { let v = words2(v696); let l = words2(splat(v697 as u32)); let b = bits(&v555); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
																v699 = iota(cx.lid0 % 32);
																v701 = cge_r(v699, splat(v697 as u32));
																v702 = bic_r(v555, v701);
																v703 = bsl_r(v702, v696, v698);
																v705 = cge_r(v577, splat(v697 as u32));
																v706 = and_r(v555, v705);
																v708 = bsl_r(v706, add_r(v696, v703), v696);
																if v556 {
																	v725 = v697.wrapping_shl(1u32 as u32);
																	if v556 {
																		if ((v725 < 8u32)) {
																			(v696, v697) = (v708, v725);
																			continue 'l164;
																		} else {
																			v710 = v708;
																			break 'b165;
																		}
																	} else {
																		v710 = v708;
																		break 'b165;
																	}
																} else {
																	v710 = v708;
																	break 'b165;
																}
															}
														} else {
															v710 = v686;
															break 'b165;
														}
													}
													v711 = fla(cx.fp as u64 + 44288, 8);
													v712 = sub_r(v710, v686);
													v714 = { let v = words2(v712); let l = words2(and_r(v578, splat(7u32 as u32))); let b = bits(&v555); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
													v715 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
													{ let i = words2(iota(0)); stj_u32(v555, sub_r(add_r(v714, v715), v575), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v719 = fla(cx.fp as u64 + 44292, 8);
													v720 = { let v = words2(v710); let l = words2(splat(7u32 as u32)); let b = bits(&v555); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
													{ let i = words2(iota(0)); stj_u32(v555, v720, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b173;
												} else {
													'b168: {
														v688 = and_r(v555, v117);
														v689 = any(&v688);
														if v689 {
															'b176: {
																if v689 {
																	if ((0u32 < v579)) {
																		(v752, v753) = (0u32, 0u32);
																		'l181: loop {
																			v756 = v42.wrapping_add((((v752 as u64)).wrapping_mul(4u64)));
																			v757 = (((v756 as u64)) as *const u32).read_unaligned();
																			(((v756 as u64)) as *mut u32).write_unaligned(v753);
																			v759 = v753.wrapping_add(v757);
																			if v689 {
																				v772 = v752.wrapping_add(1u32);
																				if v689 {
																					if ((v772 < v579)) {
																						(v752, v753) = (v772, v759);
																						continue 'l181;
																					} else {
																						v761 = v759;
																						break 'b176;
																					}
																				} else {
																					v761 = v759;
																					break 'b176;
																				}
																			} else {
																				v761 = v759;
																				break 'b176;
																			}
																		}
																	} else {
																		v761 = 0u32;
																		break 'b176;
																	}
																} else {
																	v761 = 0u32;
																	break 'b176;
																}
															}
															(((v42.wrapping_add((((v579 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v761);
															break 'b168;
														} else {
															break 'b168;
														}
													}
													v736 = fla(cx.fp as u64 + 44288, 8);
													v740 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v555, v578), 4);
													v741 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(4 * r))));
													{ let i = words2(iota(0)); stj_u32(v555, sub_r(add_r(v740, v741), v575), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v745 = fla(cx.fp as u64 + 44292, 8);
													v749 = (((v42.wrapping_add((((v579 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words2(iota(0)); stj_u32(v555, splat(v749 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b173;
												}
											}
											v692 = fla(cx.fp as u64 + 44288, 8);
											v693 = fla(cx.fp as u64 + 45568, 8);
											cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v555, 8);
											break 'b113;
										} else {
											break 'b113;
										}
									}
								}
								'b136: {
									v623 = fla(cx.fp as u64 + 45568, 8);
									v624 = fla(cx.fp as u64 + 41472, 8);
									cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 45568), iota(0), 8), &v555, 8);
									cpy(at((cx.fp as u64 + 41216), iota(0), 8), at((cx.fp as u64 + 41472), iota(0), 8), &v555, 8);
									v627 = cne_r(v575, splat(0u32 as u32));
									v630 = and_r(v627, splat(if ((v329 != 4294967295u32)) { u32::MAX } else { 0 }));
									v631 = and_r(v555, v630);
									v632 = any(&v631);
									if v632 {
										v780 = (cx.fp as u64 + 36368);
										v781 = (((v780 as u64)) as *const u32).read_unaligned();
										v782 = (cx.fp as u64 + 36372);
										v783 = (((v782 as u64)) as *const u32).read_unaligned();
										v784 = v329.wrapping_add(v550);
										v785 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v787 = i25a38fe42e60ec98(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v631, splat64(v173 as u64), v178, splat64(v169 as u64), v559, v781, v783, splat64(v172 as u64), add_r(splat(v784 as u32), v785));
										break 'b136;
									} else {
										break 'b136;
									}
								}
								v790 = fla(cx.fp as u64 + 41220, 8);
								v791 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v792 = (((cx.fp as u64 + 41220).wrapping_add(first(&v555) as u64 * 8)) as *const u32).read_unaligned();
								v794 = if any(&v555) { v550.wrapping_add(v792) } else { v550 };
								if v556 {
									v797 = if any(&v555) { v549.wrapping_add(v88) } else { v549 };
									(v548, v549, v550) = (v555, v797, v794);
									continue 'l71;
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
				}
			}
		}
	}
}

/// `atoms_end`, called.
pub(super) unsafe fn i46562e8ded361914(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v2);
			v16 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v17 = add_r(v16, splat(64u32 as u32));
			v20 = and_r(v17, splat(((!7u32)) as u32));
			v21 = lda_u64(a0, v2);
			v24 = lda_u32(add64(v21, cat_w(v17, R([vdupq_n_u32(0); 2]))), v2);
			v27 = add_r(v20, mul_r(v24, splat((8i64 as i32) as u32)));
			v32 = lda_u32(add64(v14, cat_w(add_r(v27, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v36 = v32;
			break 'b3;
		} else {
			v34 = i78cffbd15f5a8ecb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `wave_head_write_items_inner`, called.
pub(super) unsafe fn i4658973b16d5b224(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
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
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn i4661005bd162b259(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v81: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v91: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v102: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<2>;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v141: R<2>;
	let mut v137: u32;
	let mut v139: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v142: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v186: R<4>;
	let mut v190: u64;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v200: R<2>;
	let mut v216: u32;
	let mut v217: u32;
	let mut v218: bool;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v234: R<2>;
	let mut v253: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v257: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: u64;
	let mut v261: u32;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v271: R<2>;
	let mut v279: bool;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v293: R<2>;
	let mut v295: u32;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v785: u32;
	let mut v786: R<4>;
	let mut v788: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v316: R<2>;
	let mut v317: R<4>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v343: bool;
	let mut v795: bool;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v335: R<2>;
	let mut v351: u32;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v345: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: bool;
	let mut v797: R<2>;
	let mut v961: bool;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: bool;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: bool;
	let mut v963: R<2>;
	let mut v377: u32;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v818: R<2>;
	let mut v822: R<2>;
	let mut v825: R<2>;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v854: u32;
	let mut v855: u64;
	let mut v856: u32;
	let mut v857: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<4>;
	let mut v864: R<4>;
	let mut v971: u32;
	let mut v972: u32;
	let mut v973: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v416: bool;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: bool;
	let mut v870: bool;
	let mut v981: R<2>;
	let mut v977: R<2>;
	let mut v979: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v836: u32;
	let mut v837: u32;
	let mut v839: R<2>;
	let mut v842: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: bool;
	let mut v948: u32;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v986: bool;
	let mut v1014: u32;
	let mut v1015: R<4>;
	let mut v1017: R<4>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v424: u32;
	let mut v426: u32;
	let mut v427: u32;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v989: u32;
	let mut v993: R<2>;
	let mut v995: R<4>;
	let mut v999: R<2>;
	let mut v1002: R<2>;
	let mut v1021: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v409: R<2>;
	let mut v445: bool;
	let mut v847: R<2>;
	let mut v885: R<2>;
	let mut v889: R<2>;
	let mut v892: R<2>;
	let mut v895: R<2>;
	let mut v898: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v1024: bool;
	let mut v1142: u64;
	let mut v1143: u64;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: bool;
	let mut v1007: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: bool;
	let mut v1026: R<2>;
	let mut v457: u32;
	let mut v458: u32;
	let mut v460: u32;
	let mut v465: u32;
	let mut v469: u32;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v449: bool;
	let mut v903: u32;
	let mut v904: u32;
	let mut v906: R<2>;
	let mut v909: R<2>;
	let mut v1040: u32;
	let mut v1041: u32;
	let mut v1042: bool;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1032: bool;
	let mut v476: bool;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: bool;
	let mut v1045: R<2>;
	let mut v1047: R<2>;
	let mut v1050: R<2>;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1068: u32;
	let mut v1069: R<2>;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<4>;
	let mut v1076: R<4>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v564: R<2>;
	let mut v565: u64;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v919: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: bool;
	let mut v929: R<2>;
	let mut v930: R<4>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1056: bool;
	let mut v1082: bool;
	let mut v489: u32;
	let mut v490: u32;
	let mut v491: u32;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v934: u32;
	let mut v935: u32;
	let mut v937: R<2>;
	let mut v938: u32;
	let mut v941: R<4>;
	let mut v931: R<2>;
	let mut v932: bool;
	let mut v1059: R<2>;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1087: bool;
	let mut v1134: u32;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v496: bool;
	let mut v554: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v945: R<2>;
	let mut v1090: u32;
	let mut v1091: u32;
	let mut v1092: bool;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v585: u32;
	let mut v586: u64;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v1099: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v550: R<2>;
	let mut v512: u32;
	let mut v513: u64;
	let mut v515: u32;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v521: u32;
	let mut v522: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v591: bool;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1103: R<2>;
	let mut v1104: bool;
	let mut v527: bool;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v1107: u32;
	let mut v1111: R<2>;
	let mut v1113: R<4>;
	let mut v1117: R<2>;
	let mut v1118: R<2>;
	let mut v1120: R<2>;
	let mut v1122: R<4>;
	let mut v1125: R<2>;
	let mut v1126: R<4>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v606: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v1127: R<2>;
	let mut v1128: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v535: R<2>;
	let mut v615: R<2>;
	let mut v622: bool;
	let mut v1131: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v631: u32;
	let mut v632: u32;
	let mut v634: u32;
	let mut v639: u32;
	let mut v643: u32;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: bool;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: bool;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v663: u32;
	let mut v664: u32;
	let mut v665: u32;
	let mut v654: R<2>;
	let mut v655: bool;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v670: bool;
	let mut v777: R<2>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v773: R<2>;
	let mut v680: u32;
	let mut v681: u32;
	let mut v683: R<2>;
	let mut v688: u32;
	let mut v689: u64;
	let mut v691: u32;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v697: u32;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v710: R<2>;
	let mut v712: R<4>;
	let mut v715: R<2>;
	let mut v719: R<2>;
	let mut v723: R<2>;
	let mut v725: R<4>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v760: R<2>;
	let mut v764: R<2>;
	let mut v765: bool;
	let mut v749: R<2>;
	let mut v751: R<2>;
	let mut v769: R<2>;
	v24 = k;
	v81 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v83 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3 as u64)) as *const u32).read_unaligned();
	v85 = (cx.fp as u64 + 7936);
	v86 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v88 = (cx.fp as u64 + 48640);
	{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v86 as u64) as *mut u8, 176); }
	{ let f = [(v86 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v85 as u64) as *mut u8, 176); }
	v91 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v91 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v95 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v91);
			v99 = a1.wrapping_add((((v91.wrapping_mul(v81) as u64)).wrapping_mul(4u64)));
			v102 = a2.wrapping_add(((v91.wrapping_mul(v83) as u64)));
			v108 = ((v91.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v109 = a4.wrapping_add(v108);
			v110 = a5.wrapping_add(v108);
			v113 = add_r(splat(a27.wrapping_sub(v95).wrapping_mul(8u32) as u32), a28);
			v118 = (((v109.wrapping_add((((0u32.wrapping_add(v84) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v119 = cge_r(v113, splat(v118 as u32));
			v120 = v119;
			v121 = bic_r(v24, v120);
			v122 = any(&v121);
			if v122 {
				'b8: {
					v125 = (((v110.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v126 = (v125 != 0u32);
					if v126 {
						v141 = splat(if v126 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v137 = (((v110.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v121, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v141 = v139;
						break 'b8;
					}
				}
				v142 = bsl_r(v121, v141, v119);
				v129 = v142;
				break 'b7;
			} else {
				v129 = v119;
				break 'b7;
			}
		}
		v130 = v129;
		v131 = and_r(v24, v130);
		v132 = bic_r(v24, v131);
		v133 = any(&v132);
		if v133 {
			'b13: {
				v145 = (((v99.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v145);
				v148 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v148);
				v151 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v151);
				v154 = (((v99.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v154);
				v157 = (((v99.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v157);
				v160 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v161 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v160);
				v162 = (((v102 as u64)) as *const u32).read_unaligned();
				v164 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v166 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v167 = fla(cx.fp as u64 + 22528, 48);
				v168 = v99.wrapping_add(56u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v169);
				v171 = v99.wrapping_add(60u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v172);
				v174 = fla(cx.fp as u64 + 24064, 48);
				v176 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v177 = bic_r(v132, v176);
				v179 = splat(if ((v173 == v173)) { u32::MAX } else { 0 });
				v180 = bic_r(v132, v179);
				v181 = orr_r(v177, v180);
				v182 = any(&v181);
				if v182 {
					i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v99, splat64(v170 as u64), splat64(v173 as u64), 5u32, v164, 2u32);
					v186 = fla(cx.fp as u64 + 34816, 48);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v132, 48);
					break 'b13;
				} else {
					i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v99, v170, v173, 5u32, v164, 2u32);
					v190 = (cx.fp as u64 + 34816);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v190 as u64); 8], &v132, 48);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 22528), iota(0), 48), at((cx.fp as u64 + 24064), iota(0), 48), &v132, 48);
			(v195, v196, v197) = (v132, splat(0u32 as u32), splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v198 = any(&v195);
					if v198 {
						v211 = clt_r(v196, splat(v166 as u32));
						v212 = and_r(v195, v211);
						v213 = any(&v212);
						if v213 {
							'b24: {
								v216 = (words2(v196)[first(&v212)] as u32);
								v217 = ibbcf3dc9320dc4cc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v212, v146, v155, v158, v216, v162, v164);
								v218 = (v217 != 4294967295u32);
								if v218 {
									v221 = i6de90b1f46884983(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v212, v146, v155, v158, v216, v162);
									v222 = bsl_r(v212, v221, splat(if v218 { u32::MAX } else { 0 }));
									v225 = v222;
									break 'b24;
								} else {
									v225 = splat(if v218 { u32::MAX } else { 0 });
									break 'b24;
								}
							}
							v226 = v225;
							v227 = and_r(v212, v226);
							v229 = bsl_r(v227, add_r(v197, splat(1u32 as u32)), v197);
							v230 = bic_r(v212, v131);
							v231 = any(&v230);
							if v231 {
								v234 = bsl_r(v230, add_r(v196, splat(1u32 as u32)), v196);
								(v195, v196, v197) = (v230, v234, v229);
								continue 'l14;
							} else {
								v200 = v229;
								break 'b19;
							}
						} else {
							v200 = v197;
							break 'b19;
						}
					} else {
						v200 = v197;
						break 'b19;
					}
				}
				'b25: {
					v201 = (((v168 as u64)) as *const u32).read_unaligned();
					v202 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v201);
					v204 = (((v202.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v205 = cgt_r(v200, splat(0u32 as u32));
					v206 = v205;
					v207 = and_r(v132, v206);
					v208 = any(&v207);
					if v208 {
						v241 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v207, v110, 14u32, cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v204 as u32), v200))), R([vdupq_n_u32(0); 2])));
						v243 = bsl_r(v207, ceq_r(v241, R([vdupq_n_u32(0); 2])), v205);
						v246 = v243;
						break 'b25;
					} else {
						v246 = v205;
						break 'b25;
					}
				}
				v247 = v246;
				v248 = and_r(v132, v247);
				v249 = orr_r(v131, v248);
				v250 = bic_r(v132, v249);
				v251 = any(&v250);
				if v251 {
					'b33: {
						v253 = (((v168 as u64)) as *const u32).read_unaligned();
						v254 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v250, v85, v253);
						v256 = (((v254.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
						v257 = (v256 != 0u32);
						v258 = splat(if v257 { u32::MAX } else { 0 });
						v259 = and_r(v250, v258);
						v260 = v254.wrapping_add(360u64);
						v261 = (((base_on(&v259, (v260 as u64)) as u64)) as *const u32).read_unaligned();
						v264 = splat(if ((v257 & ((v261 == 0u32)))) { u32::MAX } else { 0 });
						v265 = and_r(v250, v264);
						v266 = any(&v265);
						if v266 {
							(v275, v276, v277, v278) = (v265, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
							'l32: loop {
								'b40: {
									v279 = any(&v275);
									if v279 {
										v287 = clt_r(v276, splat(8u32 as u32));
										v288 = and_r(v275, v287);
										v289 = any(&v288);
										if v289 {
											'b49: {
												v293 = add_r(splat(v164.wrapping_mul(8u32) as u32), v276);
												v295 = (((v155.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
												v298 = add_r(add_r(splat(v295 as u32), mul_r(splat(128u32 as u32), v293)), splat(8u32 as u32));
												v301 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v288, v298), 1);
												v304 = ceq_r(cne_r(v301, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
												v305 = and_r(v288, v304);
												v306 = bic_r(v288, v305);
												v307 = bic_r(v306, v249);
												v308 = any(&v307);
												if v308 {
													v311 = bsl_r(v307, splat(if true { u32::MAX } else { 0 }), v277);
													v312 = add_r(splat(5u32 as u32), v276);
													v316 = ld_u32((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v307, v312), 4);
													v317 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v307, v85, v316);
													v319 = lda_u32(add64(v317, splat64(328u64 as u64)), v307);
													v321 = ceq_r(v319, splat(810440018u32 as u32));
													v322 = and_r(v307, v321);
													v324 = lda_u32(add64(v317, splat64(332u64 as u64)), v322);
													v326 = bsl_r(v322, add_r(v278, v324), v278);
													(v329, v330) = (v311, v326);
													break 'b49;
												} else {
													(v329, v330) = (v277, v278);
													break 'b49;
												}
											}
											v331 = bic_r(v288, v249);
											v332 = any(&v331);
											if v332 {
												v335 = bsl_r(v331, add_r(v276, splat(1u32 as u32)), v276);
												(v275, v276, v277, v278) = (v331, v335, v329, v330);
												continue 'l32;
											} else {
												(v281, v282) = (v330, v329);
												break 'b40;
											}
										} else {
											(v281, v282) = (v278, v277);
											break 'b40;
										}
									} else {
										(v281, v282) = (v278, v277);
										break 'b40;
									}
								}
								v283 = bic_r(v265, v249);
								v284 = any(&v283);
								if v284 {
									(v340, v341, v342) = (v283, splat(0u32 as u32), v281);
									'l50: loop {
										'b63: {
											v343 = any(&v340);
											if v343 {
												v351 = (((v155.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v353 = clt_r(v341, splat(v351 as u32));
												v354 = and_r(v340, v353);
												v355 = any(&v354);
												if v355 {
													'b80: {
														v358 = mul_r(splat(8u32 as u32), v341);
														v361 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v358, splat(4u32 as u32))));
														v364 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v354, v361), 1);
														v365 = cne_r(v364, splat(4294967295u32 as u32));
														v366 = v365;
														v367 = and_r(v354, v366);
														v370 = and_r(v365, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v364.0[r], vdupq_n_s32(-3)))), splat(v164 as u32)));
														v371 = v370;
														v372 = and_r(v354, v371);
														v373 = any(&v372);
														if v373 {
															v377 = (((v155.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v380 = add_r(add_r(splat(v377 as u32), mul_r(splat(128u32 as u32), v364)), splat(8u32 as u32));
															v383 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v372, v380), 1);
															v385 = bsl_r(v372, cne_r(v383, splat(0u32 as u32)), v370);
															v388 = v385;
															break 'b80;
														} else {
															v388 = v370;
															break 'b80;
														}
													}
													'b102: {
														v389 = v388;
														v390 = and_r(v354, v389);
														v391 = any(&v390);
														if v391 {
															v395 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v358, splat(2u32 as u32))));
															v398 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v390, v395), 1);
															v399 = i3639bd77c5ca0ccb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v390, v85, v398);
															v401 = bsl_r(v390, add_r(v342, v399), v342);
															v404 = v401;
															break 'b102;
														} else {
															v404 = v342;
															break 'b102;
														}
													}
													v405 = bic_r(v354, v249);
													v406 = any(&v405);
													if v406 {
														v409 = bsl_r(v405, add_r(v341, splat(1u32 as u32)), v341);
														(v340, v341, v342) = (v405, v409, v404);
														continue 'l50;
													} else {
														v345 = v404;
														break 'b63;
													}
												} else {
													v345 = v342;
													break 'b63;
												}
											} else {
												v345 = v342;
												break 'b63;
											}
										}
										v346 = v282;
										v347 = and_r(v283, v346);
										v348 = any(&v347);
										if v348 {
											(v414, v415) = (v347, splat(16u32 as u32));
											'l81: loop {
												'b105: {
													v416 = any(&v414);
													if v416 {
														v431 = clt_r(v415, mul_r(splat(2u32 as u32), v345));
														v432 = and_r(v414, v431);
														v433 = any(&v432);
														if v433 {
															v437 = bsl_r(v432, mul_r(v415, splat(2u32 as u32)), v415);
															v438 = bic_r(v432, v249);
															(v414, v415) = (v438, v437);
															continue 'l81;
														} else {
															break 'b105;
														}
													} else {
														break 'b105;
													}
												}
												v418 = bic_r(v347, v249);
												v420 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v415));
												v421 = add_r(v420, splat(4u32 as u32));
												v422 = add_r(v421, splat(160u32 as u32));
												v424 = (((base_on(&v418, (v146.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												v426 = (((base_on(&v418, (v146.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
												v427 = v424.wrapping_add(v426);
												(v441, v442, v443, v444) = (v418, splat(0u32 as u32), splat(0u32 as u32), v422);
												'l117: loop {
													'b137: {
														v445 = any(&v441);
														if v445 {
															v452 = clt_r(v442, splat(v427 as u32));
															v453 = and_r(v441, v452);
															v454 = any(&v453);
															if v454 {
																v457 = (words2(v442)[first(&v453)] as u32);
																v458 = i7af7547b0a3ef9cb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v453, v146, v457);
																v460 = (((v146.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v465 = (((v146.wrapping_add(((v460.wrapping_add(4u32.wrapping_mul(v458)) as u64))) as u64)) as *const u32).read_unaligned();
																v469 = (((v146.wrapping_add(((v465.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v472, v473, v474, v475) = (v453, splat(1u32 as u32), v443, v444);
																'l143: loop {
																	'b162: {
																		v476 = any(&v472);
																		if v476 {
																			v484 = clt_r(v473, splat(v469 as u32));
																			v485 = and_r(v472, v484);
																			v486 = any(&v485);
																			if v486 {
																				'b185: {
																					v489 = (words2(v442)[first(&v485)] as u32);
																					v490 = (words2(v473)[first(&v485)] as u32);
																					v491 = ifb0ea354471bf9a1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v485, v146, v155, v164, v489, v490);
																					if ((v491 == 0u32)) {
																						(v501, v502) = (v474, v475);
																						break 'b185;
																					} else {
																						v496 = idaf05a27777c9a2f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v485, v146, v155, v164, v489, v490, v491);
																						if ((!v496)) {
																							(v501, v502) = (v474, v475);
																							break 'b185;
																						} else {
																							if v486 {
																								v512 = (((v99.wrapping_add((((5u32.wrapping_add(((v491.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																								v513 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v485, v85, v512);
																								v515 = (((v513.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																								v517 = splat(if ((v515 == 810440018u32)) { u32::MAX } else { 0 });
																								v518 = and_r(v485, v517);
																								v519 = bic_r(v485, v517);
																								v521 = (((base_on(&v518, (v513.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																								v522 = bsl_r(v519, splat(0u32 as u32), splat(v521 as u32));
																								(v525, v526) = (v485, splat(16u32 as u32));
																								'l200: loop {
																									'b213: {
																										v527 = any(&v525);
																										if v527 {
																											v539 = clt_r(v526, mul_r(splat(2u32 as u32), v522));
																											v540 = and_r(v525, v539);
																											v541 = any(&v540);
																											if v541 {
																												v545 = bsl_r(v540, mul_r(v526, splat(2u32 as u32)), v526);
																												v546 = bic_r(v540, v249);
																												(v525, v526) = (v546, v545);
																												continue 'l200;
																											} else {
																												break 'b213;
																											}
																										} else {
																											break 'b213;
																										}
																									}
																									v529 = bic_r(v485, v249);
																									v531 = bsl_r(v529, add_r(v474, splat(1u32 as u32)), v474);
																									v535 = bsl_r(v529, add_r(v475, mul_r(splat(4u32 as u32), add_r(v526, v522))), v475);
																									(v501, v502) = (v531, v535);
																									break 'b185;
																								}
																							} else {
																								(v501, v502) = (v474, v475);
																								break 'b185;
																							}
																						}
																					}
																				}
																				v503 = bic_r(v485, v249);
																				v504 = any(&v503);
																				if v504 {
																					v550 = bsl_r(v503, add_r(v473, splat(1u32 as u32)), v473);
																					(v472, v473, v474, v475) = (v503, v550, v501, v502);
																					continue 'l143;
																				} else {
																					(v478, v479) = (v501, v502);
																					break 'b162;
																				}
																			} else {
																				(v478, v479) = (v474, v475);
																				break 'b162;
																			}
																		} else {
																			(v478, v479) = (v474, v475);
																			break 'b162;
																		}
																	}
																	v480 = bic_r(v453, v249);
																	v481 = any(&v480);
																	if v481 {
																		v554 = bsl_r(v480, add_r(v442, splat(1u32 as u32)), v442);
																		(v441, v442, v443, v444) = (v480, v554, v478, v479);
																		continue 'l117;
																	} else {
																		(v447, v448) = (v478, v479);
																		break 'b137;
																	}
																}
															} else {
																(v447, v448) = (v443, v444);
																break 'b137;
															}
														} else {
															(v447, v448) = (v443, v444);
															break 'b137;
														}
													}
													v449 = any(&v418);
													if v449 {
														'b163: {
															v558 = cgt_r(v447, splat(8u32 as u32));
															v559 = and_r(v418, v558);
															v560 = any(&v559);
															if v560 {
																{ let a = [(v254.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v559); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																v565 = v110.wrapping_add(360u64);
																(((v565 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v568 = orr_r(v249, v559);
																v571 = v568;
																break 'b163;
															} else {
																v571 = v249;
																break 'b163;
															}
														}
														v572 = bic_r(v418, v571);
														v573 = any(&v572);
														if v573 {
															v576 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v572, v110, 15u32, cat_w(v448, R([vdupq_n_u32(0); 2])));
															v578 = ceq_r(v576, R([vdupq_n_u32(0); 2]));
															v579 = and_r(v572, v578);
															v580 = orr_r(v571, v579);
															v581 = bic_r(v572, v580);
															v582 = any(&v581);
															if v582 {
																v585 = (((v171 as u64)) as *const u32).read_unaligned();
																v586 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v581, v85, v585);
																(v589, v590) = (v581, splat(0u32 as u32));
																'l198: loop {
																	'b209: {
																		v591 = any(&v589);
																		if v591 {
																			v600 = clt_r(v590, v415);
																			v601 = and_r(v589, v600);
																			v602 = any(&v601);
																			if v602 {
																				v606 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v590));
																				{ let i = words2(v606); stj_u32(v601, splat(0u32 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v610 = bic_r(v601, v580);
																				v611 = any(&v610);
																				if v611 {
																					v615 = bsl_r(v610, add_r(v590, splat(1u32 as u32)), v590);
																					(v589, v590) = (v610, v615);
																					continue 'l198;
																				} else {
																					break 'b209;
																				}
																			} else {
																				break 'b209;
																			}
																		} else {
																			break 'b209;
																		}
																	}
																	(((v586.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v415)[last(&v581)] as u32));
																	{ let i = words2(v420); stj_u32(v581, v447, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v618, v619, v620, v621) = (v581, splat(0u32 as u32), splat(0u32 as u32), v422);
																	'l216: loop {
																		'b223: {
																			v622 = any(&v618);
																			if v622 {
																				v626 = clt_r(v619, splat(v427 as u32));
																				v627 = and_r(v618, v626);
																				v628 = any(&v627);
																				if v628 {
																					v631 = (words2(v619)[first(&v627)] as u32);
																					v632 = i7af7547b0a3ef9cb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v627, v146, v631);
																					v634 = (((v146.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																					v639 = (((v146.wrapping_add(((v634.wrapping_add(4u32.wrapping_mul(v632)) as u64))) as u64)) as *const u32).read_unaligned();
																					v643 = (((v146.wrapping_add(((v639.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					(v646, v647, v648, v649) = (v627, splat(1u32 as u32), v620, v621);
																					'l224: loop {
																						'b231: {
																							v650 = any(&v646);
																							if v650 {
																								v658 = clt_r(v647, splat(v643 as u32));
																								v659 = and_r(v646, v658);
																								v660 = any(&v659);
																								if v660 {
																									'b236: {
																										v663 = (words2(v619)[first(&v659)] as u32);
																										v664 = (words2(v647)[first(&v659)] as u32);
																										v665 = ifb0ea354471bf9a1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v659, v146, v155, v164, v663, v664);
																										if ((v665 == 0u32)) {
																											(v675, v676) = (v648, v649);
																											break 'b236;
																										} else {
																											v670 = idaf05a27777c9a2f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v659, v146, v155, v164, v663, v664, v665);
																											if ((!v670)) {
																												(v675, v676) = (v648, v649);
																												break 'b236;
																											} else {
																												if v660 {
																													v680 = v665.wrapping_sub(1u32);
																													v681 = (v680 & 255u32);
																													v683 = add_r(v421, mul_r(splat(20u32 as u32), v648));
																													v688 = (((v99.wrapping_add((((5u32.wrapping_add(v681) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																													v689 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v659, v85, v688);
																													v691 = (((v689.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																													v693 = splat(if ((v691 == 810440018u32)) { u32::MAX } else { 0 });
																													v694 = and_r(v659, v693);
																													v695 = bic_r(v659, v693);
																													v697 = (((base_on(&v694, (v689.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																													v698 = bsl_r(v695, splat(0u32 as u32), splat(v697 as u32));
																													(v701, v702) = (v659, splat(16u32 as u32));
																													'l243: loop {
																														'b248: {
																															v703 = any(&v701);
																															if v703 {
																																v732 = clt_r(v702, mul_r(splat(2u32 as u32), v698));
																																v733 = and_r(v701, v732);
																																v734 = any(&v733);
																																if v734 {
																																	v738 = bsl_r(v733, mul_r(v702, splat(2u32 as u32)), v702);
																																	v739 = bic_r(v733, v580);
																																	(v701, v702) = (v739, v738);
																																	continue 'l243;
																																} else {
																																	break 'b248;
																																}
																															} else {
																																break 'b248;
																															}
																														}
																														v705 = bic_r(v659, v580);
																														v706 = add_r(v683, splat(0u32 as u32));
																														{ let i = words2(v706); stj_u32(v705, splat(v681 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v710 = add_r(v683, splat(4u32 as u32));
																														v712 = add64(splat64(v586 as u64), cat_w(v710, R([vdupq_n_u32(0); 2])));
																														{ let i = words2(v710); stj_u32(v705, splat(v680.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v715 = add_r(v683, splat(8u32 as u32));
																														{ let i = words2(v715); stj_u32(v705, v702, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v719 = add_r(v683, splat(12u32 as u32));
																														{ let i = words2(v719); stj_u32(v705, v649, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v723 = add_r(v683, splat(16u32 as u32));
																														v725 = add64(splat64(v586 as u64), cat_w(v723, R([vdupq_n_u32(0); 2])));
																														{ let i = words2(v723); stj_u32(v705, add_r(v649, mul_r(splat(4u32 as u32), v702)), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														(v742, v743) = (v705, splat(0u32 as u32));
																														'l249: loop {
																															'b254: {
																																v744 = any(&v742);
																																if v744 {
																																	v754 = clt_r(v743, v702);
																																	v755 = and_r(v742, v754);
																																	v756 = any(&v755);
																																	if v756 {
																																		v760 = add_r(v649, mul_r(splat(4u32 as u32), v743));
																																		{ let i = words2(v760); stj_u32(v755, splat(0u32 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																		v764 = bic_r(v755, v580);
																																		v765 = any(&v764);
																																		if v765 {
																																			v769 = bsl_r(v764, add_r(v743, splat(1u32 as u32)), v743);
																																			(v742, v743) = (v764, v769);
																																			continue 'l249;
																																		} else {
																																			break 'b254;
																																		}
																																	} else {
																																		break 'b254;
																																	}
																																} else {
																																	break 'b254;
																																}
																															}
																															v749 = bsl_r(v705, add_r(v649, mul_r(splat(4u32 as u32), add_r(v702, v698))), v649);
																															v751 = bsl_r(v705, add_r(v648, splat(1u32 as u32)), v648);
																															(v675, v676) = (v751, v749);
																															break 'b236;
																														}
																													}
																												} else {
																													(v675, v676) = (v648, v649);
																													break 'b236;
																												}
																											}
																										}
																									}
																									v677 = bic_r(v659, v580);
																									v678 = any(&v677);
																									if v678 {
																										v773 = bsl_r(v677, add_r(v647, splat(1u32 as u32)), v647);
																										(v646, v647, v648, v649) = (v677, v773, v675, v676);
																										continue 'l224;
																									} else {
																										(v652, v653) = (v675, v676);
																										break 'b231;
																									}
																								} else {
																									(v652, v653) = (v648, v649);
																									break 'b231;
																								}
																							} else {
																								(v652, v653) = (v648, v649);
																								break 'b231;
																							}
																						}
																						v654 = bic_r(v627, v580);
																						v655 = any(&v654);
																						if v655 {
																							v777 = bsl_r(v654, add_r(v619, splat(1u32 as u32)), v619);
																							(v618, v619, v620, v621) = (v654, v777, v652, v653);
																							continue 'l216;
																						} else {
																							break 'b223;
																						}
																					}
																				} else {
																					break 'b223;
																				}
																			} else {
																				break 'b223;
																			}
																		}
																		if v582 {
																			(((v260 as u64)) as *mut u32).write_unaligned((words2(v415)[last(&v581)] as u32));
																			v271 = v580;
																			break 'b33;
																		} else {
																			v271 = v580;
																			break 'b33;
																		}
																	}
																}
															} else {
																v271 = v580;
																break 'b33;
															}
														} else {
															v271 = v571;
															break 'b33;
														}
													} else {
														v271 = v249;
														break 'b33;
													}
												}
											}
										} else {
											v271 = v249;
											break 'b33;
										}
									}
								} else {
									v271 = v249;
									break 'b33;
								}
							}
						} else {
							v271 = v249;
							break 'b33;
						}
					}
					v272 = bic_r(v250, v271);
					v273 = any(&v272);
					if v273 {
						'b48: {
							if v273 {
								(v785, v786) = (0u32, splat64(0u64 as u64));
								'l47: loop {
									(v792, v793, v794) = (v272, splat(0u32 as u32), splat(0u32 as u32));
									'l51: loop {
										'b66: {
											v795 = any(&v792);
											if v795 {
												v806 = clt_r(v793, splat(v166 as u32));
												v807 = and_r(v792, v806);
												v808 = any(&v807);
												if v808 {
													'b82: {
														v811 = i1ff5efbbad1c2eed(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v807, splat64(v85 as u64), splat64(v146 as u64), splat64(v149 as u64), splat64(v152 as u64), splat64(v155 as u64), v167, splat64(v158 as u64), splat64(v161 as u64), v793, v162, v164);
														v812 = cne_r(v811, splat(4294967295u32 as u32));
														v813 = v812;
														v814 = and_r(v807, v813);
														v815 = any(&v814);
														if v815 {
															v818 = ia766c9e9a1cbab0e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v814, splat64(v146 as u64), splat64(v155 as u64), splat64(v158 as u64), v793, v162);
															v822 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v818), splat(4u32 as u32))));
															v825 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v814, v822), 1);
															v828 = bsl_r(v814, ceq_r(and_r(v825, splat(7)), splat(v785 as u32)), v812);
															v831 = v828;
															break 'b82;
														} else {
															v831 = v812;
															break 'b82;
														}
													}
													'b106: {
														v832 = v831;
														v833 = and_r(v807, v832);
														v834 = any(&v833);
														if v834 {
															v836 = (words2(v811)[first(&v833)] as u32);
															v837 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v833, v161, v836);
															v839 = bsl_r(v833, add_r(v794, splat(v837 as u32)), v794);
															v842 = v839;
															break 'b106;
														} else {
															v842 = v794;
															break 'b106;
														}
													}
													v843 = bic_r(v807, v271);
													v844 = any(&v843);
													if v844 {
														v847 = bsl_r(v843, add_r(v793, splat(1u32 as u32)), v793);
														(v792, v793, v794) = (v843, v847, v842);
														continue 'l51;
													} else {
														v797 = v842;
														break 'b66;
													}
												} else {
													v797 = v794;
													break 'b66;
												}
											} else {
												v797 = v794;
												break 'b66;
											}
										}
										'b84: {
											v799 = ceq_r(v797, splat(0u32 as u32));
											v800 = and_r(v272, v799);
											v801 = bic_r(v272, v800);
											v802 = bic_r(v801, v271);
											v803 = any(&v802);
											if v803 {
												v854 = (((v99.wrapping_add((((5u32.wrapping_add(v785) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v855 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v802, v85, v854);
												v856 = (words2(v797)[first(&v802)] as u32);
												v857 = i7d74189e460cf18f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v802, splat64(v855 as u64), v856);
												v859 = ceq_r(v857, splat(4294967295u32 as u32));
												v860 = bic_r(v802, v859);
												v861 = bsl_r(v860, v857, splat(268435455u32 as u32));
												(v866, v867, v868, v869) = (v802, splat(0u32 as u32), v861, v786);
												'l83: loop {
													v870 = any(&v866);
													if v870 {
														v873 = clt_r(v867, splat(v166 as u32));
														v874 = and_r(v866, v873);
														v875 = any(&v874);
														if v875 {
															'b130: {
																v878 = i1ff5efbbad1c2eed(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v874, splat64(v85 as u64), splat64(v146 as u64), splat64(v149 as u64), splat64(v152 as u64), splat64(v155 as u64), v167, splat64(v158 as u64), splat64(v161 as u64), v867, v162, v164);
																v879 = ceq_r(v878, splat(4294967295u32 as u32));
																v880 = v879;
																v881 = bic_r(v874, v880);
																v882 = any(&v881);
																if v882 {
																	v885 = ia766c9e9a1cbab0e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v881, splat64(v146 as u64), splat64(v155 as u64), splat64(v158 as u64), v867, v162);
																	v889 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v885), splat(4u32 as u32))));
																	v892 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v881, v889), 1);
																	v895 = bsl_r(v881, cne_r(and_r(v892, splat(7)), splat(v785 as u32)), v879);
																	v898 = v895;
																	break 'b130;
																} else {
																	v898 = v879;
																	break 'b130;
																}
															}
															'b146: {
																v899 = v898;
																v900 = bic_r(v874, v899);
																v901 = any(&v900);
																if v901 {
																	v903 = (words2(v878)[first(&v900)] as u32);
																	v904 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v900, v161, v903);
																	v906 = bsl_r(v900, splat(if ((v904 == 0u32)) { u32::MAX } else { 0 }), v898);
																	v909 = v906;
																	break 'b146;
																} else {
																	v909 = v898;
																	break 'b146;
																}
															}
															'b166: {
																v910 = v909;
																v911 = and_r(v874, v910);
																v912 = bic_r(v874, v911);
																v913 = bic_r(v912, v271);
																v914 = any(&v913);
																if v914 {
																	v919 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v878), splat(3u32 as u32))));
																	{ let i = words2(v919); stj_u32(v913, v868, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v924 = cne_r(v868, splat(268435455u32 as u32));
																	v925 = and_r(v913, v924);
																	v926 = any(&v925);
																	if v926 {
																		v934 = (words2(v878)[first(&v925)] as u32);
																		v935 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v925, v161, v934);
																		v937 = bsl_r(v925, add_r(v868, splat(v935 as u32)), v868);
																		v938 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v925, v161, v934);
																		v941 = bsl_w(v925, add64(v869, splat64(((v938 as u64)) as u64)), v869);
																		(v929, v930) = (v937, v941);
																		break 'b166;
																	} else {
																		(v929, v930) = (v868, v869);
																		break 'b166;
																	}
																} else {
																	(v929, v930) = (v868, v869);
																	break 'b166;
																}
															}
															v931 = bic_r(v874, v271);
															v932 = any(&v931);
															if v932 {
																v945 = bsl_r(v931, add_r(v867, splat(1u32 as u32)), v867);
																(v866, v867, v868, v869) = (v931, v945, v929, v930);
																continue 'l83;
															} else {
																v864 = v930;
																break 'b84;
															}
														} else {
															v864 = v869;
															break 'b84;
														}
													} else {
														v864 = v869;
														break 'b84;
													}
												}
											} else {
												v864 = v786;
												break 'b84;
											}
										}
										if v273 {
											v948 = v785.wrapping_add(1u32);
											if v273 {
												if ((v948 < 8u32)) {
													(v785, v786) = (v948, v864);
													continue 'l47;
												} else {
													v788 = v864;
													break 'b48;
												}
											} else {
												v788 = v864;
												break 'b48;
											}
										} else {
											v788 = v864;
											break 'b48;
										}
									}
								}
							} else {
								v788 = splat64(0u64 as u64);
								break 'b48;
							}
						}
						if v273 {
							(v958, v959, v960) = (v272, splat(0u32 as u32), splat(v204 as u32));
							'l60: loop {
								'b79: {
									v961 = any(&v958);
									if v961 {
										v966 = clt_r(v959, splat(v166 as u32));
										v967 = and_r(v958, v966);
										v968 = any(&v967);
										if v968 {
											'b99: {
												v971 = (words2(v959)[first(&v967)] as u32);
												v972 = ibbcf3dc9320dc4cc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, v146, v155, v158, v971, v162, v164);
												v973 = (v972 == 4294967295u32);
												if v973 {
													v981 = splat(if v973 { u32::MAX } else { 0 });
													break 'b99;
												} else {
													v977 = i6de90b1f46884983(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, v146, v155, v158, v971, v162);
													v979 = bsl_r(v967, ceq_r(v977, R([vdupq_n_u32(0); 2])), splat(if v973 { u32::MAX } else { 0 }));
													v981 = v979;
													break 'b99;
												}
											}
											'b124: {
												v982 = v981;
												v983 = and_r(v967, v982);
												v984 = bic_r(v967, v983);
												v985 = bic_r(v984, v271);
												v986 = any(&v985);
												if v986 {
													v989 = (((v158.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v993 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v989 as u32), v959), splat(3u32 as u32))));
													v995 = add64(splat64(v158 as u64), cat_w(v993, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v993); stj_u32(v985, orr_r(splat(1610612736u32 as u32), v960), |j| ((0u64.wrapping_add((v158 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v999 = bsl_r(v985, add_r(v960, splat(1u32 as u32)), v960);
													v1002 = v999;
													break 'b124;
												} else {
													v1002 = v960;
													break 'b124;
												}
											}
											v1003 = bic_r(v967, v271);
											v1004 = any(&v1003);
											if v1004 {
												v1007 = bsl_r(v1003, add_r(v959, splat(1u32 as u32)), v959);
												(v958, v959, v960) = (v1003, v1007, v1002);
												continue 'l60;
											} else {
												v963 = v1002;
												break 'b79;
											}
										} else {
											v963 = v960;
											break 'b79;
										}
									} else {
										v963 = v960;
										break 'b79;
									}
								}
								if v273 {
									'b114: {
										(((v254.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v963)[last(&v272)] as u32));
										if v273 {
											(v1014, v1015) = (0u32, v788);
											'l113: loop {
												(v1021, v1022, v1023) = (v272, splat(0u32 as u32), splat(0u32 as u32));
												'l125: loop {
													'b142: {
														v1024 = any(&v1021);
														if v1024 {
															v1035 = clt_r(v1022, splat(v166 as u32));
															v1036 = and_r(v1021, v1035);
															v1037 = any(&v1036);
															if v1037 {
																'b157: {
																	v1040 = (words2(v1022)[first(&v1036)] as u32);
																	v1041 = ibbcf3dc9320dc4cc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1036, v146, v155, v158, v1040, v162, v164);
																	v1042 = (v1041 == v1014);
																	if v1042 {
																		v1045 = i6de90b1f46884983(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1036, v146, v155, v158, v1040, v162);
																		v1047 = bsl_r(v1036, ceq_r(v1045, R([vdupq_n_u32(0); 2])), splat(if v1042 { u32::MAX } else { 0 }));
																		v1050 = v1047;
																		break 'b157;
																	} else {
																		v1050 = splat(if v1042 { u32::MAX } else { 0 });
																		break 'b157;
																	}
																}
																v1051 = v1050;
																v1052 = and_r(v1036, v1051);
																v1054 = bsl_r(v1052, add_r(v1023, splat(1u32 as u32)), v1023);
																v1055 = bic_r(v1036, v271);
																v1056 = any(&v1055);
																if v1056 {
																	v1059 = bsl_r(v1055, add_r(v1022, splat(1u32 as u32)), v1022);
																	(v1021, v1022, v1023) = (v1055, v1059, v1054);
																	continue 'l125;
																} else {
																	v1026 = v1054;
																	break 'b142;
																}
															} else {
																v1026 = v1023;
																break 'b142;
															}
														} else {
															v1026 = v1023;
															break 'b142;
														}
													}
													'b159: {
														v1028 = ceq_r(v1026, splat(0u32 as u32));
														v1029 = and_r(v272, v1028);
														v1030 = bic_r(v272, v1029);
														v1031 = bic_r(v1030, v271);
														v1032 = any(&v1031);
														if v1032 {
															v1066 = (((v99.wrapping_add((((5u32.wrapping_add(v1014) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v1067 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1031, v85, v1066);
															v1068 = (words2(v1026)[first(&v1031)] as u32);
															v1069 = i7d74189e460cf18f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1031, splat64(v1067 as u64), v1068);
															v1071 = ceq_r(v1069, splat(4294967295u32 as u32));
															v1072 = bic_r(v1031, v1071);
															v1073 = bsl_r(v1072, v1069, splat(268435455u32 as u32));
															(v1078, v1079, v1080, v1081) = (v1031, splat(0u32 as u32), v1073, v1015);
															'l158: loop {
																v1082 = any(&v1078);
																if v1082 {
																	v1085 = clt_r(v1079, splat(v166 as u32));
																	v1086 = and_r(v1078, v1085);
																	v1087 = any(&v1086);
																	if v1087 {
																		'b199: {
																			v1090 = (words2(v1079)[first(&v1086)] as u32);
																			v1091 = ibbcf3dc9320dc4cc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1086, v146, v155, v158, v1090, v162, v164);
																			v1092 = (v1091 != v1014);
																			if v1092 {
																				v1099 = splat(if v1092 { u32::MAX } else { 0 });
																				break 'b199;
																			} else {
																				v1096 = i6de90b1f46884983(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1086, v146, v155, v158, v1090, v162);
																				v1097 = bsl_r(v1086, v1096, splat(if v1092 { u32::MAX } else { 0 }));
																				v1099 = v1097;
																				break 'b199;
																			}
																		}
																		'b210: {
																			v1100 = v1099;
																			v1101 = and_r(v1086, v1100);
																			v1102 = bic_r(v1086, v1101);
																			v1103 = bic_r(v1102, v271);
																			v1104 = any(&v1103);
																			if v1104 {
																				v1107 = (((v158.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1111 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1107 as u32), v1079), splat(3u32 as u32))));
																				v1113 = add64(splat64(v158 as u64), cat_w(v1111, R([vdupq_n_u32(0); 2])));
																				{ let i = words2(v1111); stj_u32(v1103, orr_r(splat(1610612736u32 as u32), v1080), |j| ((0u64.wrapping_add((v158 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1117 = cne_r(v1080, splat(268435455u32 as u32));
																				v1118 = and_r(v1103, v1117);
																				v1120 = bsl_r(v1118, add_r(v1080, splat(1u32 as u32)), v1080);
																				v1122 = bsl_w(v1118, add64(v1081, splat64(1u64 as u64)), v1081);
																				(v1125, v1126) = (v1120, v1122);
																				break 'b210;
																			} else {
																				(v1125, v1126) = (v1080, v1081);
																				break 'b210;
																			}
																		}
																		v1127 = bic_r(v1086, v271);
																		v1128 = any(&v1127);
																		if v1128 {
																			v1131 = bsl_r(v1127, add_r(v1079, splat(1u32 as u32)), v1079);
																			(v1078, v1079, v1080, v1081) = (v1127, v1131, v1125, v1126);
																			continue 'l158;
																		} else {
																			v1076 = v1126;
																			break 'b159;
																		}
																	} else {
																		v1076 = v1081;
																		break 'b159;
																	}
																} else {
																	v1076 = v1081;
																	break 'b159;
																}
															}
														} else {
															v1076 = v1015;
															break 'b159;
														}
													}
													if v273 {
														v1134 = v1014.wrapping_add(1u32);
														if v273 {
															if ((v1134 < 8u32)) {
																(v1014, v1015) = (v1134, v1076);
																continue 'l113;
															} else {
																v1017 = v1076;
																break 'b114;
															}
														} else {
															v1017 = v1076;
															break 'b114;
														}
													} else {
														v1017 = v1076;
														break 'b114;
													}
												}
											}
										} else {
											v1017 = v788;
											break 'b114;
										}
									}
									if v273 {
										v1142 = v254.wrapping_add(344u64);
										v1143 = (((v1142 as u64)) as *const u64).read_unaligned();
										(((v1142 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1143 as u64), v1017))[last(&v272)] as u64));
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
			}
		} else {
			return ;
		}
	}
}

/// `wv_counts`, called.
pub(super) unsafe fn i4683aa8bd7c0d0f7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = ibdc67ad7f2c23a37(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, a4);
			v31 = add_r(v30, splat(12u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v31), 1);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}


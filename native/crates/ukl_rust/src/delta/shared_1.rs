//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_open`'s chunk of every lane.
pub(super) unsafe fn i001b2658a7462952(cx: Cx) {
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
	let mut v43: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v141: R<2>;
	let mut v138: u32;
	let mut v139: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v142: bool;
	let mut v150: R<2>;
	let mut v146: u32;
	let mut v148: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v158: u32;
	let mut v152: i32;
	let mut v154: R<2>;
	let mut v182: R<4>;
	let mut v186: R<4>;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<4>;
	let mut v194: R<4>;
	let mut v195: u64;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v201: u32;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u32;
	let mut v228: u32;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: u32;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v234: R<2>;
	let mut v235: u32;
	let mut v240: R<4>;
	let mut v245: R<2>;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v243: R<4>;
	let mut v285: R<2>;
	let mut v286: u32;
	let mut v287: R<2>;
	let mut v426: u32;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: u32;
	let mut v450: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: u32;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: u32;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v440: R<4>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<4>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: u32;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v263: R<2>;
	let mut v265: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v270: u32;
	let mut v272: R<4>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v458: R<4>;
	let mut v463: R<2>;
	let mut v464: u32;
	let mut v465: R<2>;
	let mut v461: R<4>;
	let mut v503: R<2>;
	let mut v504: u32;
	let mut v505: R<2>;
	let mut v644: R<4>;
	let mut v645: u64;
	let mut v646: R<2>;
	let mut v647: u32;
	let mut v648: R<2>;
	let mut v649: u32;
	let mut v655: R<4>;
	let mut v656: u64;
	let mut v657: R<2>;
	let mut v658: u32;
	let mut v659: R<2>;
	let mut v660: u32;
	let mut v666: R<4>;
	let mut v667: u64;
	let mut v670: R<4>;
	let mut v671: u64;
	let mut v674: R<4>;
	let mut v675: u64;
	let mut v676: R<4>;
	let mut v677: R<2>;
	let mut v678: u32;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v283: bool;
	let mut v310: R<4>;
	let mut v311: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: u32;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v517: u32;
	let mut v412: R<2>;
	let mut v481: R<2>;
	let mut v483: R<4>;
	let mut v486: R<4>;
	let mut v487: R<2>;
	let mut v488: u32;
	let mut v490: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v688: R<4>;
	let mut v689: u64;
	let mut v691: u32;
	let mut v693: R<2>;
	let mut v696: R<2>;
	let mut v417: R<4>;
	let mut v418: R<2>;
	let mut v419: u32;
	let mut v420: u32;
	let mut v421: u32;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v336: R<2>;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v497: R<4>;
	let mut v498: R<4>;
	let mut v501: bool;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: u32;
	let mut v630: R<2>;
	let mut v701: R<4>;
	let mut v702: R<4>;
	let mut v703: u64;
	let mut v705: u32;
	let mut v706: u64;
	let mut v708: u32;
	let mut v710: bool;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v393: u32;
	let mut v368: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v377: R<4>;
	let mut v381: u32;
	let mut v635: R<4>;
	let mut v636: R<2>;
	let mut v637: u32;
	let mut v638: u32;
	let mut v639: u32;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v542: R<2>;
	let mut v544: R<2>;
	let mut v554: R<2>;
	let mut v555: u32;
	let mut v556: R<2>;
	let mut v715: R<4>;
	let mut v716: u64;
	let mut v718: R<2>;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v384: u32;
	let mut v385: u32;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v567: u32;
	let mut v721: R<4>;
	let mut v723: u32;
	let mut v724: u64;
	let mut v726: R<4>;
	let mut v727: u64;
	let mut v729: u32;
	let mut v730: R<4>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: u64;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v388: u64;
	let mut v389: u32;
	let mut v391: u32;
	let mut v571: R<4>;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v579: R<4>;
	let mut v580: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v611: u32;
	let mut v586: R<4>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v595: R<4>;
	let mut v599: u32;
	let mut v743: R<4>;
	let mut v747: R<4>;
	let mut v404: u32;
	let mut v550: R<4>;
	let mut v551: R<4>;
	let mut v602: u32;
	let mut v603: u32;
	let mut v752: u64;
	let mut v753: u32;
	let mut v754: bool;
	let mut v606: u64;
	let mut v607: u32;
	let mut v609: u32;
	let mut v762: R<2>;
	let mut v758: u32;
	let mut v760: R<2>;
	let mut v622: u32;
	let mut v764: i32;
	let mut v768: R<4>;
	let mut v769: bool;
	let mut v776: R<4>;
	let mut v780: R<4>;
	let mut v772: u32;
	let mut v773: bool;
	let mut v791: R<2>;
	let mut v787: u32;
	let mut v789: R<2>;
	let mut v793: i32;
	let mut v797: R<4>;
	let mut v798: bool;
	let mut v802: R<4>;
	let mut v806: R<4>;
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
		v43 = 0u32;
		v53 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v59 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v63 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v59 >= v63)) {
				return;
			} else {
				v68 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v73 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v68 >= v73)) {
					return;
				} else {
					v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v82 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v77 >= v82)) {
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
	v87 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v88 = iota(cx.lid0);
	v89 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v90 = (cx.fp as u64 + 16896);
	v91 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v93 = (cx.fp as u64 + 102400);
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v91 as u64) as *mut u8, 176); }
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v90 as u64) as *mut u8, 176); }
	v96 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v15, v13, v87);
	if ((v96 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v100 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v15, v13, v96);
			v104 = v11.wrapping_add((((v96.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v107 = v12.wrapping_add(((v96.wrapping_mul(v55) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = v14.wrapping_add(v113);
			v115 = v15.wrapping_add(v113);
			v116 = v87.wrapping_sub(v100);
			v118 = ceq_r(v88, splat(0u32 as u32));
			v119 = any(&v118);
			if v119 {
				'b17: {
					v121 = v42.wrapping_add(0u64);
					v126 = (((v114.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v127 = (v116 >= v126);
					if v127 {
						v141 = splat(if v127 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v138 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v139 = (v138 != 0u32);
							if v139 {
								v150 = splat(if v139 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v146 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v148 = bsl_r(v118, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
								v150 = v148;
								break 'b24;
							}
						}
						v152 = (words2(and_r(v150, splat(1)))[first(&v118)] as i32);
						v154 = bsl_r(v118, splat(if ((v152 != 0)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v141 = v154;
						break 'b17;
					}
				}
				'b27: {
					v142 = (words2(v141)[first(&v118)] != 0);
					if v142 {
						v158 = 1u32;
						break 'b27;
					} else {
						v158 = 0u32;
						break 'b27;
					}
				}
				(((v121 as u64)) as *mut u32).write_unaligned(v158);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v132 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v133 = (v132 != 0u32);
		if v133 {
			return;
		} else {
			'b28: {
				v162 = fla(cx.fp as u64 + 29184, 216);
				v163 = fla(cx.fp as u64 + 36096, 216);
				ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v90, v104, v107, false);
				v165 = fla(cx.fp as u64 + 105472, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 105472), iota(0), 216), &v9, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v9, 216);
				v168 = fla(cx.fp as u64 + 43008, 64);
				v169 = v104.wrapping_add(4u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v90, v170);
				v172 = fla(cx.fp as u64 + 29396, 216);
				v173 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v174 = (((cx.fp as u64 + 29396).wrapping_add(first(&v9) as u64 * 216)) as *const u32).read_unaligned();
				v175 = fla(cx.fp as u64 + 45056, 64);
				v177 = splat(if ((v171 == v171)) { u32::MAX } else { 0 });
				v178 = bic_r(v9, v177);
				v179 = any(&v178);
				if v179 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, splat64(v171 as u64), splat(v174 as u32));
					v182 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i985309f64880d564(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v171, v174);
					v186 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b32: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v9, 64);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v90, v190);
				v192 = fla(cx.fp as u64 + 85504, 64);
				cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v9, 64);
				v194 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v195 = (((cx.fp as u64 + 85504).wrapping_add(first(&v9) as u64 * 64)) as *const u64).read_unaligned();
				v196 = fla(cx.fp as u64 + 85532, 64);
				v197 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
				v198 = (((cx.fp as u64 + 85532).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				v199 = fla(cx.fp as u64 + 85516, 64);
				v200 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v201 = (((cx.fp as u64 + 85516).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v201)) {
					(v204, v205, v206, v207, v208, v209, v210) = (0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
					'l31: loop {
						'b49: {
							v211 = add_r(splat(v204 as u32), v88);
							v213 = clt_r(v211, splat(v201 as u32));
							v214 = bic_r(v9, v213);
							v216 = add_r(splat(v198 as u32), mul_r(splat(4u32 as u32), v211));
							v218 = add64(splat64(v195 as u64), cat_w(v216, R([vdupq_n_u32(0); 2])));
							v219 = ld_u32(base_on(&v213, 0u64.wrapping_add((v195 as u64))), ix_on(v213, v216), 1);
							v221 = bsl_r(v214, splat(0u32 as u32), bsl_r(v213, v219, v205));
							v222 = fla(cx.fp as u64 + 92160, 8);
							v223 = and_r(v88, splat(7));
							v224 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-3))));
							v225 = v89.checked_div(8u32).unwrap_or(0);
							if ((v225 <= 1u32)) {
								v240 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
								(v245, v246, v247) = (v221, 1u32, v206);
								'l37: loop {
									v248 = { let v = words2(v245); let l = words2(splat(v246 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v249 = iota(cx.lid0 % 32);
									v251 = cge_r(v249, splat(v246 as u32));
									v252 = bic_r(v9, v251);
									v254 = bsl_r(v252, v245, bsl_r(v251, v248, v247));
									v256 = cge_r(v223, splat(v246 as u32));
									v258 = bsl_r(v256, add_r(v245, v254), v245);
									v259 = v246.wrapping_shl(1u32 as u32);
									if ((v259 < 8u32)) {
										(v245, v246, v247) = (v258, v259, v254);
										continue 'l37;
									} else {
										v263 = { let v = words2(v258); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v263; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
										v265 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v258, v221), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v268 = fla(cx.fp as u64 + 94980, 8);
										v269 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
										v270 = (((cx.fp as u64 + 95232).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v270 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v272 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										(v275, v276, v277, v278) = (v254, v207, v208, v209);
										break 'b49;
									}
								}
							} else {
								v243 = fla(cx.fp as u64 + 95232, 4);
								(v285, v286, v287) = (v221, 1u32, v207);
								'l38: loop {
									v288 = { let v = words2(v285); let l = words2(splat(v286 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v289 = iota(cx.lid0 % 32);
									v291 = cge_r(v289, splat(v286 as u32));
									v292 = bic_r(v9, v291);
									v294 = bsl_r(v292, v285, bsl_r(v291, v288, v287));
									v296 = cge_r(v223, splat(v286 as u32));
									v298 = bsl_r(v296, add_r(v285, v294), v285);
									v299 = v286.wrapping_shl(1u32 as u32);
									if ((v299 < 8u32)) {
										(v285, v286, v287) = (v298, v299, v294);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<2> = v298; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
											v305 = ceq_r(v223, splat(7u32 as u32));
											v306 = any(&v305);
											if v306 {
												v310 = add64(splat64(v42 as u64), mul64(cat_w(v224, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v311 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(v224); stj_u32(v305, v311, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v225 <= 8u32)) {
												v319 = clt_r(v223, splat(v225 as u32));
												v320 = bic_r(v9, v319);
												v324 = ld_u32(base_on(&v319, 0u64.wrapping_add((v42 as u64))), ix_on(v319, v223), 4);
												v326 = bsl_r(v320, splat(0u32 as u32), bsl_r(v319, v324, v208));
												(v336, v337, v338) = (v326, 1u32, v209);
												'l73: loop {
													v339 = { let v = words2(v336); let l = words2(splat(v337 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v341 = cge_r(v289, splat(v337 as u32));
													v342 = bic_r(v9, v341);
													v344 = bsl_r(v342, v336, bsl_r(v341, v339, v338));
													v346 = cge_r(v223, splat(v337 as u32));
													v348 = bsl_r(v346, add_r(v336, v344), v336);
													v349 = v337.wrapping_shl(1u32 as u32);
													if ((v349 < 8u32)) {
														(v336, v337, v338) = (v348, v349, v344);
														continue 'l73;
													} else {
														v353 = fla(cx.fp as u64 + 94976, 8);
														v354 = sub_r(v348, v326);
														v356 = { let v = words2(v354); let l = words2(and_r(v224, splat(7u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v357 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v356, v357), v221), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v361 = fla(cx.fp as u64 + 94980, 8);
														v362 = { let v = words2(v348); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v362, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v329, v330) = (v326, v344);
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v119 {
														'b94: {
															if v119 {
																if ((0u32 < v225)) {
																	(v384, v385) = (0u32, 0u32);
																	'l102: loop {
																		v388 = v42.wrapping_add((((v384 as u64)).wrapping_mul(4u64)));
																		v389 = (((v388 as u64)) as *const u32).read_unaligned();
																		(((v388 as u64)) as *mut u32).write_unaligned(v385);
																		v391 = v385.wrapping_add(v389);
																		if v119 {
																			v404 = v384.wrapping_add(1u32);
																			if v119 {
																				if ((v404 < v225)) {
																					(v384, v385) = (v404, v391);
																					continue 'l102;
																				} else {
																					v393 = v391;
																					break 'b94;
																				}
																			} else {
																				v393 = v391;
																				break 'b94;
																			}
																		} else {
																			v393 = v391;
																			break 'b94;
																		}
																	}
																} else {
																	v393 = 0u32;
																	break 'b94;
																}
															} else {
																v393 = 0u32;
																break 'b94;
															}
														}
														(((v42.wrapping_add((((v225 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v393);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v368 = fla(cx.fp as u64 + 94976, 8);
												v372 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v224, 4);
												v373 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v372, v373), v221), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v377 = fla(cx.fp as u64 + 94980, 8);
												v381 = (((v42.wrapping_add((((v225 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v381 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v329, v330) = (v208, v209);
												break 'b91;
											}
										}
										v332 = fla(cx.fp as u64 + 94976, 8);
										v333 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										(v275, v276, v277, v278) = (v206, v294, v329, v330);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v279 = fla(cx.fp as u64 + 96256, 8);
							v280 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v9, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v9, 8);
							v283 = any(&v213);
							if v283 {
								v412 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words2(v216); stj_u32(v213, add_r(splat(v210 as u32), v412), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v417 = fla(cx.fp as u64 + 92164, 8);
						v418 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v419 = (((cx.fp as u64 + 92164).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
						v420 = v210.wrapping_add(v419);
						v421 = v204.wrapping_add(v89);
						if ((v421 < v201)) {
							(v204, v205, v206, v207, v208, v209, v210) = (v421, v221, v275, v276, v277, v278, v420);
							continue 'l31;
						} else {
							v228 = v420;
							break 'b32;
						}
					}
				} else {
					v228 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v229 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v230 = (((cx.fp as u64 + 85504).wrapping_add(first(&v9) as u64 * 64)) as *const u64).read_unaligned();
				v231 = fla(cx.fp as u64 + 85536, 64);
				v232 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
				v233 = (((cx.fp as u64 + 85536).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				v234 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v235 = (((cx.fp as u64 + 85516).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v235)) {
					(v426, v427, v428, v429, v430, v431, v432) = (0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
					'l39: loop {
						'b67: {
							v433 = add_r(splat(v426 as u32), v88);
							v435 = clt_r(v433, splat(v235 as u32));
							v436 = bic_r(v9, v435);
							v438 = add_r(splat(v233 as u32), mul_r(splat(4u32 as u32), v433));
							v440 = add64(splat64(v230 as u64), cat_w(v438, R([vdupq_n_u32(0); 2])));
							v441 = ld_u32(base_on(&v435, 0u64.wrapping_add((v230 as u64))), ix_on(v435, v438), 1);
							v443 = bsl_r(v436, splat(0u32 as u32), bsl_r(v435, v441, v427));
							v444 = fla(cx.fp as u64 + 92160, 8);
							v445 = and_r(v88, splat(7));
							v446 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-3))));
							v447 = v89.checked_div(8u32).unwrap_or(0);
							if ((v447 <= 1u32)) {
								v458 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
								(v463, v464, v465) = (v443, 1u32, v428);
								'l52: loop {
									v466 = { let v = words2(v463); let l = words2(splat(v464 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v467 = iota(cx.lid0 % 32);
									v469 = cge_r(v467, splat(v464 as u32));
									v470 = bic_r(v9, v469);
									v472 = bsl_r(v470, v463, bsl_r(v469, v466, v465));
									v474 = cge_r(v445, splat(v464 as u32));
									v476 = bsl_r(v474, add_r(v463, v472), v463);
									v477 = v464.wrapping_shl(1u32 as u32);
									if ((v477 < 8u32)) {
										(v463, v464, v465) = (v476, v477, v472);
										continue 'l52;
									} else {
										v481 = { let v = words2(v476); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v481; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
										v483 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v476, v443), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v486 = fla(cx.fp as u64 + 94980, 8);
										v487 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
										v488 = (((cx.fp as u64 + 95232).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v488 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v490 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										(v493, v494, v495, v496) = (v472, v429, v430, v431);
										break 'b67;
									}
								}
							} else {
								v461 = fla(cx.fp as u64 + 95232, 4);
								(v503, v504, v505) = (v443, 1u32, v429);
								'l53: loop {
									v506 = { let v = words2(v503); let l = words2(splat(v504 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v507 = iota(cx.lid0 % 32);
									v509 = cge_r(v507, splat(v504 as u32));
									v510 = bic_r(v9, v509);
									v512 = bsl_r(v510, v503, bsl_r(v509, v506, v505));
									v514 = cge_r(v445, splat(v504 as u32));
									v516 = bsl_r(v514, add_r(v503, v512), v503);
									v517 = v504.wrapping_shl(1u32 as u32);
									if ((v517 < 8u32)) {
										(v503, v504, v505) = (v516, v517, v512);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<2> = v516; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
											v523 = ceq_r(v445, splat(7u32 as u32));
											v524 = any(&v523);
											if v524 {
												v528 = add64(splat64(v42 as u64), mul64(cat_w(v446, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v529 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(v446); stj_u32(v523, v529, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b112: {
											if ((v447 <= 8u32)) {
												v537 = clt_r(v445, splat(v447 as u32));
												v538 = bic_r(v9, v537);
												v542 = ld_u32(base_on(&v537, 0u64.wrapping_add((v42 as u64))), ix_on(v537, v445), 4);
												v544 = bsl_r(v538, splat(0u32 as u32), bsl_r(v537, v542, v430));
												(v554, v555, v556) = (v544, 1u32, v431);
												'l97: loop {
													v557 = { let v = words2(v554); let l = words2(splat(v555 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v559 = cge_r(v507, splat(v555 as u32));
													v560 = bic_r(v9, v559);
													v562 = bsl_r(v560, v554, bsl_r(v559, v557, v556));
													v564 = cge_r(v445, splat(v555 as u32));
													v566 = bsl_r(v564, add_r(v554, v562), v554);
													v567 = v555.wrapping_shl(1u32 as u32);
													if ((v567 < 8u32)) {
														(v554, v555, v556) = (v566, v567, v562);
														continue 'l97;
													} else {
														v571 = fla(cx.fp as u64 + 94976, 8);
														v572 = sub_r(v566, v544);
														v574 = { let v = words2(v572); let l = words2(and_r(v446, splat(7u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v575 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v574, v575), v443), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v579 = fla(cx.fp as u64 + 94980, 8);
														v580 = { let v = words2(v566); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v580, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v547, v548) = (v544, v562);
														break 'b112;
													}
												}
											} else {
												'b107: {
													if v119 {
														'b115: {
															if v119 {
																if ((0u32 < v447)) {
																	(v602, v603) = (0u32, 0u32);
																	'l119: loop {
																		v606 = v42.wrapping_add((((v602 as u64)).wrapping_mul(4u64)));
																		v607 = (((v606 as u64)) as *const u32).read_unaligned();
																		(((v606 as u64)) as *mut u32).write_unaligned(v603);
																		v609 = v603.wrapping_add(v607);
																		if v119 {
																			v622 = v602.wrapping_add(1u32);
																			if v119 {
																				if ((v622 < v447)) {
																					(v602, v603) = (v622, v609);
																					continue 'l119;
																				} else {
																					v611 = v609;
																					break 'b115;
																				}
																			} else {
																				v611 = v609;
																				break 'b115;
																			}
																		} else {
																			v611 = v609;
																			break 'b115;
																		}
																	}
																} else {
																	v611 = 0u32;
																	break 'b115;
																}
															} else {
																v611 = 0u32;
																break 'b115;
															}
														}
														(((v42.wrapping_add((((v447 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v611);
														break 'b107;
													} else {
														break 'b107;
													}
												}
												v586 = fla(cx.fp as u64 + 94976, 8);
												v590 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v446, 4);
												v591 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v590, v591), v443), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v595 = fla(cx.fp as u64 + 94980, 8);
												v599 = (((v42.wrapping_add((((v447 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v599 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v547, v548) = (v430, v431);
												break 'b112;
											}
										}
										v550 = fla(cx.fp as u64 + 94976, 8);
										v551 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										(v493, v494, v495, v496) = (v428, v512, v547, v548);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v497 = fla(cx.fp as u64 + 96256, 8);
							v498 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v9, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v9, 8);
							v501 = any(&v435);
							if v501 {
								v630 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words2(v438); stj_u32(v435, add_r(splat(v432 as u32), v630), |j| ((0u64.wrapping_add((v230 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v635 = fla(cx.fp as u64 + 92164, 8);
						v636 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v637 = (((cx.fp as u64 + 92164).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
						v638 = v432.wrapping_add(v637);
						v639 = v426.wrapping_add(v89);
						if ((v639 < v235)) {
							(v426, v427, v428, v429, v430, v431, v432) = (v639, v443, v493, v494, v495, v496, v638);
							continue 'l39;
						} else {
							v450 = v638;
							break 'b40;
						}
					}
				} else {
					v450 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v451 = cne_r(v88, splat(0u32 as u32));
				v452 = v451;
				v453 = bic_r(v9, v452);
				v454 = any(&v453);
				if v454 {
					v644 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v645 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v646 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
					v647 = (((cx.fp as u64 + 85532).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					v648 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v649 = (((cx.fp as u64 + 85516).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					(((v645.wrapping_add(((v647.wrapping_add(4u32.wrapping_mul(v649)) as u64))) as u64)) as *mut u32).write_unaligned(v228);
					v655 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v656 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v657 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
					v658 = (((cx.fp as u64 + 85536).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					v659 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v660 = (((cx.fp as u64 + 85516).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					(((v656.wrapping_add(((v658.wrapping_add(4u32.wrapping_mul(v660)) as u64))) as u64)) as *mut u32).write_unaligned(v450);
					v666 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v667 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					(((v667.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v228);
					v670 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v671 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					(((v671.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v450);
					v674 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v675 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v676 = fla(cx.fp as u64 + 85552, 64);
					v677 = ld_u32(((cx.fp as u64 + 85552)) as *const u8, iota(0), 64);
					v678 = (((cx.fp as u64 + 85552).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					(((v675.wrapping_add(((v678.wrapping_add(4u32.wrapping_mul(v228)) as u64))) as u64)) as *mut u32).write_unaligned(v450);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v454 {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v453, 64);
					v688 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v689 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v691 = (((v689.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v693 = bsl_r(v453, splat(if ((v691 != 0u32)) { u32::MAX } else { 0 }), v451);
					v696 = v693;
					break 'b70;
				} else {
					v696 = v451;
					break 'b70;
				}
			}
			v697 = v696;
			v698 = bic_r(v9, v697);
			v699 = any(&v698);
			if v699 {
				v701 = fla(cx.fp as u64 + 29376, 216);
				v702 = ld_u64(((cx.fp as u64 + 29376)) as *const u8, iota(0), 216);
				v703 = (((cx.fp as u64 + 29376).wrapping_add(first(&v698) as u64 * 216)) as *const u64).read_unaligned();
				v705 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v706 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v90, v705);
				v708 = (((v107.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v710 = iacb4a8913bef66fa(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v703, v706, v708, v191.wrapping_add(432u64));
				if ((!v710)) {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v698, 64);
					v715 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v716 = (((cx.fp as u64 + 85504).wrapping_add(first(&v698) as u64 * 64)) as *const u64).read_unaligned();
					{ let a = [(v716.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); let b = bits(&v698); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					return;
				} else {
					if v699 {
						'b116: {
							v721 = fla(cx.fp as u64 + 47360, 104);
							v723 = (((v104.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v724 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v90, v723);
							cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v698, 64);
							v726 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
							v727 = (((cx.fp as u64 + 85504).wrapping_add(first(&v698) as u64 * 64)) as *const u64).read_unaligned();
							v729 = (((v727.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v730 = fla(cx.fp as u64 + 50688, 104);
							v732 = splat(if ((v724 == v724)) { u32::MAX } else { 0 });
							v733 = bic_r(v698, v732);
							v734 = (l64(v162)[first(&v698)] as u64);
							v736 = eq64(v162, splat64(v734 as u64));
							v737 = bic_r(v698, v736);
							v738 = orr_r(v733, v737);
							v739 = any(&v738);
							if v739 {
								i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, splat64(v724 as u64), v162, splat(v729 as u32));
								v743 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v698, 104);
								break 'b116;
							} else {
								ic60e75cf48deec64(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v724, v734, v729);
								v747 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v698, 104);
								break 'b116;
							}
						}
						'b126: {
							cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v698, 104);
							i6ce87768cd62023d(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v162, v168, v191, v721, 2u32, v115);
							v752 = v115.wrapping_add(360u64);
							v753 = (((v752 as u64)) as *const u32).read_unaligned();
							v754 = (v753 != 0u32);
							if v754 {
								v762 = splat(if v754 { u32::MAX } else { 0 });
								break 'b126;
							} else {
								v758 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v760 = bsl_r(v698, splat(if ((v758 != 0u32)) { u32::MAX } else { 0 }), splat(if v754 { u32::MAX } else { 0 }));
								v762 = v760;
								break 'b126;
							}
						}
						'b135: {
							v764 = (words2(and_r(v762, splat(1)))[first(&v698)] as i32);
							if ((!((v764 != 0)))) {
								'b136: {
									v768 = fla(cx.fp as u64 + 54016, 480);
									v769 = any(&v737);
									if v769 {
										i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v162, splat64(v191 as u64));
										v776 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v698, 480);
										break 'b136;
									} else {
										i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v734, v191);
										v780 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v698, 480);
										break 'b136;
									}
								}
								ia57389ee5d3fbe80(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v191, v768, v115);
								break 'b135;
							} else {
								break 'b135;
							}
						}
						'b139: {
							v772 = (((v752 as u64)) as *const u32).read_unaligned();
							v773 = (v772 != 0u32);
							if v773 {
								v791 = splat(if v773 { u32::MAX } else { 0 });
								break 'b139;
							} else {
								v787 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v789 = bsl_r(v698, splat(if ((v787 != 0u32)) { u32::MAX } else { 0 }), splat(if v773 { u32::MAX } else { 0 }));
								v791 = v789;
								break 'b139;
							}
						}
						v793 = (words2(and_r(v791, splat(1)))[first(&v698)] as i32);
						if ((!((v793 != 0)))) {
							'b144: {
								v797 = fla(cx.fp as u64 + 69376, 480);
								v798 = any(&v737);
								if v798 {
									i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v162, splat64(v191 as u64));
									v802 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v698, 480);
									break 'b144;
								} else {
									i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v734, v191);
									v806 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v698, 480);
									break 'b144;
								}
							}
							i8ea16f8b758b4dcd(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v162, v191, v797, v115);
							return;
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
		}
	}
}

/// `square_map_inner`, called.
pub(super) unsafe fn i0039220b91b85807(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	v10 = k;
	v47 = (l64(a3)[first(&v10)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v10, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 38400);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v10, v61);
		v63 = bic_r(v10, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words2(v59)[first(&v63)] as u32);
				v69 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v82 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v84 = bsl_w(v63, add64(splat64(a4 as u64), v82), splat64(a4 as u64));
				v86 = bsl_w(v63, add64(splat64(a5 as u64), v82), splat64(a5 as u64));
				v89 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v90 = lda_u32(a3, v63);
				v95 = lda_u32(add64(v84, mul64(cat_w(add_r(splat(0u32 as u32), v90), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v63);
				v96 = cge_r(v89, v95);
				v97 = v96;
				v98 = bic_r(v63, v97);
				v99 = any(&v98);
				if v99 {
					v103 = lda_u32(add64(v86, splat64(360u64 as u64)), v98);
					v104 = cne_r(v103, splat(0u32 as u32));
					v105 = v104;
					v106 = bic_r(v98, v105);
					v108 = lda_u32(add64(v86, splat64(364u64 as u64)), v106);
					v111 = bsl_r(v98, orr_r(v104, cne_r(v108, splat(0u32 as u32))), v96);
					v114 = v111;
					break 'b7;
				} else {
					v114 = v96;
					break 'b7;
				}
			}
			v115 = v114;
			v116 = and_r(v63, v115);
			v117 = orr_r(v62, v116);
			v118 = bic_r(v63, v117);
			v119 = any(&v118);
			if v119 {
				v122 = lda_u32(add64(v76, splat64(0u64 as u64)), v118);
				v123 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v118, v53, v122);
				v125 = lda_u32(add64(v76, splat64(4u64 as u64)), v118);
				v126 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v118, v53, v125);
				v128 = lda_u64(add64(v123, splat64(328u64 as u64)), v118);
				v129 = add64(v126, splat64(320u64 as u64));
				sta_u64(v129, v118, add64(splat64(16u64 as u64), mul64(splat64(8u64 as u64), v128)));
				sta_u64(add64(v126, splat64(328u64 as u64)), v118, v128);
				v135 = add64(v123, splat64(336u64 as u64));
				v137 = mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
				v139 = lda_u64(add64(v135, v137), v118);
				v141 = add64(add64(v126, splat64(336u64 as u64)), v137);
				sta_u64(v141, v118, mul64(mul64(v139, v139), v139));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i52a1357056cd455a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `order_seal`'s chunk of every lane.
pub(super) unsafe fn i003f03c84cdb2e8d(cx: Cx) {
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
	i92f1560280e66111(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_counts`, called.
pub(super) unsafe fn i00621187db4ab9eb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v34: u32;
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
		v15 = i6be35ae8bb342035(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, a4);
			v34 = (((a0.wrapping_add(((v30.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v38 = bsl_r(v18, splat(if ((!((((v34 & 16777216u32)) != 0u32)))) { u32::MAX } else { 0 }), v16);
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

/// `order_fences_inner`, called.
pub(super) unsafe fn i008a2488905667ba(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v4: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 47104);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v4, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v4, v93);
		v95 = bic_r(v4, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla(cx.fp as u64 + 19968, 144);
			v108 = fla(cx.fp as u64 + 24576, 144);
			i5f79f815a7db2ca9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v62, v65);
			v110 = fla(cx.fp as u64 + 44544, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v95, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v95, 144);
			v114 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v114);
			v116 = fla(cx.fp as u64 + 20092, 144);
			v117 = ld_u32(((cx.fp as u64 + 20092)) as *const u8, iota(0), 144);
			v119 = add_r(v117, mul_r(splat(8u32 as u32), v76));
			v121 = add64(splat64(v115 as u64), cat_w(v119, R([vdupq_n_u32(0); 2])));
			v122 = fla(cx.fp as u64 + 20088, 144);
			v123 = ld_u32(((cx.fp as u64 + 20088)) as *const u8, iota(0), 144);
			v126 = add_r(v123, mul_r(mul_r(splat(4u32 as u32), v76), splat(64u32 as u32)));
			v129 = ld_u32((0u64.wrapping_add((v115 as u64))) as *const u8, ix_on(v95, v126), 1);
			v130 = fla(cx.fp as u64 + 20048, 144);
			v131 = ld_u32(((cx.fp as u64 + 20048)) as *const u8, iota(0), 144);
			v132 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v107, v129, v131);
			{ let i = words2(v119); stj_u64(v95, v132, |j| ((0u64.wrapping_add((v115 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `anti_rows_anti_items_inner`, called.
pub(super) unsafe fn i009bbc54135ee628(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 2])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words2(v161)[first(&v99)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		id546189867d15bd7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `chains_count_items_inner`, called.
pub(super) unsafe fn i00a5c88d796ddb8d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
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
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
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
					(v81, v82, v83) = (0u32, splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v89 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v90 = a4.wrapping_add(v89);
							v91 = a5.wrapping_add(v89);
							v96 = (((v90.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v97 = (v96 != 0u32);
							if v97 {
								'b19: {
									v107 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v108 = (v107 != 0u32);
									if v108 {
										v123 = splat(if v108 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v57, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v124 = bsl_r(v57, v123, v82);
								v126 = bsl_r(v57, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v97 { u32::MAX } else { 0 }));
								(v111, v112) = (v126, v124);
								break 'b18;
							} else {
								(v111, v112) = (splat(if v97 { u32::MAX } else { 0 }), v82);
								break 'b18;
							}
						}
						'b22: {
							v113 = v111;
							v114 = and_r(v57, v113);
							v115 = any(&v114);
							if v115 {
								v131 = v90.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v57, v113);
							if v115 {
								v141 = a2.wrapping_add(((v81.wrapping_mul(v47) as u64)));
								v142 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v114, 176);
								v144 = i8fcaf23dec8b0f7d(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v114, v142, splat64(v141 as u64));
								v145 = bsl_r(v114, v144, v83);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v83;
								break 'b25;
							}
						}
						v149 = bsl_r(v137, splat(0u32 as u32), v148);
						v150 = (words2(v149)[first(&v57)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v90, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									(v81, v82, v83) = (v153, v112, v149);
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

/// `ch_item_reads`, called.
pub(super) unsafe fn i01362cf1f4af63b7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v18: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v57: u32;
	let mut v62: bool;
	let mut v63: R<2>;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v78: bool;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v23 = (((a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v28.wrapping_add(48u32);
		v33 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v33)) {
			(v36, v37, v38, v39, v40) = (v3, v29, v18, v14, 0u32);
			'l3: loop {
				'b10: {
					'b9: {
						v44 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v44 == a3)) {
							v57 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((((v57 & 255u32)) == 255u32)) {
								v62 = if any(&v36) { true } else { v38 };
								v63 = orr_r(v39, v36);
								(v76, v77, v78) = (v63, v37, v62);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v69 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v74 = if any(&v36) { v37.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v69)))) } else { v37 };
					(v76, v77, v78) = (v39, v74, v38);
					break 'b10;
				}
				v79 = bic_r(v36, v76);
				v80 = any(&v79);
				if v80 {
					v83 = if any(&v79) { v40.wrapping_add(1u32) } else { v40 };
					if v80 {
						if ((v83 < v33)) {
							(v36, v37, v38, v39, v40) = (v79, v77, v78, v76, v83);
							continue 'l3;
						} else {
							(v47, v48) = (v76, v78);
							break 'b4;
						}
					} else {
						(v47, v48) = (v76, v78);
						break 'b4;
					}
				} else {
					(v47, v48) = (v76, v78);
					break 'b4;
				}
			}
		} else {
			(v47, v48) = (v14, v18);
			break 'b4;
		}
	}
	v49 = bic_r(v3, v47);
	return (if any(&v49) { false } else { v48 });
}

/// `layer_kept`, called.
pub(super) unsafe fn i013fd0f8c1fe74ae(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> bool {
	let mut v5: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v25: bool;
	let mut v22: u32;
	let mut v33: u32;
	let mut v35: i64;
	let mut v37: i32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: i64;
	let mut v55: i32;
	let mut v61: u32;
	'b3: {
		v5 = k;
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		if v17 {
			v25 = false;
			break 'b3;
		} else {
			v22 = (((v18.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v25 = false;
				break 'b3;
			} else {
				if ((8u32.wrapping_mul(a1.wrapping_add(1u32)) > v22)) {
					v25 = false;
					break 'b3;
				} else {
					v33 = (!0u32);
					v35 = (((216u32 & v33)) as i64);
					v37 = (((v18.wrapping_add(216u64) as u64)) as *const i32).read_unaligned();
					v41 = (v35.wrapping_add((((v37 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v43 = v41.wrapping_add(8u32.wrapping_mul(a1));
					v47 = (((v18.wrapping_add(((v43.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 == 0u32)) {
						v25 = false;
						break 'b3;
					} else {
						v52 = (((v43 & v33)) as i64);
						v55 = (((v18.wrapping_add(((v43 as u64))) as u64)) as *const i32).read_unaligned();
						(((a2 as u64)) as *mut u32).write_unaligned(((v52.wrapping_add((((v55 as i64)).wrapping_mul((1i64 as i64)))) as u32)));
						v61 = (((a2 as u64)) as *const u32).read_unaligned();
						(((a3 as u64)) as *mut u32).write_unaligned(v61.wrapping_add(v47));
						v25 = true;
						break 'b3;
					}
				}
			}
		}
	}
	return v25;
}

/// `shape_ix_key`, called.
pub(super) unsafe fn i0143bb682166a169(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v27: u8;
	let mut v30: bool;
	let mut v34: u32;
	v0 = k;
	v12 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
	v16 = (((a0.wrapping_add(((v12.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((0u32 < v16)) {
		v19 = 0u32;
		'l3: loop {
			v22 = a2.wrapping_add((((v19 as u64)).wrapping_mul(4u64)));
			v27 = (((a0.wrapping_add(((v12.wrapping_add(8u32).wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
			(((v22 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
			v30 = any(&v0);
			if v30 {
				v34 = v19.wrapping_add(1u32);
				if v30 {
					if ((v34 < v16)) {
						v19 = v34;
						continue 'l3;
					} else {
						return v16;
					}
				} else {
					return v16;
				}
			} else {
				return v16;
			}
		}
	} else {
		return v16;
	}
}

/// `probe_of_key`, called.
pub(super) unsafe fn i015127e79e8919c5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v16: R<4>;
	let mut v30: R<4>;
	let mut v35: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v39: R<2>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v25 = clt_r(v12, a4);
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = cat_w(v12, R([vdupq_n_u32(0); 2]));
					v35 = bsl_w(v26, orr_r(v13, shlv64(v30, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v12), R([vdupq_n_u32(0); 2]))), splat(63)))), v13);
					if v27 {
						v39 = bsl_r(v26, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v26, v39, v35);
						continue 'l1;
					} else {
						v16 = v35;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		v17 = fla(cx.fp as u64 + 6912, 368);
		i298edac6e0428e6a(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, a0, a1, a2, a3, v16, a4);
		v19 = fla(cx.fp as u64 + 61440, 368);
		cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v1, 368);
		v21 = fla(cx.fp as u64 + 18944, 368);
		cpy(at((cx.fp as u64 + 18944), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v1, 368);
		return ;
	}
}

/// `consolidate_segments`'s chunk of every lane.
pub(super) unsafe fn i01636a45fbda643a(cx: Cx) {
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
	i32fa076df0e39415(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_place_items_n`, called.
pub(super) unsafe fn i01d08b0e11a98fa5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 216);
		v9 = fla(cx.fp as u64 + 14336, 216);
		ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v14 = fla(cx.fp as u64 + 21248, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7636, 216);
		v19 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v20 = fla(cx.fp as u64 + 23296, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
	v35 = (((v15 as u64)) as *const u32).read_unaligned();
	v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v35);
	v37 = fla(cx.fp as u64 + 26112, 64);
	cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v39 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
	v41 = lda_u32(add64(v39, splat64(8u64 as u64)), v2);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v2, v43);
	v45 = fla(cx.fp as u64 + 21260, 64);
	v46 = ld_u32(((cx.fp as u64 + 21260)) as *const u8, iota(0), 64);
	return bsl_r(v44, v46, splat(0u32 as u32));
}

/// `refs_header_items_inner`, called.
pub(super) unsafe fn i01d317d754cc307a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 2])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words2(v161)[first(&v99)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		id90dd164fcb7e51c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_sort_items`'s chunk of every lane.
pub(super) unsafe fn i01d4b39403d473c5(cx: Cx) {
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
	i23a983c8246576f9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_of2`, called.
pub(super) unsafe fn i01dfe16b667c1dbf(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>, a4: u32, a5: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	v1 = k;
	v9 = fla(cx.fp as u64 + 6912, 368);
	v10 = (cx.fp as u64 + 18688);
	i68a5b20bc1028c16(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64 + 60416);
	{ let f = [(v12 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v10 as u64) as *mut u8, 368); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), [(v10 as u64); 8], &v1, 368);
	v15 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7192, 368);
	v18 = (a2 as u64);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 7176, 368);
	{ let i = words2(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 7184, 368);
	{ let i = words2(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v1, 368);
	return ;
}

/// `scan_marked`, called.
pub(super) unsafe fn i022308725ea9ab73(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v20 = bsl_r(v16, sub_r(a3, v12), a3);
			v23 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-1))))));
			v24 = and_r(v20, splat(1));
			v26 = add_r(v23, mul_r(splat(4u32 as u32), v24));
			v29 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v26), 1);
			v31 = ceq_r(v24, splat(1u32 as u32));
			v32 = bic_r(v16, v31);
			v33 = ceq_r(v29, splat(4294967295u32 as u32));
			v34 = and_r(v33, splat(1));
			v40 = bsl_r(v16, cne_r(bsl_r(v32, and_r(orr_r(v33, ceq_r(v29, splat(4294967294u32 as u32))), splat(1)), v34), R([vdupq_n_u32(0); 2])), splat(if true { u32::MAX } else { 0 }));
			v43 = v40;
			break 'b3;
		} else {
			v43 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v43;
}

/// `scan_marked`, called.
pub(super) unsafe fn i02479c1b01c926c7(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v51: R<2>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add_r(a2, splat(2u32 as u32));
			v21 = clt_r(a3, v19);
			v22 = and_r(v1, v21);
			v23 = bic_r(v1, v22);
			v24 = any(&v23);
			if v24 {
				v31 = bsl_r(v23, sub_r(a3, v19), a3);
				v34 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-1))))));
				v35 = and_r(v31, splat(1));
				v37 = add_r(v34, mul_r(splat(4u32 as u32), v35));
				v40 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v23, v37), 1);
				v42 = ceq_r(v35, splat(1u32 as u32));
				v43 = bic_r(v23, v42);
				v44 = ceq_r(v40, splat(4294967295u32 as u32));
				v45 = and_r(v44, splat(1));
				v51 = bsl_r(v23, cne_r(bsl_r(v43, and_r(orr_r(v44, ceq_r(v40, splat(4294967294u32 as u32))), splat(1)), v45), R([vdupq_n_u32(0); 2])), splat(if true { u32::MAX } else { 0 }));
				v28 = v51;
				break 'b5;
			} else {
				v28 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = i022308725ea9ab73(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, a1, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}


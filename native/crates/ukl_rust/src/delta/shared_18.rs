//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_open`'s chunk of every lane.
pub(super) unsafe fn i2dec3c080ca4a872(cx: Cx) {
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
	let mut v205: u32;
	let mut v222: u32;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: u32;
	let mut v223: R<4>;
	let mut v224: u64;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v228: R<2>;
	let mut v229: u32;
	let mut v234: R<4>;
	let mut v239: R<2>;
	let mut v240: u32;
	let mut v237: R<4>;
	let mut v273: R<2>;
	let mut v274: u32;
	let mut v407: u32;
	let mut v408: u32;
	let mut v425: u32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v416: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: u32;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v255: R<2>;
	let mut v257: R<4>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v262: u32;
	let mut v264: R<4>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v433: R<4>;
	let mut v438: R<2>;
	let mut v439: u32;
	let mut v436: R<4>;
	let mut v472: R<2>;
	let mut v473: u32;
	let mut v606: R<4>;
	let mut v607: u64;
	let mut v608: R<2>;
	let mut v609: u32;
	let mut v610: R<2>;
	let mut v611: u32;
	let mut v617: R<4>;
	let mut v618: u64;
	let mut v619: R<2>;
	let mut v620: u32;
	let mut v621: R<2>;
	let mut v622: u32;
	let mut v628: R<4>;
	let mut v629: u64;
	let mut v632: R<4>;
	let mut v633: u64;
	let mut v636: R<4>;
	let mut v637: u64;
	let mut v638: R<4>;
	let mut v639: R<2>;
	let mut v640: u32;
	let mut v267: R<4>;
	let mut v268: R<4>;
	let mut v271: bool;
	let mut v296: R<4>;
	let mut v297: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: u32;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v483: R<2>;
	let mut v484: u32;
	let mut v393: R<2>;
	let mut v454: R<2>;
	let mut v456: R<4>;
	let mut v459: R<4>;
	let mut v460: R<2>;
	let mut v461: u32;
	let mut v463: R<4>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v650: R<4>;
	let mut v651: u64;
	let mut v653: u32;
	let mut v655: R<2>;
	let mut v658: R<2>;
	let mut v398: R<4>;
	let mut v399: R<2>;
	let mut v400: u32;
	let mut v401: u32;
	let mut v402: u32;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v319: R<2>;
	let mut v320: u32;
	let mut v466: R<4>;
	let mut v467: R<4>;
	let mut v470: bool;
	let mut v495: R<4>;
	let mut v496: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: u32;
	let mut v592: R<2>;
	let mut v663: R<4>;
	let mut v664: R<4>;
	let mut v665: u64;
	let mut v667: u32;
	let mut v668: u64;
	let mut v670: u32;
	let mut v672: bool;
	let mut v334: R<4>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v374: u32;
	let mut v349: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v358: R<4>;
	let mut v362: u32;
	let mut v597: R<4>;
	let mut v598: R<2>;
	let mut v599: u32;
	let mut v600: u32;
	let mut v601: u32;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v518: R<2>;
	let mut v519: u32;
	let mut v677: R<4>;
	let mut v678: u64;
	let mut v680: R<2>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v365: u32;
	let mut v366: u32;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: u32;
	let mut v683: R<4>;
	let mut v685: u32;
	let mut v686: u64;
	let mut v688: R<4>;
	let mut v689: u64;
	let mut v691: u32;
	let mut v692: R<4>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: u64;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v369: u64;
	let mut v370: u32;
	let mut v372: u32;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v541: R<4>;
	let mut v542: R<2>;
	let mut v573: u32;
	let mut v548: R<4>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v557: R<4>;
	let mut v561: u32;
	let mut v705: R<4>;
	let mut v709: R<4>;
	let mut v385: u32;
	let mut v514: R<4>;
	let mut v515: R<4>;
	let mut v564: u32;
	let mut v565: u32;
	let mut v714: u64;
	let mut v715: u32;
	let mut v716: bool;
	let mut v568: u64;
	let mut v569: u32;
	let mut v571: u32;
	let mut v724: R<2>;
	let mut v720: u32;
	let mut v722: R<2>;
	let mut v584: u32;
	let mut v726: i32;
	let mut v730: R<4>;
	let mut v731: bool;
	let mut v738: R<4>;
	let mut v742: R<4>;
	let mut v734: u32;
	let mut v735: bool;
	let mut v753: R<2>;
	let mut v749: u32;
	let mut v751: R<2>;
	let mut v755: i32;
	let mut v759: R<4>;
	let mut v760: bool;
	let mut v764: R<4>;
	let mut v768: R<4>;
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
		v53 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v59 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v63 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v59 >= v63)) {
				return;
			} else {
				v68 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v73 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v68 >= v73)) {
					return;
				} else {
					v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v82 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v93 = (cx.fp as u64 + 102400);
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v91 as u64) as *mut u8, 176); }
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v90 as u64) as *mut u8, 176); }
	v96 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v14, v12, v87);
	if ((v96 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v100 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v14, v12, v96);
			v104 = v10.wrapping_add((((v96.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v107 = v11.wrapping_add(((v96.wrapping_mul(v55) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = v13.wrapping_add(v113);
			v115 = v14.wrapping_add(v113);
			v116 = v87.wrapping_sub(v100);
			v118 = ceq_r(v88, splat(0u32 as u32));
			v119 = any(&v118);
			if v119 {
				'b17: {
					v121 = v41.wrapping_add(0u64);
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
		v132 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v133 = (v132 != 0u32);
		if v133 {
			return;
		} else {
			'b28: {
				v162 = fla(cx.fp as u64 + 29184, 216);
				v163 = fla(cx.fp as u64 + 36096, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v90, v104, v107, true);
				v165 = fla(cx.fp as u64 + 105472, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 105472), iota(0), 216), &v8, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v8, 216);
				v168 = fla(cx.fp as u64 + 43008, 64);
				v169 = v104.wrapping_add(4u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v90, v170);
				v172 = fla(cx.fp as u64 + 29396, 216);
				v173 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v174 = (((cx.fp as u64 + 29396).wrapping_add(first(&v8) as u64 * 216)) as *const u32).read_unaligned();
				v175 = fla(cx.fp as u64 + 45056, 64);
				v177 = splat(if ((v171 == v171)) { u32::MAX } else { 0 });
				v178 = bic_r(v8, v177);
				v179 = any(&v178);
				if v179 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, splat64(v171 as u64), splat(v174 as u32));
					v182 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i985309f64880d564(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v171, v174);
					v186 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			'b32: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v8, 64);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v90, v190);
				v192 = fla(cx.fp as u64 + 85504, 64);
				cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v8, 64);
				v194 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v195 = (((cx.fp as u64 + 85504).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v196 = fla(cx.fp as u64 + 85532, 64);
				v197 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
				v198 = (((cx.fp as u64 + 85532).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v199 = fla(cx.fp as u64 + 85516, 64);
				v200 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v201 = (((cx.fp as u64 + 85516).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v201)) {
					(v204, v205) = (0u32, 0u32);
					'l31: loop {
						'b49: {
							v206 = add_r(splat(v204 as u32), v88);
							v208 = clt_r(v206, splat(v201 as u32));
							v209 = bic_r(v8, v208);
							v211 = add_r(splat(v198 as u32), mul_r(splat(4u32 as u32), v206));
							v213 = add64(splat64(v195 as u64), cat_w(v211, R([vdupq_n_u32(0); 2])));
							v214 = ld_u32(base_on(&v208, 0u64.wrapping_add((v195 as u64))), ix_on(v208, v211), 1);
							v215 = bsl_r(v209, splat(0u32 as u32), v214);
							v216 = fla(cx.fp as u64 + 92160, 8);
							v217 = and_r(v88, splat(7));
							v218 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-3))));
							v219 = v89.checked_div(8u32).unwrap_or(0);
							if ((v219 <= 1u32)) {
								v234 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
								(v239, v240) = (v215, 1u32);
								'l37: loop {
									v241 = { let v = words2(v239); let l = words2(splat(v240 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v242 = iota(cx.lid0 % 32);
									v244 = cge_r(v242, splat(v240 as u32));
									v245 = bic_r(v8, v244);
									v246 = bsl_r(v245, v239, v241);
									v248 = cge_r(v217, splat(v240 as u32));
									v250 = bsl_r(v248, add_r(v239, v246), v239);
									v251 = v240.wrapping_shl(1u32 as u32);
									if ((v251 < 8u32)) {
										(v239, v240) = (v250, v251);
										continue 'l37;
									} else {
										v255 = { let v = words2(v250); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v255; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
										v257 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v250, v215), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v260 = fla(cx.fp as u64 + 94980, 8);
										v261 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
										v262 = (((cx.fp as u64 + 95232).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v262 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v264 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										break 'b49;
									}
								}
							} else {
								v237 = fla(cx.fp as u64 + 95232, 4);
								(v273, v274) = (v215, 1u32);
								'l38: loop {
									v275 = { let v = words2(v273); let l = words2(splat(v274 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v276 = iota(cx.lid0 % 32);
									v278 = cge_r(v276, splat(v274 as u32));
									v279 = bic_r(v8, v278);
									v280 = bsl_r(v279, v273, v275);
									v282 = cge_r(v217, splat(v274 as u32));
									v284 = bsl_r(v282, add_r(v273, v280), v273);
									v285 = v274.wrapping_shl(1u32 as u32);
									if ((v285 < 8u32)) {
										(v273, v274) = (v284, v285);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<2> = v284; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
											v291 = ceq_r(v217, splat(7u32 as u32));
											v292 = any(&v291);
											if v292 {
												v296 = add64(splat64(v41 as u64), mul64(cat_w(v218, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v297 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(v218); stj_u32(v291, v297, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v219 <= 8u32)) {
												v305 = clt_r(v217, splat(v219 as u32));
												v306 = bic_r(v8, v305);
												v310 = ld_u32(base_on(&v305, 0u64.wrapping_add((v41 as u64))), ix_on(v305, v217), 4);
												v311 = bsl_r(v306, splat(0u32 as u32), v310);
												(v319, v320) = (v311, 1u32);
												'l73: loop {
													v321 = { let v = words2(v319); let l = words2(splat(v320 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v323 = cge_r(v276, splat(v320 as u32));
													v324 = bic_r(v8, v323);
													v325 = bsl_r(v324, v319, v321);
													v327 = cge_r(v217, splat(v320 as u32));
													v329 = bsl_r(v327, add_r(v319, v325), v319);
													v330 = v320.wrapping_shl(1u32 as u32);
													if ((v330 < 8u32)) {
														(v319, v320) = (v329, v330);
														continue 'l73;
													} else {
														v334 = fla(cx.fp as u64 + 94976, 8);
														v335 = sub_r(v329, v311);
														v337 = { let v = words2(v335); let l = words2(and_r(v218, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v338 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v337, v338), v215), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v342 = fla(cx.fp as u64 + 94980, 8);
														v343 = { let v = words2(v329); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v343, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v119 {
														'b94: {
															if v119 {
																if ((0u32 < v219)) {
																	(v365, v366) = (0u32, 0u32);
																	'l102: loop {
																		v369 = v41.wrapping_add((((v365 as u64)).wrapping_mul(4u64)));
																		v370 = (((v369 as u64)) as *const u32).read_unaligned();
																		(((v369 as u64)) as *mut u32).write_unaligned(v366);
																		v372 = v366.wrapping_add(v370);
																		if v119 {
																			v385 = v365.wrapping_add(1u32);
																			if v119 {
																				if ((v385 < v219)) {
																					(v365, v366) = (v385, v372);
																					continue 'l102;
																				} else {
																					v374 = v372;
																					break 'b94;
																				}
																			} else {
																				v374 = v372;
																				break 'b94;
																			}
																		} else {
																			v374 = v372;
																			break 'b94;
																		}
																	}
																} else {
																	v374 = 0u32;
																	break 'b94;
																}
															} else {
																v374 = 0u32;
																break 'b94;
															}
														}
														(((v41.wrapping_add((((v219 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v374);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v349 = fla(cx.fp as u64 + 94976, 8);
												v353 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v218, 4);
												v354 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v353, v354), v215), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v358 = fla(cx.fp as u64 + 94980, 8);
												v362 = (((v41.wrapping_add((((v219 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v362 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b91;
											}
										}
										v315 = fla(cx.fp as u64 + 94976, 8);
										v316 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v267 = fla(cx.fp as u64 + 96256, 8);
							v268 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v8, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v8, 8);
							v271 = any(&v208);
							if v271 {
								v393 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words2(v211); stj_u32(v208, add_r(splat(v205 as u32), v393), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v398 = fla(cx.fp as u64 + 92164, 8);
						v399 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v400 = (((cx.fp as u64 + 92164).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v401 = v205.wrapping_add(v400);
						v402 = v204.wrapping_add(v89);
						if ((v402 < v201)) {
							(v204, v205) = (v402, v401);
							continue 'l31;
						} else {
							v222 = v401;
							break 'b32;
						}
					}
				} else {
					v222 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v223 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v224 = (((cx.fp as u64 + 85504).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v225 = fla(cx.fp as u64 + 85536, 64);
				v226 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
				v227 = (((cx.fp as u64 + 85536).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v228 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v229 = (((cx.fp as u64 + 85516).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v229)) {
					(v407, v408) = (0u32, 0u32);
					'l39: loop {
						'b67: {
							v409 = add_r(splat(v407 as u32), v88);
							v411 = clt_r(v409, splat(v229 as u32));
							v412 = bic_r(v8, v411);
							v414 = add_r(splat(v227 as u32), mul_r(splat(4u32 as u32), v409));
							v416 = add64(splat64(v224 as u64), cat_w(v414, R([vdupq_n_u32(0); 2])));
							v417 = ld_u32(base_on(&v411, 0u64.wrapping_add((v224 as u64))), ix_on(v411, v414), 1);
							v418 = bsl_r(v412, splat(0u32 as u32), v417);
							v419 = fla(cx.fp as u64 + 92160, 8);
							v420 = and_r(v88, splat(7));
							v421 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-3))));
							v422 = v89.checked_div(8u32).unwrap_or(0);
							if ((v422 <= 1u32)) {
								v433 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
								(v438, v439) = (v418, 1u32);
								'l52: loop {
									v440 = { let v = words2(v438); let l = words2(splat(v439 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v441 = iota(cx.lid0 % 32);
									v443 = cge_r(v441, splat(v439 as u32));
									v444 = bic_r(v8, v443);
									v445 = bsl_r(v444, v438, v440);
									v447 = cge_r(v420, splat(v439 as u32));
									v449 = bsl_r(v447, add_r(v438, v445), v438);
									v450 = v439.wrapping_shl(1u32 as u32);
									if ((v450 < 8u32)) {
										(v438, v439) = (v449, v450);
										continue 'l52;
									} else {
										v454 = { let v = words2(v449); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v454; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
										v456 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v449, v418), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v459 = fla(cx.fp as u64 + 94980, 8);
										v460 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
										v461 = (((cx.fp as u64 + 95232).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v461 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v463 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										break 'b67;
									}
								}
							} else {
								v436 = fla(cx.fp as u64 + 95232, 4);
								(v472, v473) = (v418, 1u32);
								'l53: loop {
									v474 = { let v = words2(v472); let l = words2(splat(v473 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v475 = iota(cx.lid0 % 32);
									v477 = cge_r(v475, splat(v473 as u32));
									v478 = bic_r(v8, v477);
									v479 = bsl_r(v478, v472, v474);
									v481 = cge_r(v420, splat(v473 as u32));
									v483 = bsl_r(v481, add_r(v472, v479), v472);
									v484 = v473.wrapping_shl(1u32 as u32);
									if ((v484 < 8u32)) {
										(v472, v473) = (v483, v484);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<2> = v483; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
											v490 = ceq_r(v420, splat(7u32 as u32));
											v491 = any(&v490);
											if v491 {
												v495 = add64(splat64(v41 as u64), mul64(cat_w(v421, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v496 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(v421); stj_u32(v490, v496, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b112: {
											if ((v422 <= 8u32)) {
												v504 = clt_r(v420, splat(v422 as u32));
												v505 = bic_r(v8, v504);
												v509 = ld_u32(base_on(&v504, 0u64.wrapping_add((v41 as u64))), ix_on(v504, v420), 4);
												v510 = bsl_r(v505, splat(0u32 as u32), v509);
												(v518, v519) = (v510, 1u32);
												'l97: loop {
													v520 = { let v = words2(v518); let l = words2(splat(v519 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v522 = cge_r(v475, splat(v519 as u32));
													v523 = bic_r(v8, v522);
													v524 = bsl_r(v523, v518, v520);
													v526 = cge_r(v420, splat(v519 as u32));
													v528 = bsl_r(v526, add_r(v518, v524), v518);
													v529 = v519.wrapping_shl(1u32 as u32);
													if ((v529 < 8u32)) {
														(v518, v519) = (v528, v529);
														continue 'l97;
													} else {
														v533 = fla(cx.fp as u64 + 94976, 8);
														v534 = sub_r(v528, v510);
														v536 = { let v = words2(v534); let l = words2(and_r(v421, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v537 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v536, v537), v418), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v541 = fla(cx.fp as u64 + 94980, 8);
														v542 = { let v = words2(v528); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v542, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b112;
													}
												}
											} else {
												'b107: {
													if v119 {
														'b115: {
															if v119 {
																if ((0u32 < v422)) {
																	(v564, v565) = (0u32, 0u32);
																	'l119: loop {
																		v568 = v41.wrapping_add((((v564 as u64)).wrapping_mul(4u64)));
																		v569 = (((v568 as u64)) as *const u32).read_unaligned();
																		(((v568 as u64)) as *mut u32).write_unaligned(v565);
																		v571 = v565.wrapping_add(v569);
																		if v119 {
																			v584 = v564.wrapping_add(1u32);
																			if v119 {
																				if ((v584 < v422)) {
																					(v564, v565) = (v584, v571);
																					continue 'l119;
																				} else {
																					v573 = v571;
																					break 'b115;
																				}
																			} else {
																				v573 = v571;
																				break 'b115;
																			}
																		} else {
																			v573 = v571;
																			break 'b115;
																		}
																	}
																} else {
																	v573 = 0u32;
																	break 'b115;
																}
															} else {
																v573 = 0u32;
																break 'b115;
															}
														}
														(((v41.wrapping_add((((v422 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v573);
														break 'b107;
													} else {
														break 'b107;
													}
												}
												v548 = fla(cx.fp as u64 + 94976, 8);
												v552 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v421, 4);
												v553 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v552, v553), v418), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v557 = fla(cx.fp as u64 + 94980, 8);
												v561 = (((v41.wrapping_add((((v422 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v561 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b112;
											}
										}
										v514 = fla(cx.fp as u64 + 94976, 8);
										v515 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v466 = fla(cx.fp as u64 + 96256, 8);
							v467 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v8, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v8, 8);
							v470 = any(&v411);
							if v470 {
								v592 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words2(v414); stj_u32(v411, add_r(splat(v408 as u32), v592), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v597 = fla(cx.fp as u64 + 92164, 8);
						v598 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v599 = (((cx.fp as u64 + 92164).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v600 = v408.wrapping_add(v599);
						v601 = v407.wrapping_add(v89);
						if ((v601 < v229)) {
							(v407, v408) = (v601, v600);
							continue 'l39;
						} else {
							v425 = v600;
							break 'b40;
						}
					}
				} else {
					v425 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v426 = cne_r(v88, splat(0u32 as u32));
				v427 = v426;
				v428 = bic_r(v8, v427);
				v429 = any(&v428);
				if v429 {
					v606 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v607 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					v608 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
					v609 = (((cx.fp as u64 + 85532).wrapping_add(first(&v428) as u64 * 64)) as *const u32).read_unaligned();
					v610 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v611 = (((cx.fp as u64 + 85516).wrapping_add(first(&v428) as u64 * 64)) as *const u32).read_unaligned();
					(((v607.wrapping_add(((v609.wrapping_add(4u32.wrapping_mul(v611)) as u64))) as u64)) as *mut u32).write_unaligned(v222);
					v617 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v618 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					v619 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
					v620 = (((cx.fp as u64 + 85536).wrapping_add(first(&v428) as u64 * 64)) as *const u32).read_unaligned();
					v621 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v622 = (((cx.fp as u64 + 85516).wrapping_add(first(&v428) as u64 * 64)) as *const u32).read_unaligned();
					(((v618.wrapping_add(((v620.wrapping_add(4u32.wrapping_mul(v622)) as u64))) as u64)) as *mut u32).write_unaligned(v425);
					v628 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v629 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					(((v629.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v222);
					v632 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v633 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					(((v633.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v425);
					v636 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v637 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					v638 = fla(cx.fp as u64 + 85552, 64);
					v639 = ld_u32(((cx.fp as u64 + 85552)) as *const u8, iota(0), 64);
					v640 = (((cx.fp as u64 + 85552).wrapping_add(first(&v428) as u64 * 64)) as *const u32).read_unaligned();
					(((v637.wrapping_add(((v640.wrapping_add(4u32.wrapping_mul(v222)) as u64))) as u64)) as *mut u32).write_unaligned(v425);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v429 {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v428, 64);
					v650 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v651 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					v653 = (((v651.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v655 = bsl_r(v428, splat(if ((v653 != 0u32)) { u32::MAX } else { 0 }), v426);
					v658 = v655;
					break 'b70;
				} else {
					v658 = v426;
					break 'b70;
				}
			}
			v659 = v658;
			v660 = bic_r(v8, v659);
			v661 = any(&v660);
			if v661 {
				v663 = fla(cx.fp as u64 + 29376, 216);
				v664 = ld_u64(((cx.fp as u64 + 29376)) as *const u8, iota(0), 216);
				v665 = (((cx.fp as u64 + 29376).wrapping_add(first(&v660) as u64 * 216)) as *const u64).read_unaligned();
				v667 = (((v104.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v668 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v90, v667);
				v670 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v672 = i7cd0d5145186c426(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v665, v668, v670, v191.wrapping_add(432u64));
				if ((!v672)) {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v660, 64);
					v677 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v678 = (((cx.fp as u64 + 85504).wrapping_add(first(&v660) as u64 * 64)) as *const u64).read_unaligned();
					{ let a = [(v678.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); let b = bits(&v660); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					return;
				} else {
					if v661 {
						'b116: {
							v683 = fla(cx.fp as u64 + 47360, 104);
							v685 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v686 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v90, v685);
							cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v660, 64);
							v688 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
							v689 = (((cx.fp as u64 + 85504).wrapping_add(first(&v660) as u64 * 64)) as *const u64).read_unaligned();
							v691 = (((v689.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v692 = fla(cx.fp as u64 + 50688, 104);
							v694 = splat(if ((v686 == v686)) { u32::MAX } else { 0 });
							v695 = bic_r(v660, v694);
							v696 = (l64(v162)[first(&v660)] as u64);
							v698 = eq64(v162, splat64(v696 as u64));
							v699 = bic_r(v660, v698);
							v700 = orr_r(v695, v699);
							v701 = any(&v700);
							if v701 {
								ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, splat64(v686 as u64), v162, splat(v691 as u32));
								v705 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v660, 104);
								break 'b116;
							} else {
								ib3cf90b7ab0e3e3d(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v686, v696, v691);
								v709 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v660, 104);
								break 'b116;
							}
						}
						'b126: {
							cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v660, 104);
							i2578f472ba3d570d(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v162, v168, v191, v683, 3u32, v115);
							v714 = v115.wrapping_add(360u64);
							v715 = (((v714 as u64)) as *const u32).read_unaligned();
							v716 = (v715 != 0u32);
							if v716 {
								v724 = splat(if v716 { u32::MAX } else { 0 });
								break 'b126;
							} else {
								v720 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v722 = bsl_r(v660, splat(if ((v720 != 0u32)) { u32::MAX } else { 0 }), splat(if v716 { u32::MAX } else { 0 }));
								v724 = v722;
								break 'b126;
							}
						}
						'b135: {
							v726 = (words2(and_r(v724, splat(1)))[first(&v660)] as i32);
							if ((!((v726 != 0)))) {
								'b136: {
									v730 = fla(cx.fp as u64 + 54016, 480);
									v731 = any(&v699);
									if v731 {
										id224198eafefe7b2(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v162, splat64(v191 as u64));
										v738 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v660, 480);
										break 'b136;
									} else {
										ic1a03c0c5938e735(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v696, v191);
										v742 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v660, 480);
										break 'b136;
									}
								}
								i9b158693edd86de6(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v191, v730, v115);
								break 'b135;
							} else {
								break 'b135;
							}
						}
						'b139: {
							v734 = (((v714 as u64)) as *const u32).read_unaligned();
							v735 = (v734 != 0u32);
							if v735 {
								v753 = splat(if v735 { u32::MAX } else { 0 });
								break 'b139;
							} else {
								v749 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v751 = bsl_r(v660, splat(if ((v749 != 0u32)) { u32::MAX } else { 0 }), splat(if v735 { u32::MAX } else { 0 }));
								v753 = v751;
								break 'b139;
							}
						}
						v755 = (words2(and_r(v753, splat(1)))[first(&v660)] as i32);
						if ((!((v755 != 0)))) {
							'b144: {
								v759 = fla(cx.fp as u64 + 69376, 480);
								v760 = any(&v699);
								if v760 {
									id224198eafefe7b2(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v162, splat64(v191 as u64));
									v764 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v660, 480);
									break 'b144;
								} else {
									ic1a03c0c5938e735(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v696, v191);
									v768 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v660, 480);
									break 'b144;
								}
							}
							i51644e7000f732ef(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v162, v191, v759, v115);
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

/// `consolidate_encsum_items_n`, called.
pub(super) unsafe fn i2df56b921ede8eda(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25600, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28928, 104);
		v50 = splat(if ((v42 == v42)) { u32::MAX } else { 0 });
		v51 = bic_r(v3, v50);
		v52 = (l64(v10)[first(&v3)] as u64);
		v54 = eq64(v10, splat64(v52 as u64));
		v55 = bic_r(v3, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v42 as u64), v10, v47);
			v60 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			i897e1a8cd2db1416(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v42, v52, v47);
			v64 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v3, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
	v69 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v71 = lda_u32(add64(v69, splat64(8u64 as u64)), v3);
	v73 = cne_r(v71, splat(0u32 as u32));
	v74 = bic_r(v3, v73);
	v75 = fla(cx.fp as u64 + 25700, 104);
	v76 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
	v77 = fla(cx.fp as u64 + 25696, 104);
	v78 = ld_u32(((cx.fp as u64 + 25696)) as *const u8, iota(0), 104);
	return bsl_r(v74, mul_r(mul_r(v76, v78), splat(6u32 as u32)), splat(0u32 as u32));
}

/// `sk_add`, called.
pub(super) unsafe fn i2df9200204e99dda(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v95: R<2>;
	let mut v100: i64;
	let mut v102: u64;
	let mut v105: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v117: i64;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: u64;
	let mut v120: u32;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v122: u64;
	let mut v131: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v230: bool;
	let mut v139: u32;
	let mut v232: i64;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: i64;
	let mut v179: u32;
	let mut v235: u32;
	let mut v255: bool;
	let mut v158: u64;
	let mut v159: i64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v184: u8;
	let mut v187: u64;
	let mut v237: u64;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v163: i64;
	let mut v164: i64;
	let mut v195: u32;
	let mut v245: u32;
	let mut v264: u64;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v169: u32;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v172: u64;
	let mut v173: u64;
	let mut v287: i64;
	let mut v290: i64;
	let mut v291: u64;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v311: R<2>;
	let mut v295: bool;
	let mut v306: R<2>;
	let mut v298: i64;
	let mut v300: R<4>;
	let mut v301: u64;
	let mut v316: i64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u64;
	let mut v323: u64;
	let mut v324: u8;
	let mut v327: u64;
	let mut v335: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v11, 0u64, 0u32, v37);
		v40 = v38;
		v42 = lo::<2, 4>(shr64(v40, (56u64 as u32) % 64));
		v44 = orr_r(shl64(v40, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v46, v47, v48) = (v11, v44, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v49 = any(&v46);
				if v49 {
					v64 = eq64(and_r(v47, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v65 = and_r(v46, v64);
					v66 = any(&v65);
					if v66 {
						v70 = bsl_w(v65, shl64(v47, (1u64 as u32) % 64), v47);
						v72 = bsl_r(v65, add_r(v48, splat(1u32 as u32)), v48);
						(v46, v47, v48) = (v65, v70, v72);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v51 = add_r(v48, splat(1u32 as u32));
				v52 = a0.wrapping_add(80u64);
				v54 = add64(splat64(v52 as u64), cat_w(v42, R([vdupq_n_u32(0); 2])));
				v55 = ld_u8((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v11, v42), 1);
				v58 = cgt_r(v51, v55);
				v59 = and_r(v11, v58);
				v60 = any(&v59);
				if v60 {
					{ let i = words2(v42); stj_u8(v59, and_r(v51, splat(0xff)), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v79 = a0.wrapping_add(8u64);
				v80 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v80 == 3u64)) {
					v83 = a0.wrapping_add(51536u64);
					v84 = mul_r(v42, splat(32u32 as u32));
					v86 = clt_r(v51, splat(32u32 as u32));
					v87 = bic_r(v11, v86);
					v90 = sub_r(add_r(v84, bsl_r(v87, splat(32u32 as u32), v51)), splat(1u32 as u32));
					v93 = add64(splat64(v83 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v94 = (a2 as u32);
					v95 = ld_u32((0u64.wrapping_add((v83 as u64))) as *const u8, ix_on(v11, v90), 4);
					{ let i = words2(v90); stj_u32(v11, add_r(v95, splat(v94 as u32)), |j| ((0u64.wrapping_add((v83 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v100 = (a2 as i64);
			i6138a34b74782fe1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, v38, v100);
			v102 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v102.wrapping_add(a2));
			v105 = (((v79 as u64)) as *const u64).read_unaligned();
			if ((v105 == 2u64)) {
				v108 = i6432b12b48cb3c8a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
				v109 = v108;
				v110 = and_r(v11, v109);
				v111 = bic_r(v11, v110);
				v112 = any(&v111);
				if v112 {
					'b28: {
						v117 = (a0 as i64);
						if v112 {
							v120 = 0u32;
							'l27: loop {
								v122 = ((v117 as u64)).wrapping_add(51536u64);
								(((v122.wrapping_add((((v120 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v112 {
									v131 = v120.wrapping_add(1u32);
									if v112 {
										if ((v131 < 8192u32)) {
											v120 = v131;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					'b42: {
						if v112 {
							v150 = a0.wrapping_add(48u64);
							v151 = (((v150 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v151)) {
								v139 = 0u32;
								'l47: loop {
									'b62: {
										v140 = a0.wrapping_add(18768u64);
										v143 = v140.wrapping_add((((v139 as u64)).wrapping_mul(16u64)));
										v144 = v143.wrapping_add(0u64);
										v145 = (((v144 as u64)) as *const i64).read_unaligned();
										if ((v145 != (-1i64 as i64))) {
											v158 = v143.wrapping_add(8u64);
											v159 = (((v158 as u64)) as *const i64).read_unaligned();
											if ((v159 > (0i64 as i64))) {
												v163 = (((v144 as u64)) as *const i64).read_unaligned();
												v164 = (((v158 as u64)) as *const i64).read_unaligned();
												ifc8785e48fa36c0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, v163, ((v164 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v112 {
										v169 = v139.wrapping_add(1u32);
										if v112 {
											v172 = (v169 as u64);
											v173 = (((v150 as u64)) as *const u64).read_unaligned();
											if ((v172 < v173)) {
												v139 = v169;
												continue 'l47;
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
					'b56: {
						i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, a1, a2);
						if v112 {
							v179 = 0u32;
							'l55: loop {
								v180 = (v117 as u64);
								v181 = v180.wrapping_add(80u64);
								v183 = v181.wrapping_add(((v179 as u64)));
								v184 = i041c17b529e77a40(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v111, v180, v179);
								(((v183 as u64)) as *mut u8).write_unaligned(v184);
								if v112 {
									v195 = v179.wrapping_add(1u32);
									if v112 {
										if ((v195 < 256u32)) {
											v179 = v195;
											continue 'l55;
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
						} else {
							break 'b56;
						}
					}
					v187 = (v117 as u64);
					(((v187.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
					(((v187.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v114 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v114 == 1u64)) {
					v203 = i9a29af91e538d2d5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
					v204 = v203;
					v205 = and_r(v11, v204);
					v206 = bic_r(v11, v205);
					v207 = any(&v206);
					if v207 {
						'b37: {
							v212 = ge64s(a1, splat64((0i64 as i64) as u64));
							v214 = and_r(v212, lt64(v37, splat64(4294967296u64 as u64)));
							v215 = v214;
							v216 = and_r(v206, v215);
							v218 = (((base_on(&v216, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v221 = and_r(v214, splat(if ((v218 < 1024u64)) { u32::MAX } else { 0 }));
							v222 = and_r(v206, v221);
							v223 = bic_r(v206, v221);
							v224 = any(&v222);
							if v224 {
								i963fe1ad0335c370(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v222, a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v230 = any(&v223);
							if v230 {
								v232 = (a0 as i64);
								if v230 {
									v235 = 0u32;
									'l57: loop {
										v237 = ((v232 as u64)).wrapping_add(51536u64);
										(((v237.wrapping_add((((v235 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v230 {
											v245 = v235.wrapping_add(1u32);
											if v230 {
												if ((v245 < 8192u32)) {
													v235 = v245;
													continue 'l57;
												} else {
													(v253, v254) = (v206, splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v253, v254) = (v206, splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v253, v254) = (v206, splat(0u32 as u32));
											break 'b52;
										}
									}
								} else {
									(v253, v254) = (v206, splat(0u32 as u32));
									break 'b52;
								}
							} else {
								(v253, v254) = (v206, splat(0u32 as u32));
								break 'b52;
							}
						}
						'l52: loop {
							'b69: {
								v255 = any(&v253);
								if v255 {
									v259 = clt_r(v254, splat(4096u32 as u32));
									v260 = and_r(v253, v259);
									v261 = any(&v260);
									if v261 {
										'b88: {
											v264 = a0.wrapping_add(2384u64);
											v268 = ld_u32((0u64.wrapping_add((v264 as u64))) as *const u8, ix_on(v260, v254), 4);
											v269 = cat_w(v268, R([vdupq_n_u32(0); 2]));
											v271 = eq64(v269, splat64(0u64 as u64));
											v272 = and_r(v260, v271);
											v273 = bic_r(v260, v272);
											v274 = bic_r(v273, v205);
											v275 = any(&v274);
											if v275 {
												'b93: {
													v278 = and_r(v274, v221);
													v279 = bic_r(v274, v221);
													v280 = any(&v278);
													if v280 {
														v287 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														v290 = (l64(add64(splat64(v287 as u64), cat_w(v254, R([vdupq_n_u32(0); 2]))))[first(&v278)] as i64);
														v291 = (l64(v269)[first(&v278)] as u64);
														i309b47aa37c9c40e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v278, a0, v290, v291);
														break 'b93;
													} else {
														break 'b93;
													}
												}
												v295 = any(&v279);
												if v295 {
													v298 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													v300 = add64(splat64(v298 as u64), cat_w(v254, R([vdupq_n_u32(0); 2])));
													v301 = (l64(v269)[first(&v279)] as u64);
													i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v279, a0, v300, v301);
													break 'b88;
												} else {
													break 'b88;
												}
											} else {
												break 'b88;
											}
										}
										v283 = bic_r(v260, v205);
										v284 = any(&v283);
										if v284 {
											v306 = bsl_r(v283, add_r(v254, splat(1u32 as u32)), v254);
											(v253, v254) = (v283, v306);
											continue 'l52;
										} else {
											break 'b69;
										}
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							if v207 {
								'b96: {
									if v224 {
										v311 = i6432b12b48cb3c8a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v222, a0, a1, a2);
										break 'b96;
									} else {
										break 'b96;
									}
								}
								if v230 {
									'b104: {
										i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v223, a0, a1, a2);
										v316 = (a0 as i64);
										if v230 {
											v319 = 0u32;
											'l103: loop {
												v320 = (v316 as u64);
												v321 = v320.wrapping_add(80u64);
												v323 = v321.wrapping_add(((v319 as u64)));
												v324 = i041c17b529e77a40(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v223, v320, v319);
												(((v323 as u64)) as *mut u8).write_unaligned(v324);
												if v230 {
													v335 = v319.wrapping_add(1u32);
													if v230 {
														if ((v335 < 256u32)) {
															v319 = v335;
															continue 'l103;
														} else {
															break 'b104;
														}
													} else {
														break 'b104;
													}
												} else {
													break 'b104;
												}
											}
										} else {
											break 'b104;
										}
									}
									v327 = (v316 as u64);
									(((v327.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
									(((v327.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
					v209 = (((v79 as u64)) as *const u64).read_unaligned();
					if ((v209 == 0u64)) {
						v343 = i532cca096e2956d4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, v100);
						v345 = ceq_r(v343, R([vdupq_n_u32(0); 2]));
						v346 = and_r(v11, v345);
						v347 = any(&v346);
						if v347 {
							i77344c7c61ea17d0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v346, a0, a1, a2);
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
	}
}

/// `consolidate_encwords_inner`, called.
pub(super) unsafe fn i2e0f9d8929f2b9f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<4>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: R<4>;
	let mut v187: R<4>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73728);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 216);
				v107 = fla(cx.fp as u64 + 26880, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 76800, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v94, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v94, 216);
				v112 = fla(cx.fp as u64 + 33792, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20180, 216);
				v117 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v118 = fla(cx.fp as u64 + 35840, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v94, 64);
				v134 = (((v113 as u64)) as *const u32).read_unaligned();
				v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v134);
				v136 = fla(cx.fp as u64 + 38144, 104);
				v138 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v138);
				v140 = fla(cx.fp as u64 + 56832, 64);
				cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v94, 64);
				v142 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v94);
				v145 = fla(cx.fp as u64 + 41472, 104);
				v147 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
				v148 = bic_r(v94, v147);
				v149 = (l64(v106)[first(&v94)] as u64);
				v151 = eq64(v106, splat64(v149 as u64));
				v152 = bic_r(v94, v151);
				v153 = orr_r(v148, v152);
				v154 = any(&v153);
				if v154 {
					ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v139 as u64), v106, v144);
					v157 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					i897e1a8cd2db1416(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v139, v149, v144);
					v161 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v94, 104);
				v165 = fla(cx.fp as u64 + 44800, 360);
				v166 = (l64(v112)[first(&v94)] as u64);
				v168 = eq64(v112, splat64(v166 as u64));
				v169 = bic_r(v94, v168);
				v170 = orr_r(v152, v169);
				v172 = splat(if ((v135 == v135)) { u32::MAX } else { 0 });
				v173 = bic_r(v94, v172);
				v174 = orr_r(v170, v173);
				v175 = (l64(v136)[first(&v94)] as u64);
				v177 = eq64(v136, splat64(v175 as u64));
				v178 = bic_r(v94, v177);
				v179 = orr_r(v174, v178);
				v180 = any(&v179);
				if v180 {
					i31a07c89d030b6c1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
					v183 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				} else {
					id6fb7d4026ccd2f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v149, v166, v135, v175);
					v187 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				}
			}
			i9f2b9e1272484c47(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v165, splat64(v135 as u64), v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_pcol`, called.
pub(super) unsafe fn i2e2bf1a5279966c6(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v31: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v76: u32;
	let mut v79: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(260u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v27 = v19.wrapping_add(((v17.wrapping_add(8u32) as u64)));
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v28)) {
					(v33, v34, v35, v36) = (v0, 0u32, v10, v5);
					'l6: loop {
						'b12: {
							v40 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v34))));
							v44 = (((base_on(&v33, (v19.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v47 = (((base_on(&v33, (v19.wrapping_add(((v40 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((v47 == 2u32)) {
								if ((((v44 & 255u32)) == v21)) {
									if ((((v44.wrapping_shr(16u32 as u32) & 255u32)) == a1)) {
										v66 = if any(&v33) { v34 } else { v35 };
										v67 = orr_r(v36, v33);
										(v70, v71) = (v67, v66);
										break 'b12;
									} else {
										(v70, v71) = (v36, v35);
										break 'b12;
									}
								} else {
									(v70, v71) = (v36, v35);
									break 'b12;
								}
							} else {
								(v70, v71) = (v36, v35);
								break 'b12;
							}
						}
						v72 = bic_r(v33, v70);
						v73 = any(&v72);
						if v73 {
							v76 = if any(&v72) { v34.wrapping_add(1u32) } else { v34 };
							if v73 {
								v79 = (((v27 as u64)) as *const u32).read_unaligned();
								if ((v76 < v79)) {
									(v33, v34, v35, v36) = (v72, v76, v71, v70);
									continue 'l6;
								} else {
									(v50, v51) = (v70, v71);
									break 'b7;
								}
							} else {
								(v50, v51) = (v70, v71);
								break 'b7;
							}
						} else {
							(v50, v51) = (v70, v71);
							break 'b7;
						}
					}
				} else {
					(v50, v51) = (v5, v10);
					break 'b7;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = if any(&v52) { 4294967295u32 } else { v51 };
			v31 = v53;
			break 'b3;
		}
	}
	return v31;
}

/// `phase_ranges`, called.
pub(super) unsafe fn i2ea165c41b789e71(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v3: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: i64;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v147: R<2>;
	v3 = k;
	v19 = (l64(a0)[first(&v3)] as u64);
	v21 = eq64(a0, splat64(v19 as u64));
	v22 = bic_r(v3, v21);
	v23 = (l64(a1)[first(&v3)] as u64);
	v25 = eq64(a1, splat64(v23 as u64));
	v26 = bic_r(v3, v25);
	v27 = orr_r(v22, v26);
	v28 = (l64(a2)[first(&v3)] as u64);
	v30 = eq64(a2, splat64(v28 as u64));
	v31 = bic_r(v3, v30);
	v32 = orr_r(v27, v31);
	v33 = any(&v32);
	if v33 {
		v35 = fla(cx.fp as u64 + 3584, 288);
		cpy(at((cx.fp as u64 + 3584), iota(0), 288), l64(a2), &v3, 288);
		(v40, v41, v42, v43) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v44 = any(&v40);
				if v44 {
					v55 = add64(v35, splat64(12u64 as u64));
					v57 = mul64(cat_w(v42, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v58 = add64(v55, v57);
					v59 = lda_u32(v58, v40);
					v61 = cge_r(v41, v59);
					v62 = and_r(v40, v61);
					v63 = any(&v62);
					if v63 {
						v66 = lda_u32(v58, v62);
						v69 = lda_u32(add64(add64(v35, splat64(24u64 as u64)), v57), v62);
						v72 = bsl_r(v62, add_r(v43, mul_r(v66, v69)), v43);
						v73 = lda_u32(v58, v62);
						v75 = bsl_r(v62, sub_r(v41, v73), v41);
						v77 = bsl_r(v62, add_r(v42, splat(1u32 as u32)), v42);
						(v40, v41, v42, v43) = (v62, v75, v77, v72);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v46 = add64(v35, splat64(24u64 as u64));
			v48 = mul64(cat_w(v42, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v49 = add64(v46, v48);
			v50 = lda_u32(v49, v3);
			v52 = add_r(v43, mul_r(v41, v50));
			v53 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			(v80, v81, v82, v83) = (v3, splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v53 as u64));
			'l9: loop {
				'b14: {
					v84 = any(&v80);
					if v84 {
						v111 = lda_u32(v49, v80);
						v113 = clt_r(v81, v111);
						v114 = and_r(v80, v113);
						v115 = any(&v114);
						if v115 {
							v118 = lda_u64(a1, v114);
							v119 = add64(a1, splat64(16u64 as u64));
							v120 = lda_u32(v119, v114);
							v122 = mul_r(splat(16u32 as u32), add_r(v52, v81));
							v126 = lda_u64(add64(v118, cat_w(add_r(v120, v122), R([vdupq_n_u32(0); 2]))), v114);
							v127 = lda_u64(a1, v114);
							v128 = lda_u32(v119, v114);
							v133 = lda_u64(add64(v127, cat_w(add_r(add_r(v128, v122), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v114);
							v135 = lt64s(v126, v82);
							v136 = bic_r(v114, v135);
							v138 = bsl_w(v114, bsl_w(v136, v82, v126), v82);
							v140 = lt64s(v83, v133);
							v141 = bic_r(v114, v140);
							v143 = bsl_w(v114, bsl_w(v141, v83, v133), v83);
							if v115 {
								v147 = bsl_r(v114, add_r(v81, splat(1u32 as u32)), v81);
								(v80, v81, v82, v83) = (v114, v147, v138, v143);
								continue 'l9;
							} else {
								(v86, v87) = (v138, v143);
								break 'b14;
							}
						} else {
							(v86, v87) = (v82, v83);
							break 'b14;
						}
					} else {
						(v86, v87) = (v82, v83);
						break 'b14;
					}
				}
				v89 = lda_u32(add64(v35, v48), v3);
				v90 = add_r(v89, splat(120u32 as u32));
				v93 = cat_w(and_r(v90, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
				v96 = lda_u32(add64(a0, cat_w(v90, R([vdupq_n_u32(0); 2]))), v3);
				v100 = lo::<2, 4>(add64(v93, mul64(sx64(v96), splat64((8i64 as i64) as u64))));
				v102 = add_r(v100, mul_r(splat(16u32 as u32), v41));
				sta_u64(add64(a0, cat_w(v102, R([vdupq_n_u32(0); 2]))), v3, v86);
				sta_u64(add64(a0, cat_w(add_r(v102, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3, v87);
				return ;
			}
		}
	} else {
		i97fc0c4bbd4c131a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v19, v23, v28, a3);
		return ;
	}
}

/// `seq_b`, called.
pub(super) unsafe fn i2ef7820237cd75a6(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) {
	let mut v0: R<2>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v54: u32;
	let mut v57: u64;
	let mut v65: u64;
	let mut v67: u64;
	'b3: {
		v0 = k;
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		v28 = (cx.fp as u64 + 3840);
		if ((a2 == 0u32)) {
			v33 = 3u32;
			break 'b3;
		} else {
			v33 = 4u32;
			break 'b3;
		}
	}
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v35 = (cx.fp as u64 + 3844);
	(((v35 as u64)) as *mut u32).write_unaligned(a1);
	v37 = (cx.fp as u64 + 3848);
	(((v37 as u64)) as *mut u32).write_unaligned(a2);
	v39 = (cx.fp as u64 + 3852);
	(((v39 as u64)) as *mut u32).write_unaligned(a1);
	v41 = (cx.fp as u64 + 3856);
	(((v41 as u64)) as *mut u32).write_unaligned(0u32);
	v43 = (cx.fp as u64 + 3860);
	v54 = (((v17.wrapping_add(((v21.wrapping_add(v19.wrapping_add(a1).wrapping_mul(v23).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v43 as u64)) as *mut u32).write_unaligned(v54.wrapping_add(a2));
	v57 = (cx.fp as u64 + 3864);
	(((v57 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(2u32.wrapping_mul(a1).wrapping_add(a2).wrapping_mul(v27).wrapping_add(0u32).wrapping_mul(64u32)));
	v65 = (cx.fp as u64 + 3868);
	(((v65 as u64)) as *mut u32).write_unaligned(64u32);
	v67 = (cx.fp as u64 + 5120);
	{ let f = [(v28 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v67 as u64) as *mut u8, 32); }
	return ;
}

/// `wv_find`, called.
pub(super) unsafe fn i2f66165bd645651d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v37: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	v1 = k;
	v17 = R([vdupq_n_u32(0); 2]);
	v21 = 0u32;
	v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
	v24 = v23.wrapping_sub(1u32);
	v25 = ibc0642b61602128c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
	v26 = and_r(v25, splat(v24 as u32));
	(v28, v29, v30, v31, v32) = (v1, splat(0u32 as u32), v26, splat(v21 as u32), v17);
	'l1: loop {
		'b6: {
			v33 = any(&v28);
			if v33 {
				v41 = cle_r(v29, splat(v24 as u32));
				v42 = and_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
						v52 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v42, v49), 1);
						v54 = ceq_r(v52, splat(0u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v31);
						v57 = orr_r(v32, v55);
						v58 = bic_r(v42, v57);
						v59 = any(&v58);
						if v59 {
							v63 = ib61f34b8f50c893c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v58, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a8, a9, a10, sub_r(v52, splat(1u32 as u32)), a11, a12);
							v64 = v63;
							v65 = and_r(v58, v64);
							v66 = bsl_r(v65, v30, v56);
							v67 = orr_r(v57, v65);
							v68 = bic_r(v58, v67);
							v71 = bsl_r(v68, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
							(v74, v75, v76) = (v67, v71, v66);
							break 'b9;
						} else {
							(v74, v75, v76) = (v57, v30, v56);
							break 'b9;
						}
					}
					v77 = bic_r(v42, v74);
					v78 = any(&v77);
					if v78 {
						v81 = bsl_r(v77, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31, v32) = (v77, v81, v75, v76, v74);
						continue 'l1;
					} else {
						(v35, v36) = (v74, v76);
						break 'b6;
					}
				} else {
					(v35, v36) = (v32, v31);
					break 'b6;
				}
			} else {
				(v35, v36) = (v32, v31);
				break 'b6;
			}
		}
		v37 = bic_r(v1, v35);
		return bsl_r(v37, splat(4294967295u32 as u32), v36);
	}
}

/// `due_to_merge`, called.
pub(super) unsafe fn i2f9963417ddea0f4(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	(v12, v13, v14, v15, v16) = (v2, splat(a1 as u32), splat(a2 as u32), v7, splat(1u32 as u32));
	'l1: loop {
		v17 = any(&v12);
		if v17 {
			v20 = cne_r(v13, splat(4294967295u32 as u32));
			v21 = and_r(v12, v20);
			v22 = any(&v21);
			if v22 {
				v25 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v21, a0, v13);
				v27 = lda_u32(add64(v25, splat64(360u64 as u64)), v21);
				v29 = lda_u32(add64(v25, splat64(364u64 as u64)), v21);
				v30 = add_r(v27, v29);
				v33 = cle_r(v14, R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-1)))));
				v34 = and_r(v21, v33);
				v35 = orr_r(v15, v34);
				v36 = bic_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					v41 = bsl_r(v36, add_r(v14, v30), v14);
					v43 = bsl_r(v36, add_r(v16, splat(1u32 as u32)), v16);
					v44 = fla(cx.fp as u64 + 7424, 80);
					i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v36, a0, v13);
					v46 = fla(cx.fp as u64 + 19456, 80);
					cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 19456), iota(0), 80), &v36, 80);
					v49 = ld_u32(((cx.fp as u64 + 7424).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v50 = bsl_r(v36, v49, v13);
					(v12, v13, v14, v15, v16) = (v36, v50, v41, v35, v43);
					continue 'l1;
				} else {
					(v12, v13, v14, v15, v16) = (v36, v13, v14, v35, v16);
					continue 'l1;
				}
			} else {
				return v16;
			}
		} else {
			return v16;
		}
	}
}

/// `wv_xval`, called.
pub(super) unsafe fn i2fa66f30d4d9f0ec(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v11: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v1, a1), 1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add_r(a1, splat(4u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v17, v21), 1);
			v25 = ibb8a0960b8fde5c6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, v24);
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v29 = any(&v18);
		if v29 {
			v31 = add_r(a1, splat(8u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v31), 1);
			v35 = cat_w(v34, R([vdupq_n_u32(0); 2]));
			v36 = add_r(a1, splat(12u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v36), 1);
			v44 = bsl_w(v18, orr_r(v35, shl64(cat_w(v39, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v28);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v28;
			break 'b6;
		}
	}
	return v47;
}

/// `enc_sample_wraps`, called.
pub(super) unsafe fn i2fb6bf03f1588d20(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v34: R<2>;
	let mut v43: u32;
	let mut v84: u32;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v71: u32;
	let mut v74: u32;
	let mut v79: u32;
	'b4: {
		v2 = k;
		v15 = a0.wrapping_add(248u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v19, v20) = (0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v21 = v19.checked_div(128u32).unwrap_or(0);
					v22 = any(&v2);
					if v22 {
						'b10: {
							v36 = v21.wrapping_mul(128u32);
							v37 = v19.wrapping_add(256u32);
							v38 = (v37 < a2);
							if v38 {
								v43 = v37;
								break 'b10;
							} else {
								v43 = a2;
								break 'b10;
							}
						}
						if ((v36 < v43)) {
							(v28, v29) = (v20, v21);
							'l17: loop {
								'b22: {
									v30 = v28;
									v31 = bic_r(v2, v30);
									v32 = any(&v31);
									if v32 {
										v48 = fla(cx.fp as u64 + 13312, 104);
										cpy(at((cx.fp as u64 + 13312), iota(0), 104), [(v15 as u64); 8], &v31, 104);
										v50 = fla(cx.fp as u64 + 13348, 104);
										v51 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 104);
										v52 = fla(cx.fp as u64 + 13400, 104);
										v53 = ld_u32(((cx.fp as u64 + 13400)) as *const u8, iota(0), 104);
										v60 = add_r(add_r(v51, mul_r(add_r(mul_r(add_r(mul_r(splat(a1 as u32), v53), splat(v29 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(56u32 as u32));
										v63 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v31, v60), 1);
										v66 = bsl_r(v31, cne_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32)), v28);
										v69 = v66;
										break 'b22;
									} else {
										v69 = v28;
										break 'b22;
									}
								}
								if v22 {
									v71 = v29.wrapping_add(1u32);
									if v22 {
										'b29: {
											v74 = v71.wrapping_mul(128u32);
											if v38 {
												v79 = v37;
												break 'b29;
											} else {
												v79 = a2;
												break 'b29;
											}
										}
										if ((v74 < v79)) {
											(v28, v29) = (v69, v71);
											continue 'l17;
										} else {
											v34 = v69;
											break 'b9;
										}
									} else {
										v34 = v69;
										break 'b9;
									}
								} else {
									v34 = v69;
									break 'b9;
								}
							}
						} else {
							v34 = v20;
							break 'b9;
						}
					} else {
						v34 = v20;
						break 'b9;
					}
				}
				if v22 {
					v84 = v19.wrapping_add(2048u32);
					if v22 {
						if ((v84 < a2)) {
							(v19, v20) = (v84, v34);
							continue 'l3;
						} else {
							v24 = v34;
							break 'b4;
						}
					} else {
						v24 = v34;
						break 'b4;
					}
				} else {
					v24 = v34;
					break 'b4;
				}
			}
		} else {
			v24 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v24;
}

/// `wave_gate_pick_items_inner`, called.
pub(super) unsafe fn i2fb83a6fb8ffb306(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = ia9917a057190341f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ord_a1`, called.
pub(super) unsafe fn i2fe6239bf706e4e7(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v26: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v28: R<2>;
	let mut v48: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v52: R<4>;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(v24, cat_w(v17, R([vdupq_n_u32(0); 2])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v52 = bsl_w(v43, mul64(v24, splat64(16u64 as u64)), v24);
								(v23, v24, v25) = (v43, v52, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(132u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(120u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = i2dc64096a539a990(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `clif_tape_number`, called.
pub(super) unsafe fn i2fe6e2c4ba92859e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i2927dd5890028ae5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ie28e4d9d9bdc1888(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `consolidate_encplan_inner`, called.
pub(super) unsafe fn i2fed3057b297be2f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<4>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: R<4>;
	let mut v187: R<4>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73728);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 216);
				v107 = fla(cx.fp as u64 + 26880, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 76800, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v94, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v94, 216);
				v112 = fla(cx.fp as u64 + 33792, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20180, 216);
				v117 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v118 = fla(cx.fp as u64 + 35840, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v94, 64);
				v134 = (((v113 as u64)) as *const u32).read_unaligned();
				v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v134);
				v136 = fla(cx.fp as u64 + 38144, 104);
				v138 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v138);
				v140 = fla(cx.fp as u64 + 56832, 64);
				cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v94, 64);
				v142 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v94);
				v145 = fla(cx.fp as u64 + 41472, 104);
				v147 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
				v148 = bic_r(v94, v147);
				v149 = (l64(v106)[first(&v94)] as u64);
				v151 = eq64(v106, splat64(v149 as u64));
				v152 = bic_r(v94, v151);
				v153 = orr_r(v148, v152);
				v154 = any(&v153);
				if v154 {
					ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v139 as u64), v106, v144);
					v157 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					i897e1a8cd2db1416(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v139, v149, v144);
					v161 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v94, 104);
				v165 = fla(cx.fp as u64 + 44800, 360);
				v166 = (l64(v112)[first(&v94)] as u64);
				v168 = eq64(v112, splat64(v166 as u64));
				v169 = bic_r(v94, v168);
				v170 = orr_r(v152, v169);
				v172 = splat(if ((v135 == v135)) { u32::MAX } else { 0 });
				v173 = bic_r(v94, v172);
				v174 = orr_r(v170, v173);
				v175 = (l64(v136)[first(&v94)] as u64);
				v177 = eq64(v136, splat64(v175 as u64));
				v178 = bic_r(v94, v177);
				v179 = orr_r(v174, v178);
				v180 = any(&v179);
				if v180 {
					i31a07c89d030b6c1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
					v183 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				} else {
					id6fb7d4026ccd2f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v149, v166, v135, v175);
					v187 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				}
			}
			i54075a797732fb23(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v165, v135, v72);
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_pass_keep_items`'s chunk of every lane.
pub(super) unsafe fn i303a68a9fc09084b(cx: Cx) {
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
	i89ca456aac142cea(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `names_of`, called.
pub(super) unsafe fn i305255a827d3fa28(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v47: R<2>;
	'b5: {
		v0 = k;
		v8 = i91b35f2b88da9184(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla(cx.fp as u64 + 768, 56);
		v11 = fla(cx.fp as u64 + 2560, 24);
		i8c244bf72fc00ce2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla(cx.fp as u64 + 7168, 24);
		cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 7168), iota(0), 24), &v0, 24);
		cpy(at((cx.fp as u64 + 768), iota(0), 56), at((cx.fp as u64 + 2560), iota(0), 24), &v0, 24);
		v16 = fla(cx.fp as u64 + 817, 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words2(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64 + 817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla(cx.fp as u64 + 816, 56);
		v22 = cne_r(ld_u8(((cx.fp as u64 + 817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = i38b7959fb7097d9d(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64 + 816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 818, 56);
	v37 = i48eb65d51ba07c96(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64 + 818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 3584, 56);
	cpy(at((cx.fp as u64 + 3584), iota(0), 56), at((cx.fp as u64 + 768), iota(0), 56), &v0, 56);
	return ;
}

/// `po_kind`, called.
pub(super) unsafe fn i308573b374ea9d51(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v30: R<4>;
	let mut v28: R<4>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			v20 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
			v22 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
			v24 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
			v25 = ia990621782bcb1c7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v22, v24, a2);
			v26 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v20, v25, splat(4u32 as u32));
			v30 = v26;
			break 'b3;
		} else {
			v28 = i72d76fce1d281a07(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}


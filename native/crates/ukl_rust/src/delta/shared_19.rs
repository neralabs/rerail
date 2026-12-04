//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_open`'s chunk of every lane.
pub(super) unsafe fn i2a6655629a88c1ce(cx: Cx) {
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
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<2>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<2>;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v169: R<4>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<2>;
	let mut v183: R<4>;
	let mut v187: R<4>;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v196: u64;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v199: u32;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v205: u32;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v229: u32;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: u32;
	let mut v230: R<4>;
	let mut v231: u64;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v236: u32;
	let mut v241: R<4>;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v244: R<4>;
	let mut v286: R<2>;
	let mut v287: u32;
	let mut v288: R<2>;
	let mut v427: u32;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: u32;
	let mut v451: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: u32;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v439: R<2>;
	let mut v441: R<4>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: u32;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v264: R<2>;
	let mut v266: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v273: R<4>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v459: R<4>;
	let mut v464: R<2>;
	let mut v465: u32;
	let mut v466: R<2>;
	let mut v462: R<4>;
	let mut v504: R<2>;
	let mut v505: u32;
	let mut v506: R<2>;
	let mut v645: R<4>;
	let mut v646: u64;
	let mut v647: R<2>;
	let mut v648: u32;
	let mut v649: R<2>;
	let mut v650: u32;
	let mut v656: R<4>;
	let mut v657: u64;
	let mut v658: R<2>;
	let mut v659: u32;
	let mut v660: R<2>;
	let mut v661: u32;
	let mut v667: R<4>;
	let mut v668: u64;
	let mut v671: R<4>;
	let mut v672: u64;
	let mut v675: R<4>;
	let mut v676: u64;
	let mut v677: R<4>;
	let mut v678: R<2>;
	let mut v679: u32;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v284: bool;
	let mut v311: R<4>;
	let mut v312: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v478: u32;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v517: R<2>;
	let mut v518: u32;
	let mut v413: R<2>;
	let mut v482: R<2>;
	let mut v484: R<4>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v489: u32;
	let mut v491: R<4>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v689: R<4>;
	let mut v690: u64;
	let mut v692: u32;
	let mut v694: R<2>;
	let mut v697: R<2>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v420: u32;
	let mut v421: u32;
	let mut v422: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v327: R<2>;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v498: R<4>;
	let mut v499: R<4>;
	let mut v502: bool;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: u32;
	let mut v631: R<2>;
	let mut v702: R<4>;
	let mut v703: R<4>;
	let mut v704: u64;
	let mut v706: u32;
	let mut v707: u64;
	let mut v709: u32;
	let mut v711: bool;
	let mut v354: R<4>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v394: u32;
	let mut v369: R<4>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v378: R<4>;
	let mut v382: u32;
	let mut v636: R<4>;
	let mut v637: R<2>;
	let mut v638: u32;
	let mut v639: u32;
	let mut v640: u32;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v555: R<2>;
	let mut v556: u32;
	let mut v557: R<2>;
	let mut v716: R<4>;
	let mut v717: u64;
	let mut v719: R<2>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v385: u32;
	let mut v386: u32;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v567: R<2>;
	let mut v568: u32;
	let mut v722: R<4>;
	let mut v724: u32;
	let mut v725: u64;
	let mut v727: R<4>;
	let mut v728: u64;
	let mut v730: u32;
	let mut v731: R<4>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: u64;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: bool;
	let mut v389: u64;
	let mut v390: u32;
	let mut v392: u32;
	let mut v572: R<4>;
	let mut v573: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v580: R<4>;
	let mut v581: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v612: u32;
	let mut v587: R<4>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v596: R<4>;
	let mut v600: u32;
	let mut v744: R<4>;
	let mut v748: R<4>;
	let mut v405: u32;
	let mut v551: R<4>;
	let mut v552: R<4>;
	let mut v603: u32;
	let mut v604: u32;
	let mut v753: u64;
	let mut v754: u32;
	let mut v755: bool;
	let mut v607: u64;
	let mut v608: u32;
	let mut v610: u32;
	let mut v763: R<2>;
	let mut v759: u32;
	let mut v761: R<2>;
	let mut v623: u32;
	let mut v765: i32;
	let mut v769: R<4>;
	let mut v770: bool;
	let mut v777: R<4>;
	let mut v781: R<4>;
	let mut v773: u32;
	let mut v774: bool;
	let mut v792: R<2>;
	let mut v788: u32;
	let mut v790: R<2>;
	let mut v794: i32;
	let mut v798: R<4>;
	let mut v799: bool;
	let mut v803: R<4>;
	let mut v807: R<4>;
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
		v54 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v78 >= v83)) {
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
	v88 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v89 = iota(cx.lid0);
	v90 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v91 = (cx.fp as u64 + 16896);
	v92 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v94 = (cx.fp as u64 + 102400);
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v14, v12, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v14, v12, v97);
			v105 = v10.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v11.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v13.wrapping_add(v114);
			v116 = v14.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v41.wrapping_add(0u64);
					v127 = (((v115.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v128 = (v117 >= v127);
					if v128 {
						v142 = splat(if v128 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v139 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v140 = (v139 != 0u32);
							if v140 {
								v151 = splat(if v140 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v147 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v149 = bsl_r(v119, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
								v151 = v149;
								break 'b24;
							}
						}
						v153 = (words2(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b27: {
					v143 = (words2(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b27;
					} else {
						v159 = 0u32;
						break 'b27;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			'b28: {
				v163 = fla(cx.fp as u64 + 29184, 216);
				v164 = fla(cx.fp as u64 + 36096, 216);
				ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v91, v105, v108, true);
				v166 = fla(cx.fp as u64 + 105472, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 105472), iota(0), 216), &v8, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v8, 216);
				v169 = fla(cx.fp as u64 + 43008, 64);
				v170 = v105.wrapping_add(4u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				v172 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v91, v171);
				v173 = fla(cx.fp as u64 + 29396, 216);
				v174 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v175 = (((cx.fp as u64 + 29396).wrapping_add(first(&v8) as u64 * 216)) as *const u32).read_unaligned();
				v176 = fla(cx.fp as u64 + 45056, 64);
				v178 = splat(if ((v172 == v172)) { u32::MAX } else { 0 });
				v179 = bic_r(v8, v178);
				v180 = any(&v179);
				if v180 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, splat64(v172 as u64), splat(v175 as u32));
					v183 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i985309f64880d564(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v172, v175);
					v187 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			'b32: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v8, 64);
				v191 = (((v170 as u64)) as *const u32).read_unaligned();
				v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v91, v191);
				v193 = fla(cx.fp as u64 + 85504, 64);
				cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v8, 64);
				v195 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v196 = (((cx.fp as u64 + 85504).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v197 = fla(cx.fp as u64 + 85532, 64);
				v198 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
				v199 = (((cx.fp as u64 + 85532).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v200 = fla(cx.fp as u64 + 85516, 64);
				v201 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v202 = (((cx.fp as u64 + 85516).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v202)) {
					(v205, v206, v207, v208, v209, v210, v211) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l31: loop {
						'b49: {
							v212 = add_r(splat(v205 as u32), v89);
							v214 = clt_r(v212, splat(v202 as u32));
							v215 = bic_r(v8, v214);
							v217 = add_r(splat(v199 as u32), mul_r(splat(4u32 as u32), v212));
							v219 = add64(splat64(v196 as u64), cat_w(v217, R([vdupq_n_u32(0); 2])));
							v220 = ld_u32(base_on(&v214, 0u64.wrapping_add((v196 as u64))), ix_on(v214, v217), 1);
							v222 = bsl_r(v215, splat(0u32 as u32), bsl_r(v214, v220, v206));
							v223 = fla(cx.fp as u64 + 92160, 8);
							v224 = and_r(v89, splat(7));
							v225 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-3))));
							v226 = v90.checked_div(8u32).unwrap_or(0);
							if ((v226 <= 1u32)) {
								v241 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
								(v246, v247, v248) = (v222, 1u32, v207);
								'l37: loop {
									v249 = { let v = words2(v246); let l = words2(splat(v247 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v250 = iota(cx.lid0 % 32);
									v252 = cge_r(v250, splat(v247 as u32));
									v253 = bic_r(v8, v252);
									v255 = bsl_r(v253, v246, bsl_r(v252, v249, v248));
									v257 = cge_r(v224, splat(v247 as u32));
									v259 = bsl_r(v257, add_r(v246, v255), v246);
									v260 = v247.wrapping_shl(1u32 as u32);
									if ((v260 < 8u32)) {
										(v246, v247, v248) = (v259, v260, v255);
										continue 'l37;
									} else {
										v264 = { let v = words2(v259); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v264; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
										v266 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v259, v222), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v269 = fla(cx.fp as u64 + 94980, 8);
										v270 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
										v271 = (((cx.fp as u64 + 95232).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v271 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v273 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										(v276, v277, v278, v279) = (v255, v208, v209, v210);
										break 'b49;
									}
								}
							} else {
								v244 = fla(cx.fp as u64 + 95232, 4);
								(v286, v287, v288) = (v222, 1u32, v208);
								'l38: loop {
									v289 = { let v = words2(v286); let l = words2(splat(v287 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v290 = iota(cx.lid0 % 32);
									v292 = cge_r(v290, splat(v287 as u32));
									v293 = bic_r(v8, v292);
									v295 = bsl_r(v293, v286, bsl_r(v292, v289, v288));
									v297 = cge_r(v224, splat(v287 as u32));
									v299 = bsl_r(v297, add_r(v286, v295), v286);
									v300 = v287.wrapping_shl(1u32 as u32);
									if ((v300 < 8u32)) {
										(v286, v287, v288) = (v299, v300, v295);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<2> = v299; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
											v306 = ceq_r(v224, splat(7u32 as u32));
											v307 = any(&v306);
											if v307 {
												v311 = add64(splat64(v41 as u64), mul64(cat_w(v225, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v312 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(v225); stj_u32(v306, v312, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v226 <= 8u32)) {
												v320 = clt_r(v224, splat(v226 as u32));
												v321 = bic_r(v8, v320);
												v325 = ld_u32(base_on(&v320, 0u64.wrapping_add((v41 as u64))), ix_on(v320, v224), 4);
												v327 = bsl_r(v321, splat(0u32 as u32), bsl_r(v320, v325, v209));
												(v337, v338, v339) = (v327, 1u32, v210);
												'l73: loop {
													v340 = { let v = words2(v337); let l = words2(splat(v338 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v342 = cge_r(v290, splat(v338 as u32));
													v343 = bic_r(v8, v342);
													v345 = bsl_r(v343, v337, bsl_r(v342, v340, v339));
													v347 = cge_r(v224, splat(v338 as u32));
													v349 = bsl_r(v347, add_r(v337, v345), v337);
													v350 = v338.wrapping_shl(1u32 as u32);
													if ((v350 < 8u32)) {
														(v337, v338, v339) = (v349, v350, v345);
														continue 'l73;
													} else {
														v354 = fla(cx.fp as u64 + 94976, 8);
														v355 = sub_r(v349, v327);
														v357 = { let v = words2(v355); let l = words2(and_r(v225, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v358 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v357, v358), v222), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v362 = fla(cx.fp as u64 + 94980, 8);
														v363 = { let v = words2(v349); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v363, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v330, v331) = (v327, v345);
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v120 {
														'b94: {
															if v120 {
																if ((0u32 < v226)) {
																	(v385, v386) = (0u32, 0u32);
																	'l102: loop {
																		v389 = v41.wrapping_add((((v385 as u64)).wrapping_mul(4u64)));
																		v390 = (((v389 as u64)) as *const u32).read_unaligned();
																		(((v389 as u64)) as *mut u32).write_unaligned(v386);
																		v392 = v386.wrapping_add(v390);
																		if v120 {
																			v405 = v385.wrapping_add(1u32);
																			if v120 {
																				if ((v405 < v226)) {
																					(v385, v386) = (v405, v392);
																					continue 'l102;
																				} else {
																					v394 = v392;
																					break 'b94;
																				}
																			} else {
																				v394 = v392;
																				break 'b94;
																			}
																		} else {
																			v394 = v392;
																			break 'b94;
																		}
																	}
																} else {
																	v394 = 0u32;
																	break 'b94;
																}
															} else {
																v394 = 0u32;
																break 'b94;
															}
														}
														(((v41.wrapping_add((((v226 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v394);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v369 = fla(cx.fp as u64 + 94976, 8);
												v373 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v225, 4);
												v374 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v373, v374), v222), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v378 = fla(cx.fp as u64 + 94980, 8);
												v382 = (((v41.wrapping_add((((v226 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v382 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v330, v331) = (v209, v210);
												break 'b91;
											}
										}
										v333 = fla(cx.fp as u64 + 94976, 8);
										v334 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										(v276, v277, v278, v279) = (v207, v295, v330, v331);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v280 = fla(cx.fp as u64 + 96256, 8);
							v281 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v8, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v8, 8);
							v284 = any(&v214);
							if v284 {
								v413 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words2(v217); stj_u32(v214, add_r(splat(v211 as u32), v413), |j| ((0u64.wrapping_add((v196 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v418 = fla(cx.fp as u64 + 92164, 8);
						v419 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v420 = (((cx.fp as u64 + 92164).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v421 = v211.wrapping_add(v420);
						v422 = v205.wrapping_add(v90);
						if ((v422 < v202)) {
							(v205, v206, v207, v208, v209, v210, v211) = (v422, v222, v276, v277, v278, v279, v421);
							continue 'l31;
						} else {
							v229 = v421;
							break 'b32;
						}
					}
				} else {
					v229 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v230 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v231 = (((cx.fp as u64 + 85504).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v232 = fla(cx.fp as u64 + 85536, 64);
				v233 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
				v234 = (((cx.fp as u64 + 85536).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v235 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v236 = (((cx.fp as u64 + 85516).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v236)) {
					(v427, v428, v429, v430, v431, v432, v433) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l39: loop {
						'b67: {
							v434 = add_r(splat(v427 as u32), v89);
							v436 = clt_r(v434, splat(v236 as u32));
							v437 = bic_r(v8, v436);
							v439 = add_r(splat(v234 as u32), mul_r(splat(4u32 as u32), v434));
							v441 = add64(splat64(v231 as u64), cat_w(v439, R([vdupq_n_u32(0); 2])));
							v442 = ld_u32(base_on(&v436, 0u64.wrapping_add((v231 as u64))), ix_on(v436, v439), 1);
							v444 = bsl_r(v437, splat(0u32 as u32), bsl_r(v436, v442, v428));
							v445 = fla(cx.fp as u64 + 92160, 8);
							v446 = and_r(v89, splat(7));
							v447 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-3))));
							v448 = v90.checked_div(8u32).unwrap_or(0);
							if ((v448 <= 1u32)) {
								v459 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
								(v464, v465, v466) = (v444, 1u32, v429);
								'l52: loop {
									v467 = { let v = words2(v464); let l = words2(splat(v465 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v468 = iota(cx.lid0 % 32);
									v470 = cge_r(v468, splat(v465 as u32));
									v471 = bic_r(v8, v470);
									v473 = bsl_r(v471, v464, bsl_r(v470, v467, v466));
									v475 = cge_r(v446, splat(v465 as u32));
									v477 = bsl_r(v475, add_r(v464, v473), v464);
									v478 = v465.wrapping_shl(1u32 as u32);
									if ((v478 < 8u32)) {
										(v464, v465, v466) = (v477, v478, v473);
										continue 'l52;
									} else {
										v482 = { let v = words2(v477); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v482; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
										v484 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v477, v444), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v487 = fla(cx.fp as u64 + 94980, 8);
										v488 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
										v489 = (((cx.fp as u64 + 95232).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v489 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v491 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										(v494, v495, v496, v497) = (v473, v430, v431, v432);
										break 'b67;
									}
								}
							} else {
								v462 = fla(cx.fp as u64 + 95232, 4);
								(v504, v505, v506) = (v444, 1u32, v430);
								'l53: loop {
									v507 = { let v = words2(v504); let l = words2(splat(v505 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v508 = iota(cx.lid0 % 32);
									v510 = cge_r(v508, splat(v505 as u32));
									v511 = bic_r(v8, v510);
									v513 = bsl_r(v511, v504, bsl_r(v510, v507, v506));
									v515 = cge_r(v446, splat(v505 as u32));
									v517 = bsl_r(v515, add_r(v504, v513), v504);
									v518 = v505.wrapping_shl(1u32 as u32);
									if ((v518 < 8u32)) {
										(v504, v505, v506) = (v517, v518, v513);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<2> = v517; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
											v524 = ceq_r(v446, splat(7u32 as u32));
											v525 = any(&v524);
											if v525 {
												v529 = add64(splat64(v41 as u64), mul64(cat_w(v447, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v530 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(v447); stj_u32(v524, v530, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b112: {
											if ((v448 <= 8u32)) {
												v538 = clt_r(v446, splat(v448 as u32));
												v539 = bic_r(v8, v538);
												v543 = ld_u32(base_on(&v538, 0u64.wrapping_add((v41 as u64))), ix_on(v538, v446), 4);
												v545 = bsl_r(v539, splat(0u32 as u32), bsl_r(v538, v543, v431));
												(v555, v556, v557) = (v545, 1u32, v432);
												'l97: loop {
													v558 = { let v = words2(v555); let l = words2(splat(v556 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v560 = cge_r(v508, splat(v556 as u32));
													v561 = bic_r(v8, v560);
													v563 = bsl_r(v561, v555, bsl_r(v560, v558, v557));
													v565 = cge_r(v446, splat(v556 as u32));
													v567 = bsl_r(v565, add_r(v555, v563), v555);
													v568 = v556.wrapping_shl(1u32 as u32);
													if ((v568 < 8u32)) {
														(v555, v556, v557) = (v567, v568, v563);
														continue 'l97;
													} else {
														v572 = fla(cx.fp as u64 + 94976, 8);
														v573 = sub_r(v567, v545);
														v575 = { let v = words2(v573); let l = words2(and_r(v447, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v576 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v575, v576), v444), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v580 = fla(cx.fp as u64 + 94980, 8);
														v581 = { let v = words2(v567); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v581, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v548, v549) = (v545, v563);
														break 'b112;
													}
												}
											} else {
												'b107: {
													if v120 {
														'b115: {
															if v120 {
																if ((0u32 < v448)) {
																	(v603, v604) = (0u32, 0u32);
																	'l119: loop {
																		v607 = v41.wrapping_add((((v603 as u64)).wrapping_mul(4u64)));
																		v608 = (((v607 as u64)) as *const u32).read_unaligned();
																		(((v607 as u64)) as *mut u32).write_unaligned(v604);
																		v610 = v604.wrapping_add(v608);
																		if v120 {
																			v623 = v603.wrapping_add(1u32);
																			if v120 {
																				if ((v623 < v448)) {
																					(v603, v604) = (v623, v610);
																					continue 'l119;
																				} else {
																					v612 = v610;
																					break 'b115;
																				}
																			} else {
																				v612 = v610;
																				break 'b115;
																			}
																		} else {
																			v612 = v610;
																			break 'b115;
																		}
																	}
																} else {
																	v612 = 0u32;
																	break 'b115;
																}
															} else {
																v612 = 0u32;
																break 'b115;
															}
														}
														(((v41.wrapping_add((((v448 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v612);
														break 'b107;
													} else {
														break 'b107;
													}
												}
												v587 = fla(cx.fp as u64 + 94976, 8);
												v591 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v447, 4);
												v592 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v591, v592), v444), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v596 = fla(cx.fp as u64 + 94980, 8);
												v600 = (((v41.wrapping_add((((v448 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v600 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v548, v549) = (v431, v432);
												break 'b112;
											}
										}
										v551 = fla(cx.fp as u64 + 94976, 8);
										v552 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										(v494, v495, v496, v497) = (v429, v513, v548, v549);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v498 = fla(cx.fp as u64 + 96256, 8);
							v499 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v8, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v8, 8);
							v502 = any(&v436);
							if v502 {
								v631 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words2(v439); stj_u32(v436, add_r(splat(v433 as u32), v631), |j| ((0u64.wrapping_add((v231 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v636 = fla(cx.fp as u64 + 92164, 8);
						v637 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v638 = (((cx.fp as u64 + 92164).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v639 = v433.wrapping_add(v638);
						v640 = v427.wrapping_add(v90);
						if ((v640 < v236)) {
							(v427, v428, v429, v430, v431, v432, v433) = (v640, v444, v494, v495, v496, v497, v639);
							continue 'l39;
						} else {
							v451 = v639;
							break 'b40;
						}
					}
				} else {
					v451 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v452 = cne_r(v89, splat(0u32 as u32));
				v453 = v452;
				v454 = bic_r(v8, v453);
				v455 = any(&v454);
				if v455 {
					v645 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v646 = (((cx.fp as u64 + 85504).wrapping_add(first(&v454) as u64 * 64)) as *const u64).read_unaligned();
					v647 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
					v648 = (((cx.fp as u64 + 85532).wrapping_add(first(&v454) as u64 * 64)) as *const u32).read_unaligned();
					v649 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v650 = (((cx.fp as u64 + 85516).wrapping_add(first(&v454) as u64 * 64)) as *const u32).read_unaligned();
					(((v646.wrapping_add(((v648.wrapping_add(4u32.wrapping_mul(v650)) as u64))) as u64)) as *mut u32).write_unaligned(v229);
					v656 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v657 = (((cx.fp as u64 + 85504).wrapping_add(first(&v454) as u64 * 64)) as *const u64).read_unaligned();
					v658 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
					v659 = (((cx.fp as u64 + 85536).wrapping_add(first(&v454) as u64 * 64)) as *const u32).read_unaligned();
					v660 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v661 = (((cx.fp as u64 + 85516).wrapping_add(first(&v454) as u64 * 64)) as *const u32).read_unaligned();
					(((v657.wrapping_add(((v659.wrapping_add(4u32.wrapping_mul(v661)) as u64))) as u64)) as *mut u32).write_unaligned(v451);
					v667 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v668 = (((cx.fp as u64 + 85504).wrapping_add(first(&v454) as u64 * 64)) as *const u64).read_unaligned();
					(((v668.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v229);
					v671 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v672 = (((cx.fp as u64 + 85504).wrapping_add(first(&v454) as u64 * 64)) as *const u64).read_unaligned();
					(((v672.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v451);
					v675 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v676 = (((cx.fp as u64 + 85504).wrapping_add(first(&v454) as u64 * 64)) as *const u64).read_unaligned();
					v677 = fla(cx.fp as u64 + 85552, 64);
					v678 = ld_u32(((cx.fp as u64 + 85552)) as *const u8, iota(0), 64);
					v679 = (((cx.fp as u64 + 85552).wrapping_add(first(&v454) as u64 * 64)) as *const u32).read_unaligned();
					(((v676.wrapping_add(((v679.wrapping_add(4u32.wrapping_mul(v229)) as u64))) as u64)) as *mut u32).write_unaligned(v451);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v455 {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v454, 64);
					v689 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v690 = (((cx.fp as u64 + 85504).wrapping_add(first(&v454) as u64 * 64)) as *const u64).read_unaligned();
					v692 = (((v690.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v694 = bsl_r(v454, splat(if ((v692 != 0u32)) { u32::MAX } else { 0 }), v452);
					v697 = v694;
					break 'b70;
				} else {
					v697 = v452;
					break 'b70;
				}
			}
			v698 = v697;
			v699 = bic_r(v8, v698);
			v700 = any(&v699);
			if v700 {
				v702 = fla(cx.fp as u64 + 29376, 216);
				v703 = ld_u64(((cx.fp as u64 + 29376)) as *const u8, iota(0), 216);
				v704 = (((cx.fp as u64 + 29376).wrapping_add(first(&v699) as u64 * 216)) as *const u64).read_unaligned();
				v706 = (((v105.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v707 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, v91, v706);
				v709 = (((v108.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v711 = iacb4a8913bef66fa(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, v704, v707, v709, v192.wrapping_add(432u64));
				if ((!v711)) {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v699, 64);
					v716 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v717 = (((cx.fp as u64 + 85504).wrapping_add(first(&v699) as u64 * 64)) as *const u64).read_unaligned();
					{ let a = [(v717.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); let b = bits(&v699); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					return;
				} else {
					if v700 {
						'b116: {
							v722 = fla(cx.fp as u64 + 47360, 104);
							v724 = (((v105.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v725 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, v91, v724);
							cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v699, 64);
							v727 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
							v728 = (((cx.fp as u64 + 85504).wrapping_add(first(&v699) as u64 * 64)) as *const u64).read_unaligned();
							v730 = (((v728.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v731 = fla(cx.fp as u64 + 50688, 104);
							v733 = splat(if ((v725 == v725)) { u32::MAX } else { 0 });
							v734 = bic_r(v699, v733);
							v735 = (l64(v163)[first(&v699)] as u64);
							v737 = eq64(v163, splat64(v735 as u64));
							v738 = bic_r(v699, v737);
							v739 = orr_r(v734, v738);
							v740 = any(&v739);
							if v740 {
								i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, splat64(v725 as u64), v163, splat(v730 as u32));
								v744 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v699, 104);
								break 'b116;
							} else {
								ic60e75cf48deec64(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, v725, v735, v730);
								v748 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v699, 104);
								break 'b116;
							}
						}
						'b126: {
							cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v699, 104);
							i6ce87768cd62023d(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, v163, v169, v192, v722, 3u32, v116);
							v753 = v116.wrapping_add(360u64);
							v754 = (((v753 as u64)) as *const u32).read_unaligned();
							v755 = (v754 != 0u32);
							if v755 {
								v763 = splat(if v755 { u32::MAX } else { 0 });
								break 'b126;
							} else {
								v759 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v761 = bsl_r(v699, splat(if ((v759 != 0u32)) { u32::MAX } else { 0 }), splat(if v755 { u32::MAX } else { 0 }));
								v763 = v761;
								break 'b126;
							}
						}
						'b135: {
							v765 = (words2(and_r(v763, splat(1)))[first(&v699)] as i32);
							if ((!((v765 != 0)))) {
								'b136: {
									v769 = fla(cx.fp as u64 + 54016, 480);
									v770 = any(&v738);
									if v770 {
										i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, v163, splat64(v192 as u64));
										v777 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v699, 480);
										break 'b136;
									} else {
										i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, v735, v192);
										v781 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v699, 480);
										break 'b136;
									}
								}
								ia57389ee5d3fbe80(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, v192, v769, v116);
								break 'b135;
							} else {
								break 'b135;
							}
						}
						'b139: {
							v773 = (((v753 as u64)) as *const u32).read_unaligned();
							v774 = (v773 != 0u32);
							if v774 {
								v792 = splat(if v774 { u32::MAX } else { 0 });
								break 'b139;
							} else {
								v788 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v790 = bsl_r(v699, splat(if ((v788 != 0u32)) { u32::MAX } else { 0 }), splat(if v774 { u32::MAX } else { 0 }));
								v792 = v790;
								break 'b139;
							}
						}
						v794 = (words2(and_r(v792, splat(1)))[first(&v699)] as i32);
						if ((!((v794 != 0)))) {
							'b144: {
								v798 = fla(cx.fp as u64 + 69376, 480);
								v799 = any(&v738);
								if v799 {
									i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, v163, splat64(v192 as u64));
									v803 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v699, 480);
									break 'b144;
								} else {
									i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, v735, v192);
									v807 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v699, 480);
									break 'b144;
								}
							}
							i8ea16f8b758b4dcd(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v699, v163, v192, v798, v116);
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

/// `uglycl_gate_run_inner`, called.
pub(super) unsafe fn i2a84e629b4a8ae6b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v123: u32;
	let mut v142: R<2>;
	let mut v129: u32;
	let mut v131: u32;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v151: bool;
	let mut v394: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v222: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v237: R<2>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v244: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v328: R<4>;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v339: R<2>;
	let mut v326: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v276: R<4>;
	let mut v279: R<4>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v370: R<2>;
	let mut v371: R<4>;
	let mut v375: R<4>;
	let mut v376: R<2>;
	let mut v380: R<2>;
	let mut v381: u32;
	let mut v382: u32;
	let mut v383: u32;
	let mut v384: u32;
	let mut v366: R<2>;
	let mut v367: R<2>;
	v5 = k;
	v35 = 0u32;
	v37 = R([vdupq_n_u32(0); 2]);
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64 + 7936);
	v59 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64 + 41984);
	{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v59 as u64) as *mut u8, 176); }
	{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v58 as u64) as *mut u8, 176); }
	v64 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v5, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v5, v103);
		v105 = bic_r(v5, v104);
		v106 = any(&v105);
		if v106 {
			'b13: {
				v117 = (((v75 as u64)) as *const u32).read_unaligned();
				v119 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v121 = 320u32.wrapping_add(4u32.wrapping_mul(v117));
				v123 = (((v83.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v121 > v123)) {
					v142 = splat(4u32 as u32);
					break 'b13;
				} else {
					v129 = 320u32.wrapping_add(4u32.wrapping_mul(v119));
					v131 = (((v83.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v129 > v131)) {
						v142 = splat(4u32 as u32);
						break 'b13;
					} else {
						v136 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v136);
						v139 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v139);
						(v144, v145, v146, v147, v148, v149, v150) = (v105, splat(0u32 as u32), splat(0u32 as u32), v37, splat(0u32 as u32), splat(v35 as u32), splat(v35 as u32));
						'l18: loop {
							v151 = any(&v144);
							if v151 {
								v154 = clt_r(v145, splat(v117 as u32));
								v155 = and_r(v144, v154);
								v156 = any(&v155);
								if v156 {
									'b29: {
										v160 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v145));
										v163 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v155, v160), 1);
										v164 = ceq_r(v163, splat(1u32 as u32));
										v165 = ceq_r(v163, splat(2u32 as u32));
										v166 = orr_r(v164, v165);
										v167 = ceq_r(v163, splat(3u32 as u32));
										v169 = orr_r(v166, v167);
										v170 = and_r(v155, v169);
										v171 = any(&v170);
										if v171 {
											v174 = add_r(v145, splat(1u32 as u32));
											v176 = cge_r(v174, splat(v117 as u32));
											v177 = and_r(v170, v176);
											v178 = bsl_r(v177, splat(2u32 as u32), v146);
											v179 = orr_r(v147, v177);
											v180 = bic_r(v170, v179);
											v181 = bic_r(v180, v104);
											v182 = any(&v181);
											if v182 {
												'b36: {
													v197 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v174));
													v200 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v181, v197), 1);
													v202 = bsl_r(v181, add_r(v145, splat(2u32 as u32)), v145);
													v203 = v167;
													v204 = and_r(v181, v203);
													v205 = bic_r(v181, v203);
													v206 = any(&v204);
													if v206 {
														v210 = ceq_r(v148, splat(0u32 as u32));
														v211 = and_r(v204, v210);
														v212 = bsl_r(v211, splat(3u32 as u32), v178);
														v213 = orr_r(v179, v211);
														v214 = bic_r(v204, v213);
														v215 = bic_r(v214, v104);
														v216 = any(&v215);
														if v216 {
															v225 = bsl_r(v215, sub_r(v148, splat(1u32 as u32)), v148);
															v227 = cge_r(v200, splat(v119 as u32));
															v228 = and_r(v215, v227);
															v229 = bsl_r(v228, splat(4u32 as u32), v212);
															v230 = orr_r(v213, v228);
															v231 = bic_r(v215, v230);
															v232 = bic_r(v231, v104);
															v233 = any(&v232);
															if v233 {
																v237 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v200));
																v239 = add64(splat64(v140 as u64), cat_w(v237, R([vdupq_n_u32(0); 2])));
																v240 = fla(cx.fp as u64 + 21248, 64);
																v244 = lda_u32(add64(v240, mul64(cat_w(v225, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v232);
																{ let i = words2(v237); stj_u32(v232, v244, |j| ((0u64.wrapping_add((v140 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v219, v220, v221) = (v225, v229, v230);
																break 'b36;
															} else {
																(v219, v220, v221) = (v225, v229, v230);
																break 'b36;
															}
														} else {
															(v219, v220, v221) = (v148, v212, v213);
															break 'b36;
														}
													} else {
														(v219, v220, v221) = (v148, v178, v179);
														break 'b36;
													}
												}
												'b49: {
													v222 = any(&v205);
													if v222 {
														v249 = ceq_r(v219, splat(16u32 as u32));
														v250 = and_r(v205, v249);
														v251 = bsl_r(v250, splat(3u32 as u32), v220);
														v252 = orr_r(v221, v250);
														v253 = bic_r(v205, v252);
														v254 = bic_r(v253, v104);
														v255 = any(&v254);
														if v255 {
															v267 = and_r(v165, cge_r(v200, splat(v119 as u32)));
															v268 = and_r(v254, v267);
															v269 = bsl_r(v268, splat(4u32 as u32), v251);
															v270 = orr_r(v252, v268);
															v271 = bic_r(v254, v270);
															v272 = bic_r(v271, v104);
															v273 = any(&v272);
															if v273 {
																v276 = fla(cx.fp as u64 + 21248, 64);
																v279 = add64(v276, mul64(cat_w(v219, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v280 = v164;
																v281 = and_r(v272, v280);
																v282 = bic_r(v272, v280);
																v283 = bsl_r(v281, v200, v149);
																v285 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v200));
																v288 = ld_u32(base_on(&v282, 0u64.wrapping_add((v140 as u64))), ix_on(v282, v285), 1);
																v289 = bsl_r(v282, v288, v283);
																sta_u32(v279, v272, v289);
																v292 = bsl_r(v272, add_r(v219, splat(1u32 as u32)), v219);
																(v258, v259, v260, v261) = (v270, v292, v269, v289);
																break 'b49;
															} else {
																(v258, v259, v260, v261) = (v270, v219, v269, v149);
																break 'b49;
															}
														} else {
															(v258, v259, v260, v261) = (v252, v219, v251, v149);
															break 'b49;
														}
													} else {
														(v258, v259, v260, v261) = (v221, v219, v220, v149);
														break 'b49;
													}
												}
												v262 = bic_r(v181, v258);
												v263 = bic_r(v262, v104);
												(v185, v186, v187, v188, v189, v190) = (v258, v263, v202, v259, v260, v261);
												break 'b29;
											} else {
												(v185, v186, v187, v188, v189, v190) = (v179, v37, v145, v148, v178, v149);
												break 'b29;
											}
										} else {
											(v185, v186, v187, v188, v189, v190) = (v147, v37, v145, v148, v146, v149);
											break 'b29;
										}
									}
									'b39: {
										v191 = bic_r(v155, v185);
										v192 = bic_r(v191, v186);
										v193 = bic_r(v192, v104);
										v194 = any(&v193);
										if v194 {
											'b46: {
												v296 = bsl_r(v193, add_r(v187, splat(1u32 as u32)), v187);
												v298 = ceq_r(v163, splat(19u32 as u32));
												v299 = and_r(v193, v298);
												v300 = bic_r(v193, v298);
												v301 = any(&v299);
												if v301 {
													v313 = ceq_r(v188, splat(0u32 as u32));
													v314 = and_r(v299, v313);
													v315 = bsl_r(v314, splat(3u32 as u32), v189);
													v316 = orr_r(v185, v314);
													v317 = bic_r(v299, v316);
													v318 = bic_r(v317, v186);
													v319 = bic_r(v318, v104);
													v320 = any(&v319);
													if v320 {
														v328 = fla(cx.fp as u64 + 21248, 64);
														v332 = add64(v328, mul64(cat_w(sub_r(v188, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v333 = lda_u32(v332, v319);
														v335 = ceq_r(v333, splat(0u32 as u32));
														v336 = and_r(v319, v335);
														v337 = bic_r(v319, v335);
														v339 = bsl_r(v337, splat(0u32 as u32), bsl_r(v336, splat(1u32 as u32), v150));
														sta_u32(v332, v319, v339);
														(v323, v324, v325) = (v315, v316, v339);
														break 'b46;
													} else {
														(v323, v324, v325) = (v315, v316, v150);
														break 'b46;
													}
												} else {
													(v323, v324, v325) = (v189, v185, v150);
													break 'b46;
												}
											}
											v326 = any(&v300);
											if v326 {
												'b58: {
													v343 = cge_r(v163, splat(4u32 as u32));
													v346 = and_r(v343, cle_r(v163, splat(18u32 as u32)));
													v347 = and_r(v300, v346);
													v348 = bic_r(v300, v346);
													v349 = any(&v347);
													if v349 {
														v353 = clt_r(v188, splat(2u32 as u32));
														v354 = and_r(v347, v353);
														v355 = bsl_r(v354, splat(3u32 as u32), v323);
														v356 = orr_r(v324, v354);
														v357 = bic_r(v347, v356);
														v358 = bic_r(v357, v186);
														v359 = bic_r(v358, v104);
														v360 = any(&v359);
														if v360 {
															v370 = bsl_r(v359, sub_r(v188, splat(1u32 as u32)), v188);
															v371 = fla(cx.fp as u64 + 21248, 64);
															v375 = add64(v371, mul64(cat_w(sub_r(v370, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v376 = lda_u32(v375, v359);
															v380 = lda_u32(add64(v371, mul64(cat_w(v370, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v359);
															v381 = (words2(v163)[first(&v359)] as u32);
															v382 = (words2(v376)[first(&v359)] as u32);
															v383 = (words2(v380)[first(&v359)] as u32);
															v384 = i09fb556f5acf3d7f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v359, v381, v382, v383);
															sta_u32(v375, v359, splat(v384 as u32));
															(v363, v364, v365) = (v355, v356, v370);
															break 'b58;
														} else {
															(v363, v364, v365) = (v355, v356, v188);
															break 'b58;
														}
													} else {
														(v363, v364, v365) = (v323, v324, v188);
														break 'b58;
													}
												}
												v366 = bsl_r(v348, splat(1u32 as u32), v363);
												v367 = orr_r(v364, v348);
												(v304, v305, v306, v307, v308) = (v367, v296, v366, v365, v325);
												break 'b39;
											} else {
												(v304, v305, v306, v307, v308) = (v324, v296, v323, v188, v325);
												break 'b39;
											}
										} else {
											(v304, v305, v306, v307, v308) = (v185, v187, v189, v188, v150);
											break 'b39;
										}
									}
									v309 = bic_r(v155, v304);
									v310 = bic_r(v309, v104);
									(v144, v145, v146, v147, v148, v149, v150) = (v310, v305, v306, v304, v307, v190, v308);
									continue 'l18;
								} else {
									v142 = v146;
									break 'b13;
								}
							} else {
								v142 = v146;
								break 'b13;
							}
						}
					}
				}
			}
			if v106 {
				v389 = cne_r(v142, splat(0u32 as u32));
				v390 = and_r(v105, v389);
				v391 = any(&v390);
				if v391 {
					v394 = v83.wrapping_add(360u64);
					(((v394 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v142))[last(&v390)] as u32));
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
	}
}

/// `wave_head_claim_items`'s chunk of every lane.
pub(super) unsafe fn i2a86c41cfca2d34c(cx: Cx) {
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
	i1d05dcebbc7ef4cd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_map_entry`, called.
pub(super) unsafe fn i2aaae0fee26f07fb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v31: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	'b3: {
		v1 = k;
		v9 = 0u32;
		v11 = R([vdupq_n_u32(0); 2]);
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a2.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v19.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v23 == 0u32)) {
			v31 = splat(0u32 as u32);
			break 'b3;
		} else {
			v27 = v23.wrapping_sub(1u32);
			v28 = i6cfb881123c68b45(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a3, a4, a5);
			v29 = and_r(v28, splat(v27 as u32));
			(v33, v34, v35, v36, v37) = (v1, splat(0u32 as u32), v29, splat(v9 as u32), v11);
			'l4: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(v34, splat(v27 as u32));
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35));
								v55 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v47, v52), 1);
								v57 = ceq_r(v55, splat(0u32 as u32));
								v58 = and_r(v47, v57);
								v59 = bsl_r(v58, splat(0u32 as u32), v36);
								v60 = orr_r(v37, v58);
								v61 = bic_r(v47, v60);
								v62 = any(&v61);
								if v62 {
									'b15: {
										v67 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v55.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v68 = v67;
										v69 = and_r(v61, v68);
										v70 = any(&v69);
										if v70 {
											v79 = i6c9c75a1291c11bb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a3, v55, splat64(a4 as u64), a5);
											v80 = bsl_r(v69, v79, v67);
											v83 = v80;
											break 'b15;
										} else {
											v83 = v67;
											break 'b15;
										}
									}
									v84 = v83;
									v85 = and_r(v61, v84);
									v86 = bsl_r(v85, v55, v59);
									v87 = orr_r(v60, v85);
									v88 = bic_r(v61, v87);
									v91 = bsl_r(v88, and_r(add_r(v35, splat(1u32 as u32)), splat(v27 as u32)), v35);
									(v73, v74, v75) = (v87, v91, v86);
									break 'b14;
								} else {
									(v73, v74, v75) = (v60, v35, v59);
									break 'b14;
								}
							}
							v76 = bic_r(v47, v73);
							v77 = any(&v76);
							if v77 {
								v94 = bsl_r(v76, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36, v37) = (v76, v94, v74, v75, v73);
								continue 'l4;
							} else {
								(v40, v41) = (v73, v75);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `sk_estimate`, called.
pub(super) unsafe fn i2b0d8bde26a6041b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v8: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v69: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v70: bool;
	let mut v73: R<4>;
	let mut v75: R<4>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = i43b5140931deb7d4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v36, cat_w(a1, R([vdupq_n_u32(0); 2])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, bsl_w(v37, { let w0 = l64(v73); let w1 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `ch_view_of`, called.
pub(super) unsafe fn i2b28bc86a3aba6a6(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u32;
	let mut v7: R<2>;
	let mut v15: i64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v31: R<2>;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<2>;
	v1 = k;
	v6 = 0u32;
	v7 = R([vdupq_n_u32(0); 2]);
	v15 = 0i64;
	(v18, v19, v20, v21, v22, v23, v24, v25, v26) = (v1, splat(0u32 as u32), splat64(v15 as u64), splat64(v15 as u64), splat(v6 as u32), splat(v6 as u32), splat(v6 as u32), splat(v6 as u32), v7);
	'l1: loop {
		'b6: {
			v27 = any(&v18);
			if v27 {
				v35 = clt_r(v19, splat(7u32 as u32));
				v36 = and_r(v18, v35);
				v37 = any(&v36);
				if v37 {
					'b9: {
						v41 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v19));
						v43 = add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 2])));
						v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v36, v41), 1);
						v46 = bsl_w(v36, cat_w(v44, R([vdupq_n_u32(0); 2])), v20);
						v47 = ne64(v46, splat64((0i64 as i64) as u64));
						v48 = v47;
						v49 = and_r(v36, v48);
						v50 = any(&v49);
						if v50 {
							v53 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v49, v41), 1);
							v55 = bsl_w(v49, cat_w(v53, R([vdupq_n_u32(0); 2])), v21);
							v57 = bsl_r(v49, eq64(v55, a1), v47);
							(v60, v61) = (v57, v55);
							break 'b9;
						} else {
							(v60, v61) = (v47, v21);
							break 'b9;
						}
					}
					'b12: {
						v62 = v60;
						v63 = and_r(v36, v62);
						v64 = any(&v63);
						if v64 {
							v67 = ceq_r(v19, splat(0u32 as u32));
							v68 = and_r(v63, v67);
							v69 = bic_r(v63, v67);
							v70 = bsl_r(v68, splat(5u32 as u32), v22);
							v71 = ceq_r(v19, splat(2u32 as u32));
							v74 = orr_r(v71, ceq_r(v19, splat(3u32 as u32)));
							v75 = and_r(v69, v74);
							v76 = bic_r(v69, v74);
							v78 = bsl_r(v76, splat(3u32 as u32), bsl_r(v75, splat(4u32 as u32), v23));
							v79 = bsl_r(v69, v78, v70);
							v80 = bsl_r(v63, v79, v24);
							v82 = bsl_r(v63, ceq_r(v80, a2), v60);
							(v85, v86, v87, v88) = (v82, v79, v78, v80);
							break 'b12;
						} else {
							(v85, v86, v87, v88) = (v60, v22, v23, v24);
							break 'b12;
						}
					}
					v89 = v85;
					v90 = and_r(v36, v89);
					v91 = bsl_r(v90, v19, v25);
					v92 = orr_r(v26, v90);
					v93 = bic_r(v36, v92);
					v94 = any(&v93);
					if v94 {
						v97 = bsl_r(v93, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21, v22, v23, v24, v25, v26) = (v93, v97, v46, v61, v86, v87, v88, v91, v92);
						continue 'l1;
					} else {
						(v29, v30) = (v92, v91);
						break 'b6;
					}
				} else {
					(v29, v30) = (v26, v25);
					break 'b6;
				}
			} else {
				(v29, v30) = (v26, v25);
				break 'b6;
			}
		}
		v31 = bic_r(v1, v29);
		return bsl_r(v31, splat(4294967295u32 as u32), v30);
	}
}

/// `wave_head_header_inner`, called.
pub(super) unsafe fn i2b3110205de104fa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v145: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v163: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v192: u32;
	let mut v196: u32;
	let mut v178: u32;
	let mut v204: u32;
	let mut v199: u32;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v217: u32;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v227: u64;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v246: u32;
	let mut v250: u32;
	let mut v232: u32;
	let mut v258: u32;
	let mut v253: u32;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v271: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v281: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v300: u32;
	let mut v304: u32;
	let mut v286: u32;
	let mut v312: u32;
	let mut v307: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v325: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v335: u64;
	let mut v348: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: u32;
	let mut v358: u32;
	let mut v340: u32;
	let mut v366: u32;
	let mut v361: u32;
	let mut v368: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v389: u64;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: u32;
	let mut v412: u32;
	let mut v394: u32;
	let mut v420: u32;
	let mut v415: u32;
	let mut v422: u32;
	let mut v423: u64;
	let mut v424: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v433: u32;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v439: u64;
	let mut v440: u32;
	let mut v441: u64;
	let mut v443: u64;
	let mut v456: u64;
	let mut v457: u32;
	let mut v458: u64;
	let mut v460: u32;
	let mut v462: u32;
	let mut v466: u32;
	let mut v448: u32;
	let mut v474: u32;
	let mut v469: u32;
	let mut v476: u32;
	let mut v477: u64;
	let mut v478: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v487: u32;
	let mut v490: u64;
	let mut v491: u32;
	let mut v492: u64;
	let mut v493: u64;
	let mut v494: u32;
	let mut v495: u64;
	let mut v497: u64;
	let mut v510: u64;
	let mut v511: u32;
	let mut v512: u64;
	let mut v514: u32;
	let mut v516: u32;
	let mut v520: u32;
	let mut v502: u32;
	let mut v523: u32;
	let mut v525: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v530: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v536: u32;
	let mut v539: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v542: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v546: u64;
	let mut v551: u32;
	v13 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64 + 7936);
	v67 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64 + 37888);
	{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v67 as u64) as *mut u8, 176); }
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v66 as u64) as *mut u8, 176); }
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v13, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v13, v111);
		v113 = bic_r(v13, v112);
		v114 = any(&v113);
		if v114 {
			'b15: {
				v125 = v83.wrapping_add(16u64);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v126.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v132 = v80.wrapping_add(52u64);
						v133 = (((v132 as u64)) as *const u32).read_unaligned();
						v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v133);
						v136 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v138 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v142 = v136.wrapping_add(128u32.wrapping_mul(v138.wrapping_mul(8u32).wrapping_add(0u32)));
						if v114 {
							v150 = 0u32;
							'l16: loop {
								v152 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v153 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v152);
								v154 = 4u32.wrapping_mul(v150);
								v157 = v153.wrapping_add(((344u32.wrapping_add(v154) as u64)));
								v158 = (((v132 as u64)) as *const u32).read_unaligned();
								v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v158);
								v163 = (((v159.wrapping_add(((v142.wrapping_add(v154) as u64))) as u64)) as *const u32).read_unaligned();
								(((v157 as u64)) as *mut u32).write_unaligned(v163);
								if v114 {
									v178 = v150.wrapping_add(1u32);
									if v114 {
										if ((v178 < 32u32)) {
											v150 = v178;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v166 = v80.wrapping_add(20u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v167);
					v169 = (((v66 as u64)) as *const u64).read_unaligned();
					v170 = (((v166 as u64)) as *const u32).read_unaligned();
					v171 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v169, v170);
					v173 = (((v171.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v168, v173);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v145 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v145.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v186 = v80.wrapping_add(52u64);
						v187 = (((v186 as u64)) as *const u32).read_unaligned();
						v188 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v187);
						v190 = (((v188.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v192 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v196 = v190.wrapping_add(128u32.wrapping_mul(v192.wrapping_mul(8u32).wrapping_add(1u32)));
						if v114 {
							v204 = 0u32;
							'l27: loop {
								v206 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v206);
								v208 = 4u32.wrapping_mul(v204);
								v211 = v207.wrapping_add(((344u32.wrapping_add(v208) as u64)));
								v212 = (((v186 as u64)) as *const u32).read_unaligned();
								v213 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v212);
								v217 = (((v213.wrapping_add(((v196.wrapping_add(v208) as u64))) as u64)) as *const u32).read_unaligned();
								(((v211 as u64)) as *mut u32).write_unaligned(v217);
								if v114 {
									v232 = v204.wrapping_add(1u32);
									if v114 {
										if ((v232 < 32u32)) {
											v204 = v232;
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
					v220 = v80.wrapping_add(24u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v221);
					v223 = (((v66 as u64)) as *const u64).read_unaligned();
					v224 = (((v220 as u64)) as *const u32).read_unaligned();
					v225 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v223, v224);
					v227 = (((v225.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v222, v227);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v199 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v240 = v80.wrapping_add(52u64);
						v241 = (((v240 as u64)) as *const u32).read_unaligned();
						v242 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v241);
						v244 = (((v242.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v246 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v250 = v244.wrapping_add(128u32.wrapping_mul(v246.wrapping_mul(8u32).wrapping_add(2u32)));
						if v114 {
							v258 = 0u32;
							'l40: loop {
								v260 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v261 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v260);
								v262 = 4u32.wrapping_mul(v258);
								v265 = v261.wrapping_add(((344u32.wrapping_add(v262) as u64)));
								v266 = (((v240 as u64)) as *const u32).read_unaligned();
								v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v266);
								v271 = (((v267.wrapping_add(((v250.wrapping_add(v262) as u64))) as u64)) as *const u32).read_unaligned();
								(((v265 as u64)) as *mut u32).write_unaligned(v271);
								if v114 {
									v286 = v258.wrapping_add(1u32);
									if v114 {
										if ((v286 < 32u32)) {
											v258 = v286;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v274 = v80.wrapping_add(28u64);
					v275 = (((v274 as u64)) as *const u32).read_unaligned();
					v276 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v275);
					v277 = (((v66 as u64)) as *const u64).read_unaligned();
					v278 = (((v274 as u64)) as *const u32).read_unaligned();
					v279 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v277, v278);
					v281 = (((v279.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v276, v281);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v253 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v253.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v294 = v80.wrapping_add(52u64);
						v295 = (((v294 as u64)) as *const u32).read_unaligned();
						v296 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v295);
						v298 = (((v296.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v300 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v304 = v298.wrapping_add(128u32.wrapping_mul(v300.wrapping_mul(8u32).wrapping_add(3u32)));
						if v114 {
							v312 = 0u32;
							'l53: loop {
								v314 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v315 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v314);
								v316 = 4u32.wrapping_mul(v312);
								v319 = v315.wrapping_add(((344u32.wrapping_add(v316) as u64)));
								v320 = (((v294 as u64)) as *const u32).read_unaligned();
								v321 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v320);
								v325 = (((v321.wrapping_add(((v304.wrapping_add(v316) as u64))) as u64)) as *const u32).read_unaligned();
								(((v319 as u64)) as *mut u32).write_unaligned(v325);
								if v114 {
									v340 = v312.wrapping_add(1u32);
									if v114 {
										if ((v340 < 32u32)) {
											v312 = v340;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v328 = v80.wrapping_add(32u64);
					v329 = (((v328 as u64)) as *const u32).read_unaligned();
					v330 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v329);
					v331 = (((v66 as u64)) as *const u64).read_unaligned();
					v332 = (((v328 as u64)) as *const u32).read_unaligned();
					v333 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v331, v332);
					v335 = (((v333.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v330, v335);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v307 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v307.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v348 = v80.wrapping_add(52u64);
						v349 = (((v348 as u64)) as *const u32).read_unaligned();
						v350 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v349);
						v352 = (((v350.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v354 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v358 = v352.wrapping_add(128u32.wrapping_mul(v354.wrapping_mul(8u32).wrapping_add(4u32)));
						if v114 {
							v366 = 0u32;
							'l66: loop {
								v368 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v369 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v368);
								v370 = 4u32.wrapping_mul(v366);
								v373 = v369.wrapping_add(((344u32.wrapping_add(v370) as u64)));
								v374 = (((v348 as u64)) as *const u32).read_unaligned();
								v375 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v374);
								v379 = (((v375.wrapping_add(((v358.wrapping_add(v370) as u64))) as u64)) as *const u32).read_unaligned();
								(((v373 as u64)) as *mut u32).write_unaligned(v379);
								if v114 {
									v394 = v366.wrapping_add(1u32);
									if v114 {
										if ((v394 < 32u32)) {
											v366 = v394;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v382 = v80.wrapping_add(36u64);
					v383 = (((v382 as u64)) as *const u32).read_unaligned();
					v384 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v383);
					v385 = (((v66 as u64)) as *const u64).read_unaligned();
					v386 = (((v382 as u64)) as *const u32).read_unaligned();
					v387 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v385, v386);
					v389 = (((v387.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v384, v389);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v361 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v361.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v402 = v80.wrapping_add(52u64);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v403);
						v406 = (((v404.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v408 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v412 = v406.wrapping_add(128u32.wrapping_mul(v408.wrapping_mul(8u32).wrapping_add(5u32)));
						if v114 {
							v420 = 0u32;
							'l79: loop {
								v422 = (((v80.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v423 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v422);
								v424 = 4u32.wrapping_mul(v420);
								v427 = v423.wrapping_add(((344u32.wrapping_add(v424) as u64)));
								v428 = (((v402 as u64)) as *const u32).read_unaligned();
								v429 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v428);
								v433 = (((v429.wrapping_add(((v412.wrapping_add(v424) as u64))) as u64)) as *const u32).read_unaligned();
								(((v427 as u64)) as *mut u32).write_unaligned(v433);
								if v114 {
									v448 = v420.wrapping_add(1u32);
									if v114 {
										if ((v448 < 32u32)) {
											v420 = v448;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v436 = v80.wrapping_add(40u64);
					v437 = (((v436 as u64)) as *const u32).read_unaligned();
					v438 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v437);
					v439 = (((v66 as u64)) as *const u64).read_unaligned();
					v440 = (((v436 as u64)) as *const u32).read_unaligned();
					v441 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v439, v440);
					v443 = (((v441.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v438, v443);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v415 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v415.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v456 = v80.wrapping_add(52u64);
						v457 = (((v456 as u64)) as *const u32).read_unaligned();
						v458 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v457);
						v460 = (((v458.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v462 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v466 = v460.wrapping_add(128u32.wrapping_mul(v462.wrapping_mul(8u32).wrapping_add(6u32)));
						if v114 {
							v474 = 0u32;
							'l92: loop {
								v476 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v477 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v476);
								v478 = 4u32.wrapping_mul(v474);
								v481 = v477.wrapping_add(((344u32.wrapping_add(v478) as u64)));
								v482 = (((v456 as u64)) as *const u32).read_unaligned();
								v483 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v482);
								v487 = (((v483.wrapping_add(((v466.wrapping_add(v478) as u64))) as u64)) as *const u32).read_unaligned();
								(((v481 as u64)) as *mut u32).write_unaligned(v487);
								if v114 {
									v502 = v474.wrapping_add(1u32);
									if v114 {
										if ((v502 < 32u32)) {
											v474 = v502;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v490 = v80.wrapping_add(44u64);
					v491 = (((v490 as u64)) as *const u32).read_unaligned();
					v492 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v491);
					v493 = (((v66 as u64)) as *const u64).read_unaligned();
					v494 = (((v490 as u64)) as *const u32).read_unaligned();
					v495 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v493, v494);
					v497 = (((v495.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v492, v497);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v469 = (((v125 as u64)) as *const u32).read_unaligned();
			if ((((v469.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v510 = v80.wrapping_add(52u64);
					v511 = (((v510 as u64)) as *const u32).read_unaligned();
					v512 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v511);
					v514 = (((v512.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v516 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v520 = v514.wrapping_add(128u32.wrapping_mul(v516.wrapping_mul(8u32).wrapping_add(7u32)));
					if v114 {
						v523 = 0u32;
						'l104: loop {
							v525 = (((v80.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v526 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v525);
							v527 = 4u32.wrapping_mul(v523);
							v530 = v526.wrapping_add(((344u32.wrapping_add(v527) as u64)));
							v531 = (((v510 as u64)) as *const u32).read_unaligned();
							v532 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v531);
							v536 = (((v532.wrapping_add(((v520.wrapping_add(v527) as u64))) as u64)) as *const u32).read_unaligned();
							(((v530 as u64)) as *mut u32).write_unaligned(v536);
							if v114 {
								v551 = v523.wrapping_add(1u32);
								if v114 {
									if ((v551 < 32u32)) {
										v523 = v551;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v539 = v80.wrapping_add(48u64);
				v540 = (((v539 as u64)) as *const u32).read_unaligned();
				v541 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v540);
				v542 = (((v66 as u64)) as *const u64).read_unaligned();
				v543 = (((v539 as u64)) as *const u32).read_unaligned();
				v544 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v542, v543);
				v546 = (((v544.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v541, v546);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_retract_write_items_inner`, called.
pub(super) unsafe fn i2b484bd5de66a039(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v37: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<2>;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v147: u32;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v7 = k;
	v37 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(add64(v66, splat64(0u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(4u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(8u64 as u64)), v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v82, v83, v84) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v90 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v124 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v58, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v125 = bsl_r(v58, v124, v83);
								v127 = bsl_r(v58, ceq_r(v125, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								(v112, v113) = (v127, v125);
								break 'b18;
							} else {
								(v112, v113) = (splat(if v98 { u32::MAX } else { 0 }), v83);
								break 'b18;
							}
						}
						'b22: {
							v114 = v112;
							v115 = and_r(v58, v114);
							v116 = any(&v115);
							if v116 {
								v132 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v58, v114);
							if v116 {
								v143 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v144 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v115, 176);
								v147 = (((v143.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v148 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v144, splat(v147 as u32));
								v150 = lda_u32(add64(v148, splat64(320u64 as u64)), v115);
								v151 = bsl_r(v115, v150, v84);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v84;
								break 'b25;
							}
						}
						v155 = bsl_r(v138, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v58)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v91, a3, v156);
						if v59 {
							v159 = v82.wrapping_add(1u32);
							if v59 {
								if ((v159 < v46)) {
									(v82, v83, v84) = (v159, v113, v155);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_head_col`, called.
pub(super) unsafe fn i2bb0814957f86195(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v17: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<4>;
	let mut v154: R<4>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	'b5: {
		v1 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = 0i64;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1)] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1)] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1)] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1)] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1)] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			'b8: {
				v56 = add64(a6, splat64(324u64 as u64));
				v57 = lda_u32(v56, v1);
				v64 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v57, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v65 = i99fc047ee9f0c104(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a1, v64);
				v67 = cne_r(v65, splat(0u32 as u32));
				v68 = and_r(v1, v67);
				v69 = any(&v68);
				if v69 {
					'b9: {
						v75 = fla(cx.fp as u64 + 9216, 280);
						v76 = (l64(a0)[first(&v68)] as u64);
						v78 = eq64(a0, splat64(v76 as u64));
						v79 = bic_r(v68, v78);
						v80 = (l64(a1)[first(&v68)] as u64);
						v82 = eq64(a1, splat64(v80 as u64));
						v83 = bic_r(v68, v82);
						v84 = orr_r(v79, v83);
						v85 = (l64(a4)[first(&v68)] as u64);
						v87 = eq64(a4, splat64(v85 as u64));
						v88 = bic_r(v68, v87);
						v89 = orr_r(v84, v88);
						v90 = (l64(a6)[first(&v68)] as u64);
						v92 = eq64(a6, splat64(v90 as u64));
						v93 = bic_r(v68, v92);
						v94 = orr_r(v89, v93);
						v95 = (l64(a5)[first(&v68)] as u64);
						v97 = eq64(a5, splat64(v95 as u64));
						v98 = bic_r(v68, v97);
						v99 = orr_r(v94, v98);
						v100 = any(&v99);
						if v100 {
							i0d005b3f023a81e0(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v68, a0, a1, a4, a6, a7, a5);
							v109 = fla(cx.fp as u64 + 47104, 280);
							cpy(at((cx.fp as u64 + 9216), iota(0), 280), at((cx.fp as u64 + 47104), iota(0), 280), &v68, 280);
							break 'b9;
						} else {
							iab9f8d0ce39185aa(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v68, v76, v80, v85, v90, a7, v95);
							v113 = fla(cx.fp as u64 + 47104, 280);
							cpy(at((cx.fp as u64 + 9216), iota(0), 280), at((cx.fp as u64 + 47104), iota(0), 280), &v68, 280);
							break 'b9;
						}
					}
					v120 = i7b2a7756b65fad08(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v68, v75, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
					(v103, v104) = (v68, v120);
					break 'b8;
				} else {
					(v103, v104) = (v12, splat64(v17 as u64));
					break 'b8;
				}
			}
			v105 = bic_r(v1, v103);
			v106 = any(&v105);
			if v106 {
				'b14: {
					v122 = lda_u32(v56, v105);
					v129 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v122, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v105);
					v130 = fla(cx.fp as u64 + 18432, 168);
					v131 = fla(cx.fp as u64 + 23808, 168);
					v132 = (l64(a0)[first(&v105)] as u64);
					v134 = eq64(a0, splat64(v132 as u64));
					v135 = bic_r(v105, v134);
					v136 = (l64(a2)[first(&v105)] as u64);
					v138 = eq64(a2, splat64(v136 as u64));
					v139 = bic_r(v105, v138);
					v140 = orr_r(v135, v139);
					v141 = (l64(a3)[first(&v105)] as u64);
					v143 = eq64(a3, splat64(v141 as u64));
					v144 = bic_r(v105, v143);
					v145 = orr_r(v140, v144);
					v146 = any(&v145);
					if v146 {
						i54f397e69fb4c523(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v105, a0, a2, v129, a3);
						v150 = fla(cx.fp as u64 + 41472, 168);
						cpy(at((cx.fp as u64 + 23808), iota(0), 168), at((cx.fp as u64 + 41472), iota(0), 168), &v105, 168);
						break 'b14;
					} else {
						i85579f9cc6cc950d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v105, v132, v136, v129, v141);
						v154 = fla(cx.fp as u64 + 41472, 168);
						cpy(at((cx.fp as u64 + 23808), iota(0), 168), at((cx.fp as u64 + 41472), iota(0), 168), &v105, 168);
						break 'b14;
					}
				}
				cpy(at((cx.fp as u64 + 18432), iota(0), 168), at((cx.fp as u64 + 23808), iota(0), 168), &v105, 168);
				v164 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v129), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v105);
				v165 = v164;
				v170 = i127e7f28ea9ded6d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v105, a1, v130, v165, a6, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
				v171 = bsl_w(v105, v170, v104);
				v73 = v171;
				break 'b5;
			} else {
				v73 = v104;
				break 'b5;
			}
		} else {
			v71 = i9d5a5528e0a34e61(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}


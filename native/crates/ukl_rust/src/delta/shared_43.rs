//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_open`'s chunk of every lane.
pub(super) unsafe fn i7293e3265cc4129d(cx: Cx) {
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
	let mut v185: R<4>;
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
	let mut v204: u32;
	let mut v221: u32;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: u32;
	let mut v222: R<4>;
	let mut v223: u64;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v226: u32;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v233: R<4>;
	let mut v238: R<2>;
	let mut v239: u32;
	let mut v236: R<4>;
	let mut v272: R<2>;
	let mut v273: u32;
	let mut v406: u32;
	let mut v407: u32;
	let mut v424: u32;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: u32;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v413: R<2>;
	let mut v415: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: u32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v254: R<2>;
	let mut v256: R<4>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v261: u32;
	let mut v263: R<4>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v432: R<4>;
	let mut v437: R<2>;
	let mut v438: u32;
	let mut v435: R<4>;
	let mut v471: R<2>;
	let mut v472: u32;
	let mut v605: R<4>;
	let mut v606: u64;
	let mut v607: R<2>;
	let mut v608: u32;
	let mut v609: R<2>;
	let mut v610: u32;
	let mut v616: R<4>;
	let mut v617: u64;
	let mut v618: R<2>;
	let mut v619: u32;
	let mut v620: R<2>;
	let mut v621: u32;
	let mut v627: R<4>;
	let mut v628: u64;
	let mut v631: R<4>;
	let mut v632: u64;
	let mut v635: R<4>;
	let mut v636: u64;
	let mut v637: R<4>;
	let mut v638: R<2>;
	let mut v639: u32;
	let mut v266: R<4>;
	let mut v267: R<4>;
	let mut v270: bool;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v449: u32;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v483: u32;
	let mut v392: R<2>;
	let mut v453: R<2>;
	let mut v455: R<4>;
	let mut v458: R<4>;
	let mut v459: R<2>;
	let mut v460: u32;
	let mut v462: R<4>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v649: R<4>;
	let mut v650: u64;
	let mut v652: u32;
	let mut v654: R<2>;
	let mut v657: R<2>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v399: u32;
	let mut v400: u32;
	let mut v401: u32;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v318: R<2>;
	let mut v319: u32;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v469: bool;
	let mut v494: R<4>;
	let mut v495: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: bool;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: u32;
	let mut v591: R<2>;
	let mut v662: R<4>;
	let mut v663: R<4>;
	let mut v664: u64;
	let mut v666: u32;
	let mut v667: u64;
	let mut v669: u32;
	let mut v671: bool;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v373: u32;
	let mut v348: R<4>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v357: R<4>;
	let mut v361: u32;
	let mut v596: R<4>;
	let mut v597: R<2>;
	let mut v598: u32;
	let mut v599: u32;
	let mut v600: u32;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v517: R<2>;
	let mut v518: u32;
	let mut v676: R<4>;
	let mut v677: u64;
	let mut v679: R<2>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v364: u32;
	let mut v365: u32;
	let mut v519: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v528: u32;
	let mut v682: R<4>;
	let mut v684: u32;
	let mut v685: u64;
	let mut v687: R<4>;
	let mut v688: u64;
	let mut v690: u32;
	let mut v691: R<4>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: u64;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v371: u32;
	let mut v532: R<4>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v540: R<4>;
	let mut v541: R<2>;
	let mut v572: u32;
	let mut v547: R<4>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v556: R<4>;
	let mut v560: u32;
	let mut v704: R<4>;
	let mut v708: R<4>;
	let mut v384: u32;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v563: u32;
	let mut v564: u32;
	let mut v713: u64;
	let mut v714: u32;
	let mut v715: bool;
	let mut v567: u64;
	let mut v568: u32;
	let mut v570: u32;
	let mut v723: R<2>;
	let mut v719: u32;
	let mut v721: R<2>;
	let mut v583: u32;
	let mut v725: i32;
	let mut v729: R<4>;
	let mut v730: bool;
	let mut v737: R<4>;
	let mut v741: R<4>;
	let mut v733: u32;
	let mut v734: bool;
	let mut v752: R<2>;
	let mut v748: u32;
	let mut v750: R<2>;
	let mut v754: i32;
	let mut v758: R<4>;
	let mut v759: bool;
	let mut v763: R<4>;
	let mut v767: R<4>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v92 = (cx.fp as u64 + 102400);
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v15, v13, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v15, v13, v95);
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
				v161 = fla(cx.fp as u64 + 29184, 216);
				v162 = fla(cx.fp as u64 + 36096, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v89, v103, v106, false);
				v164 = fla(cx.fp as u64 + 105472, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 105472), iota(0), 216), &v9, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v9, 216);
				v167 = fla(cx.fp as u64 + 43008, 64);
				v168 = v103.wrapping_add(4u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v89, v169);
				v171 = fla(cx.fp as u64 + 29396, 216);
				v172 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v173 = (((cx.fp as u64 + 29396).wrapping_add(first(&v9) as u64 * 216)) as *const u32).read_unaligned();
				v174 = fla(cx.fp as u64 + 45056, 64);
				v176 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v177 = bic_r(v9, v176);
				v178 = any(&v177);
				if v178 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, splat64(v170 as u64), splat(v173 as u32));
					v181 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i985309f64880d564(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v170, v173);
					v185 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b32: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v9, 64);
				v189 = (((v168 as u64)) as *const u32).read_unaligned();
				v190 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v89, v189);
				v191 = fla(cx.fp as u64 + 85504, 64);
				cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v9, 64);
				v193 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v194 = (((cx.fp as u64 + 85504).wrapping_add(first(&v9) as u64 * 64)) as *const u64).read_unaligned();
				v195 = fla(cx.fp as u64 + 85532, 64);
				v196 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
				v197 = (((cx.fp as u64 + 85532).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				v198 = fla(cx.fp as u64 + 85516, 64);
				v199 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v200 = (((cx.fp as u64 + 85516).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v200)) {
					(v203, v204) = (0u32, 0u32);
					'l31: loop {
						'b49: {
							v205 = add_r(splat(v203 as u32), v87);
							v207 = clt_r(v205, splat(v200 as u32));
							v208 = bic_r(v9, v207);
							v210 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v205));
							v212 = add64(splat64(v194 as u64), cat_w(v210, R([vdupq_n_u32(0); 2])));
							v213 = ld_u32(base_on(&v207, 0u64.wrapping_add((v194 as u64))), ix_on(v207, v210), 1);
							v214 = bsl_r(v208, splat(0u32 as u32), v213);
							v215 = fla(cx.fp as u64 + 92160, 8);
							v216 = and_r(v87, splat(7));
							v217 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
							v218 = v88.checked_div(8u32).unwrap_or(0);
							if ((v218 <= 1u32)) {
								v233 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
								(v238, v239) = (v214, 1u32);
								'l37: loop {
									v240 = { let v = words2(v238); let l = words2(splat(v239 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v241 = iota(cx.lid0 % 32);
									v243 = cge_r(v241, splat(v239 as u32));
									v244 = bic_r(v9, v243);
									v245 = bsl_r(v244, v238, v240);
									v247 = cge_r(v216, splat(v239 as u32));
									v249 = bsl_r(v247, add_r(v238, v245), v238);
									v250 = v239.wrapping_shl(1u32 as u32);
									if ((v250 < 8u32)) {
										(v238, v239) = (v249, v250);
										continue 'l37;
									} else {
										v254 = { let v = words2(v249); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v254; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
										v256 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v249, v214), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v259 = fla(cx.fp as u64 + 94980, 8);
										v260 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
										v261 = (((cx.fp as u64 + 95232).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v261 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v263 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										break 'b49;
									}
								}
							} else {
								v236 = fla(cx.fp as u64 + 95232, 4);
								(v272, v273) = (v214, 1u32);
								'l38: loop {
									v274 = { let v = words2(v272); let l = words2(splat(v273 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v275 = iota(cx.lid0 % 32);
									v277 = cge_r(v275, splat(v273 as u32));
									v278 = bic_r(v9, v277);
									v279 = bsl_r(v278, v272, v274);
									v281 = cge_r(v216, splat(v273 as u32));
									v283 = bsl_r(v281, add_r(v272, v279), v272);
									v284 = v273.wrapping_shl(1u32 as u32);
									if ((v284 < 8u32)) {
										(v272, v273) = (v283, v284);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<2> = v283; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
											v290 = ceq_r(v216, splat(7u32 as u32));
											v291 = any(&v290);
											if v291 {
												v295 = add64(splat64(v42 as u64), mul64(cat_w(v217, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v296 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(v217); stj_u32(v290, v296, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v218 <= 8u32)) {
												v304 = clt_r(v216, splat(v218 as u32));
												v305 = bic_r(v9, v304);
												v309 = ld_u32(base_on(&v304, 0u64.wrapping_add((v42 as u64))), ix_on(v304, v216), 4);
												v310 = bsl_r(v305, splat(0u32 as u32), v309);
												(v318, v319) = (v310, 1u32);
												'l73: loop {
													v320 = { let v = words2(v318); let l = words2(splat(v319 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v322 = cge_r(v275, splat(v319 as u32));
													v323 = bic_r(v9, v322);
													v324 = bsl_r(v323, v318, v320);
													v326 = cge_r(v216, splat(v319 as u32));
													v328 = bsl_r(v326, add_r(v318, v324), v318);
													v329 = v319.wrapping_shl(1u32 as u32);
													if ((v329 < 8u32)) {
														(v318, v319) = (v328, v329);
														continue 'l73;
													} else {
														v333 = fla(cx.fp as u64 + 94976, 8);
														v334 = sub_r(v328, v310);
														v336 = { let v = words2(v334); let l = words2(and_r(v217, splat(7u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v337 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v336, v337), v214), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v341 = fla(cx.fp as u64 + 94980, 8);
														v342 = { let v = words2(v328); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v342, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v118 {
														'b94: {
															if v118 {
																if ((0u32 < v218)) {
																	(v364, v365) = (0u32, 0u32);
																	'l102: loop {
																		v368 = v42.wrapping_add((((v364 as u64)).wrapping_mul(4u64)));
																		v369 = (((v368 as u64)) as *const u32).read_unaligned();
																		(((v368 as u64)) as *mut u32).write_unaligned(v365);
																		v371 = v365.wrapping_add(v369);
																		if v118 {
																			v384 = v364.wrapping_add(1u32);
																			if v118 {
																				if ((v384 < v218)) {
																					(v364, v365) = (v384, v371);
																					continue 'l102;
																				} else {
																					v373 = v371;
																					break 'b94;
																				}
																			} else {
																				v373 = v371;
																				break 'b94;
																			}
																		} else {
																			v373 = v371;
																			break 'b94;
																		}
																	}
																} else {
																	v373 = 0u32;
																	break 'b94;
																}
															} else {
																v373 = 0u32;
																break 'b94;
															}
														}
														(((v42.wrapping_add((((v218 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v373);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v348 = fla(cx.fp as u64 + 94976, 8);
												v352 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v217, 4);
												v353 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v352, v353), v214), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v357 = fla(cx.fp as u64 + 94980, 8);
												v361 = (((v42.wrapping_add((((v218 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v361 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b91;
											}
										}
										v314 = fla(cx.fp as u64 + 94976, 8);
										v315 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v266 = fla(cx.fp as u64 + 96256, 8);
							v267 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v9, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v9, 8);
							v270 = any(&v207);
							if v270 {
								v392 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words2(v210); stj_u32(v207, add_r(splat(v204 as u32), v392), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v397 = fla(cx.fp as u64 + 92164, 8);
						v398 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v399 = (((cx.fp as u64 + 92164).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
						v400 = v204.wrapping_add(v399);
						v401 = v203.wrapping_add(v88);
						if ((v401 < v200)) {
							(v203, v204) = (v401, v400);
							continue 'l31;
						} else {
							v221 = v400;
							break 'b32;
						}
					}
				} else {
					v221 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v222 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v223 = (((cx.fp as u64 + 85504).wrapping_add(first(&v9) as u64 * 64)) as *const u64).read_unaligned();
				v224 = fla(cx.fp as u64 + 85536, 64);
				v225 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
				v226 = (((cx.fp as u64 + 85536).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				v227 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v228 = (((cx.fp as u64 + 85516).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v228)) {
					(v406, v407) = (0u32, 0u32);
					'l39: loop {
						'b67: {
							v408 = add_r(splat(v406 as u32), v87);
							v410 = clt_r(v408, splat(v228 as u32));
							v411 = bic_r(v9, v410);
							v413 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v408));
							v415 = add64(splat64(v223 as u64), cat_w(v413, R([vdupq_n_u32(0); 2])));
							v416 = ld_u32(base_on(&v410, 0u64.wrapping_add((v223 as u64))), ix_on(v410, v413), 1);
							v417 = bsl_r(v411, splat(0u32 as u32), v416);
							v418 = fla(cx.fp as u64 + 92160, 8);
							v419 = and_r(v87, splat(7));
							v420 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
							v421 = v88.checked_div(8u32).unwrap_or(0);
							if ((v421 <= 1u32)) {
								v432 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
								(v437, v438) = (v417, 1u32);
								'l52: loop {
									v439 = { let v = words2(v437); let l = words2(splat(v438 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v440 = iota(cx.lid0 % 32);
									v442 = cge_r(v440, splat(v438 as u32));
									v443 = bic_r(v9, v442);
									v444 = bsl_r(v443, v437, v439);
									v446 = cge_r(v419, splat(v438 as u32));
									v448 = bsl_r(v446, add_r(v437, v444), v437);
									v449 = v438.wrapping_shl(1u32 as u32);
									if ((v449 < 8u32)) {
										(v437, v438) = (v448, v449);
										continue 'l52;
									} else {
										v453 = { let v = words2(v448); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v453; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
										v455 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v448, v417), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v458 = fla(cx.fp as u64 + 94980, 8);
										v459 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
										v460 = (((cx.fp as u64 + 95232).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v460 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v462 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										break 'b67;
									}
								}
							} else {
								v435 = fla(cx.fp as u64 + 95232, 4);
								(v471, v472) = (v417, 1u32);
								'l53: loop {
									v473 = { let v = words2(v471); let l = words2(splat(v472 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v474 = iota(cx.lid0 % 32);
									v476 = cge_r(v474, splat(v472 as u32));
									v477 = bic_r(v9, v476);
									v478 = bsl_r(v477, v471, v473);
									v480 = cge_r(v419, splat(v472 as u32));
									v482 = bsl_r(v480, add_r(v471, v478), v471);
									v483 = v472.wrapping_shl(1u32 as u32);
									if ((v483 < 8u32)) {
										(v471, v472) = (v482, v483);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<2> = v482; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(4 * r), v.0[r]); } }
											v489 = ceq_r(v419, splat(7u32 as u32));
											v490 = any(&v489);
											if v490 {
												v494 = add64(splat64(v42 as u64), mul64(cat_w(v420, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v495 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(v420); stj_u32(v489, v495, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b112: {
											if ((v421 <= 8u32)) {
												v503 = clt_r(v419, splat(v421 as u32));
												v504 = bic_r(v9, v503);
												v508 = ld_u32(base_on(&v503, 0u64.wrapping_add((v42 as u64))), ix_on(v503, v419), 4);
												v509 = bsl_r(v504, splat(0u32 as u32), v508);
												(v517, v518) = (v509, 1u32);
												'l97: loop {
													v519 = { let v = words2(v517); let l = words2(splat(v518 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v521 = cge_r(v474, splat(v518 as u32));
													v522 = bic_r(v9, v521);
													v523 = bsl_r(v522, v517, v519);
													v525 = cge_r(v419, splat(v518 as u32));
													v527 = bsl_r(v525, add_r(v517, v523), v517);
													v528 = v518.wrapping_shl(1u32 as u32);
													if ((v528 < 8u32)) {
														(v517, v518) = (v527, v528);
														continue 'l97;
													} else {
														v532 = fla(cx.fp as u64 + 94976, 8);
														v533 = sub_r(v527, v509);
														v535 = { let v = words2(v533); let l = words2(and_r(v420, splat(7u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v536 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v535, v536), v417), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v540 = fla(cx.fp as u64 + 94980, 8);
														v541 = { let v = words2(v527); let l = words2(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v541, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b112;
													}
												}
											} else {
												'b107: {
													if v118 {
														'b115: {
															if v118 {
																if ((0u32 < v421)) {
																	(v563, v564) = (0u32, 0u32);
																	'l119: loop {
																		v567 = v42.wrapping_add((((v563 as u64)).wrapping_mul(4u64)));
																		v568 = (((v567 as u64)) as *const u32).read_unaligned();
																		(((v567 as u64)) as *mut u32).write_unaligned(v564);
																		v570 = v564.wrapping_add(v568);
																		if v118 {
																			v583 = v563.wrapping_add(1u32);
																			if v118 {
																				if ((v583 < v421)) {
																					(v563, v564) = (v583, v570);
																					continue 'l119;
																				} else {
																					v572 = v570;
																					break 'b115;
																				}
																			} else {
																				v572 = v570;
																				break 'b115;
																			}
																		} else {
																			v572 = v570;
																			break 'b115;
																		}
																	}
																} else {
																	v572 = 0u32;
																	break 'b115;
																}
															} else {
																v572 = 0u32;
																break 'b115;
															}
														}
														(((v42.wrapping_add((((v421 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v572);
														break 'b107;
													} else {
														break 'b107;
													}
												}
												v547 = fla(cx.fp as u64 + 94976, 8);
												v551 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v420, 4);
												v552 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v551, v552), v417), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v556 = fla(cx.fp as u64 + 94980, 8);
												v560 = (((v42.wrapping_add((((v421 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v560 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b112;
											}
										}
										v513 = fla(cx.fp as u64 + 94976, 8);
										v514 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v465 = fla(cx.fp as u64 + 96256, 8);
							v466 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v9, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v9, 8);
							v469 = any(&v410);
							if v469 {
								v591 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words2(v413); stj_u32(v410, add_r(splat(v407 as u32), v591), |j| ((0u64.wrapping_add((v223 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v596 = fla(cx.fp as u64 + 92164, 8);
						v597 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v598 = (((cx.fp as u64 + 92164).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
						v599 = v407.wrapping_add(v598);
						v600 = v406.wrapping_add(v88);
						if ((v600 < v228)) {
							(v406, v407) = (v600, v599);
							continue 'l39;
						} else {
							v424 = v599;
							break 'b40;
						}
					}
				} else {
					v424 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v425 = cne_r(v87, splat(0u32 as u32));
				v426 = v425;
				v427 = bic_r(v9, v426);
				v428 = any(&v427);
				if v428 {
					v605 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v606 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v607 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
					v608 = (((cx.fp as u64 + 85532).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					v609 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v610 = (((cx.fp as u64 + 85516).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					(((v606.wrapping_add(((v608.wrapping_add(4u32.wrapping_mul(v610)) as u64))) as u64)) as *mut u32).write_unaligned(v221);
					v616 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v617 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v618 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
					v619 = (((cx.fp as u64 + 85536).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					v620 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v621 = (((cx.fp as u64 + 85516).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					(((v617.wrapping_add(((v619.wrapping_add(4u32.wrapping_mul(v621)) as u64))) as u64)) as *mut u32).write_unaligned(v424);
					v627 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v628 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					(((v628.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v221);
					v631 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v632 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					(((v632.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v424);
					v635 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v636 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v637 = fla(cx.fp as u64 + 85552, 64);
					v638 = ld_u32(((cx.fp as u64 + 85552)) as *const u8, iota(0), 64);
					v639 = (((cx.fp as u64 + 85552).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					(((v636.wrapping_add(((v639.wrapping_add(4u32.wrapping_mul(v221)) as u64))) as u64)) as *mut u32).write_unaligned(v424);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v428 {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v427, 64);
					v649 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v650 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v652 = (((v650.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v654 = bsl_r(v427, splat(if ((v652 != 0u32)) { u32::MAX } else { 0 }), v425);
					v657 = v654;
					break 'b70;
				} else {
					v657 = v425;
					break 'b70;
				}
			}
			v658 = v657;
			v659 = bic_r(v9, v658);
			v660 = any(&v659);
			if v660 {
				v662 = fla(cx.fp as u64 + 29376, 216);
				v663 = ld_u64(((cx.fp as u64 + 29376)) as *const u8, iota(0), 216);
				v664 = (((cx.fp as u64 + 29376).wrapping_add(first(&v659) as u64 * 216)) as *const u64).read_unaligned();
				v666 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v667 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v89, v666);
				v669 = (((v106.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v671 = i7cd0d5145186c426(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v664, v667, v669, v190.wrapping_add(432u64));
				if ((!v671)) {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v659, 64);
					v676 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v677 = (((cx.fp as u64 + 85504).wrapping_add(first(&v659) as u64 * 64)) as *const u64).read_unaligned();
					{ let a = [(v677.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); let b = bits(&v659); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					return;
				} else {
					if v660 {
						'b116: {
							v682 = fla(cx.fp as u64 + 47360, 104);
							v684 = (((v103.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v685 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v89, v684);
							cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v659, 64);
							v687 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
							v688 = (((cx.fp as u64 + 85504).wrapping_add(first(&v659) as u64 * 64)) as *const u64).read_unaligned();
							v690 = (((v688.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v691 = fla(cx.fp as u64 + 50688, 104);
							v693 = splat(if ((v685 == v685)) { u32::MAX } else { 0 });
							v694 = bic_r(v659, v693);
							v695 = (l64(v161)[first(&v659)] as u64);
							v697 = eq64(v161, splat64(v695 as u64));
							v698 = bic_r(v659, v697);
							v699 = orr_r(v694, v698);
							v700 = any(&v699);
							if v700 {
								ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, splat64(v685 as u64), v161, splat(v690 as u32));
								v704 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v659, 104);
								break 'b116;
							} else {
								ib3cf90b7ab0e3e3d(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v685, v695, v690);
								v708 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v659, 104);
								break 'b116;
							}
						}
						'b126: {
							cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v659, 104);
							i2578f472ba3d570d(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, v167, v190, v682, 2u32, v114);
							v713 = v114.wrapping_add(360u64);
							v714 = (((v713 as u64)) as *const u32).read_unaligned();
							v715 = (v714 != 0u32);
							if v715 {
								v723 = splat(if v715 { u32::MAX } else { 0 });
								break 'b126;
							} else {
								v719 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v721 = bsl_r(v659, splat(if ((v719 != 0u32)) { u32::MAX } else { 0 }), splat(if v715 { u32::MAX } else { 0 }));
								v723 = v721;
								break 'b126;
							}
						}
						'b135: {
							v725 = (words2(and_r(v723, splat(1)))[first(&v659)] as i32);
							if ((!((v725 != 0)))) {
								'b136: {
									v729 = fla(cx.fp as u64 + 54016, 480);
									v730 = any(&v698);
									if v730 {
										id224198eafefe7b2(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, splat64(v190 as u64));
										v737 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
										break 'b136;
									} else {
										ic1a03c0c5938e735(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v695, v190);
										v741 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
										break 'b136;
									}
								}
								i9b158693edd86de6(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v190, v729, v114);
								break 'b135;
							} else {
								break 'b135;
							}
						}
						'b139: {
							v733 = (((v713 as u64)) as *const u32).read_unaligned();
							v734 = (v733 != 0u32);
							if v734 {
								v752 = splat(if v734 { u32::MAX } else { 0 });
								break 'b139;
							} else {
								v748 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v750 = bsl_r(v659, splat(if ((v748 != 0u32)) { u32::MAX } else { 0 }), splat(if v734 { u32::MAX } else { 0 }));
								v752 = v750;
								break 'b139;
							}
						}
						v754 = (words2(and_r(v752, splat(1)))[first(&v659)] as i32);
						if ((!((v754 != 0)))) {
							'b144: {
								v758 = fla(cx.fp as u64 + 69376, 480);
								v759 = any(&v698);
								if v759 {
									id224198eafefe7b2(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, splat64(v190 as u64));
									v763 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
									break 'b144;
								} else {
									ic1a03c0c5938e735(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v695, v190);
									v767 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
									break 'b144;
								}
							}
							i51644e7000f732ef(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, v190, v758, v114);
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

/// `house_probe_items_inner`, called.
pub(super) unsafe fn i72d1048794610d2c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_kind`, called.
pub(super) unsafe fn i72d76fce1d281a07(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<2>;
	let mut v15: R<4>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = i42210352887f9cb8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v9, v14, 4u32);
	return v15;
}

/// `span_set`, called.
pub(super) unsafe fn i72eb74a75d520862(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), splat64(v13 as u64));
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words2(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v0)] as u32));
	return ;
}

/// `ch_stratum`, called.
pub(super) unsafe fn i72f58aa3f8fffe44(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(204u64 as u64));
			v14 = lda_u32(v13, v0);
			v16 = ceq_r(v14, splat(4294967295u32 as u32));
			v17 = and_r(v0, v16);
			v18 = bic_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v25 = lda_u32(v13, v18);
					v26 = (words2(v25)[first(&v18)] as u32);
					v27 = i444e41664ef9a2cf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v18, a0, v26, 0u32, a1);
					v29 = ceq_r(v27, splat(4294967295u32 as u32));
					v30 = bic_r(v18, v29);
					v31 = any(&v30);
					if v31 {
						v34 = lda_u32(v13, v30);
						v35 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v30, a0, v34, v27, splat(1u32 as u32));
						v37 = bsl_r(v30, (lo::<2, 4>(v35)), splat(4294967295u32 as u32));
						v40 = v37;
						break 'b8;
					} else {
						v40 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v41 = bsl_r(v18, v40, splat(4294967295u32 as u32));
				v23 = v41;
				break 'b5;
			} else {
				v23 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v21 = icca73e4fae686e95(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `refs_header_inner`, called.
pub(super) unsafe fn i7374b951931a2a7c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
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
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v109 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i9ea3d6a1763f9dd0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 30u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_pass_count`'s chunk of every lane.
pub(super) unsafe fn i738da095faaa8bd4(cx: Cx) {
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
	i1961edcdd9ff0a2d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_pattern_insert`, called.
pub(super) unsafe fn i73945fe00172c21e(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: bool;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v61: u32;
	let mut v55: bool;
	let mut v56: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27, v28) = (v1, v23, v16, v7);
	'l1: loop {
		'b4: {
			v30 = a1.wrapping_add(8u32.wrapping_mul(v26));
			v32 = a0.wrapping_add(((v30 as u64)));
			v33 = (((base_on(&v25, (v32 as u64)) as u64)) as *const u32).read_unaligned();
			v36 = a0.wrapping_add(((v30.wrapping_add(4u32) as u64)));
			v37 = (((base_on(&v25, (v36 as u64)) as u64)) as *const u32).read_unaligned();
			if ((v33 == 0u32)) {
				if any(&v25) { (((v32 as u64)) as *mut u32).write_unaligned(a3); }
				if any(&v25) { (((v36 as u64)) as *mut u32).write_unaligned(a4); }
				v42 = if any(&v25) { true } else { v27 };
				v43 = orr_r(v28, v25);
				(v47, v48) = (v43, v42);
				break 'b4;
			} else {
				if ((v33 == a3)) {
					if ((v37 == a4)) {
						v55 = if any(&v25) { false } else { v27 };
						v56 = orr_r(v28, v25);
						(v47, v48) = (v56, v55);
						break 'b4;
					} else {
						(v47, v48) = (v28, v27);
						break 'b4;
					}
				} else {
					(v47, v48) = (v28, v27);
					break 'b4;
				}
			}
		}
		v49 = bic_r(v25, v47);
		v50 = any(&v49);
		if v50 {
			v61 = if any(&v49) { ((v26.wrapping_add(1u32) & v22)) } else { v26 };
			if v50 {
				(v25, v26, v27, v28) = (v49, v61, v48, v47);
				continue 'l1;
			} else {
				return v48;
			}
		} else {
			return v48;
		}
	}
}

/// `po_rows`, called.
pub(super) unsafe fn i73b6b848b8790e27(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = (l64(a1)[first(&v1)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			v18 = fla(cx.fp as u64 + 9216, 4);
			v19 = fla(cx.fp as u64 + 9472, 4);
			v20 = i27d00fd113d80dd4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, splat(a2 as u32), v18, v19);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v1, v22);
			v24 = bic_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(4 * r))));
					v33 = cne_r(v31, splat(4294967295u32 as u32));
					v34 = and_r(v24, v33);
					v35 = bic_r(v24, v33);
					v36 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(4 * r))));
					v37 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 9216)) as *const u32).add(4 * r))));
					v38 = bsl_r(v35, v37, v36);
					v40 = ceq_r(v38, splat(4294967295u32 as u32));
					v41 = bic_r(v24, v40);
					v42 = any(&v41);
					if v42 {
						v45 = i5debe878ef9c7b97(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v41, a0, v38, splat64(0u64 as u64), splat(0u32 as u32));
						v46 = bsl_w(v41, v45, splat64(0u64 as u64));
						v49 = v46;
						break 'b8;
					} else {
						v49 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				v50 = bsl_w(v24, v49, splat64(0u64 as u64));
				v29 = v50;
				break 'b5;
			} else {
				v29 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v27 = i86e91304f52545c5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, v11, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `stats_of`, called.
pub(super) unsafe fn i73f047181c8b16e8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v4: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v66: u32;
	let mut v67: R<4>;
	let mut v69: u64;
	let mut v70: R<4>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v91: bool;
	let mut v93: u32;
	let mut v73: R<4>;
	'b3: {
		v4 = k;
		v19 = lda_u64(add64(a0, splat64(184u64 as u64)), v4);
		v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v4);
		v22 = fla(cx.fp as u64 + 7168, 288);
		v23 = add64(v22, splat64(40u64 as u64));
		v24 = fla(cx.fp as u64 + 16640, 248);
		v25 = (l64(a0)[first(&v4)] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = (l64(a1)[first(&v4)] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v4, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			ia868294bbf9e0502(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, a0, a1);
			v37 = fla(cx.fp as u64 + 51712, 248);
			cpy(at((cx.fp as u64 + 16640), iota(0), 248), at((cx.fp as u64 + 51712), iota(0), 248), &v4, 248);
			break 'b3;
		} else {
			i81b40c7811845cb2(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v25, v29);
			v41 = fla(cx.fp as u64 + 51712, 248);
			cpy(at((cx.fp as u64 + 16640), iota(0), 248), at((cx.fp as u64 + 51712), iota(0), 248), &v4, 248);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 7168).wrapping_add(40u64), iota(0), 288), at((cx.fp as u64 + 16640), iota(0), 248), &v4, 248);
	v46 = lda_u64(add64(a1, splat64(336u64 as u64)), v4);
	{ let i = words2(iota(0)); stj_u32(v4, (lo::<2, 4>(v46)), |j| (((cx.fp as u64 + 7168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 7172, 288);
	v51 = lda_u64(add64(a1, splat64(344u64 as u64)), v4);
	{ let i = words2(iota(0)); stj_u32(v4, (lo::<2, 4>(v51)), |j| (((cx.fp as u64 + 7172)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v54 = fla(cx.fp as u64 + 7176, 288);
	v56 = lda_u64(add64(a1, splat64(352u64 as u64)), v4);
	{ let i = words2(iota(0)); stj_u32(v4, (lo::<2, 4>(v56)), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v59 = fla(cx.fp as u64 + 7180, 288);
	{ let i = words2(iota(0)); stj_u32(v4, v21, |j| (((cx.fp as u64 + 7180)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v61 = fla(cx.fp as u64 + 7184, 288);
	{ let i = words2(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v63 = fla(cx.fp as u64 + 7188, 288);
	{ let i = words2(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64 + 7188)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v66 = 0u32;
	'l4: loop {
		'b7: {
			v67 = add64(v22, splat64(24u64 as u64));
			v69 = ((v66 as u64)).wrapping_mul(4u64);
			v70 = add64(v67, splat64(v69 as u64));
			if ((v66 == 0u32)) {
				v76 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v23);
				v86 = v76;
				break 'b7;
			} else {
				v79 = ld_u32(((cx.fp as u64 + 7168).wrapping_add((v69 as u64))) as *const u8, iota(0), 288);
				v84 = lda_u32(add64(a1, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v86 = v84;
				break 'b7;
			}
		}
		'b12: {
			{ let i = words2(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v86, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64 + 7168).wrapping_add(24u64).wrapping_add((v69 as u64))).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
			v91 = any(&v4);
			if v91 {
				v93 = v66.wrapping_add(1u32);
				if v91 {
					if ((v93 < 3u32)) {
						v66 = v93;
						continue 'l4;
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
		v73 = fla(cx.fp as u64 + 25088, 288);
		cpy(at((cx.fp as u64 + 25088), iota(0), 288), at((cx.fp as u64 + 7168), iota(0), 288), &v4, 288);
		return ;
	}
}

/// `wave_semi_scan_items_inner`, called.
pub(super) unsafe fn i73f26f3dda3876e5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_put`, called.
pub(super) unsafe fn i740cb5224daebd64(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: i32, a5: u32, a6: u32) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v63: R<2>;
	let mut v54: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v65: bool;
	let mut v67: u32;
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
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v63, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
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
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words2(v34); stj_u32(v2, mul_r(v44, splat(a4 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	if ((a5 != 4294967295u32)) {
		v76 = 4u32.wrapping_mul(4u32.wrapping_add(a5));
		v77 = add_r(v24, splat(v76 as u32));
		{ let i = words2(v77); stj_u32(v2, splat(a6 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `wv_xvalue`, called.
pub(super) unsafe fn i742e7a3e65cef3e2(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v18: u32;
	let mut v21: i64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v21 = 0i64;
		v24 = (l64(a0)[first(&v1)] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = and_r(a1, splat(255u32 as u32));
				v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v33 = add64(a0, splat64(176u64 as u64));
				v34 = lda_u64(v33, v1);
				v35 = add64(a0, splat64(192u64 as u64));
				v36 = lda_u64(v35, v1);
				v37 = lda_u64(v35, v1);
				v38 = add64(a0, splat64(200u64 as u64));
				v39 = lda_u32(v38, v1);
				v41 = lda_u32(add64(v37, splat64(324u64 as u64)), v1);
				v48 = lda_u32(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v41, v39), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v49 = i378953154b9377fb(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v34, v48, v30);
				v50 = add64(a0, splat64(184u64 as u64));
				v51 = lda_u64(v50, v1);
				v52 = lda_u64(v33, v1);
				v56 = lda_u32(add64(v52, cat_w(add_r(v49, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
				v57 = ife10b38941e68c64(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v51, v56);
				v58 = lda_u64(v33, v1);
				v60 = cat_w(add_r(v49, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v62 = lda_u32(add64(v58, v60), v1);
				v66 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v67 = and_r(v1, v66);
				v68 = bic_r(v1, v66);
				v69 = any(&v67);
				if v69 {
					v75 = lda_u64(v50, v67);
					v77 = ia1fba282ddb0c832(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v67, v75, add64(a0, splat64(208u64 as u64)), v57);
					v80 = v77;
					break 'b6;
				} else {
					v80 = splat(v18 as u32);
					break 'b6;
				}
			}
			'b9: {
				v81 = bsl_r(v68, splat(4294967295u32 as u32), v80);
				v83 = cne_r(v81, splat(4294967295u32 as u32));
				v84 = and_r(v1, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = fla(cx.fp as u64 + 17920, 48);
					cpy(at((cx.fp as u64 + 17920), iota(0), 48), l64(v87), &v84, 48);
					v90 = ld_u64(((cx.fp as u64 + 17920)) as *const u8, iota(0), 48);
					v91 = fla(cx.fp as u64 + 17944, 48);
					v92 = ld_u32(((cx.fp as u64 + 17944)) as *const u8, iota(0), 48);
					v97 = lda_u32(add64(v90, mul64(cat_w(add_r(v92, v81), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v84);
					v98 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v84, a0, v97);
					v99 = lda_u64(v35, v84);
					v100 = lda_u64(v35, v84);
					v101 = lda_u32(v38, v84);
					v102 = add_r(splat(4u32 as u32), v30);
					v104 = lda_u32(add64(v100, splat64(324u64 as u64)), v84);
					v111 = lda_u32(add64(v99, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, v101), v102))), R([vdupq_n_u32(0); 2]))), v84);
					v112 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v84, v98, v111, v32);
					(v115, v116) = (v84, v112);
					break 'b9;
				} else {
					(v115, v116) = (v4, splat64(v21 as u64));
					break 'b9;
				}
			}
			v117 = bic_r(v1, v115);
			v118 = any(&v117);
			if v118 {
				'b14: {
					v120 = lda_u64(v35, v117);
					v121 = lda_u64(v35, v117);
					v122 = lda_u32(v38, v117);
					v124 = lda_u32(add64(v121, splat64(324u64 as u64)), v117);
					v131 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v117);
					v132 = v131;
					v133 = lda_u64(v33, v117);
					v135 = lda_u32(add64(v133, v60), v117);
					v138 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v139 = v138;
					v140 = and_r(v117, v139);
					v141 = any(&v140);
					if v141 {
						v144 = lda_u64(v33, v140);
						v146 = lda_u32(add64(v144, v60), v140);
						v150 = bsl_r(v140, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v138);
						v153 = v150;
						break 'b14;
					} else {
						v153 = v138;
						break 'b14;
					}
				}
				'b17: {
					v154 = v153;
					v155 = and_r(v117, v154);
					v157 = bsl_r(v155, sub_r(R([vdupq_n_u32(0); 2]), v132), v132);
					v158 = lda_u64(v35, v117);
					v159 = lda_u64(v35, v117);
					v160 = lda_u32(v38, v117);
					v161 = add_r(splat(4u32 as u32), v30);
					v163 = lda_u32(add64(v159, splat64(324u64 as u64)), v117);
					v170 = lda_u32(add64(v158, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v163, v160), v161))), R([vdupq_n_u32(0); 2]))), v117);
					v171 = lda_u64(v50, v117);
					v172 = add64(a0, splat64(208u64 as u64));
					v173 = ide3fa496e19242bc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v117, v171, v172, v57);
					v175 = cne_r(and_r(v170, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v178 = and_r(v175, cne_r(v173, splat(4294967295u32 as u32)));
					v179 = and_r(v117, v178);
					v180 = any(&v179);
					if v180 {
						v182 = i6eb1a00775c1b1a0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v179, a0, v172, v173, v170, v32);
						v183 = bsl_w(v179, v182, v116);
						v184 = orr_r(v115, v179);
						(v187, v188) = (v184, v183);
						break 'b17;
					} else {
						(v187, v188) = (v115, v116);
						break 'b17;
					}
				}
				v189 = bic_r(v117, v187);
				v190 = any(&v189);
				if v190 {
					v192 = lda_u64(v33, v189);
					v194 = lda_u32(add64(v192, v60), v189);
					v197 = ib78626ddcbee4117(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v189, a0, v57, and_r(R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v157);
					v198 = lda_u64(v50, v189);
					v199 = i27b38611dbea3e94(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v189, a0, v198, v57, v197, v170, v32);
					v200 = bsl_w(v189, v199, v188);
					v73 = v200;
					break 'b5;
				} else {
					v73 = v188;
					break 'b5;
				}
			} else {
				v73 = v116;
				break 'b5;
			}
		} else {
			v71 = ibb8a0960b8fde5c6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `enc_join`, called.
pub(super) unsafe fn i7433b4b38fe57be6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v4: R<2>;
	let mut v33: u64;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: i64;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<4>;
	let mut v63: u64;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v82: bool;
	let mut v77: u32;
	let mut v79: u32;
	let mut v83: R<4>;
	let mut v84: bool;
	let mut v90: u32;
	let mut v225: R<4>;
	let mut v223: R<4>;
	let mut v93: i64;
	let mut v97: i64;
	let mut v98: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: i64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: i64;
	let mut v125: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v157: R<4>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v227: R<4>;
	let mut v165: R<4>;
	let mut v169: u64;
	let mut v235: R<4>;
	let mut v230: R<4>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v173: R<4>;
	let mut v174: u64;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v246: R<2>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v252: R<2>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v258: R<2>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v264: R<2>;
	let mut v266: R<4>;
	let mut v267: R<4>;
	let mut v268: R<4>;
	let mut v270: R<2>;
	let mut v272: R<4>;
	let mut v273: R<4>;
	let mut v275: R<2>;
	let mut v277: R<4>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v290: R<2>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v295: R<2>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v302: R<4>;
	let mut v181: R<4>;
	let mut v185: u64;
	let mut v306: u32;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: u64;
	let mut v201: u64;
	let mut v202: R<4>;
	let mut v210: bool;
	let mut v208: bool;
	let mut v211: bool;
	let mut v213: u32;
	'b4: {
		v4 = k;
		v33 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v40 = fla(cx.fp as u64 + 13056, 88);
		{ let i = words2(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v42 = fla(cx.fp as u64 + 13064, 88);
		v43 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words2(iota(0)); stj_u64(v4, splat64(v43 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v45 = fla(cx.fp as u64 + 13072, 88);
		v46 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
		{ let i = words2(iota(0)); stj_u64(v4, v46, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v48 = add64(v40, splat64(40u64 as u64));
		v49 = (cx.fp as u64 + 21504);
		(((v49 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v52 = (cx.fp as u64 + 21512);
		(((v52 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v54 = (cx.fp as u64 + 22016);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v54 as u64) as *mut u8, 16); }
		v56 = (cx.fp as u64 + 15872);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v56 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 13056).wrapping_add(40u64), iota(0), 88), [(v56 as u64); 8], &v4, 16);
		v59 = add64(v40, splat64(56u64 as u64));
		(((v49 as u64)) as *mut u64).write_unaligned(0u64);
		(((v52 as u64)) as *mut i64).write_unaligned(v43);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v54 as u64) as *mut u8, 16); }
		v63 = (cx.fp as u64 + 16384);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v63 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 13056).wrapping_add(56u64), iota(0), 88), [(v63 as u64); 8], &v4, 16);
		v66 = fla(cx.fp as u64 + 13128, 88);
		{ let i = words2(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v68 = fla(cx.fp as u64 + 13136, 88);
		{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v70 = fla(cx.fp as u64 + 13140, 88);
		{ let i = words2(iota(0)); stj_u32(v4, splat(v35 as u32), |j| (((cx.fp as u64 + 13140)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < v35)) {
			(v74, v75) = (0u32, false);
			'l3: loop {
				'b9: {
					v77 = v37.wrapping_add(v74.wrapping_mul(v39));
					v79 = v35.wrapping_sub(v74.wrapping_mul(128u32));
					if ((128u32 < v79)) {
						v90 = 128u32;
						break 'b9;
					} else {
						v90 = v79;
						break 'b9;
					}
				}
				'b15: {
					v93 = (((v33.wrapping_add(((v77 as u64))) as u64)) as *const i64).read_unaligned();
					v97 = (((v33.wrapping_add(((v77.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v98 = (cx.fp as u64 + 18432);
					v102 = (((v33.wrapping_add(((v77.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v98 as u64)) as *mut u64).write_unaligned(v102);
					v104 = (cx.fp as u64 + 18440);
					v108 = (((v33.wrapping_add(((v77.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v104 as u64)) as *mut i64).write_unaligned(v108);
					v110 = (cx.fp as u64 + 18944);
					v114 = (((v33.wrapping_add(((v77.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v110 as u64)) as *mut u64).write_unaligned(v114);
					v116 = (cx.fp as u64 + 18952);
					v120 = (((v33.wrapping_add(((v77.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v116 as u64)) as *mut i64).write_unaligned(v120);
					v125 = (((v33.wrapping_add(((v77.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					v128 = v33.wrapping_add(((v77.wrapping_add(48u32) as u64)));
					v129 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
					(((v128 as u64)) as *mut u64).write_unaligned((l64(v129)[last(&v4)] as u64));
					v133 = v33.wrapping_add(((v77.wrapping_add(60u32) as u64)));
					v134 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
					(((v133 as u64)) as *mut u32).write_unaligned((words2(v134)[last(&v4)] as u32));
					v136 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
					v138 = lt64s(splat64(v93 as u64), v136);
					v139 = bic_r(v4, v138);
					v140 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v4, bsl_w(v139, v140, splat64(v93 as u64)), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v143 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
					v145 = lt64s(v143, splat64(v97 as u64));
					v146 = bic_r(v4, v145);
					v147 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v4, bsl_w(v146, v147, splat64(v97 as u64)), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v150 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
					v152 = lt64s(v150, splat64(v93 as u64));
					v153 = bic_r(v4, v152);
					v154 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v4, bsl_w(v153, v154, splat64(v93 as u64)), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v157 = fla(cx.fp as u64 + 19712, 16);
					v158 = (l64(v48)[first(&v4)] as u64);
					v160 = eq64(v48, splat64(v158 as u64));
					v161 = bic_r(v4, v160);
					v162 = any(&v161);
					if v162 {
						i4f6132819c91a982(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v48, splat64(v98 as u64));
						v165 = fla(cx.fp as u64 + 23040, 16);
						cpy(at((cx.fp as u64 + 19712), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v4, 16);
						break 'b15;
					} else {
						i12bca9c9a8d9613e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v158, v98);
						v169 = (cx.fp as u64 + 23040);
						cpy(at((cx.fp as u64 + 19712), iota(0), 16), [(v169 as u64); 8], &v4, 16);
						break 'b15;
					}
				}
				'b21: {
					cpy(at((cx.fp as u64 + 13056).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 19712), iota(0), 16), &v4, 16);
					v173 = fla(cx.fp as u64 + 20224, 16);
					v174 = (l64(v59)[first(&v4)] as u64);
					v176 = eq64(v59, splat64(v174 as u64));
					v177 = bic_r(v4, v176);
					v178 = any(&v177);
					if v178 {
						i0cba071281cdb38e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v59, splat64(v110 as u64));
						v181 = fla(cx.fp as u64 + 23040, 16);
						cpy(at((cx.fp as u64 + 20224), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v4, 16);
						break 'b21;
					} else {
						if5bf256f8c7cb0e6(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v174, v110);
						v185 = (cx.fp as u64 + 23040);
						cpy(at((cx.fp as u64 + 20224), iota(0), 16), [(v185 as u64); 8], &v4, 16);
						break 'b21;
					}
				}
				'b25: {
					cpy(at((cx.fp as u64 + 13056).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 20224), iota(0), 16), &v4, 16);
					v189 = (v125 & 65535u32);
					v190 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u32(v4, add_r(v190, splat(v189 as u32)), |j| (((cx.fp as u64 + 13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v193 = (v90 as u64);
					v194 = (v97 as u64);
					v197 = (v194.wrapping_sub(((v93 as u64))).leading_zeros() as u64);
					v201 = v193.wrapping_mul(((64u32.wrapping_sub(((v197 as u32))) as u64)));
					v202 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v4, add64(v202, splat64(v201 as u64)), |j| (((cx.fp as u64 + 13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					if v75 {
						v210 = v75;
						break 'b25;
					} else {
						v208 = (v125.wrapping_shr(16u32 as u32) != 0u32);
						v210 = v208;
						break 'b25;
					}
				}
				v211 = any(&v4);
				if v211 {
					v213 = v74.wrapping_add(1u32);
					if v211 {
						if ((v213.wrapping_mul(128u32) < v35)) {
							(v74, v75) = (v213, v210);
							continue 'l3;
						} else {
							v82 = v210;
							break 'b4;
						}
					} else {
						v82 = v210;
						break 'b4;
					}
				} else {
					v82 = v210;
					break 'b4;
				}
			}
		} else {
			v82 = false;
			break 'b4;
		}
	}
	'b10: {
		v83 = fla(cx.fp as u64 + 13080, 88);
		v84 = (v35 == 0u32);
		if v84 {
			v225 = splat64((0i64 as i64) as u64);
			break 'b10;
		} else {
			v223 = i7b5f2bdaa28b0300(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, 0u32);
			v225 = v223;
			break 'b10;
		}
	}
	'b16: {
		{ let i = words2(iota(0)); stj_u64(v4, v225, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v227 = fla(cx.fp as u64 + 13088, 88);
		if v84 {
			v235 = splat64((0i64 as i64) as u64);
			break 'b16;
		} else {
			v230 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 88);
			v232 = i7b5f2bdaa28b0300(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, v35.wrapping_sub(1u32));
			v233 = i03df927c48c63862(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v230, v232, v35);
			v235 = v233;
			break 'b16;
		}
	}
	'b22: {
		{ let i = words2(iota(0)); stj_u64(v4, v235, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v238 = add64(splat64(v33 as u64), cat_w(a2, R([vdupq_n_u32(0); 2])));
		v239 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
		{ let i = words2(a2); stj_u64(v4, v239, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v241 = add_r(a2, splat(8u32 as u32));
		v243 = add64(splat64(v33 as u64), cat_w(v241, R([vdupq_n_u32(0); 2])));
		v244 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
		{ let i = words2(v241); stj_u64(v4, v244, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v246 = add_r(a2, splat(16u32 as u32));
		v248 = add64(splat64(v33 as u64), cat_w(v246, R([vdupq_n_u32(0); 2])));
		v249 = fla(cx.fp as u64 + 13096, 88);
		v250 = ld_u64(((cx.fp as u64 + 13096)) as *const u8, iota(0), 88);
		{ let i = words2(v246); stj_u64(v4, v250, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v252 = add_r(a2, splat(24u32 as u32));
		v254 = add64(splat64(v33 as u64), cat_w(v252, R([vdupq_n_u32(0); 2])));
		v255 = fla(cx.fp as u64 + 13104, 88);
		v256 = ld_u64(((cx.fp as u64 + 13104)) as *const u8, iota(0), 88);
		{ let i = words2(v252); stj_u64(v4, v256, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v258 = add_r(a2, splat(32u32 as u32));
		v260 = add64(splat64(v33 as u64), cat_w(v258, R([vdupq_n_u32(0); 2])));
		v261 = fla(cx.fp as u64 + 13112, 88);
		v262 = ld_u64(((cx.fp as u64 + 13112)) as *const u8, iota(0), 88);
		{ let i = words2(v258); stj_u64(v4, v262, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v264 = add_r(a2, splat(40u32 as u32));
		v266 = add64(splat64(v33 as u64), cat_w(v264, R([vdupq_n_u32(0); 2])));
		v267 = fla(cx.fp as u64 + 13120, 88);
		v268 = ld_u64(((cx.fp as u64 + 13120)) as *const u8, iota(0), 88);
		{ let i = words2(v264); stj_u64(v4, v268, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v270 = add_r(a2, splat(48u32 as u32));
		v272 = add64(splat64(v33 as u64), cat_w(v270, R([vdupq_n_u32(0); 2])));
		v273 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
		{ let i = words2(v270); stj_u64(v4, v273, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v275 = add_r(a2, splat(56u32 as u32));
		v277 = add64(splat64(v33 as u64), cat_w(v275, R([vdupq_n_u32(0); 2])));
		v278 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
		{ let i = words2(v275); stj_u32(v4, v278, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v280 = add_r(a2, splat(60u32 as u32));
		v282 = add64(splat64(v33 as u64), cat_w(v280, R([vdupq_n_u32(0); 2])));
		v283 = ld_u32(((cx.fp as u64 + 13140)) as *const u8, iota(0), 88);
		{ let i = words2(v280); stj_u32(v4, v283, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v285 = add_r(a2, splat(64u32 as u32));
		v287 = add64(splat64(v33 as u64), cat_w(v285, R([vdupq_n_u32(0); 2])));
		v288 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
		{ let i = words2(v285); stj_u64(v4, v288, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v290 = add_r(a2, splat(72u32 as u32));
		v292 = add64(splat64(v33 as u64), cat_w(v290, R([vdupq_n_u32(0); 2])));
		v293 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 88);
		{ let i = words2(v290); stj_u64(v4, v293, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v295 = add_r(a2, splat(80u32 as u32));
		v297 = add64(splat64(v33 as u64), cat_w(v295, R([vdupq_n_u32(0); 2])));
		v298 = ld_u64(((cx.fp as u64 + 13088)) as *const u8, iota(0), 88);
		{ let i = words2(v295); stj_u64(v4, v298, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v300 = add_r(a2, splat(88u32 as u32));
		v302 = add64(splat64(v33 as u64), cat_w(v300, R([vdupq_n_u32(0); 2])));
		if v82 {
			v306 = 1u32;
			break 'b22;
		} else {
			v306 = 0u32;
			break 'b22;
		}
	}
	{ let i = words2(v300); stj_u32(v4, splat(v306 as u32), |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}


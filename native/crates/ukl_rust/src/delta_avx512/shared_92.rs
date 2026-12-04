//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1eeaf131b541bfb(cx: Cx) {
	let mut v7: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v52: i32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<1>;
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
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<1>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<1>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: u32;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v212: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v262: bool;
	let mut v264: R<2>;
	let mut v269: R<1>;
	let mut v270: u32;
	let mut v271: R<1>;
	let mut v267: R<2>;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v316: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v328: u32;
	let mut v287: R<1>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v294: u32;
	let mut v296: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v441: R<2>;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v448: R<1>;
	let mut v444: R<2>;
	let mut v484: R<1>;
	let mut v485: u32;
	let mut v486: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: u32;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: u32;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v367: R<1>;
	let mut v464: R<1>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v471: u32;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v378: u32;
	let mut v479: R<2>;
	let mut v482: bool;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v422: u32;
	let mut v397: R<2>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v406: R<2>;
	let mut v410: u32;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<1>;
	let mut v618: u32;
	let mut v619: R<2>;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v633: R<1>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<1>;
	let mut v647: R<2>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v651: R<1>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<1>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: bool;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v413: u32;
	let mut v414: u32;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<1>;
	let mut v677: R<2>;
	let mut v678: R<1>;
	let mut v679: u32;
	let mut v680: R<1>;
	let mut v681: R<2>;
	let mut v682: R<1>;
	let mut v683: u32;
	let mut v684: R<1>;
	let mut v685: u32;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v534: R<1>;
	let mut v535: u32;
	let mut v536: R<1>;
	let mut v417: u64;
	let mut v418: u32;
	let mut v420: u32;
	let mut v698: bool;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: u32;
	let mut v433: u32;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v559: R<2>;
	let mut v560: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v591: u32;
	let mut v566: R<2>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v575: R<2>;
	let mut v579: u32;
	let mut v704: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v531: R<2>;
	let mut v582: u32;
	let mut v583: u32;
	let mut v716: bool;
	let mut v586: u64;
	let mut v587: u32;
	let mut v589: u32;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v602: u32;
	let mut v725: u64;
	let mut v727: R<1>;
	let mut v728: u32;
	let mut v729: R<2>;
	let mut v730: R<1>;
	let mut v732: R<1>;
	let mut v736: R<1>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = 0u32;
		v52 = 0i32;
		v54 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v94 = (cx.fp as u64 + 64512);
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v13, v11, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v13, v11, v97);
			v105 = v9.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v10.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v12.wrapping_add(v114);
			v116 = v13.wrapping_add(v114);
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
						v153 = (words1(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b27: {
					v143 = (words1(v142)[first(&v119)] != 0);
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
				v163 = fla(cx.fp as u64 + 29184, 208);
				v164 = fla(cx.fp as u64 + 35840, 208);
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v91, v105, v108, false);
				v166 = fla(cx.fp as u64 + 67072, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 67072), &v7, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v7, 208);
				v169 = fla(cx.fp as u64 + 42496, 64);
				v170 = v105.wrapping_add(4u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				v172 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v91, v171);
				v173 = fla(cx.fp as u64 + 29388, 208);
				v174 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v175 = fla(cx.fp as u64 + 44544, 64);
				v177 = splat(if ((v172 == v172)) { u32::MAX } else { 0 });
				v178 = bic_r(v7, v177);
				v179 = any(&v178);
				if v179 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, splat64(v172 as u64), v174);
					v182 = fla(cx.fp as u64 + 50688, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 50688), &v7, 64);
					break 'b28;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v172, v174);
					v186 = fla(cx.fp as u64 + 50688, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 50688), &v7, 64);
					break 'b28;
				}
			}
			cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v7, 64);
			v190 = (((v170 as u64)) as *const u32).read_unaligned();
			v191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v91, v190);
			v192 = fla(cx.fp as u64 + 47616, 208);
			cpyb((cx.fp as u64 + 47616), (cx.fp as u64 + 29184), &v7, 208);
			v194 = fla(cx.fp as u64 + 54272, 64);
			cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v7, 64);
			v196 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
			v197 = fla(cx.fp as u64 + 54300, 64);
			v198 = ld_u32(((cx.fp as u64 + 54300)) as *const u8, iota(0), 64);
			v199 = 4u32.wrapping_mul(v117);
			v203 = lda_u32(add64(v196, cat_w(add_r(v198, splat(v199 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			v204 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
			v205 = fla(cx.fp as u64 + 54304, 64);
			v206 = ld_u32(((cx.fp as u64 + 54304)) as *const u8, iota(0), 64);
			v210 = lda_u32(add64(v204, cat_w(add_r(v206, splat(v199 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			(v212, v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230) = (0u32, splat(v52 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), v203, v210, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32));
			'l29: loop {
				'b38: {
					v233 = add_r(splat(v117.wrapping_mul(64u32).wrapping_add(v212) as u32), v89);
					v235 = clt_r(add_r(splat(v212 as u32), v89), splat(64u32 as u32));
					v236 = v235;
					v237 = fla(cx.fp as u64 + 47820, 208);
					v238 = ld_u32(((cx.fp as u64 + 47820)) as *const u8, iota(0), 208);
					v241 = and_r(v235, clt_r(v233, v238));
					v242 = bic_r(v7, v241);
					v243 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v244 = fla(cx.fp as u64 + 54296, 64);
					v245 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
					v246 = mul_r(splat(4u32 as u32), v233);
					v250 = lda_u32(add64(v243, cat_w(add_r(v245, v246), R([vdupq_n_u32(0); 1]))), v241);
					v252 = bsl_r(v242, splat((0i64 as i32) as u32), bsl_r(v241, v250, v213));
					v253 = fla(cx.fp as u64 + 58880, 8);
					v255 = cne_r(v252, splat((0i64 as i32) as u32));
					v256 = bic_r(v7, v255);
					v258 = bsl_r(v256, splat(0u32 as u32), bsl_r(v255, splat(1u32 as u32), v214));
					v259 = and_r(v89, splat(15));
					v260 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-4))));
					v261 = v90.checked_div(16u32).unwrap_or(0);
					v262 = (v261 <= 1u32);
					if v262 {
						v264 = fla(cx.fp as u64 + 64000, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
						(v269, v270, v271) = (v258, 1u32, v215);
						'l32: loop {
							v272 = { let v = words1(v269); let l = words1(splat(v270 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v273 = iota(cx.lid0 % 32);
							v275 = cge_r(v273, splat(v270 as u32));
							v276 = bic_r(v7, v275);
							v278 = bsl_r(v276, v269, bsl_r(v275, v272, v271));
							v280 = cge_r(v259, splat(v270 as u32));
							v282 = bsl_r(v280, add_r(v269, v278), v269);
							v283 = v270.wrapping_shl(1u32 as u32);
							if ((v283 < 16u32)) {
								(v269, v270, v271) = (v282, v283, v278);
								continue 'l32;
							} else {
								v287 = { let v = words1(v282); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v287; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
								v289 = fla(cx.fp as u64 + 63744, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v282, v258), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v292 = fla(cx.fp as u64 + 63748, 8);
								v293 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
								v294 = (((cx.fp as u64 + 64000).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v294 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v296 = fla(cx.fp as u64 + 65024, 8);
								cpyb((cx.fp as u64 + 65024), (cx.fp as u64 + 63744), &v7, 8);
								(v299, v300, v301, v302) = (v278, v216, v217, v218);
								break 'b38;
							}
						}
					} else {
						v267 = fla(cx.fp as u64 + 64000, 4);
						(v314, v315, v316) = (v258, 1u32, v216);
						'l33: loop {
							v317 = { let v = words1(v314); let l = words1(splat(v315 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v318 = iota(cx.lid0 % 32);
							v320 = cge_r(v318, splat(v315 as u32));
							v321 = bic_r(v7, v320);
							v323 = bsl_r(v321, v314, bsl_r(v320, v317, v316));
							v325 = cge_r(v259, splat(v315 as u32));
							v327 = bsl_r(v325, add_r(v314, v323), v314);
							v328 = v315.wrapping_shl(1u32 as u32);
							if ((v328 < 16u32)) {
								(v314, v315, v316) = (v327, v328, v323);
								continue 'l33;
							} else {
								'b43: {
									{ let v: R<1> = v327; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
									v334 = ceq_r(v259, splat(15u32 as u32));
									v335 = any(&v334);
									if v335 {
										v339 = add64(splat64(v41 as u64), mul64(cat_w(v260, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v340 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(v260); stj_u32(v334, v340, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b43;
									} else {
										break 'b43;
									}
								}
								'b66: {
									if ((v261 <= 16u32)) {
										v348 = clt_r(v259, splat(v261 as u32));
										v349 = bic_r(v7, v348);
										v353 = ld_u32(base_on(&v348, 0u64.wrapping_add((v41 as u64))), ix_on(v348, v259), 4);
										v355 = bsl_r(v349, splat(0u32 as u32), bsl_r(v348, v353, v217));
										(v365, v366, v367) = (v355, 1u32, v218);
										'l52: loop {
											v368 = { let v = words1(v365); let l = words1(splat(v366 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v370 = cge_r(v318, splat(v366 as u32));
											v371 = bic_r(v7, v370);
											v373 = bsl_r(v371, v365, bsl_r(v370, v368, v367));
											v375 = cge_r(v259, splat(v366 as u32));
											v377 = bsl_r(v375, add_r(v365, v373), v365);
											v378 = v366.wrapping_shl(1u32 as u32);
											if ((v378 < 16u32)) {
												(v365, v366, v367) = (v377, v378, v373);
												continue 'l52;
											} else {
												v382 = fla(cx.fp as u64 + 63744, 8);
												v383 = sub_r(v377, v355);
												v385 = { let v = words1(v383); let l = words1(and_r(v260, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v386 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v385, v386), v258), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v390 = fla(cx.fp as u64 + 63748, 8);
												v391 = { let v = words1(v377); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v391, |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v358, v359) = (v355, v373);
												break 'b66;
											}
										}
									} else {
										'b62: {
											if v120 {
												'b69: {
													if v120 {
														if ((0u32 < v261)) {
															(v413, v414) = (0u32, 0u32);
															'l75: loop {
																v417 = v41.wrapping_add((((v413 as u64)).wrapping_mul(4u64)));
																v418 = (((v417 as u64)) as *const u32).read_unaligned();
																(((v417 as u64)) as *mut u32).write_unaligned(v414);
																v420 = v414.wrapping_add(v418);
																if v120 {
																	v433 = v413.wrapping_add(1u32);
																	if v120 {
																		if ((v433 < v261)) {
																			(v413, v414) = (v433, v420);
																			continue 'l75;
																		} else {
																			v422 = v420;
																			break 'b69;
																		}
																	} else {
																		v422 = v420;
																		break 'b69;
																	}
																} else {
																	v422 = v420;
																	break 'b69;
																}
															}
														} else {
															v422 = 0u32;
															break 'b69;
														}
													} else {
														v422 = 0u32;
														break 'b69;
													}
												}
												(((v41.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v422);
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v397 = fla(cx.fp as u64 + 63744, 8);
										v401 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v260, 4);
										v402 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v401, v402), v258), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v406 = fla(cx.fp as u64 + 63748, 8);
										v410 = (((v41.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v410 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v358, v359) = (v217, v218);
										break 'b66;
									}
								}
								v361 = fla(cx.fp as u64 + 63744, 8);
								v362 = fla(cx.fp as u64 + 65024, 8);
								cpyb((cx.fp as u64 + 65024), (cx.fp as u64 + 63744), &v7, 8);
								(v299, v300, v301, v302) = (v215, v323, v358, v359);
								break 'b38;
							}
						}
					}
				}
				'b55: {
					v303 = fla(cx.fp as u64 + 65024, 8);
					v304 = fla(cx.fp as u64 + 59136, 8);
					cpyb((cx.fp as u64 + 59136), (cx.fp as u64 + 65024), &v7, 8);
					cpyb((cx.fp as u64 + 58880), (cx.fp as u64 + 59136), &v7, 8);
					v307 = fla(cx.fp as u64 + 59392, 8);
					v308 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v252.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v309 = v308;
					v310 = bic_r(v7, v309);
					v312 = bsl_r(v310, splat(0u32 as u32), bsl_r(v309, splat(1u32 as u32), v219));
					if v262 {
						v441 = fla(cx.fp as u64 + 64000, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
						(v446, v447, v448) = (v312, 1u32, v220);
						'l44: loop {
							v449 = { let v = words1(v446); let l = words1(splat(v447 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v450 = iota(cx.lid0 % 32);
							v452 = cge_r(v450, splat(v447 as u32));
							v453 = bic_r(v7, v452);
							v455 = bsl_r(v453, v446, bsl_r(v452, v449, v448));
							v457 = cge_r(v259, splat(v447 as u32));
							v459 = bsl_r(v457, add_r(v446, v455), v446);
							v460 = v447.wrapping_shl(1u32 as u32);
							if ((v460 < 16u32)) {
								(v446, v447, v448) = (v459, v460, v455);
								continue 'l44;
							} else {
								v464 = { let v = words1(v459); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v464; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
								v466 = fla(cx.fp as u64 + 63744, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v459, v312), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v469 = fla(cx.fp as u64 + 63748, 8);
								v470 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
								v471 = (((cx.fp as u64 + 64000).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v471 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpyb((cx.fp as u64 + 65024), (cx.fp as u64 + 63744), &v7, 8);
								(v475, v476, v477, v478) = (v455, v221, v222, v223);
								break 'b55;
							}
						}
					} else {
						v444 = fla(cx.fp as u64 + 64000, 4);
						(v484, v485, v486) = (v312, 1u32, v221);
						'l45: loop {
							v487 = { let v = words1(v484); let l = words1(splat(v485 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v488 = iota(cx.lid0 % 32);
							v490 = cge_r(v488, splat(v485 as u32));
							v491 = bic_r(v7, v490);
							v493 = bsl_r(v491, v484, bsl_r(v490, v487, v486));
							v495 = cge_r(v259, splat(v485 as u32));
							v497 = bsl_r(v495, add_r(v484, v493), v484);
							v498 = v485.wrapping_shl(1u32 as u32);
							if ((v498 < 16u32)) {
								(v484, v485, v486) = (v497, v498, v493);
								continue 'l45;
							} else {
								'b65: {
									{ let v: R<1> = v497; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
									v504 = ceq_r(v259, splat(15u32 as u32));
									v505 = any(&v504);
									if v505 {
										v509 = add64(splat64(v41 as u64), mul64(cat_w(v260, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v510 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(v260); stj_u32(v504, v510, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								'b95: {
									if ((v261 <= 16u32)) {
										v518 = clt_r(v259, splat(v261 as u32));
										v519 = bic_r(v7, v518);
										v523 = ld_u32(base_on(&v518, 0u64.wrapping_add((v41 as u64))), ix_on(v518, v259), 4);
										v525 = bsl_r(v519, splat(0u32 as u32), bsl_r(v518, v523, v222));
										(v534, v535, v536) = (v525, 1u32, v223);
										'l79: loop {
											v537 = { let v = words1(v534); let l = words1(splat(v535 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v539 = cge_r(v488, splat(v535 as u32));
											v540 = bic_r(v7, v539);
											v542 = bsl_r(v540, v534, bsl_r(v539, v537, v536));
											v544 = cge_r(v259, splat(v535 as u32));
											v546 = bsl_r(v544, add_r(v534, v542), v534);
											v547 = v535.wrapping_shl(1u32 as u32);
											if ((v547 < 16u32)) {
												(v534, v535, v536) = (v546, v547, v542);
												continue 'l79;
											} else {
												v551 = fla(cx.fp as u64 + 63744, 8);
												v552 = sub_r(v546, v525);
												v554 = { let v = words1(v552); let l = words1(and_r(v260, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v555 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v554, v555), v312), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v559 = fla(cx.fp as u64 + 63748, 8);
												v560 = { let v = words1(v546); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v560, |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v528, v529) = (v525, v542);
												break 'b95;
											}
										}
									} else {
										'b90: {
											if v120 {
												'b98: {
													if v120 {
														if ((0u32 < v261)) {
															(v582, v583) = (0u32, 0u32);
															'l102: loop {
																v586 = v41.wrapping_add((((v582 as u64)).wrapping_mul(4u64)));
																v587 = (((v586 as u64)) as *const u32).read_unaligned();
																(((v586 as u64)) as *mut u32).write_unaligned(v583);
																v589 = v583.wrapping_add(v587);
																if v120 {
																	v602 = v582.wrapping_add(1u32);
																	if v120 {
																		if ((v602 < v261)) {
																			(v582, v583) = (v602, v589);
																			continue 'l102;
																		} else {
																			v591 = v589;
																			break 'b98;
																		}
																	} else {
																		v591 = v589;
																		break 'b98;
																	}
																} else {
																	v591 = v589;
																	break 'b98;
																}
															}
														} else {
															v591 = 0u32;
															break 'b98;
														}
													} else {
														v591 = 0u32;
														break 'b98;
													}
												}
												(((v41.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v591);
												break 'b90;
											} else {
												break 'b90;
											}
										}
										v566 = fla(cx.fp as u64 + 63744, 8);
										v570 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v260, 4);
										v571 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v570, v571), v312), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v575 = fla(cx.fp as u64 + 63748, 8);
										v579 = (((v41.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v579 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v528, v529) = (v222, v223);
										break 'b95;
									}
								}
								v531 = fla(cx.fp as u64 + 63744, 8);
								cpyb((cx.fp as u64 + 65024), (cx.fp as u64 + 63744), &v7, 8);
								(v475, v476, v477, v478) = (v220, v493, v528, v529);
								break 'b55;
							}
						}
					}
				}
				'b72: {
					v479 = fla(cx.fp as u64 + 59648, 8);
					cpyb((cx.fp as u64 + 59648), (cx.fp as u64 + 65024), &v7, 8);
					cpyb((cx.fp as u64 + 59392), (cx.fp as u64 + 59648), &v7, 8);
					v482 = any(&v255);
					if v482 {
						'b76: {
							v610 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
							v611 = add_r(v224, v610);
							v612 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
							v613 = add_r(v225, v612);
							v614 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v615 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v616 = fla(cx.fp as u64 + 54288, 64);
							v617 = ld_u32(((cx.fp as u64 + 54288)) as *const u8, iota(0), 64);
							v618 = (((cx.fp as u64 + 54288).wrapping_add(first(&v255) as u64 * 64)) as *const u32).read_unaligned();
							v619 = fla(cx.fp as u64 + 54292, 64);
							v620 = ld_u32(((cx.fp as u64 + 54292)) as *const u8, iota(0), 64);
							v622 = lda_u32(add64(v615, splat64(16u64 as u64)), v255);
							v624 = cne_r(v622, splat(0u32 as u32));
							v625 = and_r(v255, v624);
							v626 = bic_r(v255, v624);
							v628 = bsl_r(v626, splat(v618 as u32), bsl_r(v625, v620, v226));
							v629 = bsl_r(v255, v628, v227);
							v633 = lda_u32(add64(v614, cat_w(add_r(v629, v246), R([vdupq_n_u32(0); 1]))), v255);
							v634 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v635 = fla(cx.fp as u64 + 54308, 64);
							v636 = ld_u32(((cx.fp as u64 + 54308)) as *const u8, iota(0), 64);
							v637 = mul_r(splat(4u32 as u32), v611);
							sta_u32(add64(v634, cat_w(add_r(v636, v637), R([vdupq_n_u32(0); 1]))), v255, v633);
							v642 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v643 = fla(cx.fp as u64 + 54312, 64);
							v644 = ld_u32(((cx.fp as u64 + 54312)) as *const u8, iota(0), 64);
							v647 = add64(v642, cat_w(add_r(v644, v637), R([vdupq_n_u32(0); 1])));
							v648 = and_r(v255, v309);
							v649 = bic_r(v255, v309);
							v651 = bsl_r(v649, splat(4294967295u32 as u32), bsl_r(v648, splat(1u32 as u32), v228));
							sta_u32(v647, v255, v651);
							v653 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v654 = fla(cx.fp as u64 + 54320, 64);
							v655 = ld_u32(((cx.fp as u64 + 54320)) as *const u8, iota(0), 64);
							sta_u32(add64(v653, cat_w(add_r(v655, v637), R([vdupq_n_u32(0); 1]))), v255, v613);
							v660 = fla(cx.fp as u64 + 47800, 208);
							v661 = ld_u64(((cx.fp as u64 + 47800)) as *const u8, iota(0), 208);
							v663 = lda_u32(add64(v661, splat64(12u64 as u64)), v648);
							v666 = and_r(v308, cne_r(v663, splat(0u32 as u32)));
							v667 = and_r(v255, v666);
							v668 = bic_r(v255, v666);
							v669 = any(&v667);
							if v669 {
								v688 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v689 = fla(cx.fp as u64 + 54332, 64);
								v690 = ld_u32(((cx.fp as u64 + 54332)) as *const u8, iota(0), 64);
								sta_u32(add64(v688, cat_w(add_r(v690, mul_r(splat(4u32 as u32), v613)), R([vdupq_n_u32(0); 1]))), v667, v633);
								break 'b76;
							} else {
								break 'b76;
							}
						}
						v698 = any(&v668);
						if v698 {
							v700 = and_r(v668, v309);
							v701 = any(&v700);
							if v701 {
								v704 = fla(cx.fp as u64 + 61952, 208);
								cpyb((cx.fp as u64 + 61952), (cx.fp as u64 + 47616), &v700, 208);
								v706 = fla(cx.fp as u64 + 62136, 208);
								v707 = ld_u64(((cx.fp as u64 + 62136)) as *const u8, iota(0), 208);
								v709 = lda_u32(add64(v707, splat64(0u64 as u64)), v700);
								v710 = bsl_r(v700, v709, v229);
								(v713, v714, v715) = (v700, splat(0u32 as u32), v230);
								'l101: loop {
									v716 = any(&v713);
									if v716 {
										v719 = clt_r(v714, v710);
										v720 = and_r(v713, v719);
										v721 = any(&v720);
										if v721 {
											v725 = (((v191.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
											v727 = bsl_r(v720, splat(((v725 as u32)) as u32), v715);
											v728 = (words1(v714)[first(&v720)] as u32);
											v729 = id4f5cbf748b75740(Cx { fp: cx.fp.wrapping_add(61952), ..cx }, v720, v192, v633, splat(v728 as u32));
											v730 = add_r(v727, splat(40u32 as u32));
											v732 = iea608c86bb6d0027(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v720, splat64(v191 as u64), v730, v613, v728, v729);
											if v721 {
												v736 = bsl_r(v720, add_r(v714, splat(1u32 as u32)), v714);
												(v713, v714, v715) = (v720, v736, v727);
												continue 'l101;
											} else {
												(v672, v673, v674, v675, v676) = (v628, v629, v651, v710, v727);
												break 'b72;
											}
										} else {
											(v672, v673, v674, v675, v676) = (v628, v629, v651, v710, v715);
											break 'b72;
										}
									} else {
										(v672, v673, v674, v675, v676) = (v628, v629, v651, v710, v715);
										break 'b72;
									}
								}
							} else {
								(v672, v673, v674, v675, v676) = (v628, v629, v651, v229, v230);
								break 'b72;
							}
						} else {
							(v672, v673, v674, v675, v676) = (v628, v629, v651, v229, v230);
							break 'b72;
						}
					} else {
						(v672, v673, v674, v675, v676) = (v226, v227, v228, v229, v230);
						break 'b72;
					}
				}
				v677 = fla(cx.fp as u64 + 58884, 8);
				v678 = ld_u32(((cx.fp as u64 + 58884)) as *const u8, iota(0), 8);
				v679 = (((cx.fp as u64 + 58884).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
				v680 = add_r(v224, splat(v679 as u32));
				v681 = fla(cx.fp as u64 + 59396, 8);
				v682 = ld_u32(((cx.fp as u64 + 59396)) as *const u8, iota(0), 8);
				v683 = (((cx.fp as u64 + 59396).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
				v684 = add_r(v225, splat(v683 as u32));
				v685 = v212.wrapping_add(v90);
				if ((v685 < 64u32)) {
					(v212, v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230) = (v685, v252, v258, v299, v300, v301, v302, v312, v475, v476, v477, v478, v680, v684, v672, v673, v674, v675, v676);
					continue 'l29;
				} else {
					return;
				}
			}
		}
	}
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie22d391636e9831d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v3 = k;
	v8 = i575a6341427d8038(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = i597e568a244e118e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), (lo::<1, 2>(v11)));
					v26 = bsl_w(v20, v25, v11);
					(v10, v11) = (v20, v26);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return (lo::<1, 2>(v11));
	}
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie339a2ca64c90d1d(cx: Cx) {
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
	if6612081140fe805(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie36baadd6c9d9d7a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v40: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = if123c3cc96167612(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = i8627711412e7969a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = i615d6de9f5a33011(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie394d3296ae0ec7a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v81: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v154: u64;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 37376);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words1(v58)[first(&v62)] as u32);
				v68 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(16u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v62);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v62, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v62, v120);
			v122 = orr_r(v61, v121);
			v123 = bic_r(v62, v122);
			v124 = any(&v123);
			if v124 {
				v127 = lda_u32(add64(v81, splat64(32u64 as u64)), v123);
				v131 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v127.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v132 = and_r(v123, v131);
				v133 = any(&v132);
				if v133 {
					v136 = add64(v75, splat64(8u64 as u64));
					v137 = lda_u32(v136, v132);
					v138 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v52, v137);
					v140 = lda_u64(add64(v81, splat64(0u64 as u64)), v132);
					v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v52, (lo::<1, 2>(v140)));
					v143 = (l64(v138)[first(&v132)] as u64);
					v144 = (l64(v142)[first(&v132)] as u64);
					ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v143, v144);
					v146 = lda_u32(v136, v132);
					v147 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v52, v146);
					v148 = (((v52 as u64)) as *const u64).read_unaligned();
					v149 = lda_u32(v136, v132);
					v150 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v148, v149);
					v152 = lda_u64(add64(v150, splat64(24u64 as u64)), v132);
					v153 = (l64(v147)[first(&v132)] as u64);
					v154 = (l64(v152)[first(&v132)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v153, v154);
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
		ifc51d74ad3d159d6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3a089498436c2c9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v11 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
	v35 = (((v15 as u64)) as *const u32).read_unaligned();
	v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v35);
	v37 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
	v38 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
	v40 = lda_u32(add64(v37, splat64(12u64 as u64)), v2);
	v42 = clt_r(v40, v38);
	v43 = bic_r(v2, v42);
	return bsl_r(v43, splat(0u32 as u32), v38);
}

/// `ch_projects`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie400200122a37830(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: u32;
	let mut v34: u32;
	let mut v27: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v38: u32;
	let mut v42: u32;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v54: u32;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v58: u32;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v83: R<1>;
	let mut v88: u32;
	let mut v89: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v192: u32;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v102: bool;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v183: u32;
	let mut v122: bool;
	let mut v118: bool;
	let mut v125: bool;
	let mut v128: bool;
	let mut v119: R<1>;
	let mut v178: bool;
	let mut v179: R<1>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v112: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v135: u32;
	let mut v139: u32;
	let mut v141: bool;
	let mut v144: bool;
	let mut v149: u32;
	let mut v153: u32;
	let mut v155: bool;
	let mut v158: bool;
	let mut v159: bool;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v167: bool;
	let mut v171: bool;
	let mut v174: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(48u32);
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (v19, 0u32);
			'l3: loop {
				v27 = (((a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v31 = v22.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))));
				v32 = any(&v3);
				if v32 {
					v42 = v23.wrapping_add(1u32);
					if v32 {
						if ((v42 < v18)) {
							(v22, v23) = (v31, v42);
							continue 'l3;
						} else {
							v34 = v31;
							break 'b4;
						}
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = v19;
			break 'b4;
		}
	}
	'b12: {
		v38 = (((a0.wrapping_add(((v34.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v20 {
			(v50, v51, v52, v53, v54) = (v3, v19, v10, v14, 0u32);
			'l11: loop {
				'b19: {
					v58 = (((base_on(&v50, (a0.wrapping_add(((v51.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v59 = any(&v50);
					if v59 {
						if ((0u32 < v58)) {
							(v68, v69, v70, v71) = (v50, 0u32, v52, v53);
							'l20: loop {
								'b27: {
									v75 = v51.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v69))));
									v78 = (((base_on(&v68, (a0.wrapping_add(((v75 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v78 != 1u32)) {
										(v96, v97) = (v70, v71);
										break 'b27;
									} else {
										v102 = any(&v68);
										if v102 {
											'b40: {
												if v102 {
													'b43: {
														v122 = (0u32 < v38);
														if v122 {
															v125 = if any(&v68) { true } else { v122 };
															v128 = v125;
															break 'b43;
														} else {
															v128 = v122;
															break 'b43;
														}
													}
													if v128 {
														(v106, v107, v108) = (v68, 0u32, false);
														'l48: loop {
															'b51: {
																v112 = v34.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v107))));
																v115 = (((base_on(&v106, (a0.wrapping_add(((v112 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v116 = (v115 == 2u32);
																if v116 {
																	v135 = (((base_on(&v106, (a0.wrapping_add(((v112.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v139 = (((base_on(&v106, (a0.wrapping_add(((v75.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v141 = if any(&v106) { ((v135 == v139)) } else { v116 };
																	v144 = v141;
																	break 'b51;
																} else {
																	v144 = v116;
																	break 'b51;
																}
															}
															'b54: {
																if v144 {
																	v149 = (((base_on(&v106, (a0.wrapping_add(((v112.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v153 = (((base_on(&v106, (a0.wrapping_add(((v75.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v155 = if any(&v106) { ((v149 == v153)) } else { v144 };
																	v158 = v155;
																	break 'b54;
																} else {
																	v158 = v144;
																	break 'b54;
																}
															}
															v159 = if any(&v106) { v158 } else { v108 };
															v160 = bic_r(v106, v70);
															v161 = any(&v160);
															if v161 {
																v164 = if any(&v160) { v107.wrapping_add(1u32) } else { v107 };
																if v161 {
																	'b61: {
																		v167 = (v164 < v38);
																		if v167 {
																			v171 = if any(&v160) { ((!v159)) } else { v167 };
																			v174 = v171;
																			break 'b61;
																		} else {
																			v174 = v167;
																			break 'b61;
																		}
																	}
																	if v174 {
																		(v106, v107, v108) = (v160, v164, v159);
																		continue 'l48;
																	} else {
																		v118 = v159;
																		break 'b40;
																	}
																} else {
																	v118 = v159;
																	break 'b40;
																}
															} else {
																v118 = v159;
																break 'b40;
															}
														}
													} else {
														v118 = false;
														break 'b40;
													}
												} else {
													v118 = false;
													break 'b40;
												}
											}
											v119 = bic_r(v68, v70);
											if ((!v118)) {
												v178 = if any(&v119) { true } else { v71 };
												v179 = orr_r(v70, v119);
												(v96, v97) = (v179, v178);
												break 'b27;
											} else {
												(v96, v97) = (v70, v71);
												break 'b27;
											}
										} else {
											(v96, v97) = (v70, v71);
											break 'b27;
										}
									}
								}
								v98 = bic_r(v68, v96);
								v99 = any(&v98);
								if v99 {
									v183 = if any(&v98) { v69.wrapping_add(1u32) } else { v69 };
									if v99 {
										if ((v183 < v58)) {
											(v68, v69, v70, v71) = (v98, v183, v96, v97);
											continue 'l20;
										} else {
											(v81, v82) = (v96, v97);
											break 'b19;
										}
									} else {
										(v81, v82) = (v96, v97);
										break 'b19;
									}
								} else {
									(v81, v82) = (v96, v97);
									break 'b19;
								}
							}
						} else {
							(v81, v82) = (v52, v53);
							break 'b19;
						}
					} else {
						(v81, v82) = (v52, v53);
						break 'b19;
					}
				}
				v83 = bic_r(v50, v81);
				v88 = if any(&v83) { v51.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) } else { v51 };
				v89 = any(&v83);
				if v89 {
					v192 = if any(&v83) { v54.wrapping_add(1u32) } else { v54 };
					if v89 {
						if ((v192 < v18)) {
							(v50, v51, v52, v53, v54) = (v83, v88, v81, v82, v192);
							continue 'l11;
						} else {
							(v61, v62) = (v81, v82);
							break 'b12;
						}
					} else {
						(v61, v62) = (v81, v82);
						break 'b12;
					}
				} else {
					(v61, v62) = (v81, v82);
					break 'b12;
				}
			}
		} else {
			(v61, v62) = (v10, v14);
			break 'b12;
		}
	}
	v63 = bic_r(v3, v61);
	return (if any(&v63) { false } else { v62 });
}

/// `consolidate_passes_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie405b2c5ef383035(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 55296);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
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
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, true);
				v110 = fla(cx.fp as u64 + 57856, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v95, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v95, 64);
					break 'b13;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v95, 64);
					break 'b13;
				}
			}
			cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v95, 64);
			v135 = (((v114 as u64)) as *const u32).read_unaligned();
			v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v135);
			v137 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
			v138 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
			v139 = fla(cx.fp as u64 + 33296, 64);
			v140 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
			v141 = fla(cx.fp as u64 + 33300, 64);
			v142 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
			v143 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
			v144 = (((cx.fp as u64 + 33296).wrapping_add(first(&v95) as u64 * 64)) as *const u32).read_unaligned();
			ie91e4b597fcbe027(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v137, 12u32, v138, v144, v142, v143, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie41fa9aacf1e46bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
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
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie43f0ca3111f43ba(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4431896f365d384(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v1: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	v1 = k;
	v13 = fla(cx.fp as u64 + 2816, 8);
	zrob((cx.fp as u64 + 2816), &v1, 8);
	v15 = add64(a0, splat64(44u64 as u64));
	v16 = lda_u32(v15, v1);
	{ let i = words1(iota(0)); stj_u32(v1, v16, |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 2820, 8);
	v20 = lda_u32(add64(a0, splat64(48u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v23 = lda_u32(add64(a0, splat64(60u64 as u64)), v1);
	v24 = ceq_r(v23, splat(4294967295u32 as u32));
	v25 = v24;
	v26 = bic_r(v1, v25);
	v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v26), R([vdupq_n_u32(0); 1]));
	v30 = orr_r(v24, v28);
	v31 = and_r(v1, v30);
	v32 = fla(cx.fp as u64 + 3584, 8);
	cpyb((cx.fp as u64 + 3584), (cx.fp as u64 + 2816), &v31, 8);
	v34 = bic_r(v1, v31);
	v35 = any(&v34);
	if v35 {
		'b5: {
			v37 = ibaf48d9589b74baa(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v34, a0, a1);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v34, v39);
			v41 = any(&v40);
			if v41 {
				v44 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v40, v44, |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				cpyb((cx.fp as u64 + 3584), (cx.fp as u64 + 2816), &v40, 8);
				v47 = orr_r(v31, v40);
				v50 = v47;
				break 'b5;
			} else {
				v50 = v31;
				break 'b5;
			}
		}
		v51 = bic_r(v34, v50);
		v52 = any(&v51);
		if v52 {
			v54 = lda_u32(v15, v51);
			v55 = add64(a0, splat64(8u64 as u64));
			v56 = lda_u64(v55, v51);
			v57 = i23eddca8be20f964(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v56, 0u32, v37, splat(4u32 as u32), 0u64);
			{ let i = words1(iota(0)); stj_u32(v51, add_r(v54, (lo::<1, 2>(v57))), |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v62 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
			v63 = lda_u64(v55, v51);
			v64 = i23eddca8be20f964(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v63, 0u32, v37, splat(2u32 as u32), 0u64);
			{ let i = words1(iota(0)); stj_u32(v51, add_r(v62, (lo::<1, 2>(v64))), |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			cpyb((cx.fp as u64 + 3584), (cx.fp as u64 + 2816), &v51, 8);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}


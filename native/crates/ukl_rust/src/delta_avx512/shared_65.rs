//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93929114aa11d10b(cx: Cx) {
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
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v91, v105, v108, true);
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

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9396a7b51992598c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `intern_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93aba011ac7e6ee8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i22ac2532913218a9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93b61e49f76eb375(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i8ccbb23bdc7e0aec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		icb16497588fccc43(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_join_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i944771b4d6811a69(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words1(v169)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i36f2255cc0e23aac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94bf8b222039f229(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94c7a12da0ffb667(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u64, a5: u32) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 352);
	v8 = (cx.fp as u64 + 18176);
	ibbf0c3036f5b2256(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
	v10 = (cx.fp as u64 + 58368);
	{ let f = [(v10 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v8 as u64) as *mut u8, 352); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 352), [(v8 as u64); 16], &v0, 352);
	v13 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a5 as u32), |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v0, 352);
	return ;
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94f6705e3ee1e0ef(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v21: bool;
	let mut v22: u32;
	let mut v26: bool;
	let mut v23: u32;
	let mut v24: bool;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: bool;
	let mut v37: bool;
	let mut v38: u32;
	let mut v47: u32;
	let mut v90: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u32;
	let mut v64: u32;
	let mut v68: u32;
	let mut v71: bool;
	let mut v74: bool;
	let mut v75: u32;
	let mut v77: u32;
	let mut v80: u32;
	let mut v85: u32;
	'b4: {
		v2 = k;
		v7 = 0u32;
		v16 = a0.wrapping_add(240u64);
		v17 = (((v16 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v20, v21, v22) = (0u32, false, v7);
			'l3: loop {
				'b9: {
					v23 = v20.checked_div(128u32).unwrap_or(0);
					v24 = any(&v2);
					if v24 {
						'b10: {
							v40 = v23.wrapping_mul(128u32);
							v41 = v20.wrapping_add(256u32);
							v42 = (v41 < a2);
							if v42 {
								v47 = v41;
								break 'b10;
							} else {
								v47 = a2;
								break 'b10;
							}
						}
						if ((v40 < v47)) {
							(v30, v31, v32) = (v21, v23, v22);
							'l17: loop {
								'b22: {
									v33 = splat(if v30 { u32::MAX } else { 0 });
									v34 = bic_r(v2, v33);
									v35 = any(&v34);
									if v35 {
										v52 = (cx.fp as u64 + 13312);
										{ let f = [(v16 as u64); 16]; core::ptr::copy(f[first(&v34)] as *const u8, (v52 as u64) as *mut u8, 104); }
										v54 = (cx.fp as u64 + 13348);
										v55 = (((v54 as u64)) as *const u32).read_unaligned();
										v56 = (cx.fp as u64 + 13400);
										v57 = (((v56 as u64)) as *const u32).read_unaligned();
										v64 = if any(&v34) { v55.wrapping_add(a1.wrapping_mul(v57).wrapping_add(v31).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)) } else { v32 };
										v68 = (((v17.wrapping_add(((v64.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
										v71 = if any(&v34) { ((v68.wrapping_shr(16u32 as u32) != 0u32)) } else { v30 };
										(v74, v75) = (v71, v64);
										break 'b22;
									} else {
										(v74, v75) = (v30, v32);
										break 'b22;
									}
								}
								if v24 {
									v77 = v31.wrapping_add(1u32);
									if v24 {
										'b29: {
											v80 = v77.wrapping_mul(128u32);
											if v42 {
												v85 = v41;
												break 'b29;
											} else {
												v85 = a2;
												break 'b29;
											}
										}
										if ((v80 < v85)) {
											(v30, v31, v32) = (v74, v77, v75);
											continue 'l17;
										} else {
											(v37, v38) = (v74, v75);
											break 'b9;
										}
									} else {
										(v37, v38) = (v74, v75);
										break 'b9;
									}
								} else {
									(v37, v38) = (v74, v75);
									break 'b9;
								}
							}
						} else {
							(v37, v38) = (v21, v22);
							break 'b9;
						}
					} else {
						(v37, v38) = (v21, v22);
						break 'b9;
					}
				}
				if v24 {
					v90 = v20.wrapping_add(2048u32);
					if v24 {
						if ((v90 < a2)) {
							(v20, v21, v22) = (v90, v37, v38);
							continue 'l3;
						} else {
							v26 = v37;
							break 'b4;
						}
					} else {
						v26 = v37;
						break 'b4;
					}
				} else {
					v26 = v37;
					break 'b4;
				}
			}
		} else {
			v26 = false;
			break 'b4;
		}
	}
	return v26;
}

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9501e53c9f47ba57(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: u64;
	let mut v120: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: u64;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: u64;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: u64;
	let mut v171: u64;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: u64;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: u64;
	let mut v197: u64;
	let mut v200: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73216);
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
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
			v107 = cne_r(v75, splat(0u32 as u32));
			v108 = and_r(v94, v107);
			v109 = orr_r(v93, v108);
			v110 = bic_r(v94, v109);
			v111 = any(&v110);
			if v111 {
				'b15: {
					v114 = fla(cx.fp as u64 + 19968, 208);
					v115 = fla(cx.fp as u64 + 26624, 208);
					ie7c79f35e42c4275(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v61, v64, true);
					v117 = (cx.fp as u64 + 75776);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v117 as u64); 16], &v110, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v110, 208);
					v120 = fla(cx.fp as u64 + 33280, 64);
					v121 = v61.wrapping_add(4u64);
					v122 = (((v121 as u64)) as *const u32).read_unaligned();
					v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v122);
					v124 = fla(cx.fp as u64 + 20172, 208);
					v125 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v126 = (((cx.fp as u64 + 20172).wrapping_add(first(&v110) as u64 * 208)) as *const u32).read_unaligned();
					v127 = fla(cx.fp as u64 + 35328, 64);
					v129 = splat(if ((v123 == v123)) { u32::MAX } else { 0 });
					v130 = bic_r(v110, v129);
					v131 = any(&v130);
					if v131 {
						id5b9d69bea2466c0(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v123, v126);
						v135 = (cx.fp as u64 + 59392);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), [(v135 as u64); 16], &v110, 64);
						break 'b15;
					} else {
						id5b9d69bea2466c0(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v123, v126);
						v139 = (cx.fp as u64 + 59392);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), [(v139 as u64); 16], &v110, 64);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v110, 64);
					v143 = (((v121 as u64)) as *const u32).read_unaligned();
					v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v143);
					v145 = fla(cx.fp as u64 + 37632, 104);
					v147 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v147);
					v149 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v110, 64);
					v151 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v152 = (((cx.fp as u64 + 56320).wrapping_add(first(&v110) as u64 * 64)) as *const u64).read_unaligned();
					v154 = (((v152.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v155 = fla(cx.fp as u64 + 40960, 104);
					v157 = splat(if ((v148 == v148)) { u32::MAX } else { 0 });
					v158 = bic_r(v110, v157);
					v159 = (l64(v114)[first(&v110)] as u64);
					v161 = eq64(v114, splat64(v159 as u64));
					v162 = bic_r(v110, v161);
					v163 = orr_r(v158, v162);
					v164 = any(&v163);
					if v164 {
						i5f3ae0846958dcbb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v148, v159, v154);
						v167 = (cx.fp as u64 + 81920);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), [(v167 as u64); 16], &v110, 104);
						break 'b18;
					} else {
						i5f3ae0846958dcbb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v148, v159, v154);
						v171 = (cx.fp as u64 + 81920);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), [(v171 as u64); 16], &v110, 104);
						break 'b18;
					}
				}
				'b21: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v110, 104);
					v175 = fla(cx.fp as u64 + 44288, 352);
					v176 = (l64(v120)[first(&v110)] as u64);
					v178 = eq64(v120, splat64(v176 as u64));
					v179 = bic_r(v110, v178);
					v180 = orr_r(v162, v179);
					v182 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
					v183 = bic_r(v110, v182);
					v184 = orr_r(v180, v183);
					v185 = (l64(v145)[first(&v110)] as u64);
					v187 = eq64(v145, splat64(v185 as u64));
					v188 = bic_r(v110, v187);
					v189 = orr_r(v184, v188);
					v190 = any(&v189);
					if v190 {
						ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v159, v176, v144, v185);
						v193 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v193 as u64); 16], &v110, 352);
						break 'b21;
					} else {
						ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v159, v176, v144, v185);
						v197 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v197 as u64); 16], &v110, 352);
						break 'b21;
					}
				}
				v200 = (l64(v175)[first(&v110)] as u64);
				ia43291eab7f9b57a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v200, v144, v72);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9532e5e2c0df4568(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v110: R<1>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v23 = clt_r(a1, a2);
			v24 = v23;
			v25 = and_r(v4, v24);
			v28 = lda_u8(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v25);
			v32 = and_r(v23, ceq_r(v28, splat((43i64 as i32) as u32)));
			v33 = and_r(v4, v32);
			v35 = bsl_r(v33, add_r(a1, splat(1u32 as u32)), a1);
			v37 = ceq_r(v35, a2);
			v38 = and_r(v4, v37);
			v39 = bic_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v48, v49, v50, v51, v52, v53, v54) = (v39, v35, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v38, splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v55 = any(&v48);
						if v55 {
							v65 = clt_r(v49, a2);
							v66 = and_r(v48, v65);
							v67 = any(&v66);
							if v67 {
								v72 = lda_u8(add64(a0, cat_w(v49, R([vdupq_n_u32(0); 1]))), v66);
								v73 = v72;
								v74 = sub_r(v73, splat(48u32 as u32));
								v76 = clt_r(v74, splat(10u32 as u32));
								v77 = and_r(v66, v76);
								v78 = bic_r(v66, v76);
								v79 = bsl_r(v77, v74, v50);
								v81 = sub_r(orr_r(v73, splat(32u32 as u32)), splat(97u32 as u32));
								v83 = clt_r(v81, splat(6u32 as u32));
								v84 = and_r(v78, v83);
								v85 = bic_r(v78, v83);
								v88 = bsl_r(v85, splat(16u32 as u32), bsl_r(v84, add_r(v81, splat(10u32 as u32)), v51));
								v89 = bsl_r(v78, v88, v79);
								v91 = ceq_r(v89, splat(16u32 as u32));
								v92 = and_r(v66, v91);
								v93 = bsl_r(v92, splat(4294967295u32 as u32), v52);
								v94 = orr_r(v53, v92);
								v95 = bic_r(v66, v94);
								v96 = mul64(v54, splat64(16u64 as u64));
								v99 = bsl_w(v95, add64(v96, cat_w(v89, R([vdupq_n_u32(0); 1]))), v54);
								v101 = lt64(splat64(4294967295u64 as u64), v99);
								v102 = and_r(v95, v101);
								v103 = bsl_r(v102, splat(4294967295u32 as u32), v93);
								v104 = orr_r(v94, v102);
								v105 = bic_r(v66, v104);
								v106 = any(&v105);
								if v106 {
									v110 = bsl_r(v105, add_r(v49, splat(1u32 as u32)), v49);
									(v48, v49, v50, v51, v52, v53, v54) = (v105, v110, v89, v88, v103, v104, v99);
									continue 'l6;
								} else {
									(v57, v58, v59) = (v104, v99, v103);
									break 'b11;
								}
							} else {
								(v57, v58, v59) = (v53, v54, v52);
								break 'b11;
							}
						} else {
							(v57, v58, v59) = (v53, v54, v52);
							break 'b11;
						}
					}
					v60 = bic_r(v39, v57);
					v62 = bsl_r(v60, (lo::<1, 2>(v58)), v59);
					v44 = v62;
					break 'b5;
				}
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = iae27b1d38b4cdad5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, a1, a2);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `state_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9546faa76ff82eff(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v0 = k;
		v7 = ceq_r(a1, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla(cx.fp as u64 + 5888, 80);
			i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v8, a0, a1);
			v13 = fla(cx.fp as u64 + 17920, 80);
			cpyb((cx.fp as u64 + 5888), (cx.fp as u64 + 17920), &v8, 80);
			v16 = ld_u32(((cx.fp as u64 + 5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v17 = bsl_r(v8, v16, splat(0u32 as u32));
			v20 = v17;
			break 'b3;
		} else {
			v20 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9555cdee9d0598d8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v148: u32;
	let mut v149: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v162: R<1>;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v154: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v170: u32;
	let mut v172: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v263: bool;
	let mut v178: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v265: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v280: bool;
	let mut v381: u64;
	let mut v382: u64;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v282: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v231: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v315: R<1>;
	let mut v316: R<2>;
	let mut v317: u32;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<2>;
	let mut v327: R<1>;
	let mut v328: R<2>;
	let mut v232: bool;
	let mut v335: bool;
	let mut v329: bool;
	let mut v234: bool;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v378: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v254: R<1>;
	let mut v355: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v365: R<2>;
	let mut v368: R<1>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v374: R<1>;
	v10 = k;
	v40 = 0u32;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64 + 7936);
	v66 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64 + 40448);
	{ let f = [(v68 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v66 as u64) as *mut u8, 176); }
	{ let f = [(v66 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v65 as u64) as *mut u8, 176); }
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v10, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v10, v110);
		v112 = bic_r(v10, v111);
		v113 = any(&v112);
		if v113 {
			v125 = cne_r(v93, splat(0u32 as u32));
			v126 = and_r(v112, v125);
			v127 = orr_r(v111, v126);
			v128 = bic_r(v112, v127);
			v129 = any(&v128);
			if v129 {
				'b17: {
					v133 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v134 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v128, v65, v133);
					v136 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v128, v65, v136);
					v139 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v141 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v143 = (((v137.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					if ((v141 == 4u32)) {
						'b18: {
							v148 = (((v137.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v149 = (v148 == 0u32);
							if v149 {
								v162 = splat(if v149 { u32::MAX } else { 0 });
								break 'b18;
							} else {
								v158 = (((v137.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v160 = bsl_r(v128, splat(if ((v158 != 0u32)) { u32::MAX } else { 0 }), splat(if v149 { u32::MAX } else { 0 }));
								v162 = v160;
								break 'b18;
							}
						}
						v163 = v162;
						v164 = and_r(v128, v163);
						v165 = orr_r(v127, v164);
						v166 = bic_r(v128, v165);
						v167 = any(&v166);
						if v167 {
							v170 = (((v137.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v172 = (((v137.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
							(v175, v176, v177) = (v166, splat(0u32 as u32), splat(v40 as u32));
							'l24: loop {
								v178 = any(&v175);
								if v178 {
									v181 = clt_r(v176, splat(v143 as u32));
									v182 = and_r(v175, v181);
									v183 = any(&v182);
									if v183 {
										'b41: {
											v186 = mul_r(splat(8u32 as u32), v176);
											v189 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v186, splat(5u32 as u32))));
											v191 = add64(splat64(v137 as u64), cat_w(v189, R([vdupq_n_u32(0); 1])));
											v192 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v182, v189), 1);
											v195 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v186, splat(2u32 as u32))));
											v198 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v182, v195), 1);
											v199 = cne_r(v198, splat(0u32 as u32));
											v200 = (v170 == 1u32);
											if v200 {
												v204 = bsl_r(v182, ceq_r(v192, splat(1u32 as u32)), splat(if v200 { u32::MAX } else { 0 }));
												v207 = v204;
												break 'b41;
											} else {
												v207 = splat(if v200 { u32::MAX } else { 0 });
												break 'b41;
											}
										}
										'b51: {
											v208 = v207;
											v209 = and_r(v182, v208);
											v212 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v186, splat(4u32 as u32))));
											v215 = ld_u32(base_on(&v209, 0u64.wrapping_add((v137 as u64))), ix_on(v209, v212), 1);
											v218 = and_r(v207, ceq_r(v215, splat(v172 as u32)));
											v219 = and_r(v182, v218);
											v220 = bic_r(v182, v218);
											v221 = any(&v219);
											if v221 {
												v223 = v199;
												v224 = and_r(v219, v223);
												v225 = bic_r(v219, v223);
												v227 = bsl_r(v225, splat(5u32 as u32), bsl_r(v224, splat(2u32 as u32), v177));
												{ let i = words1(v189); stj_u32(v219, v227, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v231 = v227;
												break 'b51;
											} else {
												v231 = v177;
												break 'b51;
											}
										}
										'b62: {
											v232 = any(&v220);
											if v232 {
												'b65: {
													v234 = (v170 == 2u32);
													if v234 {
														v241 = bsl_r(v220, ceq_r(v192, splat(3u32 as u32)), splat(if v234 { u32::MAX } else { 0 }));
														v244 = v241;
														break 'b65;
													} else {
														v244 = splat(if v234 { u32::MAX } else { 0 });
														break 'b65;
													}
												}
												v246 = and_r(v244, v199);
												v247 = and_r(v220, v246);
												v248 = any(&v247);
												if v248 {
													{ let i = words1(v189); stj_u32(v247, splat(6u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b62;
												} else {
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										v237 = bic_r(v182, v165);
										v238 = any(&v237);
										if v238 {
											v254 = bsl_r(v237, add_r(v176, splat(1u32 as u32)), v176);
											(v175, v176, v177) = (v237, v254, v231);
											continue 'l24;
										} else {
											(v152, v153) = (v166, v165);
											break 'b17;
										}
									} else {
										(v152, v153) = (v166, v165);
										break 'b17;
									}
								} else {
									(v152, v153) = (v166, v165);
									break 'b17;
								}
							}
						} else {
							(v152, v153) = (v166, v165);
							break 'b17;
						}
					} else {
						(v152, v153) = (v128, v127);
						break 'b17;
					}
				}
				v154 = any(&v152);
				if v154 {
					(v259, v260, v261, v262) = (v152, splat(0u32 as u32), splat(v40 as u32), splat64(0u64 as u64));
					'l23: loop {
						'b31: {
							v263 = any(&v259);
							if v263 {
								v270 = clt_r(v260, splat(8u32 as u32));
								v271 = and_r(v259, v270);
								v272 = any(&v271);
								if v272 {
									(v277, v278, v279) = (v271, splat(0u32 as u32), splat(0u32 as u32));
									'l34: loop {
										'b44: {
											v280 = any(&v277);
											if v280 {
												v292 = clt_r(v278, splat(v143 as u32));
												v293 = and_r(v277, v292);
												v294 = any(&v293);
												if v294 {
													v297 = i55c0ab2238781ae2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v293, splat64(v134 as u64), splat64(v137 as u64), v278, v139, v141);
													v299 = ceq_r(v297, v260);
													v300 = and_r(v293, v299);
													v302 = bsl_r(v300, add_r(v279, splat(1u32 as u32)), v279);
													v303 = bic_r(v293, v153);
													v304 = any(&v303);
													if v304 {
														v308 = bsl_r(v303, add_r(v278, splat(1u32 as u32)), v278);
														(v277, v278, v279) = (v303, v308, v302);
														continue 'l34;
													} else {
														v282 = v302;
														break 'b44;
													}
												} else {
													v282 = v279;
													break 'b44;
												}
											} else {
												v282 = v279;
												break 'b44;
											}
										}
										'b53: {
											v283 = bic_r(v271, v153);
											v285 = ceq_r(v282, splat(0u32 as u32));
											v286 = and_r(v283, v285);
											v287 = bic_r(v283, v286);
											v288 = bic_r(v287, v153);
											v289 = any(&v288);
											if v289 {
												v311 = add_r(splat(2u32 as u32), v260);
												v315 = ld_u32((0u64.wrapping_add((v79 as u64))) as *const u8, ix_on(v288, v311), 4);
												v316 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v288, v65, v315);
												v317 = (words1(v282)[first(&v288)] as u32);
												v318 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v288, v316, v317);
												v320 = ceq_r(v318, splat(4294967295u32 as u32));
												v321 = and_r(v288, v320);
												v322 = bic_r(v288, v320);
												v324 = bsl_r(v322, v318, bsl_r(v321, splat(268435455u32 as u32), v261));
												(v331, v332, v333, v334) = (v288, splat(0u32 as u32), v324, v262);
												'l52: loop {
													v335 = any(&v331);
													if v335 {
														v338 = clt_r(v332, splat(v143 as u32));
														v339 = and_r(v331, v338);
														v340 = any(&v339);
														if v340 {
															'b72: {
																v343 = i55c0ab2238781ae2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v339, splat64(v134 as u64), splat64(v137 as u64), v332, v139, v141);
																v345 = cne_r(v343, v260);
																v346 = and_r(v339, v345);
																v347 = bic_r(v339, v346);
																v348 = bic_r(v347, v153);
																v349 = any(&v348);
																if v349 {
																	v355 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v332), splat(3u32 as u32))));
																	{ let i = words1(v355); stj_u32(v348, v333, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v360 = cne_r(v333, splat(268435455u32 as u32));
																	v361 = and_r(v348, v360);
																	v363 = bsl_r(v361, add_r(v333, splat(1u32 as u32)), v333);
																	v365 = bsl_w(v361, add64(v334, splat64(1u64 as u64)), v334);
																	(v368, v369) = (v363, v365);
																	break 'b72;
																} else {
																	(v368, v369) = (v333, v334);
																	break 'b72;
																}
															}
															v370 = bic_r(v339, v153);
															v371 = any(&v370);
															if v371 {
																v374 = bsl_r(v370, add_r(v332, splat(1u32 as u32)), v332);
																(v331, v332, v333, v334) = (v370, v374, v368, v369);
																continue 'l52;
															} else {
																(v327, v328) = (v324, v369);
																break 'b53;
															}
														} else {
															(v327, v328) = (v324, v334);
															break 'b53;
														}
													} else {
														(v327, v328) = (v324, v334);
														break 'b53;
													}
												}
											} else {
												(v327, v328) = (v261, v262);
												break 'b53;
											}
										}
										v329 = any(&v283);
										if v329 {
											v378 = bsl_r(v283, add_r(v260, splat(1u32 as u32)), v260);
											(v259, v260, v261, v262) = (v283, v378, v327, v328);
											continue 'l23;
										} else {
											v265 = v328;
											break 'b31;
										}
									}
								} else {
									v265 = v262;
									break 'b31;
								}
							} else {
								v265 = v262;
								break 'b31;
							}
						}
						v266 = bic_r(v152, v153);
						v267 = any(&v266);
						if v267 {
							v381 = v137.wrapping_add(344u64);
							v382 = (((v381 as u64)) as *const u64).read_unaligned();
							(((v381 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v382 as u64), v265))[last(&v266)] as u64));
							return ;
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
}

/// `k0_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95a25f1dbb6b3f04(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u64;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	v23 = (((v11 as u64)) as *const u64).read_unaligned();
	v25 = ((v23 as u32)).wrapping_add(32u32);
	v26 = (cx.fp as u64 + 1024);
	core::ptr::write_bytes((v26 as u64) as *mut u8, 0, 16);
	(((v26 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64 + 1028);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64 + 1032);
	(((v31 as u64)) as *mut u32).write_unaligned(0u32);
	v33 = (cx.fp as u64 + 1036);
	(((v33 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v38 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v37, 0u32, v26);
	v39 = v22.wrapping_sub(1u32);
	v40 = and_r(v38, splat(v39 as u32));
	(v42, v43, v44, v45) = (v1, v40, splat(v5 as u32), v4);
	'l4: loop {
		v47 = a0.wrapping_add(((v25 as u64)));
		v48 = mul_r(splat(4u32 as u32), v43);
		v51 = { let a = at(0u64.wrapping_add((v47 as u64)), v48, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a1); let b = bits(&v42); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
		v52 = bsl_r(v42, v51, v44);
		v54 = ceq_r(v52, splat(0u32 as u32));
		v55 = and_r(v42, v54);
		v56 = orr_r(v45, v55);
		v57 = bic_r(v42, v56);
		v58 = any(&v57);
		if v58 {
			v62 = bsl_r(v57, and_r(add_r(v43, splat(1u32 as u32)), splat(v39 as u32)), v43);
			if v58 {
				(v42, v43, v44, v45) = (v57, v62, v52, v56);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i960a5b0879537cd0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v39: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16, a3, 1u32);
		v18 = (v17 as u32);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 < v23)) {
			v39 = v18;
			break 'b3;
		} else {
			v27 = v18.wrapping_sub(v23);
			v32 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v34 = v23.wrapping_add(v27.wrapping_mul(v32));
			v35 = i9d21be8198c70b02(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, 0u32, a3);
			v36 = (words1(v35)[first(&v1)] as u32);
			v37 = v34.wrapping_add(v36);
			v39 = v37;
			break 'b3;
		}
	}
	return v39;
}

/// `merge_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9642279958367e24(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `phase_encwords`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96515c7aac9893ae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v2: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v106: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	v2 = k;
	v21 = a0.wrapping_add(240u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v24 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
	v27 = (((v22.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	(v29, v30, v31) = (v2, splat(v27 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v84 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v85 = and_r(v29, v84);
				v86 = any(&v85);
				if v86 {
					v90 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v91 = v24.wrapping_add(64u32);
					v94 = add_r(add_r(splat(v91 as u32), mul_r(v90, splat(32u32 as u32))), splat(8u32 as u32));
					v97 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v85, v94), 1);
					v99 = cle_r(v97, a2);
					v100 = and_r(v85, v99);
					v101 = bic_r(v85, v99);
					v102 = bsl_r(v100, v90, v31);
					v103 = bsl_r(v101, v90, v30);
					(v29, v30, v31) = (v85, v103, v102);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = v24.wrapping_add(64u32);
			v36 = add_r(splat(v34 as u32), mul_r(v31, splat(32u32 as u32)));
			v39 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v36), 1);
			v40 = add_r(v36, splat(12u32 as u32));
			v43 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v40), 1);
			v44 = add_r(v36, splat(16u32 as u32));
			v47 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v44), 1);
			v48 = add_r(v36, splat(20u32 as u32));
			v51 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v48), 1);
			v52 = add_r(v36, splat(24u32 as u32));
			v55 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v52), 1);
			v56 = add_r(v36, splat(28u32 as u32));
			v59 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v56), 1);
			v60 = add_r(v36, splat(8u32 as u32));
			v63 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v60), 1);
			v64 = sub_r(a2, v63);
			v65 = fla(cx.fp as u64 + 14336, 32);
			v67 = ceq_r(v47, splat(1u32 as u32));
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v51, splat(0u32 as u32));
			v71 = ceq_r(v47, splat(2u32 as u32));
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v55, splat(0u32 as u32));
			v74 = fla(cx.fp as u64 + 15360, 32);
			i973e351afc8d5f1f(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v21, v69, v73, v59);
			v76 = fla(cx.fp as u64 + 23552, 32);
			cpyb((cx.fp as u64 + 15360), (cx.fp as u64 + 23552), &v2, 32);
			cpyb((cx.fp as u64 + 14336), (cx.fp as u64 + 15360), &v2, 32);
			v79 = and_r(v2, v67);
			v80 = any(&v79);
			if v80 {
				v106 = fla(cx.fp as u64 + 16384, 32);
				i0b59595a374f069f(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v79, v21, v51, v55);
				cpyb((cx.fp as u64 + 16384), (cx.fp as u64 + 23552), &v79, 32);
				cpyb((cx.fp as u64 + 14336), (cx.fp as u64 + 16384), &v79, 32);
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v113 = ceq_r(v43, splat(0u32 as u32));
		v114 = bic_r(v2, v113);
		v116 = add_r(v39, bsl_r(v114, splat(56u32 as u32), splat(48u32 as u32)));
		v119 = cat_w(and_r(v116, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v122 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v116), 1);
		v126 = lo::<1, 2>(add64(v119, mul64(sx64(v122), splat64((8i64 as i64) as u64))));
		v128 = add_r(v126, mul_r(splat(8u32 as u32), v64));
		v130 = add64(splat64(a1 as u64), cat_w(v128, R([vdupq_n_u32(0); 1])));
		v132 = i3680e855b84033ca(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, splat64(a0 as u64), splat64(a1 as u64), v39, v65, v43, bsl_r(v72, splat(0u32 as u32), v55), v64);
		{ let i = words1(v128); stj_u64(v2, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}


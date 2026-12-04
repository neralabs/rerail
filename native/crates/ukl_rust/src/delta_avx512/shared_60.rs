//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85918463f4eb7f19(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v42: u64;
	let mut v43: u32;
	let mut v54: i64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v114: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: u64;
	let mut v133: u32;
	let mut v134: bool;
	let mut v148: R<1>;
	let mut v145: u32;
	let mut v146: bool;
	let mut v139: u32;
	let mut v140: bool;
	let mut v149: bool;
	let mut v157: R<1>;
	let mut v153: u32;
	let mut v155: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v165: u32;
	let mut v159: i32;
	let mut v161: R<1>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<2>;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v239: u64;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: i64;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v328: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v380: R<2>;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v383: R<1>;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v399: R<2>;
	let mut v400: u32;
	let mut v350: bool;
	let mut v404: bool;
	let mut v353: R<1>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v411: R<2>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v474: R<2>;
	let mut v475: u32;
	let mut v476: R<2>;
	let mut v415: R<1>;
	let mut v418: R<2>;
	let mut v421: R<1>;
	let mut v424: R<2>;
	let mut v377: R<1>;
	let mut v477: R<1>;
	let mut v478: u32;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<2>;
	let mut v494: u32;
	let mut v432: u32;
	let mut v434: u64;
	let mut v436: u32;
	let mut v438: u64;
	let mut v441: u64;
	let mut v442: u32;
	let mut v461: u64;
	let mut v504: R<2>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v443: u32;
	let mut v448: u32;
	let mut v450: u64;
	let mut v454: u32;
	let mut v456: u64;
	let mut v457: i64;
	let mut v505: R<2>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v511: R<1>;
	let mut v514: R<2>;
	let mut v517: R<1>;
	let mut v520: R<2>;
	let mut v466: u64;
	let mut v570: R<2>;
	let mut v571: u64;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v574: u32;
	let mut v575: u32;
	let mut v580: R<2>;
	let mut v581: u64;
	let mut v582: R<1>;
	let mut v583: u32;
	let mut v528: u32;
	let mut v530: u64;
	let mut v532: u32;
	let mut v534: u64;
	let mut v467: u32;
	let mut v537: u64;
	let mut v538: u32;
	let mut v557: u64;
	let mut v539: u32;
	let mut v544: u32;
	let mut v546: u64;
	let mut v550: u32;
	let mut v552: u64;
	let mut v553: i64;
	let mut v562: u64;
	let mut v563: u32;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v42 = (cx.tg as u64 + 272);
		v43 = 0u32;
		v54 = 0i64;
		v57 = 0u64;
		v60 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v70 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v66 >= v70)) {
				return;
			} else {
				v75 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v80 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v75 >= v80)) {
					return;
				} else {
					v84 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v89 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v84 >= v89)) {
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
	v94 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v95 = iota(cx.lid0);
	v96 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v97 = (cx.fp as u64 + 16896);
	v98 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v100 = (cx.fp as u64 + 79872);
	{ let f = [(v100 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v98 as u64) as *mut u8, 176); }
	{ let f = [(v98 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v97 as u64) as *mut u8, 176); }
	v103 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v14, v12, v94);
	if ((v103 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v107 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v14, v12, v103);
			v111 = v10.wrapping_add((((v103.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v114 = v11.wrapping_add(((v103.wrapping_mul(v62) as u64)));
			v120 = ((v103.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v121 = v13.wrapping_add(v120);
			v122 = v14.wrapping_add(v120);
			v123 = v94.wrapping_sub(v107);
			v125 = ceq_r(v95, splat(0u32 as u32));
			v126 = any(&v125);
			if v126 {
				'b17: {
					v128 = v41.wrapping_add(0u64);
					v133 = (((v121.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v134 = (v123 >= v133);
					if v134 {
						v148 = splat(if v134 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v145 = (((v122.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v146 = (v145 != 0u32);
							if v146 {
								v157 = splat(if v146 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v153 = (((v122.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v125, splat(if ((v153 != 0u32)) { u32::MAX } else { 0 }), splat(if v146 { u32::MAX } else { 0 }));
								v157 = v155;
								break 'b24;
							}
						}
						v159 = (words1(and_r(v157, splat(1)))[first(&v125)] as i32);
						v161 = bsl_r(v125, splat(if ((v159 != 0)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v148 = v161;
						break 'b17;
					}
				}
				'b27: {
					v149 = (words1(v148)[first(&v125)] != 0);
					if v149 {
						v165 = 1u32;
						break 'b27;
					} else {
						v165 = 0u32;
						break 'b27;
					}
				}
				(((v128 as u64)) as *mut u32).write_unaligned(v165);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v139 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v140 = (v139 != 0u32);
		if v140 {
			return;
		} else {
			'b28: {
				v169 = fla(cx.fp as u64 + 29184, 208);
				v170 = fla(cx.fp as u64 + 35840, 208);
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, v111, v114, true);
				v172 = fla(cx.fp as u64 + 82432, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 82432), &v8, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v8, 208);
				v175 = fla(cx.fp as u64 + 42496, 64);
				v176 = v111.wrapping_add(4u64);
				v177 = (((v176 as u64)) as *const u32).read_unaligned();
				v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, v177);
				v179 = fla(cx.fp as u64 + 29388, 208);
				v180 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v181 = fla(cx.fp as u64 + 44544, 64);
				v183 = splat(if ((v178 == v178)) { u32::MAX } else { 0 });
				v184 = bic_r(v8, v183);
				v185 = any(&v184);
				if v185 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, splat64(v178 as u64), v180);
					v188 = fla(cx.fp as u64 + 66048, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 66048), &v8, 64);
					break 'b28;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v178, v180);
					v192 = fla(cx.fp as u64 + 66048, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 66048), &v8, 64);
					break 'b28;
				}
			}
			'b31: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v8, 64);
				v196 = (((v176 as u64)) as *const u32).read_unaligned();
				v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, v196);
				v198 = fla(cx.fp as u64 + 46848, 104);
				v200 = (((v111.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, v200);
				v202 = fla(cx.fp as u64 + 62976, 64);
				cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 42496), &v8, 64);
				v204 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
				v206 = lda_u32(add64(v204, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v207 = fla(cx.fp as u64 + 50176, 104);
				v209 = splat(if ((v201 == v201)) { u32::MAX } else { 0 });
				v210 = bic_r(v8, v209);
				v211 = (l64(v169)[first(&v8)] as u64);
				v213 = eq64(v169, splat64(v211 as u64));
				v214 = bic_r(v8, v213);
				v215 = orr_r(v210, v214);
				v216 = any(&v215);
				if v216 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, splat64(v201 as u64), v169, v206);
					v219 = fla(cx.fp as u64 + 88576, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 88576), &v8, 104);
					break 'b31;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v201, v211, v206);
					v223 = fla(cx.fp as u64 + 88576, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 88576), &v8, 104);
					break 'b31;
				}
			}
			'b34: {
				cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v8, 104);
				v227 = fla(cx.fp as u64 + 53504, 280);
				v229 = splat(if ((v197 == v197)) { u32::MAX } else { 0 });
				v230 = bic_r(v8, v229);
				v231 = orr_r(v214, v230);
				v232 = any(&v231);
				if v232 {
					i6a10327cd2d1e2e0(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v169, splat64(v197 as u64));
					v235 = fla(cx.fp as u64 + 87040, 280);
					cpyb((cx.fp as u64 + 53504), (cx.fp as u64 + 87040), &v8, 280);
					break 'b34;
				} else {
					i58e2c3bfe44824bb(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v211, v197);
					v239 = (cx.fp as u64 + 87040);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), [(v239 as u64); 16], &v8, 280);
					break 'b34;
				}
			}
			v242 = fla(cx.fp as u64 + 63232, 104);
			cpyb((cx.fp as u64 + 63232), (cx.fp as u64 + 46848), &v8, 104);
			v244 = fla(cx.fp as u64 + 66560, 280);
			cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 53504), &v8, 280);
			(v247, v248, v249) = (v8, splat(v123 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v250 = any(&v247);
					if v250 {
						v265 = add64(v244, splat64(12u64 as u64));
						v267 = mul64(cat_w(v249, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v268 = add64(v265, v267);
						v269 = lda_u32(v268, v247);
						v271 = add64(add64(v244, splat64(24u64 as u64)), v267);
						v272 = lda_u32(v271, v247);
						v275 = cge_r(v248, mul_r(v269, v272));
						v276 = and_r(v247, v275);
						v277 = any(&v276);
						if v277 {
							v280 = lda_u32(v268, v276);
							v281 = lda_u32(v271, v276);
							v284 = bsl_r(v276, sub_r(v248, mul_r(v280, v281)), v248);
							v286 = bsl_r(v276, add_r(v249, splat(1u32 as u32)), v249);
							(v247, v248, v249) = (v276, v284, v286);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v252 = add64(v244, splat64(24u64 as u64));
					v254 = mul64(cat_w(v249, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v255 = add64(v252, v254);
					v256 = lda_u32(v255, R([vdupq_n_u32(u32::MAX); 1]));
					v257 = { let w0 = words1(v248); let w1 = words1(v256); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v258 = lda_u32(v255, R([vdupq_n_u32(u32::MAX); 1]));
					v259 = { let w0 = words1(v248); let w1 = words1(v258); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v261 = ceq_r(v249, splat(0u32 as u32));
					v262 = bic_r(v8, v261);
					v263 = any(&v261);
					if v263 {
						v290 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v261, add64(v244, splat64(40u64 as u64)));
						v293 = v290;
						break 'b43;
					} else {
						v293 = splat(v43 as u32);
						break 'b43;
					}
				}
				'b46: {
					v294 = any(&v262);
					if v294 {
						v297 = lda_u32(add64(v244, v254), v262);
						v299 = add_r(add_r(v297, splat(40u32 as u32)), splat(0u32 as u32));
						v302 = ld_u32((0u64.wrapping_add((v197 as u64))) as *const u8, ix_on(v262, v299), 1);
						v303 = bsl_r(v262, v302, v293);
						v306 = v303;
						break 'b46;
					} else {
						v306 = v293;
						break 'b46;
					}
				}
				v308 = mul_r(add_r(v259, splat(1u32 as u32)), splat(1024u32 as u32));
				v310 = clt_r(v308, v306);
				v311 = bic_r(v8, v310);
				v312 = bsl_r(v311, v306, v308);
				v313 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v315 = add_r(mul_r(v259, splat(1024u32 as u32)), v95);
				(v317, v318, v319, v320, v321, v322, v323) = (v8, v315, splat64(v54 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v54 as u64), splat64(v313 as u64), splat64(v54 as u64));
				'l47: loop {
					'b52: {
						v324 = any(&v317);
						if v324 {
							v334 = clt_r(v318, v312);
							v335 = and_r(v317, v334);
							v336 = any(&v335);
							if v336 {
								'b56: {
									v339 = and_r(v335, v261);
									v340 = bic_r(v335, v261);
									v341 = any(&v339);
									if v341 {
										v345 = i8c1f9041eaaa06fc(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v339, add64(v244, splat64(40u64 as u64)), v318, v257);
										v346 = bsl_w(v339, v345, v319);
										v349 = v346;
										break 'b56;
									} else {
										v349 = v319;
										break 'b56;
									}
								}
								'b63: {
									v350 = any(&v340);
									if v350 {
										v353 = lda_u32(add64(v244, v254), v340);
										v355 = i12f46a0b3b36863d(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v340, splat64(v197 as u64), add_r(v353, splat(40u32 as u32)), v318, v257);
										v357 = bsl_w(v340, v355, v349);
										v360 = v357;
										break 'b63;
									} else {
										v360 = v349;
										break 'b63;
									}
								}
								v362 = lt64s(v360, v320);
								v363 = and_r(v335, v362);
								v364 = bic_r(v335, v362);
								v366 = bsl_w(v364, v320, bsl_w(v363, v360, v321));
								v367 = bsl_w(v335, v366, v320);
								v369 = lt64s(v322, v360);
								v370 = and_r(v335, v369);
								v371 = bic_r(v335, v369);
								v373 = bsl_w(v371, v322, bsl_w(v370, v360, v323));
								v374 = bsl_w(v335, v373, v322);
								if v336 {
									v377 = bsl_r(v335, add_r(v318, splat(v96 as u32)), v318);
									(v317, v318, v319, v320, v321, v322, v323) = (v335, v377, v360, v367, v366, v374, v373);
									continue 'l47;
								} else {
									(v326, v327) = (v367, v374);
									break 'b52;
								}
							} else {
								(v326, v327) = (v320, v322);
								break 'b52;
							}
						} else {
							(v326, v327) = (v320, v322);
							break 'b52;
						}
					}
					v328 = v326;
					v329 = and_r(v95, splat(15));
					v330 = R(core::array::from_fn(|r| vshlq_u32(v95.0[r], vdupq_n_s32(-4))));
					v331 = v96.checked_div(16u32).unwrap_or(0);
					(v380, v381, v382) = (v328, 1u32, splat64(v57 as u64));
					'l55: loop {
						v383 = lo::<1, 2>(v380);
						v384 = (v381 & 15u32);
						v385 = { let v = words1(v383); let l = words1(splat(v384 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v388 = { let v = words1((lo::<1, 2>(shr64(v380, (32u64 as u32) % 64)))); let l = words1(splat(v384 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v390 = shl64(cat_w(v388, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
						v392 = orr_r(v390, cat_w(v385, R([vdupq_n_u32(0); 1])));
						v393 = v380;
						v396 = lt64s(v393, v392);
						v397 = bic_r(v8, v396);
						v399 = bsl_w(v397, v392, bsl_w(v396, v380, v382));
						v400 = v381.wrapping_shl(1u32 as u32);
						if ((v400 < 16u32)) {
							(v380, v381, v382) = (v399, v400, v399);
							continue 'l55;
						} else {
							'b64: {
								v404 = (v331 <= 1u32);
								if v404 {
									v411 = v399;
									break 'b64;
								} else {
									'b70: {
										v408 = ceq_r(v329, splat(0u32 as u32));
										v409 = any(&v408);
										if v409 {
											v415 = mul_r(splat(2u32 as u32), v330);
											v418 = add64(splat64(v42 as u64), mul64(cat_w(v415, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v415); stj_u32(v408, (lo::<1, 2>(v399)), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v421 = add_r(v415, splat(1u32 as u32));
											v424 = add64(splat64(v42 as u64), mul64(cat_w(v421, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v421); stj_u32(v408, (lo::<1, 2>(shr64(v399, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v432 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v434 = ((v432 as u64)).wrapping_shl(32u64 as u32);
										v436 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v438 = (v434 | ((v436 as u64)));
										if ((1u32 < v331)) {
											(v441, v442) = (v438, 1u32);
											'l77: loop {
												'b87: {
													v443 = 2u32.wrapping_mul(v442);
													v448 = (((v42.wrapping_add((((v443.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v450 = ((v448 as u64)).wrapping_shl(32u64 as u32);
													v454 = (((v42.wrapping_add((((v443 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v456 = (v450 | ((v454 as u64)));
													v457 = (v441 as i64);
													if ((v457 < ((v456 as i64)))) {
														v466 = v441;
														break 'b87;
													} else {
														v466 = v456;
														break 'b87;
													}
												}
												v467 = v442.wrapping_add(1u32);
												if ((v467 < v331)) {
													(v441, v442) = (v466, v467);
													continue 'l77;
												} else {
													v461 = v466;
													break 'b78;
												}
											}
										} else {
											v461 = v438;
											break 'b78;
										}
									}
									v411 = splat64(v461 as u64);
									break 'b64;
								}
							}
							v412 = v411;
							v413 = v327;
							(v474, v475, v476) = (v413, 1u32, splat64(v57 as u64));
							'l69: loop {
								v477 = lo::<1, 2>(v474);
								v478 = (v475 & 15u32);
								v479 = { let v = words1(v477); let l = words1(splat(v478 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v482 = { let v = words1((lo::<1, 2>(shr64(v474, (32u64 as u32) % 64)))); let l = words1(splat(v478 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v484 = shl64(cat_w(v482, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
								v486 = orr_r(v484, cat_w(v479, R([vdupq_n_u32(0); 1])));
								v487 = v474;
								v490 = lt64s(v487, v486);
								v491 = bic_r(v8, v490);
								v493 = bsl_w(v491, v474, bsl_w(v490, v486, v476));
								v494 = v475.wrapping_shl(1u32 as u32);
								if ((v494 < 16u32)) {
									(v474, v475, v476) = (v493, v494, v493);
									continue 'l69;
								} else {
									'b79: {
										if v404 {
											v504 = v493;
											break 'b79;
										} else {
											'b86: {
												v501 = ceq_r(v329, splat(0u32 as u32));
												v502 = any(&v501);
												if v502 {
													v511 = mul_r(splat(2u32 as u32), v330);
													v514 = add64(splat64(v42 as u64), mul64(cat_w(v511, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v511); stj_u32(v501, (lo::<1, 2>(v493)), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v517 = add_r(v511, splat(1u32 as u32));
													v520 = add64(splat64(v42 as u64), mul64(cat_w(v517, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v517); stj_u32(v501, (lo::<1, 2>(shr64(v493, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v528 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v530 = ((v528 as u64)).wrapping_shl(32u64 as u32);
												v532 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v534 = (v530 | ((v532 as u64)));
												if ((1u32 < v331)) {
													(v537, v538) = (v534, 1u32);
													'l92: loop {
														'b96: {
															v539 = 2u32.wrapping_mul(v538);
															v544 = (((v42.wrapping_add((((v539.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v546 = ((v544 as u64)).wrapping_shl(32u64 as u32);
															v550 = (((v42.wrapping_add((((v539 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v552 = (v546 | ((v550 as u64)));
															v553 = (v537 as i64);
															if ((v553 < ((v552 as i64)))) {
																v562 = v552;
																break 'b96;
															} else {
																v562 = v537;
																break 'b96;
															}
														}
														v563 = v538.wrapping_add(1u32);
														if ((v563 < v331)) {
															(v537, v538) = (v562, v563);
															continue 'l92;
														} else {
															v557 = v562;
															break 'b93;
														}
													}
												} else {
													v557 = v534;
													break 'b93;
												}
											}
											v504 = splat64(v557 as u64);
											break 'b79;
										}
									}
									v505 = v504;
									v507 = cne_r(v95, splat(0u32 as u32));
									v508 = bic_r(v8, v507);
									v509 = any(&v508);
									if v509 {
										v570 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v571 = (((cx.fp as u64 + 63232).wrapping_add(first(&v508) as u64 * 104)) as *const u64).read_unaligned();
										v572 = fla(cx.fp as u64 + 63248, 104);
										v573 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v574 = (((cx.fp as u64 + 63248).wrapping_add(first(&v508) as u64 * 104)) as *const u32).read_unaligned();
										v575 = 16u32.wrapping_mul(v123);
										(((v571.wrapping_add(((v574.wrapping_add(v575) as u64))) as u64)) as *mut i64).write_unaligned((l64(v412)[last(&v508)] as i64));
										v580 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v581 = (((cx.fp as u64 + 63232).wrapping_add(first(&v508) as u64 * 104)) as *const u64).read_unaligned();
										v582 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v583 = (((cx.fp as u64 + 63248).wrapping_add(first(&v508) as u64 * 104)) as *const u32).read_unaligned();
										(((v581.wrapping_add(((v583.wrapping_add(v575).wrapping_add(8u32) as u64))) as u64)) as *mut i64).write_unaligned((l64(v505)[last(&v508)] as i64));
										return;
									} else {
										return;
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `enc_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85af66020427900b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<1>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v120: R<1>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		ia08e8d4b64d6d2d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, 0u32, 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		ia08e8d4b64d6d2d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, 0u32, 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				i7a82f8759dab2108(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v88, v99, v95, 8u32);
				i4692f053c9659bd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						i7a82f8759dab2108(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						i4692f053c9659bd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85c735d2cff0fb8f(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v24: R<1>;
	let mut v62: R<1>;
	v1 = k;
	v5 = 0u32;
	v6 = R([vdupq_n_u32(0); 1]);
	(v13, v14, v15, v16, v17, v18) = (v1, splat(0u32 as u32), splat(v5 as u32), a1, splat(v5 as u32), v6);
	'l1: loop {
		'b6: {
			v19 = any(&v13);
			if v19 {
				v28 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v30 = clt_r(v14, splat(v28 as u32));
				v31 = and_r(v13, v30);
				v32 = any(&v31);
				if v32 {
					v36 = add_r(splat(64u32 as u32), mul_r(v14, splat(16u32 as u32)));
					v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v36), 1);
					v40 = bsl_r(v31, v39, v15);
					v41 = ceq_r(v40, splat(32u32 as u32));
					v42 = v41;
					v43 = and_r(v31, v42);
					v45 = bsl_r(v43, sub_r(v16, splat(1u32 as u32)), v16);
					v48 = bsl_r(v43, ceq_r(v16, splat(0u32 as u32)), v41);
					v49 = and_r(v31, v48);
					v50 = add_r(v36, splat(8u32 as u32));
					v53 = ld_u8(base_on(&v49, 0u64.wrapping_add((a0 as u64))), ix_on(v49, v50), 1);
					v55 = bsl_r(v49, v53, v17);
					v56 = orr_r(v18, v49);
					v57 = bic_r(v31, v56);
					v58 = any(&v57);
					if v58 {
						v62 = bsl_r(v57, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16, v17, v18) = (v57, v62, v40, v45, v55, v56);
						continue 'l1;
					} else {
						(v21, v22, v23) = (v56, v45, v55);
						break 'b6;
					}
				} else {
					(v21, v22, v23) = (v18, v16, v17);
					break 'b6;
				}
			} else {
				(v21, v22, v23) = (v18, v16, v17);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v21);
		return bsl_r(v24, v22, v23);
	}
}

/// `probe_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i861e541a6fab93a3(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v13: R<1>;
	let mut v29: u32;
	let mut v41: i32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v96: R<1>;
	let mut v100: R<2>;
	let mut v101: u64;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v124: u64;
	let mut v126: R<2>;
	let mut v135: R<2>;
	let mut v136: i64;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v162: u32;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: u64;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v229: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v231: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v269: R<2>;
	let mut v271: u64;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v299: R<2>;
	let mut v303: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<2>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v523: bool;
	let mut v308: u64;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v317: R<1>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v354: bool;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v505: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v362: u32;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: u32;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v409: u32;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v417: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v425: u64;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v446: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v501: R<1>;
	let mut v485: u32;
	let mut v469: R<2>;
	let mut v462: R<2>;
	let mut v463: u32;
	let mut v470: R<2>;
	let mut v471: u32;
	let mut v472: R<2>;
	let mut v479: u32;
	let mut v483: R<1>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v491: u32;
	let mut v494: u32;
	v13 = k;
	v29 = 0u32;
	v41 = 0i32;
	v43 = fla(cx.fp as u64 + 512, 80);
	v44 = fla(cx.fp as u64 + 3072, 80);
	i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
	v46 = fla(cx.fp as u64 + 17408, 80);
	cpyb((cx.fp as u64 + 3072), (cx.fp as u64 + 17408), &v13, 80);
	cpyb((cx.fp as u64 + 512), (cx.fp as u64 + 3072), &v13, 80);
	v49 = a0.wrapping_add(184u64);
	{ let f = at((cx.fp as u64 + 512), iota(0), 80); core::ptr::copy(f[first(&v13)] as *const u8, (v49 as u64) as *mut u8, 80); }
	(((a0.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
	v53 = a0.wrapping_add(312u64);
	v54 = fla(cx.fp as u64 + 564, 80);
	v55 = ld_u32(((cx.fp as u64 + 564)) as *const u8, iota(0), 80);
	(((v53 as u64)) as *mut u32).write_unaligned((words1(v55)[last(&v13)] as u32));
	v57 = a0.wrapping_add(324u64);
	v58 = fla(cx.fp as u64 + 556, 80);
	v59 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
	(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v13)] as u32));
	v61 = a0.wrapping_add(328u64);
	v62 = fla(cx.fp as u64 + 560, 80);
	v63 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
	(((v61 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v13)] as u32));
	v65 = a0.wrapping_add(316u64);
	(((v65 as u64)) as *mut u32).write_unaligned(2u32);
	v67 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
	v68 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
	v69 = ceq_r(v67, v68);
	v70 = v69;
	v71 = bic_r(v13, v70);
	v72 = a0.wrapping_add(300u64);
	v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
	v76 = orr_r(v69, splat(if ((v73 == 0u32)) { u32::MAX } else { 0 }));
	v77 = and_r(v13, v76);
	v78 = bic_r(v13, v77);
	v79 = any(&v78);
	if v79 {
		'b7: {
			v81 = fla(cx.fp as u64 + 576, 80);
			v82 = cne_r(ld_u8(((cx.fp as u64 + 576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v83 = v82;
			v84 = and_r(v78, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = a0.wrapping_add(280u64);
					v89 = (((v88 as u64)) as *const u64).read_unaligned();
					if ((((((v89.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v100 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
						v101 = (((v88 as u64)) as *const u64).read_unaligned();
						v109 = lda_u64(add64(v100, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v101.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v84);
						v112 = v109;
						break 'b8;
					} else {
						v112 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				v114 = eq64(v112, splat64(0u64 as u64));
				v115 = and_r(v84, v114);
				v116 = orr_r(v77, v115);
				v117 = bic_r(v84, v116);
				v118 = any(&v117);
				if v118 {
					v120 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
					v122 = lda_u32(add64(v120, splat64(632u64 as u64)), v117);
					(((v65 as u64)) as *mut u32).write_unaligned(3u32);
					v124 = a0.wrapping_add(344u64);
					v126 = v112;
					(((v124 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v126, mul64(splat64(4u64 as u64), add64(cat_w(v122, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v117)] as u64));
					v135 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
					v136 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v117, a0, 0u32);
					v149 = lda_u32(add64(v135, add64(v112, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v136 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v122)), R([vdupq_n_u32(0); 1])))), v117);
					(((v57 as u64)) as *mut u32).write_unaligned((words1(v149)[last(&v117)] as u32));
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					v152 = orr_r(v116, v117);
					v96 = v152;
					break 'b7;
				} else {
					v96 = v116;
					break 'b7;
				}
			} else {
				v96 = v77;
				break 'b7;
			}
		}
		v97 = bic_r(v78, v96);
		v98 = any(&v97);
		if v98 {
			'b15: {
				v155 = i191d0434d3e84bbb(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v97, a0, a1);
				v157 = ceq_r(v155, R([vdupq_n_u32(0); 1]));
				v158 = and_r(v97, v157);
				v159 = any(&v158);
				if v159 {
					v162 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v162);
					v164 = orr_r(v96, v158);
					v167 = v164;
					break 'b15;
				} else {
					v167 = v96;
					break 'b15;
				}
			}
			v168 = bic_r(v97, v167);
			v169 = any(&v168);
			if v169 {
				(v173, v174, v175) = (v168, splat(0u32 as u32), splat(v29 as u32));
				'l18: loop {
					'b23: {
						v176 = any(&v173);
						if v176 {
							'b24: {
								v178 = (((v72 as u64)) as *const u32).read_unaligned();
								v179 = clt_r(v174, splat(v178 as u32));
								v180 = v179;
								v181 = and_r(v173, v180);
								v182 = fla(cx.fp as u64 + 568, 80);
								v183 = ld_u32(((cx.fp as u64 + 568)) as *const u8, iota(0), 80);
								v185 = and_r(v179, clt_r(v174, v183));
								v186 = v185;
								v187 = and_r(v173, v186);
								v188 = any(&v187);
								if v188 {
									v191 = fla(cx.fp as u64 + 536, 80);
									v192 = ld_u64(((cx.fp as u64 + 536)) as *const u8, iota(0), 80);
									v195 = lda_u8(add64(v192, cat_w(v174, R([vdupq_n_u32(0); 1]))), v187);
									v196 = v195;
									v198 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v204 = bsl_r(v187, and_r((lo::<1, 2>(shrv64(splat64(v198 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v174), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v175);
									v206 = bsl_r(v187, ceq_r(v196, v204), v185);
									(v209, v210) = (v206, v204);
									break 'b24;
								} else {
									(v209, v210) = (v185, v175);
									break 'b24;
								}
							}
							v211 = v209;
							v212 = and_r(v173, v211);
							v213 = any(&v212);
							if v213 {
								v216 = bsl_r(v212, add_r(v174, splat(1u32 as u32)), v174);
								v217 = bic_r(v212, v167);
								(v173, v174, v175) = (v217, v216, v210);
								continue 'l18;
							} else {
								(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v168, splat(0u32 as u32), splat(v29 as u32), v167, splat(v29 as u32), splat(v29 as u32), splat(v41 as u32), splat(v29 as u32), splat(v29 as u32));
								break 'b23;
							}
						} else {
							(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v168, splat(0u32 as u32), splat(v29 as u32), v167, splat(v29 as u32), splat(v29 as u32), splat(v41 as u32), splat(v29 as u32), splat(v29 as u32));
							break 'b23;
						}
					}
					'l23: loop {
						'b31: {
							v229 = any(&v220);
							if v229 {
								v235 = clt_r(v221, splat(2u32 as u32));
								v236 = v235;
								v237 = and_r(v220, v236);
								v238 = (((base_on(&v237, (v72 as u64)) as u64)) as *const u32).read_unaligned();
								v241 = and_r(v235, clt_r(v174, splat(v238 as u32)));
								v242 = and_r(v220, v241);
								v243 = any(&v242);
								if v243 {
									'b38: {
										v246 = ceq_r(v221, splat(1u32 as u32));
										v247 = v246;
										v248 = and_r(v242, v247);
										v249 = (((base_on(&v248, (v72 as u64)) as u64)) as *const u32).read_unaligned();
										v251 = and_r(v246, splat(if ((v249 == 1u32)) { u32::MAX } else { 0 }));
										v252 = v251;
										v253 = and_r(v242, v252);
										v254 = fla(cx.fp as u64 + 544, 80);
										v255 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
										v257 = and_r(v251, ne64(v255, splat64(0u64 as u64)));
										v258 = v257;
										v259 = and_r(v242, v258);
										v260 = fla(cx.fp as u64 + 552, 80);
										v261 = ld_u32(((cx.fp as u64 + 552)) as *const u8, iota(0), 80);
										v264 = and_r(v257, cne_r(v261, splat(2u32 as u32)));
										v265 = and_r(v242, v264);
										v266 = any(&v265);
										if v266 {
											v269 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
											v271 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v275 = bsl_r(v265, splat(((((v271.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v222);
											v276 = ibf53c59e5948bc5a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v265, v269, v275);
											v278 = ne64(v276, splat64(0u64 as u64));
											v279 = and_r(v265, v278);
											v280 = any(&v279);
											if v280 {
												'b46: {
													v288 = fla(cx.fp as u64 + 6400, 8);
													v289 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, splat64(a0 as u64), 0u32);
													v290 = fla(cx.fp as u64 + 6656, 8);
													v291 = (l64(v276)[first(&v279)] as u64);
													v293 = eq64(v276, splat64(v291 as u64));
													v294 = bic_r(v279, v293);
													v295 = any(&v294);
													if v295 {
														id84fbf6836c96f83(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, v276, v289);
														v299 = fla(cx.fp as u64 + 10240, 8);
														cpyb((cx.fp as u64 + 6656), (cx.fp as u64 + 10240), &v279, 8);
														break 'b46;
													} else {
														i1e78a37aaf8f8fc9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, v291, v289);
														v303 = fla(cx.fp as u64 + 10240, 8);
														cpyb((cx.fp as u64 + 6656), (cx.fp as u64 + 10240), &v279, 8);
														break 'b46;
													}
												}
												cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 6656), &v279, 8);
												(((v65 as u64)) as *mut u32).write_unaligned(5u32);
												v308 = a0.wrapping_add(336u64);
												v310 = add64(v276, splat64(136u64 as u64));
												v311 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
												v313 = sub64(v310, v311);
												(((v308 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v313); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v279)] as u32));
												v317 = ld_u32(((cx.fp as u64 + 6400)) as *const u8, iota(0), 8);
												(((v57 as u64)) as *mut u32).write_unaligned((words1(v317)[last(&v279)] as u32));
												v319 = fla(cx.fp as u64 + 6404, 8);
												v320 = ld_u32(((cx.fp as u64 + 6404)) as *const u8, iota(0), 8);
												(((v61 as u64)) as *mut u32).write_unaligned((words1(v320)[last(&v279)] as u32));
												v322 = orr_r(v223, v279);
												(v283, v284) = (v322, v275);
												break 'b38;
											} else {
												(v283, v284) = (v223, v275);
												break 'b38;
											}
										} else {
											(v283, v284) = (v223, v222);
											break 'b38;
										}
									}
									'b48: {
										v285 = bic_r(v242, v283);
										v286 = any(&v285);
										if v286 {
											v324 = fla(cx.fp as u64 + 8704, 80);
											cpyb((cx.fp as u64 + 8704), (cx.fp as u64 + 512), &v285, 80);
											v326 = fla(cx.fp as u64 + 8768, 80);
											v327 = cne_r(ld_u8(((cx.fp as u64 + 8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
											v328 = v327;
											v329 = and_r(v285, v328);
											v330 = bic_r(v285, v328);
											v331 = bsl_r(v329, splat(0u32 as u32), v224);
											v332 = ld_u64(((cx.fp as u64 + 8704)) as *const u8, iota(0), 80);
											v334 = lda_u32(add64(v332, splat64(36u64 as u64)), v330);
											v335 = bsl_r(v330, v334, v331);
											v336 = bsl_r(v285, v335, v225);
											(v348, v349, v350, v351, v352, v353) = (v285, splat(0u32 as u32), v226, v227, v228, v283);
											'l47: loop {
												v354 = any(&v348);
												if v354 {
													v357 = clt_r(v349, v336);
													v358 = and_r(v348, v357);
													v359 = any(&v358);
													if v359 {
														v362 = (words1(v349)[first(&v358)] as u32);
														v363 = i7bef509ecefe9894(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v358, v43, v362);
														v365 = lda_u32(add64(v363, splat64(0u64 as u64)), v358);
														v367 = lda_u32(add64(v363, splat64(4u64 as u64)), v358);
														v369 = ceq_r(v221, splat(0u32 as u32));
														v370 = and_r(v358, v369);
														v371 = bic_r(v358, v369);
														v372 = ceq_r(v367, splat(2u32 as u32));
														v373 = v372;
														v374 = and_r(v370, v373);
														v375 = (((base_on(&v374, (v72 as u64)) as u64)) as *const u32).read_unaligned();
														v379 = bsl_r(v370, and_r(and_r(v372, cge_r(v365, splat(v375 as u32))), splat(1)), v350);
														v380 = ceq_r(v367, splat(0u32 as u32));
														v381 = v380;
														v382 = and_r(v371, v381);
														v383 = (((base_on(&v382, (v72 as u64)) as u64)) as *const u32).read_unaligned();
														v387 = bsl_r(v371, and_r(and_r(v380, ceq_r(v365, splat(v383 as u32))), splat(1)), v379);
														v388 = cne_r(v387, R([vdupq_n_u32(0); 1]));
														(v391, v392, v393, v394, v395) = (v358, splat(0u32 as u32), v388, v351, v352);
														'l60: loop {
															'b65: {
																v396 = any(&v391);
																if v396 {
																	v409 = (((v72 as u64)) as *const u32).read_unaligned();
																	v412 = and_r(clt_r(v392, splat(v409 as u32)), v393);
																	v413 = and_r(v391, v412);
																	v414 = any(&v413);
																	if v414 {
																		v417 = add64(v363, splat64(8u64 as u64));
																		v421 = lda_u16(add64(v417, cat_w(mul_r(splat(2u32 as u32), v392), R([vdupq_n_u32(0); 1]))), v413);
																		v423 = bsl_r(v413, v421, v394);
																		v425 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																		v431 = bsl_r(v413, and_r((lo::<1, 2>(shrv64(splat64(v425 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v392), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v395);
																		v433 = bsl_r(v413, ceq_r(v423, v431), v393);
																		v434 = bic_r(v413, v353);
																		v435 = any(&v434);
																		if v435 {
																			v439 = bsl_r(v434, add_r(v392, splat(1u32 as u32)), v392);
																			(v391, v392, v393, v394, v395) = (v434, v439, v433, v423, v431);
																			continue 'l60;
																		} else {
																			(v398, v399, v400) = (v433, v423, v431);
																			break 'b65;
																		}
																	} else {
																		(v398, v399, v400) = (v393, v394, v395);
																		break 'b65;
																	}
																} else {
																	(v398, v399, v400) = (v393, v394, v395);
																	break 'b65;
																}
															}
															'b72: {
																v401 = bic_r(v358, v353);
																v403 = ceq_r(v398, R([vdupq_n_u32(0); 1]));
																v404 = and_r(v401, v403);
																v405 = bic_r(v401, v404);
																v406 = bic_r(v405, v353);
																v407 = any(&v406);
																if v407 {
																	'b73: {
																		v442 = and_r(v406, v369);
																		v443 = any(&v442);
																		if v443 {
																			(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																			i4b09cf2ca1ef6b94(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v442, splat64(a0 as u64), v363);
																			v452 = orr_r(v353, v442);
																			v455 = v452;
																			break 'b73;
																		} else {
																			v455 = v353;
																			break 'b73;
																		}
																	}
																	v456 = bic_r(v406, v404);
																	v457 = bic_r(v456, v455);
																	v458 = any(&v457);
																	if v458 {
																		'b82: {
																			if v458 {
																				v485 = (((v72 as u64)) as *const u32).read_unaligned();
																				if ((0u32 < v485)) {
																					(v462, v463) = (splat64(2611923443488327891u64 as u64), 0u32);
																					'l83: loop {
																						v464 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																						v465 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, splat64(a0 as u64), v463);
																						v467 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, v464, 0u32, v462, v465);
																						if v458 {
																							v491 = v463.wrapping_add(1u32);
																							if v458 {
																								v494 = (((v72 as u64)) as *const u32).read_unaligned();
																								if ((v491 < v494)) {
																									(v462, v463) = (v467, v491);
																									continue 'l83;
																								} else {
																									v469 = v467;
																									break 'b82;
																								}
																							} else {
																								v469 = v467;
																								break 'b82;
																							}
																						} else {
																							v469 = v467;
																							break 'b82;
																						}
																					}
																				} else {
																					v469 = splat64(2611923443488327891u64 as u64);
																					break 'b82;
																				}
																			} else {
																				v469 = splat64(2611923443488327891u64 as u64);
																				break 'b82;
																			}
																		}
																		v470 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																		v471 = (words1(v349)[first(&v457)] as u32);
																		v472 = i647d65eeae57c84d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, v470, 0u32, v471, v469);
																		(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																		(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v349)[last(&v457)] as u32));
																		(((v57 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v472, (32u64 as u32) % 64))))[last(&v457)] as u32));
																		v479 = (((v57 as u64)) as *const u32).read_unaligned();
																		(((v61 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v479 as u32), (lo::<1, 2>(v472))))[last(&v457)] as u32));
																		v483 = orr_r(v455, v457);
																		v446 = v483;
																		break 'b72;
																	} else {
																		v446 = v455;
																		break 'b72;
																	}
																} else {
																	v446 = v353;
																	break 'b72;
																}
															}
															v447 = bic_r(v358, v446);
															v448 = any(&v447);
															if v448 {
																v501 = bsl_r(v447, add_r(v349, splat(1u32 as u32)), v349);
																(v348, v349, v350, v351, v352, v353) = (v447, v501, v387, v399, v400, v446);
																continue 'l47;
															} else {
																(v339, v340, v341, v342, v343, v344) = (v446, v335, v336, v387, v399, v400);
																break 'b48;
															}
														}
													} else {
														(v339, v340, v341, v342, v343, v344) = (v353, v335, v336, v350, v351, v352);
														break 'b48;
													}
												} else {
													(v339, v340, v341, v342, v343, v344) = (v353, v335, v336, v350, v351, v352);
													break 'b48;
												}
											}
										} else {
											(v339, v340, v341, v342, v343, v344) = (v283, v224, v225, v226, v227, v228);
											break 'b48;
										}
									}
									v345 = bic_r(v242, v339);
									v346 = any(&v345);
									if v346 {
										v505 = bsl_r(v345, add_r(v221, splat(1u32 as u32)), v221);
										(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v345, v505, v284, v339, v340, v341, v342, v343, v344);
										continue 'l23;
									} else {
										v231 = v339;
										break 'b31;
									}
								} else {
									v231 = v223;
									break 'b31;
								}
							} else {
								v231 = v223;
								break 'b31;
							}
						}
						v232 = bic_r(v168, v231);
						v233 = any(&v232);
						if v233 {
							v509 = ceq_r(v174, splat(0u32 as u32));
							v510 = and_r(v232, v509);
							v511 = orr_r(v231, v510);
							v512 = bic_r(v232, v511);
							v513 = any(&v512);
							if v513 {
								v516 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
								v517 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
								(v520, v521, v522) = (v512, v516, v517);
								'l45: loop {
									'b57: {
										v523 = any(&v520);
										if v523 {
											v531 = clt_r(v521, v522);
											v532 = and_r(v520, v531);
											v533 = any(&v532);
											if v533 {
												v537 = R(core::array::from_fn(|r| vshlq_u32(add_r(v521, v522).0[r], vdupq_n_s32(-1))));
												v538 = i87a0ee76edd6f381(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v532, splat64(a0 as u64), v43, v537, v174);
												v540 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v538.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v541 = and_r(v532, v540);
												v542 = bic_r(v532, v540);
												v544 = bsl_r(v541, add_r(v537, splat(1u32 as u32)), v521);
												v545 = bsl_r(v542, v537, v522);
												v546 = bic_r(v532, v511);
												(v520, v521, v522) = (v546, v544, v545);
												continue 'l45;
											} else {
												break 'b57;
											}
										} else {
											break 'b57;
										}
									}
									(((v65 as u64)) as *mut u32).write_unaligned(0u32);
									(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v174)[last(&v512)] as u32));
									(((v57 as u64)) as *mut u32).write_unaligned((words1(v521)[last(&v512)] as u32));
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

/// `clif_f16_end_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8627711412e7969a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = (l64(a2)[first(&v0)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = idece3e8ee54aac7f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = i1555b3f4dfa66682(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
			v25 = add_r(v22, (lo::<1, 2>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = id6adde619f48f9da(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10, v15, a3);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i862bb326043cbc0a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v80: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v146: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v179: R<1>;
	let mut v184: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v188: R<2>;
	let mut v189: u64;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v238: R<1>;
	v7 = k;
	v37 = 0u32;
	v51 = (l64(a3)[first(&v7)] as u64);
	v53 = eq64(a3, splat64(v51 as u64));
	v54 = bic_r(v7, v53);
	v55 = any(&v54);
	if v55 {
		v57 = (cx.fp as u64 + 7936);
		v58 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v60 = (cx.fp as u64 + 38912);
		{ let f = [(v60 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v58 as u64) as *mut u8, 176); }
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v57 as u64) as *mut u8, 176); }
		v63 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, a27);
		v65 = ceq_r(v63, splat(4294967295u32 as u32));
		v66 = and_r(v7, v65);
		v67 = bic_r(v7, v66);
		v68 = any(&v67);
		if v68 {
			'b7: {
				v72 = (words1(v63)[first(&v67)] as u32);
				v73 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v67, a5, a3, v72);
				v75 = lda_u32(add64(a3, splat64(12u64 as u64)), v67);
				v80 = bsl_w(v67, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v63, v75), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v86 = mul64(cat_w(mul_r(v63, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v88 = bsl_w(v67, add64(splat64(a4 as u64), v86), splat64(a4 as u64));
				v90 = bsl_w(v67, add64(splat64(a5 as u64), v86), splat64(a5 as u64));
				v93 = add_r(mul_r(sub_r(splat(a27 as u32), v73), splat(16u32 as u32)), a28);
				v94 = lda_u32(a3, v67);
				v99 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(0u32 as u32), v94), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v67);
				v100 = cge_r(v93, v99);
				v101 = v100;
				v102 = bic_r(v67, v101);
				v103 = any(&v102);
				if v103 {
					v107 = lda_u32(add64(v90, splat64(360u64 as u64)), v102);
					v108 = cne_r(v107, splat(0u32 as u32));
					v109 = v108;
					v110 = bic_r(v102, v109);
					v112 = lda_u32(add64(v90, splat64(364u64 as u64)), v110);
					v115 = bsl_r(v102, orr_r(v108, cne_r(v112, splat(0u32 as u32))), v100);
					v118 = v115;
					break 'b7;
				} else {
					v118 = v100;
					break 'b7;
				}
			}
			v119 = v118;
			v120 = and_r(v67, v119);
			v121 = orr_r(v66, v120);
			v122 = bic_r(v67, v121);
			v123 = any(&v122);
			if v123 {
				v126 = cne_r(v93, splat(0u32 as u32));
				v127 = and_r(v122, v126);
				v128 = orr_r(v121, v127);
				v129 = bic_r(v122, v128);
				v130 = any(&v129);
				if v130 {
					v134 = lda_u32(add64(v80, splat64(4u64 as u64)), v129);
					v135 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v129, v57, v134);
					(v138, v139, v140, v141, v142, v143) = (v129, splat(0u32 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v144 = any(&v138);
							if v144 {
								v149 = lda_u32(add64(v135, splat64(320u64 as u64)), v138);
								v150 = bsl_r(v138, v149, v140);
								v152 = clt_r(v139, v150);
								v153 = and_r(v138, v152);
								v154 = any(&v153);
								if v154 {
									v158 = lda_u32(add64(v135, splat64(324u64 as u64)), v153);
									v159 = bsl_r(v153, v158, v141);
									v164 = bsl_r(v153, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v159, v139), splat(3u32 as u32)))), v142);
									v167 = lda_u32(add64(v135, cat_w(v164, R([vdupq_n_u32(0); 1]))), v153);
									v170 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
									v171 = and_r(v153, v170);
									v173 = bsl_r(v171, add_r(v143, splat(1u32 as u32)), v143);
									v174 = bic_r(v153, v128);
									v175 = any(&v174);
									if v175 {
										v179 = bsl_r(v174, add_r(v139, splat(1u32 as u32)), v139);
										(v138, v139, v140, v141, v142, v143) = (v174, v179, v150, v159, v164, v173);
										continue 'l12;
									} else {
										v146 = v173;
										break 'b17;
									}
								} else {
									v146 = v143;
									break 'b17;
								}
							} else {
								v146 = v143;
								break 'b17;
							}
						}
						(v182, v183) = (v129, splat(16u32 as u32));
						'l20: loop {
							'b25: {
								v184 = any(&v182);
								if v184 {
									v200 = clt_r(v183, mul_r(splat(2u32 as u32), v146));
									v201 = and_r(v182, v200);
									v202 = any(&v201);
									if v202 {
										v206 = bsl_r(v201, mul_r(v183, splat(2u32 as u32)), v183);
										v207 = bic_r(v201, v128);
										(v182, v183) = (v207, v206);
										continue 'l20;
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							v188 = cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v183)), R([vdupq_n_u32(0); 1]));
							v189 = (l64(v90)[first(&v129)] as u64);
							v190 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v129, v189, 4u32, v188);
							v192 = ceq_r(v190, R([vdupq_n_u32(0); 1]));
							v193 = and_r(v129, v192);
							v194 = orr_r(v128, v193);
							v195 = bic_r(v129, v194);
							v196 = any(&v195);
							if v196 {
								v211 = lda_u32(add64(v80, splat64(16u64 as u64)), v195);
								v212 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v195, v57, v211);
								sta_u32(add64(v212, splat64(320u64 as u64)), v195, v183);
								(v217, v218) = (v195, splat(0u32 as u32));
								'l28: loop {
									v219 = any(&v217);
									if v219 {
										v223 = clt_r(v218, mul_r(splat(4u32 as u32), v183));
										v224 = and_r(v217, v223);
										v225 = any(&v224);
										if v225 {
											sta_u32(add64(v212, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v218)), R([vdupq_n_u32(0); 1]))), v224, splat(0u32 as u32));
											v233 = bic_r(v224, v194);
											v234 = any(&v233);
											if v234 {
												v238 = bsl_r(v233, add_r(v218, splat(1u32 as u32)), v218);
												(v217, v218) = (v233, v238);
												continue 'l28;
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
		i3565151db8b200a1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v51, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `enc_pick`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86306036333b8cc4(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v7: R<1>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: bool;
	let mut v157: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: i64;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: i64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: i64;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v199: u64;
	v4 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v14 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v14 as u64) as *mut u8, 248); }
	v16 = (cx.fp as u64 + 88);
	v17 = ((((v16 as u64)) as *const u8).read_unaligned() != 0);
	if v17 {
		v19 = v14.wrapping_add(96u64);
		v20 = (cx.fp as u64 + 12800);
		{ let f = [(v19 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v20 as u64) as *mut u8, 64); }
		return ;
	} else {
		'b5: {
			v23 = (cx.fp as u64 + 7936);
			v24 = (cx.fp as u64 + 84);
			v25 = (((v24 as u64)) as *const u32).read_unaligned();
			v26 = (((v14 as u64)) as *const i64).read_unaligned();
			v27 = (cx.fp as u64 + 15360);
			(((v27 as u64)) as *mut u32).write_unaligned(0u32);
			v29 = (cx.fp as u64 + 15364);
			(((v29 as u64)) as *mut u32).write_unaligned(0u32);
			v31 = (cx.fp as u64 + 15368);
			(((v31 as u64)) as *mut u32).write_unaligned(0u32);
			v33 = (cx.fp as u64 + 15372);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			v35 = (cx.fp as u64 + 15376);
			(((v35 as u64)) as *mut u32).write_unaligned(v25);
			v37 = (cx.fp as u64 + 15384);
			(((v37 as u64)) as *mut i64).write_unaligned(v26);
			v39 = (cx.fp as u64 + 15392);
			(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v41 = (cx.fp as u64 + 15400);
			(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v43 = (cx.fp as u64 + 15408);
			(((v43 as u64)) as *mut u64).write_unaligned(1u64);
			v45 = (cx.fp as u64 + 15416);
			(((v45 as u64)) as *mut u64).write_unaligned(0u64);
			v47 = (cx.fp as u64 + 17408);
			{ let f = [(v27 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v47 as u64) as *mut u8, 64); }
			v49 = (cx.fp as u64 + 9984);
			{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v49 as u64) as *mut u8, 64); }
			{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v23 as u64) as *mut u8, 64); }
			v52 = (cx.fp as u64 + 200);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64 + 208);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v56 = v53.wrapping_add(v55);
			v57 = (cx.fp as u64 + 216);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			v59 = (cx.fp as u64 + 224);
			v60 = (((v59 as u64)) as *const u64).read_unaligned();
			v61 = v58.wrapping_add(v60);
			v62 = (cx.fp as u64 + 192);
			v63 = (((v62 as u64)) as *const u64).read_unaligned();
			if ((v56 < v63)) {
				v68 = v56;
				break 'b5;
			} else {
				v68 = v63;
				break 'b5;
			}
		}
		'b8: {
			v69 = (cx.fp as u64 + 232);
			v70 = (((v69 as u64)) as *const u64).read_unaligned();
			v72 = splat(if ((v70 < v68)) { u32::MAX } else { 0 });
			v73 = and_r(v4, v72);
			v74 = bic_r(v4, v72);
			v75 = (((base_on(&v73, (v69 as u64)) as u64)) as *const u64).read_unaligned();
			v76 = if any(&v74) { v68 } else { v75 };
			v77 = (cx.fp as u64 + 240);
			v78 = (((v77 as u64)) as *const u64).read_unaligned();
			v79 = (v78 == v61);
			if v79 {
				v81 = (((v77 as u64)) as *const u64).read_unaligned();
				v82 = (v81 < v76);
				v85 = v82;
				break 'b8;
			} else {
				v85 = v79;
				break 'b8;
			}
		}
		'b11: {
			v86 = splat(if v85 { u32::MAX } else { 0 });
			v87 = and_r(v4, v86);
			v88 = any(&v87);
			if v88 {
				(((v23 as u64)) as *mut u32).write_unaligned(4u32);
				v91 = (cx.fp as u64 + 7940);
				v92 = (cx.fp as u64 + 168);
				v93 = (((v92 as u64)) as *const u32).read_unaligned();
				(((v91 as u64)) as *mut u32).write_unaligned(v93);
				v95 = (cx.fp as u64 + 7944);
				v96 = (cx.fp as u64 + 172);
				v97 = (((v96 as u64)) as *const u32).read_unaligned();
				(((v95 as u64)) as *mut u32).write_unaligned(v97);
				v99 = (cx.fp as u64 + 7948);
				v100 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v99 as u64)) as *mut u32).write_unaligned(v100.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
				v105 = (cx.fp as u64 + 7984);
				v106 = (((v57 as u64)) as *const u64).read_unaligned();
				(((v105 as u64)) as *mut u64).write_unaligned(v106);
				v108 = (cx.fp as u64 + 7992);
				v109 = (((v59 as u64)) as *const u64).read_unaligned();
				(((v108 as u64)) as *mut u64).write_unaligned(v109);
				v111 = (cx.fp as u64 + 12800);
				{ let f = [(v23 as u64); 16]; core::ptr::copy(f[first(&v87)] as *const u8, (v111 as u64) as *mut u8, 64); }
				v115 = v87;
				break 'b11;
			} else {
				v115 = v7;
				break 'b11;
			}
		}
		v116 = bic_r(v4, v115);
		v117 = any(&v116);
		if v117 {
			v119 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v119 == v56)) {
				(((v23 as u64)) as *mut u32).write_unaligned(2u32);
				v124 = (cx.fp as u64 + 7940);
				v125 = (cx.fp as u64 + 160);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				(((v124 as u64)) as *mut u32).write_unaligned(v126);
				v128 = (cx.fp as u64 + 7944);
				v129 = (cx.fp as u64 + 164);
				v130 = (((v129 as u64)) as *const u32).read_unaligned();
				(((v128 as u64)) as *mut u32).write_unaligned(v130);
				v132 = (cx.fp as u64 + 7948);
				v133 = (cx.fp as u64 + 80);
				v134 = (((v133 as u64)) as *const u32).read_unaligned();
				(((v132 as u64)) as *mut u32).write_unaligned(v134);
				v136 = (cx.fp as u64 + 7984);
				v137 = (((v52 as u64)) as *const u64).read_unaligned();
				(((v136 as u64)) as *mut u64).write_unaligned(v137);
				v139 = (cx.fp as u64 + 7992);
				v140 = (((v54 as u64)) as *const u64).read_unaligned();
				(((v139 as u64)) as *mut u64).write_unaligned(v140);
				v142 = (cx.fp as u64 + 12800);
				{ let f = [(v23 as u64); 16]; core::ptr::copy(f[first(&v116)] as *const u8, (v142 as u64) as *mut u8, 64); }
				return ;
			} else {
				if v117 {
					'b20: {
						v146 = (((v77 as u64)) as *const u64).read_unaligned();
						v147 = (((v69 as u64)) as *const u64).read_unaligned();
						v148 = (v146 == v147);
						if v148 {
							v151 = (((v69 as u64)) as *const u64).read_unaligned();
							v152 = (((v62 as u64)) as *const u64).read_unaligned();
							v154 = if any(&v116) { ((v151 < v152)) } else { v148 };
							v157 = v154;
							break 'b20;
						} else {
							v157 = v148;
							break 'b20;
						}
					}
					'b23: {
						v158 = splat(if v157 { u32::MAX } else { 0 });
						v159 = and_r(v116, v158);
						v160 = any(&v159);
						if v160 {
							(((v23 as u64)) as *mut u32).write_unaligned(3u32);
							v163 = (cx.fp as u64 + 7940);
							v164 = (cx.fp as u64 + 176);
							v165 = (((v164 as u64)) as *const u32).read_unaligned();
							(((v163 as u64)) as *mut u32).write_unaligned(v165);
							v167 = (cx.fp as u64 + 7960);
							v168 = (cx.fp as u64 + 24);
							v169 = (((v168 as u64)) as *const i64).read_unaligned();
							(((v167 as u64)) as *mut i64).write_unaligned(v169);
							v171 = (cx.fp as u64 + 7968);
							v172 = (cx.fp as u64 + 32);
							v173 = (((v172 as u64)) as *const i64).read_unaligned();
							(((v171 as u64)) as *mut i64).write_unaligned(v173);
							v175 = (cx.fp as u64 + 7976);
							v176 = (cx.fp as u64 + 184);
							v177 = (((v176 as u64)) as *const i64).read_unaligned();
							(((v175 as u64)) as *mut i64).write_unaligned(v177);
							v179 = (cx.fp as u64 + 7984);
							v180 = (((v69 as u64)) as *const u64).read_unaligned();
							(((v179 as u64)) as *mut u64).write_unaligned(v180);
							v182 = (cx.fp as u64 + 12800);
							{ let f = [(v23 as u64); 16]; core::ptr::copy(f[first(&v159)] as *const u8, (v182 as u64) as *mut u8, 64); }
							v184 = orr_r(v115, v159);
							v187 = v184;
							break 'b23;
						} else {
							v187 = v115;
							break 'b23;
						}
					}
					v188 = bic_r(v116, v187);
					v189 = any(&v188);
					if v189 {
						(((v23 as u64)) as *mut u32).write_unaligned(1u32);
						v192 = (cx.fp as u64 + 7940);
						v193 = (cx.fp as u64 + 160);
						v194 = (((v193 as u64)) as *const u32).read_unaligned();
						(((v192 as u64)) as *mut u32).write_unaligned(v194);
						v196 = (cx.fp as u64 + 7984);
						v197 = (((v62 as u64)) as *const u64).read_unaligned();
						(((v196 as u64)) as *mut u64).write_unaligned(v197);
						v199 = (cx.fp as u64 + 12800);
						{ let f = [(v23 as u64); 16]; core::ptr::copy(f[first(&v188)] as *const u8, (v199 as u64) as *mut u8, 64); }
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

/// `cands_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i867d72b7a38a9729(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<2>;
	v0 = k;
	v4 = 0u32;
	v7 = fla(cx.fp as u64 + 5888, 24);
	v8 = lda_u32(a1, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v8, |j| (((cx.fp as u64 + 5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla(cx.fp as u64 + 5892, 24);
	v11 = add64(a1, splat64(4u64 as u64));
	v12 = lda_u32(v11, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v12, |j| (((cx.fp as u64 + 5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 5896, 24);
	v15 = lda_u32(a1, v0);
	v16 = i5e2ab2b362a5857c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v15);
	{ let i = words1(iota(0)); stj_u32(v0, v16, |j| (((cx.fp as u64 + 5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 5900, 24);
	v19 = lda_u32(v11, v0);
	v20 = i5e2ab2b362a5857c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, v20, |j| (((cx.fp as u64 + 5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = lda_u32(v11, v0);
	(v24, v25, v26) = (v0, v22, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v45 = cne_r(v25, splat(4294967295u32 as u32));
				v46 = v45;
				v47 = and_r(v24, v46);
				v48 = lda_u32(a1, v47);
				v51 = and_r(v45, cne_r(v25, v48));
				v52 = and_r(v24, v51);
				v53 = any(&v52);
				if v53 {
					'b11: {
						v56 = fla(cx.fp as u64 + 7168, 80);
						v57 = fla(cx.fp as u64 + 9728, 80);
						v58 = (l64(a0)[first(&v52)] as u64);
						v60 = eq64(a0, splat64(v58 as u64));
						v61 = bic_r(v52, v60);
						v62 = any(&v61);
						if v62 {
							ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, a0, v25);
							v66 = fla(cx.fp as u64 + 22016, 80);
							cpyb((cx.fp as u64 + 9728), (cx.fp as u64 + 22016), &v52, 80);
							break 'b11;
						} else {
							i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v58, v25);
							v70 = fla(cx.fp as u64 + 22016, 80);
							cpyb((cx.fp as u64 + 9728), (cx.fp as u64 + 22016), &v52, 80);
							break 'b11;
						}
					}
					cpyb((cx.fp as u64 + 7168), (cx.fp as u64 + 9728), &v52, 80);
					v74 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v56);
					v76 = bsl_r(v52, add_r(v26, v74), v26);
					v77 = fla(cx.fp as u64 + 7220, 80);
					v78 = ld_u32(((cx.fp as u64 + 7220)) as *const u8, iota(0), 80);
					v79 = bsl_r(v52, v78, v25);
					(v24, v25, v26) = (v52, v79, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v29 = fla(cx.fp as u64 + 5908, 24);
			v30 = lda_u32(a1, v0);
			v31 = ceq_r(v30, splat(4294967295u32 as u32));
			v32 = v31;
			v33 = bic_r(v0, v32);
			v34 = lda_u32(a1, v33);
			{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v31, cne_r(v25, v34)), splat(1)), |j| (((cx.fp as u64 + 5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v38 = fla(cx.fp as u64 + 5904, 24);
			v39 = cne_r(ld_u8(((cx.fp as u64 + 5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v40);
			v43 = any(&v41);
			if v43 {
				v81 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v82 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v84 = cgt_r(v81, v82);
				v85 = and_r(v41, v84);
				v86 = bic_r(v41, v84);
				v87 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v88 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v89 = bsl_r(v86, v88, v87);
				v92 = v89;
				break 'b12;
			} else {
				v92 = splat(v4 as u32);
				break 'b12;
			}
		}
		v93 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
		v94 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v42, add_r(sub_r(v93, v94), v26), v92), |j| (((cx.fp as u64 + 5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 12288, 24);
		cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 5888), &v0, 24);
		return ;
	}
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86f2dd5ef38c4d1e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = ie094f5493c6b5387(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
				v33 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
				v40 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v42 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v40.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = any(&v44);
				if v45 {
					v51 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v44, a0, a1, a2, a3, a4);
					v53 = bsl_r(v44, ceq_r(v51, splat(4294967295u32 as u32)), v42);
					v56 = v53;
					break 'b6;
				} else {
					v56 = v42;
					break 'b6;
				}
			}
			v57 = v56;
			v58 = bic_r(v1, v57);
			v60 = orr_r(v31, bsl_r(v58, splat(0u32 as u32), splat(2147483648u32 as u32)));
			v49 = v60;
			break 'b5;
		} else {
			v47 = ibe14e65ffb0b2d41(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i872216a27d00f737(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i878fdf0ef71f8178(cx: Cx) {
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
	i7213dd19d437e075(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i879c53adb0d8cd23(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: bool) -> R<2> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: u32;
	let mut v12: bool;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v8 = (((a1 as u64)) as *const u32).read_unaligned();
		v10 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if a3 {
			v12 = (v8 == 0u32);
			v15 = v12;
			break 'b3;
		} else {
			v15 = a3;
			break 'b3;
		}
	}
	'b6: {
		if v15 {
			v18 = i49008071ee639b18(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, v10.wrapping_add(a2), 0u32);
			v21 = v18;
			break 'b6;
		} else {
			v21 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	return v21;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87a0ee76edd6f381(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v14: i32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v78: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = 0i32;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			(v32, v33, v34, v35, v36, v37) = (v1, splat(0u32 as u32), splat(v8 as u32), splat(v14 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v38 = any(&v32);
					if v38 {
						v46 = clt_r(v33, a3);
						v47 = and_r(v32, v46);
						v48 = any(&v47);
						if v48 {
							v52 = lda_u64(add64(a0, splat64(280u64 as u64)), v47);
							v58 = bsl_r(v47, and_r((lo::<1, 2>(shrv64(v52, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v33), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v34);
							v59 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a1, a2, v58);
							v60 = (words1(v33)[first(&v47)] as u32);
							v61 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a0, v60);
							v63 = ne64(v59, v61);
							v64 = and_r(v47, v63);
							v66 = lt64s(v59, v61);
							v67 = and_r(v64, v66);
							v68 = bic_r(v64, v66);
							v70 = bsl_r(v68, splat((1i64 as i32) as u32), bsl_r(v67, splat((-1i64 as i32) as u32), v35));
							v71 = bsl_r(v64, v70, v36);
							v72 = orr_r(v37, v64);
							v73 = bic_r(v47, v72);
							v74 = any(&v73);
							if v74 {
								v78 = bsl_r(v73, add_r(v33, splat(1u32 as u32)), v33);
								(v32, v33, v34, v35, v36, v37) = (v73, v78, v58, v70, v71, v72);
								continue 'l3;
							} else {
								(v40, v41) = (v72, v71);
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
				v43 = bsl_r(v42, splat((0i64 as i32) as u32), v41);
				v30 = v43;
				break 'b4;
			}
		} else {
			v28 = i7792a04f82d30dd4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, a3);
			v30 = v28;
			break 'b4;
		}
	}
	return v30;
}

/// `text_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87a7dadd9fd9ab85(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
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
							v139 = i6315e90ecf1c90ff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v135, splat(92u32 as u32), a2);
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
																	v205 = i6315e90ecf1c90ff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v168, splat(34u32 as u32), a2);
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
														v209 = i6315e90ecf1c90ff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v172, splat(92u32 as u32), a2);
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
													v213 = i6315e90ecf1c90ff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, splat(10u32 as u32), a2);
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
												v217 = i6315e90ecf1c90ff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, splat(9u32 as u32), a2);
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
											v221 = i6315e90ecf1c90ff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v184, splat(13u32 as u32), a2);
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
											v225 = if2d0270709a109c8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v188, a0, a1);
											v227 = ceq_r(v225, splat(4294967295u32 as u32));
											v228 = and_r(v188, v227);
											v229 = bic_r(v188, v227);
											v230 = bsl_r(v228, splat(4294967295u32 as u32), v162);
											v231 = any(&v229);
											if v231 {
												v234 = i6315e90ecf1c90ff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v229, v225, a2);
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
									v244 = i6315e90ecf1c90ff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v192, splat(92u32 as u32), a2);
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
			v48 = i27a9a7acd6bc869b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v23, v27, v32);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `wv_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i884ed138d57c8f01(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	'b4: {
		v1 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v22 = (l64(a0)[first(&v1)] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = (l64(a1)[first(&v1)] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v1)] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v1, v33);
		v35 = orr_r(v30, v34);
		v36 = (l64(a3)[first(&v1)] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a4)[first(&v1)] as u64);
		v43 = eq64(a4, splat64(v41 as u64));
		v44 = bic_r(v1, v43);
		v45 = orr_r(v40, v44);
		v46 = (l64(a5)[first(&v1)] as u64);
		v48 = eq64(a5, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = orr_r(v45, v49);
		v51 = (l64(a6)[first(&v1)] as u64);
		v53 = eq64(a6, splat64(v51 as u64));
		v54 = bic_r(v1, v53);
		v55 = orr_r(v50, v54);
		v56 = (l64(a7)[first(&v1)] as u64);
		v58 = eq64(a7, splat64(v56 as u64));
		v59 = bic_r(v1, v58);
		v60 = orr_r(v55, v59);
		v61 = any(&v60);
		if v61 {
			v64 = lda_u32(add64(a7, splat64(320u64 as u64)), v1);
			v65 = sub_r(v64, splat(1u32 as u32));
			v66 = i9235914ed07aec4b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
			v67 = and_r(v66, v65);
			(v73, v74, v75, v76, v77) = (v1, splat(0u32 as u32), v67, splat(v17 as u32), v15);
			'l3: loop {
				'b9: {
					v78 = any(&v73);
					if v78 {
						v86 = cle_r(v74, v65);
						v87 = and_r(v73, v86);
						v88 = any(&v87);
						if v88 {
							'b12: {
								v97 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v75), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v87);
								v99 = ceq_r(v97, splat(0u32 as u32));
								v100 = and_r(v87, v99);
								v101 = bsl_r(v100, splat(4294967295u32 as u32), v76);
								v102 = orr_r(v77, v100);
								v103 = bic_r(v87, v102);
								v104 = any(&v103);
								if v104 {
									v108 = i024295ee5e53d1fa(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v103, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v97, splat(1u32 as u32)), a11, a12);
									v109 = v108;
									v110 = and_r(v103, v109);
									v111 = bsl_r(v110, v75, v101);
									v112 = orr_r(v102, v110);
									v113 = bic_r(v103, v112);
									v116 = bsl_r(v113, and_r(add_r(v75, splat(1u32 as u32)), v65), v75);
									(v119, v120, v121) = (v112, v116, v111);
									break 'b12;
								} else {
									(v119, v120, v121) = (v102, v75, v101);
									break 'b12;
								}
							}
							v122 = bic_r(v87, v119);
							v123 = any(&v122);
							if v123 {
								v126 = bsl_r(v122, add_r(v74, splat(1u32 as u32)), v74);
								(v73, v74, v75, v76, v77) = (v122, v126, v120, v121, v119);
								continue 'l3;
							} else {
								(v80, v81) = (v119, v121);
								break 'b9;
							}
						} else {
							(v80, v81) = (v77, v76);
							break 'b9;
						}
					} else {
						(v80, v81) = (v77, v76);
						break 'b9;
					}
				}
				v82 = bic_r(v1, v80);
				v83 = bsl_r(v82, splat(4294967295u32 as u32), v81);
				v71 = v83;
				break 'b4;
			}
		} else {
			v69 = i11af56c2c90b1477(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v22, v26, v31, v36, v41, v46, v51, v56, a8, a9, a10, a11, a12);
			v71 = v69;
			break 'b4;
		}
	}
	return v71;
}


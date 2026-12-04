//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d843bd9c831909a(cx: Cx) {
	let mut v10: R<1>;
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
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v50: u32;
	let mut v57: i64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v104: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v115: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: u64;
	let mut v134: u32;
	let mut v135: bool;
	let mut v149: R<1>;
	let mut v146: u32;
	let mut v147: bool;
	let mut v140: u32;
	let mut v141: bool;
	let mut v150: bool;
	let mut v158: R<1>;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v166: u32;
	let mut v160: i32;
	let mut v162: R<1>;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: R<2>;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: i64;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v375: R<1>;
	let mut v376: u32;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<2>;
	let mut v391: u32;
	let mut v347: bool;
	let mut v395: bool;
	let mut v350: R<1>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v357: R<2>;
	let mut v402: R<2>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<2>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v367: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v465: R<2>;
	let mut v466: u32;
	let mut v406: R<1>;
	let mut v409: R<2>;
	let mut v412: R<1>;
	let mut v415: R<2>;
	let mut v370: R<1>;
	let mut v467: R<1>;
	let mut v468: u32;
	let mut v469: R<1>;
	let mut v472: R<1>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<2>;
	let mut v483: u32;
	let mut v423: u32;
	let mut v425: u64;
	let mut v427: u32;
	let mut v429: u64;
	let mut v432: u64;
	let mut v433: u32;
	let mut v452: u64;
	let mut v493: R<2>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v434: u32;
	let mut v439: u32;
	let mut v441: u64;
	let mut v445: u32;
	let mut v447: u64;
	let mut v448: i64;
	let mut v494: R<2>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v500: R<1>;
	let mut v503: R<2>;
	let mut v506: R<1>;
	let mut v509: R<2>;
	let mut v457: u64;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<1>;
	let mut v562: u32;
	let mut v567: R<2>;
	let mut v568: R<1>;
	let mut v517: u32;
	let mut v519: u64;
	let mut v521: u32;
	let mut v523: u64;
	let mut v458: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v546: u64;
	let mut v528: u32;
	let mut v533: u32;
	let mut v535: u64;
	let mut v539: u32;
	let mut v541: u64;
	let mut v542: i64;
	let mut v551: u64;
	let mut v552: u32;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 1]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v44 = (cx.tg as u64 + 528);
		v50 = 0u32;
		v57 = 0i64;
		v61 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v67 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v71 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v67 >= v71)) {
				return;
			} else {
				v76 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v81 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v76 >= v81)) {
					return;
				} else {
					v85 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v90 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v85 >= v90)) {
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
	v95 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v96 = iota(cx.lid0);
	v97 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v98 = (cx.fp as u64 + 16896);
	v99 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v101 = (cx.fp as u64 + 80896);
	{ let f = [(v101 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v99 as u64) as *mut u8, 176); }
	{ let f = [(v99 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v98 as u64) as *mut u8, 176); }
	v104 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, v16, v14, v95);
	if ((v104 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v108 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, v16, v14, v104);
			v112 = v12.wrapping_add((((v104.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v115 = v13.wrapping_add(((v104.wrapping_mul(v63) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = v15.wrapping_add(v121);
			v123 = v16.wrapping_add(v121);
			v124 = v95.wrapping_sub(v108);
			v126 = ceq_r(v96, splat(0u32 as u32));
			v127 = any(&v126);
			if v127 {
				'b17: {
					v129 = v43.wrapping_add(0u64);
					v134 = (((v122.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v135 = (v124 >= v134);
					if v135 {
						v149 = splat(if v135 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v146 = (((v123.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v147 = (v146 != 0u32);
							if v147 {
								v158 = splat(if v147 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v154 = (((v123.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v156 = bsl_r(v126, splat(if ((v154 != 0u32)) { u32::MAX } else { 0 }), splat(if v147 { u32::MAX } else { 0 }));
								v158 = v156;
								break 'b24;
							}
						}
						v160 = (words1(and_r(v158, splat(1)))[first(&v126)] as i32);
						v162 = bsl_r(v126, splat(if ((v160 != 0)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v149 = v162;
						break 'b17;
					}
				}
				'b27: {
					v150 = (words1(v149)[first(&v126)] != 0);
					if v150 {
						v166 = 1u32;
						break 'b27;
					} else {
						v166 = 0u32;
						break 'b27;
					}
				}
				(((v129 as u64)) as *mut u32).write_unaligned(v166);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v140 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v141 = (v140 != 0u32);
		if v141 {
			return;
		} else {
			'b28: {
				v170 = fla(cx.fp as u64 + 29184, 216);
				v171 = fla(cx.fp as u64 + 36096, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, v98, v112, v115, false);
				v173 = fla(cx.fp as u64 + 83968, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 83968), iota(0), 216), &v10, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v10, 216);
				v176 = fla(cx.fp as u64 + 43008, 64);
				v177 = v112.wrapping_add(4u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, v98, v178);
				v180 = fla(cx.fp as u64 + 29396, 216);
				v181 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v182 = fla(cx.fp as u64 + 45056, 64);
				v184 = splat(if ((v179 == v179)) { u32::MAX } else { 0 });
				v185 = bic_r(v10, v184);
				v186 = any(&v185);
				if v186 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, splat64(v179 as u64), v181);
					v189 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v10, 64);
					break 'b28;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, v179, v181);
					v193 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v10, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v10, 64);
				v197 = (((v177 as u64)) as *const u32).read_unaligned();
				v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, v98, v197);
				v199 = fla(cx.fp as u64 + 47360, 104);
				v201 = (((v112.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v202 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, v98, v201);
				v203 = fla(cx.fp as u64 + 64000, 64);
				cpy(at((cx.fp as u64 + 64000), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v10, 64);
				v205 = ld_u64(((cx.fp as u64 + 64000)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v208 = fla(cx.fp as u64 + 50688, 104);
				v210 = splat(if ((v202 == v202)) { u32::MAX } else { 0 });
				v211 = bic_r(v10, v210);
				v212 = (l64(v170)[first(&v10)] as u64);
				v214 = eq64(v170, splat64(v212 as u64));
				v215 = bic_r(v10, v214);
				v216 = orr_r(v211, v215);
				v217 = any(&v216);
				if v217 {
					i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, splat64(v202 as u64), v170, v207);
					v220 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v10, 104);
					break 'b31;
				} else {
					ia81e598fd0e9409a(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, v202, v212, v207);
					v224 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v10, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v10, 104);
				v228 = fla(cx.fp as u64 + 54016, 288);
				v230 = splat(if ((v198 == v198)) { u32::MAX } else { 0 });
				v231 = bic_r(v10, v230);
				v232 = orr_r(v215, v231);
				v233 = any(&v232);
				if v233 {
					i14b86ea956d4d611(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, v170, splat64(v198 as u64));
					v236 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v10, 288);
					break 'b34;
				} else {
					icc6e3a4e719ce27f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v10, v212, v198);
					v240 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v10, 288);
					break 'b34;
				}
			}
			v243 = fla(cx.fp as u64 + 64256, 104);
			cpy(at((cx.fp as u64 + 64256), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v10, 104);
			v245 = fla(cx.fp as u64 + 67584, 288);
			cpy(at((cx.fp as u64 + 67584), iota(0), 288), at((cx.fp as u64 + 54016), iota(0), 288), &v10, 288);
			(v248, v249, v250) = (v10, splat(v124 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v251 = any(&v248);
					if v251 {
						v266 = add64(v245, splat64(12u64 as u64));
						v268 = mul64(cat_w(v250, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v269 = add64(v266, v268);
						v270 = lda_u32(v269, v248);
						v272 = add64(add64(v245, splat64(24u64 as u64)), v268);
						v273 = lda_u32(v272, v248);
						v276 = cge_r(v249, mul_r(v270, v273));
						v277 = and_r(v248, v276);
						v278 = any(&v277);
						if v278 {
							v281 = lda_u32(v269, v277);
							v282 = lda_u32(v272, v277);
							v285 = bsl_r(v277, sub_r(v249, mul_r(v281, v282)), v249);
							v287 = bsl_r(v277, add_r(v250, splat(1u32 as u32)), v250);
							(v248, v249, v250) = (v277, v285, v287);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v253 = add64(v245, splat64(24u64 as u64));
					v255 = mul64(cat_w(v250, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v256 = add64(v253, v255);
					v257 = lda_u32(v256, R([vdupq_n_u32(u32::MAX); 1]));
					v258 = { let w0 = words1(v249); let w1 = words1(v257); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v259 = lda_u32(v256, R([vdupq_n_u32(u32::MAX); 1]));
					v260 = { let w0 = words1(v249); let w1 = words1(v259); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v262 = ceq_r(v250, splat(0u32 as u32));
					v263 = bic_r(v10, v262);
					v264 = any(&v262);
					if v264 {
						v291 = ia30808b8d9a55259(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v262, add64(v245, splat64(40u64 as u64)));
						v294 = v291;
						break 'b43;
					} else {
						v294 = splat(v50 as u32);
						break 'b43;
					}
				}
				'b46: {
					v295 = any(&v263);
					if v295 {
						v298 = lda_u32(add64(v245, v255), v263);
						v300 = add_r(add_r(v298, splat(40u32 as u32)), splat(0u32 as u32));
						v303 = ld_u32((0u64.wrapping_add((v198 as u64))) as *const u8, ix_on(v263, v300), 1);
						v304 = bsl_r(v263, v303, v294);
						v307 = v304;
						break 'b46;
					} else {
						v307 = v294;
						break 'b46;
					}
				}
				v309 = mul_r(add_r(v260, splat(1u32 as u32)), splat(1024u32 as u32));
				v311 = clt_r(v309, v307);
				v312 = bic_r(v10, v311);
				v313 = bsl_r(v312, v307, v309);
				v314 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v316 = add_r(mul_r(v260, splat(1024u32 as u32)), v96);
				(v318, v319, v320, v321) = (v10, v316, splat64((9223372036854775807i64 as i64) as u64), splat64(v314 as u64));
				'l47: loop {
					'b52: {
						v322 = any(&v318);
						if v322 {
							v332 = clt_r(v319, v313);
							v333 = and_r(v318, v332);
							v334 = any(&v333);
							if v334 {
								'b56: {
									v337 = and_r(v333, v262);
									v338 = bic_r(v333, v262);
									v339 = any(&v337);
									if v339 {
										v343 = i2c834ab7089b788c(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v337, add64(v245, splat64(40u64 as u64)), v319, v258);
										v346 = v343;
										break 'b56;
									} else {
										v346 = splat64(v57 as u64);
										break 'b56;
									}
								}
								'b63: {
									v347 = any(&v338);
									if v347 {
										v350 = lda_u32(add64(v245, v255), v338);
										v352 = i6535045211cbf738(Cx { fp: cx.fp.wrapping_add(82432), ..cx }, v338, splat64(v198 as u64), add_r(v350, splat(40u32 as u32)), v319, v258);
										v354 = bsl_w(v338, v352, v346);
										v357 = v354;
										break 'b63;
									} else {
										v357 = v346;
										break 'b63;
									}
								}
								v359 = lt64s(v357, v320);
								v360 = bic_r(v333, v359);
								v362 = bsl_w(v333, bsl_w(v360, v320, v357), v320);
								v364 = lt64s(v321, v357);
								v365 = bic_r(v333, v364);
								v367 = bsl_w(v333, bsl_w(v365, v321, v357), v321);
								if v334 {
									v370 = bsl_r(v333, add_r(v319, splat(v97 as u32)), v319);
									(v318, v319, v320, v321) = (v333, v370, v362, v367);
									continue 'l47;
								} else {
									(v324, v325) = (v362, v367);
									break 'b52;
								}
							} else {
								(v324, v325) = (v320, v321);
								break 'b52;
							}
						} else {
							(v324, v325) = (v320, v321);
							break 'b52;
						}
					}
					v326 = v324;
					v327 = and_r(v96, splat(7));
					v328 = R(core::array::from_fn(|r| vshlq_u32(v96.0[r], vdupq_n_s32(-3))));
					v329 = v97.checked_div(8u32).unwrap_or(0);
					(v373, v374) = (v326, 1u32);
					'l55: loop {
						v375 = lo::<1, 2>(v373);
						v376 = (v374 & 7u32);
						v377 = { let v = words1(v375); let l = words1(splat(v376 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v380 = { let v = words1((lo::<1, 2>(shr64(v373, (32u64 as u32) % 64)))); let l = words1(splat(v376 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v382 = shl64(cat_w(v380, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
						v384 = orr_r(v382, cat_w(v377, R([vdupq_n_u32(0); 1])));
						v385 = v373;
						v388 = lt64s(v385, v384);
						v389 = bic_r(v10, v388);
						v390 = bsl_w(v389, v384, v373);
						v391 = v374.wrapping_shl(1u32 as u32);
						if ((v391 < 8u32)) {
							(v373, v374) = (v390, v391);
							continue 'l55;
						} else {
							'b64: {
								v395 = (v329 <= 1u32);
								if v395 {
									v402 = v390;
									break 'b64;
								} else {
									'b70: {
										v399 = ceq_r(v327, splat(0u32 as u32));
										v400 = any(&v399);
										if v400 {
											v406 = mul_r(splat(2u32 as u32), v328);
											v409 = add64(splat64(v44 as u64), mul64(cat_w(v406, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v406); stj_u32(v399, (lo::<1, 2>(v390)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v412 = add_r(v406, splat(1u32 as u32));
											v415 = add64(splat64(v44 as u64), mul64(cat_w(v412, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v412); stj_u32(v399, (lo::<1, 2>(shr64(v390, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v423 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v425 = ((v423 as u64)).wrapping_shl(32u64 as u32);
										v427 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v429 = (v425 | ((v427 as u64)));
										if ((1u32 < v329)) {
											(v432, v433) = (v429, 1u32);
											'l77: loop {
												'b87: {
													v434 = 2u32.wrapping_mul(v433);
													v439 = (((v44.wrapping_add((((v434.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v441 = ((v439 as u64)).wrapping_shl(32u64 as u32);
													v445 = (((v44.wrapping_add((((v434 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v447 = (v441 | ((v445 as u64)));
													v448 = (v432 as i64);
													if ((v448 < ((v447 as i64)))) {
														v457 = v432;
														break 'b87;
													} else {
														v457 = v447;
														break 'b87;
													}
												}
												v458 = v433.wrapping_add(1u32);
												if ((v458 < v329)) {
													(v432, v433) = (v457, v458);
													continue 'l77;
												} else {
													v452 = v457;
													break 'b78;
												}
											}
										} else {
											v452 = v429;
											break 'b78;
										}
									}
									v402 = splat64(v452 as u64);
									break 'b64;
								}
							}
							v403 = v402;
							v404 = v325;
							(v465, v466) = (v404, 1u32);
							'l69: loop {
								v467 = lo::<1, 2>(v465);
								v468 = (v466 & 7u32);
								v469 = { let v = words1(v467); let l = words1(splat(v468 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v472 = { let v = words1((lo::<1, 2>(shr64(v465, (32u64 as u32) % 64)))); let l = words1(splat(v468 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v474 = shl64(cat_w(v472, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
								v476 = orr_r(v474, cat_w(v469, R([vdupq_n_u32(0); 1])));
								v477 = v465;
								v480 = lt64s(v477, v476);
								v481 = bic_r(v10, v480);
								v482 = bsl_w(v481, v465, v476);
								v483 = v466.wrapping_shl(1u32 as u32);
								if ((v483 < 8u32)) {
									(v465, v466) = (v482, v483);
									continue 'l69;
								} else {
									'b79: {
										if v395 {
											v493 = v482;
											break 'b79;
										} else {
											'b86: {
												v490 = ceq_r(v327, splat(0u32 as u32));
												v491 = any(&v490);
												if v491 {
													v500 = mul_r(splat(2u32 as u32), v328);
													v503 = add64(splat64(v44 as u64), mul64(cat_w(v500, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v500); stj_u32(v490, (lo::<1, 2>(v482)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v506 = add_r(v500, splat(1u32 as u32));
													v509 = add64(splat64(v44 as u64), mul64(cat_w(v506, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v506); stj_u32(v490, (lo::<1, 2>(shr64(v482, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v517 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v519 = ((v517 as u64)).wrapping_shl(32u64 as u32);
												v521 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v523 = (v519 | ((v521 as u64)));
												if ((1u32 < v329)) {
													(v526, v527) = (v523, 1u32);
													'l92: loop {
														'b96: {
															v528 = 2u32.wrapping_mul(v527);
															v533 = (((v44.wrapping_add((((v528.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v535 = ((v533 as u64)).wrapping_shl(32u64 as u32);
															v539 = (((v44.wrapping_add((((v528 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v541 = (v535 | ((v539 as u64)));
															v542 = (v526 as i64);
															if ((v542 < ((v541 as i64)))) {
																v551 = v541;
																break 'b96;
															} else {
																v551 = v526;
																break 'b96;
															}
														}
														v552 = v527.wrapping_add(1u32);
														if ((v552 < v329)) {
															(v526, v527) = (v551, v552);
															continue 'l92;
														} else {
															v546 = v551;
															break 'b93;
														}
													}
												} else {
													v546 = v523;
													break 'b93;
												}
											}
											v493 = splat64(v546 as u64);
											break 'b79;
										}
									}
									v494 = v493;
									v496 = cne_r(v96, splat(0u32 as u32));
									v497 = bic_r(v10, v496);
									v498 = any(&v497);
									if v498 {
										v559 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v560 = fla(cx.fp as u64 + 64272, 104);
										v561 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										v562 = 16u32.wrapping_mul(v124);
										sta_u64(add64(v559, cat_w(add_r(v561, splat(v562 as u32)), R([vdupq_n_u32(0); 1]))), v497, v403);
										v567 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v568 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										sta_u64(add64(v567, cat_w(add_r(add_r(v568, splat(v562 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v497, v494);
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

/// `ch_rules`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d9669fbc79c731f(cx: Cx, k: R<1>, a0: u64, a1: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: bool;
	let mut v12: u32;
	let mut v10: u32;
	let mut v17: R<1>;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v6 = (((a1 as u64)) as *const u64).read_unaligned();
		v7 = (v6 == 18446744073709551615u64);
		if v7 {
			v12 = 4294967295u32;
			break 'b3;
		} else {
			v10 = (v6 as u32);
			v12 = v10;
			break 'b3;
		}
	}
	'b6: {
		if ((v12 == 4294967295u32)) {
			v17 = splat(0u32 as u32);
			break 'b6;
		} else {
			'b9: {
				if v7 {
					v22 = 4294967295u32;
					break 'b9;
				} else {
					v20 = (v6 as u32);
					v22 = v20;
					break 'b9;
				}
			}
			v23 = ieb4cda8709f7e807(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, a0, v22);
			v17 = v23;
			break 'b6;
		}
	}
	return v17;
}

/// `phase_enc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d9b0edc441ed2a8(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v6: R<1>;
	let mut v19: i64;
	let mut v32: u32;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: i64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v165: bool;
	let mut v158: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v167: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v192: bool;
	let mut v335: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: u64;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: u64;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v354: R<1>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v363: R<1>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v370: R<1>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v377: R<1>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<1>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v391: R<1>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v398: R<1>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v289: R<2>;
	let mut v293: u64;
	let mut v330: R<1>;
	let mut v417: R<1>;
	let mut v297: R<2>;
	let mut v298: u64;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v306: R<2>;
	let mut v310: u64;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v326: R<1>;
	v6 = k;
	v19 = 0i64;
	v32 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
	v34 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v36 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
	v37 = a0.wrapping_add(248u64);
	v38 = (((v37 as u64)) as *const u64).read_unaligned();
	v39 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(splat(v32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v40 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(splat(v32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v41 = iff6918dac68d47e0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v37, v34, v39);
	v43 = ceq_r(v41, splat(0u32 as u32));
	v44 = and_r(v6, v43);
	v45 = bic_r(v6, v44);
	v46 = any(&v45);
	if v46 {
		'b5: {
			v48 = fla(cx.fp as u64 + 12544, 32);
			if ((v36 == 2u32)) {
				v53 = R(core::array::from_fn(|r| vshlq_u32(mul_r(v40, splat(128u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v56 = v53;
				break 'b5;
			} else {
				v56 = splat(0u32 as u32);
				break 'b5;
			}
		}
		'b8: {
			v57 = fla(cx.fp as u64 + 13568, 32);
			i699a9ef568c62170(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v45, v37, v39, 0u32, v56);
			v59 = fla(cx.fp as u64 + 42496, 32);
			cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 42496), iota(0), 32), &v45, 32);
			cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v45, 32);
			v62 = mul_r(v40, splat(128u32 as u32));
			v63 = fla(cx.fp as u64 + 12560, 32);
			v64 = ld_u32(((cx.fp as u64 + 12560)) as *const u8, iota(0), 32);
			v65 = sub_r(v62, v64);
			v66 = fla(cx.fp as u64 + 12564, 32);
			v67 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
			v68 = add_r(v65, splat(128u32 as u32));
			v70 = clt_r(v67, v68);
			v71 = bic_r(v45, v70);
			v72 = bsl_r(v71, v68, v67);
			v73 = ceq_r(v41, splat(6u32 as u32));
			v74 = id750dfe68a2c09bb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v45, splat64(a0 as u64), v48, splat(0u32 as u32));
			v75 = i974ded51f4fc49f9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v45, splat64(a0 as u64), v48, splat(0u32 as u32), v73);
			v76 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
			v78 = id750dfe68a2c09bb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v45, splat64(a0 as u64), v48, sub_r(v76, splat(1u32 as u32)));
			v79 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
			v81 = i974ded51f4fc49f9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v45, splat64(a0 as u64), v48, sub_r(v79, splat(1u32 as u32)), v73);
			v82 = cgt_r(v65, splat(0u32 as u32));
			v83 = v82;
			v84 = and_r(v45, v83);
			v85 = bic_r(v45, v83);
			v86 = any(&v84);
			if v86 {
				v89 = id750dfe68a2c09bb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v84, splat64(a0 as u64), v48, sub_r(v65, splat(1u32 as u32)));
				v92 = v89;
				break 'b8;
			} else {
				v92 = splat64(v19 as u64);
				break 'b8;
			}
		}
		'b11: {
			v93 = bsl_w(v85, splat64((0i64 as i64) as u64), v92);
			if v86 {
				v96 = i974ded51f4fc49f9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v84, splat64(a0 as u64), v48, sub_r(v65, splat(1u32 as u32)), v73);
				v99 = v96;
				break 'b11;
			} else {
				v99 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v100 = bsl_w(v85, splat64((0i64 as i64) as u64), v99);
		(v102, v103) = (v45, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v104 = any(&v102);
				if v104 {
					v107 = clt_r(v103, v41);
					v108 = and_r(v102, v107);
					v109 = any(&v108);
					if v109 {
						v112 = fla(cx.fp as u64 + 15360, 48);
						v113 = cat_w(v103, R([vdupq_n_u32(0); 1]));
						v114 = mul64(v113, splat64(8u64 as u64));
						v115 = add64(v112, v114);
						v116 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v103, v74, v75);
						sta_u64(v115, v108, v116);
						v118 = fla(cx.fp as u64 + 16896, 48);
						v119 = add64(v118, v114);
						v120 = lda_u64(v115, v108);
						v121 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v103, v78, v81);
						v122 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
						v123 = ic081386701267437(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v120, v121, v122);
						sta_u64(v119, v108, v123);
						v125 = fla(cx.fp as u64 + 18432, 48);
						sta_u64(add64(v125, v114), v108, splat64((9223372036854775807i64 as i64) as u64));
						v128 = fla(cx.fp as u64 + 19968, 48);
						v129 = add64(v128, v114);
						v130 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v129, v108, splat64(v130 as u64));
						v132 = fla(cx.fp as u64 + 21504, 48);
						v133 = add64(v132, v114);
						v134 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v103, v93, v100);
						sta_u64(v133, v108, v134);
						v136 = fla(cx.fp as u64 + 23040, 48);
						v137 = add64(v136, v114);
						sta_u64(v137, v108, splat64(((!0u64)) as u64));
						v140 = fla(cx.fp as u64 + 26112, 48);
						sta_u64(add64(v140, v114), v108, splat64((9223372036854775807i64 as i64) as u64));
						v143 = fla(cx.fp as u64 + 24576, 48);
						sta_u64(add64(v143, v114), v108, splat64(0u64 as u64));
						v146 = fla(cx.fp as u64 + 27648, 48);
						sta_u64(add64(v146, v114), v108, splat64(v130 as u64));
						v149 = fla(cx.fp as u64 + 29184, 24);
						sta_u32(add64(v149, mul64(v113, splat64(4u64 as u64))), v108, splat(0u32 as u32));
						v153 = bic_r(v108, v44);
						v154 = any(&v153);
						if v154 {
							v158 = bsl_r(v153, add_r(v103, splat(1u32 as u32)), v103);
							(v102, v103) = (v153, v158);
							continue 'l12;
						} else {
							(v161, v162, v163, v164) = (v45, v65, splat(if false { u32::MAX } else { 0 }), v82);
							break 'b17;
						}
					} else {
						(v161, v162, v163, v164) = (v45, v65, splat(if false { u32::MAX } else { 0 }), v82);
						break 'b17;
					}
				} else {
					(v161, v162, v163, v164) = (v45, v65, splat(if false { u32::MAX } else { 0 }), v82);
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v165 = any(&v161);
					if v165 {
						v170 = clt_r(v162, v72);
						v171 = and_r(v161, v170);
						v172 = any(&v171);
						if v172 {
							v175 = id750dfe68a2c09bb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v171, splat64(a0 as u64), v48, v162);
							v176 = i974ded51f4fc49f9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v171, splat64(a0 as u64), v48, v162, v73);
							v177 = v175;
							v180 = sub64(v177, v176);
							v181 = eor_r(v175, v176);
							v187 = bsl_r(v171, orr_r(v163, and_r(v73, lt64s(and_r(v181, eor_r(v175, v180)), splat64((0i64 as i64) as u64)))), v163);
							(v190, v191) = (v171, splat(0u32 as u32));
							'l25: loop {
								'b33: {
									v192 = any(&v190);
									if v192 {
										v199 = clt_r(v191, v41);
										v200 = and_r(v190, v199);
										v201 = any(&v200);
										if v201 {
											'b42: {
												v204 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v191, v175, v176);
												v205 = fla(cx.fp as u64 + 18432, 48);
												v206 = cat_w(v191, R([vdupq_n_u32(0); 1]));
												v207 = mul64(v206, splat64(8u64 as u64));
												v208 = add64(v205, v207);
												v209 = lda_u64(v208, v200);
												v211 = lt64s(v204, v209);
												v212 = bic_r(v200, v211);
												v213 = lda_u64(v208, v212);
												sta_u64(v208, v200, bsl_w(v212, v213, v204));
												v216 = fla(cx.fp as u64 + 19968, 48);
												v217 = add64(v216, v207);
												v218 = lda_u64(v217, v200);
												v220 = lt64s(v218, v204);
												v221 = bic_r(v200, v220);
												v222 = lda_u64(v217, v221);
												sta_u64(v217, v200, bsl_w(v221, v222, v204));
												v225 = fla(cx.fp as u64 + 29184, 24);
												v227 = add64(v225, mul64(v206, splat64(4u64 as u64)));
												v228 = ceq_r(v164, R([vdupq_n_u32(0); 1]));
												v229 = v228;
												v230 = bic_r(v200, v229);
												v231 = fla(cx.fp as u64 + 21504, 48);
												v232 = add64(v231, v207);
												v233 = lda_u64(v232, v230);
												v236 = orr_r(v228, ne64(v204, v233));
												v237 = bic_r(v200, v236);
												v238 = bsl_r(v237, splat(0u32 as u32), splat(1u32 as u32));
												v239 = lda_u32(v227, v200);
												sta_u32(v227, v200, add_r(v239, v238));
												sta_u64(v232, v200, v204);
												v243 = fla(cx.fp as u64 + 33536, 16);
												v244 = fla(cx.fp as u64 + 15360, 48);
												v246 = lda_u64(add64(v244, v207), v200);
												v247 = fla(cx.fp as u64 + 16896, 48);
												v249 = lda_u64(add64(v247, v207), v200);
												v250 = fla(cx.fp as u64 + 34048, 16);
												if9ddc1b400822626(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v204, v246, v162, v249);
												v252 = fla(cx.fp as u64 + 41984, 16);
												cpy(at((cx.fp as u64 + 34048), iota(0), 16), at((cx.fp as u64 + 41984), iota(0), 16), &v200, 16);
												cpy(at((cx.fp as u64 + 33536), iota(0), 16), at((cx.fp as u64 + 34048), iota(0), 16), &v200, 16);
												v255 = fla(cx.fp as u64 + 34560, 16);
												v256 = fla(cx.fp as u64 + 23040, 48);
												v257 = add64(v256, v207);
												v258 = lda_u64(v257, v200);
												{ let i = words1(iota(0)); stj_u64(v200, v258, |j| (((cx.fp as u64 + 34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v260 = fla(cx.fp as u64 + 34568, 16);
												v261 = fla(cx.fp as u64 + 26112, 48);
												v262 = add64(v261, v207);
												v263 = lda_u64(v262, v200);
												{ let i = words1(iota(0)); stj_u64(v200, v263, |j| (((cx.fp as u64 + 34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v265 = fla(cx.fp as u64 + 35072, 16);
												v266 = fla(cx.fp as u64 + 24576, 48);
												v267 = add64(v266, v207);
												v268 = lda_u64(v267, v200);
												{ let i = words1(iota(0)); stj_u64(v200, v268, |j| (((cx.fp as u64 + 35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v270 = fla(cx.fp as u64 + 35080, 16);
												v271 = fla(cx.fp as u64 + 27648, 48);
												v272 = add64(v271, v207);
												v273 = lda_u64(v272, v200);
												{ let i = words1(iota(0)); stj_u64(v200, v273, |j| (((cx.fp as u64 + 35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v275 = fla(cx.fp as u64 + 35584, 16);
												v276 = (l64(v255)[first(&v200)] as u64);
												v278 = eq64(v255, splat64(v276 as u64));
												v279 = bic_r(v200, v278);
												v280 = (l64(v243)[first(&v200)] as u64);
												v282 = eq64(v243, splat64(v280 as u64));
												v283 = bic_r(v200, v282);
												v284 = orr_r(v279, v283);
												v285 = any(&v284);
												if v285 {
													ibf2c3c1a4b20636b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v255, v243);
													v289 = fla(cx.fp as u64 + 38912, 16);
													cpy(at((cx.fp as u64 + 35584), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v200, 16);
													break 'b42;
												} else {
													i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v276, v280);
													v293 = (cx.fp as u64 + 38912);
													cpy(at((cx.fp as u64 + 35584), iota(0), 16), [(v293 as u64); 8], &v200, 16);
													break 'b42;
												}
											}
											'b45: {
												cpy(at((cx.fp as u64 + 34560), iota(0), 16), at((cx.fp as u64 + 35584), iota(0), 16), &v200, 16);
												v297 = fla(cx.fp as u64 + 36096, 16);
												v298 = (l64(v265)[first(&v200)] as u64);
												v300 = eq64(v265, splat64(v298 as u64));
												v301 = bic_r(v200, v300);
												v302 = orr_r(v301, v283);
												v303 = any(&v302);
												if v303 {
													i9e73e10269ec79ab(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v265, v243);
													v306 = fla(cx.fp as u64 + 38912, 16);
													cpy(at((cx.fp as u64 + 36096), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v200, 16);
													break 'b45;
												} else {
													i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v298, v280);
													v310 = (cx.fp as u64 + 38912);
													cpy(at((cx.fp as u64 + 36096), iota(0), 16), [(v310 as u64); 8], &v200, 16);
													break 'b45;
												}
											}
											cpy(at((cx.fp as u64 + 35072), iota(0), 16), at((cx.fp as u64 + 36096), iota(0), 16), &v200, 16);
											v314 = ld_u64(((cx.fp as u64 + 34560)) as *const u8, iota(0), 16);
											sta_u64(v257, v200, v314);
											v316 = ld_u64(((cx.fp as u64 + 34568)) as *const u8, iota(0), 16);
											sta_u64(v262, v200, v316);
											v318 = ld_u64(((cx.fp as u64 + 35072)) as *const u8, iota(0), 16);
											sta_u64(v267, v200, v318);
											v320 = ld_u64(((cx.fp as u64 + 35080)) as *const u8, iota(0), 16);
											sta_u64(v272, v200, v320);
											v322 = bic_r(v200, v44);
											v323 = any(&v322);
											if v323 {
												v326 = bsl_r(v322, add_r(v191, splat(1u32 as u32)), v191);
												(v190, v191) = (v322, v326);
												continue 'l25;
											} else {
												break 'b33;
											}
										} else {
											break 'b33;
										}
									} else {
										break 'b33;
									}
								}
								v194 = bic_r(v171, v44);
								v195 = bsl_r(v194, splat(if true { u32::MAX } else { 0 }), v164);
								v196 = any(&v194);
								if v196 {
									v330 = bsl_r(v194, add_r(v162, splat(1u32 as u32)), v162);
									(v161, v162, v163, v164) = (v194, v330, v187, v195);
									continue 'l17;
								} else {
									v167 = v187;
									break 'b24;
								}
							}
						} else {
							v167 = v163;
							break 'b24;
						}
					} else {
						v167 = v163;
						break 'b24;
					}
				}
				(v333, v334) = (v45, splat(0u32 as u32));
				'l26: loop {
					v335 = any(&v333);
					if v335 {
						v338 = clt_r(v334, v41);
						v339 = and_r(v333, v338);
						v340 = any(&v339);
						if v340 {
							v343 = fla(cx.fp as u64 + 37376, 104);
							cpy(at((cx.fp as u64 + 37376), iota(0), 104), [(v37 as u64); 8], &v339, 104);
							v345 = fla(cx.fp as u64 + 37412, 104);
							v346 = ld_u32(((cx.fp as u64 + 37412)) as *const u8, iota(0), 104);
							v347 = fla(cx.fp as u64 + 37464, 104);
							v348 = ld_u32(((cx.fp as u64 + 37464)) as *const u8, iota(0), 104);
							v354 = add_r(v346, mul_r(add_r(mul_r(add_r(mul_r(v39, v348), v40), splat(6u32 as u32)), v334), splat(64u32 as u32)));
							v356 = add64(splat64(v38 as u64), cat_w(v354, R([vdupq_n_u32(0); 1])));
							v357 = fla(cx.fp as u64 + 18432, 48);
							v358 = cat_w(v334, R([vdupq_n_u32(0); 1]));
							v359 = mul64(v358, splat64(8u64 as u64));
							v361 = lda_u64(add64(v357, v359), v339);
							{ let i = words1(v354); stj_u64(v339, v361, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v363 = add_r(v354, splat(8u32 as u32));
							v365 = add64(splat64(v38 as u64), cat_w(v363, R([vdupq_n_u32(0); 1])));
							v366 = fla(cx.fp as u64 + 19968, 48);
							v368 = lda_u64(add64(v366, v359), v339);
							{ let i = words1(v363); stj_u64(v339, v368, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v370 = add_r(v354, splat(16u32 as u32));
							v372 = add64(splat64(v38 as u64), cat_w(v370, R([vdupq_n_u32(0); 1])));
							v373 = fla(cx.fp as u64 + 23040, 48);
							v375 = lda_u64(add64(v373, v359), v339);
							{ let i = words1(v370); stj_u64(v339, v375, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v377 = add_r(v354, splat(24u32 as u32));
							v379 = add64(splat64(v38 as u64), cat_w(v377, R([vdupq_n_u32(0); 1])));
							v380 = fla(cx.fp as u64 + 26112, 48);
							v382 = lda_u64(add64(v380, v359), v339);
							{ let i = words1(v377); stj_u64(v339, v382, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v384 = add_r(v354, splat(32u32 as u32));
							v386 = add64(splat64(v38 as u64), cat_w(v384, R([vdupq_n_u32(0); 1])));
							v387 = fla(cx.fp as u64 + 24576, 48);
							v389 = lda_u64(add64(v387, v359), v339);
							{ let i = words1(v384); stj_u64(v339, v389, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v391 = add_r(v354, splat(40u32 as u32));
							v393 = add64(splat64(v38 as u64), cat_w(v391, R([vdupq_n_u32(0); 1])));
							v394 = fla(cx.fp as u64 + 27648, 48);
							v396 = lda_u64(add64(v394, v359), v339);
							{ let i = words1(v391); stj_u64(v339, v396, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v398 = add_r(v354, splat(56u32 as u32));
							v400 = add64(splat64(v38 as u64), cat_w(v398, R([vdupq_n_u32(0); 1])));
							v401 = fla(cx.fp as u64 + 29184, 24);
							v404 = lda_u32(add64(v401, mul64(v358, splat64(4u64 as u64))), v339);
							v407 = and_r(ceq_r(v334, splat(0u32 as u32)), v167);
							v408 = bic_r(v339, v407);
							{ let i = words1(v398); stj_u32(v339, orr_r(v404, bsl_r(v408, splat(0u32 as u32), splat(65536u32 as u32))), |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v412 = bic_r(v339, v44);
							v413 = any(&v412);
							if v413 {
								v417 = bsl_r(v412, add_r(v334, splat(1u32 as u32)), v334);
								(v333, v334) = (v412, v417);
								continue 'l26;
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
		}
	} else {
		return ;
	}
}

/// `anti_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3daee7e58f67408b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_few_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3df0aab58e109d93(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<2>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v37: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v71: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v73: R<1>;
	let mut v63: R<1>;
	let mut v76: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	v4 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v14 = false;
	(v17, v18, v19, v20) = (v4, splat(0u32 as u32), splat(if v14 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v28 = cat_w(v18, R([vdupq_n_u32(0); 1]));
				v30 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v32 = lt64(v28, splat64(v30 as u64));
				v33 = and_r(v17, v32);
				v34 = any(&v33);
				if v34 {
					'b11: {
						v37 = a0.wrapping_add(1360u64);
						v40 = add64(splat64(v37 as u64), mul64(cat_w(v18, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
						v42 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v33, v18), 16);
						v44 = eq64(v42, a1);
						v45 = and_r(v33, v44);
						v46 = any(&v45);
						if v46 {
							v49 = add64(v40, splat64(8u64 as u64));
							v50 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v45, v18), 16);
							{ let i = words1(v18); stj_u64(v45, add64(v50, splat64(a2 as u64)), |j| ((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v53 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v19);
							v54 = orr_r(v20, v45);
							(v57, v58) = (v54, v53);
							break 'b11;
						} else {
							(v57, v58) = (v20, v19);
							break 'b11;
						}
					}
					v59 = bic_r(v33, v57);
					v60 = any(&v59);
					if v60 {
						v63 = bsl_r(v59, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v59, v63, v58, v57);
						continue 'l1;
					} else {
						(v23, v24) = (v57, v58);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		'b14: {
			v25 = bic_r(v4, v23);
			v26 = any(&v25);
			if v26 {
				v66 = a0.wrapping_add(16u64);
				v67 = (((v66 as u64)) as *const u64).read_unaligned();
				if ((v67 == 64u64)) {
					v73 = bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v24);
					v71 = v73;
					break 'b14;
				} else {
					if v26 {
						v76 = a0.wrapping_add(1360u64);
						v77 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v76.wrapping_add((((v77 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v25)] as i64));
						v83 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v76.wrapping_add((((v83 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
						v89 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v66 as u64)) as *mut u64).write_unaligned(v89.wrapping_add(1u64));
						v92 = bsl_r(v25, splat(if true { u32::MAX } else { 0 }), v24);
						v71 = v92;
						break 'b14;
					} else {
						v71 = v24;
						break 'b14;
					}
				}
			} else {
				v71 = v24;
				break 'b14;
			}
		}
		return v71;
	}
}

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3df53420fe399f4f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla(cx.fp as u64 + 9728, 280);
	cpy(at((cx.fp as u64 + 9728), iota(0), 280), [(a0 as u64); 8], &v0, 176);
	v16 = fla(cx.fp as u64 + 9904, 280);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64 + 9904)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 9912, 280);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 9912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 9920, 280);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64 + 9920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 9928, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a4 as u32), |j| (((cx.fp as u64 + 9928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	cpy(at((cx.fp as u64 + 9728).wrapping_add(208u64), iota(0), 280), [(a5 as u64); 8], &v0, 48);
	v26 = fla(cx.fp as u64 + 9984, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64 + 9984)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 9988, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a7 as u32), |j| (((cx.fp as u64 + 9988)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 9992, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a8 as u32), |j| (((cx.fp as u64 + 9992)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 9996, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a9 as u32), |j| (((cx.fp as u64 + 9996)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 10000, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a10 as u32), |j| (((cx.fp as u64 + 10000)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 10004, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a11 as u32), |j| (((cx.fp as u64 + 10004)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 18944, 280);
	cpy(at((cx.fp as u64 + 18944), iota(0), 280), at((cx.fp as u64 + 9728), iota(0), 280), &v0, 280);
	return ;
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e6a79d164af6f15(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 55808);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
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
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 216);
				v108 = fla(cx.fp as u64 + 26880, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, true);
				v110 = fla(cx.fp as u64 + 58880, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v95, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v95, 216);
				v113 = fla(cx.fp as u64 + 33792, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20180, 216);
				v118 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v119 = fla(cx.fp as u64 + 35840, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v95, 64);
			v135 = (((v114 as u64)) as *const u32).read_unaligned();
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v135);
			v137 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
			v138 = fla(cx.fp as u64 + 33808, 64);
			v139 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
			v140 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
			v141 = icbbd4c1d1dfb93f2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v140, v76);
			sta_u32(add64(v137, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v141)), R([vdupq_n_u32(0); 1]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ea4a12f45c4fabe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25600, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28928, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			ia81e598fd0e9409a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v68 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
	v72 = cne_r(v70, splat(0u32 as u32));
	v73 = bic_r(v2, v72);
	v74 = fla(cx.fp as u64 + 25700, 104);
	v75 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
	v76 = fla(cx.fp as u64 + 25696, 104);
	v77 = ld_u32(((cx.fp as u64 + 25696)) as *const u8, iota(0), 104);
	return bsl_r(v73, mul_r(mul_r(v75, v77), splat(6u32 as u32)), splat(0u32 as u32));
}

/// `fx_wants`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eb6d5c3fc8c54c4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `due_to_merge`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ec7e5a6510c2032(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	(v12, v13, v14, v15, v16) = (v2, splat(a1 as u32), splat(a2 as u32), v7, splat(1u32 as u32));
	'l1: loop {
		v17 = any(&v12);
		if v17 {
			v20 = cne_r(v13, splat(4294967295u32 as u32));
			v21 = and_r(v12, v20);
			v22 = any(&v21);
			if v22 {
				v25 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v21, a0, v13);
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
					if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v36, a0, v13);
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

/// `merge_places_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eca41f20bd19522(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 82432, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 82432), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 65536, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v20, v22);
			v34 = fla(cx.fp as u64 + 65536, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v38);
		v40 = fla(cx.fp as u64 + 62464, 64);
		cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v42 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v51 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
				v54 = fla(cx.fp as u64 + 25600, 216);
				v55 = (l64(v11)[first(&v47)] as u64);
				v57 = eq64(v11, splat64(v55 as u64));
				v58 = bic_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v65 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v69 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v72 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v73 = fla(cx.fp as u64 + 32512, 216);
				if v59 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v76 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v80 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			'b15: {
				v84 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v85 = add_r(v72, v84);
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v87 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v89 = lda_u32(add64(v87, splat64(4u64 as u64)), v47);
				v90 = mul_r(v85, v89);
				v92 = cgt_r(v53, v90);
				v93 = bic_r(v47, v92);
				v94 = bsl_r(v93, v90, v53);
				v95 = fla(cx.fp as u64 + 39424, 216);
				if v59 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v98 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b15;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v102 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b15;
				}
			}
			'b18: {
				v105 = ld_u32(((cx.fp as u64 + 39424)) as *const u8, iota(0), 216);
				v106 = fla(cx.fp as u64 + 46336, 480);
				v108 = splat(if ((v39 == v39)) { u32::MAX } else { 0 });
				v109 = bic_r(v47, v108);
				v110 = orr_r(v58, v109);
				v111 = any(&v110);
				if v111 {
					ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11, splat64(v39 as u64));
					v114 = fla(cx.fp as u64 + 99840, 480);
					cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v47, 480);
					break 'b18;
				} else {
					ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55, v39);
					v118 = fla(cx.fp as u64 + 99840, 480);
					cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v47, 480);
					break 'b18;
				}
			}
			v122 = ld_u32(((cx.fp as u64 + 46336).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v124 = mul_r(v105, add_r(v122, splat(1u32 as u32)));
			v126 = cgt_r(v94, v124);
			v127 = bic_r(v47, v126);
			v128 = bsl_r(v127, v124, v94);
			v129 = fla(cx.fp as u64 + 7608, 216);
			v130 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 216);
			v131 = ia6639d595628d838(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v130);
			cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v133 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v47);
			v136 = mul_r(v131, v135);
			v138 = cgt_r(v128, v136);
			v139 = bic_r(v47, v138);
			v141 = bsl_r(v47, bsl_r(v139, v136, v128), splat(0u32 as u32));
			v62 = v141;
			break 'b8;
		} else {
			v62 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v62;
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f2ead6d970d04f3(cx: Cx) {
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
	idbc053598d172a17(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_encplan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f51c67728b21dd2(cx: Cx) {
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
	i624b54ffcacccf02(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f9fc8ac75cf5e29(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fc5354a578e16a8(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return v12;
}

/// `enc_join`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fe23edc0135f65a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v33: u64;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: i64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v63: u64;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v82: bool;
	let mut v77: u32;
	let mut v79: u32;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v90: u32;
	let mut v225: R<2>;
	let mut v223: R<2>;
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
	let mut v129: R<2>;
	let mut v133: u64;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v227: R<2>;
	let mut v165: R<2>;
	let mut v169: u64;
	let mut v235: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v173: R<2>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<1>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v258: R<1>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v264: R<1>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v275: R<1>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<1>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v302: R<2>;
	let mut v181: R<2>;
	let mut v185: u64;
	let mut v306: u32;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: u64;
	let mut v201: u64;
	let mut v202: R<2>;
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
		{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v42 = fla(cx.fp as u64 + 13064, 88);
		v43 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v4, splat64(v43 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v45 = fla(cx.fp as u64 + 13072, 88);
		v46 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v4, v46, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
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
		{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v68 = fla(cx.fp as u64 + 13136, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v70 = fla(cx.fp as u64 + 13140, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(v35 as u32), |j| (((cx.fp as u64 + 13140)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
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
					(((v133 as u64)) as *mut u32).write_unaligned((words1(v134)[last(&v4)] as u32));
					v136 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
					v138 = lt64s(splat64(v93 as u64), v136);
					v139 = bic_r(v4, v138);
					v140 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v4, bsl_w(v139, v140, splat64(v93 as u64)), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v143 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
					v145 = lt64s(v143, splat64(v97 as u64));
					v146 = bic_r(v4, v145);
					v147 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v4, bsl_w(v146, v147, splat64(v97 as u64)), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v150 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
					v152 = lt64s(v150, splat64(v93 as u64));
					v153 = bic_r(v4, v152);
					v154 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v4, bsl_w(v153, v154, splat64(v93 as u64)), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v157 = fla(cx.fp as u64 + 19712, 16);
					v158 = (l64(v48)[first(&v4)] as u64);
					v160 = eq64(v48, splat64(v158 as u64));
					v161 = bic_r(v4, v160);
					v162 = any(&v161);
					if v162 {
						ibf2c3c1a4b20636b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v48, splat64(v98 as u64));
						v165 = fla(cx.fp as u64 + 23040, 16);
						cpy(at((cx.fp as u64 + 19712), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v4, 16);
						break 'b15;
					} else {
						i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v158, v98);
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
						i9e73e10269ec79ab(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v59, splat64(v110 as u64));
						v181 = fla(cx.fp as u64 + 23040, 16);
						cpy(at((cx.fp as u64 + 20224), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v4, 16);
						break 'b21;
					} else {
						i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v174, v110);
						v185 = (cx.fp as u64 + 23040);
						cpy(at((cx.fp as u64 + 20224), iota(0), 16), [(v185 as u64); 8], &v4, 16);
						break 'b21;
					}
				}
				'b25: {
					cpy(at((cx.fp as u64 + 13056).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 20224), iota(0), 16), &v4, 16);
					v189 = (v125 & 65535u32);
					v190 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u32(v4, add_r(v190, splat(v189 as u32)), |j| (((cx.fp as u64 + 13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v193 = (v90 as u64);
					v194 = (v97 as u64);
					v197 = (v194.wrapping_sub(((v93 as u64))).leading_zeros() as u64);
					v201 = v193.wrapping_mul(((64u32.wrapping_sub(((v197 as u32))) as u64)));
					v202 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v4, add64(v202, splat64(v201 as u64)), |j| (((cx.fp as u64 + 13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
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
			v223 = i9b6322297f7a5e1c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, 0u32);
			v225 = v223;
			break 'b10;
		}
	}
	'b16: {
		{ let i = words1(iota(0)); stj_u64(v4, v225, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v227 = fla(cx.fp as u64 + 13088, 88);
		if v84 {
			v235 = splat64((0i64 as i64) as u64);
			break 'b16;
		} else {
			v230 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 88);
			v232 = i9b6322297f7a5e1c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, v35.wrapping_sub(1u32));
			v233 = ie7434f36324a09ad(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v230, v232, v35);
			v235 = v233;
			break 'b16;
		}
	}
	'b22: {
		{ let i = words1(iota(0)); stj_u64(v4, v235, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v238 = add64(splat64(v33 as u64), cat_w(a2, R([vdupq_n_u32(0); 1])));
		v239 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
		{ let i = words1(a2); stj_u64(v4, v239, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v241 = add_r(a2, splat(8u32 as u32));
		v243 = add64(splat64(v33 as u64), cat_w(v241, R([vdupq_n_u32(0); 1])));
		v244 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
		{ let i = words1(v241); stj_u64(v4, v244, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v246 = add_r(a2, splat(16u32 as u32));
		v248 = add64(splat64(v33 as u64), cat_w(v246, R([vdupq_n_u32(0); 1])));
		v249 = fla(cx.fp as u64 + 13096, 88);
		v250 = ld_u64(((cx.fp as u64 + 13096)) as *const u8, iota(0), 88);
		{ let i = words1(v246); stj_u64(v4, v250, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v252 = add_r(a2, splat(24u32 as u32));
		v254 = add64(splat64(v33 as u64), cat_w(v252, R([vdupq_n_u32(0); 1])));
		v255 = fla(cx.fp as u64 + 13104, 88);
		v256 = ld_u64(((cx.fp as u64 + 13104)) as *const u8, iota(0), 88);
		{ let i = words1(v252); stj_u64(v4, v256, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v258 = add_r(a2, splat(32u32 as u32));
		v260 = add64(splat64(v33 as u64), cat_w(v258, R([vdupq_n_u32(0); 1])));
		v261 = fla(cx.fp as u64 + 13112, 88);
		v262 = ld_u64(((cx.fp as u64 + 13112)) as *const u8, iota(0), 88);
		{ let i = words1(v258); stj_u64(v4, v262, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v264 = add_r(a2, splat(40u32 as u32));
		v266 = add64(splat64(v33 as u64), cat_w(v264, R([vdupq_n_u32(0); 1])));
		v267 = fla(cx.fp as u64 + 13120, 88);
		v268 = ld_u64(((cx.fp as u64 + 13120)) as *const u8, iota(0), 88);
		{ let i = words1(v264); stj_u64(v4, v268, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v270 = add_r(a2, splat(48u32 as u32));
		v272 = add64(splat64(v33 as u64), cat_w(v270, R([vdupq_n_u32(0); 1])));
		v273 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
		{ let i = words1(v270); stj_u64(v4, v273, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v275 = add_r(a2, splat(56u32 as u32));
		v277 = add64(splat64(v33 as u64), cat_w(v275, R([vdupq_n_u32(0); 1])));
		v278 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
		{ let i = words1(v275); stj_u32(v4, v278, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v280 = add_r(a2, splat(60u32 as u32));
		v282 = add64(splat64(v33 as u64), cat_w(v280, R([vdupq_n_u32(0); 1])));
		v283 = ld_u32(((cx.fp as u64 + 13140)) as *const u8, iota(0), 88);
		{ let i = words1(v280); stj_u32(v4, v283, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v285 = add_r(a2, splat(64u32 as u32));
		v287 = add64(splat64(v33 as u64), cat_w(v285, R([vdupq_n_u32(0); 1])));
		v288 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
		{ let i = words1(v285); stj_u64(v4, v288, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v290 = add_r(a2, splat(72u32 as u32));
		v292 = add64(splat64(v33 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
		v293 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 88);
		{ let i = words1(v290); stj_u64(v4, v293, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v295 = add_r(a2, splat(80u32 as u32));
		v297 = add64(splat64(v33 as u64), cat_w(v295, R([vdupq_n_u32(0); 1])));
		v298 = ld_u64(((cx.fp as u64 + 13088)) as *const u8, iota(0), 88);
		{ let i = words1(v295); stj_u64(v4, v298, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v300 = add_r(a2, splat(88u32 as u32));
		v302 = add64(splat64(v33 as u64), cat_w(v300, R([vdupq_n_u32(0); 1])));
		if v82 {
			v306 = 1u32;
			break 'b22;
		} else {
			v306 = 0u32;
			break 'b22;
		}
	}
	{ let i = words1(v300); stj_u32(v4, splat(v306 as u32), |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `bloom_x`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ff617d9c05fe47c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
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
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v63: R<1>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(v23, v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, cat_w(add_r(splat(64u32 as u32), mul_r(v23, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, v23, v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v63 = bsl_r(v58, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25, v26) = (v58, v63, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = i513207331a6d07f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `own_alive`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i400254d01123e9e7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v16 = ceq_r(v14, R([vdupq_n_u32(0); 1]));
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v26 = lda_u32(add64(a0, splat64(44u64 as u64)), v18);
					v27 = sub_r(a1, v26);
					v28 = lda_u64(a0, v18);
					v29 = id361c4f06d74fd9e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v18, v28, v27);
					v30 = v29;
					v31 = and_r(v18, v30);
					v32 = any(&v31);
					if v32 {
						v35 = lda_u64(a0, v31);
						v36 = if0a3fd1da431a65b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, v35, v27);
						v38 = bsl_r(v31, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v29);
						v41 = v38;
						break 'b8;
					} else {
						v41 = v29;
						break 'b8;
					}
				}
				v42 = bsl_r(v18, v41, splat(if true { u32::MAX } else { 0 }));
				v23 = v42;
				break 'b5;
			} else {
				v23 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v21 = id3d4437db440b77e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `ukl_atomic_add_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4005fef1796bd02a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v14: R<1>;
	'b3: {
		v0 = k;
		v4 = (l64(a0)[first(&v0)] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v0, v6);
		v8 = any(&v7);
		if v8 {
			v12 = { let a = l64(add64(a0, a1)); let xs = words1(splat(a2 as u32)); let ys = [0; 8]; let b = bits(&v0); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v16 = v12;
			break 'b3;
		} else {
			v14 = i5bbf7ee7d3712829(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v4, a1, a2);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4021680d546d3725(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v59: R<1>;
	'b4: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v14 = (l64(a0)[first(&v3)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v37 = clt_r(v26, a2);
						v38 = and_r(v25, v37);
						v39 = any(&v38);
						if v39 {
							v46 = and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v26), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
							v47 = if04a51433163d3e6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v38, a0, a3, v46);
							v48 = if04a51433163d3e6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v38, a0, a4, v46);
							v50 = ne64(v47, v48);
							v51 = and_r(v38, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v27);
							v53 = orr_r(v28, v51);
							v54 = bic_r(v38, v53);
							v55 = any(&v54);
							if v55 {
								v59 = bsl_r(v54, add_r(v26, splat(1u32 as u32)), v26);
								(v25, v26, v27, v28) = (v54, v59, v52, v53);
								continue 'l3;
							} else {
								(v31, v32) = (v53, v52);
								break 'b9;
							}
						} else {
							(v31, v32) = (v28, v27);
							break 'b9;
						}
					} else {
						(v31, v32) = (v28, v27);
						break 'b9;
					}
				}
				v33 = bic_r(v3, v31);
				v34 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v34;
				break 'b4;
			}
		} else {
			v21 = i20013913551b8621(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, a3, a4);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}


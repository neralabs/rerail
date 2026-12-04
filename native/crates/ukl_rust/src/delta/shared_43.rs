//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_stats`'s chunk of every lane.
pub(super) unsafe fn i61b868e64d92d00f(cx: Cx) {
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
	let mut v44: u32;
	let mut v55: i64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v95: u32;
	let mut v96: R<2>;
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
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: u64;
	let mut v134: u32;
	let mut v135: bool;
	let mut v149: R<2>;
	let mut v146: u32;
	let mut v147: bool;
	let mut v140: u32;
	let mut v141: bool;
	let mut v150: bool;
	let mut v158: R<2>;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v166: u32;
	let mut v160: i32;
	let mut v162: R<2>;
	let mut v189: R<4>;
	let mut v193: R<4>;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: R<4>;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: u64;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<4>;
	let mut v240: R<4>;
	let mut v243: R<4>;
	let mut v245: R<4>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v253: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: i64;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v325: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: u32;
	let mut v381: R<4>;
	let mut v382: u32;
	let mut v383: R<4>;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v350: R<4>;
	let mut v384: R<2>;
	let mut v385: u32;
	let mut v386: R<2>;
	let mut v389: R<2>;
	let mut v391: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: R<4>;
	let mut v401: u32;
	let mut v351: bool;
	let mut v405: bool;
	let mut v354: R<2>;
	let mut v356: R<4>;
	let mut v358: R<4>;
	let mut v361: R<4>;
	let mut v412: R<4>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v475: R<4>;
	let mut v476: u32;
	let mut v477: R<4>;
	let mut v416: R<2>;
	let mut v419: R<4>;
	let mut v422: R<2>;
	let mut v425: R<4>;
	let mut v378: R<2>;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v485: R<4>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<4>;
	let mut v495: u32;
	let mut v433: u32;
	let mut v435: u64;
	let mut v437: u32;
	let mut v439: u64;
	let mut v442: u64;
	let mut v443: u32;
	let mut v462: u64;
	let mut v505: R<4>;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v444: u32;
	let mut v449: u32;
	let mut v451: u64;
	let mut v455: u32;
	let mut v457: u64;
	let mut v458: i64;
	let mut v506: R<4>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v512: R<2>;
	let mut v515: R<4>;
	let mut v518: R<2>;
	let mut v521: R<4>;
	let mut v467: u64;
	let mut v571: R<4>;
	let mut v572: R<4>;
	let mut v573: R<2>;
	let mut v574: u32;
	let mut v579: R<4>;
	let mut v580: R<2>;
	let mut v529: u32;
	let mut v531: u64;
	let mut v533: u32;
	let mut v535: u64;
	let mut v468: u32;
	let mut v538: u64;
	let mut v539: u32;
	let mut v558: u64;
	let mut v540: u32;
	let mut v545: u32;
	let mut v547: u64;
	let mut v551: u32;
	let mut v553: u64;
	let mut v554: i64;
	let mut v563: u64;
	let mut v564: u32;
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
		v44 = 0u32;
		v55 = 0i64;
		v58 = 0u64;
		v61 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v67 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v71 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v67 >= v71)) {
				return;
			} else {
				v76 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v81 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v76 >= v81)) {
					return;
				} else {
					v85 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v90 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v101 = (cx.fp as u64 + 80896);
	{ let f = [(v101 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v99 as u64) as *mut u8, 176); }
	{ let f = [(v99 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v98 as u64) as *mut u8, 176); }
	v104 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v15, v13, v95);
	if ((v104 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v108 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v15, v13, v104);
			v112 = v11.wrapping_add((((v104.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v115 = v12.wrapping_add(((v104.wrapping_mul(v63) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = v14.wrapping_add(v121);
			v123 = v15.wrapping_add(v121);
			v124 = v95.wrapping_sub(v108);
			v126 = ceq_r(v96, splat(0u32 as u32));
			v127 = any(&v126);
			if v127 {
				'b17: {
					v129 = v42.wrapping_add(0u64);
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
						v160 = (words2(and_r(v158, splat(1)))[first(&v126)] as i32);
						v162 = bsl_r(v126, splat(if ((v160 != 0)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v149 = v162;
						break 'b17;
					}
				}
				'b27: {
					v150 = (words2(v149)[first(&v126)] != 0);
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
		v140 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v141 = (v140 != 0u32);
		if v141 {
			return;
		} else {
			'b28: {
				v170 = fla(cx.fp as u64 + 29184, 216);
				v171 = fla(cx.fp as u64 + 36096, 216);
				ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v98, v112, v115, true);
				v173 = fla(cx.fp as u64 + 83968, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 83968), iota(0), 216), &v9, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v9, 216);
				v176 = fla(cx.fp as u64 + 43008, 64);
				v177 = v112.wrapping_add(4u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v98, v178);
				v180 = fla(cx.fp as u64 + 29396, 216);
				v181 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v182 = fla(cx.fp as u64 + 45056, 64);
				v184 = splat(if ((v179 == v179)) { u32::MAX } else { 0 });
				v185 = bic_r(v9, v184);
				v186 = any(&v185);
				if v186 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, splat64(v179 as u64), v181);
					v189 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v179, v181);
					v193 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v9, 64);
				v197 = (((v177 as u64)) as *const u32).read_unaligned();
				v198 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v98, v197);
				v199 = fla(cx.fp as u64 + 47360, 104);
				v201 = (((v112.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v202 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v98, v201);
				v203 = fla(cx.fp as u64 + 64000, 64);
				cpy(at((cx.fp as u64 + 64000), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v9, 64);
				v205 = ld_u64(((cx.fp as u64 + 64000)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
				v208 = fla(cx.fp as u64 + 50688, 104);
				v210 = splat(if ((v202 == v202)) { u32::MAX } else { 0 });
				v211 = bic_r(v9, v210);
				v212 = (l64(v170)[first(&v9)] as u64);
				v214 = eq64(v170, splat64(v212 as u64));
				v215 = bic_r(v9, v214);
				v216 = orr_r(v211, v215);
				v217 = any(&v216);
				if v217 {
					i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, splat64(v202 as u64), v170, v207);
					v220 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v9, 104);
					break 'b31;
				} else {
					ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v202, v212, v207);
					v224 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v9, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v9, 104);
				v228 = fla(cx.fp as u64 + 54016, 288);
				v230 = splat(if ((v198 == v198)) { u32::MAX } else { 0 });
				v231 = bic_r(v9, v230);
				v232 = orr_r(v215, v231);
				v233 = any(&v232);
				if v233 {
					i73f047181c8b16e8(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v170, splat64(v198 as u64));
					v236 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v9, 288);
					break 'b34;
				} else {
					i24d625fa75795bec(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v212, v198);
					v240 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v9, 288);
					break 'b34;
				}
			}
			v243 = fla(cx.fp as u64 + 64256, 104);
			cpy(at((cx.fp as u64 + 64256), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v9, 104);
			v245 = fla(cx.fp as u64 + 67584, 288);
			cpy(at((cx.fp as u64 + 67584), iota(0), 288), at((cx.fp as u64 + 54016), iota(0), 288), &v9, 288);
			(v248, v249, v250) = (v9, splat(v124 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v251 = any(&v248);
					if v251 {
						v266 = add64(v245, splat64(12u64 as u64));
						v268 = mul64(cat_w(v250, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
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
					v255 = mul64(cat_w(v250, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v256 = add64(v253, v255);
					v257 = lda_u32(v256, R([vdupq_n_u32(u32::MAX); 2]));
					v258 = { let w0 = words2(v249); let w1 = words2(v257); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v259 = lda_u32(v256, R([vdupq_n_u32(u32::MAX); 2]));
					v260 = { let w0 = words2(v249); let w1 = words2(v259); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v262 = ceq_r(v250, splat(0u32 as u32));
					v263 = bic_r(v9, v262);
					v264 = any(&v262);
					if v264 {
						v291 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v262, add64(v245, splat64(40u64 as u64)));
						v294 = v291;
						break 'b43;
					} else {
						v294 = splat(v44 as u32);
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
				v312 = bic_r(v9, v311);
				v313 = bsl_r(v312, v307, v309);
				v314 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v316 = add_r(mul_r(v260, splat(1024u32 as u32)), v96);
				(v318, v319, v320, v321, v322, v323, v324) = (v9, v316, splat64(v55 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v55 as u64), splat64(v314 as u64), splat64(v55 as u64));
				'l47: loop {
					'b52: {
						v325 = any(&v318);
						if v325 {
							v335 = clt_r(v319, v313);
							v336 = and_r(v318, v335);
							v337 = any(&v336);
							if v337 {
								'b56: {
									v340 = and_r(v336, v262);
									v341 = bic_r(v336, v262);
									v342 = any(&v340);
									if v342 {
										v346 = iad5b6de3ce349c22(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v340, add64(v245, splat64(40u64 as u64)), v319, v258);
										v347 = bsl_w(v340, v346, v320);
										v350 = v347;
										break 'b56;
									} else {
										v350 = v320;
										break 'b56;
									}
								}
								'b63: {
									v351 = any(&v341);
									if v351 {
										v354 = lda_u32(add64(v245, v255), v341);
										v356 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(82432), ..cx }, v341, splat64(v198 as u64), add_r(v354, splat(40u32 as u32)), v319, v258);
										v358 = bsl_w(v341, v356, v350);
										v361 = v358;
										break 'b63;
									} else {
										v361 = v350;
										break 'b63;
									}
								}
								v363 = lt64s(v361, v321);
								v364 = and_r(v336, v363);
								v365 = bic_r(v336, v363);
								v367 = bsl_w(v365, v321, bsl_w(v364, v361, v322));
								v368 = bsl_w(v336, v367, v321);
								v370 = lt64s(v323, v361);
								v371 = and_r(v336, v370);
								v372 = bic_r(v336, v370);
								v374 = bsl_w(v372, v323, bsl_w(v371, v361, v324));
								v375 = bsl_w(v336, v374, v323);
								if v337 {
									v378 = bsl_r(v336, add_r(v319, splat(v97 as u32)), v319);
									(v318, v319, v320, v321, v322, v323, v324) = (v336, v378, v361, v368, v367, v375, v374);
									continue 'l47;
								} else {
									(v327, v328) = (v368, v375);
									break 'b52;
								}
							} else {
								(v327, v328) = (v321, v323);
								break 'b52;
							}
						} else {
							(v327, v328) = (v321, v323);
							break 'b52;
						}
					}
					v329 = v327;
					v330 = and_r(v96, splat(7));
					v331 = R(core::array::from_fn(|r| vshlq_u32(v96.0[r], vdupq_n_s32(-3))));
					v332 = v97.checked_div(8u32).unwrap_or(0);
					(v381, v382, v383) = (v329, 1u32, splat64(v58 as u64));
					'l55: loop {
						v384 = lo::<2, 4>(v381);
						v385 = (v382 & 7u32);
						v386 = { let v = words2(v384); let l = words2(splat(v385 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v389 = { let v = words2((lo::<2, 4>(shr64(v381, (32u64 as u32) % 64)))); let l = words2(splat(v385 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v391 = shl64(cat_w(v389, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
						v393 = orr_r(v391, cat_w(v386, R([vdupq_n_u32(0); 2])));
						v394 = v381;
						v397 = lt64s(v394, v393);
						v398 = bic_r(v9, v397);
						v400 = bsl_w(v398, v393, bsl_w(v397, v381, v383));
						v401 = v382.wrapping_shl(1u32 as u32);
						if ((v401 < 8u32)) {
							(v381, v382, v383) = (v400, v401, v400);
							continue 'l55;
						} else {
							'b64: {
								v405 = (v332 <= 1u32);
								if v405 {
									v412 = v400;
									break 'b64;
								} else {
									'b70: {
										v409 = ceq_r(v330, splat(0u32 as u32));
										v410 = any(&v409);
										if v410 {
											v416 = mul_r(splat(2u32 as u32), v331);
											v419 = add64(splat64(v43 as u64), mul64(cat_w(v416, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v416); stj_u32(v409, (lo::<2, 4>(v400)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v422 = add_r(v416, splat(1u32 as u32));
											v425 = add64(splat64(v43 as u64), mul64(cat_w(v422, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v422); stj_u32(v409, (lo::<2, 4>(shr64(v400, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v433 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v435 = ((v433 as u64)).wrapping_shl(32u64 as u32);
										v437 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v439 = (v435 | ((v437 as u64)));
										if ((1u32 < v332)) {
											(v442, v443) = (v439, 1u32);
											'l77: loop {
												'b87: {
													v444 = 2u32.wrapping_mul(v443);
													v449 = (((v43.wrapping_add((((v444.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v451 = ((v449 as u64)).wrapping_shl(32u64 as u32);
													v455 = (((v43.wrapping_add((((v444 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v457 = (v451 | ((v455 as u64)));
													v458 = (v442 as i64);
													if ((v458 < ((v457 as i64)))) {
														v467 = v442;
														break 'b87;
													} else {
														v467 = v457;
														break 'b87;
													}
												}
												v468 = v443.wrapping_add(1u32);
												if ((v468 < v332)) {
													(v442, v443) = (v467, v468);
													continue 'l77;
												} else {
													v462 = v467;
													break 'b78;
												}
											}
										} else {
											v462 = v439;
											break 'b78;
										}
									}
									v412 = splat64(v462 as u64);
									break 'b64;
								}
							}
							v413 = v412;
							v414 = v328;
							(v475, v476, v477) = (v414, 1u32, splat64(v58 as u64));
							'l69: loop {
								v478 = lo::<2, 4>(v475);
								v479 = (v476 & 7u32);
								v480 = { let v = words2(v478); let l = words2(splat(v479 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v483 = { let v = words2((lo::<2, 4>(shr64(v475, (32u64 as u32) % 64)))); let l = words2(splat(v479 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v485 = shl64(cat_w(v483, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
								v487 = orr_r(v485, cat_w(v480, R([vdupq_n_u32(0); 2])));
								v488 = v475;
								v491 = lt64s(v488, v487);
								v492 = bic_r(v9, v491);
								v494 = bsl_w(v492, v475, bsl_w(v491, v487, v477));
								v495 = v476.wrapping_shl(1u32 as u32);
								if ((v495 < 8u32)) {
									(v475, v476, v477) = (v494, v495, v494);
									continue 'l69;
								} else {
									'b79: {
										if v405 {
											v505 = v494;
											break 'b79;
										} else {
											'b86: {
												v502 = ceq_r(v330, splat(0u32 as u32));
												v503 = any(&v502);
												if v503 {
													v512 = mul_r(splat(2u32 as u32), v331);
													v515 = add64(splat64(v43 as u64), mul64(cat_w(v512, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v512); stj_u32(v502, (lo::<2, 4>(v494)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v518 = add_r(v512, splat(1u32 as u32));
													v521 = add64(splat64(v43 as u64), mul64(cat_w(v518, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v518); stj_u32(v502, (lo::<2, 4>(shr64(v494, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v529 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v531 = ((v529 as u64)).wrapping_shl(32u64 as u32);
												v533 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v535 = (v531 | ((v533 as u64)));
												if ((1u32 < v332)) {
													(v538, v539) = (v535, 1u32);
													'l92: loop {
														'b96: {
															v540 = 2u32.wrapping_mul(v539);
															v545 = (((v43.wrapping_add((((v540.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v547 = ((v545 as u64)).wrapping_shl(32u64 as u32);
															v551 = (((v43.wrapping_add((((v540 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v553 = (v547 | ((v551 as u64)));
															v554 = (v538 as i64);
															if ((v554 < ((v553 as i64)))) {
																v563 = v553;
																break 'b96;
															} else {
																v563 = v538;
																break 'b96;
															}
														}
														v564 = v539.wrapping_add(1u32);
														if ((v564 < v332)) {
															(v538, v539) = (v563, v564);
															continue 'l92;
														} else {
															v558 = v563;
															break 'b93;
														}
													}
												} else {
													v558 = v535;
													break 'b93;
												}
											}
											v505 = splat64(v558 as u64);
											break 'b79;
										}
									}
									v506 = v505;
									v508 = cne_r(v96, splat(0u32 as u32));
									v509 = bic_r(v9, v508);
									v510 = any(&v509);
									if v510 {
										v571 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v572 = fla(cx.fp as u64 + 64272, 104);
										v573 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										v574 = 16u32.wrapping_mul(v124);
										sta_u64(add64(v571, cat_w(add_r(v573, splat(v574 as u32)), R([vdupq_n_u32(0); 2]))), v509, v413);
										v579 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v580 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										sta_u64(add64(v579, cat_w(add_r(add_r(v580, splat(v574 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v509, v506);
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

/// `sha_block`, called.
pub(super) unsafe fn i61df6595fa14fcc3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v11: R<2>;
	let mut v82: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u64;
	let mut v157: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v217: u64;
	let mut v219: u64;
	let mut v221: u64;
	let mut v223: u64;
	let mut v225: u64;
	let mut v227: u64;
	let mut v229: u64;
	let mut v231: u64;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v252: u32;
	let mut v255: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v277: R<4>;
	let mut v279: u64;
	let mut v285: u32;
	let mut v293: u32;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v309: u32;
	let mut v312: u64;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v328: u64;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v343: u64;
	let mut v344: R<4>;
	let mut v347: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: u64;
	let mut v355: R<2>;
	let mut v377: u32;
	let mut v360: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: u64;
	let mut v414: u32;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v464: u32;
	let mut v439: u32;
	let mut v442: u32;
	let mut v445: u32;
	let mut v448: u32;
	let mut v451: u32;
	let mut v454: u32;
	let mut v457: u32;
	let mut v460: u32;
	v11 = k;
	v82 = 0u32;
	v106 = (cx.fp as u64 + 1280);
	core::ptr::write_bytes((v106 as u64) as *mut u8, 0, 256);
	(((v106 as u64)) as *mut u32).write_unaligned(1116352408u32);
	v109 = (cx.fp as u64 + 1284);
	(((v109 as u64)) as *mut u32).write_unaligned(1899447441u32);
	v111 = (cx.fp as u64 + 1288);
	(((v111 as u64)) as *mut u32).write_unaligned(3049323471u32);
	v113 = (cx.fp as u64 + 1292);
	(((v113 as u64)) as *mut u32).write_unaligned(3921009573u32);
	v115 = (cx.fp as u64 + 1296);
	(((v115 as u64)) as *mut u32).write_unaligned(961987163u32);
	v117 = (cx.fp as u64 + 1300);
	(((v117 as u64)) as *mut u32).write_unaligned(1508970993u32);
	v119 = (cx.fp as u64 + 1304);
	(((v119 as u64)) as *mut u32).write_unaligned(2453635748u32);
	v121 = (cx.fp as u64 + 1308);
	(((v121 as u64)) as *mut u32).write_unaligned(2870763221u32);
	v123 = (cx.fp as u64 + 1312);
	(((v123 as u64)) as *mut u32).write_unaligned(3624381080u32);
	v125 = (cx.fp as u64 + 1316);
	(((v125 as u64)) as *mut u32).write_unaligned(310598401u32);
	v127 = (cx.fp as u64 + 1320);
	(((v127 as u64)) as *mut u32).write_unaligned(607225278u32);
	v129 = (cx.fp as u64 + 1324);
	(((v129 as u64)) as *mut u32).write_unaligned(1426881987u32);
	v131 = (cx.fp as u64 + 1328);
	(((v131 as u64)) as *mut u32).write_unaligned(1925078388u32);
	v133 = (cx.fp as u64 + 1332);
	(((v133 as u64)) as *mut u32).write_unaligned(2162078206u32);
	v135 = (cx.fp as u64 + 1336);
	(((v135 as u64)) as *mut u32).write_unaligned(2614888103u32);
	v137 = (cx.fp as u64 + 1340);
	(((v137 as u64)) as *mut u32).write_unaligned(3248222580u32);
	v139 = (cx.fp as u64 + 1344);
	(((v139 as u64)) as *mut u32).write_unaligned(3835390401u32);
	v141 = (cx.fp as u64 + 1348);
	(((v141 as u64)) as *mut u32).write_unaligned(4022224774u32);
	v143 = (cx.fp as u64 + 1352);
	(((v143 as u64)) as *mut u32).write_unaligned(264347078u32);
	v145 = (cx.fp as u64 + 1356);
	(((v145 as u64)) as *mut u32).write_unaligned(604807628u32);
	v147 = (cx.fp as u64 + 1360);
	(((v147 as u64)) as *mut u32).write_unaligned(770255983u32);
	v149 = (cx.fp as u64 + 1364);
	(((v149 as u64)) as *mut u32).write_unaligned(1249150122u32);
	v151 = (cx.fp as u64 + 1368);
	(((v151 as u64)) as *mut u32).write_unaligned(1555081692u32);
	v153 = (cx.fp as u64 + 1372);
	(((v153 as u64)) as *mut u32).write_unaligned(1996064986u32);
	v155 = (cx.fp as u64 + 1376);
	(((v155 as u64)) as *mut u32).write_unaligned(2554220882u32);
	v157 = (cx.fp as u64 + 1380);
	(((v157 as u64)) as *mut u32).write_unaligned(2821834349u32);
	v159 = (cx.fp as u64 + 1384);
	(((v159 as u64)) as *mut u32).write_unaligned(2952996808u32);
	v161 = (cx.fp as u64 + 1388);
	(((v161 as u64)) as *mut u32).write_unaligned(3210313671u32);
	v163 = (cx.fp as u64 + 1392);
	(((v163 as u64)) as *mut u32).write_unaligned(3336571891u32);
	v165 = (cx.fp as u64 + 1396);
	(((v165 as u64)) as *mut u32).write_unaligned(3584528711u32);
	v167 = (cx.fp as u64 + 1400);
	(((v167 as u64)) as *mut u32).write_unaligned(113926993u32);
	v169 = (cx.fp as u64 + 1404);
	(((v169 as u64)) as *mut u32).write_unaligned(338241895u32);
	v171 = (cx.fp as u64 + 1408);
	(((v171 as u64)) as *mut u32).write_unaligned(666307205u32);
	v173 = (cx.fp as u64 + 1412);
	(((v173 as u64)) as *mut u32).write_unaligned(773529912u32);
	v175 = (cx.fp as u64 + 1416);
	(((v175 as u64)) as *mut u32).write_unaligned(1294757372u32);
	v177 = (cx.fp as u64 + 1420);
	(((v177 as u64)) as *mut u32).write_unaligned(1396182291u32);
	v179 = (cx.fp as u64 + 1424);
	(((v179 as u64)) as *mut u32).write_unaligned(1695183700u32);
	v181 = (cx.fp as u64 + 1428);
	(((v181 as u64)) as *mut u32).write_unaligned(1986661051u32);
	v183 = (cx.fp as u64 + 1432);
	(((v183 as u64)) as *mut u32).write_unaligned(2177026350u32);
	v185 = (cx.fp as u64 + 1436);
	(((v185 as u64)) as *mut u32).write_unaligned(2456956037u32);
	v187 = (cx.fp as u64 + 1440);
	(((v187 as u64)) as *mut u32).write_unaligned(2730485921u32);
	v189 = (cx.fp as u64 + 1444);
	(((v189 as u64)) as *mut u32).write_unaligned(2820302411u32);
	v191 = (cx.fp as u64 + 1448);
	(((v191 as u64)) as *mut u32).write_unaligned(3259730800u32);
	v193 = (cx.fp as u64 + 1452);
	(((v193 as u64)) as *mut u32).write_unaligned(3345764771u32);
	v195 = (cx.fp as u64 + 1456);
	(((v195 as u64)) as *mut u32).write_unaligned(3516065817u32);
	v197 = (cx.fp as u64 + 1460);
	(((v197 as u64)) as *mut u32).write_unaligned(3600352804u32);
	v199 = (cx.fp as u64 + 1464);
	(((v199 as u64)) as *mut u32).write_unaligned(4094571909u32);
	v201 = (cx.fp as u64 + 1468);
	(((v201 as u64)) as *mut u32).write_unaligned(275423344u32);
	v203 = (cx.fp as u64 + 1472);
	(((v203 as u64)) as *mut u32).write_unaligned(430227734u32);
	v205 = (cx.fp as u64 + 1476);
	(((v205 as u64)) as *mut u32).write_unaligned(506948616u32);
	v207 = (cx.fp as u64 + 1480);
	(((v207 as u64)) as *mut u32).write_unaligned(659060556u32);
	v209 = (cx.fp as u64 + 1484);
	(((v209 as u64)) as *mut u32).write_unaligned(883997877u32);
	v211 = (cx.fp as u64 + 1488);
	(((v211 as u64)) as *mut u32).write_unaligned(958139571u32);
	v213 = (cx.fp as u64 + 1492);
	(((v213 as u64)) as *mut u32).write_unaligned(1322822218u32);
	v215 = (cx.fp as u64 + 1496);
	(((v215 as u64)) as *mut u32).write_unaligned(1537002063u32);
	v217 = (cx.fp as u64 + 1500);
	(((v217 as u64)) as *mut u32).write_unaligned(1747873779u32);
	v219 = (cx.fp as u64 + 1504);
	(((v219 as u64)) as *mut u32).write_unaligned(1955562222u32);
	v221 = (cx.fp as u64 + 1508);
	(((v221 as u64)) as *mut u32).write_unaligned(2024104815u32);
	v223 = (cx.fp as u64 + 1512);
	(((v223 as u64)) as *mut u32).write_unaligned(2227730452u32);
	v225 = (cx.fp as u64 + 1516);
	(((v225 as u64)) as *mut u32).write_unaligned(2361852424u32);
	v227 = (cx.fp as u64 + 1520);
	(((v227 as u64)) as *mut u32).write_unaligned(2428436474u32);
	v229 = (cx.fp as u64 + 1524);
	(((v229 as u64)) as *mut u32).write_unaligned(2756734187u32);
	v231 = (cx.fp as u64 + 1528);
	(((v231 as u64)) as *mut u32).write_unaligned(3204031479u32);
	v233 = (cx.fp as u64 + 1532);
	(((v233 as u64)) as *mut u32).write_unaligned(3329325298u32);
	(v236, v237) = (0u32, splat(v82 as u32));
	'l1: loop {
		'b5: {
			v238 = any(&v11);
			if v238 {
				(v249, v250, v251) = (0u32, v237, splat(0u32 as u32));
				'l4: loop {
					v252 = 64u32.wrapping_mul(a4);
					v255 = v252.wrapping_add(4u32.wrapping_mul(v236)).wrapping_add(v249);
					v257 = clt_r(splat(v255 as u32), a3);
					v258 = and_r(v11, v257);
					v259 = bic_r(v11, v257);
					v260 = add_r(a2, splat(v255 as u32));
					v263 = ld_u8(base_on(&v258, 0u64.wrapping_add((a1 as u64))), ix_on(v258, v260), 1);
					v265 = bsl_r(v258, v263, v250);
					v267 = ceq_r(splat(v255 as u32), a3);
					v268 = and_r(v259, v267);
					v269 = bic_r(v259, v267);
					v271 = bsl_r(v269, splat(0u32 as u32), bsl_r(v268, splat(128u32 as u32), v265));
					v273 = orr_r(R(core::array::from_fn(|r| vshlq_u32(v251.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))), v271);
					if v238 {
						v285 = v249.wrapping_add(1u32);
						if v238 {
							if ((v285 < 4u32)) {
								(v249, v250, v251) = (v285, v271, v273);
								continue 'l4;
							} else {
								(v275, v276) = (v273, v271);
								break 'b5;
							}
						} else {
							(v275, v276) = (v273, v271);
							break 'b5;
						}
					} else {
						(v275, v276) = (v273, v271);
						break 'b5;
					}
				}
			} else {
				(v275, v276) = (splat(0u32 as u32), v237);
				break 'b5;
			}
		}
		'b14: {
			v277 = fla(cx.fp as u64 + 9472, 256);
			v279 = ((v236 as u64)).wrapping_mul(4u64);
			{ let i = words2(iota(0)); stj_u32(v11, v275, |j| (((cx.fp as u64 + 9472).wrapping_add((v279 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			if v238 {
				v293 = v236.wrapping_add(1u32);
				if v238 {
					if ((v293 < 16u32)) {
						(v236, v237) = (v293, v276);
						continue 'l1;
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
		'b21: {
			v242 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(a3, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			v245 = ceq_r(splat(a4.wrapping_add(1u32) as u32), v242);
			v246 = and_r(v11, v245);
			v247 = any(&v246);
			if v247 {
				v301 = fla(cx.fp as u64 + 9528, 256);
				{ let i = words2(iota(0)); stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((29u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 9528)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				v304 = fla(cx.fp as u64 + 9532, 256);
				{ let i = words2(iota(0)); stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 9532)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				v309 = 16u32;
				break 'b21;
			} else {
				v309 = 16u32;
				break 'b21;
			}
		}
		'l21: loop {
			'b26: {
				v312 = ((v309.wrapping_sub(15u32) as u64)).wrapping_mul(4u64);
				v313 = add64(v277, splat64(v312 as u64));
				v314 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v315 = R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
				v317 = orr_r(v315, R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))))));
				v318 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v319 = R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32)))));
				v322 = eor_r(v317, orr_r(v319, R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32((((14u32 as u32) % 32) as i32)))))));
				v323 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v325 = eor_r(v322, R(core::array::from_fn(|r| vshlq_u32(v323.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))));
				v328 = ((v309.wrapping_sub(2u32) as u64)).wrapping_mul(4u64);
				v329 = add64(v277, splat64(v328 as u64));
				v330 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v331 = R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
				v333 = orr_r(v331, R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32((((15u32 as u32) % 32) as i32))))));
				v334 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v335 = R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32(-(((19u32 as u32) % 32) as i32)))));
				v338 = eor_r(v333, orr_r(v335, R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32((((13u32 as u32) % 32) as i32)))))));
				v339 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v341 = eor_r(v338, R(core::array::from_fn(|r| vshlq_u32(v339.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v343 = ((v309 as u64)).wrapping_mul(4u64);
				v344 = add64(v277, splat64(v343 as u64));
				v347 = ((v309.wrapping_sub(16u32) as u64)).wrapping_mul(4u64);
				v349 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v347 as u64))) as *const u8, iota(0), 256);
				v350 = add_r(v349, v325);
				v353 = ((v309.wrapping_sub(7u32) as u64)).wrapping_mul(4u64);
				v355 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v353 as u64))) as *const u8, iota(0), 256);
				{ let i = words2(iota(0)); stj_u32(v11, add_r(add_r(v350, v355), v341), |j| (((cx.fp as u64 + 9472).wrapping_add((v343 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				if v238 {
					v377 = v309.wrapping_add(1u32);
					if v238 {
						if ((v377 < 64u32)) {
							v309 = v377;
							continue 'l21;
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				} else {
					break 'b26;
				}
			}
			v360 = a0.wrapping_add(0u64);
			v361 = (((v360 as u64)) as *const u32).read_unaligned();
			v362 = a0.wrapping_add(4u64);
			v363 = (((v362 as u64)) as *const u32).read_unaligned();
			v364 = a0.wrapping_add(8u64);
			v365 = (((v364 as u64)) as *const u32).read_unaligned();
			v366 = a0.wrapping_add(12u64);
			v367 = (((v366 as u64)) as *const u32).read_unaligned();
			v368 = a0.wrapping_add(16u64);
			v369 = (((v368 as u64)) as *const u32).read_unaligned();
			v370 = a0.wrapping_add(20u64);
			v371 = (((v370 as u64)) as *const u32).read_unaligned();
			v372 = a0.wrapping_add(24u64);
			v373 = (((v372 as u64)) as *const u32).read_unaligned();
			v374 = a0.wrapping_add(28u64);
			v375 = (((v374 as u64)) as *const u32).read_unaligned();
			(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (splat(v369 as u32), splat(v371 as u32), splat(v373 as u32), splat(v375 as u32), 0u32, splat(v361 as u32), splat(v363 as u32), splat(v365 as u32), splat(v367 as u32));
			'l29: loop {
				'b34: {
					v394 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32)))));
					v396 = orr_r(v394, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((26u32 as u32) % 32) as i32))))));
					v397 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((11u32 as u32) % 32) as i32)))));
					v400 = eor_r(v396, orr_r(v397, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((21u32 as u32) % 32) as i32)))))));
					v401 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32)))));
					v404 = eor_r(v400, orr_r(v401, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((7u32 as u32) % 32) as i32)))))));
					v405 = and_r(v385, v386);
					v408 = eor_r(v405, and_r(mvn_r(v385), v387));
					v410 = add_r(add_r(v388, v404), v408);
					v412 = ((v389 as u64)).wrapping_mul(4u64);
					v414 = (((v106.wrapping_add(v412) as u64)) as *const u32).read_unaligned();
					v415 = add_r(v410, splat(v414 as u32));
					v417 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v412 as u64))) as *const u8, iota(0), 256);
					v418 = add_r(v415, v417);
					v419 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32)))));
					v421 = orr_r(v419, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((30u32 as u32) % 32) as i32))))));
					v422 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32)))));
					v425 = eor_r(v421, orr_r(v422, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((19u32 as u32) % 32) as i32)))))));
					v426 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((22u32 as u32) % 32) as i32)))));
					v429 = eor_r(v425, orr_r(v426, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32)))))));
					v430 = and_r(v390, v391);
					v432 = eor_r(v430, and_r(v390, v392));
					v434 = eor_r(v432, and_r(v391, v392));
					v435 = add_r(v393, v418);
					v437 = add_r(add_r(v418, v429), v434);
					if v238 {
						v464 = v389.wrapping_add(1u32);
						if v238 {
							if ((v464 < 64u32)) {
								(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v435, v385, v386, v387, v464, v437, v390, v391, v392);
								continue 'l29;
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					} else {
						break 'b34;
					}
				}
				v439 = (((v360 as u64)) as *const u32).read_unaligned();
				(((v360 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v439 as u32), v437))[last(&v11)] as u32));
				v442 = (((v362 as u64)) as *const u32).read_unaligned();
				(((v362 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v442 as u32), v390))[last(&v11)] as u32));
				v445 = (((v364 as u64)) as *const u32).read_unaligned();
				(((v364 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v445 as u32), v391))[last(&v11)] as u32));
				v448 = (((v366 as u64)) as *const u32).read_unaligned();
				(((v366 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v448 as u32), v392))[last(&v11)] as u32));
				v451 = (((v368 as u64)) as *const u32).read_unaligned();
				(((v368 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v451 as u32), v435))[last(&v11)] as u32));
				v454 = (((v370 as u64)) as *const u32).read_unaligned();
				(((v370 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v454 as u32), v385))[last(&v11)] as u32));
				v457 = (((v372 as u64)) as *const u32).read_unaligned();
				(((v372 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v457 as u32), v386))[last(&v11)] as u32));
				v460 = (((v374 as u64)) as *const u32).read_unaligned();
				(((v374 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v460 as u32), v387))[last(&v11)] as u32));
				return ;
			}
		}
	}
}

/// `ch_key_step`, called.
pub(super) unsafe fn i61e8436843ebec19(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: i64, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: i64;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v26: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v14 = 0i64;
	v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v17 = idc152417c7b95c92(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v19, v20, v21, v22, v23) = (v3, splat(0u32 as u32), v17, splat64(v14 as u64), splat64(v14 as u64));
	'l1: loop {
		'b6: {
			v24 = any(&v19);
			if v24 {
				v28 = clt_r(v20, a3);
				v31 = and_r(v28, cne_r(v21, splat(4294967295u32 as u32)));
				v32 = and_r(v19, v31);
				v33 = any(&v32);
				if v33 {
					v36 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v32, a0, v16, v21, 2u32);
					v37 = bsl_w(v32, v36, v22);
					v38 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v32, a0, v16, v21, 3u32);
					v39 = bsl_w(v32, v38, v23);
					v40 = i8b8b99f52cddc69a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v32, a0, a1, a2, false, v37, v39);
					v41 = bsl_r(v32, v40, v21);
					if v33 {
						v45 = bsl_r(v32, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22, v23) = (v32, v45, v41, v37, v39);
						continue 'l1;
					} else {
						v26 = v41;
						break 'b6;
					}
				} else {
					v26 = v21;
					break 'b6;
				}
			} else {
				v26 = v21;
				break 'b6;
			}
		}
		return v26;
	}
}

/// `wave_head_size_items_inner`, called.
pub(super) unsafe fn i620f42cdb2100a26(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
		ie80e173a7a1918a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `change_rows_clear_items_inner`, called.
pub(super) unsafe fn i6215196ce2f2755c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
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
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	v6 = k;
	v37 = 0u32;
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
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 2])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i0a093e0205122ce5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words2(v177)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
		i7fbe09cfbd88623e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `rl_head`, called.
pub(super) unsafe fn i621eb1366089a0b3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					v61 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `kill_less`, called.
pub(super) unsafe fn i62230c9b63899235(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v0 = k;
		v7 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v12 = mul_r(splat(4u32 as u32), a1);
		v13 = add_r(splat(v9 as u32), v12);
		v16 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v13), 1);
		v17 = mul_r(splat(4u32 as u32), a2);
		v18 = add_r(splat(v9 as u32), v17);
		v21 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v18), 1);
		v23 = cne_r(v16, v21);
		v24 = and_r(v0, v23);
		v25 = clt_r(v16, v21);
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(v11 as u32), v12);
			v32 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v29), 1);
			v33 = add_r(splat(v11 as u32), v17);
			v36 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v33), 1);
			v38 = cne_r(v32, v36);
			v39 = and_r(v26, v38);
			v41 = bsl_r(v39, clt_r(v32, v36), v25);
			v42 = orr_r(v24, v39);
			v43 = bic_r(v26, v42);
			v45 = bsl_r(v43, clt_r(a1, a2), v41);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v25;
			break 'b3;
		}
	}
	return v48;
}

/// `enc_raw`, called.
pub(super) unsafe fn i622e4d370c9d5d57(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<4>;
	let mut v50: u32;
	let mut v51: i64;
	let mut v61: i64;
	let mut v70: u32;
	let mut v71: i64;
	'b3: {
		v0 = k;
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 0u32)) {
			v38 = i81fdb2994b4571e2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v20.wrapping_add(a2), v22);
			v42 = v38;
			break 'b3;
		} else {
			if ((v18 == 1u32)) {
				v44 = i328daf5f7f8689cb(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
				v45 = ic6dd9dc673fc1264(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v26, v24);
				v46 = i3dc4bf249ec847a8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, splat(v44 as u32), splat(v45 as u32));
				v42 = v46;
				break 'b3;
			} else {
				if ((v18 == 2u32)) {
					v50 = i328daf5f7f8689cb(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
					v51 = (v50 as i64);
					v42 = splat64(v51 as u64);
					break 'b3;
				} else {
					if ((v18 == 3u32)) {
						v61 = (((v28.wrapping_add(((v30.wrapping_add(8u32.wrapping_mul(v24.wrapping_mul(v32).wrapping_add(a2))) as u64))) as u64)) as *const i64).read_unaligned();
						v42 = splat64(v61 as u64);
						break 'b3;
					} else {
						v70 = (((v28.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v24.wrapping_mul(v32.wrapping_add(1u32)).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = (v70 as i64);
						v42 = splat64(v71 as u64);
						break 'b3;
					}
				}
			}
		}
	}
	return v42;
}

/// `merge_place_items_inner`, called.
pub(super) unsafe fn i623a061ae038af10(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i01d08b0e11a98fa5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_parent`, called.
pub(super) unsafe fn i626585b792511a79(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	'b3: {
		v2 = k;
		v16 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = lo::<2, 4>(shr64(v16, (32u64 as u32) % 64));
		v19 = lo::<2, 4>(v16);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v24)) as u32), v19);
		v28 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = lo::<2, 4>(v28);
		v30 = cge_r(v29, splat(240u32 as u32));
		v33 = and_r(v30, cne_r(v29, splat(255u32 as u32)));
		v34 = bic_r(v2, v33);
		v36 = bsl_r(v34, splat(0u32 as u32), sub_r(v29, splat(239u32 as u32)));
		v37 = sub_r(a3, v36);
		v39 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, sub_r(v27, v36), 1u32);
		v40 = lo::<2, 4>(v39);
		v42 = ceq_r(v40, splat(255u32 as u32));
		v43 = and_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = ib8fed9bbc44e4c48(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v43, a0, a1, a2, 4u32, v37);
			v47 = bsl_r(v43, v46, v40);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v40;
			break 'b3;
		}
	}
	v51 = ceq_r(v50, splat(0u32 as u32));
	v54 = orr_r(v51, cgt_r(v50, v37));
	v55 = bic_r(v2, v54);
	return bsl_r(v55, sub_r(v37, v50), splat(4294967295u32 as u32));
}

/// `enc_sizes`, called.
pub(super) unsafe fn i62a47bdcd25958ae(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v9: R<2>;
	let mut v26: u32;
	let mut v27: i64;
	let mut v29: i64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v37: i64;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v50: R<4>;
	let mut v54: i64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v90: R<4>;
	let mut v92: u64;
	let mut v95: i64;
	let mut v97: bool;
	let mut v98: R<4>;
	let mut v99: u64;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v138: R<4>;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v147: R<4>;
	let mut v148: u64;
	let mut v152: R<4>;
	let mut v153: bool;
	let mut v155: u64;
	let mut v165: R<4>;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v163: R<4>;
	let mut v167: R<4>;
	let mut v169: u64;
	let mut v179: R<4>;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v177: R<4>;
	let mut v183: u32;
	let mut v184: R<4>;
	let mut v187: u64;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v197: R<4>;
	let mut v201: R<4>;
	let mut v202: u64;
	let mut v203: R<2>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	'b3: {
		v9 = k;
		v26 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0 as u64)) as *const i64).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v39 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v40 = fla(cx.fp as u64 + 3072, 248);
		cpy(at((cx.fp as u64 + 3072), iota(0), 248), [(a0 as u64); 8], &v9, 88);
		v42 = fla(cx.fp as u64 + 3160, 248);
		v43 = (v26 == 0u32);
		if v43 {
			v48 = v43;
			break 'b3;
		} else {
			v46 = (v27 == v29);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		{ let i = words2(iota(0)); stj_u8(v9, and_r(splat(if v48 { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 3160)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v50 = add64(v40, splat64(96u64 as u64));
		if v43 {
			v54 = (0i64 as i64);
			break 'b6;
		} else {
			v54 = v27;
			break 'b6;
		}
	}
	v55 = (cx.fp as u64 + 24064);
	(((v55 as u64)) as *mut u32).write_unaligned(0u32);
	v57 = (cx.fp as u64 + 24068);
	(((v57 as u64)) as *mut u32).write_unaligned(0u32);
	v59 = (cx.fp as u64 + 24072);
	(((v59 as u64)) as *mut u32).write_unaligned(0u32);
	v61 = (cx.fp as u64 + 24076);
	(((v61 as u64)) as *mut u32).write_unaligned(0u32);
	v63 = (cx.fp as u64 + 24080);
	(((v63 as u64)) as *mut u32).write_unaligned(v26);
	v65 = (cx.fp as u64 + 24088);
	(((v65 as u64)) as *mut i64).write_unaligned(v54);
	v67 = (cx.fp as u64 + 24096);
	(((v67 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v69 = (cx.fp as u64 + 24104);
	(((v69 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v71 = (cx.fp as u64 + 24112);
	(((v71 as u64)) as *mut u64).write_unaligned(1u64);
	v73 = (cx.fp as u64 + 24120);
	(((v73 as u64)) as *mut u64).write_unaligned(0u64);
	v75 = (cx.fp as u64 + 26112);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v75 as u64) as *mut u8, 64); }
	v77 = (cx.fp as u64 + 11008);
	{ let f = [(v75 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v77 as u64) as *mut u8, 64); }
	cpy(at((cx.fp as u64 + 3072).wrapping_add(96u64), iota(0), 248), [(v77 as u64); 8], &v9, 64);
	v80 = cne_r(ld_u8(((cx.fp as u64 + 3160)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 2]));
	v81 = v80;
	v82 = and_r(v9, v81);
	v83 = fla(cx.fp as u64 + 15360, 248);
	cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v82, 248);
	v85 = bic_r(v9, v82);
	v86 = any(&v85);
	if v86 {
		'b11: {
			v88 = fla(cx.fp as u64 + 13312, 16);
			v89 = a0.wrapping_add(56u64);
			v90 = fla(cx.fp as u64 + 13824, 16);
			iaa1a8fc5fd27ffab(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v85, v89, v30);
			v92 = (cx.fp as u64 + 25088);
			cpy(at((cx.fp as u64 + 13824), iota(0), 16), [(v92 as u64); 8], &v85, 16);
			cpy(at((cx.fp as u64 + 13312), iota(0), 16), at((cx.fp as u64 + 13824), iota(0), 16), &v85, 16);
			v95 = (v31 as i64);
			v97 = (v95.wrapping_shr((63i64 as i64) as u32) == v33);
			v98 = fla(cx.fp as u64 + 3304, 248);
			v99 = (!0u64);
			{ let i = words2(iota(0)); stj_u64(v85, splat64(v99 as u64), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v101 = fla(cx.fp as u64 + 3248, 248);
			{ let i = words2(iota(0)); stj_u32(v85, splat(64u32 as u32), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v103 = fla(cx.fp as u64 + 3256, 248);
			{ let i = words2(iota(0)); stj_u64(v85, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v105 = fla(cx.fp as u64 + 13320, 16);
			v106 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 16);
			v109 = and_r(eq64(v106, splat64((0i64 as i64) as u64)), splat(if v97 { u32::MAX } else { 0 }));
			v110 = and_r(v85, v109);
			v111 = any(&v110);
			if v111 {
				v114 = ld_u64(((cx.fp as u64 + 13312)) as *const u8, iota(0), 16);
				v115 = { let w0 = l64(v114); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				{ let i = words2(iota(0)); stj_u32(v110, sub_r(splat(64u32 as u32), (lo::<2, 4>(v115))), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v119 = (v26 as u64);
				v120 = ld_u32(((cx.fp as u64 + 3248)) as *const u8, iota(0), 248);
				{ let i = words2(iota(0)); stj_u64(v110, add64(shr64(add64(mul64(splat64(v119 as u64), cat_w(v120, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				{ let i = words2(iota(0)); stj_u64(v110, splat64(v95 as u64), |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b14: {
			v130 = fla(cx.fp as u64 + 3232, 248);
			v131 = (v29 as u64);
			v132 = (v27 as u64);
			v134 = (v131.wrapping_sub(v132).leading_zeros() as u64);
			{ let i = words2(iota(0)); stj_u32(v85, splat(64u32.wrapping_sub(((v134 as u32))) as u32), |j| (((cx.fp as u64 + 3232)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v138 = fla(cx.fp as u64 + 3264, 248);
			v139 = (v26 as u64);
			v140 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
			{ let i = words2(iota(0)); stj_u64(v85, add64(shr64(add64(mul64(splat64(v139 as u64), cat_w(v140, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3264)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v147 = fla(cx.fp as u64 + 3236, 248);
			v148 = (v139.leading_zeros() as u64);
			{ let i = words2(iota(0)); stj_u32(v85, splat(64u32.wrapping_sub(((v148 as u32))) as u32), |j| (((cx.fp as u64 + 3236)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v152 = fla(cx.fp as u64 + 3272, 248);
			v153 = (v35 > a1);
			if v153 {
				v155 = v99.checked_div(4u64).unwrap_or(0);
				v165 = splat64(v155 as u64);
				break 'b14;
			} else {
				v157 = (v35 as u64);
				v158 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
				v163 = add64(shr64(add64(mul64(splat64(v157 as u64), cat_w(v158, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
				v165 = v163;
				break 'b14;
			}
		}
		'b17: {
			{ let i = words2(iota(0)); stj_u64(v85, v165, |j| (((cx.fp as u64 + 3272)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v167 = fla(cx.fp as u64 + 3280, 248);
			if v153 {
				v169 = v99.checked_div(4u64).unwrap_or(0);
				v179 = splat64(v169 as u64);
				break 'b17;
			} else {
				v171 = (v35 as u64);
				v172 = ld_u32(((cx.fp as u64 + 3236)) as *const u8, iota(0), 248);
				v177 = add64(shr64(add64(mul64(splat64(v171 as u64), cat_w(v172, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
				v179 = v177;
				break 'b17;
			}
		}
		{ let i = words2(iota(0)); stj_u64(v85, v179, |j| (((cx.fp as u64 + 3280)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v183 = v26.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
		v184 = fla(cx.fp as u64 + 3240, 248);
		v187 = ((((v37 as u64)).wrapping_sub(v132)).leading_zeros() as u64);
		{ let i = words2(iota(0)); stj_u32(v85, splat(64u32.wrapping_sub(((v187 as u32))) as u32), |j| (((cx.fp as u64 + 3240)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v191 = fla(cx.fp as u64 + 3244, 248);
		v192 = (v39.leading_zeros() as u64);
		{ let i = words2(iota(0)); stj_u32(v85, splat(7u32.wrapping_add(64u32.wrapping_sub(((v192 as u32)))) as u32), |j| (((cx.fp as u64 + 3244)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v197 = fla(cx.fp as u64 + 3288, 248);
		{ let i = words2(iota(0)); stj_u64(v85, splat64(v39.checked_div(64u64).unwrap_or(0).wrapping_add(2u64) as u64), |j| (((cx.fp as u64 + 3288)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v201 = fla(cx.fp as u64 + 3296, 248);
		v202 = (v183 as u64);
		v203 = ld_u32(((cx.fp as u64 + 3240)) as *const u8, iota(0), 248);
		v208 = add64(shr64(add64(mul64(splat64(v202 as u64), cat_w(v203, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v209 = ld_u32(((cx.fp as u64 + 3244)) as *const u8, iota(0), 248);
		{ let i = words2(iota(0)); stj_u64(v85, add64(v208, add64(shr64(add64(mul64(splat64(v202 as u64), cat_w(v209, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64))), |j| (((cx.fp as u64 + 3296)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v217 = ld_u64(((cx.fp as u64 + 3264)) as *const u8, iota(0), 248);
		v218 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v219 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v222 = lt64(add64(v218, v219), v217);
		v223 = and_r(v85, v222);
		v224 = bic_r(v85, v222);
		v225 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v226 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v228 = bsl_w(v224, v217, add64(v225, v226));
		v229 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v231 = lt64(v229, v228);
		v232 = and_r(v85, v231);
		v233 = bic_r(v85, v231);
		v234 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v235 = bsl_w(v233, v228, v234);
		v236 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v237 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v240 = lt64(add64(v236, v237), v235);
		v241 = and_r(v85, v240);
		v242 = bic_r(v85, v240);
		v243 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v244 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v246 = bsl_w(v242, v235, add64(v243, v244));
		v247 = fla(cx.fp as u64 + 3312, 248);
		{ let i = words2(iota(0)); stj_u64(v85, v246, |j| (((cx.fp as u64 + 3312)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v85, 248);
		return ;
	} else {
		return ;
	}
}

/// `ic_run_start`, called.
pub(super) unsafe fn i62adf992a8539d31(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 2]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<2, 4>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<2, 4>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<2, 4>(cat_w(v48, R([vdupq_n_u32(0); 2]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<2, 4>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `clif_f16_columns`, called.
#[inline]
pub(super) unsafe fn i62aec9a94da93022(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v12: u32;
	v0 = k;
	v12 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v12;
}

/// `rr_number`, called.
pub(super) unsafe fn i62cbd9a07101435b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v149: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: R<4>;
	let mut v162: R<2>;
	'b5: {
		v5 = k;
		v17 = (l64(a0)[first(&v5)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v5, v19);
		v21 = (l64(a2)[first(&v5)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v5, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
			v31 = cne_r(and_r(v28, splat(65535u32 as u32)), splat(44u32 as u32));
			v32 = and_r(v5, v31);
			v33 = bic_r(v5, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = fla(cx.fp as u64 + 768, 24);
					v41 = fla(cx.fp as u64 + 1536, 24);
					v42 = (l64(a0)[first(&v33)] as u64);
					v44 = eq64(a0, splat64(v42 as u64));
					v45 = bic_r(v33, v44);
					v46 = any(&v45);
					if v46 {
						i458e480d4742646c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, a1);
						v50 = fla(cx.fp as u64 + 5632, 24);
						cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5632), iota(0), 24), &v33, 24);
						break 'b8;
					} else {
						i884d8cd1c4c8ceb2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, v42, a1);
						v54 = fla(cx.fp as u64 + 5632, 24);
						cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5632), iota(0), 24), &v33, 24);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 768), iota(0), 24), at((cx.fp as u64 + 1536), iota(0), 24), &v33, 24);
				v58 = fla(cx.fp as u64 + 776, 24);
				v59 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
				v60 = fla(cx.fp as u64 + 780, 24);
				v61 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				v62 = clt_r(v59, v61);
				v63 = v62;
				v64 = and_r(v33, v63);
				v65 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				v66 = cat_w(v59, R([vdupq_n_u32(0); 2]));
				v68 = lda_u8(add64(v65, v66), v64);
				v71 = and_r(v62, ceq_r(v68, splat((45i64 as i32) as u32)));
				v72 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				v73 = clt_r(v59, v72);
				v74 = v73;
				v75 = and_r(v33, v74);
				v76 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				v78 = lda_u8(add64(v76, v66), v75);
				v80 = ceq_r(v78, splat((45i64 as i32) as u32));
				v81 = v80;
				v82 = bic_r(v75, v81);
				v83 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				v85 = lda_u8(add64(v83, v66), v82);
				v90 = and_r(v73, orr_r(v80, ceq_r(v85, splat((43i64 as i32) as u32))));
				v91 = and_r(v33, v90);
				v93 = bsl_r(v91, add_r(v59, splat(1u32 as u32)), v59);
				v94 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				v96 = ceq_r(v93, v94);
				v97 = and_r(v33, v96);
				v98 = orr_r(v32, v97);
				v99 = bic_r(v33, v98);
				v100 = any(&v99);
				if v100 {
					v102 = v71;
					v103 = bic_r(v99, v102);
					v104 = bsl_w(v103, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
					(v107, v108, v109, v110, v111) = (v99, v93, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v98);
					'l11: loop {
						'b16: {
							v112 = any(&v107);
							if v112 {
								v120 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
								v122 = clt_r(v108, v120);
								v123 = and_r(v107, v122);
								v124 = any(&v123);
								if v124 {
									v127 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
									v130 = lda_u8(add64(v127, cat_w(v108, R([vdupq_n_u32(0); 2]))), v123);
									v132 = sub_r(v130, splat(48u32 as u32));
									v133 = cgt_r(v132, splat(9u32 as u32));
									v134 = v133;
									v135 = bic_r(v123, v134);
									v136 = cat_w(v132, R([vdupq_n_u32(0); 2]));
									v137 = sub64(v104, v136);
									v141 = orr_r(v133, lt64(({ let w0 = l64(v137); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v109));
									v142 = and_r(v123, v141);
									v143 = bsl_r(v142, splat(if false { u32::MAX } else { 0 }), v110);
									v144 = orr_r(v111, v142);
									v145 = bic_r(v123, v144);
									v148 = bsl_w(v145, add64(mul64(v109, splat64(10u64 as u64)), v136), v109);
									v149 = any(&v145);
									if v149 {
										v153 = bsl_r(v145, add_r(v108, splat(1u32 as u32)), v108);
										(v107, v108, v109, v110, v111) = (v145, v153, v148, v143, v144);
										continue 'l11;
									} else {
										(v114, v115, v116) = (v144, v148, v143);
										break 'b16;
									}
								} else {
									(v114, v115, v116) = (v111, v109, v110);
									break 'b16;
								}
							} else {
								(v114, v115, v116) = (v111, v109, v110);
								break 'b16;
							}
						}
						v117 = bic_r(v99, v114);
						v118 = any(&v117);
						if v118 {
							v156 = bic_r(v117, v102);
							v158 = sub64(splat64(0u64 as u64), v115);
							sta_u64(a2, v117, bsl_w(v156, v115, v158));
							v162 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
							v38 = v162;
							break 'b5;
						} else {
							v38 = v116;
							break 'b5;
						}
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = i5c4fda0dac44ccda(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v17, a1, v21);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `clif_f16_parent`, called.
pub(super) unsafe fn i62f39eadaca80d8d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	v3 = k;
	v8 = i944fa7b9bee3562a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = i44aa9fca68e7f38a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), (lo::<2, 4>(v11)));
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
		return (lo::<2, 4>(v11));
	}
}

/// `wave_source_write`'s chunk of every lane.
pub(super) unsafe fn i62fc3115faac4492(cx: Cx) {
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
	ied8f35c4bfd5e7d4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `px_hash_row`, called.
pub(super) unsafe fn i6304659c326b8eb8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v38: R<2>;
	'b4: {
		v1 = k;
		v14 = (l64(a0)[first(&v1)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v22 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
			(v28, v29) = (0u32, v22);
			'l3: loop {
				'b7: {
					v33 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v28 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v34 = and_r(v1, v33);
					v35 = any(&v34);
					if v35 {
						v40 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, splat(v28 as u32));
						v41 = v40;
						v45 = bsl_r(v34, mul_r(eor_r(v29, (lo::<2, 4>(v41))), splat(2246822519u32 as u32)), v29);
						v50 = bsl_r(v34, mul_r(eor_r(v45, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v29);
						v53 = v50;
						break 'b7;
					} else {
						v53 = v29;
						break 'b7;
					}
				}
				'b12: {
					v54 = any(&v1);
					if v54 {
						v56 = v28.wrapping_add(1u32);
						if v54 {
							if ((v56 < 16u32)) {
								(v28, v29) = (v56, v53);
								continue 'l3;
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
				v38 = eor_r(v53, R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v26 = v38;
				break 'b4;
			}
		} else {
			v24 = id834caefb10b65cb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_digests`'s chunk of every lane.
pub(super) unsafe fn i36cea4b19e20199c(cx: Cx) {
	let mut v10: R<2>;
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
	let mut v45: u32;
	let mut v52: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: u64;
	let mut v129: u32;
	let mut v130: bool;
	let mut v144: R<2>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v145: bool;
	let mut v153: R<2>;
	let mut v149: u32;
	let mut v151: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v171: R<4>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v161: u32;
	let mut v155: i32;
	let mut v157: R<2>;
	let mut v184: R<4>;
	let mut v188: R<4>;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: R<4>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v215: R<4>;
	let mut v219: R<4>;
	let mut v223: R<4>;
	let mut v225: R<4>;
	let mut v227: R<4>;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v235: u32;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v240: u64;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v274: R<4>;
	let mut v275: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u32;
	let mut v285: R<4>;
	let mut v286: u32;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v303: R<4>;
	let mut v305: R<4>;
	let mut v307: R<2>;
	let mut v309: R<4>;
	let mut v310: u32;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v318: R<2>;
	let mut v321: R<4>;
	let mut v324: R<2>;
	let mut v327: R<4>;
	let mut v336: u32;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v339: u64;
	let mut v364: R<4>;
	let mut v365: u64;
	let mut v366: R<4>;
	let mut v340: u32;
	let mut v345: u32;
	let mut v347: u64;
	let mut v351: u32;
	let mut v353: u64;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	let mut v360: u64;
	let mut v361: u32;
	let mut v368: R<4>;
	let mut v372: R<4>;
	let mut v374: R<4>;
	let mut v376: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v386: R<2>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: u64;
	let mut v399: u64;
	let mut v400: u32;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v407: R<2>;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v45 = 0u32;
		v52 = 0u64;
		v56 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v62 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v66 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v62 >= v66)) {
				return;
			} else {
				v71 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v76 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v71 >= v76)) {
					return;
				} else {
					v80 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v85 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v80 >= v85)) {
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
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v93 = (cx.fp as u64 + 16896);
	v94 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v96 = (cx.fp as u64 + 71168);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v16, v14, v90);
	if ((v99 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v103 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v16, v14, v99);
			v107 = v12.wrapping_add((((v99.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v110 = v13.wrapping_add(((v99.wrapping_mul(v58) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = v15.wrapping_add(v116);
			v118 = v16.wrapping_add(v116);
			v119 = v90.wrapping_sub(v103);
			v121 = ceq_r(v91, splat(0u32 as u32));
			v122 = any(&v121);
			if v122 {
				'b17: {
					v124 = v43.wrapping_add(0u64);
					v129 = (((v117.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = (v119 >= v129);
					if v130 {
						v144 = splat(if v130 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v141 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v142 = (v141 != 0u32);
							if v142 {
								v153 = splat(if v142 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v149 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v151 = bsl_r(v121, splat(if ((v149 != 0u32)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
								v153 = v151;
								break 'b24;
							}
						}
						v155 = (words2(and_r(v153, splat(1)))[first(&v121)] as i32);
						v157 = bsl_r(v121, splat(if ((v155 != 0)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v144 = v157;
						break 'b17;
					}
				}
				'b27: {
					v145 = (words2(v144)[first(&v121)] != 0);
					if v145 {
						v161 = 1u32;
						break 'b27;
					} else {
						v161 = 0u32;
						break 'b27;
					}
				}
				(((v124 as u64)) as *mut u32).write_unaligned(v161);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v135 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v136 = (v135 != 0u32);
		if v136 {
			return;
		} else {
			'b28: {
				v165 = fla(cx.fp as u64 + 29184, 208);
				v166 = fla(cx.fp as u64 + 35840, 208);
				ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v93, v107, v110, false);
				v168 = fla(cx.fp as u64 + 73728, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 73728), iota(0), 208), &v10, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v10, 208);
				v171 = fla(cx.fp as u64 + 42496, 64);
				v172 = v107.wrapping_add(4u64);
				v173 = (((v172 as u64)) as *const u32).read_unaligned();
				v174 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v93, v173);
				v175 = fla(cx.fp as u64 + 29388, 208);
				v176 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v177 = fla(cx.fp as u64 + 44544, 64);
				v179 = splat(if ((v174 == v174)) { u32::MAX } else { 0 });
				v180 = bic_r(v10, v179);
				v181 = any(&v180);
				if v181 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, splat64(v174 as u64), v176);
					v184 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v10, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v174, v176);
					v188 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v10, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v10, 64);
				v192 = (((v172 as u64)) as *const u32).read_unaligned();
				v193 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v93, v192);
				v194 = fla(cx.fp as u64 + 46848, 104);
				v196 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v197 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v93, v196);
				v198 = fla(cx.fp as u64 + 54272, 64);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v10, 64);
				v200 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v202 = lda_u32(add64(v200, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
				v203 = fla(cx.fp as u64 + 50176, 104);
				v205 = splat(if ((v197 == v197)) { u32::MAX } else { 0 });
				v206 = bic_r(v10, v205);
				v207 = (l64(v165)[first(&v10)] as u64);
				v209 = eq64(v165, splat64(v207 as u64));
				v210 = bic_r(v10, v209);
				v211 = orr_r(v206, v210);
				v212 = any(&v211);
				if v212 {
					ia2f658618473226e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, splat64(v197 as u64), v165, v202);
					v215 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v10, 104);
					break 'b31;
				} else {
					ifcc954ab7383a927(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v197, v207, v202);
					v219 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v10, 104);
					break 'b31;
				}
			}
			cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v10, 104);
			v223 = fla(cx.fp as u64 + 54272, 208);
			cpy(at((cx.fp as u64 + 54272), iota(0), 208), at((cx.fp as u64 + 29184), iota(0), 208), &v10, 208);
			v225 = fla(cx.fp as u64 + 60928, 64);
			cpy(at((cx.fp as u64 + 60928), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v10, 64);
			v227 = fla(cx.fp as u64 + 62976, 104);
			cpy(at((cx.fp as u64 + 62976), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v10, 104);
			v229 = fla(cx.fp as u64 + 70656, 64);
			cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 60928), iota(0), 64), &v10, 64);
			v231 = ld_u64(((cx.fp as u64 + 70656)) as *const u8, iota(0), 64);
			v233 = lda_u32(add64(v231, splat64(0u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
			(v235, v236, v237, v238, v239, v240) = (0u32, splat64(v52 as u64), splat(v45 as u32), splat(v45 as u32), splat64(v52 as u64), 0u64);
			'l32: loop {
				'b35: {
					v243 = add_r(splat(v119.wrapping_mul(64u32).wrapping_add(v235) as u32), v91);
					v245 = clt_r(add_r(splat(v235 as u32), v91), splat(64u32 as u32));
					v248 = and_r(v245, clt_r(v243, v233));
					v249 = any(&v248);
					if v249 {
						v251 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v252 = fla(cx.fp as u64 + 60964, 64);
						v253 = ld_u32(((cx.fp as u64 + 60964)) as *const u8, iota(0), 64);
						v254 = mul_r(splat(4u32 as u32), v243);
						v258 = lda_u32(add64(v251, cat_w(add_r(v253, v254), R([vdupq_n_u32(0); 2]))), v248);
						v259 = if1c73a305c42db22(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v248, v223, v258);
						v260 = bsl_w(v248, v259, splat64(0u64 as u64));
						v261 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v262 = fla(cx.fp as u64 + 60968, 64);
						v263 = ld_u32(((cx.fp as u64 + 60968)) as *const u8, iota(0), 64);
						v267 = lda_u32(add64(v261, cat_w(add_r(v263, v254), R([vdupq_n_u32(0); 2]))), v248);
						v269 = ceq_r(v267, splat(1u32 as u32));
						v270 = and_r(v248, v269);
						v271 = bic_r(v248, v269);
						v272 = bsl_w(v270, v260, v236);
						v274 = bsl_w(v271, sub64(splat64(0u64 as u64), v260), v272);
						v275 = bsl_w(v248, v274, splat64(0u64 as u64));
						(v278, v279) = (v275, v274);
						break 'b35;
					} else {
						(v278, v279) = (splat64(0u64 as u64), v236);
						break 'b35;
					}
				}
				v280 = fla(cx.fp as u64 + 68864, 16);
				v281 = and_r(v91, splat(7));
				v282 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
				v283 = v92.checked_div(8u32).unwrap_or(0);
				(v285, v286, v287, v288) = (v278, 1u32, v237, v238);
				'l36: loop {
					v289 = lo::<2, 4>(v285);
					v290 = { let v = words2(v289); let l = words2(splat(v286 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
					v291 = iota(cx.lid0 % 32);
					v293 = cge_r(v291, splat(v286 as u32));
					v294 = bic_r(v10, v293);
					v296 = bsl_r(v294, v289, bsl_r(v293, v290, v287));
					v298 = lo::<2, 4>(shr64(v285, (32u64 as u32) % 64));
					v299 = { let v = words2(v298); let l = words2(splat(v286 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
					v301 = bsl_r(v294, v298, bsl_r(v293, v299, v288));
					v303 = shl64(cat_w(v301, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
					v305 = orr_r(v303, cat_w(v296, R([vdupq_n_u32(0); 2])));
					v307 = cge_r(v281, splat(v286 as u32));
					v309 = bsl_w(v307, add64(v285, v305), v285);
					v310 = v286.wrapping_shl(1u32 as u32);
					if ((v310 < 8u32)) {
						(v285, v286, v287, v288) = (v309, v310, v296, v301);
						continue 'l36;
					} else {
						'b41: {
							v315 = ceq_r(v281, splat(7u32 as u32));
							v316 = any(&v315);
							if v316 {
								v318 = mul_r(splat(2u32 as u32), v282);
								v321 = add64(splat64(v44 as u64), mul64(cat_w(v318, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								{ let i = words2(v318); stj_u32(v315, (lo::<2, 4>(v309)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v324 = add_r(v318, splat(1u32 as u32));
								v327 = add64(splat64(v44 as u64), mul64(cat_w(v324, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								{ let i = words2(v324); stj_u32(v315, (lo::<2, 4>(shr64(v309, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b45: {
							if ((0u32 < v283)) {
								(v336, v337, v338, v339) = (0u32, v239, splat64(0u64 as u64), 0u64);
								'l44: loop {
									v340 = 2u32.wrapping_mul(v336);
									v345 = (((v44.wrapping_add((((v340.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v347 = ((v345 as u64)).wrapping_shl(32u64 as u32);
									v351 = (((v44.wrapping_add((((v340 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v353 = (v347 | ((v351 as u64)));
									v355 = clt_r(splat(v336 as u32), v282);
									v356 = bic_r(v10, v355);
									v358 = bsl_w(v356, splat64(0u64 as u64), bsl_w(v355, splat64(v353 as u64), v337));
									v359 = add64(v338, v358);
									v360 = v339.wrapping_add(v353);
									v361 = v336.wrapping_add(1u32);
									if ((v361 < v283)) {
										(v336, v337, v338, v339) = (v361, v358, v359, v360);
										continue 'l44;
									} else {
										(v364, v365, v366) = (v359, v360, v358);
										break 'b45;
									}
								}
							} else {
								(v364, v365, v366) = (splat64(0u64 as u64), 0u64, v239);
								break 'b45;
							}
						}
						'b50: {
							v368 = fla(cx.fp as u64 + 73216, 16);
							{ let i = words2(iota(0)); stjf_u64(sub64(add64(v364, v309), v278), |j| (((cx.fp as u64 + 73216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v372 = fla(cx.fp as u64 + 73224, 16);
							{ let i = words2(iota(0)); stjf_u64(splat64(v365 as u64), |j| (((cx.fp as u64 + 73224)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v374 = fla(cx.fp as u64 + 73728, 16);
							cpy(at((cx.fp as u64 + 73728), iota(0), 16), at((cx.fp as u64 + 73216), iota(0), 16), &v10, 16);
							v376 = fla(cx.fp as u64 + 69376, 16);
							cpy(at((cx.fp as u64 + 69376), iota(0), 16), at((cx.fp as u64 + 73728), iota(0), 16), &v10, 16);
							cpy(at((cx.fp as u64 + 68864), iota(0), 16), at((cx.fp as u64 + 69376), iota(0), 16), &v10, 16);
							if v249 {
								v384 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v385 = fla(cx.fp as u64 + 62984, 104);
								v386 = ld_u32(((cx.fp as u64 + 62984)) as *const u8, iota(0), 104);
								v390 = add64(v384, cat_w(add_r(v386, mul_r(splat(8u32 as u32), v243)), R([vdupq_n_u32(0); 2])));
								v391 = ld_u64(((cx.fp as u64 + 68864)) as *const u8, iota(0), 16);
								sta_u64(v390, v248, add64(splat64(v240 as u64), v391));
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v396 = fla(cx.fp as u64 + 68872, 16);
						v397 = ld_u64(((cx.fp as u64 + 68872)) as *const u8, iota(0), 16);
						v398 = (((cx.fp as u64 + 68872).wrapping_add(first(&v10) as u64 * 16)) as *const u64).read_unaligned();
						v399 = v240.wrapping_add(v398);
						v400 = v235.wrapping_add(v92);
						if ((v400 < 64u32)) {
							(v235, v236, v237, v238, v239, v240) = (v400, v279, v296, v301, v366, v399);
							continue 'l32;
						} else {
							if v122 {
								v405 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v406 = fla(cx.fp as u64 + 62988, 104);
								v407 = ld_u32(((cx.fp as u64 + 62988)) as *const u8, iota(0), 104);
								sta_u64(add64(v405, cat_w(add_r(v407, splat(8u32.wrapping_mul(v119) as u32)), R([vdupq_n_u32(0); 2]))), v121, splat64(v399 as u64));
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

/// `consolidate_seal_items`'s chunk of every lane.
pub(super) unsafe fn i36dc0a4056ada563(cx: Cx) {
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
	i01360a85fe78f6f1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_place_items_n`, called.
pub(super) unsafe fn i36e66592074a9474(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `order_rank_items_n`, called.
pub(super) unsafe fn i37034e95d10a751b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 7424, 144);
	v7 = fla(cx.fp as u64 + 12032, 144);
	i5f79f815a7db2ca9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v9 = fla(cx.fp as u64 + 31744, 144);
	cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
	cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
	v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
	v15 = fla(cx.fp as u64 + 7560, 144);
	v16 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
	v17 = v16;
	v18 = bic_r(v0, v17);
	v19 = fla(cx.fp as u64 + 7532, 144);
	v20 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
	return bsl_r(v18, v20, splat(0u32 as u32));
}

/// `wave_head_claim_inner`, called.
pub(super) unsafe fn i3761b83c1c3d15e1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v17: R<2>;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v132: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: R<4>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v205: R<4>;
	let mut v209: u64;
	let mut v213: u32;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v245: u64;
	let mut v246: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v300: u64;
	let mut v303: R<2>;
	let mut v305: R<4>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v311: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v317: u32;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v330: R<2>;
	let mut v291: R<2>;
	let mut v336: u64;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v345: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v456: u32;
	let mut v460: R<2>;
	let mut v355: R<2>;
	let mut v356: R<4>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v366: R<4>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v376: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v453: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v454: R<2>;
	let mut v408: R<4>;
	let mut v410: R<4>;
	let mut v412: R<4>;
	let mut v413: R<4>;
	let mut v414: R<2>;
	let mut v419: R<2>;
	let mut v420: R<4>;
	let mut v422: R<2>;
	let mut v424: R<4>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	v17 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 2]);
	v61 = false;
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64 + 7936);
	v76 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64 + 50176);
	{ let f = [(v78 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v76 as u64) as *mut u8, 176); }
	{ let f = [(v76 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v75 as u64) as *mut u8, 176); }
	v81 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v103 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v108 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v103, splat(v108 as u32));
			v110 = v109;
			v111 = bic_r(v17, v110);
			v112 = any(&v111);
			if v112 {
				'b8: {
					v115 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v116 = (v115 != 0u32);
					if v116 {
						v131 = splat(if v116 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v127 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v129 = bsl_r(v111, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
						v131 = v129;
						break 'b8;
					}
				}
				v132 = bsl_r(v111, v131, v109);
				v119 = v132;
				break 'b7;
			} else {
				v119 = v109;
				break 'b7;
			}
		}
		v120 = v119;
		v121 = and_r(v17, v120);
		v122 = bic_r(v17, v121);
		v123 = any(&v122);
		if v123 {
			v135 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v135);
			v138 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v138);
			v141 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v141);
			v144 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v144);
			v147 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v148 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v147);
			v150 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v151 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v150);
			v152 = v148.wrapping_add(324u64);
			v153 = (((v152 as u64)) as *const u32).read_unaligned();
			v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v103), splat(3u32 as u32))));
			v160 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v122, v157), 1);
			v163 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v164 = and_r(v122, v163);
			v165 = orr_r(v121, v164);
			v166 = bic_r(v122, v165);
			v167 = any(&v166);
			if v167 {
				'b15: {
					v170 = (((v92 as u64)) as *const u32).read_unaligned();
					v172 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v173 = i8adcce25ad4c0949(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170);
					v174 = (((v152 as u64)) as *const u32).read_unaligned();
					v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v103), splat(0u32 as u32))));
					v181 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v178), 1);
					v182 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), v181, splat(v170 as u32));
					v184 = (((v151.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v185 = v184.wrapping_sub(1u32);
					v186 = fla(cx.fp as u64 + 22784, 48);
					v188 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v189 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v188);
					v191 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v191);
					v193 = fla(cx.fp as u64 + 24320, 48);
					v195 = splat(if ((v189 == v189)) { u32::MAX } else { 0 });
					v196 = bic_r(v166, v195);
					v198 = splat(if ((v192 == v192)) { u32::MAX } else { 0 });
					v199 = bic_r(v166, v198);
					v200 = orr_r(v196, v199);
					v201 = any(&v200);
					if v201 {
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, splat64(v189 as u64), splat64(v192 as u64), 5u32, v172, 2u32);
						v205 = fla(cx.fp as u64 + 36352, 48);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 36352), iota(0), 48), &v166, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, v189, v192, 5u32, v172, 2u32);
						v209 = (cx.fp as u64 + 36352);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v209 as u64); 8], &v166, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v166, 48);
				v213 = (((v152 as u64)) as *const u32).read_unaligned();
				v217 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v213 as u32), v103), splat(2u32 as u32))));
				v220 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v217), 1);
				v221 = v220;
				v222 = if3f7b09633e15388(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170);
				v223 = cne_r(v222, splat(4294967295u32 as u32));
				v224 = i26a8746136a4c5f0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170, v172);
				v225 = i6de5c23e16c9d2f9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v224);
				v226 = and_r(v225, splat(v185 as u32));
				(v228, v229, v230, v231, v232, v233) = (v166, splat(0u32 as u32), v226, splat(v47 as u32), splat(if false { u32::MAX } else { 0 }), v49);
				'l16: loop {
					'b21: {
						v234 = any(&v228);
						if v234 {
							v240 = cle_r(v229, splat(v185 as u32));
							v241 = and_r(v228, v240);
							v242 = any(&v241);
							if v242 {
								'b26: {
									v245 = v151.wrapping_add(384u64);
									v246 = mul_r(splat(16u32 as u32), v230);
									v248 = add64(splat64(v245 as u64), cat_w(v246, R([vdupq_n_u32(0); 2])));
									v249 = { let a = at(0u64.wrapping_add((v245 as u64)), v246, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v241); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v250 = bsl_r(v241, v249, v231);
									v252 = ceq_r(v250, splat(0u32 as u32));
									v253 = and_r(v241, v252);
									v254 = any(&v253);
									if v254 {
										v258 = { let a = at(0u64.wrapping_add((v245 as u64)), v246, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v103, splat(1u32 as u32))); let b = bits(&v253); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
										v259 = bsl_r(v253, v258, v250);
										v262 = v259;
										break 'b26;
									} else {
										v262 = v250;
										break 'b26;
									}
								}
								'b32: {
									v264 = ceq_r(v262, splat(0u32 as u32));
									v265 = and_r(v241, v264);
									v266 = bsl_r(v265, splat(if true { u32::MAX } else { 0 }), v232);
									v267 = orr_r(v233, v265);
									v268 = bic_r(v241, v267);
									v269 = bic_r(v268, v165);
									v270 = any(&v269);
									if v270 {
										v273 = i2c81e82d8d62f7b6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v269, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v224, sub_r(v262, splat(1u32 as u32)), v170, v172);
										v274 = v273;
										v275 = and_r(v269, v274);
										v276 = orr_r(v267, v275);
										v277 = bic_r(v269, v276);
										v278 = bic_r(v277, v165);
										v281 = bsl_r(v278, and_r(add_r(v230, splat(1u32 as u32)), splat(v185 as u32)), v230);
										(v284, v285) = (v276, v281);
										break 'b32;
									} else {
										(v284, v285) = (v267, v230);
										break 'b32;
									}
								}
								v286 = bic_r(v241, v284);
								v287 = bic_r(v286, v165);
								v288 = any(&v287);
								if v288 {
									v291 = bsl_r(v287, add_r(v229, splat(1u32 as u32)), v229);
									(v228, v229, v230, v231, v232, v233) = (v287, v291, v285, v250, v266, v284);
									continue 'l16;
								} else {
									(v236, v237) = (v285, v266);
									break 'b21;
								}
							} else {
								(v236, v237) = (v230, v232);
								break 'b21;
							}
						} else {
							(v236, v237) = (v230, v232);
							break 'b21;
						}
					}
					if v167 {
						'b31: {
							v294 = v223;
							v295 = and_r(v166, v294);
							v296 = bic_r(v166, v294);
							v297 = any(&v295);
							if v297 {
								v300 = v151.wrapping_add(384u64);
								v303 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v236), splat(1u32 as u32)));
								v305 = add64(splat64(v300 as u64), cat_w(v303, R([vdupq_n_u32(0); 2])));
								{ let a = at(0u64.wrapping_add((v300 as u64)), v303, 1); let xs = words2(v221); let ys = [0; 8]; let b = bits(&v295); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v310 = v237;
								break 'b31;
							} else {
								v310 = splat(if v61 { u32::MAX } else { 0 });
								break 'b31;
							}
						}
						'b39: {
							v311 = any(&v296);
							if v311 {
								'b40: {
									v313 = and_r(v224, splat(2147483647u32 as u32));
									v315 = add_r(splat(v172.wrapping_mul(8u32) as u32), v313);
									v317 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v320 = add_r(add_r(splat(v317 as u32), mul_r(splat(128u32 as u32), v315)), splat(8u32 as u32));
									v323 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v296, v320), 1);
									v324 = cne_r(v323, splat(0u32 as u32));
									v325 = v324;
									v326 = and_r(v296, v325);
									v327 = any(&v326);
									if v327 {
										v336 = v151.wrapping_add(384u64);
										v339 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v236), splat(2u32 as u32)));
										v341 = add64(splat64(v336 as u64), cat_w(v339, R([vdupq_n_u32(0); 2])));
										v342 = i429e708e847049f2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v326, splat64(v75 as u64), splat64(v136 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103);
										{ let a = at(0u64.wrapping_add((v336 as u64)), v339, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v342)))); let ys = [0; 8]; let b = bits(&v326); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v349 = ceq_r(v237, R([vdupq_n_u32(0); 2]));
								v350 = and_r(v296, v349);
								v351 = bic_r(v296, v349);
								v352 = bsl_r(v350, splat(if false { u32::MAX } else { 0 }), v310);
								v353 = any(&v351);
								if v353 {
									'b49: {
										v355 = and_r(v351, v325);
										v356 = fla(cx.fp as u64 + 22816, 48);
										v357 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
										v360 = and_r(v324, cne_r(v357, splat(0u32 as u32)));
										v361 = and_r(v351, v360);
										v362 = bic_r(v351, v360);
										v363 = any(&v361);
										if v363 {
											'b50: {
												v366 = fla(cx.fp as u64 + 27904, 128);
												v367 = i74dde5de936c3467(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v361, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v366);
												v368 = i63b390bc930ac791(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v361, splat64(v75 as u64), splat64(v145 as u64), v186, v313, v366, v367);
												v369 = cne_r(v173, splat(4294967295u32 as u32));
												v370 = v369;
												v371 = and_r(v361, v370);
												v372 = any(&v371);
												if v372 {
													v378 = ie42ce7ca13515f50(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v371, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v173);
													v380 = bsl_r(v371, cne_r(v378, splat(4294967295u32 as u32)), v369);
													v383 = v380;
													break 'b50;
												} else {
													v383 = v369;
													break 'b50;
												}
											}
											v385 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v221.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v386 = and_r(v361, v385);
											v387 = bic_r(v361, v385);
											v388 = ceq_r(v368, splat(0u32 as u32));
											v390 = bsl_r(v386, and_r(v388, v383), v352);
											v391 = any(&v387);
											if v391 {
												v393 = v388;
												v394 = and_r(v387, v393);
												v395 = bic_r(v387, v393);
												v397 = bsl_r(v394, ceq_r(v383, R([vdupq_n_u32(0); 2])), v390);
												v398 = any(&v395);
												if v398 {
													'b62: {
														v402 = ceq_r(and_r(v368, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v403 = v402;
														v404 = and_r(v395, v403);
														v405 = any(&v404);
														if v405 {
															v408 = fla(cx.fp as u64 + 33280, 176);
															cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v75 as u64); 8], &v404, 176);
															v410 = fla(cx.fp as u64 + 38912, 48);
															cpy(at((cx.fp as u64 + 38912), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v404, 48);
															v412 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
															v413 = fla(cx.fp as u64 + 38936, 48);
															v414 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
															v419 = lda_u32(add64(v412, mul64(cat_w(add_r(v414, v313), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v404);
															v420 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v404, v408, v419);
															v422 = sub_r(and_r(v368, splat(268435455u32 as u32)), splat(1u32 as u32));
															v424 = lda_u64(add64(v420, splat64(600u64 as u64)), v404);
															v430 = lda_u32(add64(v420, add64(v424, cat_w(mul_r(splat(4u32 as u32), v422), R([vdupq_n_u32(0); 2])))), v404);
															v432 = bsl_r(v404, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v430.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v402);
															v435 = v432;
															break 'b62;
														} else {
															v435 = v402;
															break 'b62;
														}
													}
													v436 = bsl_r(v395, v435, v397);
													v375 = v436;
													break 'b49;
												} else {
													v375 = v397;
													break 'b49;
												}
											} else {
												v375 = v390;
												break 'b49;
											}
										} else {
											v375 = v352;
											break 'b49;
										}
									}
									v376 = any(&v362);
									if v376 {
										'b59: {
											v438 = ceq_r(v173, splat(4294967295u32 as u32));
											v439 = v438;
											v440 = bic_r(v362, v439);
											v441 = any(&v440);
											if v441 {
												v444 = ie42ce7ca13515f50(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v440, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v173);
												v445 = cne_r(v444, splat(4294967295u32 as u32));
												v446 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v221.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v447 = and_r(v445, splat(1));
												v450 = bsl_r(v440, ceq_r(v447, and_r(v446, splat(1))), v438);
												v453 = v450;
												break 'b59;
											} else {
												v453 = v438;
												break 'b59;
											}
										}
										v454 = bsl_r(v362, v453, v375);
										v330 = v454;
										break 'b39;
									} else {
										v330 = v375;
										break 'b39;
									}
								} else {
									v330 = v352;
									break 'b39;
								}
							} else {
								v330 = v310;
								break 'b39;
							}
						}
						v332 = ceq_r(v330, R([vdupq_n_u32(0); 2]));
						v333 = and_r(v166, v332);
						v334 = any(&v333);
						if v334 {
							v456 = (((v152 as u64)) as *const u32).read_unaligned();
							v460 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v456 as u32), v103), splat(3u32 as u32))));
							{ let i = words2(v460); stj_u32(v333, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	}
}

/// `probe_none`, called.
pub(super) unsafe fn i376f0db9a124ab23(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	v3 = k;
	v9 = fla(cx.fp as u64 + 5888, 352);
	cpy(at((cx.fp as u64 + 5888), iota(0), 352), l64(a0), &v3, 176);
	v11 = fla(cx.fp as u64 + 6192, 352);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 6196, 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 6200, 352);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6188, 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6204, 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 6208, 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 6212, 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6216, 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 6220, 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6220)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 6224, 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6224)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 6232, 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6232)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6064, 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6064)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 6184, 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 6152, 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 6160, 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 6168, 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6176, 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 17408, 352);
	cpy(at((cx.fp as u64 + 17408), iota(0), 352), at((cx.fp as u64 + 5888), iota(0), 352), &v3, 352);
	return ;
}

/// `clif_t_hop`, called.
pub(super) unsafe fn i37fe3bb7b703ff8c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v45: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a3, a4);
			v26 = add_r(a3, splat(1u32 as u32));
			v28 = clt_r(v25, v26);
			v29 = bic_r(v0, v28);
			v30 = bsl_r(v29, v25, v26);
			v35 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v37 = clt_r(v30, v35);
			v38 = bic_r(v0, v37);
			v39 = bsl_r(v38, v35, v30);
			v41 = clt_r(v39, v26);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, v39, v26);
			v47 = v43;
			break 'b3;
		} else {
			v45 = i1ffcb449ebb69a85(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `rl_head`, called.
pub(super) unsafe fn i3808afbac743e7f1(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v34), 1);
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
							v47 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v44), 1);
							v29 = v47;
							break 'b6;
						} else {
							v52 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
							v55 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v52), 1);
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v18), 1);
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `enc_b`, called.
pub(super) unsafe fn i386b03cd7dd5bbbd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: bool) -> R<4> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: u32;
	let mut v12: bool;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v21: R<4>;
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
			v18 = i633864f5fb7e4f15(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, v10.wrapping_add(a2), 0u32);
			v21 = v18;
			break 'b6;
		} else {
			v21 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	return v21;
}

/// `probe_of`, called.
pub(super) unsafe fn i388a69717b2c65e4(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 6400, 352);
	v7 = (cx.fp as u64 + 17664);
	i80c3f1e936a85965(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
	v9 = (cx.fp as u64 + 57856);
	{ let f = [(v9 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v7 as u64) as *mut u8, 352); }
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), [(v7 as u64); 8], &v0, 352);
	v12 = fla(cx.fp as u64 + 6700, 352);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64 + 6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 6680, 352);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64 + 6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6664, 352);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 29184, 352);
	cpy(at((cx.fp as u64 + 29184), iota(0), 352), at((cx.fp as u64 + 6400), iota(0), 352), &v0, 352);
	return ;
}

/// `wv_outputs`, called.
pub(super) unsafe fn i38a3da899a6d48ff(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: R<2>, a10: u32, a11: R<4>, a12: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: u32;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: u64;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: R<4>;
	let mut v184: R<4>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v218: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v219: R<2>;
	let mut v274: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v239: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v276: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v302: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v324: R<2>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v36 = (l64(a0)[first(&v5)] as u64);
		v38 = eq64(a0, splat64(v36 as u64));
		v39 = bic_r(v5, v38);
		v40 = (l64(a1)[first(&v5)] as u64);
		v42 = eq64(a1, splat64(v40 as u64));
		v43 = bic_r(v5, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a2)[first(&v5)] as u64);
		v47 = eq64(a2, splat64(v45 as u64));
		v48 = bic_r(v5, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a3)[first(&v5)] as u64);
		v52 = eq64(a3, splat64(v50 as u64));
		v53 = bic_r(v5, v52);
		v54 = orr_r(v49, v53);
		v55 = (l64(a4)[first(&v5)] as u64);
		v57 = eq64(a4, splat64(v55 as u64));
		v58 = bic_r(v5, v57);
		v59 = orr_r(v54, v58);
		v60 = (l64(a5)[first(&v5)] as u64);
		v62 = eq64(a5, splat64(v60 as u64));
		v63 = bic_r(v5, v62);
		v64 = orr_r(v59, v63);
		v65 = (l64(a6)[first(&v5)] as u64);
		v67 = eq64(a6, splat64(v65 as u64));
		v68 = bic_r(v5, v67);
		v69 = orr_r(v64, v68);
		v70 = (l64(a7)[first(&v5)] as u64);
		v72 = eq64(a7, splat64(v70 as u64));
		v73 = bic_r(v5, v72);
		v74 = orr_r(v69, v73);
		v75 = (l64(a11)[first(&v5)] as u64);
		v77 = eq64(a11, splat64(v75 as u64));
		v78 = bic_r(v5, v77);
		v79 = orr_r(v74, v78);
		v80 = any(&v79);
		if v80 {
			'b8: {
				v84 = lda_u32(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 2]))), v5);
				v85 = ceq_r(v84, splat(6u32 as u32));
				v88 = orr_r(v85, ceq_r(v84, splat(8u32 as u32)));
				v89 = and_r(v5, v88);
				v90 = any(&v89);
				if v90 {
					v97 = ne64(a11, splat64(0u64 as u64));
					v98 = and_r(v89, v97);
					v99 = any(&v98);
					if v99 {
						id224f8a7cf1374fe(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						(v102, v103) = (v89, 1u32);
						break 'b8;
					} else {
						(v102, v103) = (v89, 1u32);
						break 'b8;
					}
				} else {
					(v102, v103) = (v19, v20);
					break 'b8;
				}
			}
			v104 = bic_r(v5, v102);
			v105 = any(&v104);
			if v105 {
				'b13: {
					v110 = add64(a7, splat64(324u64 as u64));
					v111 = lda_u32(v110, v104);
					v118 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v111, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v104);
					v119 = i99fc047ee9f0c104(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v104, a1, v118);
					v121 = cne_r(v119, splat(0u32 as u32));
					v122 = and_r(v104, v121);
					v123 = any(&v122);
					if v123 {
						v126 = fla(cx.fp as u64 + 39936, 256);
						cpy(at((cx.fp as u64 + 39936), iota(0), 256), l64(a0), &v122, 176);
						v128 = fla(cx.fp as u64 + 40112, 256);
						{ let i = words2(iota(0)); stj_u64(v122, a1, |j| (((cx.fp as u64 + 40112)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						v130 = fla(cx.fp as u64 + 40120, 256);
						{ let i = words2(iota(0)); stj_u64(v122, a4, |j| (((cx.fp as u64 + 40120)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						v132 = fla(cx.fp as u64 + 40128, 256);
						{ let i = words2(iota(0)); stj_u64(v122, a7, |j| (((cx.fp as u64 + 40128)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						v134 = fla(cx.fp as u64 + 40136, 256);
						{ let i = words2(iota(0)); stj_u32(v122, a8, |j| (((cx.fp as u64 + 40136)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						cpy(at((cx.fp as u64 + 39936).wrapping_add(208u64), iota(0), 256), l64(a6), &v122, 48);
						v138 = fla(cx.fp as u64 + 48128, 256);
						cpy(at((cx.fp as u64 + 48128), iota(0), 256), at((cx.fp as u64 + 39936), iota(0), 256), &v122, 256);
						v140 = fla(cx.fp as u64 + 9984, 256);
						cpy(at((cx.fp as u64 + 9984), iota(0), 256), at((cx.fp as u64 + 48128), iota(0), 256), &v122, 256);
						v142 = ib834b41a66852ade(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v122, v140, a5, a9, a11, a12);
						v143 = bsl_r(v122, v142, splat(v103 as u32));
						v144 = orr_r(v102, v122);
						(v147, v148) = (v144, v143);
						break 'b13;
					} else {
						(v147, v148) = (v102, splat(v103 as u32));
						break 'b13;
					}
				}
				v149 = bic_r(v104, v147);
				v150 = any(&v149);
				if v150 {
					'b18: {
						v152 = lda_u32(v110, v149);
						v159 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v152, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v149);
						v160 = fla(cx.fp as u64 + 18432, 168);
						v161 = fla(cx.fp as u64 + 23808, 168);
						v162 = (l64(a0)[first(&v149)] as u64);
						v164 = eq64(a0, splat64(v162 as u64));
						v165 = bic_r(v149, v164);
						v166 = (l64(a2)[first(&v149)] as u64);
						v168 = eq64(a2, splat64(v166 as u64));
						v169 = bic_r(v149, v168);
						v170 = orr_r(v165, v169);
						v171 = (l64(a3)[first(&v149)] as u64);
						v173 = eq64(a3, splat64(v171 as u64));
						v174 = bic_r(v149, v173);
						v175 = orr_r(v170, v174);
						v176 = any(&v175);
						if v176 {
							i54f397e69fb4c523(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, a0, a2, v159, a3);
							v180 = fla(cx.fp as u64 + 43520, 168);
							cpy(at((cx.fp as u64 + 23808), iota(0), 168), at((cx.fp as u64 + 43520), iota(0), 168), &v149, 168);
							break 'b18;
						} else {
							i85579f9cc6cc950d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v162, v166, v159, v171);
							v184 = fla(cx.fp as u64 + 43520, 168);
							cpy(at((cx.fp as u64 + 23808), iota(0), 168), at((cx.fp as u64 + 43520), iota(0), 168), &v149, 168);
							break 'b18;
						}
					}
					'b21: {
						cpy(at((cx.fp as u64 + 18432), iota(0), 168), at((cx.fp as u64 + 23808), iota(0), 168), &v149, 168);
						v194 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v159), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v149);
						v195 = v194;
						if ((a10 == 1u32)) {
							break 'b21;
						} else {
							if ((a10 == 2u32)) {
								break 'b21;
							} else {
								if v150 {
									'b35: {
										if ((a10 == 3u32)) {
											v257 = if6084478dac39790(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, a1, v160, v195, a7, a8, a9);
											v258 = lo::<2, 4>(v257);
											v260 = lo::<2, 4>(shr64(v257, (32u64 as u32) % 64));
											v261 = i474f55b45d2f2da8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v160, v260, v258);
											(v270, v271, v272, v273) = (v149, v261, splat(if false { u32::MAX } else { 0 }), v19);
											'l34: loop {
												'b47: {
													v274 = any(&v270);
													if v274 {
														v279 = cne_r(v271, splat(4294967295u32 as u32));
														v280 = and_r(v270, v279);
														v281 = any(&v280);
														if v281 {
															v284 = id3c68f6afd0e8873(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v280, a1, v160, v195, a7, a8, a9, v271);
															v285 = v284;
															v286 = and_r(v280, v285);
															v287 = bsl_r(v286, splat(if true { u32::MAX } else { 0 }), v272);
															v288 = orr_r(v273, v286);
															v289 = bic_r(v280, v288);
															v290 = bic_r(v289, v147);
															v291 = any(&v290);
															if v291 {
																v294 = i5a01959cdf22360c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v290, v160, v260, v258, v271);
																v295 = bsl_r(v290, v294, v271);
																(v270, v271, v272, v273) = (v290, v295, v287, v288);
																continue 'l34;
															} else {
																v276 = v287;
																break 'b47;
															}
														} else {
															v276 = v272;
															break 'b47;
														}
													} else {
														v276 = v272;
														break 'b47;
													}
												}
												if v150 {
													v298 = and_r(v276, splat(1));
													v302 = lda_u32(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v149);
													v308 = cne_r(v298, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v302.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
													v309 = bic_r(v149, v308);
													v310 = bsl_r(v309, splat(0u32 as u32), splat(1u32 as u32));
													v268 = v310;
													break 'b35;
												} else {
													v268 = splat(0u32 as u32);
													break 'b35;
												}
											}
										} else {
											v263 = ic0c7d57b7b5fbf5f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, a1, v160, v195, a7, a8, a9);
											v264 = v263;
											v265 = bic_r(v149, v264);
											v266 = bsl_r(v265, splat(0u32 as u32), splat(1u32 as u32));
											v268 = v266;
											break 'b35;
										}
									}
									if v150 {
										'b57: {
											v313 = ceq_r(v268, splat(1u32 as u32));
											v316 = and_r(v313, ne64(a11, splat64(0u64 as u64)));
											v317 = and_r(v149, v316);
											v318 = any(&v317);
											if v318 {
												id224f8a7cf1374fe(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v317, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
												break 'b57;
											} else {
												break 'b57;
											}
										}
										v324 = bsl_r(v149, v268, v148);
										v94 = v324;
										break 'b5;
									} else {
										v94 = v148;
										break 'b5;
									}
								} else {
									v94 = v148;
									break 'b5;
								}
							}
						}
					}
					v201 = lda_u32(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v149);
					v202 = if6084478dac39790(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, a1, v160, v195, a7, a8, a9);
					v203 = lo::<2, 4>(v202);
					v205 = lo::<2, 4>(shr64(v202, (32u64 as u32) % 64));
					v206 = i474f55b45d2f2da8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v160, v205, v203);
					(v213, v214, v215) = (v149, v206, splat(0u32 as u32));
					'l24: loop {
						'b33: {
							v216 = any(&v213);
							if v216 {
								v222 = cne_r(v214, splat(4294967295u32 as u32));
								v223 = and_r(v213, v222);
								v224 = any(&v223);
								if v224 {
									'b44: {
										v227 = id3c68f6afd0e8873(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v223, a1, v160, v195, a7, a8, a9, v214);
										v228 = v227;
										v229 = and_r(v223, v228);
										v230 = any(&v229);
										if v230 {
											'b50: {
												v234 = ne64(a11, splat64(0u64 as u64));
												v235 = and_r(v229, v234);
												v236 = any(&v235);
												if v236 {
													id224f8a7cf1374fe(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v235, a7, a8, a11, add_r(a12, v215), splat((1i64 as i32) as u32), v201, v214);
													break 'b50;
												} else {
													break 'b50;
												}
											}
											v248 = bsl_r(v229, add_r(v215, splat(1u32 as u32)), v215);
											v239 = v248;
											break 'b44;
										} else {
											v239 = v215;
											break 'b44;
										}
									}
									v240 = bic_r(v223, v147);
									v241 = any(&v240);
									if v241 {
										v250 = i5a01959cdf22360c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v240, v160, v205, v203, v214);
										v251 = bsl_r(v240, v250, v214);
										(v213, v214, v215) = (v240, v251, v239);
										continue 'l24;
									} else {
										v218 = v239;
										break 'b33;
									}
								} else {
									v218 = v215;
									break 'b33;
								}
							} else {
								v218 = v215;
								break 'b33;
							}
						}
						v219 = bsl_r(v149, v218, v148);
						v94 = v219;
						break 'b5;
					}
				} else {
					v94 = v148;
					break 'b5;
				}
			} else {
				v94 = splat(v103 as u32);
				break 'b5;
			}
		} else {
			v92 = idc6d25c7b57971ef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v36, v40, v45, v50, v55, v60, v65, v70, a8, a9, a10, v75, a12);
			v94 = v92;
			break 'b5;
		}
	}
	return v94;
}

/// `consolidate_pscan_items_n`, called.
pub(super) unsafe fn i38a5450e6f5e9743(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v12 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
	v36 = (((v16 as u64)) as *const u32).read_unaligned();
	v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v36);
	v38 = fla(cx.fp as u64 + 25600, 64);
	cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
	v40 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
	v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v2);
	v44 = cne_r(v42, splat(0u32 as u32));
	v45 = bic_r(v2, v44);
	return bsl_r(v45, splat(1u32 as u32), splat(0u32 as u32));
}


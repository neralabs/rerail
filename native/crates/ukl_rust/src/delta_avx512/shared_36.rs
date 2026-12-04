//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5daa6f600b46d86c(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v51: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v90: u32;
	let mut v91: R<1>;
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
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: u64;
	let mut v129: u32;
	let mut v130: bool;
	let mut v144: R<1>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v145: bool;
	let mut v153: R<1>;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v161: u32;
	let mut v155: i32;
	let mut v157: R<1>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: u64;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v235: u32;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: u32;
	let mut v285: R<2>;
	let mut v286: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v307: R<1>;
	let mut v309: R<2>;
	let mut v310: u32;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v318: R<1>;
	let mut v321: R<2>;
	let mut v324: R<1>;
	let mut v327: R<2>;
	let mut v336: u32;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: u64;
	let mut v364: R<2>;
	let mut v365: u64;
	let mut v366: R<2>;
	let mut v340: u32;
	let mut v345: u32;
	let mut v347: u64;
	let mut v351: u32;
	let mut v353: u64;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v361: u32;
	let mut v368: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: u64;
	let mut v399: u64;
	let mut v400: u32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<1>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v43 = (cx.tg as u64 + 272);
		v44 = 0u32;
		v51 = 0u64;
		v56 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v62 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v66 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v62 >= v66)) {
				return;
			} else {
				v71 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v76 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v71 >= v76)) {
					return;
				} else {
					v80 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v85 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v96 = (cx.fp as u64 + 71168);
	{ let f = [(v96 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v90);
	if ((v99 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v103 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v99);
			v107 = v11.wrapping_add((((v99.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v110 = v12.wrapping_add(((v99.wrapping_mul(v58) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = v14.wrapping_add(v116);
			v118 = v15.wrapping_add(v116);
			v119 = v90.wrapping_sub(v103);
			v121 = ceq_r(v91, splat(0u32 as u32));
			v122 = any(&v121);
			if v122 {
				'b17: {
					v124 = v42.wrapping_add(0u64);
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
						v155 = (words1(and_r(v153, splat(1)))[first(&v121)] as i32);
						v157 = bsl_r(v121, splat(if ((v155 != 0)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v144 = v157;
						break 'b17;
					}
				}
				'b27: {
					v145 = (words1(v144)[first(&v121)] != 0);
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
		v135 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v136 = (v135 != 0u32);
		if v136 {
			return;
		} else {
			'b28: {
				v165 = fla(cx.fp as u64 + 29184, 208);
				v166 = fla(cx.fp as u64 + 35840, 208);
				i5021e769131be813(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, v107, v110, false);
				v168 = fla(cx.fp as u64 + 73728, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 73728), iota(0), 208), &v9, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v9, 208);
				v171 = fla(cx.fp as u64 + 42496, 64);
				v172 = v107.wrapping_add(4u64);
				v173 = (((v172 as u64)) as *const u32).read_unaligned();
				v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, v173);
				v175 = fla(cx.fp as u64 + 29388, 208);
				v176 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v177 = fla(cx.fp as u64 + 44544, 64);
				v179 = splat(if ((v174 == v174)) { u32::MAX } else { 0 });
				v180 = bic_r(v9, v179);
				v181 = any(&v180);
				if v181 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, splat64(v174 as u64), v176);
					v184 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v174, v176);
					v188 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v9, 64);
				v192 = (((v172 as u64)) as *const u32).read_unaligned();
				v193 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, v192);
				v194 = fla(cx.fp as u64 + 46848, 104);
				v196 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, v196);
				v198 = fla(cx.fp as u64 + 54272, 64);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v9, 64);
				v200 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v202 = lda_u32(add64(v200, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v203 = fla(cx.fp as u64 + 50176, 104);
				v205 = splat(if ((v197 == v197)) { u32::MAX } else { 0 });
				v206 = bic_r(v9, v205);
				v207 = (l64(v165)[first(&v9)] as u64);
				v209 = eq64(v165, splat64(v207 as u64));
				v210 = bic_r(v9, v209);
				v211 = orr_r(v206, v210);
				v212 = any(&v211);
				if v212 {
					iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, splat64(v197 as u64), v165, v202);
					v215 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v9, 104);
					break 'b31;
				} else {
					ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v197, v207, v202);
					v219 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v9, 104);
					break 'b31;
				}
			}
			cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v9, 104);
			v223 = fla(cx.fp as u64 + 54272, 208);
			cpy(at((cx.fp as u64 + 54272), iota(0), 208), at((cx.fp as u64 + 29184), iota(0), 208), &v9, 208);
			v225 = fla(cx.fp as u64 + 60928, 64);
			cpy(at((cx.fp as u64 + 60928), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v9, 64);
			v227 = fla(cx.fp as u64 + 62976, 104);
			cpy(at((cx.fp as u64 + 62976), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v9, 104);
			v229 = fla(cx.fp as u64 + 70656, 64);
			cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 60928), iota(0), 64), &v9, 64);
			v231 = ld_u64(((cx.fp as u64 + 70656)) as *const u8, iota(0), 64);
			v233 = lda_u32(add64(v231, splat64(0u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
			(v235, v236, v237, v238, v239, v240) = (0u32, splat64(v51 as u64), splat(v44 as u32), splat(v44 as u32), splat64(v51 as u64), 0u64);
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
						v258 = lda_u32(add64(v251, cat_w(add_r(v253, v254), R([vdupq_n_u32(0); 1]))), v248);
						v259 = i99f0f605f4342778(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v248, v223, v258);
						v260 = bsl_w(v248, v259, splat64(0u64 as u64));
						v261 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v262 = fla(cx.fp as u64 + 60968, 64);
						v263 = ld_u32(((cx.fp as u64 + 60968)) as *const u8, iota(0), 64);
						v267 = lda_u32(add64(v261, cat_w(add_r(v263, v254), R([vdupq_n_u32(0); 1]))), v248);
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
				v281 = and_r(v91, splat(15));
				v282 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-4))));
				v283 = v92.checked_div(16u32).unwrap_or(0);
				(v285, v286, v287, v288) = (v278, 1u32, v237, v238);
				'l36: loop {
					v289 = lo::<1, 2>(v285);
					v290 = { let v = words1(v289); let l = words1(splat(v286 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v291 = iota(cx.lid0 % 32);
					v293 = cge_r(v291, splat(v286 as u32));
					v294 = bic_r(v9, v293);
					v296 = bsl_r(v294, v289, bsl_r(v293, v290, v287));
					v298 = lo::<1, 2>(shr64(v285, (32u64 as u32) % 64));
					v299 = { let v = words1(v298); let l = words1(splat(v286 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v301 = bsl_r(v294, v298, bsl_r(v293, v299, v288));
					v303 = shl64(cat_w(v301, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
					v305 = orr_r(v303, cat_w(v296, R([vdupq_n_u32(0); 1])));
					v307 = cge_r(v281, splat(v286 as u32));
					v309 = bsl_w(v307, add64(v285, v305), v285);
					v310 = v286.wrapping_shl(1u32 as u32);
					if ((v310 < 16u32)) {
						(v285, v286, v287, v288) = (v309, v310, v296, v301);
						continue 'l36;
					} else {
						'b41: {
							v315 = ceq_r(v281, splat(15u32 as u32));
							v316 = any(&v315);
							if v316 {
								v318 = mul_r(splat(2u32 as u32), v282);
								v321 = add64(splat64(v43 as u64), mul64(cat_w(v318, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v318); stj_u32(v315, (lo::<1, 2>(v309)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v324 = add_r(v318, splat(1u32 as u32));
								v327 = add64(splat64(v43 as u64), mul64(cat_w(v324, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v324); stj_u32(v315, (lo::<1, 2>(shr64(v309, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
									v345 = (((v43.wrapping_add((((v340.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v347 = ((v345 as u64)).wrapping_shl(32u64 as u32);
									v351 = (((v43.wrapping_add((((v340 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v353 = (v347 | ((v351 as u64)));
									v355 = clt_r(splat(v336 as u32), v282);
									v356 = bic_r(v9, v355);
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
							{ let i = words1(iota(0)); stjf_u64(sub64(add64(v364, v309), v278), |j| (((cx.fp as u64 + 73216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v372 = fla(cx.fp as u64 + 73224, 16);
							{ let i = words1(iota(0)); stjf_u64(splat64(v365 as u64), |j| (((cx.fp as u64 + 73224)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v374 = fla(cx.fp as u64 + 73728, 16);
							cpy(at((cx.fp as u64 + 73728), iota(0), 16), at((cx.fp as u64 + 73216), iota(0), 16), &v9, 16);
							v376 = fla(cx.fp as u64 + 69376, 16);
							cpy(at((cx.fp as u64 + 69376), iota(0), 16), at((cx.fp as u64 + 73728), iota(0), 16), &v9, 16);
							cpy(at((cx.fp as u64 + 68864), iota(0), 16), at((cx.fp as u64 + 69376), iota(0), 16), &v9, 16);
							if v249 {
								v384 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v385 = fla(cx.fp as u64 + 62984, 104);
								v386 = ld_u32(((cx.fp as u64 + 62984)) as *const u8, iota(0), 104);
								v390 = add64(v384, cat_w(add_r(v386, mul_r(splat(8u32 as u32), v243)), R([vdupq_n_u32(0); 1])));
								v391 = ld_u64(((cx.fp as u64 + 68864)) as *const u8, iota(0), 16);
								sta_u64(v390, v248, add64(splat64(v240 as u64), v391));
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v396 = fla(cx.fp as u64 + 68872, 16);
						v397 = ld_u64(((cx.fp as u64 + 68872)) as *const u8, iota(0), 16);
						v398 = (((cx.fp as u64 + 68872).wrapping_add(first(&v9) as u64 * 16)) as *const u64).read_unaligned();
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
								sta_u64(add64(v405, cat_w(add_r(v407, splat(8u32.wrapping_mul(v119) as u32)), R([vdupq_n_u32(0); 1]))), v121, splat64(v399 as u64));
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

/// `kill_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dc9819e83dc0f9a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v110: R<1>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v85: R<1>;
	'b4: {
		v0 = k;
		v8 = 0u32;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = (l64(a1)[first(&v0)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = mul_r(a4, splat(16u32 as u32));
			v25 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v23); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v23);
			v27 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
			v32 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
			v34 = add_r(v25, sub_r(a5, v27));
			v37 = clt_r(sub_r(a3, v25), v23);
			v38 = bic_r(v0, v37);
			v40 = bsl_r(v38, add_r(v25, v23), a3);
			(v46, v47, v48, v49) = (v0, v25, splat(v8 as u32), v34);
			'l3: loop {
				v50 = any(&v46);
				if v50 {
					v53 = clt_r(v47, v40);
					v54 = and_r(v46, v53);
					v55 = any(&v54);
					if v55 {
						'b12: {
							v59 = ceq_r(v47, v27);
							v60 = and_r(v54, v59);
							v61 = bic_r(v54, v60);
							v62 = any(&v61);
							if v62 {
								v67 = clt_r(sub_r(v40, v47), a4);
								v68 = and_r(v61, v67);
								v69 = bic_r(v61, v67);
								v70 = bsl_r(v68, v40, v48);
								v72 = bsl_r(v69, add_r(v47, a4), v70);
								(v78, v79, v80) = (v61, v47, v72);
								'l11: loop {
									'b19: {
										v81 = any(&v78);
										if v81 {
											v88 = clt_r(v79, v80);
											v89 = and_r(v78, v88);
											v90 = any(&v89);
											if v90 {
												v94 = R(core::array::from_fn(|r| vshlq_u32(add_r(v79, v80).0[r], vdupq_n_s32(-1))));
												v99 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v94)), R([vdupq_n_u32(0); 1]))), v89);
												v100 = i13f6ae8fd782c2d7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v89, a0, v99, v32);
												v101 = v100;
												v102 = and_r(v89, v101);
												v103 = bic_r(v89, v101);
												v105 = bsl_r(v102, add_r(v94, splat(1u32 as u32)), v79);
												v106 = bsl_r(v103, v94, v80);
												(v78, v79, v80) = (v89, v105, v106);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v85 = bsl_r(v61, add_r(v49, sub_r(v79, v47)), v49);
									(v75, v76) = (v72, v85);
									break 'b12;
								}
							} else {
								(v75, v76) = (v48, v49);
								break 'b12;
							}
						}
						if v55 {
							v110 = bsl_r(v54, add_r(v47, a4), v47);
							(v46, v47, v48, v49) = (v54, v110, v75, v76);
							continue 'l3;
						} else {
							v44 = v76;
							break 'b4;
						}
					} else {
						v44 = v49;
						break 'b4;
					}
				} else {
					v44 = v49;
					break 'b4;
				}
			}
		} else {
			v42 = i12b8dff39e5770fb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, v16, a2, a3, a4, a5);
			v44 = v42;
			break 'b4;
		}
	}
	return v44;
}

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5de52b7c1046c10d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ic3ad4cab15aa2f66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_stats`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e056cf64e049325(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v17: i64;
	let mut v19: u64;
	let mut v23: i64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v35: i64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: u32;
	let mut v61: u64;
	let mut v65: u32;
	let mut v67: u64;
	let mut v71: i64;
	let mut v73: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v83: i64;
	let mut v85: u64;
	v0 = k;
	v14 = (cx.fp as u64 + 512);
	v17 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	(((v14 as u64)) as *mut i64).write_unaligned(v17);
	v19 = (cx.fp as u64 + 520);
	v23 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v19 as u64)) as *mut i64).write_unaligned(v23);
	v25 = (cx.fp as u64 + 552);
	v29 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v25 as u64)) as *mut u64).write_unaligned(v29);
	v31 = (cx.fp as u64 + 560);
	v35 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v31 as u64)) as *mut i64).write_unaligned(v35);
	v37 = (cx.fp as u64 + 568);
	v41 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v37 as u64)) as *mut u64).write_unaligned(v41);
	v43 = (cx.fp as u64 + 576);
	v47 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v43 as u64)) as *mut i64).write_unaligned(v47);
	v49 = (cx.fp as u64 + 584);
	v53 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v49 as u64)) as *mut u64).write_unaligned(v53);
	v55 = (cx.fp as u64 + 592);
	v59 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v55 as u64)) as *mut u32).write_unaligned(v59);
	v61 = (cx.fp as u64 + 596);
	v65 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v61 as u64)) as *mut u32).write_unaligned(v65);
	v67 = (cx.fp as u64 + 528);
	v71 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v67 as u64)) as *mut i64).write_unaligned(v71);
	v73 = (cx.fp as u64 + 536);
	v77 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v73 as u64)) as *mut i64).write_unaligned(v77);
	v79 = (cx.fp as u64 + 544);
	v83 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v79 as u64)) as *mut i64).write_unaligned(v83);
	v85 = (cx.fp as u64 + 3584);
	{ let f = [(v14 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v85 as u64) as *mut u8, 88); }
	return ;
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e2082aac9300ff1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i2532c5eedcfd8d5c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = icd4ac77154bdb5d9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = ifb590e3eb492c323(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `xctx`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e27b1c11fa3d46e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	v2 = k;
	v15 = fla(cx.fp as u64 + 18688, 280);
	v16 = lda_u64(a0, v2);
	{ let i = words1(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64 + 18688)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 18696, 280);
	{ let i = words1(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64 + 18696)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 18704, 280);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64 + 18704)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 18708, 280);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64 + 18708)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 18712, 280);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64 + 18712)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 18716, 280);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64 + 18716)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 18720, 280);
	v38 = lda_u32(a1, v2);
	{ let i = words1(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64 + 18720)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v40 = fla(cx.fp as u64 + 18724, 280);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v49 = lda_u32(add64(a2, cat_w(v43, R([vdupq_n_u32(0); 1]))), v2);
	{ let i = words1(iota(0)); stj_u32(v2, (lo::<1, 2>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64 + 18724)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64 + 18688).wrapping_add(40u64), iota(0), 280), l64(add64(a1, splat64(232u64 as u64))), &v2, 240);
	v58 = fla(cx.fp as u64 + 27648, 280);
	cpy(at((cx.fp as u64 + 27648), iota(0), 280), at((cx.fp as u64 + 18688), iota(0), 280), &v2, 280);
	return ;
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e3d433516810959(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = if973e47e808c08e0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e56d63802fefbb3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v95: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v163: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v226: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: u64;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v185: u64;
	let mut v239: bool;
	let mut v229: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v213: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v292: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v245: u64;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: u64;
	let mut v251: u64;
	let mut v305: bool;
	let mut v295: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v279: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v358: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v327: R<1>;
	let mut v328: R<2>;
	let mut v329: R<1>;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v334: R<2>;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v311: u64;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: u64;
	let mut v317: u64;
	let mut v371: bool;
	let mut v361: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v345: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v416: R<2>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v424: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v393: R<1>;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v398: R<2>;
	let mut v399: R<1>;
	let mut v400: R<2>;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v377: u64;
	let mut v378: R<1>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: u64;
	let mut v383: u64;
	let mut v437: bool;
	let mut v427: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v411: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v482: R<2>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v459: R<1>;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<2>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v439: R<1>;
	let mut v440: R<2>;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: u64;
	let mut v444: R<1>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v448: u64;
	let mut v449: u64;
	let mut v503: bool;
	let mut v493: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v477: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v546: R<2>;
	let mut v547: R<1>;
	let mut v548: R<2>;
	let mut v550: R<1>;
	let mut v552: R<1>;
	let mut v556: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v530: R<2>;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v505: R<1>;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v508: R<2>;
	let mut v509: u64;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: u64;
	let mut v515: u64;
	let mut v569: bool;
	let mut v559: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v543: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v612: R<2>;
	let mut v613: R<1>;
	let mut v614: R<2>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v591: R<1>;
	let mut v592: R<2>;
	let mut v593: R<1>;
	let mut v596: R<2>;
	let mut v597: R<1>;
	let mut v598: R<2>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v571: R<1>;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v574: R<2>;
	let mut v575: u64;
	let mut v576: R<1>;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v580: u64;
	let mut v581: u64;
	let mut v627: bool;
	let mut v609: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v649: R<1>;
	let mut v650: R<2>;
	let mut v651: R<1>;
	let mut v654: R<2>;
	let mut v655: R<1>;
	let mut v656: R<2>;
	let mut v660: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v629: R<1>;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v632: R<2>;
	let mut v633: u64;
	let mut v634: R<1>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: u64;
	let mut v639: u64;
	let mut v667: R<1>;
	v11 = k;
	v60 = (l64(a3)[first(&v11)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v11, v62);
	v64 = any(&v63);
	if v64 {
		v66 = (cx.fp as u64 + 7936);
		v67 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v69 = (cx.fp as u64 + 37888);
		{ let f = [(v69 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v67 as u64) as *mut u8, 176); }
		{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v66 as u64) as *mut u8, 176); }
		v72 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
		v74 = ceq_r(v72, splat(4294967295u32 as u32));
		v75 = and_r(v11, v74);
		v76 = bic_r(v11, v75);
		v77 = any(&v76);
		if v77 {
			'b7: {
				v81 = (words1(v72)[first(&v76)] as u32);
				v82 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v76, a5, a3, v81);
				v84 = lda_u32(add64(a3, splat64(12u64 as u64)), v76);
				v89 = bsl_w(v76, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v72, v84), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v91 = lda_u32(add64(a3, splat64(16u64 as u64)), v76);
				v95 = bsl_w(v76, add64(splat64(a2 as u64), cat_w(mul_r(v72, v91), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v101 = mul64(cat_w(mul_r(v72, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v103 = bsl_w(v76, add64(splat64(a4 as u64), v101), splat64(a4 as u64));
				v105 = bsl_w(v76, add64(splat64(a5 as u64), v101), splat64(a5 as u64));
				v108 = add_r(mul_r(sub_r(splat(a27 as u32), v82), splat(16u32 as u32)), a28);
				v109 = lda_u32(a3, v76);
				v114 = lda_u32(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v109), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v76);
				v115 = cge_r(v108, v114);
				v116 = v115;
				v117 = bic_r(v76, v116);
				v118 = any(&v117);
				if v118 {
					v122 = lda_u32(add64(v105, splat64(360u64 as u64)), v117);
					v123 = cne_r(v122, splat(0u32 as u32));
					v124 = v123;
					v125 = bic_r(v117, v124);
					v127 = lda_u32(add64(v105, splat64(364u64 as u64)), v125);
					v130 = bsl_r(v117, orr_r(v123, cne_r(v127, splat(0u32 as u32))), v115);
					v133 = v130;
					break 'b7;
				} else {
					v133 = v115;
					break 'b7;
				}
			}
			v134 = v133;
			v135 = and_r(v76, v134);
			v136 = orr_r(v75, v135);
			v137 = bic_r(v76, v136);
			v138 = any(&v137);
			if v138 {
				'b13: {
					v140 = add64(v95, splat64(16u64 as u64));
					v141 = lda_u32(v140, v137);
					v145 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v146 = and_r(v137, v145);
					v147 = any(&v146);
					if v147 {
						v150 = add64(v89, splat64(0u64 as u64));
						v151 = lda_u32(v150, v146);
						v152 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v146, v66, v151);
						v154 = lda_u32(add64(v152, splat64(324u64 as u64)), v146);
						v156 = lda_u32(add64(v95, splat64(12u64 as u64)), v146);
						v160 = add_r(v154, mul_r(splat(128u32 as u32), add_r(mul_r(v156, splat(8u32 as u32)), splat(0u32 as u32))));
						(v171, v172) = (v146, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v173 = any(&v171);
								if v173 {
									v189 = clt_r(v172, splat(32u32 as u32));
									v190 = and_r(v171, v189);
									v191 = any(&v190);
									if v191 {
										v195 = lda_u32(add64(v89, splat64(8u64 as u64)), v190);
										v196 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v190, v66, v195);
										v197 = mul_r(splat(4u32 as u32), v172);
										v200 = add64(v196, cat_w(add_r(splat(344u32 as u32), v197), R([vdupq_n_u32(0); 1])));
										v201 = lda_u32(v150, v190);
										v202 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v190, v66, v201);
										v206 = lda_u32(add64(v202, cat_w(add_r(v160, v197), R([vdupq_n_u32(0); 1]))), v190);
										sta_u32(v200, v190, v206);
										v208 = bic_r(v190, v136);
										v209 = any(&v208);
										if v209 {
											v213 = bsl_r(v208, add_r(v172, splat(1u32 as u32)), v172);
											(v171, v172) = (v208, v213);
											continue 'l12;
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							}
							v175 = bic_r(v146, v136);
							v176 = add64(v89, splat64(8u64 as u64));
							v177 = lda_u32(v176, v175);
							v178 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v175, v66, v177);
							v179 = (((base_on(&v175, (v66 as u64)) as u64)) as *const u64).read_unaligned();
							v180 = lda_u32(v176, v175);
							v181 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v175, v179, v180);
							v183 = lda_u64(add64(v181, splat64(24u64 as u64)), v175);
							v184 = (l64(v178)[first(&v175)] as u64);
							v185 = (l64(v183)[first(&v175)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v175, v184, v185);
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b22: {
					v163 = lda_u32(v140, v137);
					v167 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v168 = and_r(v137, v167);
					v169 = any(&v168);
					if v169 {
						v216 = add64(v89, splat64(0u64 as u64));
						v217 = lda_u32(v216, v168);
						v218 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v168, v66, v217);
						v220 = lda_u32(add64(v218, splat64(324u64 as u64)), v168);
						v222 = lda_u32(add64(v95, splat64(12u64 as u64)), v168);
						v226 = add_r(v220, mul_r(splat(128u32 as u32), add_r(mul_r(v222, splat(8u32 as u32)), splat(1u32 as u32))));
						(v237, v238) = (v168, splat(0u32 as u32));
						'l21: loop {
							'b31: {
								v239 = any(&v237);
								if v239 {
									v255 = clt_r(v238, splat(32u32 as u32));
									v256 = and_r(v237, v255);
									v257 = any(&v256);
									if v257 {
										v261 = lda_u32(add64(v89, splat64(12u64 as u64)), v256);
										v262 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v256, v66, v261);
										v263 = mul_r(splat(4u32 as u32), v238);
										v266 = add64(v262, cat_w(add_r(splat(344u32 as u32), v263), R([vdupq_n_u32(0); 1])));
										v267 = lda_u32(v216, v256);
										v268 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v256, v66, v267);
										v272 = lda_u32(add64(v268, cat_w(add_r(v226, v263), R([vdupq_n_u32(0); 1]))), v256);
										sta_u32(v266, v256, v272);
										v274 = bic_r(v256, v136);
										v275 = any(&v274);
										if v275 {
											v279 = bsl_r(v274, add_r(v238, splat(1u32 as u32)), v238);
											(v237, v238) = (v274, v279);
											continue 'l21;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							v241 = bic_r(v168, v136);
							v242 = add64(v89, splat64(12u64 as u64));
							v243 = lda_u32(v242, v241);
							v244 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v241, v66, v243);
							v245 = (((base_on(&v241, (v66 as u64)) as u64)) as *const u64).read_unaligned();
							v246 = lda_u32(v242, v241);
							v247 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v241, v245, v246);
							v249 = lda_u64(add64(v247, splat64(24u64 as u64)), v241);
							v250 = (l64(v244)[first(&v241)] as u64);
							v251 = (l64(v249)[first(&v241)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v241, v250, v251);
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v229 = lda_u32(v140, v137);
					v233 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v229.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v234 = and_r(v137, v233);
					v235 = any(&v234);
					if v235 {
						v282 = add64(v89, splat64(0u64 as u64));
						v283 = lda_u32(v282, v234);
						v284 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v234, v66, v283);
						v286 = lda_u32(add64(v284, splat64(324u64 as u64)), v234);
						v288 = lda_u32(add64(v95, splat64(12u64 as u64)), v234);
						v292 = add_r(v286, mul_r(splat(128u32 as u32), add_r(mul_r(v288, splat(8u32 as u32)), splat(2u32 as u32))));
						(v303, v304) = (v234, splat(0u32 as u32));
						'l32: loop {
							'b42: {
								v305 = any(&v303);
								if v305 {
									v321 = clt_r(v304, splat(32u32 as u32));
									v322 = and_r(v303, v321);
									v323 = any(&v322);
									if v323 {
										v327 = lda_u32(add64(v89, splat64(16u64 as u64)), v322);
										v328 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v322, v66, v327);
										v329 = mul_r(splat(4u32 as u32), v304);
										v332 = add64(v328, cat_w(add_r(splat(344u32 as u32), v329), R([vdupq_n_u32(0); 1])));
										v333 = lda_u32(v282, v322);
										v334 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v322, v66, v333);
										v338 = lda_u32(add64(v334, cat_w(add_r(v292, v329), R([vdupq_n_u32(0); 1]))), v322);
										sta_u32(v332, v322, v338);
										v340 = bic_r(v322, v136);
										v341 = any(&v340);
										if v341 {
											v345 = bsl_r(v340, add_r(v304, splat(1u32 as u32)), v304);
											(v303, v304) = (v340, v345);
											continue 'l32;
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
							v307 = bic_r(v234, v136);
							v308 = add64(v89, splat64(16u64 as u64));
							v309 = lda_u32(v308, v307);
							v310 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v307, v66, v309);
							v311 = (((base_on(&v307, (v66 as u64)) as u64)) as *const u64).read_unaligned();
							v312 = lda_u32(v308, v307);
							v313 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v307, v311, v312);
							v315 = lda_u64(add64(v313, splat64(24u64 as u64)), v307);
							v316 = (l64(v310)[first(&v307)] as u64);
							v317 = (l64(v315)[first(&v307)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v307, v316, v317);
							break 'b33;
						}
					} else {
						break 'b33;
					}
				}
				'b44: {
					v295 = lda_u32(v140, v137);
					v299 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v295.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v300 = and_r(v137, v299);
					v301 = any(&v300);
					if v301 {
						v348 = add64(v89, splat64(0u64 as u64));
						v349 = lda_u32(v348, v300);
						v350 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v300, v66, v349);
						v352 = lda_u32(add64(v350, splat64(324u64 as u64)), v300);
						v354 = lda_u32(add64(v95, splat64(12u64 as u64)), v300);
						v358 = add_r(v352, mul_r(splat(128u32 as u32), add_r(mul_r(v354, splat(8u32 as u32)), splat(3u32 as u32))));
						(v369, v370) = (v300, splat(0u32 as u32));
						'l43: loop {
							'b53: {
								v371 = any(&v369);
								if v371 {
									v387 = clt_r(v370, splat(32u32 as u32));
									v388 = and_r(v369, v387);
									v389 = any(&v388);
									if v389 {
										v393 = lda_u32(add64(v89, splat64(20u64 as u64)), v388);
										v394 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v388, v66, v393);
										v395 = mul_r(splat(4u32 as u32), v370);
										v398 = add64(v394, cat_w(add_r(splat(344u32 as u32), v395), R([vdupq_n_u32(0); 1])));
										v399 = lda_u32(v348, v388);
										v400 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v388, v66, v399);
										v404 = lda_u32(add64(v400, cat_w(add_r(v358, v395), R([vdupq_n_u32(0); 1]))), v388);
										sta_u32(v398, v388, v404);
										v406 = bic_r(v388, v136);
										v407 = any(&v406);
										if v407 {
											v411 = bsl_r(v406, add_r(v370, splat(1u32 as u32)), v370);
											(v369, v370) = (v406, v411);
											continue 'l43;
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								} else {
									break 'b53;
								}
							}
							v373 = bic_r(v300, v136);
							v374 = add64(v89, splat64(20u64 as u64));
							v375 = lda_u32(v374, v373);
							v376 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v373, v66, v375);
							v377 = (((base_on(&v373, (v66 as u64)) as u64)) as *const u64).read_unaligned();
							v378 = lda_u32(v374, v373);
							v379 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v373, v377, v378);
							v381 = lda_u64(add64(v379, splat64(24u64 as u64)), v373);
							v382 = (l64(v376)[first(&v373)] as u64);
							v383 = (l64(v381)[first(&v373)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v373, v382, v383);
							break 'b44;
						}
					} else {
						break 'b44;
					}
				}
				'b55: {
					v361 = lda_u32(v140, v137);
					v365 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v361.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v366 = and_r(v137, v365);
					v367 = any(&v366);
					if v367 {
						v414 = add64(v89, splat64(0u64 as u64));
						v415 = lda_u32(v414, v366);
						v416 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v366, v66, v415);
						v418 = lda_u32(add64(v416, splat64(324u64 as u64)), v366);
						v420 = lda_u32(add64(v95, splat64(12u64 as u64)), v366);
						v424 = add_r(v418, mul_r(splat(128u32 as u32), add_r(mul_r(v420, splat(8u32 as u32)), splat(4u32 as u32))));
						(v435, v436) = (v366, splat(0u32 as u32));
						'l54: loop {
							'b64: {
								v437 = any(&v435);
								if v437 {
									v453 = clt_r(v436, splat(32u32 as u32));
									v454 = and_r(v435, v453);
									v455 = any(&v454);
									if v455 {
										v459 = lda_u32(add64(v89, splat64(24u64 as u64)), v454);
										v460 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v454, v66, v459);
										v461 = mul_r(splat(4u32 as u32), v436);
										v464 = add64(v460, cat_w(add_r(splat(344u32 as u32), v461), R([vdupq_n_u32(0); 1])));
										v465 = lda_u32(v414, v454);
										v466 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v454, v66, v465);
										v470 = lda_u32(add64(v466, cat_w(add_r(v424, v461), R([vdupq_n_u32(0); 1]))), v454);
										sta_u32(v464, v454, v470);
										v472 = bic_r(v454, v136);
										v473 = any(&v472);
										if v473 {
											v477 = bsl_r(v472, add_r(v436, splat(1u32 as u32)), v436);
											(v435, v436) = (v472, v477);
											continue 'l54;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							}
							v439 = bic_r(v366, v136);
							v440 = add64(v89, splat64(24u64 as u64));
							v441 = lda_u32(v440, v439);
							v442 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v439, v66, v441);
							v443 = (((base_on(&v439, (v66 as u64)) as u64)) as *const u64).read_unaligned();
							v444 = lda_u32(v440, v439);
							v445 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v439, v443, v444);
							v447 = lda_u64(add64(v445, splat64(24u64 as u64)), v439);
							v448 = (l64(v442)[first(&v439)] as u64);
							v449 = (l64(v447)[first(&v439)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v439, v448, v449);
							break 'b55;
						}
					} else {
						break 'b55;
					}
				}
				'b66: {
					v427 = lda_u32(v140, v137);
					v431 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v427.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v432 = and_r(v137, v431);
					v433 = any(&v432);
					if v433 {
						v480 = add64(v89, splat64(0u64 as u64));
						v481 = lda_u32(v480, v432);
						v482 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v432, v66, v481);
						v484 = lda_u32(add64(v482, splat64(324u64 as u64)), v432);
						v486 = lda_u32(add64(v95, splat64(12u64 as u64)), v432);
						v490 = add_r(v484, mul_r(splat(128u32 as u32), add_r(mul_r(v486, splat(8u32 as u32)), splat(5u32 as u32))));
						(v501, v502) = (v432, splat(0u32 as u32));
						'l65: loop {
							'b75: {
								v503 = any(&v501);
								if v503 {
									v519 = clt_r(v502, splat(32u32 as u32));
									v520 = and_r(v501, v519);
									v521 = any(&v520);
									if v521 {
										v525 = lda_u32(add64(v89, splat64(28u64 as u64)), v520);
										v526 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v520, v66, v525);
										v527 = mul_r(splat(4u32 as u32), v502);
										v530 = add64(v526, cat_w(add_r(splat(344u32 as u32), v527), R([vdupq_n_u32(0); 1])));
										v531 = lda_u32(v480, v520);
										v532 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v520, v66, v531);
										v536 = lda_u32(add64(v532, cat_w(add_r(v490, v527), R([vdupq_n_u32(0); 1]))), v520);
										sta_u32(v530, v520, v536);
										v538 = bic_r(v520, v136);
										v539 = any(&v538);
										if v539 {
											v543 = bsl_r(v538, add_r(v502, splat(1u32 as u32)), v502);
											(v501, v502) = (v538, v543);
											continue 'l65;
										} else {
											break 'b75;
										}
									} else {
										break 'b75;
									}
								} else {
									break 'b75;
								}
							}
							v505 = bic_r(v432, v136);
							v506 = add64(v89, splat64(28u64 as u64));
							v507 = lda_u32(v506, v505);
							v508 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v505, v66, v507);
							v509 = (((base_on(&v505, (v66 as u64)) as u64)) as *const u64).read_unaligned();
							v510 = lda_u32(v506, v505);
							v511 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v505, v509, v510);
							v513 = lda_u64(add64(v511, splat64(24u64 as u64)), v505);
							v514 = (l64(v508)[first(&v505)] as u64);
							v515 = (l64(v513)[first(&v505)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v505, v514, v515);
							break 'b66;
						}
					} else {
						break 'b66;
					}
				}
				'b77: {
					v493 = lda_u32(v140, v137);
					v497 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v493.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v498 = and_r(v137, v497);
					v499 = any(&v498);
					if v499 {
						v546 = add64(v89, splat64(0u64 as u64));
						v547 = lda_u32(v546, v498);
						v548 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v498, v66, v547);
						v550 = lda_u32(add64(v548, splat64(324u64 as u64)), v498);
						v552 = lda_u32(add64(v95, splat64(12u64 as u64)), v498);
						v556 = add_r(v550, mul_r(splat(128u32 as u32), add_r(mul_r(v552, splat(8u32 as u32)), splat(6u32 as u32))));
						(v567, v568) = (v498, splat(0u32 as u32));
						'l76: loop {
							'b86: {
								v569 = any(&v567);
								if v569 {
									v585 = clt_r(v568, splat(32u32 as u32));
									v586 = and_r(v567, v585);
									v587 = any(&v586);
									if v587 {
										v591 = lda_u32(add64(v89, splat64(32u64 as u64)), v586);
										v592 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v586, v66, v591);
										v593 = mul_r(splat(4u32 as u32), v568);
										v596 = add64(v592, cat_w(add_r(splat(344u32 as u32), v593), R([vdupq_n_u32(0); 1])));
										v597 = lda_u32(v546, v586);
										v598 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v586, v66, v597);
										v602 = lda_u32(add64(v598, cat_w(add_r(v556, v593), R([vdupq_n_u32(0); 1]))), v586);
										sta_u32(v596, v586, v602);
										v604 = bic_r(v586, v136);
										v605 = any(&v604);
										if v605 {
											v609 = bsl_r(v604, add_r(v568, splat(1u32 as u32)), v568);
											(v567, v568) = (v604, v609);
											continue 'l76;
										} else {
											break 'b86;
										}
									} else {
										break 'b86;
									}
								} else {
									break 'b86;
								}
							}
							v571 = bic_r(v498, v136);
							v572 = add64(v89, splat64(32u64 as u64));
							v573 = lda_u32(v572, v571);
							v574 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v571, v66, v573);
							v575 = (((base_on(&v571, (v66 as u64)) as u64)) as *const u64).read_unaligned();
							v576 = lda_u32(v572, v571);
							v577 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v571, v575, v576);
							v579 = lda_u64(add64(v577, splat64(24u64 as u64)), v571);
							v580 = (l64(v574)[first(&v571)] as u64);
							v581 = (l64(v579)[first(&v571)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v571, v580, v581);
							break 'b77;
						}
					} else {
						break 'b77;
					}
				}
				v559 = lda_u32(v140, v137);
				v563 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v559.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v564 = and_r(v137, v563);
				v565 = any(&v564);
				if v565 {
					v612 = add64(v89, splat64(0u64 as u64));
					v613 = lda_u32(v612, v564);
					v614 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v564, v66, v613);
					v616 = lda_u32(add64(v614, splat64(324u64 as u64)), v564);
					v618 = lda_u32(add64(v95, splat64(12u64 as u64)), v564);
					v622 = add_r(v616, mul_r(splat(128u32 as u32), add_r(mul_r(v618, splat(8u32 as u32)), splat(7u32 as u32))));
					(v625, v626) = (v564, splat(0u32 as u32));
					'l87: loop {
						'b94: {
							v627 = any(&v625);
							if v627 {
								v643 = clt_r(v626, splat(32u32 as u32));
								v644 = and_r(v625, v643);
								v645 = any(&v644);
								if v645 {
									v649 = lda_u32(add64(v89, splat64(36u64 as u64)), v644);
									v650 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v644, v66, v649);
									v651 = mul_r(splat(4u32 as u32), v626);
									v654 = add64(v650, cat_w(add_r(splat(344u32 as u32), v651), R([vdupq_n_u32(0); 1])));
									v655 = lda_u32(v612, v644);
									v656 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v644, v66, v655);
									v660 = lda_u32(add64(v656, cat_w(add_r(v622, v651), R([vdupq_n_u32(0); 1]))), v644);
									sta_u32(v654, v644, v660);
									v662 = bic_r(v644, v136);
									v663 = any(&v662);
									if v663 {
										v667 = bsl_r(v662, add_r(v626, splat(1u32 as u32)), v626);
										(v625, v626) = (v662, v667);
										continue 'l87;
									} else {
										break 'b94;
									}
								} else {
									break 'b94;
								}
							} else {
								break 'b94;
							}
						}
						v629 = bic_r(v564, v136);
						v630 = add64(v89, splat64(36u64 as u64));
						v631 = lda_u32(v630, v629);
						v632 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v629, v66, v631);
						v633 = (((base_on(&v629, (v66 as u64)) as u64)) as *const u64).read_unaligned();
						v634 = lda_u32(v630, v629);
						v635 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v629, v633, v634);
						v637 = lda_u64(add64(v635, splat64(24u64 as u64)), v629);
						v638 = (l64(v632)[first(&v629)] as u64);
						v639 = (l64(v637)[first(&v629)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v629, v638, v639);
						return ;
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
		i4a09ac4d43380d5c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, a0, a1, a2, v60, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e97aad562e717b1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	v0 = k;
	v8 = (l64(a0)[first(&v0)] as u64);
	v10 = eq64(a0, splat64(v8 as u64));
	v11 = bic_r(v0, v10);
	v12 = any(&v11);
	if v12 {
		v14 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
		v15 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
		v16 = add64(a0, splat64(336u64 as u64));
		v17 = lda_u32(v16, v0);
		v18 = bsl_r(v0, { let w0 = words1(v15); let w1 = words1(v17); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v19 = lda_u32(v16, v0);
		v20 = bsl_r(v0, { let w0 = words1(v15); let w1 = words1(v19); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v21 = add64(a0, splat64(240u64 as u64));
		v23 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
		v24 = i9933775d5da19263(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, v21, v23, v20);
		v26 = cge_r(v14, v24);
		v27 = and_r(v0, v26);
		v28 = bic_r(v0, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v33 = fla(cx.fp as u64 + 12288, 32);
				v34 = (l64(v21)[first(&v28)] as u64);
				v36 = eq64(v21, splat64(v34 as u64));
				v37 = bic_r(v28, v36);
				v38 = any(&v37);
				if v38 {
					i980db000d105f057(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v28, v21, v20, v14, v18);
					v42 = fla(cx.fp as u64 + 18944, 32);
					cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 18944), iota(0), 32), &v28, 32);
					break 'b7;
				} else {
					i7ab273c5ff744081(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v28, v34, v20, v14, v18);
					v46 = fla(cx.fp as u64 + 18944, 32);
					cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 18944), iota(0), 32), &v28, 32);
					break 'b7;
				}
			}
			v49 = fla(cx.fp as u64 + 13824, 104);
			cpy(at((cx.fp as u64 + 13824), iota(0), 104), l64(v21), &v28, 104);
			v51 = fla(cx.fp as u64 + 13864, 104);
			v52 = ld_u32(((cx.fp as u64 + 13864)) as *const u8, iota(0), 104);
			v53 = fla(cx.fp as u64 + 13920, 104);
			v54 = ld_u32(((cx.fp as u64 + 13920)) as *const u8, iota(0), 104);
			ia527db375ba25591(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v28, a0, v33, add_r(v52, mul_r(add_r(mul_r(add_r(mul_r(v20, v54), v18), splat(6u32 as u32)), v14), splat(128u32 as u32))));
			return ;
		} else {
			return ;
		}
	} else {
		ia6ffd22d7ff96338(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
		return ;
	}
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e9b37a3da9abf3f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: i32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v44: u32;
	let mut v63: u32;
	let mut v54: u32;
	let mut v61: u32;
	let mut v76: u32;
	let mut v77: R<1>;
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
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v63 = 0u32;
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v54.wrapping_mul(a1).wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v63 = v61;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, splat(v63 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v44 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
	{ let i = words1(v34); stj_u32(v2, splat((((((v44 as i32)).wrapping_mul(a4)) as u32)) as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	if ((a5 != 4294967295u32)) {
		v76 = 4u32.wrapping_mul(4u32.wrapping_add(a5));
		v77 = add_r(v24, splat(v76 as u32));
		{ let i = words1(v77); stj_u32(v2, splat(a6 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `ch_measure`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ea6b62f741e0665(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v16: i64;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v143: i64;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	v4 = k;
	v16 = 0i64;
	v26 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v30 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v32 = add64(splat64(a1 as u64), cat_w(v30, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v30); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v34 = add_r(v30, splat(4u32 as u32));
	v36 = add64(splat64(a1 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v34); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v38 = add_r(v30, splat(8u32 as u32));
	v40 = add64(splat64(a1 as u64), cat_w(v38, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v38); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v42 = add_r(v30, splat(12u32 as u32));
	v44 = add64(splat64(a1 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v42); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v46 = ie272f84e00135f51(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v48 = ceq_r(v46, splat(4294967295u32 as u32));
	v49 = and_r(v4, v48);
	v50 = bic_r(v4, v49);
	v51 = any(&v50);
	if v51 {
		v53 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v26, a2, 0u32);
		v54 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v26, a2, 1u32);
		v55 = i25099862a60d3f2a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, a1, v53, v54);
		v56 = i1fee0a6fc337cfbb(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v53, v54, true, (0i64 as i64), (0i64 as i64));
		(v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v50, v56, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v70 = any(&v59);
				if v70 {
					v79 = cne_r(v60, splat(4294967295u32 as u32));
					v80 = and_r(v59, v79);
					v81 = any(&v80);
					if v81 {
						'b13: {
							v84 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v80, a0, v28, v60, 2u32);
							v85 = bsl_w(v80, v84, v61);
							v86 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v80, a0, v28, v60, 3u32);
							v87 = bsl_w(v80, v86, v62);
							v88 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v63);
							v89 = ic06495496b402995(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v80, a0, v53, v54, v85, v87);
							v91 = bsl_r(v80, add_r(v64, splat(1u32 as u32)), v64);
							v93 = bsl_r(v80, add_r(v65, v89), v65);
							v94 = cgt_r(v89, splat(16u32 as u32));
							v97 = and_r(v94, ceq_r(v66, splat(0u32 as u32)));
							v98 = and_r(v80, v97);
							v99 = bsl_r(v98, splat(2u32 as u32), v66);
							v100 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v80, a0, v28, v60, 4u32);
							v102 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
							v104 = bsl_w(v80, splat64(((v102 as i64)) as u64), v67);
							v106 = eq64(v100, v104);
							v107 = and_r(v80, v106);
							v108 = bic_r(v80, v107);
							v109 = bic_r(v108, v49);
							v110 = any(&v109);
							if v110 {
								v114 = bsl_r(v109, add_r(v68, splat(1u32 as u32)), v68);
								v115 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v109, a0, v28, v60, 5u32);
								v116 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v109, splat64(a1 as u64), v115, v89);
								v118 = ceq_r(v116, splat(4294967295u32 as u32));
								v119 = and_r(v109, v118);
								v120 = bic_r(v109, v118);
								v122 = bsl_r(v119, add_r(v69, splat(1u32 as u32)), v69);
								v123 = ceq_r(v55, R([vdupq_n_u32(0); 1]));
								v125 = and_r(v123, cne_r(v116, splat(6u32 as u32)));
								v128 = and_r(v125, ceq_r(v99, splat(0u32 as u32)));
								v129 = and_r(v120, v128);
								v130 = bsl_r(v129, splat(3u32 as u32), v99);
								(v133, v134, v135) = (v130, v114, v122);
								break 'b13;
							} else {
								(v133, v134, v135) = (v99, v68, v69);
								break 'b13;
							}
						}
						v136 = bic_r(v80, v49);
						v137 = any(&v136);
						if v137 {
							v139 = id2110157a1ced02a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v136, a0, v53, v54, v88, v85, v87);
							v140 = bsl_r(v136, v139, v60);
							(v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v136, v140, v85, v87, v88, v91, v93, v133, v104, v134, v135);
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76) = (v91, v133, v93, v134, v135);
							break 'b8;
						}
					} else {
						(v72, v73, v74, v75, v76) = (v64, v66, v65, v68, v69);
						break 'b8;
					}
				} else {
					(v72, v73, v74, v75, v76) = (v64, v66, v65, v68, v69);
					break 'b8;
				}
			}
			if v51 {
				'b18: {
					v143 = ((-1i64 as i32) as i64);
					v144 = ic5cd347dba24c255(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v53, v54, v143, v143);
					v146 = cgt_r(v72, splat(64u32 as u32));
					v147 = and_r(v50, v146);
					v148 = bic_r(v50, v146);
					v149 = bsl_r(v147, splat(1u32 as u32), v73);
					v150 = cgt_r(v144, splat(16u32 as u32));
					v153 = and_r(v150, ceq_r(v149, splat(0u32 as u32)));
					v154 = and_r(v148, v153);
					v155 = bsl_r(v154, splat(2u32 as u32), v149);
					v157 = cne_r(v155, splat(0u32 as u32));
					v158 = and_r(v50, v157);
					v159 = any(&v158);
					if v159 {
						{ let i = words1(v42); stj_u32(v158, v155, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v163 = orr_r(v49, v158);
						v166 = v163;
						break 'b18;
					} else {
						v166 = v49;
						break 'b18;
					}
				}
				v167 = bic_r(v50, v166);
				v168 = any(&v167);
				if v168 {
					v170 = v55;
					v171 = bic_r(v167, v170);
					v173 = add_r(v72, bsl_r(v171, splat(1u32 as u32), splat(0u32 as u32)));
					v176 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v173, splat(1u32 as u32))));
					{ let i = words1(v30); stj_u32(v167, add_r(v176, mul_r(splat(4u32 as u32), add_r(v74, v144))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v34); stj_u32(v167, bsl_r(v171, add_r(splat(2u32 as u32), v75), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v38); stj_u32(v167, orr_r(v173, R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `enc_for_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ea74602af5f223e(cx: Cx, k: R<1>, a0: R<2>, a1: u32) {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = fla(cx.fp as u64 + 3072, 248);
		v8 = fla(cx.fp as u64 + 11008, 248);
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
			v16 = fla(cx.fp as u64 + 40960, 248);
			cpy(at((cx.fp as u64 + 11008), iota(0), 248), at((cx.fp as u64 + 40960), iota(0), 248), &v1, 248);
			break 'b3;
		} else {
			i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, 32u32);
			v20 = fla(cx.fp as u64 + 40960, 248);
			cpy(at((cx.fp as u64 + 11008), iota(0), 248), at((cx.fp as u64 + 40960), iota(0), 248), &v1, 248);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 3072), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 248), &v1, 248);
		v24 = i1898abbde9055c6e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		v25 = ge64(v24, splat64(2u64 as u64));
		v29 = and_r(v25, ge64(v24, splat64(((a1 as u64)) as u64)));
		v30 = and_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = fla(cx.fp as u64 + 19200, 64);
				v34 = fla(cx.fp as u64 + 21248, 64);
				v35 = (l64(v7)[first(&v30)] as u64);
				v37 = eq64(v7, splat64(v35 as u64));
				v38 = bic_r(v30, v37);
				v39 = any(&v38);
				if v39 {
					i62f933c1c568c6f8(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v30, v7, a1);
					v47 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v30, 64);
					break 'b9;
				} else {
					i9ff422664fbbd2ee(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v30, v35, a1);
					v51 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v30, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v30, 64);
			v55 = ld_u32(((cx.fp as u64 + 19200)) as *const u8, iota(0), 64);
			v57 = ceq_r(v55, splat(5u32 as u32));
			v58 = and_r(v30, v57);
			v59 = fla(cx.fp as u64 + 23552, 64);
			cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v58, 64);
			v42 = v58;
			break 'b8;
		} else {
			v42 = v5;
			break 'b8;
		}
	}
	v43 = bic_r(v1, v42);
	v44 = any(&v43);
	if v44 {
		'b14: {
			v62 = fla(cx.fp as u64 + 19200, 64);
			v63 = (l64(v7)[first(&v43)] as u64);
			v65 = eq64(v7, splat64(v63 as u64));
			v66 = bic_r(v43, v65);
			v67 = any(&v66);
			if v67 {
				i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v43, v7);
				v71 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v43, 64);
				break 'b14;
			} else {
				i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v43, v63);
				v75 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v43, 64);
				break 'b14;
			}
		}
		v78 = fla(cx.fp as u64 + 23552, 64);
		cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v43, 64);
		return ;
	} else {
		return ;
	}
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ee344bfe84cbff9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v25, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v27); stj_u32(v0, splat(a3 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f10f52664db2ba3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v38: R<1>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = v21.wrapping_add(a2.wrapping_mul(120u32)).wrapping_add(40u32);
	v27 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = (((v27 as i32)) as u32);
	v31 = (v24 & ((18446744073709551612u64 as u32)));
	v33 = v31.wrapping_add(v29.wrapping_mul(4u32));
	v35 = add_r(splat(v33 as u32), mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `merge_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f259022a343f6a9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		i9642279958367e24(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f2a2c461f4c00d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f32375ef32427e2(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<2>, a4: u32, a5: u32, a6: R<2>, a7: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v19: i32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v87: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v127: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v141: R<2>;
	let mut v142: i32;
	let mut v159: R<1>;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0i32;
		v21 = (l64(a0)[first(&v4)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = (l64(a3)[first(&v4)] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a6)[first(&v4)] as u64);
		v32 = eq64(a6, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v37 = i8aee999e0ca31d8d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(a1 as u32), a2);
			v39 = ceq_r(v37, R([vdupq_n_u32(0); 1]));
			v40 = and_r(v4, v39);
			v41 = bic_r(v4, v40);
			v42 = any(&v41);
			if v42 {
				v48 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v41, a0, splat(a1 as u32), a2, splat(a5 as u32));
				v50 = lda_u32(add64(a3, splat64(336u64 as u64)), v41);
				v52 = lda_u32(add64(a3, splat64(332u64 as u64)), v41);
				v54 = clt_r(v50, v52);
				v55 = bic_r(v41, v54);
				v56 = bsl_r(v55, v52, v50);
				(v59, v60, v61, v62, v63, v64, v65) = (v41, splat(0u32 as u32), v56, splat(v19 as u32), splat(0u32 as u32), v40, v13);
				'l6: loop {
					'b11: {
						v66 = any(&v59);
						if v66 {
							v72 = clt_r(v60, v61);
							v73 = and_r(v59, v72);
							v74 = any(&v73);
							if v74 {
								'b16: {
									v78 = R(core::array::from_fn(|r| vshlq_u32(add_r(v60, v61).0[r], vdupq_n_s32(-1))));
									v79 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v73, a3, v78, splat(0u32 as u32));
									v81 = eq64(v79, v48);
									v82 = and_r(v73, v81);
									v83 = any(&v82);
									if v83 {
										v87 = lda_u64(add64(a3, splat64(600u64 as u64)), v82);
										v93 = lda_u32(add64(a3, add64(v87, cat_w(mul_r(splat(4u32 as u32), v78), R([vdupq_n_u32(0); 1])))), v82);
										v94 = bsl_r(v82, v93, v62);
										v96 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v94.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v97 = and_r(v82, v96);
										v98 = bsl_r(v97, splat(0u32 as u32), v63);
										v99 = orr_r(v64, v97);
										v100 = bic_r(v82, v65);
										v101 = bic_r(v100, v99);
										v102 = orr_r(v65, v101);
										(v105, v106, v107, v108) = (v102, v99, v94, v98);
										break 'b16;
									} else {
										(v105, v106, v107, v108) = (v65, v64, v62, v63);
										break 'b16;
									}
								}
								v109 = bic_r(v73, v105);
								v110 = bic_r(v109, v106);
								v112 = lt64s(v79, v48);
								v113 = and_r(v110, v112);
								v114 = bic_r(v110, v112);
								v116 = bsl_r(v113, add_r(v78, splat(1u32 as u32)), v60);
								v117 = bsl_r(v114, v78, v61);
								(v59, v60, v61, v62, v63, v64, v65) = (v110, v116, v117, v107, v108, v106, v105);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v68 = bic_r(v41, v64);
					v69 = any(&v68);
					if v69 {
						'b20: {
							v120 = ne64(a6, splat64(0u64 as u64));
							v121 = and_r(v68, v120);
							v122 = any(&v121);
							if v122 {
								(v129, v130) = (v121, splat(0u32 as u32));
								'l19: loop {
									'b25: {
										v131 = any(&v129);
										if v131 {
											v147 = clt_r(v130, splat(a4 as u32));
											v148 = and_r(v129, v147);
											v149 = any(&v148);
											if v149 {
												v152 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v148, a0, splat(a1 as u32), a2, v130);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v148, a6, a7, v130, v152);
												v154 = bic_r(v148, v64);
												v155 = any(&v154);
												if v155 {
													v159 = bsl_r(v154, add_r(v130, splat(1u32 as u32)), v130);
													(v129, v130) = (v154, v159);
													continue 'l19;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
									v133 = bic_r(v121, v64);
									v134 = ((-1i64 as i32) as u32);
									v136 = lda_u64(add64(a6, splat64(600u64 as u64)), v133);
									v141 = add64(a6, add64(v136, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 1]))));
									v142 = (v134 as i32);
									sta_u32(v141, v133, splat(v142 as u32));
									ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v133, a6, a7, splat(v142 as u32));
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
						v127 = bsl_r(v68, splat(1u32 as u32), v63);
						v46 = v127;
						break 'b5;
					} else {
						v46 = v63;
						break 'b5;
					}
				}
			} else {
				v46 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v44 = i4cdcdbddd986c326(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v21, a1, a2, v25, a4, a5, v30, a7);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `rel_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f46f7033dbabca5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v95: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v114: R<1>;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v122: R<1>;
	let mut v142: R<1>;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(v51, v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v62 = add_r(v35, mul_r(splat(16u32 as u32), v51));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v76 = bsl_r(v71, add_r(v51, splat(1u32 as u32)), v51);
								(v50, v51) = (v71, v76);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v79 = 0u32;
							'l20: loop {
								v80 = add_r(v37, splat(v79 as u32));
								{ let i = words1(v80); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v95 = v79.wrapping_add(8u32);
									if v44 {
										if ((v95 < v36)) {
											v79 = v95;
											continue 'l20;
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				'b27: {
					ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v104 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v106 = ceq_r(v104, splat(4294967295u32 as u32));
						v107 = and_r(v43, v106);
						v108 = orr_r(v42, v107);
						v109 = bic_r(v43, v108);
						v110 = any(&v109);
						if v110 {
							(v118, v119) = (v109, splat(0u32 as u32));
							'l30: loop {
								'b37: {
									v120 = any(&v118);
									if v120 {
										v127 = clt_r(v119, v28);
										v128 = and_r(v118, v127);
										v129 = any(&v128);
										if v129 {
											v133 = add_r(v104, mul_r(splat(8u32 as u32), v119));
											{ let i = words1(v133); stj_u64(v128, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v137 = bic_r(v128, v108);
											v138 = any(&v137);
											if v138 {
												v142 = bsl_r(v137, add_r(v119, splat(1u32 as u32)), v119);
												(v118, v119) = (v137, v142);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v122 = add_r(a3, splat(216u32 as u32));
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v109, a0, v122, v104, mul_r(splat(8u32 as u32), v24), 1u32);
								v113 = v109;
								break 'b27;
							}
						} else {
							v113 = v109;
							break 'b27;
						}
					} else {
						v113 = v43;
						break 'b27;
					}
				}
				v114 = bsl_r(v113, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v114;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}


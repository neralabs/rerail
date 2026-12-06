//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6829e9da5f71c2a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u64;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = ibcafb1cf71968984(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ic3cd9cb238784f12(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, a3, a4);
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			i07b57a1111454d26(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, splat(a4 as u32), v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					(v43, v44) = (0u32, splat64(v10 as u64));
					'l9: loop {
						v45 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v47 = ((v43 as u64)).wrapping_mul(8u64);
						v48 = add64(v45, splat64(v47 as u64));
						v49 = 11u32.wrapping_add(v43);
						v50 = ic3cd9cb238784f12(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, a3, a4);
						v51 = fla((cx.fp as u64).wrapping_add(15616), 80);
						i07b57a1111454d26(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v50);
						v53 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v36, 80);
						v55 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, v51, splat(a4 as u32), splat(v49 as u32));
						v56 = bsl_w(v36, v55, v44);
						stj_u64(v36, v56, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v47 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
						if v37 {
							v79 = v43.wrapping_add(1u32);
							if v37 {
								if ((v79 < 4u32)) {
									(v43, v44) = (v79, v56);
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v65 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v36, v62), 1);
			v66 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v67 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v68 = id72b83820b686495(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v36, a0, v65, v66, v67);
			v70 = ceq_r(v68, R([vdupq_n_u32(0); 1]));
			v71 = and_r(v36, v70);
			v72 = bsl_w(v71, splat64((0i64 as i64) as u64), v35);
			v73 = orr_r(v34, v71);
			v74 = bic_r(v36, v73);
			v75 = any(&v74);
			if v75 {
				v87 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v88 = i61b3e0ebb1dab45a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v74, a0, v87);
				v89 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v90 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v94 = lda_u32_o(add64(v88, cat_w(add_r(v90, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
				v96 = bsl_w(v74, cat_w(v94, R([vdupq_n_u32(0); 1])), v72);
				v41 = v96;
				break 'b8;
			} else {
				v41 = v72;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `k0_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia68a457166ff1693(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v46: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v73: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v110: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: u64;
	let mut v169: i64;
	let mut v170: i64;
	let mut v171: i64;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v221: u64;
	let mut v222: u64;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v276: i64;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v287: bool;
	let mut v458: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v315: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v375: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v349: i64;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v388: i64;
	let mut v389: R<2>;
	let mut v390: i64;
	let mut v392: i64;
	let mut v393: R<2>;
	let mut v397: R<1>;
	let mut v398: u32;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v406: R<1>;
	let mut v410: R<1>;
	let mut v408: R<1>;
	let mut v411: u32;
	let mut v412: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v428: i64;
	let mut v429: i64;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v445: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v46 = i148eed7c479672c4(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if ((((v46 & 65535u32)) != 21u32)) {
			(((a3 as u64)) as *mut u32).write_unaligned(a2);
			(v53, v54, v55) = (v6, v1, 4u32);
			break 'b3;
		} else {
			(v53, v54, v55) = (v1, v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v56 = any(&v53);
		if v56 {
			v58 = a0.wrapping_add(8u64);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = a0.wrapping_add(32u64);
			v61 = (((v58 as u64)) as *const u64).read_unaligned();
			v62 = i10006f21e857714d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v53, v59, v60, v61, splat(a2 as u32));
			(v67, v68, v69, v70, v71, v72) = (v53, v62, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v73 = any(&v67);
					if v73 {
						v84 = cne_r(v68, splat(4294967295u32 as u32));
						v85 = and_r(v67, v84);
						v86 = any(&v85);
						if v86 {
							v89 = i3d9fa4395810ddbc(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v85, a0, v68);
							v93 = bsl_r(v85, R(core::array::from_fn(|r| vshlq_u32(and_r(v89, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v69);
							v95 = ceq_r(v93, splat(26u32 as u32));
							v96 = and_r(v85, v95);
							v98 = ceq_r(v70, splat(0u32 as u32));
							v99 = and_r(v96, v98);
							v100 = bic_r(v96, v98);
							v102 = bsl_r(v100, v72, bsl_r(v99, v68, v71));
							v103 = bsl_r(v96, v102, v72);
							v105 = bsl_r(v96, add_r(v70, splat(1u32 as u32)), v70);
							v106 = bic_r(v85, v54);
							v107 = any(&v106);
							if v107 {
								v110 = ibc4401111ea296ce(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v106, a0, a2, v68);
								(v67, v68, v69, v70, v71, v72) = (v106, v110, v93, v105, v102, v103);
								continue 'l6;
							} else {
								(v75, v76) = (v105, v103);
								break 'b12;
							}
						} else {
							(v75, v76) = (v70, v72);
							break 'b12;
						}
					} else {
						(v75, v76) = (v70, v72);
						break 'b12;
					}
				}
				'b17: {
					v77 = bic_r(v53, v54);
					v79 = cne_r(v75, splat(1u32 as u32));
					v80 = and_r(v77, v79);
					v81 = any(&v80);
					if v81 {
						(((a3 as u64)) as *mut u32).write_unaligned(a2);
						v114 = bsl_r(v80, splat(5u32 as u32), splat(v55 as u32));
						v115 = orr_r(v54, v80);
						(v118, v119) = (v115, v114);
						break 'b17;
					} else {
						(v118, v119) = (v54, splat(v55 as u32));
						break 'b17;
					}
				}
				v120 = bic_r(v77, v118);
				v121 = any(&v120);
				if v121 {
					'b22: {
						v123 = ib9cc07039c5c7d63(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v120, a0, v76, 29u32);
						v125 = cne_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v120, v125);
						v127 = any(&v126);
						if v127 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(v76)[last(&v126)] as u32));
							v131 = bsl_r(v126, splat(6u32 as u32), v119);
							v132 = orr_r(v118, v126);
							(v135, v136) = (v132, v131);
							break 'b22;
						} else {
							(v135, v136) = (v118, v119);
							break 'b22;
						}
					}
					v137 = bic_r(v120, v135);
					v138 = any(&v137);
					if v138 {
						'b27: {
							v140 = i90e6fde5a3ed2dd3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v137, a0, a2, 28u32);
							v142 = cne_r(v140, splat(4294967295u32 as u32));
							v143 = and_r(v137, v142);
							v144 = any(&v143);
							if v144 {
								(((a3 as u64)) as *mut u32).write_unaligned(a2);
								v148 = bsl_r(v143, splat(7u32 as u32), v136);
								v149 = orr_r(v135, v143);
								(v152, v153) = (v149, v148);
								break 'b27;
							} else {
								(v152, v153) = (v135, v136);
								break 'b27;
							}
						}
						v154 = bic_r(v137, v152);
						v155 = any(&v154);
						if v155 {
							v157 = (cx.fp as u64).wrapping_add(1792);
							v158 = iddcf9ab9f78fc536(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v154, a0, v76, v157, a3);
							v160 = cne_r(v158, splat(4294967295u32 as u32));
							v161 = and_r(v154, v160);
							v162 = bsl_r(v161, v158, v153);
							v163 = orr_r(v152, v161);
							v164 = bic_r(v154, v163);
							v165 = any(&v164);
							if v165 {
								'b34: {
									v168 = a0.wrapping_add(168u64);
									v169 = (((v168 as u64)) as *const i64).read_unaligned();
									v170 = (a2 as i64);
									v171 = (((v157 as u64)) as *const i64).read_unaligned();
									iab408f347ba646f1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v164, a1, 0u32, splat64(v169 as u64), splat64(v170 as u64), splat64(v171 as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v173 = ib9cc07039c5c7d63(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v164, a0, v76, 30u32);
									v175 = cne_r(v173, splat(4294967295u32 as u32));
									v176 = and_r(v164, v175);
									v177 = any(&v176);
									if v177 {
										v180 = i7eb56c5e50884ca7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v176, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v173, a3);
										v182 = cne_r(v180, splat(4294967295u32 as u32));
										v183 = and_r(v176, v182);
										v184 = bsl_r(v183, v180, v162);
										v185 = orr_r(v163, v183);
										(v188, v189) = (v185, v184);
										break 'b34;
									} else {
										(v188, v189) = (v163, v162);
										break 'b34;
									}
								}
								v190 = bic_r(v164, v188);
								v191 = any(&v190);
								if v191 {
									v193 = i90e6fde5a3ed2dd3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v190, a0, a2, 27u32);
									v195 = ceq_r(v193, splat(4294967295u32 as u32));
									v196 = and_r(v190, v195);
									v197 = bsl_r(v196, splat(4294967295u32 as u32), v189);
									v198 = orr_r(v188, v196);
									v199 = bic_r(v190, v198);
									v200 = any(&v199);
									if v200 {
										'b41: {
											v203 = i3d9fa4395810ddbc(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v199, a0, v193);
											v206 = cne_r(and_r(v203, splat(65535u32 as u32)), splat(23u32 as u32));
											v207 = and_r(v199, v206);
											v208 = any(&v207);
											if v208 {
												(((a3 as u64)) as *mut u32).write_unaligned((words1(v193)[last(&v207)] as u32));
												v212 = bsl_r(v207, splat(8u32 as u32), v197);
												v213 = orr_r(v198, v207);
												(v216, v217) = (v213, v212);
												break 'b41;
											} else {
												(v216, v217) = (v198, v197);
												break 'b41;
											}
										}
										v218 = bic_r(v199, v216);
										v219 = any(&v218);
										if v219 {
											v221 = (((v58 as u64)) as *const u64).read_unaligned();
											v222 = (((v58 as u64)) as *const u64).read_unaligned();
											v223 = i10006f21e857714d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v218, v221, v60, v222, v193);
											(v226, v227, v228, v229, v230, v231, v232, v233) = (v218, v223, v216, splat(v8 as u32), splat((0i64 as i32) as u32), v217, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v234 = any(&v226);
													if v234 {
														v242 = cne_r(v227, splat(4294967295u32 as u32));
														v243 = and_r(v226, v242);
														v244 = any(&v243);
														if v244 {
															'b54: {
																v247 = ibd9dcc1119df306f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v243, a0, v227);
																v249 = ceq_r(v247, R([vdupq_n_u32(0); 1]));
																v250 = and_r(v243, v249);
																v251 = bic_r(v243, v250);
																v252 = bic_r(v251, v228);
																v253 = any(&v252);
																if v253 {
																	'b55: {
																		v256 = i3d9fa4395810ddbc(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v252, a0, v227);
																		v258 = bsl_r(v252, and_r(v256, splat(65535u32 as u32)), v229);
																		v260 = ceq_r(v258, splat(25u32 as u32));
																		v261 = and_r(v252, v260);
																		v262 = bic_r(v252, v260);
																		v263 = any(&v261);
																		if v263 {
																			v276 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																			v277 = i82e9054093c9b26a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v261, a0, a1, splat(a2 as u32), v230, splat64(v276 as u64), v227, a3);
																			v279 = cne_r(v277, splat(4294967295u32 as u32));
																			v280 = and_r(v261, v279);
																			v281 = bsl_r(v280, v277, v231);
																			v282 = orr_r(v228, v280);
																			(v285, v286) = (v281, v282);
																			break 'b55;
																		} else {
																			(v285, v286) = (v231, v228);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v287 = any(&v262);
																		if v287 {
																			'b65: {
																				v290 = ceq_r(v258, splat(26u32 as u32));
																				v291 = and_r(v262, v290);
																				v292 = bic_r(v262, v290);
																				v293 = any(&v291);
																				if v293 {
																					'b66: {
																						v305 = ib9cc07039c5c7d63(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v291, a0, v227, 33u32);
																						v307 = ceq_r(v305, splat(4294967295u32 as u32));
																						v308 = and_r(v291, v307);
																						v309 = any(&v308);
																						if v309 {
																							(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v308)] as u32));
																							v318 = bsl_r(v308, splat(9u32 as u32), v285);
																							v319 = orr_r(v286, v308);
																							(v322, v323) = (v319, v318);
																							break 'b66;
																						} else {
																							(v322, v323) = (v286, v285);
																							break 'b66;
																						}
																					}
																					v324 = bic_r(v291, v250);
																					v325 = bic_r(v324, v322);
																					v326 = any(&v325);
																					if v326 {
																						'b78: {
																							v328 = i3d9fa4395810ddbc(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v325, a0, v305);
																							v330 = bsl_r(v325, and_r(v328, splat(65535u32 as u32)), v232);
																							v332 = cne_r(v330, splat(25u32 as u32));
																							v333 = and_r(v325, v332);
																							v334 = any(&v333);
																							if v334 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v305)[last(&v333)] as u32));
																								v338 = bsl_r(v333, splat(10u32 as u32), v323);
																								v339 = orr_r(v322, v333);
																								(v342, v343) = (v339, v338);
																								break 'b78;
																							} else {
																								(v342, v343) = (v322, v323);
																								break 'b78;
																							}
																						}
																						v344 = bic_r(v325, v250);
																						v345 = bic_r(v344, v342);
																						v346 = any(&v345);
																						if v346 {
																							v349 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																							v350 = i82e9054093c9b26a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v345, a0, a1, splat(a2 as u32), v230, splat64(v349 as u64), v305, a3);
																							v352 = cne_r(v350, splat(4294967295u32 as u32));
																							v353 = and_r(v345, v352);
																							v354 = bsl_r(v353, v350, v343);
																							v355 = orr_r(v342, v353);
																							(v312, v313, v314) = (v354, v355, v330);
																							break 'b65;
																						} else {
																							(v312, v313, v314) = (v343, v342, v330);
																							break 'b65;
																						}
																					} else {
																						(v312, v313, v314) = (v323, v322, v232);
																						break 'b65;
																					}
																				} else {
																					(v312, v313, v314) = (v285, v286, v232);
																					break 'b65;
																				}
																			}
																			v315 = any(&v292);
																			if v315 {
																				'b77: {
																					v359 = ceq_r(v258, splat(27u32 as u32));
																					v360 = and_r(v292, v359);
																					v361 = bic_r(v292, v359);
																					v362 = any(&v360);
																					if v362 {
																						'b79: {
																							v365 = ib9cc07039c5c7d63(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v360, a0, v227, 35u32);
																							v367 = ceq_r(v365, splat(4294967295u32 as u32));
																							v368 = and_r(v360, v367);
																							v369 = any(&v368);
																							if v369 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v368)] as u32));
																								v378 = bsl_r(v368, splat(11u32 as u32), v312);
																								v379 = orr_r(v313, v368);
																								(v382, v383) = (v379, v378);
																								break 'b79;
																							} else {
																								(v382, v383) = (v313, v312);
																								break 'b79;
																							}
																						}
																						v384 = bic_r(v360, v250);
																						v385 = bic_r(v384, v382);
																						v386 = any(&v385);
																						if v386 {
																							v388 = (((v168 as u64)) as *const i64).read_unaligned();
																							v389 = sx64(v230);
																							v390 = ((-1i64 as i32) as i64);
																							v392 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																							v393 = i6dbe94ddd55578f5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v385, a0, v365);
																							iab408f347ba646f1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v385, a1, 1u32, splat64(v388 as u64), splat64(v170 as u64), v389, v390, splat64(v392 as u64), v393);
																							if v386 {
																								(v397, v398, v399, v400, v401) = (v385, 0u32, v233, v383, v382);
																								'l88: loop {
																									'b91: {
																										if ((v398 == 0u32)) {
																											v406 = bsl_r(v397, splat(34u32 as u32), v399);
																											v410 = v406;
																											break 'b91;
																										} else {
																											v408 = bsl_r(v397, splat(36u32 as u32), v399);
																											v410 = v408;
																											break 'b91;
																										}
																									}
																									'b94: {
																										v411 = (words1(v410)[first(&v397) & 7] as u32);
																										v412 = ib9cc07039c5c7d63(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v397, a0, v227, v411);
																										v414 = ceq_r(v412, splat(4294967295u32 as u32));
																										v415 = and_r(v397, v414);
																										v416 = any(&v415);
																										if v416 {
																											(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v415)] as u32));
																											v419 = bsl_r(v415, splat(12u32 as u32), v400);
																											v420 = orr_r(v401, v415);
																											(v423, v424) = (v420, v419);
																											break 'b94;
																										} else {
																											(v423, v424) = (v401, v400);
																											break 'b94;
																										}
																									}
																									'b97: {
																										v425 = bic_r(v397, v423);
																										v426 = any(&v425);
																										if v426 {
																											v428 = (((v168 as u64)) as *const i64).read_unaligned();
																											v429 = (v398 as i64);
																											iab408f347ba646f1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v425, a1, 2u32, splat64(v428 as u64), splat64(v170 as u64), v389, v390, splat64(v429 as u64), cat_w(v412, R([vdupq_n_u32(0); 1])));
																											v432 = ib1f3380d5717ac2a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v425, a0, a1, v412, a3);
																											v434 = cne_r(v432, splat(4294967295u32 as u32));
																											v435 = and_r(v425, v434);
																											v436 = bsl_r(v435, v432, v424);
																											v437 = orr_r(v423, v435);
																											(v440, v441) = (v437, v436);
																											break 'b97;
																										} else {
																											(v440, v441) = (v423, v424);
																											break 'b97;
																										}
																									}
																									v442 = bic_r(v397, v440);
																									v443 = any(&v442);
																									if v443 {
																										v445 = v398.wrapping_add(1u32);
																										if v443 {
																											if ((v445 < 2u32)) {
																												(v397, v398, v399, v400, v401) = (v442, v445, v410, v441, v440);
																												continue 'l88;
																											} else {
																												(v372, v373, v374) = (v441, v440, v410);
																												break 'b77;
																											}
																										} else {
																											(v372, v373, v374) = (v441, v440, v410);
																											break 'b77;
																										}
																									} else {
																										(v372, v373, v374) = (v441, v440, v410);
																										break 'b77;
																									}
																								}
																							} else {
																								(v372, v373, v374) = (v383, v382, v233);
																								break 'b77;
																							}
																						} else {
																							(v372, v373, v374) = (v383, v382, v233);
																							break 'b77;
																						}
																					} else {
																						(v372, v373, v374) = (v312, v313, v233);
																						break 'b77;
																					}
																				}
																				v375 = any(&v361);
																				if v375 {
																					(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v361)] as u32));
																					v454 = bsl_r(v361, splat(13u32 as u32), v372);
																					v455 = orr_r(v373, v361);
																					(v296, v297, v298, v299) = (v455, v454, v314, v374);
																					break 'b62;
																				} else {
																					(v296, v297, v298, v299) = (v373, v372, v314, v374);
																					break 'b62;
																				}
																			} else {
																				(v296, v297, v298, v299) = (v313, v312, v314, v233);
																				break 'b62;
																			}
																		} else {
																			(v296, v297, v298, v299) = (v286, v285, v232, v233);
																			break 'b62;
																		}
																	}
																	v300 = bic_r(v252, v250);
																	v301 = bic_r(v300, v296);
																	v303 = bsl_r(v301, add_r(v230, splat((1i64 as i32) as u32)), v230);
																	(v266, v267, v268, v269, v270, v271) = (v296, v258, v303, v297, v298, v299);
																	break 'b54;
																} else {
																	(v266, v267, v268, v269, v270, v271) = (v228, v229, v230, v231, v232, v233);
																	break 'b54;
																}
															}
															v272 = bic_r(v243, v266);
															v273 = any(&v272);
															if v273 {
																v458 = i553207d5325bb432(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v272, a0, v193, v227);
																(v226, v227, v228, v229, v230, v231, v232, v233) = (v272, v458, v266, v267, v268, v269, v270, v271);
																continue 'l44;
															} else {
																(v236, v237) = (v266, v269);
																break 'b49;
															}
														} else {
															(v236, v237) = (v228, v231);
															break 'b49;
														}
													} else {
														(v236, v237) = (v228, v231);
														break 'b49;
													}
												}
												v238 = bic_r(v218, v236);
												v239 = bsl_r(v238, splat(4294967295u32 as u32), v237);
												v65 = v239;
												break 'b7;
											}
										} else {
											v65 = v217;
											break 'b7;
										}
									} else {
										v65 = v197;
										break 'b7;
									}
								} else {
									v65 = v189;
									break 'b7;
								}
							} else {
								v65 = v162;
								break 'b7;
							}
						} else {
							v65 = v153;
							break 'b7;
						}
					} else {
						v65 = v136;
						break 'b7;
					}
				} else {
					v65 = v119;
					break 'b7;
				}
			}
		} else {
			v65 = splat(v55 as u32);
			break 'b7;
		}
	}
	return v65;
}

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6a213c0c45d694f(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: i64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v21 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		v30 = lda_u32(a1, v0);
		v32 = ceq_r(v30, splat(0u32 as u32));
		v33 = and_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v37 = lda_u32(add64(a1, splat64(16u64 as u64)), v33);
			v38 = add_r(v37, a2);
			v40 = lda_u32(add64(a1, splat64(4u64 as u64)), v33);
			v41 = idcff9d0a8d342139(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, v38, v40);
			(v44, v45) = (v33, v41);
			break 'b3;
		} else {
			(v44, v45) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v46 = bic_r(v0, v44);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = lda_u32(a1, v46);
				v51 = ceq_r(v49, splat(1u32 as u32));
				v52 = and_r(v46, v51);
				v53 = any(&v52);
				if v53 {
					v58 = add64(a1, splat64(12u64 as u64));
					v59 = lda_u32(v58, v52);
					v60 = i04e81d9af067fd0d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, a0, v59, a2);
					v61 = lda_u32(v58, v52);
					v62 = ibb5c462e8480eb55(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v21, v61);
					v63 = idcff9d0a8d342139(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, a0, v60, v62);
					v64 = bsl_w(v52, v63, v45);
					v65 = orr_r(v44, v52);
					(v68, v69) = (v65, v64);
					break 'b9;
				} else {
					(v68, v69) = (v44, v45);
					break 'b9;
				}
			}
			v70 = bic_r(v46, v68);
			v71 = any(&v70);
			if v71 {
				'b14: {
					v73 = lda_u32(a1, v70);
					v75 = ceq_r(v73, splat(2u32 as u32));
					v76 = and_r(v70, v75);
					v77 = any(&v76);
					if v77 {
						v81 = lda_u32(add64(a1, splat64(12u64 as u64)), v76);
						v82 = i04e81d9af067fd0d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v76, a0, v81, a2);
						v84 = bsl_w(v76, cat_w(v82, R([vdupq_n_u32(0); 1])), v69);
						v85 = orr_r(v68, v76);
						(v88, v89) = (v85, v84);
						break 'b14;
					} else {
						(v88, v89) = (v68, v69);
						break 'b14;
					}
				}
				v90 = bic_r(v70, v88);
				v91 = any(&v90);
				if v91 {
					'b19: {
						v93 = lda_u32(a1, v90);
						v95 = ceq_r(v93, splat(3u32 as u32));
						v96 = and_r(v90, v95);
						v97 = any(&v96);
						if v97 {
							v101 = lda_u32(add64(a1, splat64(12u64 as u64)), v96);
							v105 = add_r(splat(v25 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(v101, splat(v27 as u32)), a2)));
							v108 = ldg_u64_o((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v96, v105), 1);
							v109 = bsl_w(v96, v108, v89);
							v110 = orr_r(v88, v96);
							(v113, v114) = (v110, v109);
							break 'b19;
						} else {
							(v113, v114) = (v88, v89);
							break 'b19;
						}
					}
					v115 = bic_r(v90, v113);
					v116 = any(&v115);
					if v116 {
						v119 = lda_u32(add64(a1, splat64(12u64 as u64)), v115);
						v124 = add_r(splat(v29 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v119, splat(v27.wrapping_add(1u32) as u32)), a2)));
						v127 = ldg_u32_o((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v115, v124), 1);
						v129 = bsl_w(v115, cat_w(v127, R([vdupq_n_u32(0); 1])), v114);
						v56 = v129;
						break 'b8;
					} else {
						v56 = v114;
						break 'b8;
					}
				} else {
					v56 = v89;
					break 'b8;
				}
			} else {
				v56 = v69;
				break 'b8;
			}
		} else {
			v56 = v45;
			break 'b8;
		}
	}
	return v56;
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7136a18dd806925(cx: Cx) {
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
	i2a600a04fb0e721c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_source_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia76f2d5f51906ee0(cx: Cx) {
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
	i8cc20766259ed6a0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia78398a7dd0d214a(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v14: bool;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v23: bool;
	let mut v40: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v35: u64;
	let mut v45: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v46: bool;
	let mut v59: u64;
	let mut v64: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v71: u32;
	'b3: {
		v4 = k;
		v8 = 0u32;
		v14 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v16 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v14 {
			v25 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v23 = (v16 < 32u32);
				if v23 {
					v40 = v16;
					break 'b6;
				} else {
					v40 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v40)) {
				(v27, v28, v29) = (1u32, 0u64, v8);
				'l9: loop {
					'b12: {
						v30 = (v18 as u64);
						v31 = (v27 as u64);
						v35 = v30.wrapping_mul(v31).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v35 >= v20)) {
							v45 = v28;
							break 'b12;
						} else {
							'b17: {
								v51 = v20.wrapping_sub(v35).wrapping_sub(1u64).wrapping_mul(64u64);
								v53 = v51.checked_div(((v16 as u64))).unwrap_or(0);
								v54 = 1u64.wrapping_shl(v31 as u32);
								if ((v54 < v53)) {
									v59 = v54;
									break 'b17;
								} else {
									v59 = v53;
									break 'b17;
								}
							}
							if ((v59 > v28)) {
								v45 = v59;
								break 'b12;
							} else {
								v45 = v28;
								break 'b12;
							}
						}
					}
					v46 = any(&v4);
					if v46 {
						v64 = v27.wrapping_add(1u32);
						if v46 {
							'b24: {
								if v23 {
									v69 = if any(&v4) { v16 } else { v29 };
									v73 = v69;
									break 'b24;
								} else {
									v71 = if any(&v4) { 32u32 } else { v29 };
									v73 = v71;
									break 'b24;
								}
							}
							if ((v64 < v73)) {
								(v27, v28, v29) = (v64, v45, v73);
								continue 'l9;
							} else {
								v25 = v45;
								break 'b3;
							}
						} else {
							v25 = v45;
							break 'b3;
						}
					} else {
						v25 = v45;
						break 'b3;
					}
				}
			} else {
				v25 = 0u64;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7e735c00362d272(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v18: R<1>;
	let mut v24: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v56: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u32;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v153: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v154: R<1>;
	let mut v205: bool;
	let mut v171: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v207: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v254: R<1>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v24 = 0u32;
		v39 = (cx.fp as u64).wrapping_add(9984);
		v40 = (cx.fp as u64).wrapping_add(47360);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 176);
		v42 = v40.wrapping_add(200u64);
		core::ptr::copy((a6 as u64) as *const u8, (v42 as u64) as *mut u8, 48);
		v44 = (cx.fp as u64).wrapping_add(55296);
		v45 = v44.wrapping_add(0u64);
		v46 = v40.wrapping_add(0u64);
		core::ptr::copy((v46 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
		v48 = v44.wrapping_add(200u64);
		core::ptr::copy((v42 as u64) as *const u8, (v48 as u64) as *mut u8, 48);
		(((v44.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(a1);
		(((v44.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(a4);
		(((v44.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(a7);
		v56 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v44 as u64) as *const u8, (v56 as u64) as *mut u8, 248);
		core::ptr::copy((v56 as u64) as *const u8, (v39 as u64) as *mut u8, 248);
		v61 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v62 = ceq_r(v61, splat(6u32 as u32));
		v65 = orr_r(v62, ceq_r(v61, splat(8u32 as u32)));
		v66 = and_r(v4, v65);
		v67 = any(&v66);
		if v67 {
			if ((a11 != 0u64)) {
				i31f6886233906a6c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v66, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v72, v73) = (v66, 1u32);
				break 'b5;
			} else {
				(v72, v73) = (v66, 1u32);
				break 'b5;
			}
		} else {
			(v72, v73) = (v18, v24);
			break 'b5;
		}
	}
	'b10: {
		v74 = bic_r(v4, v72);
		v75 = any(&v74);
		if v75 {
			'b11: {
				v80 = a7.wrapping_add(324u64);
				v81 = (((v80 as u64)) as *const u32).read_unaligned();
				v85 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v81 as u32), a8), splat(0u32 as u32))));
				v88 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v74, v85), 1);
				v89 = ic0ce94d5e05d4149(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v74, a1, v88);
				v91 = cne_r(v89, splat(0u32 as u32));
				v92 = and_r(v74, v91);
				v93 = any(&v92);
				if v93 {
					v98 = i2c8b2624f646cba3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v92, v39, a8, a5, a9, a11, a12);
					v99 = bsl_r(v92, v98, splat(v73 as u32));
					v100 = orr_r(v72, v92);
					(v103, v104) = (v100, v99);
					break 'b11;
				} else {
					(v103, v104) = (v72, splat(v73 as u32));
					break 'b11;
				}
			}
			v105 = bic_r(v74, v103);
			v106 = any(&v105);
			if v106 {
				'b16: {
					v108 = (((v80 as u64)) as *const u32).read_unaligned();
					v112 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v108 as u32), a8), splat(1u32 as u32))));
					v115 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v105, v112), 1);
					v116 = fla((cx.fp as u64).wrapping_add(26112), 168);
					v117 = fla((cx.fp as u64).wrapping_add(31488), 168);
					id92bfd886e58c7cc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a0, a2, v115, a3);
					v119 = fla((cx.fp as u64).wrapping_add(51200), 168);
					cpyb((cx.fp as u64).wrapping_add(31488), (cx.fp as u64).wrapping_add(51200), &v105, 168);
					cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(31488), &v105, 168);
					v125 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v115), splat(0u32 as u32))));
					v128 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v105, v125), 1);
					v129 = v128;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v106 {
								'b30: {
									if ((a10 == 3u32)) {
										v188 = ifd6fe281d9ddc981(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a1, v116, v129, a7, a8, a9);
										v189 = lo::<1, 2>(v188);
										v191 = lo::<1, 2>(shr64(v188, (32u64 as u32) % 64));
										v192 = ia326630da90a148d(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, v116, v191, v189);
										(v201, v202, v203, v204) = (v105, v192, splat(if false { u32::MAX } else { 0 }), v18);
										'l29: loop {
											'b42: {
												v205 = any(&v201);
												if v205 {
													v210 = cne_r(v202, splat(4294967295u32 as u32));
													v211 = and_r(v201, v210);
													v212 = any(&v211);
													if v212 {
														v215 = id10a3a94ced07274(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v211, a1, v116, v129, a7, a8, a9, v202);
														v216 = v215;
														v217 = and_r(v211, v216);
														v218 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v203);
														v219 = orr_r(v204, v217);
														v220 = bic_r(v211, v219);
														v221 = bic_r(v220, v103);
														v222 = any(&v221);
														if v222 {
															v225 = i3302f4939e732ff2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v221, v116, v191, v189, v202);
															(v201, v202, v203, v204) = (v221, v225, v218, v219);
															continue 'l29;
														} else {
															v207 = v218;
															break 'b42;
														}
													} else {
														v207 = v203;
														break 'b42;
													}
												} else {
													v207 = v203;
													break 'b42;
												}
											}
											if v106 {
												v228 = and_r(v207, splat(1));
												v229 = add_r(a9, splat(12u32 as u32));
												v232 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v105, v229), 1);
												v238 = cne_r(v228, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v232.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v239 = bic_r(v105, v238);
												v240 = bsl_r(v239, splat(0u32 as u32), splat(1u32 as u32));
												v199 = v240;
												break 'b30;
											} else {
												v199 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v194 = i9084084f466f0b62(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a1, v116, v129, a7, a8, a9);
										v195 = v194;
										v196 = bic_r(v105, v195);
										v197 = bsl_r(v196, splat(0u32 as u32), splat(1u32 as u32));
										v199 = v197;
										break 'b30;
									}
								}
								if v106 {
									'b52: {
										v243 = ceq_r(v199, splat(1u32 as u32));
										v246 = and_r(v243, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v247 = and_r(v105, v246);
										v248 = any(&v247);
										if v248 {
											i31f6886233906a6c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v247, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v254 = bsl_r(v105, v199, v104);
									v96 = v254;
									break 'b10;
								} else {
									v96 = v104;
									break 'b10;
								}
							} else {
								v96 = v104;
								break 'b10;
							}
						}
					}
				}
				v133 = add_r(a9, splat(24u32 as u32));
				v136 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v105, v133), 1);
				v137 = ifd6fe281d9ddc981(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a1, v116, v129, a7, a8, a9);
				v138 = lo::<1, 2>(v137);
				v140 = lo::<1, 2>(shr64(v137, (32u64 as u32) % 64));
				v141 = ia326630da90a148d(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, v116, v140, v138);
				(v148, v149, v150) = (v105, v141, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v151 = any(&v148);
						if v151 {
							v157 = cne_r(v149, splat(4294967295u32 as u32));
							v158 = and_r(v148, v157);
							v159 = any(&v158);
							if v159 {
								'b39: {
									v162 = id10a3a94ced07274(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v158, a1, v116, v129, a7, a8, a9, v149);
									v163 = v162;
									v164 = and_r(v158, v163);
									v165 = any(&v164);
									if v165 {
										'b45: {
											if ((a11 != 0u64)) {
												i68709b4d871c3595(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v164, a7, a8, a11, add_r(a12, v150), splat((1i64 as i32) as u32), v136, v149);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v180 = bsl_r(v164, add_r(v150, splat(1u32 as u32)), v150);
										v171 = v180;
										break 'b39;
									} else {
										v171 = v150;
										break 'b39;
									}
								}
								v172 = bic_r(v158, v103);
								v173 = any(&v172);
								if v173 {
									v182 = i3302f4939e732ff2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v172, v116, v140, v138, v149);
									(v148, v149, v150) = (v172, v182, v171);
									continue 'l19;
								} else {
									v153 = v171;
									break 'b28;
								}
							} else {
								v153 = v150;
								break 'b28;
							}
						} else {
							v153 = v150;
							break 'b28;
						}
					}
					v154 = bsl_r(v105, v153, v104);
					v96 = v154;
					break 'b10;
				}
			} else {
				v96 = v104;
				break 'b10;
			}
		} else {
			v96 = splat(v73 as u32);
			break 'b10;
		}
	}
	return v96;
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia82b96338322e02f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_xprobe`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8484abce06f993b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v139: u32;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	v2 = k;
	v9 = 0u32;
	v18 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v2, 0u32, splat(v9 as u32), splat(0u32 as u32), splat(v9 as u32), splat(if v18 { u32::MAX } else { 0 }), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v34 = any(&v24);
			if v34 {
				v62 = add_r(a2, splat(8u32 as u32));
				v65 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v24, v62), 1);
				v66 = bsl_r(v24, v65, v26);
				v67 = clt_r(splat(v25 as u32), v66);
				v70 = and_r(v67, clt_r(v27, splat(2u32 as u32)));
				v71 = and_r(v24, v70);
				v72 = any(&v71);
				if v72 {
					'b9: {
						v79 = bsl_r(v71, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v25))) as u32)), v28);
						v80 = ibcafb1cf71968984(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v71, v22, a3, v25);
						v81 = ceq_r(v80, splat(4294967295u32 as u32));
						v82 = v81;
						v83 = bic_r(v71, v82);
						v84 = any(&v83);
						if v84 {
							v89 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v83, v79), 1);
							v90 = ceq_r(v89, splat(2u32 as u32));
							v92 = orr_r(v90, ceq_r(v89, splat(4u32 as u32)));
							v95 = bsl_r(v83, orr_r(v92, ceq_r(v89, splat(5u32 as u32))), v29);
							v97 = bsl_r(v83, ceq_r(v95, R([vdupq_n_u32(0); 1])), v81);
							(v100, v101) = (v97, v95);
							break 'b9;
						} else {
							(v100, v101) = (v81, v29);
							break 'b9;
						}
					}
					'b14: {
						v102 = v100;
						v103 = and_r(v71, v102);
						v104 = bic_r(v71, v103);
						v105 = any(&v104);
						if v105 {
							'b15: {
								v108 = ceq_r(v27, splat(0u32 as u32));
								v109 = and_r(v104, v108);
								v110 = bic_r(v104, v108);
								v111 = any(&v109);
								if v111 {
									v120 = bsl_r(v109, v80, v30);
									v121 = if0d541bb3059e274(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v109, a0, a1, v79);
									v122 = bsl_w(v109, v121, v31);
									(v125, v126) = (v120, v122);
									break 'b15;
								} else {
									(v125, v126) = (v30, v31);
									break 'b15;
								}
							}
							'b20: {
								v127 = any(&v110);
								if v127 {
									v129 = bsl_r(v110, v80, v32);
									v130 = if0d541bb3059e274(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v110, a0, a1, v79);
									v131 = bsl_w(v110, v130, v33);
									(v134, v135) = (v129, v131);
									break 'b20;
								} else {
									(v134, v135) = (v32, v33);
									break 'b20;
								}
							}
							v137 = bsl_r(v104, add_r(v27, splat(1u32 as u32)), v27);
							(v114, v115, v116, v117, v118) = (v137, v125, v126, v134, v135);
							break 'b14;
						} else {
							(v114, v115, v116, v117, v118) = (v27, v30, v31, v32, v33);
							break 'b14;
						}
					}
					if v72 {
						v139 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v71, v139, v66, v114, v79, v101, v115, v116, v117, v118);
						continue 'l1;
					} else {
						(v36, v37, v38, v39, v40) = (v114, v115, v117, v116, v118);
						break 'b6;
					}
				} else {
					(v36, v37, v38, v39, v40) = (v27, v30, v32, v31, v33);
					break 'b6;
				}
			} else {
				(v36, v37, v38, v39, v40) = (v27, v30, v32, v31, v33);
				break 'b6;
			}
		}
		v41 = fla((cx.fp as u64).wrapping_add(10240), 352);
		v42 = fla((cx.fp as u64).wrapping_add(21504), 352);
		i6fa680013796d063(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v2, a0, a4);
		v44 = fla((cx.fp as u64).wrapping_add(61440), 352);
		cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(61440), &v2, 352);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(21504), &v2, 352);
		v47 = fla((cx.fp as u64).wrapping_add(10540), 352);
		stj_u32(v2, v36, |j| (((cx.fp as u64).wrapping_add(10540)).wrapping_add(j as u64 * 352)) as *mut u8);
		v49 = fla((cx.fp as u64).wrapping_add(10520), 352);
		v50 = cat_w(v37, R([vdupq_n_u32(0); 1]));
		stj_u64(v2, orr_r(v50, shl64(cat_w(v38, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(10520)).wrapping_add(j as u64 * 352)) as *mut u8);
		v55 = fla((cx.fp as u64).wrapping_add(10504), 352);
		stj_u64(v2, v39, |j| (((cx.fp as u64).wrapping_add(10504)).wrapping_add(j as u64 * 352)) as *mut u8);
		v57 = fla((cx.fp as u64).wrapping_add(10512), 352);
		stj_u64(v2, v40, |j| (((cx.fp as u64).wrapping_add(10512)).wrapping_add(j as u64 * 352)) as *mut u8);
		v59 = fla((cx.fp as u64).wrapping_add(32768), 352);
		cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(10240), &v2, 352);
		return ;
	}
}

/// `src_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia85649a163ea501c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v4: R<1>;
	let mut v25: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v56: u32;
	let mut v76: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v104: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v93: u32;
	let mut v95: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v124: u32;
	let mut v127: u32;
	v4 = k;
	v25 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v25 as u64) as *mut u8, 176);
	if a3 {
		'b7: {
			v29 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v30 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v29);
			v31 = v30.wrapping_add(344u64);
			v32 = (((a2 as u64)) as *const u32).read_unaligned();
			v34 = (((v30.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v36 = (((v30.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v34 < v36)) {
				v56 = v34;
				break 'b7;
			} else {
				v56 = v36;
				break 'b7;
			}
		}
		v57 = (cx.fp as u64).wrapping_add(19456);
		v58 = v57.wrapping_add(0u64);
		v59 = v25.wrapping_add(0u64);
		core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
		(((v57.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(v30);
		(((v57.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v31);
		(((v57.wrapping_add(192u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
		(((v57.wrapping_add(196u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v57.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v32);
		(((v57.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v56);
		return ;
	} else {
		'b8: {
			v39 = (cx.fp as u64).wrapping_add(13056);
			core::ptr::copy((a2 as u64) as *const u8, (v39 as u64) as *mut u8, 16);
			v41 = (((v39 as u64)) as *const u32).read_unaligned();
			v42 = (cx.fp as u64).wrapping_add(13060);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (cx.fp as u64).wrapping_add(13064);
			v45 = (((v44 as u64)) as *const u32).read_unaligned();
			v46 = (((v39 as u64)) as *const u32).read_unaligned();
			v47 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v46);
			v48 = (((v39 as u64)) as *const u32).read_unaligned();
			v49 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v48);
			v51 = (((v49.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v51 == 810440018u32)) {
				v76 = 344u32;
				break 'b8;
			} else {
				v76 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v78 = v47.wrapping_add(((v76 as u64)));
			v79 = (((v39 as u64)) as *const u32).read_unaligned();
			v80 = (((v42 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v80)) {
				(v83, v84, v85) = (v79, 0u32, 0u32);
				'l11: loop {
					v86 = (cx.fp as u64).wrapping_add(14080);
					v87 = (cx.fp as u64).wrapping_add(16640);
					if0f878fe65053d93(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v83);
					v89 = (cx.fp as u64).wrapping_add(34816);
					core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 80);
					core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 80);
					v93 = (((v87.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v95 = (((v87.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v97 = (((v87.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v98 = v95.wrapping_sub(v93);
					v99 = ic95f4a92d04dfbd1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v86);
					v101 = v84.wrapping_add(v98.wrapping_add(v99));
					v102 = any(&v4);
					if v102 {
						v124 = v85.wrapping_add(1u32);
						if v102 {
							v127 = (((v42 as u64)) as *const u32).read_unaligned();
							if ((v124 < v127)) {
								(v83, v84, v85) = (v97, v101, v124);
								continue 'l11;
							} else {
								v104 = v101;
								break 'b12;
							}
						} else {
							v104 = v101;
							break 'b12;
						}
					} else {
						v104 = v101;
						break 'b12;
					}
				}
			} else {
				v104 = 0u32;
				break 'b12;
			}
		}
		v105 = (cx.fp as u64).wrapping_add(19456);
		v106 = v105.wrapping_add(0u64);
		v107 = v25.wrapping_add(0u64);
		core::ptr::copy((v107 as u64) as *const u8, (v106 as u64) as *mut u8, 176);
		(((v105.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v105.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v78);
		(((v105.wrapping_add(192u64) as u64)) as *mut u32).write_unaligned(v41);
		(((v105.wrapping_add(196u64) as u64)) as *mut u32).write_unaligned(v43);
		(((v105.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v45);
		(((v105.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v104);
		return ;
	}
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia85cc515ccf4af0b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v44: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0i64;
		v13 = false;
		if ((0u32 < a5)) {
			(v16, v17, v18, v19, v20) = (v2, 0u32, splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v21 = i0bbec1e119e6e28b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, a1, a2);
				v22 = fla((cx.fp as u64).wrapping_add(14080), 80);
				i07b57a1111454d26(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, v21);
				v24 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v16, 80);
				v26 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, v22, a2, splat(v17 as u32));
				v27 = bsl_w(v16, v26, v18);
				v28 = ie5c2795e4b1917a8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v16, a3, a4, v17);
				v30 = ne64(v27, v28);
				v31 = and_r(v16, v30);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v19);
				v33 = orr_r(v20, v31);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v17.wrapping_add(1u32);
					if v35 {
						if ((v44 < a5)) {
							(v16, v17, v18, v19, v20) = (v34, v44, v27, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v10, splat(if v13 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v2, v37);
	return bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
}

/// `enc_cost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia89b205fa986b57c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia935cbc36832cd5e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia97218822e3d48a8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u32;
	v1 = k;
	v8 = (cx.fp as u64).wrapping_add(7424);
	v9 = (cx.fp as u64).wrapping_add(14080);
	ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
	v11 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
	core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
	v15 = (((v9.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v16 = (cx.fp as u64).wrapping_add(20736);
	v17 = a1.wrapping_add(4u64);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v18);
	v20 = (cx.fp as u64).wrapping_add(22784);
	i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v19, v15);
	v22 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
	core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
	v25 = (((v17 as u64)) as *const u32).read_unaligned();
	v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v25);
	v27 = i952ec26eb6b3f2c2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v8, v16, a5);
	return v27;
}

/// `merge_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia978306c879a3fff(cx: Cx) {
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
	if7a1e3cdd8f7a832(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `i128_sub`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia98a33bd8ce88c9f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v0 = k;
	v7 = lda_u64(a0, v0);
	v8 = lda_u64(a1, v0);
	v9 = sub64(v7, v8);
	v11 = lda_u64(add64(a0, splat64(8u64 as u64)), v0);
	v12 = v11;
	v14 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v16 = sub64(v12, v14);
	v17 = lda_u64(a0, v0);
	v18 = lda_u64(a1, v0);
	v20 = lt64(v17, v18);
	v21 = bic_r(v0, v20);
	v25 = sub64(v16, cat_w(bsl_r(v21, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])));
	v26 = fla((cx.fp as u64).wrapping_add(1536), 16);
	stj_u64(v0, v9, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v0, v25, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	return ;
}

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa34fa4e7d52adc6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ic8d0ba37f5260261(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_stmts_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa7b99036edcfa4b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v10: R<1>;
	let mut v42: u32;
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
	let mut v84: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: u32;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<1>;
	let mut v153: u32;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v173: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: u32;
	let mut v185: u32;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: bool;
	let mut v226: R<1>;
	let mut v227: u32;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v236: R<1>;
	let mut v240: R<1>;
	let mut v241: u32;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v250: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v265: u32;
	v10 = k;
	v42 = 0u32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(8704);
	v59 = (cx.fp as u64).wrapping_add(14336);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(52224);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a5, a3, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v10, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words1(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v58, v128);
				v130 = (cx.fp as u64).wrapping_add(35328);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 400u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v83, 2u32, ((v148.wrapping_add(40u32.wrapping_mul(v153)) as u64)));
			if ((!v157)) {
				return ;
			} else {
				'b22: {
					if ((0u32 < v84)) {
						(v163, v164) = (0u32, 0u32);
						'l21: loop {
							v169 = (((v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v163)) as u64))) as u64)) as *const u32).read_unaligned();
							v170 = v164.wrapping_add(v169);
							v171 = any(&v10);
							if v171 {
								v185 = v163.wrapping_add(1u32);
								if v171 {
									if ((v185 < v84)) {
										(v163, v164) = (v185, v170);
										continue 'l21;
									} else {
										v173 = v170;
										break 'b22;
									}
								} else {
									v173 = v170;
									break 'b22;
								}
							} else {
								v173 = v170;
								break 'b22;
							}
						}
					} else {
						v173 = 0u32;
						break 'b22;
					}
				}
				v174 = fla((cx.fp as u64).wrapping_add(22528), 168);
				v175 = fla((cx.fp as u64).wrapping_add(27904), 168);
				ice5afa5a7cf719bc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v58, v134, v137, v84);
				v177 = fla((cx.fp as u64).wrapping_add(47104), 168);
				cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(47104), &v10, 168);
				cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(27904), &v10, 168);
				v180 = idda1526ffeb8d6a0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v58, v134, v84);
				if ((0u32 < v180)) {
					(v193, v194, v195, v196, v197, v198, v199) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v173 as u32), splat(v42 as u32), splat(v42 as u32));
					'l29: loop {
						'b34: {
							v200 = add_r(splat(v193 as u32), a30);
							v201 = clt_r(v200, splat(v180 as u32));
							v202 = v201;
							v203 = and_r(v10, v202);
							v204 = any(&v203);
							if v204 {
								v208 = ica3f2305db1660bc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v203, v174, v200);
								v209 = bsl_r(v203, v208, v201);
								v212 = v209;
								break 'b34;
							} else {
								v212 = v201;
								break 'b34;
							}
						}
						'b37: {
							v213 = fla((cx.fp as u64).wrapping_add(34304), 8);
							v214 = v212;
							v215 = and_r(v10, v214);
							v216 = bic_r(v10, v214);
							v218 = bsl_r(v216, splat(0u32 as u32), bsl_r(v215, splat(1u32 as u32), v194));
							v219 = fla((cx.fp as u64).wrapping_add(34560), 8);
							ia3518542e5e0d597(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v218, a30, a31, a27);
							v221 = fla((cx.fp as u64).wrapping_add(38400), 8);
							cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(38400), &v10, 8);
							cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(34560), &v10, 8);
							v224 = any(&v215);
							if v224 {
								v226 = bsl_r(v215, splat(v148 as u32), v195);
								v227 = (((v144 as u64)) as *const u32).read_unaligned();
								v228 = bsl_r(v215, splat(v227 as u32), v196);
								v230 = add_r(v226, mul_r(splat(32u32 as u32), v228));
								v231 = ld_u32(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
								v236 = add_r(v230, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v197, v231)), splat(0u32 as u32))));
								{ let i = words1(v236); stj_u32(v215, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v240 = bsl_r(v215, splat(v148 as u32), v198);
								v241 = (((v144 as u64)) as *const u32).read_unaligned();
								v242 = bsl_r(v215, splat(v241 as u32), v199);
								v244 = add_r(v240, mul_r(splat(32u32 as u32), v242));
								v245 = ld_u32(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
								v250 = add_r(v244, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v197, v245)), splat(1u32 as u32))));
								{ let i = words1(v250); stj_u32(v215, v200, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v256, v257, v258, v259) = (v226, v228, v240, v242);
								break 'b37;
							} else {
								(v256, v257, v258, v259) = (v195, v196, v198, v199);
								break 'b37;
							}
						}
						v260 = fla((cx.fp as u64).wrapping_add(34308), 8);
						v261 = ld_u32(((cx.fp as u64).wrapping_add(34308)) as *const u8, iota(0), 8);
						v262 = add_r(v197, v261);
						v263 = any(&v10);
						if v263 {
							v265 = v193.wrapping_add(a31);
							if v263 {
								if ((v265 < v180)) {
									(v193, v194, v195, v196, v197, v198, v199) = (v265, v218, v256, v257, v262, v258, v259);
									continue 'l29;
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
	}
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaaeb8d909c3913c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v27: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v28: R<2>;
	let mut v42: u32;
	'b4: {
		v3 = k;
		v9 = (l64(a0)[first(&v3) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u32_o(add64(a0, splat64(344u64 as u64)), v3);
			(v22, v23, v24) = (v3, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v31 = clt_r(splat(v23 as u32), v16);
						v32 = and_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i027a12e4883fa0a5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, a0, a1, splat(v23 as u32));
							v38 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, 0u64, 0u32, v24, v36);
							v39 = bsl_w(v32, v38, v24);
							if v33 {
								v42 = v23.wrapping_add(1u32);
								(v22, v23, v24) = (v32, v42, v39);
								continue 'l3;
							} else {
								v27 = v39;
								break 'b9;
							}
						} else {
							v27 = v24;
							break 'b9;
						}
					} else {
						v27 = v24;
						break 'b9;
					}
				}
				v28 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v27, 24301u64);
				v20 = v28;
				break 'b4;
			}
		} else {
			v18 = i7099f9aa7125934a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaac849a1d9927d78(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
	v8 = i7ce552a6fbfed6e9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = i7ce552a6fbfed6e9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, a0, a1, a2, (lo::<1, 2>(v11)));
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

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaac96be24c9a4f54(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v8 = i3d9fa4395810ddbc(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((cx.fp as u64).wrapping_add(768), 56);
		v11 = fla((cx.fp as u64).wrapping_add(2560), 24);
		i7cbf7789328a3631(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v16 = fla((cx.fp as u64).wrapping_add(817), 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v21 = fla((cx.fp as u64).wrapping_add(816), 56);
		v22 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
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
					v42 = iaf1f1b936ce17925(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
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
	stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v35 = fla((cx.fp as u64).wrapping_add(818), 56);
	v37 = i2728611c98828265(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v39 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `wv_map_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaf3ba3c0bf4deef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>) {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v59: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: u32;
	v2 = k;
	v14 = 0u32;
	v16 = R([vdupq_n_u32(0); 1]);
	v22 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v24 = (((v22.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
	v25 = v24.wrapping_sub(1u32);
	v26 = i62a6e334777eae21(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a4, a5, a6);
	v27 = and_r(v26, splat(v25 as u32));
	if ((0u32 <= v25)) {
		(v30, v31, v32, v33, v34, v35) = (v2, v27, splat(v14 as u32), v16, splat(v14 as u32), 0u32);
		'l3: loop {
			'b8: {
				v36 = a3.wrapping_add(328u64);
				v37 = mul_r(splat(4u32 as u32), v31);
				v39 = add64(splat64(v36 as u64), cat_w(v37, R([vdupq_n_u32(0); 1])));
				v40 = a7;
				v41 = and_r(v30, v40);
				v42 = bic_r(v30, v40);
				v43 = any(&v41);
				if v43 {
					'b9: {
						v47 = { let a = at(0u64.wrapping_add((v36 as u64)), v37, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
						v48 = bsl_r(v41, v47, v32);
						v51 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
						v52 = v51;
						v53 = and_r(v41, v52);
						v54 = any(&v53);
						if v54 {
							v61 = i83e85e4d2ade13fa(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v53, a0, a1, a2, a4, v48, a5, a6);
							v62 = bsl_r(v53, v61, v51);
							v65 = v62;
							break 'b9;
						} else {
							v65 = v51;
							break 'b9;
						}
					}
					v66 = v65;
					v67 = and_r(v41, v66);
					v68 = any(&v67);
					if v68 {
						{ let a = at(0u64.wrapping_add((v36 as u64)), v37, 1); let xs = words1(a8); let ys = [0; 8]; let b = bits(&v67); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v71 = orr_r(v33, v67);
						(v57, v58) = (v71, v48);
						break 'b8;
					} else {
						(v57, v58) = (v33, v48);
						break 'b8;
					}
				} else {
					(v57, v58) = (v33, v32);
					break 'b8;
				}
			}
			'b14: {
				v59 = any(&v42);
				if v59 {
					v74 = { let a = at(0u64.wrapping_add((v36 as u64)), v37, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a8); let b = bits(&v42); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v75 = bsl_r(v42, v74, v34);
					v77 = ceq_r(v75, splat(4294967295u32 as u32));
					v78 = and_r(v42, v77);
					v79 = bic_r(v42, v78);
					v80 = bic_r(v79, v57);
					v82 = ceq_r(v75, splat(0u32 as u32));
					v83 = and_r(v80, v82);
					v84 = orr_r(v57, v83);
					(v87, v88, v89) = (v78, v84, v75);
					break 'b14;
				} else {
					(v87, v88, v89) = (v16, v57, v34);
					break 'b14;
				}
			}
			v90 = bic_r(v30, v87);
			v91 = bic_r(v90, v88);
			v94 = bsl_r(v91, and_r(add_r(v31, splat(1u32 as u32)), splat(v25 as u32)), v31);
			v95 = bic_r(v30, v88);
			v96 = any(&v95);
			if v96 {
				v98 = v35.wrapping_add(1u32);
				if v96 {
					if ((v98 <= v25)) {
						(v30, v31, v32, v33, v34, v35) = (v95, v94, v58, v88, v89, v98);
						continue 'l3;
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

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab408f347ba646f1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, splat64(a5 as u64));
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				ie8ac506d6233a1ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `atom_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7e07b486687e4fd(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: i32;
	let mut v26: i32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: bool;
	let mut v59: bool;
	let mut v62: bool;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: bool;
	let mut v50: bool;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v131: bool;
	let mut v134: bool;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v70: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: bool;
	let mut v91: u8;
	let mut v92: u32;
	let mut v93: u32;
	let mut v124: bool;
	let mut v127: bool;
	let mut v84: bool;
	let mut v85: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v109: u32;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v16 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v20 = v16.wrapping_add(88u32);
		v23 = (((v20 & ((!0u32)))) as i32);
		v26 = (((v17.wrapping_add(((v20 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = (v23.wrapping_add(v26.wrapping_mul((1i64 as i32))) as u32);
		if ((a1 == 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v34 = ida0d9d663afe4310(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1.wrapping_sub(1u32));
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v37 = ida0d9d663afe4310(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
		v38 = (cx.fp as u64).wrapping_add(2304);
		(((v38 as u64)) as *mut u32).write_unaligned(v19);
		v40 = (cx.fp as u64).wrapping_add(2560);
		v41 = i27a9a7acd6bc869b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a2, v38, v40);
		v42 = (words1(v41)[first(&v2) & 15] as u32);
		v43 = (v42 != 0u32);
		if v43 {
			v59 = (v42 != 4294967295u32);
			v62 = v59;
			break 'b6;
		} else {
			v62 = v43;
			break 'b6;
		}
	}
	'b10: {
		if v62 {
			(v45, v46, v47, v48, v49) = (v2, v42, v36, v14, v8);
			'l9: loop {
				'b17: {
					v50 = any(&v45);
					if v50 {
						if ((0u32 < v46)) {
							(v66, v67, v68, v69, v70) = (v45, v47, 0u32, v48, v49);
							'l19: loop {
								'b30: {
									'b26: {
										if ((v67 >= v37)) {
											break 'b26;
										} else {
											v91 = (((base_on(&v66, (v17.wrapping_add(((v29.wrapping_add(v67) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
											v92 = (v91 as u32);
											v93 = (((base_on(&v66, (v40 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v92 != ((v93.wrapping_shr(8u32.wrapping_mul(v68) as u32) & 255u32)))) {
												break 'b26;
											} else {
												(v101, v102) = (v70, v69);
												break 'b30;
											}
										}
									}
									v84 = if any(&v66) { false } else { v69 };
									v85 = orr_r(v70, v66);
									(v101, v102) = (v85, v84);
									break 'b30;
								}
								v103 = bic_r(v66, v101);
								v104 = any(&v103);
								if v104 {
									v107 = if any(&v103) { v68.wrapping_add(1u32) } else { v68 };
									v109 = if any(&v103) { v67.wrapping_add(1u32) } else { v67 };
									if v104 {
										if ((v107 < v46)) {
											(v66, v67, v68, v69, v70) = (v103, v109, v107, v102, v101);
											continue 'l19;
										} else {
											(v73, v74, v75) = (v101, v109, v102);
											break 'b17;
										}
									} else {
										(v73, v74, v75) = (v101, v109, v102);
										break 'b17;
									}
								} else {
									(v73, v74, v75) = (v101, v67, v102);
									break 'b17;
								}
							}
						} else {
							(v73, v74, v75) = (v49, v47, v48);
							break 'b17;
						}
					} else {
						(v73, v74, v75) = (v49, v47, v48);
						break 'b17;
					}
				}
				v76 = bic_r(v45, v73);
				v77 = any(&v76);
				if v77 {
					'b29: {
						v117 = i27a9a7acd6bc869b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v76, a2, v38, v40);
						v118 = (words1(v117)[first(&v76) & 15] as u32);
						v119 = if any(&v76) { v118 } else { v46 };
						v120 = (v118 != 0u32);
						if v120 {
							v124 = if any(&v76) { ((v119 != 4294967295u32)) } else { v120 };
							v127 = v124;
							break 'b29;
						} else {
							v127 = v120;
							break 'b29;
						}
					}
					if v127 {
						(v45, v46, v47, v48, v49) = (v76, v119, v74, v75, v73);
						continue 'l9;
					} else {
						(v52, v53, v54, v55) = (v73, v119, v74, v75);
						break 'b10;
					}
				} else {
					(v52, v53, v54, v55) = (v73, v46, v74, v75);
					break 'b10;
				}
			}
		} else {
			(v52, v53, v54, v55) = (v8, v42, v36, v14);
			break 'b10;
		}
	}
	'b18: {
		v56 = bic_r(v2, v52);
		v57 = (v53 == 0u32);
		if v57 {
			v131 = (v54 == v37);
			v134 = v131;
			break 'b18;
		} else {
			v134 = v57;
			break 'b18;
		}
	}
	return (if any(&v56) { v134 } else { v55 });
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7e78401b4e2b330(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v35: i32;
	let mut v36: bool;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v95: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v163: bool;
	let mut v150: R<1>;
	let mut v199: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v165: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v178: R<1>;
	let mut v184: R<1>;
	let mut v190: R<1>;
	let mut v197: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v253: bool;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v243: R<1>;
	let mut v267: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	'b5: {
		v4 = k;
		v13 = 0u32;
		v35 = 0i32;
		v36 = false;
		v37 = (l64(a0)[first(&v4) & 15] as u64);
		v39 = eq64(a0, splat64(v37 as u64));
		v40 = bic_r(v4, v39);
		v41 = (l64(a4)[first(&v4) & 15] as u64);
		v43 = eq64(a4, splat64(v41 as u64));
		v44 = bic_r(v4, v43);
		v45 = orr_r(v40, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u64(add64(a0, splat64(216u64 as u64)), v4);
			v51 = lda_u32(add64(v49, splat64(360u64 as u64)), v4);
			v53 = ceq_r(v51, splat(0u32 as u32));
			v54 = and_r(v4, v53);
			v55 = bic_r(v4, v54);
			v56 = any(&v55);
			if v56 {
				v63 = lda_u64(add64(a0, splat64(224u64 as u64)), v55);
				v64 = add64(a0, splat64(208u64 as u64));
				v65 = fla((cx.fp as u64).wrapping_add(18944), 48);
				cpy(at((cx.fp as u64).wrapping_add(18944), iota(0), 48), l64(v64), &v55, 48);
				v67 = ld_u64(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 48);
				v68 = fla((cx.fp as u64).wrapping_add(18968), 48);
				v69 = ld_u32(((cx.fp as u64).wrapping_add(18968)) as *const u8, iota(0), 48);
				v74 = lda_u32(add64(v67, mul64(cat_w(add_r(v69, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v55);
				v75 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v55, a0, v74);
				v76 = add64(a0, splat64(176u64 as u64));
				v77 = lda_u64(v76, v55);
				v78 = ie0a1a992b75b2828(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v55, v77, a1);
				v80 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v51));
				v83 = lda_u32(add64(v63, cat_w(v80, R([vdupq_n_u32(0); 1]))), v55);
				(v86, v87, v88, v89, v90, v91, v92) = (v55, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
				'l6: loop {
					'b11: {
						v93 = any(&v86);
						if v93 {
							v103 = clt_r(v87, v83);
							v106 = and_r(v103, ceq_r(v88, splat(4294967295u32 as u32)));
							v107 = and_r(v86, v106);
							v108 = any(&v107);
							if v108 {
								'b16: {
									v111 = bsl_r(v107, v80, v89);
									v112 = add_r(v111, splat(4u32 as u32));
									v113 = mul_r(splat(5u32 as u32), v87);
									v119 = lda_u32(add64(v63, cat_w(add_r(v112, mul_r(splat(4u32 as u32), add_r(v113, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v107);
									v120 = bsl_r(v107, v119, v90);
									v121 = ceq_r(v120, a2);
									v122 = v121;
									v123 = and_r(v107, v122);
									v124 = any(&v123);
									if v124 {
										v127 = bsl_r(v123, v80, v91);
										v128 = add_r(v127, splat(4u32 as u32));
										v134 = lda_u32(add64(v63, cat_w(add_r(v128, mul_r(splat(4u32 as u32), add_r(v113, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v123);
										v135 = bsl_r(v123, v134, v92);
										v137 = bsl_r(v123, ceq_r(v135, v78), v121);
										(v140, v141, v142) = (v137, v127, v135);
										break 'b16;
									} else {
										(v140, v141, v142) = (v121, v91, v92);
										break 'b16;
									}
								}
								v143 = v140;
								v144 = and_r(v107, v143);
								v145 = bsl_r(v144, v87, v88);
								v146 = bic_r(v107, v54);
								v147 = any(&v146);
								if v147 {
									v150 = bsl_r(v146, add_r(v87, splat(1u32 as u32)), v87);
									(v86, v87, v88, v89, v90, v91, v92) = (v146, v150, v145, v111, v120, v141, v142);
									continue 'l6;
								} else {
									v95 = v145;
									break 'b11;
								}
							} else {
								v95 = v88;
								break 'b11;
							}
						} else {
							v95 = v88;
							break 'b11;
						}
					}
					v97 = ceq_r(v95, splat(4294967295u32 as u32));
					v98 = and_r(v55, v97);
					v99 = orr_r(v54, v98);
					v100 = bic_r(v55, v99);
					v101 = any(&v100);
					if v101 {
						v155 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						(v158, v159, v160, v161, v162) = (v100, splat(0u32 as u32), splat(v13 as u32), v155, splat(v13 as u32));
						'l17: loop {
							'b24: {
								v163 = any(&v158);
								if v163 {
									v199 = lda_u64(v76, v158);
									v203 = lda_u32(add64(v199, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v158);
									v204 = bsl_r(v158, v203, v160);
									v206 = clt_r(v159, v204);
									v207 = and_r(v158, v206);
									v208 = any(&v207);
									if v208 {
										'b28: {
											v214 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v159.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
											v215 = and_r(v207, v214);
											v216 = any(&v215);
											if v216 {
												v223 = bsl_r(v215, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v159)))), v162);
												v224 = ief109e71d069fdfc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v215, a0, v223);
												v225 = v224;
												v229 = bsl_r(v215, mul_r(eor_r(v161, (lo::<1, 2>(v225))), splat(2246822519u32 as u32)), v161);
												v234 = bsl_r(v215, mul_r(eor_r(v229, (lo::<1, 2>(shr64(v225, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v161);
												(v237, v238) = (v234, v223);
												break 'b28;
											} else {
												(v237, v238) = (v161, v162);
												break 'b28;
											}
										}
										v239 = bic_r(v207, v99);
										v240 = any(&v239);
										if v240 {
											v243 = bsl_r(v239, add_r(v159, splat(1u32 as u32)), v159);
											(v158, v159, v160, v161, v162) = (v239, v243, v204, v237, v238);
											continue 'l17;
										} else {
											v165 = v237;
											break 'b24;
										}
									} else {
										v165 = v161;
										break 'b24;
									}
								} else {
									v165 = v161;
									break 'b24;
								}
							}
							v167 = eor_r(v165, R(core::array::from_fn(|r| vshlq_u32(v165.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
							v169 = lda_u32(add64(v75, splat64(344u64 as u64)), v100);
							v170 = sub_r(v169, splat(1u32 as u32));
							v171 = add_r(v80, splat(4u32 as u32));
							v172 = mul_r(splat(5u32 as u32), v95);
							v178 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
							v184 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
							v190 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
							v197 = lda_u32(add64(v63, cat_w(add_r(v184, mul_r(splat(4u32 as u32), and_r(v167, sub_r(v190, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v100);
							(v246, v247, v248, v249, v250, v251, v252) = (v100, v197, splat(v35 as u32), v99, splat(if v36 { u32::MAX } else { 0 }), a6, a6);
							'l27: loop {
								'b35: {
									v253 = any(&v246);
									if v253 {
										v262 = cne_r(v247, splat(0u32 as u32));
										v263 = and_r(v246, v262);
										v264 = any(&v263);
										if v264 {
											'b40: {
												v267 = sub_r(v247, splat(1u32 as u32));
												v269 = lda_u64(add64(v75, splat64(600u64 as u64)), v263);
												v270 = mul_r(splat(4u32 as u32), v267);
												v275 = lda_u32(add64(v75, add64(v269, cat_w(v270, R([vdupq_n_u32(0); 1])))), v263);
												v276 = bsl_r(v263, v275, v248);
												v278 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v276.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v279 = and_r(v263, v278);
												v280 = bic_r(v263, v279);
												v281 = bic_r(v280, v249);
												v282 = any(&v281);
												if v282 {
													'b41: {
														v285 = fla((cx.fp as u64).wrapping_add(13312), 48);
														cpy(at((cx.fp as u64).wrapping_add(13312), iota(0), 48), l64(v64), &v281, 48);
														v287 = fla((cx.fp as u64).wrapping_add(13356), 48);
														v288 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
														v289 = ceq_r(v288, splat(4u32 as u32));
														v290 = v289;
														v291 = and_r(v281, v290);
														v292 = fla((cx.fp as u64).wrapping_add(13348), 48);
														v293 = ld_u32(((cx.fp as u64).wrapping_add(13348)) as *const u8, iota(0), 48);
														v296 = bsl_r(v281, and_r(v289, ceq_r(v293, splat(1u32 as u32))), v250);
														v297 = v296;
														v298 = and_r(v281, v297);
														v299 = any(&v298);
														if v299 {
															v309 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v298, v75, v267, v170);
															v311 = lda_u32(add64(a0, splat64(248u64 as u64)), v298);
															v314 = bsl_r(v298, ge64s(v309, cat_w(v311, R([vdupq_n_u32(0); 1]))), v296);
															v317 = v314;
															break 'b41;
														} else {
															v317 = v296;
															break 'b41;
														}
													}
													v318 = v317;
													v319 = and_r(v281, v318);
													v320 = orr_r(v279, v319);
													v321 = bic_r(v281, v320);
													v322 = bic_r(v321, v249);
													v323 = any(&v322);
													if v323 {
														v325 = ic993af58393f62b5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v322, a0, a1, v75, v267);
														v327 = ceq_r(v325, R([vdupq_n_u32(0); 1]));
														v328 = and_r(v322, v327);
														v329 = orr_r(v320, v328);
														v330 = bic_r(v322, v329);
														v331 = bic_r(v330, v249);
														v332 = any(&v331);
														if v332 {
															v336 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v331, a0, a1, orr_r(v267, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v251);
															v337 = bsl_r(v331, v336, v251);
															if a3 {
																v340 = bsl_r(v331, v336, v252);
																v341 = orr_r(v249, v331);
																(v302, v303, v304, v305) = (v341, v296, v337, v340);
																break 'b40;
															} else {
																(v302, v303, v304, v305) = (v249, v296, v337, v252);
																break 'b40;
															}
														} else {
															(v302, v303, v304, v305) = (v249, v296, v251, v252);
															break 'b40;
														}
													} else {
														(v302, v303, v304, v305) = (v249, v296, v251, v252);
														break 'b40;
													}
												} else {
													(v302, v303, v304, v305) = (v249, v250, v251, v252);
													break 'b40;
												}
											}
											v306 = bic_r(v263, v302);
											v307 = any(&v306);
											if v307 {
												v347 = lda_u32(add64(v63, cat_w(add_r(v178, v270), R([vdupq_n_u32(0); 1]))), v306);
												v348 = bsl_r(v306, v347, v247);
												(v246, v247, v248, v249, v250, v251, v252) = (v306, v348, v276, v302, v303, v304, v305);
												continue 'l27;
											} else {
												(v255, v256, v257) = (v302, v304, v305);
												break 'b35;
											}
										} else {
											(v255, v256, v257) = (v249, v251, v252);
											break 'b35;
										}
									} else {
										(v255, v256, v257) = (v249, v251, v252);
										break 'b35;
									}
								}
								v258 = bic_r(v100, v255);
								v259 = bsl_r(v258, v256, v257);
								v60 = v259;
								break 'b5;
							}
						}
					} else {
						v60 = a6;
						break 'b5;
					}
				}
			} else {
				v60 = a6;
				break 'b5;
			}
		} else {
			v58 = i17f7e3e74bbddb96(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v37, a1, a2, a3, v41, a5, a6);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `wave_head_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia825f2669f06aa9e(cx: Cx) {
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
	i3c6be851e2b3cca6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_sample`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia85c3f83a9768aa2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<1>;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: u64;
	let mut v37: i64;
	let mut v39: u64;
	let mut v40: i64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: bool;
	let mut v73: u64;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: bool;
	let mut v103: u32;
	let mut v209: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: u64;
	let mut v85: u32;
	let mut v91: u32;
	let mut v93: u32;
	let mut v110: u32;
	let mut v113: i64;
	let mut v117: i64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: i64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v140: i64;
	let mut v142: i64;
	let mut v148: i64;
	let mut v146: i64;
	let mut v150: i64;
	let mut v156: i64;
	let mut v154: i64;
	let mut v158: i64;
	let mut v164: i64;
	let mut v162: i64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v171: u64;
	let mut v178: u32;
	let mut v179: u32;
	let mut v180: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v187: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v196: u32;
	let mut v199: u32;
	let mut v204: u32;
	'b4: {
		v2 = k;
		v27 = a0.wrapping_add(240u64);
		v28 = (((v27 as u64)) as *const u64).read_unaligned();
		v29 = (cx.fp as u64).wrapping_add(12544);
		v30 = (cx.fp as u64).wrapping_add(15360);
		i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v28, a4);
		v32 = (cx.fp as u64).wrapping_add(29696);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 88);
		core::ptr::copy((v30 as u64) as *const u8, (v29 as u64) as *mut u8, 88);
		(((v29 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v36 = (cx.fp as u64).wrapping_add(12552);
		v37 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v36 as u64)) as *mut i64).write_unaligned(v37);
		v39 = (cx.fp as u64).wrapping_add(12560);
		v40 = (((v36 as u64)) as *const i64).read_unaligned();
		(((v39 as u64)) as *mut i64).write_unaligned(v40);
		v42 = v29.wrapping_add(40u64);
		v43 = (cx.fp as u64).wrapping_add(26112);
		(((v43 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v46 = (cx.fp as u64).wrapping_add(26120);
		(((v46 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v48 = (cx.fp as u64).wrapping_add(26624);
		core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
		v50 = (cx.fp as u64).wrapping_add(18176);
		core::ptr::copy((v48 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
		core::ptr::copy((v50 as u64) as *const u8, (v42 as u64) as *mut u8, 16);
		v53 = v29.wrapping_add(56u64);
		(((v43 as u64)) as *mut u64).write_unaligned(0u64);
		(((v46 as u64)) as *mut i64).write_unaligned(v37);
		core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
		v57 = (cx.fp as u64).wrapping_add(18688);
		core::ptr::copy((v48 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
		core::ptr::copy((v57 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
		v60 = (cx.fp as u64).wrapping_add(12616);
		(((v60 as u64)) as *mut u64).write_unaligned(0u64);
		v62 = (cx.fp as u64).wrapping_add(12624);
		(((v62 as u64)) as *mut u32).write_unaligned(0u32);
		v64 = (cx.fp as u64).wrapping_add(12628);
		v65 = i61b9292c24b590ec(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		(((v64 as u64)) as *mut u32).write_unaligned(v65);
		if ((0u32 < a3)) {
			v69 = 0u32;
			'l3: loop {
				'b9: {
					v70 = v69.checked_div(128u32).unwrap_or(0);
					v71 = any(&v2);
					if v71 {
						'b10: {
							v96 = v70.wrapping_mul(128u32);
							v97 = v69.wrapping_add(256u32);
							v98 = (v97 < a3);
							if v98 {
								v103 = v97;
								break 'b10;
							} else {
								v103 = a3;
								break 'b10;
							}
						}
						if ((v96 < v103)) {
							v79 = v70;
							'l17: loop {
								'b22: {
									v80 = (cx.fp as u64).wrapping_add(26112);
									core::ptr::copy((v27 as u64) as *const u8, (v80 as u64) as *mut u8, 104);
									v82 = (cx.fp as u64).wrapping_add(26148);
									v83 = (((v82 as u64)) as *const u32).read_unaligned();
									v84 = (cx.fp as u64).wrapping_add(26200);
									v85 = (((v84 as u64)) as *const u32).read_unaligned();
									v91 = v83.wrapping_add(a1.wrapping_mul(v85).wrapping_add(v79).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
									v93 = a3.wrapping_sub(v79.wrapping_mul(128u32));
									if ((128u32 < v93)) {
										v110 = 128u32;
										break 'b22;
									} else {
										v110 = v93;
										break 'b22;
									}
								}
								'b25: {
									v113 = (((v28.wrapping_add(((v91 as u64))) as u64)) as *const i64).read_unaligned();
									v117 = (((v28.wrapping_add(((v91.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
									v118 = (cx.fp as u64).wrapping_add(20736);
									v122 = (((v28.wrapping_add(((v91.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
									(((v118 as u64)) as *mut u64).write_unaligned(v122);
									v124 = (cx.fp as u64).wrapping_add(20744);
									v128 = (((v28.wrapping_add(((v91.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
									(((v124 as u64)) as *mut i64).write_unaligned(v128);
									v130 = (cx.fp as u64).wrapping_add(21248);
									v134 = (((v28.wrapping_add(((v91.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
									(((v130 as u64)) as *mut u64).write_unaligned(v134);
									v136 = (cx.fp as u64).wrapping_add(21256);
									v140 = (((v28.wrapping_add(((v91.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
									(((v136 as u64)) as *mut i64).write_unaligned(v140);
									v142 = (((v29 as u64)) as *const i64).read_unaligned();
									if ((v113 < v142)) {
										v148 = v113;
										break 'b25;
									} else {
										v146 = (((v29 as u64)) as *const i64).read_unaligned();
										v148 = v146;
										break 'b25;
									}
								}
								'b28: {
									(((v29 as u64)) as *mut i64).write_unaligned(v148);
									v150 = (((v36 as u64)) as *const i64).read_unaligned();
									if ((v117 > v150)) {
										v156 = v117;
										break 'b28;
									} else {
										v154 = (((v36 as u64)) as *const i64).read_unaligned();
										v156 = v154;
										break 'b28;
									}
								}
								'b31: {
									(((v36 as u64)) as *mut i64).write_unaligned(v156);
									v158 = (((v39 as u64)) as *const i64).read_unaligned();
									if ((v113 > v158)) {
										v164 = v113;
										break 'b31;
									} else {
										v162 = (((v39 as u64)) as *const i64).read_unaligned();
										v164 = v162;
										break 'b31;
									}
								}
								(((v39 as u64)) as *mut i64).write_unaligned(v164);
								v166 = (cx.fp as u64).wrapping_add(21760);
								id646ca91dc4b26c6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v42, v118);
								v168 = (cx.fp as u64).wrapping_add(27648);
								core::ptr::copy((v168 as u64) as *const u8, (v166 as u64) as *mut u8, 16);
								core::ptr::copy((v166 as u64) as *const u8, (v42 as u64) as *mut u8, 16);
								v171 = (cx.fp as u64).wrapping_add(22272);
								i636c83a2fd9763de(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v53, v130);
								core::ptr::copy((v168 as u64) as *const u8, (v171 as u64) as *mut u8, 16);
								core::ptr::copy((v171 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
								v178 = (((v28.wrapping_add(((v91.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
								v179 = (v178 & 65535u32);
								v180 = (((v62 as u64)) as *const u32).read_unaligned();
								(((v62 as u64)) as *mut u32).write_unaligned(v180.wrapping_add(v179));
								v183 = (v110 as u64);
								v184 = (v117 as u64);
								v187 = (v184.wrapping_sub(((v113 as u64))).leading_zeros() as u64);
								v191 = v183.wrapping_mul(((64u32.wrapping_sub(((v187 as u32))) as u64)));
								v192 = (((v60 as u64)) as *const u64).read_unaligned();
								(((v60 as u64)) as *mut u64).write_unaligned(v192.wrapping_add(v191));
								if v71 {
									v196 = v79.wrapping_add(1u32);
									if v71 {
										'b38: {
											v199 = v196.wrapping_mul(128u32);
											if v98 {
												v204 = v97;
												break 'b38;
											} else {
												v204 = a3;
												break 'b38;
											}
										}
										if ((v199 < v204)) {
											v79 = v196;
											continue 'l17;
										} else {
											break 'b9;
										}
									} else {
										break 'b9;
									}
								} else {
									break 'b9;
								}
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				if v71 {
					v209 = v69.wrapping_add(2048u32);
					if v71 {
						if ((v209 < a3)) {
							v69 = v209;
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
	v73 = (cx.fp as u64).wrapping_add(23040);
	core::ptr::copy((v29 as u64) as *const u8, (v73 as u64) as *mut u8, 88);
	return ;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia86a590c84db2216(cx: Cx, k: R<1>, a0: u64, a1: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = ic2776bae7043fc29(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, a0, v22);
				v25 = lt64s(v23, splat64(a1 as u64));
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `ch_reaches`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia88cb292b5850eca(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: bool;
	let mut v19: u32;
	let mut v41: bool;
	let mut v42: bool;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: bool;
	let mut v49: bool;
	let mut v50: bool;
	let mut v33: u32;
	let mut v70: bool;
	let mut v71: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: bool;
	let mut v63: u32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v94: u32;
	let mut v96: bool;
	let mut v99: bool;
	let mut v100: bool;
	let mut v224: bool;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: bool;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: u32;
	let mut v229: bool;
	let mut v230: u32;
	let mut v210: u32;
	let mut v116: u32;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v232: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u32;
	let mut v247: u32;
	let mut v252: u32;
	let mut v256: u32;
	let mut v257: u32;
	let mut v264: u32;
	let mut v265: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v131: u32;
	let mut v132: u32;
	let mut v261: bool;
	let mut v266: u32;
	let mut v267: u32;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v273: u32;
	let mut v155: u32;
	let mut v157: bool;
	let mut v160: bool;
	let mut v161: bool;
	let mut v145: u32;
	let mut v146: u32;
	let mut v167: u32;
	let mut v172: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v183: u32;
	let mut v184: u32;
	let mut v148: u32;
	let mut v201: u32;
	let mut v149: bool;
	let mut v193: u32;
	let mut v194: u32;
	let mut v197: bool;
	'b4: {
		v2 = k;
		v9 = 0u32;
		v15 = false;
		v17 = (0u32 < a1);
		if v17 {
			v19 = 0u32;
			'l3: loop {
				v24 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(v19)).wrapping_add(8u32) as u64)));
				v25 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v24 as u64)) as *mut u32).write_unaligned(((v25 & ((!4u32)))));
				v29 = any(&v2);
				if v29 {
					v33 = v19.wrapping_add(1u32);
					if v29 {
						if ((v33 < a1)) {
							v19 = v33;
							continue 'l3;
						} else {
							(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
							break 'b4;
						}
					} else {
						(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
						break 'b4;
					}
				} else {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
					break 'b4;
				}
			}
		} else {
			(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v49 = if any(&v2) { false } else { v41 };
			v50 = any(&v2);
			if v50 {
				if v17 {
					(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (0u32, v42, v43, v44, v45, v46, v47, v48, v49);
					'l16: loop {
						'b24: {
							v63 = 1200u32.wrapping_add(16u32.wrapping_mul(v53));
							v67 = (((a0.wrapping_add(((v63.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v68 = (v67 == 0u32);
							if v68 {
								v94 = (((a0.wrapping_add(((v63.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v96 = if any(&v2) { ((v94 > 0u32)) } else { v68 };
								v99 = v96;
								break 'b24;
							} else {
								v99 = v68;
								break 'b24;
							}
						}
						'b32: {
							v100 = if any(&v2) { v99 } else { v54 };
							if ((!v100)) {
								(v83, v84, v85, v86, v87, v88, v89) = (v55, v56, v57, v58, v59, v60, v61);
								break 'b32;
							} else {
								v106 = a0.wrapping_add(((v63.wrapping_add(8u32) as u64)));
								v107 = (((v106 as u64)) as *const u32).read_unaligned();
								v108 = if any(&v2) { v107 } else { v55 };
								if ((((v108 & 4u32)) != 0u32)) {
									(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
									break 'b32;
								} else {
									if v50 {
										v116 = (((a0.wrapping_add(((v63 as u64))) as u64)) as *const u32).read_unaligned();
										v121 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v116)) as u64))) as u64)) as *const u32).read_unaligned();
										v125 = (((a0.wrapping_add(((v121.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v126 = if any(&v2) { v125 } else { v56 };
										if v50 {
											if v17 {
												(v129, v130, v131, v132) = (0u32, v57, v58, v59);
												'l55: loop {
													'b62: {
														v134 = 1200u32.wrapping_add(16u32.wrapping_mul(v129));
														v138 = (((a0.wrapping_add(((v134.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v139 = (v138 == 0u32);
														if v139 {
															v155 = (((a0.wrapping_add(((v134.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v157 = if any(&v2) { ((v155 > 0u32)) } else { v139 };
															v160 = v157;
															break 'b62;
														} else {
															v160 = v139;
															break 'b62;
														}
													}
													'b67: {
														v161 = if any(&v2) { v160 } else { v130 };
														if ((!v161)) {
															(v145, v146) = (v131, v132);
															break 'b67;
														} else {
															'b74: {
																v167 = (((a0.wrapping_add(((v134 as u64))) as u64)) as *const u32).read_unaligned();
																v172 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v167)) as u64))) as u64)) as *const u32).read_unaligned();
																v176 = (((a0.wrapping_add(((v172.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v177 = if any(&v2) { v176 } else { v131 };
																if ((v177 != a3)) {
																	v183 = (((a0.wrapping_add(((v134.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v184 = if any(&v2) { v183 } else { v132 };
																	if ((((v184 & 4u32)) == 0u32)) {
																		(v145, v146) = (v177, v184);
																		break 'b67;
																	} else {
																		v148 = v184;
																		break 'b74;
																	}
																} else {
																	v148 = v132;
																	break 'b74;
																}
															}
															v149 = i7c1f0b1b1f699471(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v129, v126);
															if ((!v149)) {
																(v145, v146) = (v177, v148);
																break 'b67;
															} else {
																if v50 {
																	v193 = (((v106 as u64)) as *const u32).read_unaligned();
																	v194 = if any(&v2) { v193 } else { v60 };
																	(((v106 as u64)) as *mut u32).write_unaligned(((v194 | 4u32)));
																	v197 = if any(&v2) { true } else { v61 };
																	(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v177, v148, v194, v197);
																	break 'b32;
																} else {
																	(v145, v146) = (v177, v148);
																	break 'b67;
																}
															}
														}
													}
													if v50 {
														v201 = if any(&v2) { v129.wrapping_add(1u32) } else { v129 };
														if v50 {
															if ((v201 < a1)) {
																(v129, v130, v131, v132) = (v201, v161, v145, v146);
																continue 'l55;
															} else {
																(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
																break 'b32;
															}
														} else {
															(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
															break 'b32;
														}
													} else {
														(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
														break 'b32;
													}
												}
											} else {
												(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
												break 'b32;
											}
										} else {
											(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
											break 'b32;
										}
									} else {
										(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
										break 'b32;
									}
								}
							}
						}
						if v50 {
							v210 = if any(&v2) { v53.wrapping_add(1u32) } else { v53 };
							if v50 {
								if ((v210 < a1)) {
									(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (v210, v100, v83, v84, v85, v86, v87, v88, v89);
									continue 'l16;
								} else {
									(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
									break 'b13;
								}
							} else {
								(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
								break 'b13;
							}
						} else {
							(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
							break 'b13;
						}
					}
				} else {
					(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
					break 'b13;
				}
			} else {
				(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
				break 'b13;
			}
		}
		'b23: {
			if v50 {
				if v70 {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (v70, v71, v72, v73, v74, v75, v76, v77);
					continue 'l4;
				} else {
					break 'b23;
				}
			} else {
				break 'b23;
			}
		}
		'b31: {
			if v50 {
				if v50 {
					if v17 {
						(v226, v227, v228, v229, v230) = (0u32, v9, v9, false, v9);
						'l41: loop {
							'b54: {
								v232 = 1200u32.wrapping_add(16u32.wrapping_mul(v226));
								v235 = a0.wrapping_add(((v232.wrapping_add(8u32) as u64)));
								v236 = (((v235 as u64)) as *const u32).read_unaligned();
								v237 = if any(&v2) { v236 } else { v227 };
								if ((((v237 & 4u32)) != 0u32)) {
									v247 = (((a0.wrapping_add(((v232 as u64))) as u64)) as *const u32).read_unaligned();
									v252 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v247)) as u64))) as u64)) as *const u32).read_unaligned();
									v256 = (((a0.wrapping_add(((v252.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v257 = if any(&v2) { v256 } else { v228 };
									if ((v257 == a4)) {
										v261 = if any(&v2) { true } else { v229 };
										(v264, v265) = (v257, v261);
										break 'b54;
									} else {
										(v264, v265) = (v257, v229);
										break 'b54;
									}
								} else {
									(v264, v265) = (v228, v229);
									break 'b54;
								}
							}
							v266 = (((v235 as u64)) as *const u32).read_unaligned();
							v267 = if any(&v2) { v266 } else { v230 };
							(((v235 as u64)) as *mut u32).write_unaligned(((v267 & ((!4u32)))));
							if v50 {
								v273 = if any(&v2) { v226.wrapping_add(1u32) } else { v226 };
								if v50 {
									if ((v273 < a1)) {
										(v226, v227, v228, v229, v230) = (v273, v237, v264, v265, v267);
										continue 'l41;
									} else {
										v224 = v265;
										break 'b31;
									}
								} else {
									v224 = v265;
									break 'b31;
								}
							} else {
								v224 = v265;
								break 'b31;
							}
						}
					} else {
						v224 = false;
						break 'b31;
					}
				} else {
					v224 = false;
					break 'b31;
				}
			} else {
				v224 = v15;
				break 'b31;
			}
		}
		return v224;
	}
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia88d6bc09ef1a361(cx: Cx) {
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
	icc3597f7b3e3114f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia90c890443be2eb4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i830366d001da928b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i830366d001da928b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, splat(a1 as u32));
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `merge_encplan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia92b6f7651f5ec3d(cx: Cx) {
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
	i101517e3d4f2354b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_few_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia92de719f444c52f(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<1> {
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

/// `wv_given`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9481a04002fa6f6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v113: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v159: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v193: R<1>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v234: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v28 = (l64(a0)[first(&v4) & 15] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v4, v30);
		v32 = (l64(a1)[first(&v4) & 15] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v4, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = add64(a0, splat64(184u64 as u64));
				v40 = lda_u64(v39, v4);
				v41 = add64(a0, splat64(176u64 as u64));
				v42 = lda_u64(v41, v4);
				v46 = lda_u32(add64(v42, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v47 = ie8e579b2d0c171e0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v40, v46);
				v48 = ceq_r(v47, splat(4294967295u32 as u32));
				v49 = v48;
				v50 = bic_r(v4, v49);
				v51 = any(&v50);
				if v51 {
					v57 = add64(a0, splat64(192u64 as u64));
					v58 = lda_u64(v57, v50);
					v59 = lda_u64(v57, v50);
					v61 = lda_u32(add64(a0, splat64(200u64 as u64)), v50);
					v63 = lda_u32(add64(v59, splat64(324u64 as u64)), v50);
					v70 = lda_u32(add64(v58, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, v61), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v77 = lda_u32(add64(a1, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v70), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v79 = bsl_r(v50, cne_r(v77, v47), v48);
					v82 = v79;
					break 'b6;
				} else {
					v82 = v48;
					break 'b6;
				}
			}
			'b9: {
				v83 = v82;
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = add64(a0, splat64(192u64 as u64));
					v89 = lda_u64(v88, v84);
					v90 = lda_u64(v88, v84);
					v92 = lda_u32(add64(a0, splat64(200u64 as u64)), v84);
					v94 = lda_u32(add64(v90, splat64(324u64 as u64)), v84);
					v101 = lda_u32(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v94, v92), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v84);
					v102 = ib887fd24f1566f92(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v84, v87, v101);
					v104 = bsl_r(v84, ceq_r(v102, R([vdupq_n_u32(0); 1])), v82);
					v107 = v104;
					break 'b9;
				} else {
					v107 = v82;
					break 'b9;
				}
			}
			v108 = v107;
			v109 = and_r(v4, v108);
			v110 = bic_r(v4, v109);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(v39, v110);
				v120 = lda_u32(add64(v113, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v47), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
				v121 = add64(a0, splat64(192u64 as u64));
				v122 = lda_u64(v121, v110);
				v123 = lda_u64(v121, v110);
				v125 = lda_u32(add64(a0, splat64(200u64 as u64)), v110);
				v127 = lda_u32(add64(v123, splat64(324u64 as u64)), v110);
				v134 = lda_u32(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v127, v125), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
				v136 = ceq_r(v120, splat(4294967295u32 as u32));
				v137 = and_r(v110, v136);
				v138 = orr_r(v109, v137);
				v139 = bic_r(v110, v138);
				v140 = any(&v139);
				if v140 {
					(v145, v146, v147, v148, v149, v150, v151) = (v139, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v138, splat64(v27 as u64));
					'l14: loop {
						'b19: {
							v152 = any(&v145);
							if v152 {
								v159 = lda_u64(v41, v145);
								v163 = lda_u32(add64(v159, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v145);
								v164 = bsl_r(v145, v163, v147);
								v166 = clt_r(v146, v164);
								v167 = and_r(v145, v166);
								v168 = any(&v167);
								if v168 {
									'b22: {
										v175 = bsl_r(v167, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v146)))), v148);
										v176 = lda_u64(v41, v167);
										v179 = lda_u32(add64(v176, cat_w(v175, R([vdupq_n_u32(0); 1]))), v167);
										v180 = ceq_r(v179, splat(3u32 as u32));
										v181 = v180;
										v182 = and_r(v167, v181);
										v183 = any(&v182);
										if v183 {
											v186 = lda_u64(v39, v182);
											v187 = i01dd20f47bc22312(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v182, a0, v186, v47, v120, v134, v146);
											v188 = lda_u64(v39, v182);
											v189 = lda_u64(v41, v182);
											v193 = lda_u32(add64(v189, cat_w(add_r(v175, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v182);
											v196 = i01dd20f47bc22312(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v182, a0, v188, v47, v120, v134, and_r(R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
											v198 = bsl_r(v182, ne64(v187, v196), v180);
											v201 = v198;
											break 'b22;
										} else {
											v201 = v180;
											break 'b22;
										}
									}
									'b27: {
										v202 = v201;
										v203 = and_r(v167, v202);
										v204 = bsl_r(v203, splat(if false { u32::MAX } else { 0 }), v149);
										v205 = orr_r(v150, v203);
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											'b28: {
												v209 = ceq_r(v179, splat(4u32 as u32));
												v211 = orr_r(v209, ceq_r(v179, splat(5u32 as u32)));
												v212 = v211;
												v213 = and_r(v206, v212);
												v214 = any(&v213);
												if v214 {
													v223 = lda_u64(v39, v213);
													v224 = i01dd20f47bc22312(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v213, a0, v223, v47, v120, v134, v146);
													v225 = lda_u64(v41, v213);
													v229 = lda_u32(add64(v225, cat_w(add_r(v175, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v230 = cat_w(v229, R([vdupq_n_u32(0); 1]));
													v234 = lda_u32(add64(v225, cat_w(add_r(v175, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v239 = bsl_w(v213, orr_r(v230, shl64(cat_w(v234, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v151);
													v241 = bsl_r(v213, ne64(v224, v239), v211);
													(v244, v245) = (v241, v239);
													break 'b28;
												} else {
													(v244, v245) = (v211, v151);
													break 'b28;
												}
											}
											v246 = v244;
											v247 = and_r(v206, v246);
											v248 = bsl_r(v247, splat(if false { u32::MAX } else { 0 }), v204);
											v249 = orr_r(v205, v247);
											(v217, v218, v219) = (v249, v248, v245);
											break 'b27;
										} else {
											(v217, v218, v219) = (v205, v204, v151);
											break 'b27;
										}
									}
									v220 = bic_r(v167, v217);
									v221 = any(&v220);
									if v221 {
										v252 = bsl_r(v220, add_r(v146, splat(1u32 as u32)), v146);
										(v145, v146, v147, v148, v149, v150, v151) = (v220, v252, v164, v175, v218, v217, v219);
										continue 'l14;
									} else {
										(v154, v155) = (v217, v218);
										break 'b19;
									}
								} else {
									(v154, v155) = (v150, v149);
									break 'b19;
								}
							} else {
								(v154, v155) = (v150, v149);
								break 'b19;
							}
						}
						v156 = bic_r(v139, v154);
						v157 = bsl_r(v156, splat(if true { u32::MAX } else { 0 }), v155);
						v55 = v157;
						break 'b5;
					}
				} else {
					v55 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = ie5dad78fe50562f0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v28, v32, a2);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9a1975db6c7aec2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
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
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: u32;
	let mut v57: u32;
	let mut v64: u32;
	let mut v80: R<1>;
	let mut v68: bool;
	let mut v70: u32;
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
						v66 = 0u32;
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v64 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v57.wrapping_mul(a1).wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, splat(v66 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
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
	{ let i = words1(v34); stj_u32(v2, mul_r(splat(((v44 as i32)) as u32), a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words1(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9b9fe50f3248f9d(cx: Cx) {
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
	i794196d981ec9e05(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `order_fences_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9c42055ced935ec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v105: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	v4 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v4, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v4, v94);
		v96 = bic_r(v4, v95);
		v97 = any(&v96);
		if v97 {
			v108 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v109 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i883b7a044578fc2e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v63, v66);
			v111 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v96, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v96, 144);
			v115 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20092), 144);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20092)) as *const u8, iota(0), 144);
			v120 = add_r(v118, mul_r(splat(8u32 as u32), v77));
			v122 = add64(splat64(v116 as u64), cat_w(v120, R([vdupq_n_u32(0); 1])));
			v123 = fla((cx.fp as u64).wrapping_add(20088), 144);
			v124 = ld_u32(((cx.fp as u64).wrapping_add(20088)) as *const u8, iota(0), 144);
			v127 = add_r(v124, mul_r(mul_r(splat(4u32 as u32), v77), splat(64u32 as u32)));
			v130 = ld_u32((0u64.wrapping_add((v116 as u64))) as *const u8, ix_on(v96, v127), 1);
			v131 = fla((cx.fp as u64).wrapping_add(20048), 144);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(20048)) as *const u8, iota(0), 144);
			v133 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v108, v130, v132);
			{ let i = words1(v120); stj_u64(v96, v133, |j| ((0u64.wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa45e6f66488ab1c(cx: Cx, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa6ebe76bb7d75bf(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v16: u8;
	let mut v18: R<1>;
	let mut v19: u8;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v35: u8;
	let mut v39: u8;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v56: u8;
	let mut v57: u8;
	let mut v60: u64;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v80: u64;
	let mut v83: u64;
	v3 = k;
	v6 = 0u64;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = 0u8;
	(v18, v19, v20, v21, v22, v23) = (v3, v16, 0u32, 0u64, v6, v7);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(8u64);
			v25 = (((base_on(&v18, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((base_on(&v18, (a0.wrapping_add(12u64) as u64)) as u64)) as *const u32).read_unaligned();
			if ((v25 >= v27)) {
				if any(&v18) { (((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8)); }
				v35 = if any(&v18) { 0u8 } else { v19 };
				v39 = v35;
				break 'b4;
			} else {
				v37 = any(&v18);
				if v37 {
					v50 = (((a0 as u64)) as *const u64).read_unaligned();
					v51 = (((v24 as u64)) as *const u32).read_unaligned();
					(((v24 as u64)) as *mut u32).write_unaligned(v51.wrapping_add(1u32));
					v56 = (((v50.wrapping_add(((v51 as u64))) as u64)) as *const u8).read_unaligned();
					v57 = if any(&v18) { v56 } else { v19 };
					v39 = v57;
					break 'b4;
				} else {
					v39 = v19;
					break 'b4;
				}
			}
		}
		'b9: {
			v40 = (v39 as u32);
			v42 = (((v40 & 127u32)) as u64);
			v45 = (v21 | v42.wrapping_shl(((v20 as u64)) as u32));
			v46 = if any(&v18) { v45 } else { v21 };
			if ((((v40 & 128u32)) == 0u32)) {
				v60 = if any(&v18) { v45 } else { v22 };
				v61 = orr_r(v23, v18);
				(v64, v65) = (v61, v60);
				break 'b9;
			} else {
				(v64, v65) = (v23, v22);
				break 'b9;
			}
		}
		'b14: {
			v66 = bic_r(v18, v64);
			v67 = any(&v66);
			if v67 {
				v70 = if any(&v66) { v20.wrapping_add(7u32) } else { v20 };
				if v67 {
					if ((v70 < 64u32)) {
						(v18, v19, v20, v21, v22, v23) = (v66, v39, v70, v46, v65, v64);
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
		'b19: {
			v30 = bic_r(v3, v64);
			v31 = any(&v30);
			if v31 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v80 = if any(&v30) { 0u64 } else { v65 };
				v83 = v80;
				break 'b19;
			} else {
				v83 = v65;
				break 'b19;
			}
		}
		return v83;
	}
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa9fc445aaeb43db(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = iab27247c89a3c7da(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaac7dd73f2b3798d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i3d344a122c21cdc0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = i3d344a122c21cdc0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = ibc8c256cc8e7188f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaadeb0b4a9a29a4c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v3 = k;
		v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (a3 as u64);
		v21 = (((a2 & 63u32)) as u64);
		v24 = (v19.wrapping_shr(v21 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v26 = 63u32.wrapping_sub(((v24 as u32)));
		v32 = v19.wrapping_sub(1u64.wrapping_shl(((((v26 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v21 as u32));
		v33 = a2.wrapping_add(v26);
		v35 = v33.wrapping_add(((18446744073709551614u64 as u32)));
		v36 = (v35 & 63u32);
		v39 = (v32.wrapping_shr(((v36 as u64)) as u32) as u32);
		v41 = v26.wrapping_shl(2u32 as u32).wrapping_add(v39);
		if ((v36 < 32u32)) {
			v45 = 1u32.wrapping_shl(((v35 & 31u32)) as u32);
			v48 = v45;
			break 'b3;
		} else {
			v48 = 0u32;
			break 'b3;
		}
	}
	v50 = v48.wrapping_add(((18446744073709551615u64 as u32)));
	v52 = (((v32 as u32)) & v50);
	v58 = (((a0.wrapping_add(((a1.wrapping_add(v41.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v59 = a1.wrapping_add(v58);
	return v59.wrapping_add(v52.wrapping_mul(v18));
}

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab011f512b304967(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = i314d9c6fee353b54(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab11435516a6ed12(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u32) -> bool {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v38: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v43: u32;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v71: u64;
	let mut v74: bool;
	let mut v54: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: bool;
	'b3: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = icd1307a9823206bf(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		if ((v22 == 4294967295u32)) {
			v38 = false;
			break 'b3;
		} else {
			'b7: {
				v27 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v28 = ia20bfae6ce418044(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 5u32, 0u64);
				v31 = v27.wrapping_add(((((v28 as i64)) as u32)));
				v32 = ia20bfae6ce418044(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 3u32, 0u64);
				v35 = v31.wrapping_add(((((v32 as i64)) as u32)));
				if ((v31 < v35)) {
					(v40, v41) = (v31, v35);
					'l6: loop {
						'b12: {
							v43 = v40.wrapping_add(v41).checked_div(2u32).unwrap_or(0);
							if ((v21 != 0u64)) {
								{ let b = bits(&v3); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
								break 'b12;
							} else {
								break 'b12;
							}
						}
						'b15: {
							v54 = ia20bfae6ce418044(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v43, 1u32, 0u64);
							if ((((((v54 as i64)) as u32)) < a2)) {
								v59 = v43.wrapping_add(1u32);
								(v62, v63) = (v59, v41);
								break 'b15;
							} else {
								(v62, v63) = (v40, v43);
								break 'b15;
							}
						}
						v64 = any(&v3);
						if v64 {
							if ((v62 < v63)) {
								(v40, v41) = (v62, v63);
								continue 'l6;
							} else {
								v46 = v62;
								break 'b7;
							}
						} else {
							v46 = v62;
							break 'b7;
						}
					}
				} else {
					v46 = v31;
					break 'b7;
				}
			}
			v47 = (v46 < v35);
			if v47 {
				v71 = ia20bfae6ce418044(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v46, 1u32, 0u64);
				v74 = (((((v71 as i64)) as u32)) == a2);
				v38 = v74;
				break 'b3;
			} else {
				v38 = v47;
				break 'b3;
			}
		}
	}
	return v38;
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab27247c89a3c7da(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v53: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u32;
	let mut v61: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		i00cc43451ce400ea(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25088);
		v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (cx.fp as u64).wrapping_add(28416);
		i258f5fb36fe247fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v31, v9, v36);
		v39 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v39 as u64) as *const u8, (v37 as u64) as *mut u8, 104);
		core::ptr::copy((v37 as u64) as *const u8, (v28 as u64) as *mut u8, 104);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v43 = (((v32 as u64)) as *const u64).read_unaligned();
		v45 = (((v43.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v45 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			v49 = (cx.fp as u64).wrapping_add(25188);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			if ((v50 != 0u32)) {
				v55 = (((v28 as u64)) as *const u64).read_unaligned();
				v56 = (cx.fp as u64).wrapping_add(25148);
				v57 = (((v56 as u64)) as *const u32).read_unaligned();
				v61 = (((v55.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v53 = v61;
				break 'b3;
			} else {
				v53 = 0u32;
				break 'b3;
			}
		}
	}
	return v53;
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5130c6c7bdf47a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v10 = i22c1c3052a9a329b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<1, 2>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<1, 2>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab615aa08b383605(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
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

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabd3a9c36f95da32(cx: Cx) {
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
	i9fff6192e83e1651(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}


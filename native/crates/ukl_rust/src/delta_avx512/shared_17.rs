//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_xany`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29aa82ac80dd4359(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	'b5: {
		v3 = k;
		v15 = (l64(a0)[first(&v3)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v24 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
			v28 = lda_u32(add64(v24, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v29 = ie60b68e2575bb58b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v22, v28);
			v31 = ceq_r(v29, splat(4294967295u32 as u32));
			v32 = and_r(v3, v31);
			v33 = bic_r(v3, v32);
			v34 = any(&v33);
			if v34 {
				v40 = add64(a0, splat64(192u64 as u64));
				v41 = lda_u64(v40, v33);
				v42 = lda_u64(v40, v33);
				v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v33);
				v46 = lda_u32(add64(v42, splat64(324u64 as u64)), v33);
				v53 = lda_u32(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v33);
				v55 = i52d1e92cd3421eb6(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v33, a0, v29, splat(a2 as u32), v53);
				v57 = ceq_r(v55, splat(4294967295u32 as u32));
				v58 = and_r(v33, v57);
				v59 = orr_r(v32, v58);
				v60 = bic_r(v33, v59);
				v61 = any(&v60);
				if v61 {
					'b10: {
						v64 = fla(cx.fp as u64 + 9984, 368);
						v65 = fla(cx.fp as u64 + 21760, 368);
						v66 = (l64(a0)[first(&v60)] as u64);
						v68 = eq64(a0, splat64(v66 as u64));
						v69 = bic_r(v60, v68);
						v70 = any(&v69);
						if v70 {
							i8603e9ba6286fe03(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v60, a0, a1, v29, v55);
							v74 = fla(cx.fp as u64 + 69120, 368);
							cpy(at((cx.fp as u64 + 21760), iota(0), 368), at((cx.fp as u64 + 69120), iota(0), 368), &v60, 368);
							break 'b10;
						} else {
							ibd4e19bb254bc060(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v60, v66, a1, v29, v55);
							v78 = fla(cx.fp as u64 + 69120, 368);
							cpy(at((cx.fp as u64 + 21760), iota(0), 368), at((cx.fp as u64 + 69120), iota(0), 368), &v60, 368);
							break 'b10;
						}
					}
					cpy(at((cx.fp as u64 + 9984), iota(0), 368), at((cx.fp as u64 + 21760), iota(0), 368), &v60, 368);
					v82 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v60, v64);
					(v84, v85, v86, v87) = (v60, v82, splat(if false { u32::MAX } else { 0 }), v59);
					'l11: loop {
						'b16: {
							v88 = any(&v84);
							if v88 {
								v96 = cne_r(v85, splat(4294967295u32 as u32));
								v97 = and_r(v84, v96);
								v98 = any(&v97);
								if v98 {
									v101 = ie227fe46180e0335(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v97, a0, a1, v29, v55, v85);
									v102 = v101;
									v103 = and_r(v97, v102);
									v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v86);
									v105 = orr_r(v87, v103);
									v106 = bic_r(v97, v105);
									v107 = any(&v106);
									if v107 {
										v110 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v106, v64);
										v111 = bsl_r(v106, v110, v85);
										(v84, v85, v86, v87) = (v106, v111, v104, v105);
										continue 'l11;
									} else {
										(v90, v91) = (v105, v104);
										break 'b16;
									}
								} else {
									(v90, v91) = (v87, v86);
									break 'b16;
								}
							} else {
								(v90, v91) = (v87, v86);
								break 'b16;
							}
						}
						v92 = bic_r(v60, v90);
						v93 = bsl_r(v92, splat(if false { u32::MAX } else { 0 }), v91);
						v38 = v93;
						break 'b5;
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
			v36 = i32298adeac6f605d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v15, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29ea98d821d1d916(cx: Cx) {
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
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v184: u32;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<1>;
	let mut v189: u32;
	let mut v193: bool;
	let mut v199: u32;
	let mut v200: u32;
	let mut v210: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v207: u32;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: u32;
	let mut v224: u32;
	let mut v225: u32;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: R<1>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: u64;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: u32;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v272: R<2>;
	let mut v277: R<1>;
	let mut v278: u32;
	let mut v275: R<2>;
	let mut v311: R<1>;
	let mut v312: u32;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: u32;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: u32;
	let mut v270: R<1>;
	let mut v293: R<1>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v302: R<2>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v309: bool;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v431: u32;
	let mut v433: u32;
	let mut v434: R<1>;
	let mut v439: R<1>;
	let mut v443: u32;
	let mut v445: u32;
	let mut v446: R<1>;
	let mut v451: R<1>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: u32;
	let mut v460: u32;
	let mut v461: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v357: R<1>;
	let mut v358: u32;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v368: u32;
	let mut v372: R<2>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v412: u32;
	let mut v387: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v396: R<2>;
	let mut v400: u32;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v403: u32;
	let mut v404: u32;
	let mut v407: u64;
	let mut v408: u32;
	let mut v410: u32;
	let mut v423: u32;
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
		v54 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v94 = (cx.fp as u64 + 60416);
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v16, v14, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v16, v14, v97);
			v105 = v12.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v13.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v15.wrapping_add(v114);
			v116 = v16.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v43.wrapping_add(0u64);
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
		v133 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			'b28: {
				v164 = (((v105.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v91, v164);
				v166 = (cx.fp as u64 + 43520);
				{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v166 as u64) as *mut u8, 176); }
				v168 = (((v108 as u64)) as *const u64).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v10, v166, ((v168 as u32)));
				v172 = (((v105.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v173 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v91, v172);
				v175 = (((v170.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v176 = (v175 as u32);
				v180 = v165.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v176)) as u64)));
				v181 = (((v180 as u64)) as *const u32).read_unaligned();
				v184 = 420u32.wrapping_add(4u32.wrapping_mul(v176.wrapping_add(1u32)));
				if ((v181 > 0u32)) {
					v189 = v181;
					break 'b28;
				} else {
					v189 = 1u32;
					break 'b28;
				}
			}
			v193 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v116, 2u32, ((v184.wrapping_add(44u32.wrapping_mul(v189)) as u64)));
			if ((!v193)) {
				return;
			} else {
				'b34: {
					if ((0u32 < v117)) {
						(v199, v200) = (0u32, 0u32);
						'l33: loop {
							v205 = (((v165.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v199)) as u64))) as u64)) as *const u32).read_unaligned();
							v206 = v200.wrapping_add(v205);
							v207 = v199.wrapping_add(1u32);
							if ((v207 < v117)) {
								(v199, v200) = (v207, v206);
								continue 'l33;
							} else {
								v210 = v206;
								break 'b34;
							}
						}
					} else {
						v210 = 0u32;
						break 'b34;
					}
				}
				v211 = fla(cx.fp as u64 + 30720, 168);
				v212 = fla(cx.fp as u64 + 36096, 168);
				i712642a72949ab41(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v91, v170, v173, v117);
				v214 = fla(cx.fp as u64 + 55296, 168);
				cpy(at((cx.fp as u64 + 36096), iota(0), 168), at((cx.fp as u64 + 55296), iota(0), 168), &v10, 168);
				cpy(at((cx.fp as u64 + 30720), iota(0), 168), at((cx.fp as u64 + 36096), iota(0), 168), &v10, 168);
				v217 = ibd84c6eacd6b073d(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v91, v170, v117);
				if ((0u32 < v217)) {
					(v224, v225) = (0u32, v210);
					'l39: loop {
						'b44: {
							v226 = add_r(splat(v224 as u32), v89);
							v227 = clt_r(v226, splat(v217 as u32));
							v228 = v227;
							v229 = any(&v228);
							if v229 {
								'b45: {
									v233 = cne_r(v226, splat(0u32 as u32));
									v234 = v233;
									v235 = and_r(v228, v234);
									v236 = any(&v235);
									if v236 {
										v249 = add64(v211, splat64(8u64 as u64));
										v250 = ld_u64(((cx.fp as u64 + 30720).wrapping_add(8u64)) as *const u8, iota(0), 168);
										v251 = (((cx.fp as u64 + 30720).wrapping_add(8u64).wrapping_add(first(&v235) as u64 * 168)) as *const u64).read_unaligned();
										v252 = add64(v211, splat64(32u64 as u64));
										v253 = ld_u64(((cx.fp as u64 + 30720).wrapping_add(8u64)) as *const u8, iota(0), 168);
										v254 = (((cx.fp as u64 + 30720).wrapping_add(8u64).wrapping_add(first(&v235) as u64 * 168)) as *const u64).read_unaligned();
										v255 = i158229ebc2baf51a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v235, splat64(v251 as u64), v252, splat64(v254 as u64), v226);
										v257 = bsl_r(v235, ceq_r(v255, splat(0u32 as u32)), v233);
										v260 = v257;
										break 'b45;
									} else {
										v260 = v233;
										break 'b45;
									}
								}
								'b52: {
									v261 = v260;
									v262 = and_r(v228, v261);
									v263 = any(&v262);
									if v263 {
										v265 = i5ffb5c8c1531bba7(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v262, v211, v226);
										v266 = bsl_r(v262, v265, v260);
										v269 = v266;
										break 'b52;
									} else {
										v269 = v260;
										break 'b52;
									}
								}
								v270 = bsl_r(v228, v269, v227);
								v239 = v270;
								break 'b44;
							} else {
								v239 = v227;
								break 'b44;
							}
						}
						'b57: {
							v240 = fla(cx.fp as u64 + 42496, 8);
							v241 = v239;
							v242 = bic_r(v10, v241);
							v243 = bsl_r(v242, splat(0u32 as u32), splat(1u32 as u32));
							v244 = and_r(v89, splat(15));
							v245 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-4))));
							v246 = v90.checked_div(16u32).unwrap_or(0);
							if ((v246 <= 1u32)) {
								v272 = fla(cx.fp as u64 + 45568, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
								(v277, v278) = (v243, 1u32);
								'l50: loop {
									v279 = { let v = words1(v277); let l = words1(splat(v278 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v280 = iota(cx.lid0 % 32);
									v282 = cge_r(v280, splat(v278 as u32));
									v283 = bic_r(v10, v282);
									v284 = bsl_r(v283, v277, v279);
									v286 = cge_r(v244, splat(v278 as u32));
									v288 = bsl_r(v286, add_r(v277, v284), v277);
									v289 = v278.wrapping_shl(1u32 as u32);
									if ((v289 < 16u32)) {
										(v277, v278) = (v288, v289);
										continue 'l50;
									} else {
										v293 = { let v = words1(v288); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v293; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
										v295 = fla(cx.fp as u64 + 45312, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v288, v243), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v298 = fla(cx.fp as u64 + 45316, 8);
										v299 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v300 = (((cx.fp as u64 + 45568).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v300 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v302 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v10, 8);
										break 'b57;
									}
								}
							} else {
								v275 = fla(cx.fp as u64 + 45568, 4);
								(v311, v312) = (v243, 1u32);
								'l51: loop {
									v313 = { let v = words1(v311); let l = words1(splat(v312 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v314 = iota(cx.lid0 % 32);
									v316 = cge_r(v314, splat(v312 as u32));
									v317 = bic_r(v10, v316);
									v318 = bsl_r(v317, v311, v313);
									v320 = cge_r(v244, splat(v312 as u32));
									v322 = bsl_r(v320, add_r(v311, v318), v311);
									v323 = v312.wrapping_shl(1u32 as u32);
									if ((v323 < 16u32)) {
										(v311, v312) = (v322, v323);
										continue 'l51;
									} else {
										'b62: {
											{ let v: R<1> = v322; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
											v329 = ceq_r(v244, splat(15u32 as u32));
											v330 = any(&v329);
											if v330 {
												v334 = add64(splat64(v43 as u64), mul64(cat_w(v245, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v335 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
												{ let i = words1(v245); stj_u32(v329, v335, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b62;
											} else {
												break 'b62;
											}
										}
										'b76: {
											if ((v246 <= 16u32)) {
												v343 = clt_r(v244, splat(v246 as u32));
												v344 = bic_r(v10, v343);
												v348 = ld_u32(base_on(&v343, 0u64.wrapping_add((v43 as u64))), ix_on(v343, v244), 4);
												v349 = bsl_r(v344, splat(0u32 as u32), v348);
												(v357, v358) = (v349, 1u32);
												'l68: loop {
													v359 = { let v = words1(v357); let l = words1(splat(v358 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v361 = cge_r(v314, splat(v358 as u32));
													v362 = bic_r(v10, v361);
													v363 = bsl_r(v362, v357, v359);
													v365 = cge_r(v244, splat(v358 as u32));
													v367 = bsl_r(v365, add_r(v357, v363), v357);
													v368 = v358.wrapping_shl(1u32 as u32);
													if ((v368 < 16u32)) {
														(v357, v358) = (v367, v368);
														continue 'l68;
													} else {
														v372 = fla(cx.fp as u64 + 45312, 8);
														v373 = sub_r(v367, v349);
														v375 = { let v = words1(v373); let l = words1(and_r(v245, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v376 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v375, v376), v243), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v380 = fla(cx.fp as u64 + 45316, 8);
														v381 = { let v = words1(v367); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v381, |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b76;
													}
												}
											} else {
												'b75: {
													if v120 {
														'b79: {
															if v120 {
																if ((0u32 < v246)) {
																	(v403, v404) = (0u32, 0u32);
																	'l80: loop {
																		v407 = v43.wrapping_add((((v403 as u64)).wrapping_mul(4u64)));
																		v408 = (((v407 as u64)) as *const u32).read_unaligned();
																		(((v407 as u64)) as *mut u32).write_unaligned(v404);
																		v410 = v404.wrapping_add(v408);
																		if v120 {
																			v423 = v403.wrapping_add(1u32);
																			if v120 {
																				if ((v423 < v246)) {
																					(v403, v404) = (v423, v410);
																					continue 'l80;
																				} else {
																					v412 = v410;
																					break 'b79;
																				}
																			} else {
																				v412 = v410;
																				break 'b79;
																			}
																		} else {
																			v412 = v410;
																			break 'b79;
																		}
																	}
																} else {
																	v412 = 0u32;
																	break 'b79;
																}
															} else {
																v412 = 0u32;
																break 'b79;
															}
														}
														(((v43.wrapping_add((((v246 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v412);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v387 = fla(cx.fp as u64 + 45312, 8);
												v391 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v245, 4);
												v392 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v391, v392), v243), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v396 = fla(cx.fp as u64 + 45316, 8);
												v400 = (((v43.wrapping_add((((v246 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v400 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b76;
											}
										}
										v353 = fla(cx.fp as u64 + 45312, 8);
										v354 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v10, 8);
										break 'b57;
									}
								}
							}
						}
						'b63: {
							v305 = fla(cx.fp as u64 + 46592, 8);
							v306 = fla(cx.fp as u64 + 42752, 8);
							cpy(at((cx.fp as u64 + 42752), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v10, 8);
							cpy(at((cx.fp as u64 + 42496), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v10, 8);
							v309 = any(&v241);
							if v309 {
								v431 = (((v180 as u64)) as *const u32).read_unaligned();
								v433 = v184.wrapping_add(36u32.wrapping_mul(v431));
								v434 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v439 = add_r(splat(v433 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v225 as u32), v434)), splat(0u32 as u32))));
								{ let i = words1(v439); stj_u32(v241, splat(v117 as u32), |j| ((0u64.wrapping_add((v165 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v443 = (((v180 as u64)) as *const u32).read_unaligned();
								v445 = v184.wrapping_add(36u32.wrapping_mul(v443));
								v446 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v451 = add_r(splat(v445 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v225 as u32), v446)), splat(1u32 as u32))));
								{ let i = words1(v451); stj_u32(v241, v226, |j| ((0u64.wrapping_add((v165 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b63;
							} else {
								break 'b63;
							}
						}
						v457 = fla(cx.fp as u64 + 42500, 8);
						v458 = ld_u32(((cx.fp as u64 + 42500)) as *const u8, iota(0), 8);
						v459 = (((cx.fp as u64 + 42500).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
						v460 = v225.wrapping_add(v459);
						v461 = v224.wrapping_add(v90);
						if ((v461 < v217)) {
							(v224, v225) = (v461, v460);
							continue 'l39;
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
}

/// `kill_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a10f25d9ba16491(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = ica328f5e73150dc0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		i33b93b9d9cf4531c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a17651a9f5df96c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v65: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v13 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v16 = fla(cx.fp as u64 + 7680, 80);
	v17 = fla(cx.fp as u64 + 10240, 80);
	ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v13 as u32));
	v19 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v2, 80);
	(v23, v24, v25, v26) = (v2, splat(a1 as u32), splat(0u32 as u32), v9);
	'l1: loop {
		'b6: {
			v27 = fla(cx.fp as u64 + 7728, 80);
			v28 = ld_u32(((cx.fp as u64 + 7728)) as *const u8, iota(0), 80);
			v29 = fla(cx.fp as u64 + 7724, 80);
			v30 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
			v31 = sub_r(v28, v30);
			v32 = ic1966bf68aac5a23(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v16);
			v33 = add_r(v31, v32);
			v34 = clt_r(v24, v33);
			v35 = add_r(v25, splat(1u32 as u32));
			v38 = orr_r(v34, ceq_r(v35, splat(v15 as u32)));
			v39 = and_r(v23, v38);
			v40 = any(&v39);
			if v40 {
				'b7: {
					(((a3 as u64)) as *mut u8).write_unaligned(((words1(cge_r(v24, v31))[last(&v39)] != 0) as u8));
					v44 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
					if v44 {
						v51 = fla(cx.fp as u64 + 7696, 80);
						v52 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v53 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v55 = lda_u32(add64(v53, splat64(8u64 as u64)), v39);
						v58 = i04dabbe0ba656bcd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v39, v52, 0u32, sub_r(add_r(v55, v24), v31), splat(1u32 as u32), 0u64);
						v60 = lo::<1, 2>(v58);
						v65 = v60;
						break 'b7;
					} else {
						v62 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
						v63 = add_r(v62, v24);
						v65 = v63;
						break 'b7;
					}
				}
				(((a2 as u64)) as *mut u32).write_unaligned((words1(v65)[last(&v39)] as u32));
				v67 = fla(cx.fp as u64 + 16384, 80);
				cpy(at((cx.fp as u64 + 16384), iota(0), 80), at((cx.fp as u64 + 7680), iota(0), 80), &v39, 80);
				v69 = orr_r(v26, v39);
				v47 = v69;
				break 'b6;
			} else {
				v47 = v26;
				break 'b6;
			}
		}
		'b10: {
			v48 = bic_r(v23, v47);
			v49 = any(&v48);
			if v49 {
				v72 = bsl_r(v48, sub_r(v24, v33), v24);
				v73 = fla(cx.fp as u64 + 7732, 80);
				v74 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
				v75 = fla(cx.fp as u64 + 13568, 80);
				ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v48, a0, v74);
				cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v48, 80);
				cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 13568), iota(0), 80), &v48, 80);
				v81 = v72;
				break 'b10;
			} else {
				v81 = v24;
				break 'b10;
			}
		}
		if v49 {
			v83 = bsl_r(v48, v35, v25);
			if v49 {
				(v23, v24, v25, v26) = (v48, v81, v83, v47);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_estimate`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a22520c3af79eb6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v8: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = i5de6eadad5c850a4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v36, cat_w(a1, R([vdupq_n_u32(0); 1])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, bsl_w(v37, { let w0 = l64(v73); let w1 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `wv_px_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a2460c34f1a4bb9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: bool;
	let mut v38: R<1>;
	let mut v55: bool;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v58: bool;
	let mut v61: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v67: bool;
	let mut v65: bool;
	let mut v103: u32;
	let mut v68: bool;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: bool;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v72: bool;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v91: bool;
	let mut v97: bool;
	let mut v95: bool;
	let mut v98: bool;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		if ((0u32 <= a3)) {
			(v18, v19, v20, v21) = (v3, 0u32, v15, v11);
			'l3: loop {
				'b9: {
					v22 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, v19);
					v24 = (((base_on(&v18, (a0.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
					v29 = (((base_on(&v18, (a0.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v33 = (((base_on(&v18, (a0.wrapping_add(((v29.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v34 = any(&v18);
					if v34 {
						'b12: {
							v55 = (1u32 < v33);
							if v55 {
								'b15: {
									v58 = (v19 < a3);
									if v58 {
										v67 = v58;
										break 'b15;
									} else {
										v65 = if any(&v18) { ((1u32 < a4)) } else { v58 };
										v67 = v65;
										break 'b15;
									}
								}
								v68 = if any(&v18) { v67 } else { v55 };
								v61 = v68;
								break 'b12;
							} else {
								v61 = v55;
								break 'b12;
							}
						}
						if v61 {
							(v43, v44, v45, v46) = (v18, 1u32, v20, v21);
							'l20: loop {
								'b25: {
									v47 = if76b9a5a5321bbc6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, v19, v44);
									if ((v47 == a5)) {
										v72 = if any(&v43) { false } else { v45 };
										v73 = orr_r(v46, v43);
										(v76, v77) = (v73, v72);
										break 'b25;
									} else {
										(v76, v77) = (v46, v45);
										break 'b25;
									}
								}
								v78 = bic_r(v43, v76);
								v79 = any(&v78);
								if v79 {
									v82 = if any(&v78) { v44.wrapping_add(1u32) } else { v44 };
									if v79 {
										'b34: {
											v85 = (v82 < v33);
											if v85 {
												'b35: {
													v88 = (v19 < a3);
													if v88 {
														v97 = v88;
														break 'b35;
													} else {
														v95 = if any(&v78) { ((v82 < a4)) } else { v88 };
														v97 = v95;
														break 'b35;
													}
												}
												v98 = if any(&v78) { v97 } else { v85 };
												v91 = v98;
												break 'b34;
											} else {
												v91 = v85;
												break 'b34;
											}
										}
										if v91 {
											(v43, v44, v45, v46) = (v78, v82, v77, v76);
											continue 'l20;
										} else {
											(v50, v51) = (v76, v77);
											break 'b9;
										}
									} else {
										(v50, v51) = (v76, v77);
										break 'b9;
									}
								} else {
									(v50, v51) = (v76, v77);
									break 'b9;
								}
							}
						} else {
							(v50, v51) = (v21, v20);
							break 'b9;
						}
					} else {
						(v50, v51) = (v21, v20);
						break 'b9;
					}
				}
				v52 = bic_r(v18, v50);
				v53 = any(&v52);
				if v53 {
					v103 = if any(&v52) { v19.wrapping_add(1u32) } else { v19 };
					if v53 {
						if ((v103 <= a3)) {
							(v18, v19, v20, v21) = (v52, v103, v51, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v50, v51);
							break 'b4;
						}
					} else {
						(v36, v37) = (v50, v51);
						break 'b4;
					}
				} else {
					(v36, v37) = (v50, v51);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v11, v15);
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return (if any(&v38) { true } else { v37 });
}

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a395dbab0593862(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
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
		{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v54 as u64) as *mut u8, 16); }
		v56 = (cx.fp as u64 + 15872);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v56 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 13056).wrapping_add(40u64), iota(0), 88), [(v56 as u64); 16], &v4, 16);
		v59 = add64(v40, splat64(56u64 as u64));
		(((v49 as u64)) as *mut u64).write_unaligned(0u64);
		(((v52 as u64)) as *mut i64).write_unaligned(v43);
		{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v54 as u64) as *mut u8, 16); }
		v63 = (cx.fp as u64 + 16384);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v63 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 13056).wrapping_add(56u64), iota(0), 88), [(v63 as u64); 16], &v4, 16);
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
						ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v48, splat64(v98 as u64));
						v165 = fla(cx.fp as u64 + 23040, 16);
						cpy(at((cx.fp as u64 + 19712), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v4, 16);
						break 'b15;
					} else {
						i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v158, v98);
						v169 = (cx.fp as u64 + 23040);
						cpy(at((cx.fp as u64 + 19712), iota(0), 16), [(v169 as u64); 16], &v4, 16);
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
						i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v59, splat64(v110 as u64));
						v181 = fla(cx.fp as u64 + 23040, 16);
						cpy(at((cx.fp as u64 + 20224), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v4, 16);
						break 'b21;
					} else {
						iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v174, v110);
						v185 = (cx.fp as u64 + 23040);
						cpy(at((cx.fp as u64 + 20224), iota(0), 16), [(v185 as u64); 16], &v4, 16);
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
			v223 = i6ffaaa25d2af217f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, 0u32);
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
			v232 = i6ffaaa25d2af217f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, v35.wrapping_sub(1u32));
			v233 = i55659589d2c498d3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v230, v232, v35);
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

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aadf2710f245eab(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla(cx.fp as u64 + 8192, 368);
					v34 = lda_u32(v21, v26);
					v35 = fla(cx.fp as u64 + 19968, 368);
					v36 = (l64(a0)[first(&v26)] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words1(v34)[first(&v26)] as u32);
						ia11ebbaf5b63f788(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, a0, v43, 0u32, a1, 1u32, a2);
						v45 = fla(cx.fp as u64 + 63488, 368);
						cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v26, 368);
						break 'b8;
					} else {
						v48 = (words1(v34)[first(&v26)] as u32);
						i1969e2bf190b1530(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, v36, v48, 0u32, a1, 1u32, a2);
						v50 = fla(cx.fp as u64 + 63488, 368);
						cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v26, 368);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v26, 368);
				v54 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, v33);
				(v56, v57, v58, v59) = (v26, v54, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v60 = any(&v56);
						if v60 {
							v68 = cne_r(v57, splat(4294967295u32 as u32));
							v69 = and_r(v56, v68);
							v70 = any(&v69);
							if v70 {
								'b17: {
									v73 = lda_u32(v21, v69);
									v74 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v69, a0, v73, v57, splat(2u32 as u32));
									v75 = eq64(v74, a3);
									v76 = v75;
									v77 = and_r(v69, v76);
									v78 = any(&v77);
									if v78 {
										v81 = lda_u32(v21, v77);
										v82 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v77, a0, v81, v57, splat(3u32 as u32));
										v84 = bsl_r(v77, eq64(v82, a4), v75);
										v87 = v84;
										break 'b17;
									} else {
										v87 = v75;
										break 'b17;
									}
								}
								'b20: {
									v88 = v87;
									v89 = and_r(v69, v88);
									v90 = any(&v89);
									if v90 {
										v92 = lda_u32(v21, v89);
										v93 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v89, a0, v92, v57, splat(4u32 as u32));
										v96 = bsl_r(v89, eq64(v93, cat_w(a5, R([vdupq_n_u32(0); 1]))), v87);
										v99 = v96;
										break 'b20;
									} else {
										v99 = v87;
										break 'b20;
									}
								}
								'b23: {
									v100 = v99;
									v101 = and_r(v69, v100);
									v102 = any(&v101);
									if v102 {
										v104 = lda_u32(v21, v101);
										v105 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v101, a0, v104, v57, splat(5u32 as u32));
										v107 = bsl_r(v101, (lo::<1, 2>(v105)), v58);
										v108 = orr_r(v59, v101);
										(v111, v112) = (v108, v107);
										break 'b23;
									} else {
										(v111, v112) = (v59, v58);
										break 'b23;
									}
								}
								v113 = bic_r(v69, v111);
								v114 = any(&v113);
								if v114 {
									v116 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v113, v33);
									v117 = bsl_r(v113, v116, v57);
									(v56, v57, v58, v59) = (v113, v117, v112, v111);
									continue 'l9;
								} else {
									(v62, v63) = (v111, v112);
									break 'b14;
								}
							} else {
								(v62, v63) = (v59, v58);
								break 'b14;
							}
						} else {
							(v62, v63) = (v59, v58);
							break 'b14;
						}
					}
					v64 = bic_r(v26, v62);
					v65 = bsl_r(v64, splat(4294967295u32 as u32), v63);
					v31 = v65;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i02cd19119f32f275(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `merge_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2af92086bacd40fc(cx: Cx) {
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
	i690ec4c948e428d7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b766afd4df1420c(cx: Cx) {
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
	i7780f7f73b5b6e74(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bf04c0d09fba376(cx: Cx, k: R<1>, a0: R<2>, a1: u32) {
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
		v24 = i5954ec13a2d38cfe(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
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

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bf22bb7c297df34(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v19: i64;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: i64;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v182: bool;
	let mut v175: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v184: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v209: bool;
	let mut v352: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: u64;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: u64;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<1>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v428: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v306: R<2>;
	let mut v310: u64;
	let mut v347: R<1>;
	let mut v441: R<1>;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<2>;
	let mut v327: u64;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v343: R<1>;
	v6 = k;
	v19 = 0i64;
	v31 = (l64(a0)[first(&v6)] as u64);
	v33 = eq64(a0, splat64(v31 as u64));
	v34 = bic_r(v6, v33);
	v35 = any(&v34);
	if v35 {
		v37 = add64(a0, splat64(336u64 as u64));
		v38 = lda_u32(v37, v6);
		v39 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v38); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v40 = lda_u32(v37, v6);
		v41 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v40); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v42 = add64(a0, splat64(248u64 as u64));
		v44 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
		v45 = i8b9e03954e770bb8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v42, v44, v39);
		v47 = ceq_r(v45, splat(0u32 as u32));
		v48 = and_r(v6, v47);
		v49 = bic_r(v6, v48);
		v50 = any(&v49);
		if v50 {
			'b7: {
				v54 = fla(cx.fp as u64 + 12544, 32);
				v56 = lda_u32(add64(a0, splat64(320u64 as u64)), v49);
				v58 = ceq_r(v56, splat(2u32 as u32));
				v59 = bic_r(v49, v58);
				v60 = mul_r(v41, splat(128u32 as u32));
				v62 = bsl_r(v59, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v60.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
				v63 = fla(cx.fp as u64 + 13568, 32);
				v64 = (l64(v42)[first(&v49)] as u64);
				v66 = eq64(v42, splat64(v64 as u64));
				v67 = bic_r(v49, v66);
				v68 = any(&v67);
				if v68 {
					i980db000d105f057(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, v42, v39, splat(0u32 as u32), v62);
					v72 = fla(cx.fp as u64 + 42496, 32);
					cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 42496), iota(0), 32), &v49, 32);
					break 'b7;
				} else {
					i2c9c1b01c7db8c9a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, v64, v39, 0u32, v62);
					v76 = fla(cx.fp as u64 + 42496, 32);
					cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 42496), iota(0), 32), &v49, 32);
					break 'b7;
				}
			}
			'b10: {
				cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v49, 32);
				v80 = fla(cx.fp as u64 + 12560, 32);
				v81 = ld_u32(((cx.fp as u64 + 12560)) as *const u8, iota(0), 32);
				v82 = sub_r(v60, v81);
				v83 = fla(cx.fp as u64 + 12564, 32);
				v84 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v85 = add_r(v82, splat(128u32 as u32));
				v87 = clt_r(v84, v85);
				v88 = bic_r(v49, v87);
				v89 = bsl_r(v88, v85, v84);
				v90 = ceq_r(v45, splat(6u32 as u32));
				v91 = ifdd478f651b72477(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, a0, v54, splat(0u32 as u32));
				v92 = i43f0ec5c758bdc26(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, a0, v54, splat(0u32 as u32), v90);
				v93 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v95 = ifdd478f651b72477(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, a0, v54, sub_r(v93, splat(1u32 as u32)));
				v96 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v98 = i43f0ec5c758bdc26(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v49, a0, v54, sub_r(v96, splat(1u32 as u32)), v90);
				v99 = cgt_r(v82, splat(0u32 as u32));
				v100 = v99;
				v101 = and_r(v49, v100);
				v102 = bic_r(v49, v100);
				v103 = any(&v101);
				if v103 {
					v106 = ifdd478f651b72477(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v101, a0, v54, sub_r(v82, splat(1u32 as u32)));
					v109 = v106;
					break 'b10;
				} else {
					v109 = splat64(v19 as u64);
					break 'b10;
				}
			}
			'b13: {
				v110 = bsl_w(v102, splat64((0i64 as i64) as u64), v109);
				if v103 {
					v113 = i43f0ec5c758bdc26(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v101, a0, v54, sub_r(v82, splat(1u32 as u32)), v90);
					v116 = v113;
					break 'b13;
				} else {
					v116 = splat64(v19 as u64);
					break 'b13;
				}
			}
			v117 = bsl_w(v102, splat64((0i64 as i64) as u64), v116);
			(v119, v120) = (v49, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v121 = any(&v119);
					if v121 {
						v124 = clt_r(v120, v45);
						v125 = and_r(v119, v124);
						v126 = any(&v125);
						if v126 {
							v129 = fla(cx.fp as u64 + 15360, 48);
							v130 = cat_w(v120, R([vdupq_n_u32(0); 1]));
							v131 = mul64(v130, splat64(8u64 as u64));
							v132 = add64(v129, v131);
							v133 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v125, v120, v91, v92);
							sta_u64(v132, v125, v133);
							v135 = fla(cx.fp as u64 + 16896, 48);
							v136 = add64(v135, v131);
							v137 = lda_u64(v132, v125);
							v138 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v125, v120, v95, v98);
							v139 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
							v140 = i0e4750cc3f51e36b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v125, v137, v138, v139);
							sta_u64(v136, v125, v140);
							v142 = fla(cx.fp as u64 + 18432, 48);
							sta_u64(add64(v142, v131), v125, splat64((9223372036854775807i64 as i64) as u64));
							v145 = fla(cx.fp as u64 + 19968, 48);
							v146 = add64(v145, v131);
							v147 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
							sta_u64(v146, v125, splat64(v147 as u64));
							v149 = fla(cx.fp as u64 + 21504, 48);
							v150 = add64(v149, v131);
							v151 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v125, v120, v110, v117);
							sta_u64(v150, v125, v151);
							v153 = fla(cx.fp as u64 + 23040, 48);
							v154 = add64(v153, v131);
							sta_u64(v154, v125, splat64(((!0u64)) as u64));
							v157 = fla(cx.fp as u64 + 26112, 48);
							sta_u64(add64(v157, v131), v125, splat64((9223372036854775807i64 as i64) as u64));
							v160 = fla(cx.fp as u64 + 24576, 48);
							sta_u64(add64(v160, v131), v125, splat64(0u64 as u64));
							v163 = fla(cx.fp as u64 + 27648, 48);
							sta_u64(add64(v163, v131), v125, splat64(v147 as u64));
							v166 = fla(cx.fp as u64 + 29184, 24);
							sta_u32(add64(v166, mul64(v130, splat64(4u64 as u64))), v125, splat(0u32 as u32));
							v170 = bic_r(v125, v48);
							v171 = any(&v170);
							if v171 {
								v175 = bsl_r(v170, add_r(v120, splat(1u32 as u32)), v120);
								(v119, v120) = (v170, v175);
								continue 'l14;
							} else {
								(v178, v179, v180, v181) = (v49, v82, splat(if false { u32::MAX } else { 0 }), v99);
								break 'b19;
							}
						} else {
							(v178, v179, v180, v181) = (v49, v82, splat(if false { u32::MAX } else { 0 }), v99);
							break 'b19;
						}
					} else {
						(v178, v179, v180, v181) = (v49, v82, splat(if false { u32::MAX } else { 0 }), v99);
						break 'b19;
					}
				}
				'l19: loop {
					'b26: {
						v182 = any(&v178);
						if v182 {
							v187 = clt_r(v179, v89);
							v188 = and_r(v178, v187);
							v189 = any(&v188);
							if v189 {
								v192 = ifdd478f651b72477(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v188, a0, v54, v179);
								v193 = i43f0ec5c758bdc26(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v188, a0, v54, v179, v90);
								v194 = v192;
								v197 = sub64(v194, v193);
								v198 = eor_r(v192, v193);
								v204 = bsl_r(v188, orr_r(v180, and_r(v90, lt64s(and_r(v198, eor_r(v192, v197)), splat64((0i64 as i64) as u64)))), v180);
								(v207, v208) = (v188, splat(0u32 as u32));
								'l27: loop {
									'b35: {
										v209 = any(&v207);
										if v209 {
											v216 = clt_r(v208, v45);
											v217 = and_r(v207, v216);
											v218 = any(&v217);
											if v218 {
												'b44: {
													v221 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v208, v192, v193);
													v222 = fla(cx.fp as u64 + 18432, 48);
													v223 = cat_w(v208, R([vdupq_n_u32(0); 1]));
													v224 = mul64(v223, splat64(8u64 as u64));
													v225 = add64(v222, v224);
													v226 = lda_u64(v225, v217);
													v228 = lt64s(v221, v226);
													v229 = bic_r(v217, v228);
													v230 = lda_u64(v225, v229);
													sta_u64(v225, v217, bsl_w(v229, v230, v221));
													v233 = fla(cx.fp as u64 + 19968, 48);
													v234 = add64(v233, v224);
													v235 = lda_u64(v234, v217);
													v237 = lt64s(v235, v221);
													v238 = bic_r(v217, v237);
													v239 = lda_u64(v234, v238);
													sta_u64(v234, v217, bsl_w(v238, v239, v221));
													v242 = fla(cx.fp as u64 + 29184, 24);
													v244 = add64(v242, mul64(v223, splat64(4u64 as u64)));
													v245 = ceq_r(v181, R([vdupq_n_u32(0); 1]));
													v246 = v245;
													v247 = bic_r(v217, v246);
													v248 = fla(cx.fp as u64 + 21504, 48);
													v249 = add64(v248, v224);
													v250 = lda_u64(v249, v247);
													v253 = orr_r(v245, ne64(v221, v250));
													v254 = bic_r(v217, v253);
													v255 = bsl_r(v254, splat(0u32 as u32), splat(1u32 as u32));
													v256 = lda_u32(v244, v217);
													sta_u32(v244, v217, add_r(v256, v255));
													sta_u64(v249, v217, v221);
													v260 = fla(cx.fp as u64 + 33536, 16);
													v261 = fla(cx.fp as u64 + 15360, 48);
													v263 = lda_u64(add64(v261, v224), v217);
													v264 = fla(cx.fp as u64 + 16896, 48);
													v266 = lda_u64(add64(v264, v224), v217);
													v267 = fla(cx.fp as u64 + 34048, 16);
													i8ffa4da3da22818e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v221, v263, v179, v266);
													v269 = fla(cx.fp as u64 + 41984, 16);
													cpy(at((cx.fp as u64 + 34048), iota(0), 16), at((cx.fp as u64 + 41984), iota(0), 16), &v217, 16);
													cpy(at((cx.fp as u64 + 33536), iota(0), 16), at((cx.fp as u64 + 34048), iota(0), 16), &v217, 16);
													v272 = fla(cx.fp as u64 + 34560, 16);
													v273 = fla(cx.fp as u64 + 23040, 48);
													v274 = add64(v273, v224);
													v275 = lda_u64(v274, v217);
													{ let i = words1(iota(0)); stj_u64(v217, v275, |j| (((cx.fp as u64 + 34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v277 = fla(cx.fp as u64 + 34568, 16);
													v278 = fla(cx.fp as u64 + 26112, 48);
													v279 = add64(v278, v224);
													v280 = lda_u64(v279, v217);
													{ let i = words1(iota(0)); stj_u64(v217, v280, |j| (((cx.fp as u64 + 34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v282 = fla(cx.fp as u64 + 35072, 16);
													v283 = fla(cx.fp as u64 + 24576, 48);
													v284 = add64(v283, v224);
													v285 = lda_u64(v284, v217);
													{ let i = words1(iota(0)); stj_u64(v217, v285, |j| (((cx.fp as u64 + 35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v287 = fla(cx.fp as u64 + 35080, 16);
													v288 = fla(cx.fp as u64 + 27648, 48);
													v289 = add64(v288, v224);
													v290 = lda_u64(v289, v217);
													{ let i = words1(iota(0)); stj_u64(v217, v290, |j| (((cx.fp as u64 + 35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v292 = fla(cx.fp as u64 + 35584, 16);
													v293 = (l64(v272)[first(&v217)] as u64);
													v295 = eq64(v272, splat64(v293 as u64));
													v296 = bic_r(v217, v295);
													v297 = (l64(v260)[first(&v217)] as u64);
													v299 = eq64(v260, splat64(v297 as u64));
													v300 = bic_r(v217, v299);
													v301 = orr_r(v296, v300);
													v302 = any(&v301);
													if v302 {
														ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v272, v260);
														v306 = fla(cx.fp as u64 + 38912, 16);
														cpy(at((cx.fp as u64 + 35584), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v217, 16);
														break 'b44;
													} else {
														i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v293, v297);
														v310 = (cx.fp as u64 + 38912);
														cpy(at((cx.fp as u64 + 35584), iota(0), 16), [(v310 as u64); 16], &v217, 16);
														break 'b44;
													}
												}
												'b47: {
													cpy(at((cx.fp as u64 + 34560), iota(0), 16), at((cx.fp as u64 + 35584), iota(0), 16), &v217, 16);
													v314 = fla(cx.fp as u64 + 36096, 16);
													v315 = (l64(v282)[first(&v217)] as u64);
													v317 = eq64(v282, splat64(v315 as u64));
													v318 = bic_r(v217, v317);
													v319 = orr_r(v318, v300);
													v320 = any(&v319);
													if v320 {
														i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v282, v260);
														v323 = fla(cx.fp as u64 + 38912, 16);
														cpy(at((cx.fp as u64 + 36096), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v217, 16);
														break 'b47;
													} else {
														iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v217, v315, v297);
														v327 = (cx.fp as u64 + 38912);
														cpy(at((cx.fp as u64 + 36096), iota(0), 16), [(v327 as u64); 16], &v217, 16);
														break 'b47;
													}
												}
												cpy(at((cx.fp as u64 + 35072), iota(0), 16), at((cx.fp as u64 + 36096), iota(0), 16), &v217, 16);
												v331 = ld_u64(((cx.fp as u64 + 34560)) as *const u8, iota(0), 16);
												sta_u64(v274, v217, v331);
												v333 = ld_u64(((cx.fp as u64 + 34568)) as *const u8, iota(0), 16);
												sta_u64(v279, v217, v333);
												v335 = ld_u64(((cx.fp as u64 + 35072)) as *const u8, iota(0), 16);
												sta_u64(v284, v217, v335);
												v337 = ld_u64(((cx.fp as u64 + 35080)) as *const u8, iota(0), 16);
												sta_u64(v289, v217, v337);
												v339 = bic_r(v217, v48);
												v340 = any(&v339);
												if v340 {
													v343 = bsl_r(v339, add_r(v208, splat(1u32 as u32)), v208);
													(v207, v208) = (v339, v343);
													continue 'l27;
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									v211 = bic_r(v188, v48);
									v212 = bsl_r(v211, splat(if true { u32::MAX } else { 0 }), v181);
									v213 = any(&v211);
									if v213 {
										v347 = bsl_r(v211, add_r(v179, splat(1u32 as u32)), v179);
										(v178, v179, v180, v181) = (v211, v347, v204, v212);
										continue 'l19;
									} else {
										v184 = v204;
										break 'b26;
									}
								}
							} else {
								v184 = v180;
								break 'b26;
							}
						} else {
							v184 = v180;
							break 'b26;
						}
					}
					(v350, v351) = (v49, splat(0u32 as u32));
					'l28: loop {
						v352 = any(&v350);
						if v352 {
							v355 = clt_r(v351, v45);
							v356 = and_r(v350, v355);
							v357 = any(&v356);
							if v357 {
								v360 = fla(cx.fp as u64 + 37376, 104);
								cpy(at((cx.fp as u64 + 37376), iota(0), 104), l64(v42), &v356, 104);
								v362 = fla(cx.fp as u64 + 37412, 104);
								v363 = ld_u32(((cx.fp as u64 + 37412)) as *const u8, iota(0), 104);
								v364 = fla(cx.fp as u64 + 37464, 104);
								v365 = ld_u32(((cx.fp as u64 + 37464)) as *const u8, iota(0), 104);
								v371 = add_r(v363, mul_r(add_r(mul_r(add_r(mul_r(v39, v365), v41), splat(6u32 as u32)), v351), splat(64u32 as u32)));
								v372 = lda_u64(v42, v356);
								v374 = add64(v372, cat_w(v371, R([vdupq_n_u32(0); 1])));
								v375 = fla(cx.fp as u64 + 18432, 48);
								v376 = cat_w(v351, R([vdupq_n_u32(0); 1]));
								v377 = mul64(v376, splat64(8u64 as u64));
								v379 = lda_u64(add64(v375, v377), v356);
								sta_u64(v374, v356, v379);
								v381 = lda_u64(v42, v356);
								v384 = add64(v381, cat_w(add_r(v371, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v385 = fla(cx.fp as u64 + 19968, 48);
								v387 = lda_u64(add64(v385, v377), v356);
								sta_u64(v384, v356, v387);
								v389 = lda_u64(v42, v356);
								v392 = add64(v389, cat_w(add_r(v371, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v393 = fla(cx.fp as u64 + 23040, 48);
								v395 = lda_u64(add64(v393, v377), v356);
								sta_u64(v392, v356, v395);
								v397 = lda_u64(v42, v356);
								v400 = add64(v397, cat_w(add_r(v371, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
								v401 = fla(cx.fp as u64 + 26112, 48);
								v403 = lda_u64(add64(v401, v377), v356);
								sta_u64(v400, v356, v403);
								v405 = lda_u64(v42, v356);
								v408 = add64(v405, cat_w(add_r(v371, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
								v409 = fla(cx.fp as u64 + 24576, 48);
								v411 = lda_u64(add64(v409, v377), v356);
								sta_u64(v408, v356, v411);
								v413 = lda_u64(v42, v356);
								v416 = add64(v413, cat_w(add_r(v371, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
								v417 = fla(cx.fp as u64 + 27648, 48);
								v419 = lda_u64(add64(v417, v377), v356);
								sta_u64(v416, v356, v419);
								v421 = lda_u64(v42, v356);
								v424 = add64(v421, cat_w(add_r(v371, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
								v425 = fla(cx.fp as u64 + 29184, 24);
								v428 = lda_u32(add64(v425, mul64(v376, splat64(4u64 as u64))), v356);
								v431 = and_r(ceq_r(v351, splat(0u32 as u32)), v184);
								v432 = bic_r(v356, v431);
								sta_u32(v424, v356, orr_r(v428, bsl_r(v432, splat(0u32 as u32), splat(65536u32 as u32))));
								v436 = bic_r(v356, v48);
								v437 = any(&v436);
								if v437 {
									v441 = bsl_r(v436, add_r(v351, splat(1u32 as u32)), v351);
									(v350, v351) = (v436, v441);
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
				}
			}
		} else {
			return ;
		}
	} else {
		i97ef0027ffda4034(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v31, a1);
		return ;
	}
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bf3038d91243947(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = ib9d0e9168dc671fd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i956f6e32a7074748(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c127128ef681a44(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: i64, a5: i64, a6: i64, a7: i64) {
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
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (cx.fp as u64 + 3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				i64e9502459b143dd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

/// `state_layers`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c53f6570a8c9d71(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: bool;
	let mut v30: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v26: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	'b3: {
		v2 = k;
		v11 = (a1 != 4294967295u32);
		if v11 {
			v30 = true;
			break 'b3;
		} else {
			v30 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v30 {
			(v13, v14) = (0u32, a1);
			'l6: loop {
				v15 = v13.wrapping_add(1u32);
				v18 = a2.wrapping_add((((v13 as u64)).wrapping_mul(80u64)));
				v19 = fla(cx.fp as u64 + 6656, 80);
				i74a805bde1a97b90(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v2, a0, v14);
				v21 = fla(cx.fp as u64 + 18432, 80);
				cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v2, 80);
				{ let f = at((cx.fp as u64 + 6656), iota(0), 80); core::ptr::copy(f[first(&v2)] as *const u8, (v18 as u64) as *mut u8, 80); }
				v24 = any(&v2);
				if v24 {
					v39 = (((a2.wrapping_add((((v15.wrapping_sub(1u32) as u64)).wrapping_mul(80u64))).wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v42 = (v39 != 4294967295u32);
							if v42 {
								v45 = (v15 < 65u32);
								v48 = v45;
								break 'b14;
							} else {
								v48 = v42;
								break 'b14;
							}
						}
						if v48 {
							(v13, v14) = (v15, v39);
							continue 'l6;
						} else {
							v26 = v15;
							break 'b7;
						}
					} else {
						v26 = v15;
						break 'b7;
					}
				} else {
					v26 = v15;
					break 'b7;
				}
			}
		} else {
			v26 = 0u32;
			break 'b7;
		}
	}
	return v26;
}

/// `src_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c886ef15265ed74(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = 0i64;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v15 = add64(a0, splat64(176u64 as u64));
				v16 = lda_u64(v15, v1);
				v18 = ne64(v16, splat64(0u64 as u64));
				v19 = and_r(v1, v18);
				v20 = any(&v19);
				if v20 {
					v26 = lda_u64(v15, v19);
					v27 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, v26, a1, a2);
					(v30, v31) = (v19, v27);
					break 'b6;
				} else {
					(v30, v31) = (v5, splat64(v7 as u64));
					break 'b6;
				}
			}
			v32 = bic_r(v1, v30);
			v33 = any(&v32);
			if v33 {
				'b11: {
					v35 = fla(cx.fp as u64 + 7936, 80);
					v36 = fla(cx.fp as u64 + 7424, 4);
					v37 = fla(cx.fp as u64 + 7680, 1);
					v38 = fla(cx.fp as u64 + 10496, 80);
					v39 = (l64(a0)[first(&v32)] as u64);
					v41 = eq64(a0, splat64(v39 as u64));
					v42 = bic_r(v32, v41);
					v43 = (l64(v36)[first(&v32)] as u64);
					v45 = eq64(v36, splat64(v43 as u64));
					v46 = bic_r(v32, v45);
					v47 = orr_r(v42, v46);
					v48 = (l64(v37)[first(&v32)] as u64);
					v50 = eq64(v37, splat64(v48 as u64));
					v51 = bic_r(v32, v50);
					v52 = orr_r(v47, v51);
					v53 = any(&v52);
					if v53 {
						iadafb1703bd84d2a(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v32, a0, a1, v36, v37);
						v57 = fla(cx.fp as u64 + 30208, 80);
						cpy(at((cx.fp as u64 + 10496), iota(0), 80), at((cx.fp as u64 + 30208), iota(0), 80), &v32, 80);
						break 'b11;
					} else {
						i02252d2e575558b9(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v32, v39, a1, v43, v48);
						v61 = fla(cx.fp as u64 + 30208, 80);
						cpy(at((cx.fp as u64 + 10496), iota(0), 80), at((cx.fp as u64 + 30208), iota(0), 80), &v32, 80);
						break 'b11;
					}
				}
				'b14: {
					cpy(at((cx.fp as u64 + 7936), iota(0), 80), at((cx.fp as u64 + 10496), iota(0), 80), &v32, 80);
					v65 = cne_r(ld_u8(((cx.fp as u64 + 7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
					v66 = v65;
					v67 = and_r(v32, v66);
					v68 = bic_r(v32, v66);
					v69 = any(&v67);
					if v69 {
						v72 = lda_u32(add64(a0, splat64(200u64 as u64)), v67);
						v73 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7424)) as *const u32).add(16 * r))));
						v74 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v67, a0, v72, v73, a2);
						v77 = v74;
						break 'b14;
					} else {
						v77 = splat64(v7 as u64);
						break 'b14;
					}
				}
				'b17: {
					v78 = any(&v68);
					if v78 {
						v80 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7424)) as *const u32).add(16 * r))));
						v81 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v68, v35, v80, a2);
						v82 = bsl_w(v68, v81, v77);
						v85 = v82;
						break 'b17;
					} else {
						v85 = v77;
						break 'b17;
					}
				}
				v86 = bsl_w(v32, v85, v31);
				v24 = v86;
				break 'b5;
			} else {
				v24 = v31;
				break 'b5;
			}
		} else {
			v22 = ib9d0e9168dc671fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}


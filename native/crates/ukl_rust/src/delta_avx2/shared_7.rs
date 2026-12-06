//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `one_chunk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i117433da57ee1409(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1181700ea33d7b93(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i8343a3a16a59e003(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11a3743c438184c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<1, 2>(v17);
			v20 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
			v21 = R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
			v23 = orr_r(v21, R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v24 = R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
			v26 = orr_r(v24, R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R([{ let r = 0usize; vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
			v36 = eor_r(v32, R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))) }]));
			v38 = eor_r(v34, R([{ let r = 0usize; vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v40 = eor_r(v36, R([{ let r = 0usize; vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 1]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i6d9471bc24792f2c(cx, fp.wrapping_add(0), v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `ic_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11b68601c6a9a2e6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v17: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v112: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v123: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: u64;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: u64;
	let mut v293: R<2>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v326: R<2>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v346: R<2>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v365: R<2>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v373: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: u64;
	let mut v413: R<2>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v421: R<2>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v446: R<2>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v454: R<2>;
	let mut v458: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v469: R<2>;
	'b5: {
		v17 = k;
		v29 = (l64(a0)[first(&v17) & 7] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v17, v31);
		v33 = any(&v32);
		if v33 {
			v36 = lda_u32(add64(a0, splat64(0u64 as u64)), v17);
			v38 = lda_u32(add64(a0, splat64(4u64 as u64)), v17);
			v40 = lda_u32(add64(a0, splat64(12u64 as u64)), v17);
			v42 = lda_u64(add64(a0, splat64(24u64 as u64)), v17);
			v44 = ceq_r(v36, splat(0u32 as u32));
			v45 = and_r(v17, v44);
			v46 = bic_r(v17, v45);
			v47 = any(&v46);
			if v47 {
				'b8: {
					v54 = ceq_r(v36, splat(1u32 as u32));
					v55 = and_r(v46, v54);
					v56 = any(&v55);
					if v56 {
						v59 = ia9a5453c250ede59(cx, fp.wrapping_add(4096), v55, a0);
						v60 = cat_w(a1, R([vdupq_n_u32(0); 1]));
						v61 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v62 = mul64(v60, v61);
						v64 = ceq_r(v38, splat(0u32 as u32));
						v65 = bic_r(v55, v64);
						v67 = cge_r(v38, splat(64u32 as u32));
						v68 = bic_r(v65, v67);
						v69 = (!0u64);
						v73 = bsl_w(v65, bsl_w(v68, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v61), splat(63))), splat64(1u64 as u64)), splat64(v69 as u64)), splat64(0u64 as u64));
						v75 = lo::<1, 2>(shr64(v62, (6u64 as u32) % 64));
						v77 = lo::<1, 2>(and_r(v62, splat64(63u64 as u64)));
						v78 = mul_r(splat(8u32 as u32), v75);
						v81 = lda_u64_o(add64(v59, cat_w(v78, R([vdupq_n_u32(0); 1]))), v55);
						v85 = lda_u64_o(add64(v59, cat_w(add_r(v78, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v55);
						v87 = shrv64(v81, and_r(lo::<1, 2>(cat_w(v77, R([vdupq_n_u32(0); 1]))), splat(63)));
						v88 = shl64(v85, (1u64 as u32) % 64);
						v96 = bsl_w(v55, add64(v42, and_r(orr_r(v87, shlv64(v88, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v77), R([vdupq_n_u32(0); 1]))), splat(63)))), v73)), v42);
						v97 = orr_r(v45, v55);
						(v100, v101) = (v97, v96);
						break 'b8;
					} else {
						(v100, v101) = (v45, v42);
						break 'b8;
					}
				}
				v102 = bic_r(v46, v100);
				v103 = any(&v102);
				if v103 {
					'b14: {
						v106 = ceq_r(v36, splat(2u32 as u32));
						v107 = and_r(v102, v106);
						v108 = any(&v107);
						if v108 {
							v112 = lda_u32(add64(a0, splat64(16u64 as u64)), v107);
							(v120, v121, v122) = (v107, v112, splat(0u32 as u32));
							'l13: loop {
								'b21: {
									v123 = any(&v120);
									if v123 {
										v168 = cgt_r(sub_r(v121, v122), splat(1u32 as u32));
										v169 = and_r(v120, v168);
										v170 = any(&v169);
										if v170 {
											v174 = R([{ let r = 0usize; vshlq_u32(add_r(v122, v121).0[r], vdupq_n_s32(-1)) }]);
											v175 = ied8cbe4d7df182e4(cx, fp.wrapping_add(4096), v169, a0, v174);
											v177 = cle_r(v175, a1);
											v178 = and_r(v169, v177);
											v179 = bic_r(v169, v177);
											v180 = bsl_r(v178, v174, v122);
											v181 = bsl_r(v179, v174, v121);
											v182 = bic_r(v169, v100);
											(v120, v121, v122) = (v182, v181, v180);
											continue 'l13;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								}
								v125 = bic_r(v107, v100);
								v126 = ia9a5453c250ede59(cx, fp.wrapping_add(4096), v125, a0);
								v127 = cat_w(v122, R([vdupq_n_u32(0); 1]));
								v128 = cat_w(v38, R([vdupq_n_u32(0); 1]));
								v129 = mul64(v127, v128);
								v131 = ceq_r(v38, splat(0u32 as u32));
								v132 = bic_r(v125, v131);
								v134 = cge_r(v38, splat(64u32 as u32));
								v135 = bic_r(v132, v134);
								v136 = (!0u64);
								v140 = bsl_w(v132, bsl_w(v135, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v128), splat(63))), splat64(1u64 as u64)), splat64(v136 as u64)), splat64(0u64 as u64));
								v142 = lo::<1, 2>(shr64(v129, (6u64 as u32) % 64));
								v144 = lo::<1, 2>(and_r(v129, splat64(63u64 as u64)));
								v145 = mul_r(splat(8u32 as u32), v142);
								v148 = lda_u64_o(add64(v126, cat_w(v145, R([vdupq_n_u32(0); 1]))), v125);
								v152 = lda_u64_o(add64(v126, cat_w(add_r(v145, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v125);
								v154 = shrv64(v148, and_r(lo::<1, 2>(cat_w(v144, R([vdupq_n_u32(0); 1]))), splat(63)));
								v155 = shl64(v152, (1u64 as u32) % 64);
								v163 = bsl_w(v125, add64(v42, and_r(orr_r(v154, shlv64(v155, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v144), R([vdupq_n_u32(0); 1]))), splat(63)))), v140)), v101);
								v164 = orr_r(v100, v125);
								(v115, v116) = (v164, v163);
								break 'b14;
							}
						} else {
							(v115, v116) = (v100, v101);
							break 'b14;
						}
					}
					v117 = bic_r(v102, v115);
					v118 = any(&v117);
					if v118 {
						'b26: {
							v186 = ceq_r(v36, splat(3u32 as u32));
							v187 = and_r(v117, v186);
							v188 = any(&v187);
							if v188 {
								'b27: {
									v192 = ceq_r(v38, splat(0u32 as u32));
									v193 = bic_r(v187, v192);
									v194 = any(&v193);
									if v194 {
										v202 = ia9a5453c250ede59(cx, fp.wrapping_add(4096), v193, a0);
										v203 = cat_w(a1, R([vdupq_n_u32(0); 1]));
										v204 = cat_w(v38, R([vdupq_n_u32(0); 1]));
										v205 = mul64(v203, v204);
										v206 = bic_r(v193, v192);
										v208 = cge_r(v38, splat(64u32 as u32));
										v209 = bic_r(v206, v208);
										v210 = (!0u64);
										v214 = bsl_w(v206, bsl_w(v209, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v204), splat(63))), splat64(1u64 as u64)), splat64(v210 as u64)), splat64(0u64 as u64));
										v216 = lo::<1, 2>(shr64(v205, (6u64 as u32) % 64));
										v218 = lo::<1, 2>(and_r(v205, splat64(63u64 as u64)));
										v219 = mul_r(splat(8u32 as u32), v216);
										v222 = lda_u64_o(add64(v202, cat_w(v219, R([vdupq_n_u32(0); 1]))), v193);
										v226 = lda_u64_o(add64(v202, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v193);
										v228 = shrv64(v222, and_r(lo::<1, 2>(cat_w(v218, R([vdupq_n_u32(0); 1]))), splat(63)));
										v229 = shl64(v226, (1u64 as u32) % 64);
										v235 = bsl_w(v193, and_r(orr_r(v228, shlv64(v229, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v218), R([vdupq_n_u32(0); 1]))), splat(63)))), v214), splat64(0u64 as u64));
										v238 = v235;
										break 'b27;
									} else {
										v238 = splat64(0u64 as u64);
										break 'b27;
									}
								}
								v240 = lda_u64(add64(a0, splat64(32u64 as u64)), v187);
								v241 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v244 = mul64(v241, cat_w((lo::<1, 2>(v240)), R([vdupq_n_u32(0); 1])));
								v245 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v249 = shl64(mul64(v245, sar64(v240, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
								v253 = add64(v42, add64(v249, shr64(v244, (16u64 as u32) % 64)));
								v255 = lda_u64(add64(a0, splat64(40u64 as u64)), v187);
								v256 = add64(v253, v255);
								v259 = bsl_w(v187, add64(v256, v238), v116);
								v260 = orr_r(v115, v187);
								(v197, v198) = (v260, v259);
								break 'b26;
							} else {
								(v197, v198) = (v115, v116);
								break 'b26;
							}
						}
						v199 = bic_r(v117, v197);
						v200 = any(&v199);
						if v200 {
							'b32: {
								v263 = ceq_r(v36, splat(4u32 as u32));
								v264 = and_r(v199, v263);
								v265 = any(&v264);
								if v265 {
									v268 = icab006c3ae76c5e8(cx, fp.wrapping_add(4096), v264, a0);
									v269 = v268;
									v270 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))) }]);
									v272 = lda_u32(add64(a0, splat64(16u64 as u64)), v264);
									v273 = cat_w(v272, R([vdupq_n_u32(0); 1]));
									v274 = cat_w(v38, R([vdupq_n_u32(0); 1]));
									v279 = mul64(add64(shr64(add64(mul64(v273, v274), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
									v280 = v269;
									v281 = cat_w(v270, R([vdupq_n_u32(0); 1]));
									v282 = mul64(v281, v274);
									v284 = ceq_r(v38, splat(0u32 as u32));
									v285 = bic_r(v264, v284);
									v287 = cge_r(v38, splat(64u32 as u32));
									v288 = bic_r(v285, v287);
									v289 = (!0u64);
									v293 = bsl_w(v285, bsl_w(v288, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v274), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v295 = lo::<1, 2>(shr64(v282, (6u64 as u32) % 64));
									v297 = lo::<1, 2>(and_r(v282, splat64(63u64 as u64)));
									v298 = mul_r(splat(8u32 as u32), v295);
									v301 = lda_u64_o(add64(v280, cat_w(v298, R([vdupq_n_u32(0); 1]))), v264);
									v305 = lda_u64_o(add64(v280, cat_w(add_r(v298, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
									v307 = shrv64(v301, and_r(lo::<1, 2>(cat_w(v297, R([vdupq_n_u32(0); 1]))), splat(63)));
									v308 = shl64(v305, (1u64 as u32) % 64);
									v313 = and_r(orr_r(v307, shlv64(v308, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v297), R([vdupq_n_u32(0); 1]))), splat(63)))), v293);
									v314 = cat_w(v40, R([vdupq_n_u32(0); 1]));
									v316 = add64(v279, mul64(v281, v314));
									v318 = ceq_r(v40, splat(0u32 as u32));
									v319 = bic_r(v264, v318);
									v321 = cge_r(v40, splat(64u32 as u32));
									v322 = bic_r(v319, v321);
									v326 = bsl_w(v319, bsl_w(v322, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v314), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v328 = lo::<1, 2>(shr64(v316, (6u64 as u32) % 64));
									v330 = lo::<1, 2>(and_r(v316, splat64(63u64 as u64)));
									v331 = mul_r(splat(8u32 as u32), v328);
									v334 = lda_u64_o(add64(v280, cat_w(v331, R([vdupq_n_u32(0); 1]))), v264);
									v338 = lda_u64_o(add64(v280, cat_w(add_r(v331, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
									v340 = shrv64(v334, and_r(lo::<1, 2>(cat_w(v330, R([vdupq_n_u32(0); 1]))), splat(63)));
									v341 = shl64(v338, (1u64 as u32) % 64);
									v346 = and_r(orr_r(v340, shlv64(v341, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v330), R([vdupq_n_u32(0); 1]))), splat(63)))), v326);
									v348 = lo::<1, 2>(and_r(v346, splat64(127u64 as u64)));
									v349 = ia9a5453c250ede59(cx, fp.wrapping_add(4096), v264, a0);
									v350 = shr64(v346, (7u64 as u32) % 64);
									v352 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
									v353 = cat_w(v348, R([vdupq_n_u32(0); 1]));
									v355 = add64(v350, mul64(v352, v353));
									v357 = ceq_r(v348, splat(0u32 as u32));
									v358 = bic_r(v264, v357);
									v360 = cge_r(v348, splat(64u32 as u32));
									v361 = bic_r(v358, v360);
									v365 = bsl_w(v358, bsl_w(v361, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v353), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v367 = lo::<1, 2>(shr64(v355, (6u64 as u32) % 64));
									v369 = lo::<1, 2>(and_r(v355, splat64(63u64 as u64)));
									v370 = mul_r(splat(8u32 as u32), v367);
									v373 = lda_u64_o(add64(v349, cat_w(v370, R([vdupq_n_u32(0); 1]))), v264);
									v377 = lda_u64_o(add64(v349, cat_w(add_r(v370, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
									v379 = shrv64(v373, and_r(lo::<1, 2>(cat_w(v369, R([vdupq_n_u32(0); 1]))), splat(63)));
									v380 = shl64(v377, (1u64 as u32) % 64);
									v385 = and_r(orr_r(v379, shlv64(v380, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v369), R([vdupq_n_u32(0); 1]))), splat(63)))), v365);
									v387 = add64(v42, v313);
									v390 = bsl_w(v264, add64(v387, v385), v198);
									v391 = orr_r(v197, v264);
									(v394, v395) = (v391, v390);
									break 'b32;
								} else {
									(v394, v395) = (v197, v198);
									break 'b32;
								}
							}
							v396 = bic_r(v199, v394);
							v397 = any(&v396);
							if v397 {
								v399 = ia9a5453c250ede59(cx, fp.wrapping_add(4096), v396, a0);
								v400 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v401 = cat_w(v40, R([vdupq_n_u32(0); 1]));
								v402 = mul64(v400, v401);
								v404 = ceq_r(v40, splat(0u32 as u32));
								v405 = bic_r(v396, v404);
								v407 = cge_r(v40, splat(64u32 as u32));
								v408 = bic_r(v405, v407);
								v409 = (!0u64);
								v413 = bsl_w(v405, bsl_w(v408, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v401), splat(63))), splat64(1u64 as u64)), splat64(v409 as u64)), splat64(0u64 as u64));
								v415 = lo::<1, 2>(shr64(v402, (6u64 as u32) % 64));
								v417 = lo::<1, 2>(and_r(v402, splat64(63u64 as u64)));
								v418 = mul_r(splat(8u32 as u32), v415);
								v421 = lda_u64_o(add64(v399, cat_w(v418, R([vdupq_n_u32(0); 1]))), v396);
								v425 = lda_u64_o(add64(v399, cat_w(add_r(v418, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v396);
								v427 = shrv64(v421, and_r(lo::<1, 2>(cat_w(v417, R([vdupq_n_u32(0); 1]))), splat(63)));
								v428 = shl64(v425, (1u64 as u32) % 64);
								v433 = and_r(orr_r(v427, shlv64(v428, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v417), R([vdupq_n_u32(0); 1]))), splat(63)))), v413);
								v434 = icab006c3ae76c5e8(cx, fp.wrapping_add(4096), v396, a0);
								v435 = cat_w(v38, R([vdupq_n_u32(0); 1]));
								v436 = mul64(v433, v435);
								v438 = ceq_r(v38, splat(0u32 as u32));
								v439 = bic_r(v396, v438);
								v441 = cge_r(v38, splat(64u32 as u32));
								v442 = bic_r(v439, v441);
								v446 = bsl_w(v439, bsl_w(v442, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v435), splat(63))), splat64(1u64 as u64)), splat64(v409 as u64)), splat64(0u64 as u64));
								v448 = lo::<1, 2>(shr64(v436, (6u64 as u32) % 64));
								v450 = lo::<1, 2>(and_r(v436, splat64(63u64 as u64)));
								v451 = mul_r(splat(8u32 as u32), v448);
								v454 = lda_u64_o(add64(v434, cat_w(v451, R([vdupq_n_u32(0); 1]))), v396);
								v458 = lda_u64_o(add64(v434, cat_w(add_r(v451, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v396);
								v460 = shrv64(v454, and_r(lo::<1, 2>(cat_w(v450, R([vdupq_n_u32(0); 1]))), splat(63)));
								v461 = shl64(v458, (1u64 as u32) % 64);
								v469 = bsl_w(v396, add64(v42, and_r(orr_r(v460, shlv64(v461, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v450), R([vdupq_n_u32(0); 1]))), splat(63)))), v446)), v395);
								v51 = v469;
								break 'b5;
							} else {
								v51 = v395;
								break 'b5;
							}
						} else {
							v51 = v198;
							break 'b5;
						}
					} else {
						v51 = v116;
						break 'b5;
					}
				} else {
					v51 = v101;
					break 'b5;
				}
			} else {
				v51 = v42;
				break 'b5;
			}
		} else {
			v49 = id54fa0aab13113c0(cx, fp.wrapping_add(0), v17, v29, a1);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `ch_reads_from`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11e95ec8f1589f33(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v33: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v51: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v53: u32;
	'b4: {
		v0 = k;
		v15 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v23 = a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18))));
					v27 = (((a0.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(((v23 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 == 2u32)) {
						if ((((v27 & 255u32)) == a2)) {
							'b14: {
								if ((a3 != 0u32)) {
									v51 = v18;
									break 'b14;
								} else {
									v49 = (v27.wrapping_shr(16u32 as u32) & 255u32);
									v51 = v49;
									break 'b14;
								}
							}
							v53 = (v19 | 1u32.wrapping_shl(v51 as u32));
							v44 = v53;
							break 'b9;
						} else {
							v44 = v19;
							break 'b9;
						}
					} else {
						v44 = v19;
						break 'b9;
					}
				}
				v45 = any(&v0);
				if v45 {
					v55 = v18.wrapping_add(1u32);
					if v45 {
						if ((v55 < v15)) {
							(v18, v19) = (v55, v44);
							continue 'l3;
						} else {
							v33 = v44;
							break 'b4;
						}
					} else {
						v33 = v44;
						break 'b4;
					}
				} else {
					v33 = v44;
					break 'b4;
				}
			}
		} else {
			v33 = 0u32;
			break 'b4;
		}
	}
	return v33;
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i125c559b310b7753(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i61b6bb43cfce3514(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12b1d164e3362e19(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v2: R<1>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	v2 = k;
	v29 = fla((fp as u64).wrapping_add(5888), 368);
	cpy(at((fp as u64).wrapping_add(5888), iota(0), 368), l64(a0), &v2, 176);
	v31 = fla((fp as u64).wrapping_add(17920), 368);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add(0u64), iota(0), 368), at((fp as u64).wrapping_add(5888).wrapping_add(0u64), iota(0), 368), &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(320u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(324u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(328u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(332u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(336u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(340u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(344u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(352u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(360u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	return ;
}

/// `wave_gate_pick_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12d0ad03a44d4cbe(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i5543787dacd67cfb(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13287178e88f596d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v30: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23) = (0u32, v6, v11);
					'l6: loop {
						'b10: {
							v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v30 == a1)) {
								v40 = orr_r(v22, v1);
								(v43, v44) = (v40, v21);
								break 'b10;
							} else {
								(v43, v44) = (v22, v23);
								break 'b10;
							}
						}
						v45 = bic_r(v1, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v21.wrapping_add(1u32);
							if v46 {
								v51 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v48 < v51)) {
									(v21, v22, v23) = (v48, v43, v44);
									continue 'l6;
								} else {
									(v33, v34) = (v43, v44);
									break 'b7;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b7;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v6, v11);
					break 'b7;
				}
			}
			v35 = bic_r(v1, v33);
			v36 = if any(&v35) { 4294967295u32 } else { v34 };
			v19 = v36;
			break 'b3;
		}
	}
	return v19;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i136a5158ff019922(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = iad53dd0d90417a96(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i137b528c1f37e80e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	v2 = k;
	v17 = add64(a2, splat64(228u64 as u64));
	v18 = lda_u32(v17, v2);
	v19 = add_r(v18, splat(1u32 as u32));
	v20 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v19); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
	v21 = lda_u32(v17, v2);
	v22 = add_r(v21, splat(1u32 as u32));
	v23 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v22); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
	v24 = i89dca983723b3c14(cx, fp.wrapping_add(22016), v2, a0, a2, v20);
	v25 = i89dca983723b3c14(cx, fp.wrapping_add(38400), v2, a0, a2, v20);
	v29 = lda_u32_o(add64(a0, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
	v31 = cne_r(v29, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = add64(a2, splat64(220u64 as u64));
		v37 = lda_u32(v36, v33);
		(v40, v41, v42) = (v33, splat(0u32 as u32), v37);
		'l3: loop {
			'b8: {
				v43 = any(&v40);
				if v43 {
					v63 = clt_r(v41, v42);
					v64 = and_r(v40, v63);
					v65 = any(&v64);
					if v65 {
						v69 = R([{ let r = 0usize; vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1)) }]);
						v70 = lda_u64(a1, v64);
						v71 = lda_u32(v36, v64);
						v78 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v20, v71), v69))), R([vdupq_n_u32(0); 1]))), v64);
						v79 = lda_u64(a1, v64);
						v81 = lda_u32(add64(a1, splat64(20u64 as u64)), v64);
						v86 = lda_u64(add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v78)), R([vdupq_n_u32(0); 1]))), v64);
						v87 = lo::<1, 2>(v86);
						v88 = lda_u32(v17, v64);
						v92 = clt_r(and_r(v87, sub_r(v88, splat(1u32 as u32))), v23);
						v93 = and_r(v64, v92);
						v94 = bic_r(v64, v92);
						v96 = bsl_r(v93, add_r(v69, splat(1u32 as u32)), v41);
						v97 = bsl_r(v94, v69, v42);
						v98 = bic_r(v64, v32);
						(v40, v41, v42) = (v98, v96, v97);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add_r(v24, splat(32u32 as u32));
			v48 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v51 = lda_u32_o(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 1]))), v33);
			v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))));
			sta_u32_o(add64(a0, cat_w(add_r(v55, mul_r(splat(4u32 as u32), v23)), R([vdupq_n_u32(0); 1]))), v33, v41);
			return ;
		}
	} else {
		return ;
	}
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13888049e247ea3d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v15 = v14;
			v16 = and_r(v1, v15);
			v17 = bic_r(v1, v15);
			v19 = lda_u32(add64(a0, splat64(48u64 as u64)), v16);
			v21 = lda_u32(add64(a0, splat64(44u64 as u64)), v16);
			v22 = sub_r(v19, v21);
			v23 = any(&v17);
			if v23 {
				v29 = add64(a0, splat64(16u64 as u64));
				v30 = lda_u64(v29, v17);
				v31 = i9312600e2c3a4a18(cx, fp.wrapping_add(3072), v17, v30);
				v32 = lda_u64(v29, v17);
				v34 = lda_u32_o(add64(v32, splat64(8u64 as u64)), v17);
				v36 = bsl_r(v17, sub_r(v31, v34), v22);
				v27 = v36;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = ib2bd8a6116df59a0(cx, fp.wrapping_add(0), v1, v7);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i139f3aa210707a23(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v81: bool;
	let mut v78: u32;
	let mut v79: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(21504), v10);
	v52 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(21504), v10, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(21504), v10, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v74 = (v73 != 0u32);
			if v74 {
				v81 = v74;
				break 'b5;
			} else {
				v78 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 0u32);
				v81 = v79;
				break 'b5;
			}
		}
		if v81 {
			return ;
		} else {
			v85 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v86 = add_r(splat(v85 as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v10, v93);
			v95 = bic_r(v10, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v100 = i3da52405010071fc(cx, fp.wrapping_add(21504), v95, v49, v99);
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = i3da52405010071fc(cx, fp.wrapping_add(21504), v95, v49, v102);
				v105 = (((v100.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v106 = v103.wrapping_add(320u64);
				(((v106 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v105)));
				(((v103.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v105);
				v112 = v100.wrapping_add(336u64);
				v114 = mul64(cat_w(v86, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
				v116 = ld_u64((0u64.wrapping_add((v112 as u64))) as *const u8, ix_on(v95, v86), 8);
				v117 = v103.wrapping_add(336u64);
				v118 = add64(splat64(v117 as u64), v114);
				{ let i = words1(v86); stj_u64(v95, mul64(v116, v116), |j| ((0u64.wrapping_add((v117 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_map_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13a68c9164393f17(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ied67be8d2e675493(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `text_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13b0cf0af4dedba8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v14: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v14 = false;
	v15 = fla((fp as u64).wrapping_add(1536), 40);
	v16 = fla((fp as u64).wrapping_add(8448), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v19 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
	v20 = fla((fp as u64).wrapping_add(9728), 40);
	v21 = add64(v20, splat64(0u64 as u64));
	v22 = add64(v16, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	v24 = add64(v20, splat64(24u64 as u64));
	stj_u32(v1, v19, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v26 = add64(v20, splat64(28u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v28 = add64(v20, splat64(32u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v30 = add64(v20, splat64(36u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(2816), 4);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(9728), &v1, 40);
	v35 = fla((fp as u64).wrapping_add(4096), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v38 = lda_u32_o(add64(a1, splat64(8u64 as u64)), v1);
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	stj_u32(v1, v38, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v44 = fla((fp as u64).wrapping_add(5376), 4);
	cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(9728), &v1, 40);
	(v48, v49, v50) = (v1, splat(if v14 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v51 = i50c446480e91a949(cx, fp.wrapping_add(7680), v48, v15);
		v52 = i50c446480e91a949(cx, fp.wrapping_add(7680), v48, v35);
		v54 = cne_r(v51, v52);
		v55 = and_r(v48, v54);
		v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v49);
		v57 = orr_r(v50, v55);
		v58 = bic_r(v48, v57);
		v60 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v51.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
		v61 = and_r(v58, v60);
		v63 = bsl_r(v61, ceq_r(v51, splat((-1i64 as i32) as u32)), v56);
		v64 = orr_r(v57, v61);
		v65 = bic_r(v48, v64);
		v66 = any(&v65);
		if v66 {
			(v48, v49, v50) = (v65, v63, v64);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `po_line_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13bef30bb2a1aacc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) {
	let mut v3: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v83: R<1>;
	let mut v111: R<1>;
	let mut v84: R<2>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	'b3: {
		v3 = k;
		v32 = lda_u32_o(add64(a1, cat_w(a5, R([vdupq_n_u32(0); 1]))), v3);
		v34 = sx64(v32);
		v38 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v40 = sx64(v38);
		v41 = add64(a0, splat64(176u64 as u64));
		v42 = lda_u32(v41, v3);
		v44 = ceq_r(v42, splat(4294967295u32 as u32));
		v45 = bic_r(v3, v44);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u32(v41, v45);
			v49 = (words1(v48)[first(&v45) & 7] as u32);
			v50 = i1167a6e8f5835de5(cx, fp.wrapping_add(12800), v45, a0, v49, v34, v40);
			v51 = bsl_r(v45, v50, splat(4294967295u32 as u32));
			v54 = v51;
			break 'b3;
		} else {
			v54 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = bic_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			v60 = lda_u32(v41, v57);
			v61 = iaaef0555156b2dbf(cx, fp.wrapping_add(12800), v57, a0, v60, v54, splat(2u32 as u32));
			v62 = bsl_w(v57, v61, splat64((0i64 as i64) as u64));
			v65 = v62;
			break 'b6;
		} else {
			v65 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	v69 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v71 = ceq_r(v69, splat(2u32 as u32));
	v72 = bic_r(v3, v71);
	v73 = bsl_r(v72, splat(0u32 as u32), splat(1u32 as u32));
	v75 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v76 = i8899a742db0f1927(cx, fp.wrapping_add(12800), v3, a0, v34, v40, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
	(v78, v79, v80) = (v3, v76, splat(0u32 as u32));
	'l7: loop {
		'b12: {
			v81 = any(&v78);
			if v81 {
				v105 = cne_r(v79, splat(4294967295u32 as u32));
				v106 = and_r(v78, v105);
				v107 = any(&v106);
				if v107 {
					v111 = bsl_r(v106, add_r(v80, splat(1u32 as u32)), v80);
					if v107 {
						v114 = add64(a0, splat64(180u64 as u64));
						v115 = lda_u32(v114, v106);
						v116 = iaaef0555156b2dbf(cx, fp.wrapping_add(20480), v106, a0, v115, v79, splat(2u32 as u32));
						v117 = lda_u32(v114, v106);
						v118 = iaaef0555156b2dbf(cx, fp.wrapping_add(20480), v106, a0, v117, v79, splat(3u32 as u32));
						v119 = i8899a742db0f1927(cx, fp.wrapping_add(12800), v106, a0, v34, v40, splat(if false { u32::MAX } else { 0 }), v116, v118);
						(v78, v79, v80) = (v106, v119, v111);
						continue 'l7;
					} else {
						v83 = v111;
						break 'b12;
					}
				} else {
					v83 = v80;
					break 'b12;
				}
			} else {
				v83 = v80;
				break 'b12;
			}
		}
		v84 = fla((fp as u64).wrapping_add(10752), 64);
		stj_u64(v3, a1, |j| (((fp as u64).wrapping_add(10752).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, a2, |j| (((fp as u64).wrapping_add(10752).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, a3, |j| (((fp as u64).wrapping_add(10752).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, v34, |j| (((fp as u64).wrapping_add(10752).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, v40, |j| (((fp as u64).wrapping_add(10752).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, v65, |j| (((fp as u64).wrapping_add(10752).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u32(v3, v73, |j| (((fp as u64).wrapping_add(10752).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u32(v3, v83, |j| (((fp as u64).wrapping_add(10752).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u32(v3, v75, |j| (((fp as u64).wrapping_add(10752).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		return ;
	}
}

/// `wv_present`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14014998dd3460c2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v95: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v195: R<1>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v196: R<1>;
	let mut v220: R<1>;
	'b5: {
		v3 = k;
		v28 = (l64(a0)[first(&v3) & 7] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = (l64(a1)[first(&v3) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a2)[first(&v3) & 7] as u64);
		v39 = eq64(a2, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = orr_r(v36, v40);
		v42 = any(&v41);
		if v42 {
			v50 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
			v51 = sub_r(v50, splat(1u32 as u32));
			v52 = i1093222ef49d2dd3(cx, fp.wrapping_add(14848), v3, a0, a1, a3, a5, a6, v51);
			v53 = add64(a2, splat64(52u64 as u64));
			v54 = lda_u32(v53, v3);
			v55 = ceq_r(v54, splat(4u32 as u32));
			v56 = v55;
			v57 = and_r(v3, v56);
			v58 = add64(a2, splat64(44u64 as u64));
			v59 = lda_u32(v58, v57);
			v61 = and_r(v55, ceq_r(v59, splat(1u32 as u32)));
			v62 = v61;
			v63 = and_r(v3, v62);
			v64 = add64(a2, splat64(48u64 as u64));
			v65 = lda_u32(v64, v63);
			v69 = and_r(v61, lt64s(cat_w(v65, R([vdupq_n_u32(0); 1])), v52));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				v78 = lda_u32(v53, v71);
				v79 = ceq_r(v78, splat(4u32 as u32));
				v80 = v79;
				v81 = and_r(v71, v80);
				v82 = lda_u32(v58, v81);
				v84 = and_r(v79, ceq_r(v82, splat(1u32 as u32)));
				v85 = v84;
				v86 = and_r(v71, v85);
				v87 = lda_u32(v64, v86);
				v90 = and_r(v84, eq64(v52, cat_w(v87, R([vdupq_n_u32(0); 1]))));
				(v93, v94) = (v71, 0u32);
				'l6: loop {
					'b11: {
						v95 = any(&v93);
						if v95 {
							v108 = clt_r(splat(v94 as u32), v51);
							v109 = and_r(v93, v108);
							v110 = any(&v109);
							if v110 {
								v113 = fla((fp as u64).wrapping_add(9728), 128);
								v115 = ((v94 as u64)).wrapping_mul(8u64);
								v116 = add64(v113, splat64(v115 as u64));
								v117 = i1093222ef49d2dd3(cx, fp.wrapping_add(14848), v109, a0, a1, a3, a5, a6, splat(v94 as u32));
								stj_u64(v109, v117, |j| (((fp as u64).wrapping_add(9728).wrapping_add((v115 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
								v119 = bic_r(v109, v70);
								v120 = any(&v119);
								if v120 {
									v123 = v94.wrapping_add(1u32);
									(v93, v94) = (v119, v123);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v97 = fla((fp as u64).wrapping_add(9728), 128);
					v98 = ib8e53a0bd9398e9b(cx, fp.wrapping_add(14848), v71, a0, a1, a2, a4, v97, v51);
					v100 = ceq_r(v98, splat(0u32 as u32));
					v101 = and_r(v71, v100);
					v102 = bsl_r(v101, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v103 = orr_r(v70, v101);
					v104 = bic_r(v71, v103);
					v105 = any(&v104);
					if v105 {
						v128 = cne_r(and_r(v98, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v129 = and_r(v104, v128);
						v131 = bsl_r(v129, ceq_r(v90, R([vdupq_n_u32(0); 1])), v102);
						v132 = orr_r(v103, v129);
						v133 = bic_r(v104, v132);
						v134 = any(&v133);
						if v134 {
							'b20: {
								v138 = sub_r(and_r(v98, splat(268435455u32 as u32)), splat(1u32 as u32));
								v139 = a7;
								v140 = and_r(v133, v139);
								v141 = any(&v140);
								if v141 {
									v145 = lda_u64(add64(a2, splat64(8u64 as u64)), v140);
									v150 = lda_u32_o(add64(v145, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v140);
									v152 = bsl_r(v140, cge_r(v138, v150), a7);
									v155 = v152;
									break 'b20;
								} else {
									v155 = a7;
									break 'b20;
								}
							}
							'b23: {
								v156 = v155;
								v157 = and_r(v133, v156);
								v158 = any(&v157);
								if v158 {
									v161 = lda_u64(add64(a2, splat64(8u64 as u64)), v157);
									v167 = lda_u32_o(add64(v161, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v157);
									v169 = bsl_r(v157, clt_r(v138, v167), v155);
									v172 = v169;
									break 'b23;
								} else {
									v172 = v155;
									break 'b23;
								}
							}
							'b28: {
								v173 = v172;
								v174 = and_r(v133, v173);
								v175 = any(&v174);
								if v175 {
									'b29: {
										v177 = lda_u32(v53, v174);
										v178 = ceq_r(v177, splat(2u32 as u32));
										v179 = v178;
										v180 = and_r(v174, v179);
										v181 = lda_u32(v58, v180);
										v183 = and_r(v178, ceq_r(v181, splat(1u32 as u32)));
										v184 = v183;
										v185 = and_r(v174, v184);
										v187 = lda_u32(add64(a2, splat64(40u64 as u64)), v185);
										v189 = and_r(v183, cne_r(v187, splat(0u32 as u32)));
										v190 = v189;
										v191 = bic_r(v174, v190);
										v192 = any(&v191);
										if v192 {
											v198 = lda_u64(a2, v191);
											v200 = lda_u32(add64(a2, splat64(32u64 as u64)), v191);
											v205 = lda_u32_o(add64(v198, mul64(cat_w(add_r(v200, a4), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v191);
											v206 = i1a9b9e697edaab4d(cx, fp.wrapping_add(23040), v191, a0, v205);
											v208 = lda_u64_o(add64(v206, splat64(600u64 as u64)), v191);
											v214 = lda_u32_o(add64(v206, add64(v208, cat_w(mul_r(splat(4u32 as u32), v138), R([vdupq_n_u32(0); 1])))), v191);
											v216 = bsl_r(v191, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v214.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v189);
											v219 = v216;
											break 'b29;
										} else {
											v219 = v189;
											break 'b29;
										}
									}
									v220 = bsl_r(v174, v219, v172);
									v195 = v220;
									break 'b28;
								} else {
									v195 = v172;
									break 'b28;
								}
							}
							v196 = bsl_r(v133, v195, v131);
							v76 = v196;
							break 'b5;
						} else {
							v76 = v131;
							break 'b5;
						}
					} else {
						v76 = v102;
						break 'b5;
					}
				}
			} else {
				v76 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v74 = i930e62afb73b2ac0(cx, fp.wrapping_add(0), v3, v28, v32, v37, a3, a4, a5, a6, a7);
			v76 = v74;
			break 'b5;
		}
	}
	return v76;
}

/// `extra_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i141e024dd3ed6d00(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v28: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v45: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v69: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v37 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v39 = clt_r(splat(v24 as u32), v37);
						v40 = and_r(v23, v39);
						v41 = any(&v40);
						if v41 {
							v45 = 64u32.wrapping_add(v24.wrapping_mul(16u32));
							v48 = lda_u32(add64(a0, splat64(((v45 as u64)) as u64)), v40);
							v49 = ceq_r(v48, splat(32u32 as u32));
							v50 = v49;
							v51 = and_r(v40, v50);
							v53 = bsl_r(v51, sub_r(v25, splat(1u32 as u32)), v25);
							v56 = bsl_r(v51, ceq_r(v25, splat(0u32 as u32)), v49);
							v57 = and_r(v40, v56);
							v61 = lda_u8(add64(a0, splat64(((v45.wrapping_add(8u32) as u64)) as u64)), v57);
							v63 = bsl_r(v57, v61, v26);
							v64 = orr_r(v27, v57);
							v65 = bic_r(v40, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v24.wrapping_add(1u32);
								(v23, v24, v25, v26, v27) = (v65, v69, v53, v63, v64);
								continue 'l3;
							} else {
								(v30, v31, v32) = (v64, v53, v63);
								break 'b9;
							}
						} else {
							(v30, v31, v32) = (v27, v25, v26);
							break 'b9;
						}
					} else {
						(v30, v31, v32) = (v27, v25, v26);
						break 'b9;
					}
				}
				v33 = bic_r(v1, v30);
				v34 = bsl_r(v33, v31, v32);
				v21 = v34;
				break 'b4;
			}
		} else {
			v19 = i6976dec6477a6ec6(cx, fp.wrapping_add(0), v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1426f4aa33195dc7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i0dcd07ff60e89697(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id0ada85bff31fcd8(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `chains_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i144ab7b23e01b27c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i70c93f1c1f7ed5ac(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i144cdde0eb2c3645(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v47: u32;
	let mut v45: u32;
	let mut v53: u32;
	let mut v51: u32;
	let mut v59: u32;
	let mut v57: u32;
	let mut v65: u32;
	let mut v63: u32;
	let mut v71: u32;
	let mut v69: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v83: u32;
	let mut v81: u32;
	let mut v89: u32;
	let mut v87: u32;
	let mut v95: u32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	'b3: {
		v0 = k;
		v23 = (((a1 as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v40 = (fp as u64).wrapping_add(7936);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 176);
		if ((v23 == 18446744073709551615u64)) {
			v47 = 4294967295u32;
			break 'b3;
		} else {
			v45 = (v23 as u32);
			v47 = v45;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 18446744073709551615u64)) {
			v53 = 4294967295u32;
			break 'b6;
		} else {
			v51 = (v25 as u32);
			v53 = v51;
			break 'b6;
		}
	}
	'b9: {
		if ((v27 == 18446744073709551615u64)) {
			v59 = 4294967295u32;
			break 'b9;
		} else {
			v57 = (v27 as u32);
			v59 = v57;
			break 'b9;
		}
	}
	'b12: {
		if ((v29 == 18446744073709551615u64)) {
			v65 = 4294967295u32;
			break 'b12;
		} else {
			v63 = (v29 as u32);
			v65 = v63;
			break 'b12;
		}
	}
	'b15: {
		if ((v31 == 18446744073709551615u64)) {
			v71 = 4294967295u32;
			break 'b15;
		} else {
			v69 = (v31 as u32);
			v71 = v69;
			break 'b15;
		}
	}
	'b18: {
		if ((v33 == 18446744073709551615u64)) {
			v77 = 4294967295u32;
			break 'b18;
		} else {
			v75 = (v33 as u32);
			v77 = v75;
			break 'b18;
		}
	}
	'b21: {
		if ((v35 == 18446744073709551615u64)) {
			v83 = 4294967295u32;
			break 'b21;
		} else {
			v81 = (v35 as u32);
			v83 = v81;
			break 'b21;
		}
	}
	'b24: {
		if ((v37 == 18446744073709551615u64)) {
			v89 = 4294967295u32;
			break 'b24;
		} else {
			v87 = (v37 as u32);
			v89 = v87;
			break 'b24;
		}
	}
	'b27: {
		if ((v39 == 18446744073709551615u64)) {
			v95 = 4294967295u32;
			break 'b27;
		} else {
			v93 = (v39 as u32);
			v95 = v93;
			break 'b27;
		}
	}
	v96 = (fp as u64).wrapping_add(14848);
	v97 = v96.wrapping_add(0u64);
	v98 = v40.wrapping_add(0u64);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	(((v96.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v47);
	(((v96.wrapping_add(180u64) as u64)) as *mut u32).write_unaligned(v53);
	(((v96.wrapping_add(184u64) as u64)) as *mut u32).write_unaligned(v59);
	(((v96.wrapping_add(188u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v96.wrapping_add(192u64) as u64)) as *mut u32).write_unaligned(v71);
	(((v96.wrapping_add(196u64) as u64)) as *mut u32).write_unaligned(v77);
	(((v96.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v83);
	(((v96.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v89);
	(((v96.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v95);
	return ;
}

/// `house_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i144d47f619f3fe2c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v235: u64;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v177: u32;
	let mut v178: u64;
	let mut v191: u32;
	let mut v194: u32;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v204: R<1>;
	let mut v206: R<2>;
	let mut v208: u64;
	let mut v237: u64;
	let mut v210: R<1>;
	let mut v212: u32;
	let mut v219: u32;
	let mut v227: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(23552), v7);
	v69 = (fp as u64).wrapping_add(40448);
	core::ptr::copy((v69 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(23552), v7, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(23552), v7, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v7, v113);
			v115 = bic_r(v7, v114);
			v116 = any(&v115);
			if v116 {
				'b12: {
					v118 = (fp as u64).wrapping_add(23808);
					core::ptr::copy((v66 as u64) as *const u8, (v118 as u64) as *mut u8, 176);
					v121 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v122 = i3da52405010071fc(cx, fp.wrapping_add(30208), v115, v118, v121);
					v123 = (((v83 as u64)) as *const u64).read_unaligned();
					v125 = v122.wrapping_add(((v123 as u64)));
					v127 = (((v125.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v125.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					if ((v127 < v129)) {
						v135 = v127;
						break 'b12;
					} else {
						v135 = v129;
						break 'b12;
					}
				}
				v137 = cge_r(v106, splat(v135 as u32));
				v138 = and_r(v115, v137);
				v139 = orr_r(v114, v138);
				v140 = bic_r(v115, v139);
				v141 = any(&v140);
				if v141 {
					v143 = ie250cbed1a946b99(cx, fp.wrapping_add(23552), v140, v125, v106, 0u32);
					v145 = i6c2029adf23c09f0(cx, fp.wrapping_add(23552), v140, v66, (lo::<1, 2>(v143)));
					v146 = ie250cbed1a946b99(cx, fp.wrapping_add(23552), v140, v125, v106, 1u32);
					v147 = lo::<1, 2>(v146);
					v148 = ie250cbed1a946b99(cx, fp.wrapping_add(23552), v140, v125, v106, 2u32);
					v149 = lo::<1, 2>(v148);
					v150 = fla((fp as u64).wrapping_add(20992), 4);
					v235 = (fp as u64).wrapping_add(20992);
					zrow((fp as u64).wrapping_add(20992), &v140, 32);
					{ let v = splat(1779033703u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v153 = fla((fp as u64).wrapping_add(21120), 4);
					{ let v = splat(3144134277u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v155 = fla((fp as u64).wrapping_add(21248), 4);
					{ let v = splat(1013904242u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v157 = fla((fp as u64).wrapping_add(21376), 4);
					{ let v = splat(2773480762u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v159 = fla((fp as u64).wrapping_add(21504), 4);
					{ let v = splat(1359893119u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v161 = fla((fp as u64).wrapping_add(21632), 4);
					{ let v = splat(2600822924u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v163 = fla((fp as u64).wrapping_add(21760), 4);
					{ let v = splat(528734635u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v165 = fla((fp as u64).wrapping_add(21888), 4);
					{ let v = splat(1541459225u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v169 = R([{ let r = 0usize; vshlq_u32(add_r(add_r(v149, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
					(v172, v173) = (v140, 0u32);
					'l15: loop {
						'b20: {
							v174 = any(&v172);
							if v174 {
								v181 = clt_r(splat(v173 as u32), v169);
								v182 = and_r(v172, v181);
								v183 = any(&v182);
								if v183 {
									ic69cb21c1ff7449b(cx, fp.wrapping_add(23552), v182, v235, v145, v147, v149, v173);
									v187 = bic_r(v182, v139);
									v188 = any(&v187);
									if v188 {
										v191 = v173.wrapping_add(1u32);
										(v172, v173) = (v187, v191);
										continue 'l15;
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
						v177 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v178 = i3da52405010071fc(cx, fp.wrapping_add(23552), v140, v66, v177);
						if v141 {
							v194 = 0u32;
							'l25: loop {
								'b29: {
									if v141 {
										v199 = 0u32;
										'l28: loop {
											v201 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v106));
											v202 = 4u32.wrapping_mul(v194);
											v204 = add_r(add_r(v201, splat(v202 as u32)), splat(v199 as u32));
											v206 = add64(splat64(v178 as u64), cat_w(v204, R([vdupq_n_u32(0); 1])));
											v208 = ((v194 as u64)).wrapping_mul(4u64);
											v237 = v208.wrapping_shl(5u64 as u32);
											v210 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20992).wrapping_add((v237 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
											v212 = 24u32.wrapping_sub(8u32.wrapping_mul(v199));
											{ let i = words1(v204); stj_u8(v140, and_r(R([{ let r = 0usize; vshlq_u32(v210.0[r], vdupq_n_s32(-(((v212 as u32) % 32) as i32))) }]), splat(0xff)), |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v141 {
												v219 = v199.wrapping_add(1u32);
												if v141 {
													if ((v219 < 4u32)) {
														v199 = v219;
														continue 'l28;
													} else {
														break 'b29;
													}
												} else {
													break 'b29;
												}
											} else {
												break 'b29;
											}
										}
									} else {
										break 'b29;
									}
								}
								if v141 {
									v227 = v194.wrapping_add(1u32);
									if v141 {
										if ((v227 < 8u32)) {
											v194 = v227;
											continue 'l25;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `po_added`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1476a09e7b4688cc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b3: {
		v2 = k;
		v54 = fla((fp as u64).wrapping_add(0), 4);
		v55 = (fp as u64).wrapping_add(0);
		v56 = a0.wrapping_sub(v55);
		v57 = add64(v54, splat64(v56 as u64));
		v10 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		v11 = i83e385296a72f8ab(cx, fp.wrapping_add(2560), v2, v10, 65536u64);
		v13 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(512u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		v14 = add64(v11, v13);
		v16 = lt64(v14, v11);
		v17 = bic_r(v2, v16);
		v18 = bsl_w(v17, v14, splat64(18446744073709551615u64 as u64));
		v19 = ge64(splat64(4294967295u64 as u64), a2);
		v22 = and_r(v19, ge64(splat64(4294967295u64 as u64), v18));
		v23 = and_r(v2, v22);
		v25 = shr64(mul64(a2, v18), (16u64 as u32) % 64);
		v26 = bic_r(v2, v23);
		v27 = any(&v26);
		if v27 {
			v30 = ge64(a2, v18);
			v31 = bic_r(v26, v30);
			v32 = bsl_w(v31, v18, a2);
			v33 = bsl_w(v31, a2, v18);
			v35 = if5da3d5a5da37f56(cx, fp.wrapping_add(4096), v26, shr64(v32, (16u64 as u32) % 64), v33);
			v36 = bsl_w(v26, v35, v25);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v25;
			break 'b3;
		}
	}
	v40 = add64(a1, v39);
	v42 = lt64(v40, a1);
	v43 = bic_r(v2, v42);
	v44 = bsl_w(v43, v40, splat64(18446744073709551615u64 as u64));
	v46 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(1024u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(1024u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
	v47 = i83e385296a72f8ab(cx, fp.wrapping_add(2560), v2, v46, 65536u64);
	v48 = add64(v44, v47);
	v50 = lt64(v48, v44);
	v51 = bic_r(v2, v50);
	return bsl_w(v51, v48, splat64(18446744073709551615u64 as u64));
}

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14844103b0fe4958(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v23: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = i6c2029adf23c09f0(cx, fp.wrapping_add(7168), v28, a0, v17);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i7acbdd3063e0bc19(cx, fp.wrapping_add(7168), v38, v32);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}


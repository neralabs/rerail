//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_retract_header_items_inner`, called.
pub(super) unsafe extern "C" fn i8e94b2a2d896ed1a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `fx_rounds_own`, called.
pub(super) unsafe extern "C" fn i8ee15ab31575988b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: bool;
	let mut v40: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = i575644dad12e662b(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, a1, a2);
		v16 = (v15 != 4294967295u32);
		if v16 {
			v18 = (v12 != 0u32);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		if v21 {
			v24 = v14.wrapping_mul(8u32).wrapping_add(v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v32 = (((a0.wrapping_add(((v26.wrapping_add(128u32.wrapping_mul(v24)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (v32 != 0u32);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v21;
			break 'b6;
		}
	}
	'b9: {
		if v36 {
			v40 = v15;
			break 'b9;
		} else {
			v40 = 4294967295u32;
			break 'b9;
		}
	}
	return v40;
}

/// `sk_reading`, called.
pub(super) unsafe extern "C" fn i8ef074031e800792(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v8: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v447: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v84: u32;
	let mut v92: R<4>;
	let mut v93: u32;
	let mut v116: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v158: R<2>;
	let mut v159: u64;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v154: bool;
	let mut v162: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v210: R<4>;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v225: bool;
	let mut v217: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v193: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v439: R<4>;
	let mut v444: R<2>;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v247: bool;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v296: bool;
	let mut v288: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v264: R<4>;
	let mut v267: R<4>;
	let mut v270: R<4>;
	let mut v319: R<4>;
	let mut v320: R<4>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v333: R<4>;
	let mut v336: R<4>;
	let mut v337: bool;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v340: u64;
	let mut v364: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v272: u64;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v381: R<4>;
	let mut v383: R<4>;
	let mut v384: bool;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v408: R<4>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v420: R<4>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v401: R<4>;
	let mut v405: u64;
	'b5: {
		v8 = k;
		v24 = (l64(a0)[first(&v8) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = (l64(a3)[first(&v8) & 7] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v8, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((fp as u64).wrapping_add(1024), 4);
			v447 = (fp as u64).wrapping_add(1024);
			{ let v: R<4> = a0; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v37 = fla((fp as u64).wrapping_add(1280), 4);
			{ let v = a1; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v39 = fla((fp as u64).wrapping_add(1408), 4);
			{ let v = a2; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v41 = fla((fp as u64).wrapping_add(1536), 4);
			{ let v = and_r(splat(if true { u32::MAX } else { 0 }), splat(1)); stj_u8(v8, v, |j| (((fp as u64).wrapping_add(1536)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
			v43 = ida0df3bf602f9a5a(cx, fp.wrapping_add(5632), v8[0], v8[1], v447);
			v46 = cne_r(v43, splat(1u32 as u32));
			v47 = and_r(v8, v46);
			v48 = bic_r(v8, v47);
			v49 = any(&v48);
			if v49 {
				'b9: {
					v55 = ida0df3bf602f9a5a(cx, fp.wrapping_add(5632), v48[0], v48[1], v447);
					v56 = v55;
					v57 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v48[0], v48[1], v447);
					if v49 {
						(v60, v61, v62) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
						'l8: loop {
							v63 = ida0df3bf602f9a5a(cx, fp.wrapping_add(5632), v48[0], v48[1], v447);
							v64 = v63;
							v66 = cgt_r(v64, splat(40u32 as u32));
							v67 = bic_r(v48, v66);
							v72 = add64(v60, bsl_w(v67, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(splat(40u32 as u32), v64), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64)));
							v74 = ceq_r(v64, splat(0u32 as u32));
							v75 = bic_r(v48, v74);
							v77 = add_r(v61, bsl_r(v75, splat(0u32 as u32), splat(1u32 as u32)));
							if v49 {
								v84 = v62.wrapping_add(1u32);
								if v49 {
									if ((v84 < 256u32)) {
										(v60, v61, v62) = (v72, v77, v84);
										continue 'l8;
									} else {
										(v79, v80) = (v72, v77);
										break 'b9;
									}
								} else {
									(v79, v80) = (v72, v77);
									break 'b9;
								}
							} else {
								(v79, v80) = (v72, v77);
								break 'b9;
							}
						}
					} else {
						(v79, v80) = (splat64(0u64 as u64), splat(0u32 as u32));
						break 'b9;
					}
				}
				'b17: {
					if v49 {
						(v92, v93) = (splat64(0u64 as u64), 0u32);
						'l16: loop {
							v94 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v48[0], v48[1], v447);
							v96 = shr64(v94, (1u64 as u32) % 64);
							v102 = sx64((lo::<2, 4>(eor_r(v96, sub64(R([vdupq_n_u32(0); 4]), and_r(v94, splat64(1u64 as u64)))))));
							v104 = lt64s(v102, splat64((0i64 as i64) as u64));
							v105 = bic_r(v48, v104);
							v108 = bsl_w(v105, v102, sub64(R([vdupq_n_u32(0); 4]), v102));
							v110 = add64(v92, mul64(v108, v108));
							v112 = lt64(v110, v92);
							v113 = bic_r(v48, v112);
							v114 = bsl_w(v113, v110, splat64(18446744073709551615u64 as u64));
							if v49 {
								v128 = v93.wrapping_add(1u32);
								if v49 {
									if ((v128 < 256u32)) {
										(v92, v93) = (v114, v128);
										continue 'l16;
									} else {
										v116 = v114;
										break 'b17;
									}
								} else {
									v116 = v114;
									break 'b17;
								}
							} else {
								v116 = v114;
								break 'b17;
							}
						}
					} else {
						v116 = splat64(0u64 as u64);
						break 'b17;
					}
				}
				v117 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v48[0], v48[1], v447);
				v118 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 2]));
				v121 = and_r(v48, v120);
				v122 = orr_r(v47, v121);
				v123 = bic_r(v48, v122);
				v124 = any(&v123);
				if v124 {
					'b32: {
						v137 = ceq_r(v56, splat(0u32 as u32));
						v138 = and_r(v123, v137);
						v139 = bic_r(v123, v137);
						v140 = any(&v138);
						if v140 {
							v144 = lt64(splat64(64u64 as u64), v117);
							v145 = and_r(v138, v144);
							v146 = orr_r(v122, v145);
							v147 = bic_r(v138, v146);
							v148 = any(&v147);
							if v148 {
								(v158, v159, v160, v161) = (v147, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
								'l33: loop {
									v162 = any(&v158);
									if v162 {
										v164 = lt64(splat64(v159 as u64), v117);
										v165 = v164;
										v166 = and_r(v158, v165);
										v167 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
										v169 = and_r(v164, v167);
										v170 = and_r(v158, v169);
										v171 = any(&v170);
										if v171 {
											v174 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v170[0], v170[1], v447);
											v175 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v170[0], v170[1], v447);
											v178 = lt64s(splat64((0i64 as i64) as u64), v175);
											v179 = bic_r(v170, v178);
											v181 = cat_w(bsl_r(v179, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
											v185 = bsl_w(v170, add64(v160, v181), v160);
											v188 = bsl_w(v170, add64(v161, mul64(v175, v175)), v161);
											v189 = bic_r(v170, v146);
											v190 = any(&v189);
											if v190 {
												v193 = v159.wrapping_add(1u64);
												(v158, v159, v160, v161) = (v189, v193, v185, v188);
												continue 'l33;
											} else {
												(v151, v152, v153) = (v146, v188, v185);
												break 'b32;
											}
										} else {
											(v151, v152, v153) = (v146, v161, v160);
											break 'b32;
										}
									} else {
										(v151, v152, v153) = (v146, v161, v160);
										break 'b32;
									}
								}
							} else {
								(v151, v152, v153) = (v146, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
								break 'b32;
							}
						} else {
							(v151, v152, v153) = (v122, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b32;
						}
					}
					'b40: {
						v154 = any(&v139);
						if v154 {
							'b44: {
								v197 = ceq_r(v56, splat(1u32 as u32));
								v198 = and_r(v139, v197);
								v199 = bic_r(v139, v197);
								v200 = any(&v198);
								if v200 {
									v210 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v198[0], v198[1], v447);
									(v219, v220, v221, v222, v223, v224) = (v198, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v151, v152);
									'l43: loop {
										'b57: {
											v225 = any(&v219);
											if v225 {
												v234 = lt64(splat64(v220 as u64), v117);
												v235 = v234;
												v236 = and_r(v219, v235);
												v237 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
												v239 = and_r(v234, v237);
												v240 = and_r(v219, v239);
												v241 = any(&v240);
												if v241 {
													'b64: {
														v244 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v240[0], v240[1], v447);
														v246 = bsl_w(v240, add64(v221, v244), v221);
														v247 = (v220 > 0u64);
														if v247 {
															v251 = bsl_r(v240, eq64(v244, splat64(0u64 as u64)), splat(if v247 { u32::MAX } else { 0 }));
															v254 = v251;
															break 'b64;
														} else {
															v254 = splat(if v247 { u32::MAX } else { 0 });
															break 'b64;
														}
													}
													'b76: {
														v257 = orr_r(v254, ge64(v246, splat64(4096u64 as u64)));
														v258 = and_r(v240, v257);
														v259 = bsl_r(v258, splat(if false { u32::MAX } else { 0 }), v222);
														v260 = orr_r(v223, v258);
														v261 = bic_r(v240, v260);
														v262 = any(&v261);
														if v262 {
															v264 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v261[0], v261[1], v447);
															v267 = bsl_w(v261, add64(v224, mul64(v264, v264)), v224);
															v270 = v267;
															break 'b76;
														} else {
															v270 = v224;
															break 'b76;
														}
													}
													if v262 {
														v272 = v220.wrapping_add(1u64);
														(v219, v220, v221, v222, v223, v224) = (v261, v272, v246, v259, v260, v270);
														continue 'l43;
													} else {
														(v227, v228, v229) = (v260, v259, v270);
														break 'b57;
													}
												} else {
													(v227, v228, v229) = (v223, v222, v224);
													break 'b57;
												}
											} else {
												(v227, v228, v229) = (v223, v222, v224);
												break 'b57;
											}
										}
										v230 = bic_r(v198, v227);
										v232 = bsl_w(v230, v117, v153);
										(v213, v214, v215, v216) = (v228, v227, v232, v229);
										break 'b44;
									}
								} else {
									(v213, v214, v215, v216) = (splat(if false { u32::MAX } else { 0 }), v151, v153, v152);
									break 'b44;
								}
							}
							v217 = any(&v199);
							if v217 {
								'b63: {
									v276 = ceq_r(v56, splat(2u32 as u32));
									v277 = and_r(v199, v276);
									v278 = bic_r(v199, v276);
									v279 = any(&v277);
									if v279 {
										(v290, v291, v292, v293, v294, v295) = (v277, 0u64, v213, v214, v215, v216);
										'l62: loop {
											'b73: {
												v296 = any(&v290);
												if v296 {
													v309 = lt64(splat64(v291 as u64), v117);
													v310 = v309;
													v311 = and_r(v290, v310);
													v312 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
													v314 = and_r(v309, v312);
													v315 = and_r(v290, v314);
													v316 = any(&v315);
													if v316 {
														v319 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v315[0], v315[1], v447);
														v320 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v315[0], v315[1], v447);
														v322 = ge64(v319, splat64(4294967296u64 as u64));
														v323 = and_r(v315, v322);
														v324 = bsl_r(v323, splat(if false { u32::MAX } else { 0 }), v292);
														v325 = orr_r(v293, v323);
														v326 = bic_r(v315, v325);
														v328 = lt64(splat64(0u64 as u64), v320);
														v329 = and_r(v326, v328);
														v333 = bsl_w(v329, add64(v294, splat64(1u64 as u64)), v294);
														v336 = bsl_w(v329, add64(v295, mul64(v320, v320)), v295);
														v337 = any(&v326);
														if v337 {
															v340 = v291.wrapping_add(1u64);
															(v290, v291, v292, v293, v294, v295) = (v326, v340, v324, v325, v333, v336);
															continue 'l62;
														} else {
															(v298, v299, v300, v301) = (v325, v324, v333, v336);
															break 'b73;
														}
													} else {
														(v298, v299, v300, v301) = (v293, v292, v294, v295);
														break 'b73;
													}
												} else {
													(v298, v299, v300, v301) = (v293, v292, v294, v295);
													break 'b73;
												}
											}
											v302 = bic_r(v277, v298);
											v304 = lt64(splat64(1024u64 as u64), v117);
											v305 = and_r(v302, v304);
											v306 = bsl_r(v305, splat(if false { u32::MAX } else { 0 }), v299);
											v307 = orr_r(v298, v305);
											(v284, v285, v286, v287) = (v306, v307, v300, v301);
											break 'b63;
										}
									} else {
										(v284, v285, v286, v287) = (v213, v214, v215, v216);
										break 'b63;
									}
								}
								v288 = any(&v278);
								if v288 {
									'b80: {
										v344 = ceq_r(v56, splat(3u32 as u32));
										v345 = and_r(v278, v344);
										v346 = bic_r(v278, v344);
										v347 = any(&v345);
										if v347 {
											(v359, v360, v361, v362, v363) = (v345, 0u64, splat64(0u64 as u64), v284, v285);
											'l79: loop {
												'b87: {
													v364 = any(&v359);
													if v364 {
														v371 = lt64(splat64(v360 as u64), v117);
														v372 = v371;
														v373 = and_r(v359, v372);
														v374 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
														v376 = and_r(v371, v374);
														v377 = and_r(v359, v376);
														v378 = any(&v377);
														if v378 {
															'b92: {
																v381 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v377[0], v377[1], v447);
																v383 = bsl_w(v377, add64(v361, v381), v361);
																v384 = (v360 > 0u64);
																if v384 {
																	v388 = bsl_r(v377, eq64(v381, splat64(0u64 as u64)), splat(if v384 { u32::MAX } else { 0 }));
																	v391 = v388;
																	break 'b92;
																} else {
																	v391 = splat(if v384 { u32::MAX } else { 0 });
																	break 'b92;
																}
															}
															'b95: {
																v394 = orr_r(v391, ge64(v383, splat64(8192u64 as u64)));
																v395 = and_r(v377, v394);
																v396 = bsl_r(v395, splat(if false { u32::MAX } else { 0 }), v362);
																v397 = orr_r(v363, v395);
																v398 = bic_r(v377, v397);
																v399 = any(&v398);
																if v399 {
																	v401 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v398[0], v398[1], v447);
																	break 'b95;
																} else {
																	break 'b95;
																}
															}
															if v399 {
																v405 = v360.wrapping_add(1u64);
																(v359, v360, v361, v362, v363) = (v398, v405, v383, v396, v397);
																continue 'l79;
															} else {
																(v366, v367) = (v397, v396);
																break 'b87;
															}
														} else {
															(v366, v367) = (v363, v362);
															break 'b87;
														}
													} else {
														(v366, v367) = (v363, v362);
														break 'b87;
													}
												}
												v368 = bic_r(v345, v366);
												v369 = any(&v368);
												if v369 {
													v408 = i3ae0fdfe14cb3c73(cx, fp.wrapping_add(5632), v368[0], v368[1], v79[0], v79[1], v79[2], v79[3], v80[0], v80[1], v57[0], v57[1], v57[2], v57[3]);
													v410 = bsl_w(v368, v408, v286);
													v411 = i4ff0ee04162d288b(cx, fp.wrapping_add(5632), v368[0], v368[1], v57[0], v57[1], v57[2], v57[3], v57[0], v57[1], v57[2], v57[3]);
													v413 = lt64(v116, v57);
													v414 = bic_r(v368, v413);
													v416 = lt64(v411, v116);
													v417 = bic_r(v414, v416);
													v420 = bsl_w(v368, bsl_w(v414, bsl_w(v417, v116, v411), v57), v287);
													(v352, v353, v354, v355) = (v367, v366, v410, v420);
													break 'b80;
												} else {
													(v352, v353, v354, v355) = (v367, v366, v286, v287);
													break 'b80;
												}
											}
										} else {
											(v352, v353, v354, v355) = (v284, v285, v286, v287);
											break 'b80;
										}
									}
									v356 = bsl_r(v346, splat(if false { u32::MAX } else { 0 }), v352);
									v357 = orr_r(v353, v346);
									(v203, v204, v205, v206) = (v357, v356, v354, v355);
									break 'b40;
								} else {
									(v203, v204, v205, v206) = (v285, v284, v286, v287);
									break 'b40;
								}
							} else {
								(v203, v204, v205, v206) = (v214, v213, v215, v216);
								break 'b40;
							}
						} else {
							(v203, v204, v205, v206) = (v151, splat(if false { u32::MAX } else { 0 }), v153, v152);
							break 'b40;
						}
					}
					v207 = bic_r(v123, v203);
					v208 = any(&v207);
					if v208 {
						v423 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
						v424 = ceq_r(v423, R([vdupq_n_u32(0); 2]));
						v425 = v424;
						v426 = bic_r(v207, v425);
						v427 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r))));
						v430 = orr_r(v424, cne_r(v427, a2));
						v431 = and_r(v207, v430);
						v432 = bsl_r(v431, splat(if false { u32::MAX } else { 0 }), v204);
						v433 = orr_r(v203, v431);
						v434 = bic_r(v207, v433);
						v435 = any(&v434);
						if v435 {
							sta_u64(a3, v434, v57);
							v439 = add64(a3, splat64(8u64 as u64));
							sta_u64(v439, v434, v205);
							sta_u64(add64(a3, splat64(16u64 as u64)), v434, v206);
							v444 = bsl_r(v434, splat(if true { u32::MAX } else { 0 }), v432);
							v53 = v444;
							break 'b5;
						} else {
							v53 = v432;
							break 'b5;
						}
					} else {
						v53 = v204;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = i6a7f5254c0e726de(cx, fp.wrapping_add(0), v8[0], v8[1], v24, a1[0], a1[1], a2[0], a2[1], v28);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `consolidate_seal`'s chunk of every lane.
pub(super) unsafe fn i8f05bb112414b4ea(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i3e80faad7366dd3b(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wv_head_col`, called.
pub(super) unsafe extern "C" fn i8f3532c96ae26b7a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let mut v2: R<2>;
	let mut v13: R<2>;
	let mut v20: i64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u64;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v123: R<4>;
	let mut v127: u64;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: u64;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v175: R<4>;
	let mut v179: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	'b5: {
		v2 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a3)[first(&v2) & 7] as u64);
		v40 = eq64(a3, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a4)[first(&v2) & 7] as u64);
		v45 = eq64(a4, splat64(v43 as u64));
		v46 = bic_r(v2, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a5)[first(&v2) & 7] as u64);
		v50 = eq64(a5, splat64(v48 as u64));
		v51 = bic_r(v2, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a6)[first(&v2) & 7] as u64);
		v55 = eq64(a6, splat64(v53 as u64));
		v56 = bic_r(v2, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			'b8: {
				v60 = add64(a6, splat64(324u64 as u64));
				v61 = lda_u32(v60, v2);
				v68 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
				v70 = lda_u32_o(add64(a1, splat64(488u64 as u64)), v2);
				v75 = lda_u32_o(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 2]))), v2);
				v79 = lda_u32_o(add64(a1, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v81 = cne_r(v79, splat(0u32 as u32));
				v82 = and_r(v2, v81);
				v83 = any(&v82);
				if v83 {
					'b9: {
						v89 = fla((fp as u64).wrapping_add(38912), 280);
						v90 = (l64(a0)[first(&v82) & 7] as u64);
						v92 = eq64(a0, splat64(v90 as u64));
						v93 = bic_r(v82, v92);
						v94 = (l64(a1)[first(&v82) & 7] as u64);
						v96 = eq64(a1, splat64(v94 as u64));
						v97 = bic_r(v82, v96);
						v98 = orr_r(v93, v97);
						v99 = (l64(a4)[first(&v82) & 7] as u64);
						v101 = eq64(a4, splat64(v99 as u64));
						v102 = bic_r(v82, v101);
						v103 = orr_r(v98, v102);
						v104 = (l64(a6)[first(&v82) & 7] as u64);
						v106 = eq64(a6, splat64(v104 as u64));
						v107 = bic_r(v82, v106);
						v108 = orr_r(v103, v107);
						v109 = (l64(a5)[first(&v82) & 7] as u64);
						v111 = eq64(a5, splat64(v109 as u64));
						v112 = bic_r(v82, v111);
						v113 = orr_r(v108, v112);
						v114 = any(&v113);
						if v114 {
							{ let c0: R<2> = splat(4294967295u32 as u32); let c1: R<2> = splat(4294967295u32 as u32); let c2: R<2> = splat(0u32 as u32); let c3: R<2> = splat(0u32 as u32); let c4: R<2> = splat(0u32 as u32); let c5: R<2> = splat(4294967295u32 as u32); i8259b263566456c2(cx, fp.wrapping_add(57344), v82[0], v82[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a6[0], a6[1], a6[2], a6[3], a5[0], a5[1], a5[2], a5[3], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1], c3[0], c3[1], c4[0], c4[1], c5[0], c5[1]) };
							v123 = fla((fp as u64).wrapping_add(76288), 280);
							cpyb((fp as u64).wrapping_add(38912), (fp as u64).wrapping_add(76288), &v82, 280);
							break 'b9;
						} else {
							i50e4eba25fa7306a(cx, fp.wrapping_add(57344), v82[0], v82[1], v90, v94, v99, v104, v109, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
							v127 = (fp as u64).wrapping_add(76288);
							cpy(at((fp as u64).wrapping_add(38912), iota(0), 280), [(v127 as u64); 8], &v82, 280);
							break 'b9;
						}
					}
					v130 = fla((fp as u64).wrapping_add(48128), 4);
					v132 = fla((fp as u64).wrapping_add(9472), 280);
					cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(38912), &v82, 280);
					v138 = { let c0: R<2> = add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)); ie80c685cfd6c313a(cx, fp.wrapping_add(30720), v82[0], v82[1], v132[0], v132[1], v132[2], v132[3], a7[0], a7[1], c0[0], c0[1]) };
					(v117, v118) = (v82, v138);
					break 'b8;
				} else {
					(v117, v118) = (v13, splat64(v20 as u64));
					break 'b8;
				}
			}
			v119 = bic_r(v2, v117);
			v120 = any(&v119);
			if v120 {
				'b14: {
					v140 = lda_u32(v60, v119);
					v147 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v140, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
					v148 = fla((fp as u64).wrapping_add(18688), 176);
					v150 = lda_u64_o(add64(a5, splat64(24u64 as u64)), v119);
					v151 = fla((fp as u64).wrapping_add(24320), 176);
					v152 = (l64(a0)[first(&v119) & 7] as u64);
					v154 = eq64(a0, splat64(v152 as u64));
					v155 = bic_r(v119, v154);
					v156 = (l64(a2)[first(&v119) & 7] as u64);
					v158 = eq64(a2, splat64(v156 as u64));
					v159 = bic_r(v119, v158);
					v160 = orr_r(v155, v159);
					v161 = (l64(a3)[first(&v119) & 7] as u64);
					v163 = eq64(a3, splat64(v161 as u64));
					v164 = bic_r(v119, v163);
					v165 = orr_r(v160, v164);
					v166 = (l64(v150)[first(&v119) & 7] as u64);
					v168 = eq64(v150, splat64(v166 as u64));
					v169 = bic_r(v119, v168);
					v170 = orr_r(v165, v169);
					v171 = any(&v170);
					if v171 {
						ica712ad33196d317(cx, fp.wrapping_add(30720), v119[0], v119[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v147[0], v147[1], a3[0], a3[1], a3[2], a3[3], v150[0], v150[1], v150[2], v150[3]);
						v175 = fla((fp as u64).wrapping_add(48640), 176);
						cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(48640), &v119, 176);
						break 'b14;
					} else {
						i13bea30489d1d025(cx, fp.wrapping_add(30720), v119[0], v119[1], v152, v156, v147[0], v147[1], v161, v166);
						v179 = fla((fp as u64).wrapping_add(48640), 176);
						cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(48640), &v119, 176);
						break 'b14;
					}
				}
				cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(24320), &v119, 176);
				v189 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v147), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
				v190 = v189;
				v195 = { let c0: R<2> = add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)); i0c6f005079f1dd70(cx, fp.wrapping_add(30720), v119[0], v119[1], a1[0], a1[1], a1[2], a1[3], v148[0], v148[1], v148[2], v148[3], v190[0], v190[1], v190[2], v190[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], c0[0], c0[1]) };
				v196 = bsl_w(v119, v195, v118);
				v87 = v196;
				break 'b5;
			} else {
				v87 = v118;
				break 'b5;
			}
		} else {
			v85 = ia352eb07e261186a(cx, fp.wrapping_add(0), v2[0], v2[1], v24, v28, v33, v38, v43, v48, v53, a7[0], a7[1], a8[0], a8[1], a9);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `wv_xoutputs`, called.
pub(super) unsafe extern "C" fn i8f72f2a3d07addf6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v202: u64;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v137: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v177: bool;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	'b3: {
		v5 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v34 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v5, a3), 1);
		v35 = fla((fp as u64).wrapping_add(10752), 4);
		stj_u32(v5, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10752)).wrapping_add(j as u64 * 4)) as *mut u8);
		v37 = ceq_r(v34, splat(2u32 as u32));
		v38 = v37;
		v39 = and_r(v5, v38);
		v40 = bic_r(v5, v38);
		v41 = any(&v39);
		if v41 {
			v43 = fla((fp as u64).wrapping_add(10496), 4);
			v202 = (fp as u64).wrapping_add(10496);
			v44 = { let c0: R<4> = splat64(a0 as u64); i431798f1da42853e(cx, fp.wrapping_add(11776), v39[0], v39[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a3[0], a3[1], v202, v35[0], v35[1], v35[2], v35[3]) };
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(v16 as u32);
			break 'b3;
		}
	}
	'b6: {
		v48 = bsl_r(v40, splat(4294967295u32 as u32), v47);
		v50 = cne_r(v48, splat(4294967295u32 as u32));
		v51 = and_r(v5, v50);
		v52 = any(&v51);
		if v52 {
			v54 = i60e0736a62f8a1cd(cx, fp.wrapping_add(11776), v51[0], v51[1], a0, a1[0], a1[1], a3[0], a3[1], v48[0], v48[1], a4, a5[0], a5[1]);
			(v57, v58) = (v51, v54);
			break 'b6;
		} else {
			(v57, v58) = (v13, splat(v16 as u32));
			break 'b6;
		}
	}
	'b11: {
		v59 = bic_r(v5, v57);
		v60 = any(&v59);
		if v60 {
			'b12: {
				v64 = orr_r(ceq_r(v34, splat(1u32 as u32)), v37);
				v65 = and_r(v59, v64);
				v66 = any(&v65);
				if v66 {
					v71 = { let c0: R<4> = splat64(a0 as u64); ic11811a3cb4d23d7(cx, fp.wrapping_add(11776), v65[0], v65[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a3[0], a3[1], false, a4, a5[0], a5[1]) };
					v72 = bsl_r(v65, v71, v58);
					v73 = orr_r(v57, v65);
					(v76, v77) = (v73, v72);
					break 'b12;
				} else {
					(v76, v77) = (v57, v58);
					break 'b12;
				}
			}
			v78 = bic_r(v59, v76);
			v79 = any(&v78);
			if v79 {
				'b17: {
					v82 = ceq_r(v34, splat(7u32 as u32));
					v83 = and_r(v78, v82);
					v84 = bic_r(v78, v82);
					v85 = any(&v83);
					if v85 {
						v88 = fla((fp as u64).wrapping_add(10496), 4);
						v89 = { let c0: R<4> = splat64(a0 as u64); i452d6b8f800e06fd(cx, fp.wrapping_add(11776), v83[0], v83[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2, a3[0], a3[1]) };
						v90 = v89;
						v91 = bic_r(v83, v90);
						{ let v = bsl_r(v91, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v83, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b22: {
					v96 = any(&v84);
					if v96 {
						'b23: {
							v98 = ceq_r(v34, splat(4u32 as u32));
							v99 = v98;
							v100 = and_r(v84, v99);
							v101 = any(&v100);
							if v101 {
								v113 = add_r(a3, splat(12u32 as u32));
								v116 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v100, v113), 1);
								v120 = bsl_r(v100, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v116.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v98);
								v123 = v120;
								break 'b23;
							} else {
								v123 = v98;
								break 'b23;
							}
						}
						'b31: {
							v124 = v123;
							v125 = and_r(v84, v124);
							v126 = bic_r(v84, v124);
							v127 = any(&v125);
							if v127 {
								'b32: {
									v129 = fla((fp as u64).wrapping_add(10496), 4);
									v130 = i4698e3bcc4fa782c(cx, fp.wrapping_add(11776), v125[0], v125[1], a0, a1[0], a1[1], a3[0], a3[1], 0u32);
									v131 = ceq_r(v130, R([vdupq_n_u32(0); 2]));
									v132 = v131;
									v133 = and_r(v125, v132);
									v134 = any(&v133);
									if v134 {
										v139 = i4698e3bcc4fa782c(cx, fp.wrapping_add(11776), v133[0], v133[1], a0, a1[0], a1[1], a3[0], a3[1], 1u32);
										v141 = bsl_r(v133, ceq_r(v139, R([vdupq_n_u32(0); 2])), v131);
										v144 = v141;
										break 'b32;
									} else {
										v144 = v131;
										break 'b32;
									}
								}
								v145 = v144;
								v146 = bic_r(v125, v145);
								{ let v = bsl_r(v146, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v125, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								break 'b31;
							} else {
								break 'b31;
							}
						}
						v137 = any(&v126);
						if v137 {
							'b37: {
								v152 = orr_r(ceq_r(v34, splat(3u32 as u32)), v98);
								v153 = and_r(v126, v152);
								v154 = bic_r(v126, v152);
								v155 = any(&v153);
								if v155 {
									v158 = fla((fp as u64).wrapping_add(10496), 4);
									v159 = i1b164b31fb9f87e7(cx, fp.wrapping_add(11776), v153[0], v153[1], a0, a1[0], a1[1], a3[0], a3[1], true, 0u64, 0u32);
									v160 = cgt_r(v159, splat(0u32 as u32));
									v161 = add_r(a3, splat(12u32 as u32));
									v164 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v153, v161), 1);
									v168 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
									v171 = cne_r(and_r(v160, splat(1)), v168);
									v172 = bic_r(v153, v171);
									{ let v = bsl_r(v172, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v153, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v177 = any(&v154);
							if v177 {
								v179 = fla((fp as u64).wrapping_add(10496), 4);
								v180 = add_r(a3, splat(12u32 as u32));
								v183 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v154, v180), 1);
								v184 = and_r(v183, splat(255u32 as u32));
								v186 = { let c0: R<2> = add_r(a3, splat(32u32 as u32)); i68576217f9e61812(cx, fp.wrapping_add(11776), v154[0], v154[1], a0, a1[0], a1[1], c0[0], c0[1]) };
								v188 = { let c0: R<2> = add_r(a3, splat(48u32 as u32)); i68576217f9e61812(cx, fp.wrapping_add(11776), v154[0], v154[1], a0, a1[0], a1[1], c0[0], c0[1]) };
								v189 = i9fbec71eb13966a3(cx, fp.wrapping_add(11776), v154[0], v154[1], v184[0], v184[1], v186[0], v186[1], v186[2], v186[3], v188[0], v188[1], v188[2], v188[3]);
								v190 = v189;
								v191 = bic_r(v154, v190);
								{ let v = bsl_r(v191, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v154, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								break 'b22;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b28: {
					v104 = fla((fp as u64).wrapping_add(10496), 4);
					v105 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
					v106 = ceq_r(v105, splat(1u32 as u32));
					v109 = and_r(v106, splat(if ((a4 != 0u64)) { u32::MAX } else { 0 }));
					v110 = and_r(v78, v109);
					v111 = any(&v110);
					if v111 {
						{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); i2a47b25f05f615a4(cx, fp.wrapping_add(11776), v110[0], v110[1], v31, a1[0], a1[1], a4, a5[0], a5[1], c0[0], c0[1], 4294967295u32, c1[0], c1[1]) };
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v199 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
				v200 = bsl_r(v78, v199, v77);
				v69 = v200;
				break 'b11;
			} else {
				v69 = v77;
				break 'b11;
			}
		} else {
			v69 = v58;
			break 'b11;
		}
	}
	return v69;
}

/// `text_ascii`, called.
pub(super) unsafe extern "C" fn i8fb8db3668a670ac(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v24: R<2>;
	let mut v46: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18, v19) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `layer_kills_n`, called.
pub(super) unsafe extern "C" fn i8fce8e98a657fe2b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i7979ce97031ebdec(cx, fp.wrapping_add(3072), v15[0], v15[1], v23[0], v23[1], v23[2], v23[3]);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32_o(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i163d3be5934b6f52(cx, fp.wrapping_add(0), v1[0], v1[1], v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `consolidate_enckeys_items_n`, called.
pub(super) unsafe extern "C" fn i8fdac0fe5f19ca66(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		i5aa7c7ab235f9096(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v16 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(32768), v3[0], v3[1], v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		ieb1dad3b55a1a739(cx, fp.wrapping_add(32768), v3[0], v3[1], v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = 2u32.wrapping_mul(v45).wrapping_mul(v47);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `k0_pass_keep_inner`, called.
pub(super) unsafe extern "C" fn i9026d5c471b46bc7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v16: R<2>;
	let mut v50: R<2>;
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
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: u64;
	let mut v112: u32;
	let mut v113: bool;
	let mut v127: R<2>;
	let mut v124: u32;
	let mut v125: bool;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v140: R<2>;
	let mut v136: u32;
	let mut v138: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v141: R<2>;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v161: bool;
	let mut v163: u32;
	let mut v168: i64;
	let mut v169: u32;
	let mut v170: R<4>;
	let mut v173: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v221: R<2>;
	let mut v222: u32;
	let mut v223: R<2>;
	let mut v231: R<2>;
	let mut v228: u32;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u64;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v252: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v259: u32;
	let mut v264: u32;
	let mut v267: u32;
	let mut v208: u32;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v278: u32;
	let mut v211: u64;
	let mut v244: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v290: R<2>;
	let mut v293: R<4>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v320: u32;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v305: u32;
	let mut v306: u32;
	let mut v323: u32;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v308: u32;
	let mut v333: u32;
	let mut v335: u32;
	let mut v337: u64;
	let mut v338: u32;
	let mut v347: u32;
	let mut v345: u32;
	let mut v351: u32;
	let mut v354: u32;
	let mut v355: u64;
	let mut v356: u64;
	let mut v357: u64;
	let mut v359: u64;
	let mut v360: u32;
	let mut v361: u64;
	let mut v365: bool;
	let mut v369: u32;
	let mut v370: u32;
	let mut v376: u32;
	let mut v388: u64;
	let mut v390: u32;
	let mut v392: u32;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v602: u64;
	let mut v603: u64;
	let mut v410: R<2>;
	let mut v413: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: R<4>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<4>;
	let mut v438: R<4>;
	let mut v441: R<4>;
	let mut v442: R<4>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<4>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v464: R<2>;
	let mut v465: u32;
	let mut v466: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v509: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v474: u64;
	let mut v475: u64;
	let mut v476: u32;
	let mut v485: u32;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v530: R<2>;
	let mut v531: u32;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v492: u32;
	let mut v534: R<4>;
	let mut v536: u64;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v547: R<2>;
	let mut v551: bool;
	let mut v594: u32;
	let mut v555: u32;
	let mut v563: u32;
	let mut v564: R<2>;
	let mut v565: u32;
	let mut v566: R<2>;
	let mut v568: R<4>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v583: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 2]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (fp as u64).wrapping_add(8704);
	v76 = (fp as u64).wrapping_add(14336);
	i871f2def329154fc(cx, fp.wrapping_add(29696), v16[0], v16[1]);
	v78 = (fp as u64).wrapping_add(46592);
	core::ptr::copy((v78 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = i21caf6f2fed31640(cx, fp.wrapping_add(29696), v16[0], v16[1], a29);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i7ae4700ab417ae6a(cx, fp.wrapping_add(29696), v16[0], v16[1], v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v101 = a29.wrapping_sub(v85);
			v103 = ceq_r(a30, splat(0u32 as u32));
			v104 = and_r(v16, v103);
			v105 = any(&v104);
			if v105 {
				'b8: {
					v107 = a27.wrapping_add(0u64);
					v112 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v113 = (v101 >= v112);
					if v113 {
						v127 = splat(if v113 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v124 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v125 = (v124 != 0u32);
							if v125 {
								v140 = splat(if v125 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v136 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v138 = bsl_r(v104, splat(if ((v136 != 0u32)) { u32::MAX } else { 0 }), splat(if v125 { u32::MAX } else { 0 }));
								v140 = v138;
								break 'b13;
							}
						}
						v141 = bsl_r(v104, v140, splat(if v113 { u32::MAX } else { 0 }));
						v127 = v141;
						break 'b8;
					}
				}
				v128 = v127;
				v129 = bic_r(v104, v128);
				v131 = (words2(bsl_r(v129, splat(0u32 as u32), splat(1u32 as u32)))[first(&v104) & 7] as u32);
				(((v107 as u64)) as *mut u32).write_unaligned(v131);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v117 = a27.wrapping_add(0u64);
		v118 = (((v117 as u64)) as *const u32).read_unaligned();
		v119 = (v118 != 0u32);
		if v119 {
			return ;
		} else {
			v145 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v146 = ifb64803d849ff25c(cx, fp.wrapping_add(29696), v16[0], v16[1], v75, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v148 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v153 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v154 = ifb64803d849ff25c(cx, fp.wrapping_add(29696), v16[0], v16[1], v75, v153);
					v156 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v157 = ifb64803d849ff25c(cx, fp.wrapping_add(29696), v16[0], v16[1], v75, v156);
					if v105 {
						if v105 {
							v183 = v157.wrapping_add(328u64);
							v184 = (((v183 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v184 as u32)))) {
								v163 = 0u32;
								'l25: loop {
									'b32: {
										v168 = (((v157.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v163)) as u64))) as u64)) as *const i64).read_unaligned();
										v169 = (v168 as u32);
										v170 = fla((fp as u64).wrapping_add(30208), 16);
										zrob((fp as u64).wrapping_add(30208), &v104, 16);
										stj_u32(v104, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 16)) as *mut u8);
										v173 = fla((fp as u64).wrapping_add(30212), 16);
										stj_u32(v104, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30212)).wrapping_add(j as u64 * 16)) as *mut u8);
										v175 = fla((fp as u64).wrapping_add(30216), 16);
										stj_u32(v104, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30216)).wrapping_add(j as u64 * 16)) as *mut u8);
										v177 = fla((fp as u64).wrapping_add(30220), 16);
										stj_u32(v104, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30220)).wrapping_add(j as u64 * 16)) as *mut u8);
										v179 = (l64(v170)[first(&v104) & 7] as u64);
										v180 = i185331572a537aab(cx, fp.wrapping_add(31232), v104[0], v104[1], v154, v169, 0u32, v179);
										if ((v180 == 4294967295u32)) {
											break 'b32;
										} else {
											if v105 {
												(((v154.wrapping_add(((v180 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v199 = v154.wrapping_add(((v180.wrapping_add(8u32) as u64)));
												v200 = v154.wrapping_add(376u64);
												v201 = (((v200 as u64)) as *const u64).read_unaligned();
												(((v199 as u64)) as *mut u32).write_unaligned(((v201 as u32)));
												(((v200 as u64)) as *mut u64).write_unaligned(((v180 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v105 {
										v208 = v163.wrapping_add(1u32);
										if v105 {
											v211 = (((v183 as u64)) as *const u64).read_unaligned();
											if ((v208 < ((v211 as u32)))) {
												v163 = v208;
												continue 'l25;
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
				v161 = any(&v16);
				if v161 {
					'b31: {
						if v161 {
							(v221, v222, v223) = (v16, 0u32, v50);
							'l30: loop {
								'b41: {
									v228 = (((base_on(&v221, (v146.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v222)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v228 == 4294967295u32)) {
										v237 = orr_r(v223, v221);
										v240 = v237;
										break 'b41;
									} else {
										v240 = v223;
										break 'b41;
									}
								}
								v241 = bic_r(v221, v240);
								v242 = any(&v241);
								if v242 {
									v244 = v222.wrapping_add(1u32);
									if v242 {
										if ((v244 < 9u32)) {
											(v221, v222, v223) = (v241, v244, v240);
											continue 'l30;
										} else {
											v231 = v240;
											break 'b31;
										}
									} else {
										v231 = v240;
										break 'b31;
									}
								} else {
									v231 = v240;
									break 'b31;
								}
							}
						} else {
							v231 = v50;
							break 'b31;
						}
					}
					v232 = bic_r(v16, v231);
					v233 = any(&v232);
					if v233 {
						'b50: {
							v252 = (fp as u64).wrapping_add(29696);
							core::ptr::copy((v75 as u64) as *const u8, (v252 as u64) as *mut u8, 176);
							v254 = (((v92 as u64)) as *const u64).read_unaligned();
							v256 = ifb64803d849ff25c(cx, fp.wrapping_add(36352), v232[0], v232[1], v252, ((v254 as u32)));
							v258 = (((v256.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v259 = (v258 as u32);
							v264 = (((v146.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v259)) as u64))) as u64)) as *const u32).read_unaligned();
							v267 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
							if v233 {
								if ((0u32 < v259)) {
									(v270, v271) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v272 = add_r(splat(v270 as u32), a30);
											v273 = clt_r(v272, splat(v259 as u32));
											v274 = v273;
											v275 = and_r(v232, v274);
											v276 = any(&v275);
											if v276 {
												v290 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v272), splat(0u32 as u32))));
												v293 = ld_u64((0u64.wrapping_add((v256 as u64))) as *const u8, ix_on(v275, v290), 1);
												v296 = { let c0: R<2> = (lo::<2, 4>(v293)); i7f12de9d682b2804(cx, fp.wrapping_add(29696), v275[0], v275[1], v154, c0[0], c0[1]) };
												v298 = bsl_r(v275, ceq_r(v296, splat(4294967295u32 as u32)), v273);
												v301 = v298;
												break 'b63;
											} else {
												v301 = v273;
												break 'b63;
											}
										}
										v302 = v301;
										v303 = bic_r(v232, v302);
										v305 = { let c0: R<2> = bsl_r(v303, splat(0u32 as u32), splat(1u32 as u32)); iff6d1abd5b5387bc(cx, fp.wrapping_add(29696), v232[0], v232[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
										v306 = v271.wrapping_add(v305);
										if v233 {
											v308 = v270.wrapping_add(a31);
											if v233 {
												if ((v308 < v259)) {
													(v270, v271) = (v308, v306);
													continue 'l55;
												} else {
													v278 = v306;
													break 'b50;
												}
											} else {
												v278 = v306;
												break 'b50;
											}
										} else {
											v278 = v306;
											break 'b50;
										}
									}
								} else {
									v278 = 0u32;
									break 'b50;
								}
							} else {
								v278 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v279 = and_r(v232, v103);
							v280 = any(&v279);
							if v280 {
								(((v117 as u64)) as *mut u32).write_unaligned(v278);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v320 = (((v117 as u64)) as *const u32).read_unaligned();
							if v280 {
								v323 = i9aefca11115e814c(cx, fp.wrapping_add(29696), v279[0], v279[1], v154, v320);
								v324 = bsl_r(v279, splat(v323 as u32), splat(0u32 as u32));
								v327 = v324;
								break 'b68;
							} else {
								v327 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v280 {
								(((v117 as u64)) as *mut u32).write_unaligned((words2(v327)[last(&v279)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v333 = (((v117 as u64)) as *const u32).read_unaligned();
							v335 = id59983f382817166(cx, fp.wrapping_add(29696), v232[0], v232[1], v154, v320);
							v337 = (((v154.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v338 = (v337 as u32);
							if ((v338 == 0u32)) {
								v347 = 0u32;
								break 'b78;
							} else {
								v345 = (((v154.wrapping_add(((v338.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v347 = v345;
								break 'b78;
							}
						}
						'b81: {
							if ((v335 != v347)) {
								v351 = 32u32.wrapping_add(4u32.wrapping_mul(v335));
								v354 = v351;
								break 'b81;
							} else {
								v354 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v355 = v154.wrapping_add(352u64);
							v356 = (((v355 as u64)) as *const u64).read_unaligned();
							v357 = 384u64.wrapping_add(v356);
							v359 = v357.wrapping_add(((v354 as u64)));
							v360 = v320.wrapping_sub(v333);
							v361 = (v360 as u64);
							v365 = id7eb99bc5f9c8526(cx, fp.wrapping_add(29696), v232[0], v232[1], v100, 13u32, v359.wrapping_add(v361.wrapping_mul(((v267 as u64)))));
							if v365 {
								v369 = 1u32;
								break 'b84;
							} else {
								v369 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v370 = i0ce7568e33209159(cx, fp.wrapping_add(29696), v232[0], v232[1], v369, a30[0], a30[1], a31, a27);
							if v280 {
								(((v117 as u64)) as *mut u32).write_unaligned(v370);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v376 = (((v117 as u64)) as *const u32).read_unaligned();
						if ((v376 == 0u32)) {
							return ;
						} else {
							if v233 {
								'b94: {
									if ((v354 != 0u32)) {
										i0a6c53dc015f54ea(cx, fp.wrapping_add(29696), v232[0], v232[1], v154, v335, a30[0], a30[1], a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v388 = (((v355 as u64)) as *const u64).read_unaligned();
									v390 = 384u32.wrapping_add(((v388 as u32)));
									if v233 {
										if ((0u32 < v259)) {
											(v392, v393, v394) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v395 = add_r(splat(v392 as u32), a30);
													v396 = clt_r(v395, splat(v259 as u32));
													v397 = v396;
													v398 = and_r(v232, v397);
													v399 = any(&v398);
													if v399 {
														v410 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v395), splat(0u32 as u32))));
														v413 = ld_u64((0u64.wrapping_add((v256 as u64))) as *const u8, ix_on(v398, v410), 1);
														v416 = bsl_r(v398, (lo::<2, 4>(v413)), splat(0u32 as u32));
														v417 = i7f12de9d682b2804(cx, fp.wrapping_add(29696), v398[0], v398[1], v154, v416[0], v416[1]);
														v418 = bsl_r(v398, v417, splat(4294967295u32 as u32));
														v420 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v395));
														v423 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v398, v420), 1);
														v424 = bsl_r(v398, v423, splat(0u32 as u32));
														(v427, v428, v429) = (v418, v424, v416);
														break 'b107;
													} else {
														(v427, v428, v429) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b111: {
													v431 = and_r(v396, ceq_r(v427, splat(4294967295u32 as u32)));
													v432 = fla((fp as u64).wrapping_add(26624), 8);
													v433 = v431;
													v434 = bic_r(v232, v433);
													v435 = bsl_r(v434, splat(0u32 as u32), splat(1u32 as u32));
													v436 = fla((fp as u64).wrapping_add(26880), 4);
													id7a26ec7e1edda0b(cx, fp.wrapping_add(29696), v232[0], v232[1], v435[0], v435[1], a30[0], a30[1], a31, a27);
													v438 = fla((fp as u64).wrapping_add(32768), 8);
													cpyb((fp as u64).wrapping_add(26624), (fp as u64).wrapping_add(32768), &v232, 8);
													v441 = fla((fp as u64).wrapping_add(27136), 8);
													v442 = fla((fp as u64).wrapping_add(27392), 4);
													id7a26ec7e1edda0b(cx, fp.wrapping_add(29696), v232[0], v232[1], v428[0], v428[1], a30[0], a30[1], a31, a27);
													cpyb((fp as u64).wrapping_add(27136), (fp as u64).wrapping_add(32768), &v232, 8);
													v447 = clt_r(v393, splat(v333 as u32));
													v448 = and_r(v232, v447);
													v449 = bic_r(v232, v447);
													v450 = sub_r(splat(v333 as u32), v393);
													v451 = fla((fp as u64).wrapping_add(26628), 8);
													v452 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v454 = clt_r(v450, v452);
													v455 = bic_r(v448, v454);
													v456 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v458 = bsl_r(v449, splat(0u32 as u32), bsl_r(v455, v456, v450));
													if v280 {
														(v464, v465) = (v279, 0u32);
														'l110: loop {
															v466 = any(&v464);
															if v466 {
																v469 = clt_r(splat(v465 as u32), v458);
																v470 = and_r(v464, v469);
																v471 = any(&v470);
																if v471 {
																	v474 = v154.wrapping_add(376u64);
																	v475 = (((v474 as u64)) as *const u64).read_unaligned();
																	v476 = (v475 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v465) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v476);
																	v485 = (((v154.wrapping_add(((v476.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v474 as u64)) as *mut u64).write_unaligned(((v485 as u64)));
																	v488 = bic_r(v470, v231);
																	v489 = any(&v488);
																	if v489 {
																		v492 = v465.wrapping_add(1u32);
																		(v464, v465) = (v488, v492);
																		continue 'l110;
																	} else {
																		break 'b111;
																	}
																} else {
																	break 'b111;
																}
															} else {
																break 'b111;
															}
														}
													} else {
														break 'b111;
													}
												}
												'b120: {
													if v399 {
														'b124: {
															v495 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v496 = add_r(v393, v495);
															v498 = cne_r(v427, splat(4294967295u32 as u32));
															v499 = bic_r(v398, v498);
															v501 = clt_r(v496, splat(v333 as u32));
															v502 = and_r(v499, v501);
															v503 = bic_r(v499, v501);
															v504 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v505 = add_r(splat(1u32 as u32), v504);
															v509 = ld_u32(base_on(&v502, 0u64.wrapping_add((a28 as u64))), ix_on(v502, v505), 4);
															v514 = bsl_r(v499, bsl_r(v503, add_r(splat(v390 as u32), mul_r(sub_r(v496, splat(v333 as u32)), splat(v267 as u32))), v509), v427);
															v515 = ld_u32(((fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v516 = add_r(v394, v515);
															v517 = add_r(v514, splat(4u32 as u32));
															{ let i = words2(v517); stj_u32(v398, splat(0u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v399 {
																(v530, v531) = (v398, 0u32);
																'l123: loop {
																	v534 = add64(add64(splat64(v154 as u64), cat_w(v514, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
																	v536 = (2u32.wrapping_mul(v531) as u64);
																	{ let i = words2(v514); stj_u16(v530, splat(0u16 as u32), |j| ((0u64.wrapping_add((v154 as u64)).wrapping_add(8u64).wrapping_add((v536 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v539 = bic_r(v530, v231);
																	v540 = any(&v539);
																	if v540 {
																		v555 = v531.wrapping_add(1u32);
																		if v540 {
																			if ((v555 < 4u32)) {
																				(v530, v531) = (v539, v555);
																				continue 'l123;
																			} else {
																				break 'b124;
																			}
																		} else {
																			break 'b124;
																		}
																	} else {
																		break 'b124;
																	}
																}
															} else {
																break 'b124;
															}
														}
														'b136: {
															v542 = bic_r(v398, v231);
															v543 = add_r(v514, splat(24u32 as u32));
															{ let i = words2(v543); stj_u32(v542, splat(9u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v547 = add_r(v514, splat(28u32 as u32));
															{ let i = words2(v547); stj_u32(v542, splat(0u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v551 = any(&v542);
															if v551 {
																v563 = 0u32;
																'l135: loop {
																	v564 = add_r(v514, splat(32u32 as u32));
																	v565 = 4u32.wrapping_mul(v563);
																	v566 = add_r(v564, splat(v565 as u32));
																	v568 = add64(splat64(v154 as u64), cat_w(v566, R([vdupq_n_u32(0); 2])));
																	v570 = { let c0: R<2> = add_r(v516, v428); i76aae8c9e47058db(cx, fp.wrapping_add(29696), v542[0], v542[1], v146, v259, v264, c0[0], c0[1], v563) };
																	v571 = i76aae8c9e47058db(cx, fp.wrapping_add(29696), v542[0], v542[1], v146, v259, v264, v516[0], v516[1], v563);
																	{ let i = words2(v566); stj_u32(v542, sub_r(v570, v571), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v551 {
																		v583 = v563.wrapping_add(1u32);
																		if v551 {
																			if ((v583 < 9u32)) {
																				v563 = v583;
																				continue 'l135;
																			} else {
																				break 'b136;
																			}
																		} else {
																			break 'b136;
																		}
																	} else {
																		break 'b136;
																	}
																}
															} else {
																break 'b136;
															}
														}
														{ let i = words2(v514); stj_u32(v542, v429, |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v578 = and_r(v542, v433);
														v579 = any(&v578);
														if v579 {
															ia13f304bbd428ce3(cx, fp.wrapping_add(29696), v578[0], v578[1], v154, v514[0], v514[1]);
															break 'b120;
														} else {
															break 'b120;
														}
													} else {
														break 'b120;
													}
												}
												v523 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v524 = add_r(v393, v523);
												v525 = fla((fp as u64).wrapping_add(27140), 8);
												v526 = ld_u32(((fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v527 = add_r(v394, v526);
												if v233 {
													v594 = v392.wrapping_add(a31);
													if v233 {
														if ((v594 < v259)) {
															(v392, v393, v394) = (v594, v524, v527);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								if v280 {
									v602 = v154.wrapping_add(368u64);
									v603 = (((v602 as u64)) as *const u64).read_unaligned();
									(((v602 as u64)) as *mut u64).write_unaligned(v603.wrapping_add(((v320 as u64))));
									if ((v320 > v333)) {
										(((v355 as u64)) as *mut u64).write_unaligned(((v390.wrapping_add(v360.wrapping_mul(v267)).wrapping_sub(384u32) as u64)));
										return ;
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
				} else {
					return ;
				}
			}
		}
	}
}

/// `packed_col`, called.
#[inline]
pub(super) unsafe extern "C" fn i905d42d9261e2d9f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}


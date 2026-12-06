//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `cache_open_open_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7992bc0ee47045b2(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v15: R<2>;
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
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: bool;
	let mut v128: u64;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u64;
	let mut v139: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(21504), v15);
	v61 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ic2c17aa8155b9af3(cx, fp.wrapping_add(21504), v15, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = ib9bd12cf59c960a7(cx, fp.wrapping_add(21504), v15, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v15, v105);
			v107 = bic_r(v15, v106);
			v108 = any(&v107);
			if v108 {
				v111 = cne_r(v98, splat(0u32 as u32));
				v112 = and_r(v107, v111);
				v113 = orr_r(v106, v112);
				v114 = bic_r(v107, v113);
				v115 = any(&v114);
				if v115 {
					'b14: {
						v119 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v120 = i658f86c8e68d155d(cx, fp.wrapping_add(21504), v114, v58, v119);
						v121 = (((v75 as u64)) as *const u64).read_unaligned();
						v122 = v120.wrapping_add(336u64);
						v123 = (((v122 as u64)) as *const u64).read_unaligned();
						v124 = (v123 == 0u64);
						if v124 {
							v128 = (((v120.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v129 = (v128 == v121);
							v132 = v129;
							break 'b14;
						} else {
							v132 = v124;
							break 'b14;
						}
					}
					'b17: {
						(((v120.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
						v135 = v120.wrapping_add(344u64);
						if v132 {
							v139 = 1u32;
							break 'b17;
						} else {
							v139 = 0u32;
							break 'b17;
						}
					}
					'b20: {
						(((v135 as u64)) as *mut u64).write_unaligned(((v139 as u64)));
						if ((!v132)) {
							(((v120.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					(((v122 as u64)) as *mut u64).write_unaligned(1u64);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `delta_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i79997236ddccce14(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v31: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = ie99e3cd1028390bd(cx, fp.wrapping_add(7168), v38, a0, v27);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = i879118aea908581e(cx, fp.wrapping_add(7168), v48, v42);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = i530cfe43e7145f9b(cx, fp.wrapping_add(0), v6, v15, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `ch_lower`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i79afa217d3387b59(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v33: R<2>;
	let mut v36: u32;
	let mut v38: i64;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: u64;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v96: R<4>;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v1642: u64;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: u64;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: i64;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v169: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v205: R<4>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v247: R<4>;
	let mut v251: R<4>;
	let mut v344: R<2>;
	let mut v345: u32;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v349: bool;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v261: R<4>;
	let mut v265: R<4>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v487: R<2>;
	let mut v488: u32;
	let mut v489: R<4>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v496: bool;
	let mut v276: R<4>;
	let mut v280: R<4>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v376: R<2>;
	let mut v378: u32;
	let mut v382: R<4>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v510: bool;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v303: R<2>;
	let mut v432: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v470: u32;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v1404: R<2>;
	let mut v1405: bool;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v1455: R<2>;
	let mut v1457: R<2>;
	let mut v1458: R<2>;
	let mut v1461: R<2>;
	let mut v1462: R<2>;
	let mut v524: bool;
	let mut v527: R<2>;
	let mut v1463: R<2>;
	let mut v1464: bool;
	let mut v548: R<2>;
	let mut v546: R<2>;
	let mut v531: R<4>;
	let mut v532: R<2>;
	let mut v533: R<4>;
	let mut v534: R<4>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<4>;
	let mut v538: u64;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v1509: R<2>;
	let mut v1510: u32;
	let mut v1511: R<2>;
	let mut v1512: R<2>;
	let mut v1513: R<2>;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v552: u32;
	let mut v553: R<2>;
	let mut v733: R<4>;
	let mut v737: R<4>;
	let mut v1514: bool;
	let mut v554: bool;
	let mut v740: R<4>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v1523: R<2>;
	let mut v1524: R<2>;
	let mut v1525: bool;
	let mut v1516: R<2>;
	let mut v1517: R<2>;
	let mut v1518: R<2>;
	let mut v560: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v556: R<2>;
	let mut v746: R<4>;
	let mut v750: R<4>;
	let mut v1529: R<2>;
	let mut v1531: R<2>;
	let mut v1532: R<2>;
	let mut v1533: R<2>;
	let mut v1534: R<2>;
	let mut v1535: R<2>;
	let mut v1536: bool;
	let mut v1519: R<2>;
	let mut v1520: bool;
	let mut v569: u64;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v593: R<2>;
	let mut v594: u32;
	let mut v595: R<2>;
	let mut v753: R<4>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v1539: R<4>;
	let mut v1540: R<4>;
	let mut v1541: R<2>;
	let mut v1542: R<2>;
	let mut v1544: R<2>;
	let mut v1546: R<2>;
	let mut v1547: R<2>;
	let mut v1548: R<2>;
	let mut v1549: bool;
	let mut v1552: R<2>;
	let mut v1553: R<2>;
	let mut v1554: R<2>;
	let mut v1637: R<2>;
	let mut v1639: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v596: bool;
	let mut v758: R<4>;
	let mut v762: R<4>;
	let mut v1558: R<4>;
	let mut v1559: R<2>;
	let mut v1561: R<2>;
	let mut v1562: R<2>;
	let mut v1563: R<2>;
	let mut v1564: R<2>;
	let mut v1565: R<2>;
	let mut v1566: R<2>;
	let mut v1572: R<2>;
	let mut v1573: R<2>;
	let mut v1576: R<2>;
	let mut v1577: R<2>;
	let mut v1578: R<2>;
	let mut v1579: R<2>;
	let mut v1555: R<2>;
	let mut v1556: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v598: R<2>;
	let mut v765: R<4>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v1581: R<2>;
	let mut v1582: R<2>;
	let mut v1583: R<2>;
	let mut v1584: R<2>;
	let mut v1585: R<2>;
	let mut v1587: R<2>;
	let mut v1588: R<2>;
	let mut v1589: R<2>;
	let mut v1590: R<2>;
	let mut v1591: R<2>;
	let mut v1592: bool;
	let mut v1628: u32;
	let mut v590: u32;
	let mut v615: u64;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v770: R<4>;
	let mut v774: R<4>;
	let mut v1596: R<2>;
	let mut v1612: R<4>;
	let mut v1613: R<4>;
	let mut v1620: R<4>;
	let mut v1621: R<4>;
	let mut v626: u32;
	let mut v629: R<4>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: u64;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v777: R<4>;
	let mut v778: R<4>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: bool;
	let mut v641: R<4>;
	let mut v645: R<4>;
	let mut v785: R<4>;
	let mut v1643: u64;
	let mut v787: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v648: R<4>;
	let mut v649: R<2>;
	let mut v651: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v658: R<2>;
	let mut v661: R<2>;
	let mut v662: u32;
	let mut v663: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v664: bool;
	let mut v818: R<2>;
	let mut v821: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v666: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v834: R<2>;
	let mut v836: R<2>;
	let mut v837: u32;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v1401: u32;
	let mut v670: R<2>;
	let mut v673: R<2>;
	let mut v843: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: bool;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v859: R<4>;
	let mut v861: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: bool;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: u64;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v700: R<4>;
	let mut v871: R<4>;
	let mut v872: R<4>;
	let mut v873: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: bool;
	let mut v720: R<4>;
	let mut v724: R<4>;
	let mut v701: R<4>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v710: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: bool;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v923: R<2>;
	let mut v727: R<4>;
	let mut v729: u32;
	let mut v896: R<4>;
	let mut v897: R<2>;
	let mut v899: R<2>;
	let mut v902: R<2>;
	let mut v911: u32;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v934: R<2>;
	let mut v935: u32;
	let mut v936: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v937: bool;
	let mut v958: bool;
	let mut v939: R<2>;
	let mut v1000: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1013: R<2>;
	let mut v1015: R<2>;
	let mut v1016: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1020: bool;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v962: R<2>;
	let mut v965: R<2>;
	let mut v940: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v1032: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: bool;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: bool;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: bool;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1043: bool;
	let mut v1046: R<2>;
	let mut v1076: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1081: bool;
	let mut v974: R<4>;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: bool;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1063: bool;
	let mut v1066: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1055: R<2>;
	let mut v1056: R<2>;
	let mut v1058: R<2>;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1087: bool;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v983: R<2>;
	let mut v986: R<2>;
	let mut v989: R<2>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1073: R<2>;
	let mut v1067: R<2>;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1154: R<2>;
	let mut v1157: R<2>;
	let mut v1101: R<4>;
	let mut v1114: R<4>;
	let mut v1116: R<2>;
	let mut v1124: R<4>;
	let mut v1125: R<4>;
	let mut v1132: R<4>;
	let mut v1256: R<2>;
	let mut v1257: u32;
	let mut v1258: R<2>;
	let mut v990: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: bool;
	let mut v1074: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1161: bool;
	let mut v1259: bool;
	let mut v996: u32;
	let mut v1163: R<4>;
	let mut v1165: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1169: bool;
	let mut v1172: R<2>;
	let mut v1278: R<2>;
	let mut v1279: R<2>;
	let mut v1280: bool;
	let mut v1261: R<2>;
	let mut v1179: R<4>;
	let mut v1180: R<4>;
	let mut v1181: R<2>;
	let mut v1183: R<2>;
	let mut v1186: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1177: bool;
	let mut v1283: R<4>;
	let mut v1285: R<2>;
	let mut v1286: R<4>;
	let mut v1287: R<4>;
	let mut v1288: R<2>;
	let mut v1289: R<2>;
	let mut v1291: R<2>;
	let mut v1295: R<4>;
	let mut v1298: R<2>;
	let mut v1299: R<2>;
	let mut v1300: bool;
	let mut v1271: R<2>;
	let mut v1273: R<2>;
	let mut v1274: R<2>;
	let mut v1275: R<2>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1189: bool;
	let mut v1238: R<2>;
	let mut v1241: R<2>;
	let mut v1303: R<4>;
	let mut v1304: R<2>;
	let mut v1305: R<2>;
	let mut v1308: R<2>;
	let mut v1309: R<2>;
	let mut v1310: R<2>;
	let mut v1311: R<2>;
	let mut v1316: R<4>;
	let mut v1317: R<2>;
	let mut v1318: R<2>;
	let mut v1319: bool;
	let mut v1322: R<2>;
	let mut v1323: R<2>;
	let mut v1191: R<4>;
	let mut v1192: R<4>;
	let mut v1193: R<2>;
	let mut v1195: R<2>;
	let mut v1196: R<2>;
	let mut v1197: bool;
	let mut v1246: R<2>;
	let mut v1247: R<2>;
	let mut v1248: R<2>;
	let mut v1249: R<2>;
	let mut v1250: R<2>;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1362: R<2>;
	let mut v1363: R<2>;
	let mut v1364: R<2>;
	let mut v1365: R<2>;
	let mut v1366: R<2>;
	let mut v1367: R<2>;
	let mut v1368: bool;
	let mut v1324: R<2>;
	let mut v1326: R<2>;
	let mut v1329: R<2>;
	let mut v1330: R<2>;
	let mut v1333: R<2>;
	let mut v1345: R<4>;
	let mut v1346: R<4>;
	let mut v1353: R<4>;
	let mut v1354: R<4>;
	let mut v1359: R<2>;
	let mut v1360: bool;
	let mut v1205: R<2>;
	let mut v1207: R<2>;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1210: R<2>;
	let mut v1211: bool;
	let mut v1372: R<2>;
	let mut v1375: R<2>;
	let mut v1376: R<2>;
	let mut v1377: R<2>;
	let mut v1378: bool;
	let mut v1398: u32;
	let mut v1215: R<2>;
	let mut v1217: R<2>;
	let mut v1218: R<2>;
	let mut v1220: R<2>;
	let mut v1221: R<2>;
	let mut v1223: R<2>;
	let mut v1224: R<2>;
	let mut v1229: R<2>;
	let mut v1232: R<2>;
	let mut v1381: R<2>;
	let mut v1384: R<2>;
	let mut v1233: R<2>;
	let mut v1234: R<2>;
	let mut v1235: R<2>;
	let mut v1385: bool;
	let mut v1388: R<2>;
	let mut v1389: R<2>;
	let mut v1392: R<2>;
	let mut v1395: R<2>;
	'b5: {
		v24 = k;
		v33 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v38 = 0i64;
		v57 = (l64(a0)[first(&v24) & 7] as u64);
		v59 = eq64(a0, splat64(v57 as u64));
		v60 = bic_r(v24, v59);
		v61 = (l64(a1)[first(&v24) & 7] as u64);
		v63 = eq64(a1, splat64(v61 as u64));
		v64 = bic_r(v24, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(a5)[first(&v24) & 7] as u64);
		v68 = eq64(a5, splat64(v66 as u64));
		v69 = bic_r(v24, v68);
		v70 = orr_r(v65, v69);
		v71 = any(&v70);
		if v71 {
			v73 = ied4c03df9c5b35ee(cx, fp.wrapping_add(20480), v24, a0, a2);
			v75 = ceq_r(v73, splat(4294967295u32 as u32));
			v76 = and_r(v24, v75);
			v77 = bic_r(v24, v76);
			v78 = any(&v77);
			if v78 {
				'b8: {
					v84 = add64(a0, splat64(176u64 as u64));
					v85 = lda_u32(v84, v77);
					v86 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v77, a0, v85, a2);
					v87 = fla((fp as u64).wrapping_add(26880), 80);
					v88 = (l64(a0)[first(&v77) & 7] as u64);
					v90 = eq64(a0, splat64(v88 as u64));
					v91 = bic_r(v77, v90);
					v92 = any(&v91);
					if v92 {
						ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v77, a0, v86);
						v96 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b8;
					} else {
						i80cee7536588d98e(cx, fp.wrapping_add(30208), v77, v88, v86);
						v100 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b8;
					}
				}
				'b11: {
					v103 = i4ca4a3de8ce972be(cx, fp.wrapping_add(30208), v77, v87, a2, splat(0u32 as u32));
					v104 = lda_u32(v84, v77);
					v105 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v77, a0, v104, a2);
					if v92 {
						ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v77, a0, v105);
						v108 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b11;
					} else {
						i80cee7536588d98e(cx, fp.wrapping_add(30208), v77, v88, v105);
						v112 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b11;
					}
				}
				'b14: {
					v115 = i4ca4a3de8ce972be(cx, fp.wrapping_add(30208), v77, v87, a2, splat(1u32 as u32));
					v116 = lda_u32(v84, v77);
					v117 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v77, a0, v116, a2);
					if v92 {
						ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v77, a0, v117);
						v120 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b14;
					} else {
						i80cee7536588d98e(cx, fp.wrapping_add(30208), v77, v88, v117);
						v124 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b14;
					}
				}
				v127 = i4ca4a3de8ce972be(cx, fp.wrapping_add(30208), v77, v87, a2, splat(2u32 as u32));
				v128 = i03b1989a28ebf4de(cx, fp.wrapping_add(20480), v77, a0, a1, v103, v115);
				v130 = lda_u32(add64(a1, splat64(436u64 as u64)), v77);
				v131 = cat_w(v130, R([vdupq_n_u32(0); 2]));
				v133 = lda_u32(add64(a1, splat64(432u64 as u64)), v77);
				v134 = cat_w(v133, R([vdupq_n_u32(0); 2]));
				v136 = lda_u32(add64(a1, splat64(440u64 as u64)), v77);
				v137 = cat_w(v136, R([vdupq_n_u32(0); 2]));
				v138 = fla((fp as u64).wrapping_add(12288), 4);
				v1642 = (fp as u64).wrapping_add(12288);
				v139 = ic08ca5fd8bcf3e53(cx, fp.wrapping_add(20480), v77, a0, v103, v115, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let v = v139; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v77, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				(v142, v143, v144, v145, v146, v147, v148, v149) = (v77, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v150 = any(&v142);
						if v150 {
							v227 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
							v229 = cne_r(v227, splat(4294967295u32 as u32));
							v230 = and_r(v142, v229);
							v231 = any(&v230);
							if v231 {
								'b25: {
									v234 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
									v235 = add64(a0, splat64(180u64 as u64));
									v236 = lda_u32(v235, v230);
									v237 = ice5c53a057b9ff1e(cx, fp.wrapping_add(37888), v230, a0, v236, v234);
									v238 = fla((fp as u64).wrapping_add(34560), 80);
									v239 = (l64(a0)[first(&v230) & 7] as u64);
									v241 = eq64(a0, splat64(v239 as u64));
									v242 = bic_r(v230, v241);
									v243 = any(&v242);
									if v243 {
										ie17eb43b034c4e90(cx, fp.wrapping_add(37888), v230, a0, v237);
										v247 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v230, 80);
										break 'b25;
									} else {
										i80cee7536588d98e(cx, fp.wrapping_add(37888), v230, v239, v237);
										v251 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v230, 80);
										break 'b25;
									}
								}
								'b34: {
									v254 = i4ca4a3de8ce972be(cx, fp.wrapping_add(37888), v230, v238, v234, splat(2u32 as u32));
									v255 = bsl_w(v230, v254, v143);
									v256 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
									v257 = lda_u32(v235, v230);
									v258 = ice5c53a057b9ff1e(cx, fp.wrapping_add(37888), v230, a0, v257, v256);
									if v243 {
										ie17eb43b034c4e90(cx, fp.wrapping_add(37888), v230, a0, v258);
										v261 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v230, 80);
										break 'b34;
									} else {
										i80cee7536588d98e(cx, fp.wrapping_add(37888), v230, v239, v258);
										v265 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v230, 80);
										break 'b34;
									}
								}
								'b47: {
									v268 = i4ca4a3de8ce972be(cx, fp.wrapping_add(37888), v230, v238, v256, splat(3u32 as u32));
									v269 = bsl_w(v230, v268, v144);
									v270 = bsl_r(v230, splat(if false { u32::MAX } else { 0 }), v145);
									v271 = lda_u32(v235, v230);
									v272 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
									v273 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v230, a0, v271, v272);
									if v243 {
										ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v230, a0, v273);
										v276 = fla((fp as u64).wrapping_add(38912), 80);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v230, 80);
										break 'b47;
									} else {
										i80cee7536588d98e(cx, fp.wrapping_add(30208), v230, v239, v273);
										v280 = fla((fp as u64).wrapping_add(38912), 80);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v230, 80);
										break 'b47;
									}
								}
								v283 = i4ca4a3de8ce972be(cx, fp.wrapping_add(30208), v230, v87, v272, splat(4u32 as u32));
								v284 = i2062e4fffd7e9367(cx, fp.wrapping_add(20480), v230, a1, v283);
								v286 = ceq_r(v284, R([vdupq_n_u32(0); 2]));
								v287 = and_r(v230, v286);
								v289 = bsl_r(v287, add_r(v146, splat(1u32 as u32)), v146);
								v290 = cgt_r(a3, splat(0u32 as u32));
								v293 = and_r(v290, ceq_r(v289, a3));
								v294 = and_r(v287, v293);
								v295 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
								v296 = bsl_r(v294, v295, v147);
								v297 = bsl_r(v294, v148, v149);
								v299 = bsl_r(v230, add_r(v148, splat(1u32 as u32)), v148);
								v300 = bic_r(v230, v76);
								v301 = any(&v300);
								if v301 {
									v303 = ic08ca5fd8bcf3e53(cx, fp.wrapping_add(20480), v300, a0, v103, v115, v270, v255, v269);
									{ let v = v303; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v300, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									(v142, v143, v144, v145, v146, v147, v148, v149) = (v300, v255, v269, v270, v289, v296, v299, v297);
									continue 'l15;
								} else {
									(v152, v153, v154, v155) = (v289, v297, v299, v296);
									break 'b20;
								}
							} else {
								(v152, v153, v154, v155) = (v146, v149, v148, v147);
								break 'b20;
							}
						} else {
							(v152, v153, v154, v155) = (v146, v149, v148, v147);
							break 'b20;
						}
					}
					'b27: {
						v156 = ceq_r(v128, R([vdupq_n_u32(0); 2]));
						v159 = and_r(v156, ceq_r(a3, add_r(v152, splat(1u32 as u32))));
						v160 = ((-1i64 as i32) as i64);
						v161 = i74a49c7020175527(cx, fp.wrapping_add(20480), v77, a0, v103, v115, splat64(v160 as u64), splat64(v160 as u64));
						v164 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v164, v77, (lo::<2, 4>(v103)));
						v169 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v169, v77, (lo::<2, 4>(v115)));
						v174 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v175 = lo::<2, 4>(v127);
						sta_u32_o(v174, v77, v175);
						v179 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v180 = i261163ee4ecebd03(cx, fp.wrapping_add(20480), v77, a0, v103);
						sta_u32_o(v179, v77, v180);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v77, v153);
						v188 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v189 = v128;
						v190 = bic_r(v77, v189);
						v191 = v159;
						v192 = bic_r(v190, v191);
						sta_u32_o(v188, v77, bsl_r(v190, bsl_r(v192, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v198 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v199 = bic_r(v77, v191);
						sta_u32_o(v198, v77, add_r(v154, bsl_r(v199, splat(0u32 as u32), splat(1u32 as u32))));
						v205 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v205, v77, splat(0u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v77, v161);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v77, a2);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v77, a3);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v77, splat(0u32 as u32));
						{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v77, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v224 = and_r(v77, v191);
						v225 = any(&v224);
						if v225 {
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, splat(7u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, v175);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, v161);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, splat(511u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, splat(0u32 as u32));
							(v344, v345, v346, v347, v348) = (v224, 0u32, splat(0u32 as u32), v76, splat(0u32 as u32));
							'l26: loop {
								'b37: {
									v349 = any(&v344);
									if v349 {
										v358 = clt_r(splat(v345 as u32), v161);
										v359 = and_r(v344, v358);
										v360 = any(&v359);
										if v360 {
											'b50: {
												v364 = if7a4ad48f00c35aa(cx, fp.wrapping_add(20480), v359, a0, v103, v115, splat64(v160 as u64), splat64(v160 as u64), splat64(((v345 as i64)) as u64));
												v366 = ceq_r(v364, splat(4294967295u32 as u32));
												v367 = and_r(v359, v366);
												v368 = bsl_r(v367, splat(8u32 as u32), v346);
												v369 = orr_r(v347, v367);
												v370 = bic_r(v359, v369);
												v371 = any(&v370);
												if v371 {
													'b58: {
														v374 = cat_w(v364, R([vdupq_n_u32(0); 2]));
														v375 = fla((fp as u64).wrapping_add(13824), 8);
														v376 = i76202ac903ad4937(cx, fp.wrapping_add(20480), v370, a0, v103, v374, v375);
														v378 = 20u32.wrapping_add(4u32.wrapping_mul(v345));
														v382 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v378) as u32)), R([vdupq_n_u32(0); 2])));
														sta_u32(v382, v370, splat(0u32 as u32));
														v385 = ceq_r(v376, splat(1u32 as u32));
														v386 = and_r(v370, v385);
														v387 = bic_r(v370, v385);
														v388 = any(&v386);
														if v388 {
															v397 = ld64n((fp as u64).wrapping_add(13824) as u64);
															v398 = ic17a712a4daf8197(cx, fp.wrapping_add(20480), v386, a1, a4, splat(v378 as u32), v397);
															v400 = cne_r(v398, splat(4294967295u32 as u32));
															v401 = and_r(v386, v400);
															v402 = bic_r(v386, v400);
															v403 = bsl_r(v401, splat(3u32 as u32), v376);
															v409 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v398, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v401);
															v410 = bsl_r(v401, v409, splat(0u32 as u32));
															v411 = any(&v402);
															if v411 {
																v432 = bsl_r(v402, splat(((65024u32 | v345.wrapping_shl(16u32 as u32))) as u32), v410);
																(v414, v415) = (v403, v432);
																break 'b58;
															} else {
																(v414, v415) = (v403, v410);
																break 'b58;
															}
														} else {
															(v414, v415) = (v376, splat(0u32 as u32));
															break 'b58;
														}
													}
													v417 = ceq_r(v414, splat(6u32 as u32));
													v418 = and_r(v387, v417);
													v419 = bic_r(v387, v417);
													v420 = bsl_r(v418, splat(6u32 as u32), v368);
													v421 = orr_r(v369, v418);
													v423 = ceq_r(v414, splat(0u32 as u32));
													v424 = and_r(v419, v423);
													v425 = bsl_r(v424, splat(8u32 as u32), v420);
													v426 = orr_r(v421, v424);
													v427 = bic_r(v370, v426);
													v428 = any(&v427);
													if v428 {
														v435 = ceq_r(v414, splat(4u32 as u32));
														v438 = orr_r(v435, ceq_r(v414, splat(5u32 as u32)));
														v439 = and_r(v427, v438);
														v442 = bsl_r(v439, orr_r(v348, splat(1u32.wrapping_shl(v345 as u32) as u32)), v348);
														sta_u32(v382, v427, v414);
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v378.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v427, v415);
														v454 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v378.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v455 = ld64n((fp as u64).wrapping_add(13824) as u64);
														sta_u32(v454, v427, (lo::<2, 4>(v455)));
														v462 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v378.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v463 = ld64n((fp as u64).wrapping_add(13824) as u64);
														sta_u32(v462, v427, (lo::<2, 4>(shr64(v463, (32u64 as u32) % 64))));
														(v391, v392, v393) = (v426, v425, v442);
														break 'b50;
													} else {
														(v391, v392, v393) = (v426, v425, v348);
														break 'b50;
													}
												} else {
													(v391, v392, v393) = (v369, v368, v348);
													break 'b50;
												}
											}
											v394 = bic_r(v359, v391);
											v395 = any(&v394);
											if v395 {
												v470 = v345.wrapping_add(1u32);
												(v344, v345, v346, v347, v348) = (v394, v470, v392, v391, v393);
												continue 'l26;
											} else {
												(v351, v352, v353) = (v391, v393, v392);
												break 'b37;
											}
										} else {
											(v351, v352, v353) = (v347, v348, v346);
											break 'b37;
										}
									} else {
										(v351, v352, v353) = (v347, v348, v346);
										break 'b37;
									}
								}
								v354 = bic_r(v224, v351);
								v355 = any(&v354);
								if v355 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v354, v352);
									v480 = bsl_r(v354, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v161))), splat(12u32 as u32));
									{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v354, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v482 = bsl_r(v354, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v337, v338, v339, v340) = (v351, v480, v353, v482);
									break 'b27;
								} else {
									(v337, v338, v339, v340) = (v351, splat(12u32 as u32), v353, splat(if true { u32::MAX } else { 0 }));
									break 'b27;
								}
							}
						} else {
							(v337, v338, v339, v340) = (v76, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b27;
						}
					}
					v341 = bic_r(v77, v337);
					v342 = any(&v341);
					if v342 {
						(v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v341, 0u32, splat64(0u64 as u64), v338, v337, v339, splat(v36 as u32), splat(v36 as u32), v340);
						'l38: loop {
							'b53: {
								v496 = any(&v487);
								if v496 {
									v505 = clt_r(splat(v488 as u32), v154);
									v506 = and_r(v487, v505);
									v507 = any(&v506);
									if v507 {
										'b67: {
											v510 = (v488 == 0u32);
											if v510 {
												v514 = bsl_r(v506, cne_r(v155, splat(4294967295u32 as u32)), splat(if v510 { u32::MAX } else { 0 }));
												v517 = v514;
												break 'b67;
											} else {
												v517 = splat(if v510 { u32::MAX } else { 0 });
												break 'b67;
											}
										}
										'b75: {
											v518 = v517;
											v519 = and_r(v506, v518);
											v520 = bic_r(v506, v518);
											v521 = bsl_r(v519, v153, splat(4294967295u32 as u32));
											v522 = any(&v520);
											if v522 {
												'b78: {
													v524 = (v488 > 0u32);
													if v524 {
														v548 = splat(if v524 { u32::MAX } else { 0 });
														break 'b78;
													} else {
														v546 = bsl_r(v520, cne_r(v155, splat(4294967295u32 as u32)), splat(if v524 { u32::MAX } else { 0 }));
														v548 = v546;
														break 'b78;
													}
												}
												v549 = orr_r(v548, v159);
												(v551, v552, v553) = (v520, 0u32, v521);
												'l82: loop {
													'b95: {
														v554 = any(&v551);
														if v554 {
															v560 = clt_r(splat(v552 as u32), v154);
															v564 = and_r(and_r(v560, ceq_r(v553, splat(4294967295u32 as u32))), v549);
															v565 = and_r(v551, v564);
															v566 = any(&v565);
															if v566 {
																'b109: {
																	v569 = (v552 as u64);
																	v572 = eq64(and_r(shr64(v489, (v569 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v573 = v572;
																	v574 = and_r(v565, v573);
																	v575 = any(&v574);
																	if v575 {
																		v578 = ia9266ba1857a5497(cx, fp.wrapping_add(20480), v574, a0, v103, v115, splat(v552 as u32));
																		v579 = i7c1cd34959aae6e4(cx, fp.wrapping_add(20480), v574, a0, a1, a4, v490, v103, v115, v578, v128, v159, v127);
																		v580 = bsl_r(v574, v579, v572);
																		v583 = v580;
																		break 'b109;
																	} else {
																		v583 = v572;
																		break 'b109;
																	}
																}
																v584 = v583;
																v585 = and_r(v565, v584);
																v586 = bsl_r(v585, splat(v552 as u32), v553);
																v587 = bic_r(v565, v491);
																v588 = any(&v587);
																if v588 {
																	v590 = v552.wrapping_add(1u32);
																	(v551, v552, v553) = (v587, v590, v586);
																	continue 'l82;
																} else {
																	v556 = v586;
																	break 'b95;
																}
															} else {
																v556 = v553;
																break 'b95;
															}
														} else {
															v556 = v553;
															break 'b95;
														}
													}
													v557 = bic_r(v520, v491);
													v558 = cne_r(v556, splat(4294967295u32 as u32));
													(v593, v594, v595) = (v557, 0u32, v556);
													'l103: loop {
														'b120: {
															v596 = any(&v593);
															if v596 {
																v607 = clt_r(splat(v594 as u32), v154);
																v610 = and_r(v607, ceq_r(v595, splat(4294967295u32 as u32)));
																v611 = and_r(v593, v610);
																v612 = any(&v611);
																if v612 {
																	v615 = (v594 as u64);
																	v619 = eq64(and_r(shr64(v489, (v615 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v620 = and_r(v611, v619);
																	v621 = bsl_r(v620, splat(v594 as u32), v595);
																	v622 = bic_r(v611, v491);
																	v623 = any(&v622);
																	if v623 {
																		v626 = v594.wrapping_add(1u32);
																		(v593, v594, v595) = (v622, v626, v621);
																		continue 'l103;
																	} else {
																		v598 = v621;
																		break 'b120;
																	}
																} else {
																	v598 = v595;
																	break 'b120;
																}
															} else {
																v598 = v595;
																break 'b120;
															}
														}
														v600 = and_r(cne_r(v598, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
														v603 = and_r(v600, ceq_r(v558, R([vdupq_n_u32(0); 2])));
														v604 = and_r(v557, v603);
														v605 = any(&v604);
														if v605 {
															'b134: {
																v629 = add64(a0, splat64(180u64 as u64));
																v630 = lda_u32(v629, v604);
																v631 = ia9266ba1857a5497(cx, fp.wrapping_add(20480), v604, a0, v103, v115, v598);
																v632 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v604, a0, v630, v631);
																v633 = (l64(a0)[first(&v604) & 7] as u64);
																v635 = eq64(a0, splat64(v633 as u64));
																v636 = bic_r(v604, v635);
																v637 = any(&v636);
																if v637 {
																	ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v604, a0, v632);
																	v641 = fla((fp as u64).wrapping_add(38912), 80);
																	cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v604, 80);
																	break 'b134;
																} else {
																	i80cee7536588d98e(cx, fp.wrapping_add(30208), v604, v633, v632);
																	v645 = fla((fp as u64).wrapping_add(38912), 80);
																	cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v604, 80);
																	break 'b134;
																}
															}
															v648 = i4ca4a3de8ce972be(cx, fp.wrapping_add(30208), v604, v87, v631, splat(4u32 as u32));
															v649 = ne64(v648, v131);
															v651 = and_r(v649, ne64(v648, v134));
															v654 = and_r(v651, ne64(v648, v137));
															v655 = and_r(v604, v654);
															v656 = any(&v655);
															if v656 {
																v658 = bsl_r(v655, splat(4294967295u32 as u32), v598);
																(v661, v662, v663) = (v655, 0u32, v658);
																'l140: loop {
																	v664 = any(&v661);
																	if v664 {
																		'b152: {
																			v666 = (v662 < 64u32);
																			if v666 {
																				v670 = bsl_r(v661, ceq_r(v663, splat(4294967295u32 as u32)), splat(if v666 { u32::MAX } else { 0 }));
																				v673 = v670;
																				break 'b152;
																			} else {
																				v673 = splat(if v666 { u32::MAX } else { 0 });
																				break 'b152;
																			}
																		}
																		v674 = v673;
																		v675 = and_r(v661, v674);
																		v676 = any(&v675);
																		if v676 {
																			'b168: {
																				v681 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v662 as u32)), R([vdupq_n_u32(0); 2]))), v675);
																				v682 = v681;
																				v683 = clt_r(v682, v154);
																				v684 = v683;
																				v685 = and_r(v675, v684);
																				v686 = bic_r(v675, v684);
																				v687 = any(&v685);
																				if v687 {
																					'b174: {
																						v690 = lda_u32(v629, v685);
																						v691 = ia9266ba1857a5497(cx, fp.wrapping_add(20480), v685, a0, v103, v115, v682);
																						v692 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v685, a0, v690, v691);
																						v693 = (l64(a0)[first(&v685) & 7] as u64);
																						v695 = eq64(a0, splat64(v693 as u64));
																						v696 = bic_r(v685, v695);
																						v697 = any(&v696);
																						if v697 {
																							ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v685, a0, v692);
																							v720 = fla((fp as u64).wrapping_add(38912), 80);
																							cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v685, 80);
																							break 'b174;
																						} else {
																							i80cee7536588d98e(cx, fp.wrapping_add(30208), v685, v693, v692);
																							v724 = fla((fp as u64).wrapping_add(38912), 80);
																							cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v685, 80);
																							break 'b174;
																						}
																					}
																					v727 = i4ca4a3de8ce972be(cx, fp.wrapping_add(30208), v685, v87, v691, splat(4u32 as u32));
																					v700 = v727;
																					break 'b168;
																				} else {
																					v700 = splat64(v38 as u64);
																					break 'b168;
																				}
																			}
																			v701 = bsl_w(v686, v131, v700);
																			v706 = and_r(v683, eq64(and_r(shrv64(v489, and_r(lo::<2, 4>(cat_w(v681, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v708 = and_r(v706, ne64(v701, v131));
																			v710 = and_r(v708, ne64(v701, v134));
																			v713 = and_r(v710, ne64(v701, v137));
																			v714 = and_r(v675, v713);
																			v715 = bsl_r(v714, v682, v663);
																			v716 = bic_r(v675, v491);
																			v717 = any(&v716);
																			if v717 {
																				v729 = v662.wrapping_add(1u32);
																				(v661, v662, v663) = (v716, v729, v715);
																				continue 'l140;
																			} else {
																				v527 = v715;
																				break 'b75;
																			}
																		} else {
																			v527 = v663;
																			break 'b75;
																		}
																	} else {
																		v527 = v663;
																		break 'b75;
																	}
																}
															} else {
																v527 = v598;
																break 'b75;
															}
														} else {
															v527 = v598;
															break 'b75;
														}
													}
												}
											} else {
												v527 = v521;
												break 'b75;
											}
										}
										'b83: {
											v531 = bsl_w(v506, orr_r(v489, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v527, R([vdupq_n_u32(0); 2]))), splat(63)))), v489);
											v532 = ia9266ba1857a5497(cx, fp.wrapping_add(20480), v506, a0, v103, v115, v527);
											v533 = fla((fp as u64).wrapping_add(13824), 8);
											v534 = add64(a0, splat64(180u64 as u64));
											v535 = lda_u32(v534, v506);
											v536 = ice5c53a057b9ff1e(cx, fp.wrapping_add(37888), v506, a0, v535, v532);
											v537 = fla((fp as u64).wrapping_add(34560), 80);
											v538 = (l64(a0)[first(&v506) & 7] as u64);
											v540 = eq64(a0, splat64(v538 as u64));
											v541 = bic_r(v506, v540);
											v542 = any(&v541);
											if v542 {
												ie17eb43b034c4e90(cx, fp.wrapping_add(37888), v506, a0, v536);
												v733 = fla((fp as u64).wrapping_add(46592), 80);
												cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v506, 80);
												break 'b83;
											} else {
												i80cee7536588d98e(cx, fp.wrapping_add(37888), v506, v538, v536);
												v737 = fla((fp as u64).wrapping_add(46592), 80);
												cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v506, 80);
												break 'b83;
											}
										}
										'b96: {
											v740 = i4ca4a3de8ce972be(cx, fp.wrapping_add(37888), v506, v537, v532, splat(2u32 as u32));
											{ let o = ld64n((fp as u64).wrapping_add(13824) as u64); st64n((fp as u64).wrapping_add(13824) as u64, bsl_w(v506, v740, o)); }
											v742 = lda_u32(v534, v506);
											v743 = ice5c53a057b9ff1e(cx, fp.wrapping_add(37888), v506, a0, v742, v532);
											if v542 {
												ie17eb43b034c4e90(cx, fp.wrapping_add(37888), v506, a0, v743);
												v746 = fla((fp as u64).wrapping_add(46592), 80);
												cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v506, 80);
												break 'b96;
											} else {
												i80cee7536588d98e(cx, fp.wrapping_add(37888), v506, v538, v743);
												v750 = fla((fp as u64).wrapping_add(46592), 80);
												cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v506, 80);
												break 'b96;
											}
										}
										'b112: {
											v753 = i4ca4a3de8ce972be(cx, fp.wrapping_add(37888), v506, v537, v532, splat(3u32 as u32));
											v754 = lda_u32(v534, v506);
											v755 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v506, a0, v754, v532);
											if v542 {
												ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v506, a0, v755);
												v758 = fla((fp as u64).wrapping_add(38912), 80);
												cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v506, 80);
												break 'b112;
											} else {
												i80cee7536588d98e(cx, fp.wrapping_add(30208), v506, v538, v755);
												v762 = fla((fp as u64).wrapping_add(38912), 80);
												cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v506, 80);
												break 'b112;
											}
										}
										'b129: {
											v765 = i4ca4a3de8ce972be(cx, fp.wrapping_add(30208), v506, v87, v532, splat(4u32 as u32));
											v766 = lda_u32(v534, v506);
											v767 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v506, a0, v766, v532);
											if v542 {
												ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v506, a0, v767);
												v770 = fla((fp as u64).wrapping_add(38912), 80);
												cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v506, 80);
												break 'b129;
											} else {
												i80cee7536588d98e(cx, fp.wrapping_add(30208), v506, v538, v767);
												v774 = fla((fp as u64).wrapping_add(38912), 80);
												cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v506, 80);
												break 'b129;
											}
										}
										'b135: {
											v777 = i4ca4a3de8ce972be(cx, fp.wrapping_add(30208), v506, v87, v532, splat(5u32 as u32));
											v778 = ld64n((fp as u64).wrapping_add(13824) as u64);
											v779 = i74a49c7020175527(cx, fp.wrapping_add(20480), v506, a0, v103, v115, v778, v753);
											v781 = eq64(v765, v137);
											v782 = and_r(v506, v781);
											v783 = any(&v782);
											if v783 {
												v785 = fla((fp as u64).wrapping_add(15104), 4);
												v1643 = (fp as u64).wrapping_add(15104);
												{ let v = v490; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v782, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v787 = i0b6b18a72e3b88b2(cx, fp.wrapping_add(20480), v782, a0, a1, a4, v490, v103, v115, v532, v1642, v1643);
												v789 = cne_r(v787, splat(0u32 as u32));
												v790 = and_r(v782, v789);
												v791 = bsl_r(v790, v787, v492);
												v792 = orr_r(v491, v790);
												v793 = bic_r(v782, v792);
												v794 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r))));
												v795 = bsl_r(v793, v794, v490);
												(v798, v799, v800, v801) = (v793, v792, v795, v791);
												break 'b135;
											} else {
												(v798, v799, v800, v801) = (v33, v491, v490, v492);
												break 'b135;
											}
										}
										'b143: {
											v802 = bic_r(v506, v798);
											v803 = bic_r(v802, v799);
											v804 = any(&v803);
											if v804 {
												'b146: {
													if v510 {
														v818 = bsl_r(v803, cne_r(v155, splat(4294967295u32 as u32)), splat(if v510 { u32::MAX } else { 0 }));
														v821 = v818;
														break 'b146;
													} else {
														v821 = splat(if v510 { u32::MAX } else { 0 });
														break 'b146;
													}
												}
												v822 = ceq_r(v155, splat(4294967295u32 as u32));
												v823 = eq64(v765, v131);
												v825 = orr_r(v822, v823);
												v826 = bic_r(v803, v825);
												v827 = v821;
												v828 = bic_r(v826, v827);
												v830 = clt_r(v527, v153);
												v831 = bic_r(v828, v830);
												v834 = bsl_r(v826, bsl_r(v828, bsl_r(v831, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v836, v837, v838, v839, v840, v841, v842) = (v803, 0u32, v801, v799, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v493);
												'l151: loop {
													'b159: {
														v843 = any(&v836);
														if v843 {
															v854 = clt_r(splat(v837 as u32), v779);
															v855 = and_r(v836, v854);
															v856 = any(&v855);
															if v856 {
																'b171: {
																	v859 = ld64n((fp as u64).wrapping_add(13824) as u64);
																	v861 = if7a4ad48f00c35aa(cx, fp.wrapping_add(20480), v855, a0, v103, v115, v859, v753, splat64(((v837 as i64)) as u64));
																	v863 = ceq_r(v861, splat(4294967295u32 as u32));
																	v864 = and_r(v855, v863);
																	v865 = bsl_r(v864, splat(8u32 as u32), v838);
																	v866 = orr_r(v839, v864);
																	v867 = bic_r(v855, v866);
																	v868 = any(&v867);
																	if v868 {
																		v871 = cat_w(v861, R([vdupq_n_u32(0); 2]));
																		v872 = fla((fp as u64).wrapping_add(16640), 8);
																		v873 = i76202ac903ad4937(cx, fp.wrapping_add(20480), v867, a0, v103, v871, v872);
																		v875 = ceq_r(v873, splat(0u32 as u32));
																		v876 = and_r(v867, v875);
																		v877 = bsl_r(v876, splat(8u32 as u32), v865);
																		v878 = orr_r(v866, v876);
																		v879 = bic_r(v867, v878);
																		v880 = any(&v879);
																		if v880 {
																			'b182: {
																				v890 = ceq_r(v873, splat(1u32 as u32));
																				v891 = v890;
																				v892 = and_r(v879, v891);
																				v893 = any(&v892);
																				if v893 {
																					v896 = ld64n((fp as u64).wrapping_add(16640) as u64);
																					v897 = ic17a712a4daf8197(cx, fp.wrapping_add(20480), v892, a1, a4, v800, v896);
																					v899 = bsl_r(v892, ceq_r(v897, splat(4294967295u32 as u32)), v890);
																					v902 = v899;
																					break 'b182;
																				} else {
																					v902 = v890;
																					break 'b182;
																				}
																			}
																			v903 = v902;
																			v904 = and_r(v879, v903);
																			v905 = bsl_r(v904, splat(if true { u32::MAX } else { 0 }), v840);
																			v907 = ceq_r(v873, splat(6u32 as u32));
																			v908 = and_r(v879, v907);
																			v909 = bsl_r(v908, splat(if true { u32::MAX } else { 0 }), v841);
																			(v883, v884, v885, v886) = (v878, v877, v905, v909);
																			break 'b171;
																		} else {
																			(v883, v884, v885, v886) = (v878, v877, v840, v841);
																			break 'b171;
																		}
																	} else {
																		(v883, v884, v885, v886) = (v866, v865, v840, v841);
																		break 'b171;
																	}
																}
																v887 = bic_r(v855, v883);
																v888 = any(&v887);
																if v888 {
																	v911 = v837.wrapping_add(1u32);
																	(v836, v837, v838, v839, v840, v841, v842) = (v887, v911, v884, v883, v885, v886, v861);
																	continue 'l151;
																} else {
																	(v845, v846, v847, v848, v849) = (v883, v884, v885, v886, v861);
																	break 'b159;
																}
															} else {
																(v845, v846, v847, v848, v849) = (v839, v838, v840, v841, v842);
																break 'b159;
															}
														} else {
															(v845, v846, v847, v848, v849) = (v839, v838, v840, v841, v842);
															break 'b159;
														}
													}
													v850 = bic_r(v803, v845);
													v851 = any(&v850);
													if v851 {
														'b181: {
															v914 = v823;
															v915 = bic_r(v850, v914);
															v916 = any(&v915);
															if v916 {
																v919 = i667364f0b6790664(cx, fp.wrapping_add(20480), v915, a1, v777, v779);
																v920 = bsl_r(v915, v919, splat(4294967295u32 as u32));
																v923 = v920;
																break 'b181;
															} else {
																v923 = splat(4294967295u32 as u32);
																break 'b181;
															}
														}
														'b186: {
															v924 = and_r(v850, v914);
															v925 = any(&v924);
															if v925 {
																(v934, v935, v936) = (v924, 0u32, splat(4294967295u32 as u32));
																'l185: loop {
																	'b193: {
																		v937 = any(&v934);
																		if v937 {
																			'b197: {
																				v958 = (v935 < 6u32);
																				if v958 {
																					v962 = bsl_r(v934, ceq_r(v936, splat(4294967295u32 as u32)), splat(if v958 { u32::MAX } else { 0 }));
																					v965 = v962;
																					break 'b197;
																				} else {
																					v965 = splat(if v958 { u32::MAX } else { 0 });
																					break 'b197;
																				}
																			}
																			v966 = v965;
																			v967 = and_r(v934, v966);
																			v968 = any(&v967);
																			if v968 {
																				'b217: {
																					v974 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v935))) as u64)) as u64));
																					v975 = lda_u32(v974, v967);
																					v977 = ne64(cat_w(v975, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v978 = v977;
																					v979 = and_r(v967, v978);
																					v980 = any(&v979);
																					if v980 {
																						v983 = lda_u32(v974, v979);
																						v986 = bsl_r(v979, eq64(cat_w(v983, R([vdupq_n_u32(0); 2])), v777), v977);
																						v989 = v986;
																						break 'b217;
																					} else {
																						v989 = v977;
																						break 'b217;
																					}
																				}
																				v990 = v989;
																				v991 = and_r(v967, v990);
																				v992 = bsl_r(v991, splat(v935 as u32), v936);
																				v993 = bic_r(v967, v845);
																				v994 = any(&v993);
																				if v994 {
																					v996 = v935.wrapping_add(1u32);
																					(v934, v935, v936) = (v993, v996, v992);
																					continue 'l185;
																				} else {
																					v939 = v992;
																					break 'b193;
																				}
																			} else {
																				v939 = v936;
																				break 'b193;
																			}
																		} else {
																			v939 = v936;
																			break 'b193;
																		}
																	}
																	v940 = bic_r(v924, v845);
																	v942 = ceq_r(v939, splat(4294967295u32 as u32));
																	v943 = and_r(v940, v942);
																	v944 = bsl_r(v943, splat(7u32 as u32), v846);
																	v945 = orr_r(v845, v943);
																	v946 = bic_r(v940, v798);
																	v947 = bic_r(v946, v945);
																	v949 = orr_r(v847, v848);
																	v950 = and_r(v947, v949);
																	v951 = bsl_r(v950, splat(5u32 as u32), v944);
																	v952 = orr_r(v945, v950);
																	v953 = bic_r(v947, v798);
																	v954 = bic_r(v953, v952);
																	v955 = bsl_r(v954, splat(5u32 as u32), v849);
																	v956 = bsl_r(v954, v939, v494);
																	(v929, v930, v931, v932) = (v951, v952, v955, v956);
																	break 'b186;
																}
															} else {
																(v929, v930, v931, v932) = (v846, v845, v849, v494);
																break 'b186;
															}
														}
														'b196: {
															if v916 {
																v1000 = eq64(v765, v134);
																v1001 = and_r(v915, v1000);
																v1002 = bic_r(v915, v1000);
																v1005 = and_r(ceq_r(v821, R([vdupq_n_u32(0); 2])), v847);
																v1006 = and_r(v1001, v1005);
																v1007 = bsl_r(v1006, splat(4u32 as u32), v929);
																v1008 = orr_r(v930, v1006);
																v1009 = bic_r(v1001, v798);
																v1010 = bic_r(v1009, v1008);
																v1011 = bic_r(v1010, v827);
																v1013 = bsl_r(v1010, bsl_r(v1011, splat(4u32 as u32), splat(1u32 as u32)), v931);
																v1015 = ceq_r(v923, splat(4294967295u32 as u32));
																v1016 = bic_r(v1010, v1015);
																v1018 = bsl_r(v1010, bsl_r(v1016, v923, splat(255u32 as u32)), v932);
																v1019 = bsl_r(v1010, splat(1u32 as u32), splat(0u32 as u32));
																v1020 = any(&v1002);
																if v1020 {
																	'b206: {
																		v1032 = and_r(v848, v156);
																		v1035 = orr_r(v847, and_r(v1032, ceq_r(v159, R([vdupq_n_u32(0); 2]))));
																		v1036 = v1035;
																		v1037 = bic_r(v1002, v1036);
																		v1038 = any(&v1037);
																		if v1038 {
																			'b213: {
																				v1041 = v156;
																				v1042 = and_r(v1037, v1041);
																				v1043 = any(&v1042);
																				if v1043 {
																					'b218: {
																						v1060 = eq64(v777, v127);
																						v1061 = v1060;
																						v1062 = bic_r(v1042, v1061);
																						v1063 = any(&v1062);
																						if v1063 {
																							v1069 = i015b7de15bf8b61d(cx, fp.wrapping_add(20480), v1062, a0, v777);
																							v1070 = bsl_r(v1062, v1069, v1060);
																							v1073 = v1070;
																							break 'b218;
																						} else {
																							v1073 = v1060;
																							break 'b218;
																						}
																					}
																					v1074 = bsl_r(v1042, v1073, v156);
																					v1066 = v1074;
																					break 'b213;
																				} else {
																					v1066 = v156;
																					break 'b213;
																				}
																			}
																			v1067 = bsl_r(v1037, v1066, v1035);
																			v1046 = v1067;
																			break 'b206;
																		} else {
																			v1046 = v1035;
																			break 'b206;
																		}
																	}
																	v1049 = orr_r(v821, and_r(v1046, v495));
																	v1050 = bic_r(v1002, v1049);
																	v1051 = v1046;
																	v1052 = bic_r(v1050, v1051);
																	v1055 = bsl_r(v1002, bsl_r(v1050, bsl_r(v1052, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v1013);
																	v1056 = bic_r(v1002, v1015);
																	v1058 = bsl_r(v1002, bsl_r(v1056, v923, splat(255u32 as u32)), v1018);
																	(v1023, v1024, v1025, v1026, v1027) = (v1008, v1055, v1058, v1019, v1007);
																	break 'b196;
																} else {
																	(v1023, v1024, v1025, v1026, v1027) = (v1008, v1013, v1018, v1019, v1007);
																	break 'b196;
																}
															} else {
																(v1023, v1024, v1025, v1026, v1027) = (v930, v931, v932, splat(0u32 as u32), v929);
																break 'b196;
															}
														}
														v1028 = bic_r(v850, v798);
														v1029 = bic_r(v1028, v1023);
														v1030 = any(&v1029);
														if v1030 {
															'b216: {
																v1076 = ceq_r(v1024, splat(1u32 as u32));
																v1079 = orr_r(v1076, ceq_r(v1024, splat(2u32 as u32)));
																v1080 = and_r(v1029, v1079);
																v1081 = any(&v1080);
																if v1081 {
																	'b219: {
																		v1085 = ceq_r(v923, splat(4294967295u32 as u32));
																		v1086 = bic_r(v1080, v1085);
																		v1087 = any(&v1086);
																		if v1087 {
																			v1143 = ceq_r(v923, splat(2u32 as u32));
																			v1144 = bic_r(v1086, v1143);
																			v1146 = ceq_r(v923, splat(3u32 as u32));
																			v1147 = bic_r(v1144, v1146);
																			v1149 = ceq_r(v923, splat(6u32 as u32));
																			v1150 = bic_r(v1147, v1149);
																			v1154 = bsl_r(v1086, bsl_r(v1144, bsl_r(v1147, bsl_r(v1150, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1157 = v1154;
																			break 'b219;
																		} else {
																			v1157 = splat(4294967295u32 as u32);
																			break 'b219;
																		}
																	}
																	'b229: {
																		v1159 = cne_r(v1157, splat(4294967295u32 as u32));
																		v1160 = and_r(v1080, v1159);
																		v1161 = any(&v1160);
																		if v1161 {
																			'b233: {
																				v1163 = ld64n((fp as u64).wrapping_add(13824) as u64);
																				v1165 = if7a4ad48f00c35aa(cx, fp.wrapping_add(20480), v1160, a0, v103, v115, v1163, v753, cat_w(v1157, R([vdupq_n_u32(0); 2])));
																				v1166 = cne_r(v1165, splat(4294967295u32 as u32));
																				v1167 = v1166;
																				v1168 = and_r(v1160, v1167);
																				v1169 = any(&v1168);
																				if v1169 {
																					v1179 = cat_w(v1165, R([vdupq_n_u32(0); 2]));
																					v1180 = fla((fp as u64).wrapping_add(18432), 8);
																					v1181 = i76202ac903ad4937(cx, fp.wrapping_add(20480), v1168, a0, v103, v1179, v1180);
																					v1183 = bsl_r(v1168, ceq_r(v1181, splat(1u32 as u32)), v1166);
																					v1186 = v1183;
																					break 'b233;
																				} else {
																					v1186 = v1166;
																					break 'b233;
																				}
																			}
																			v1187 = v1186;
																			v1188 = and_r(v1160, v1187);
																			v1189 = any(&v1188);
																			if v1189 {
																				v1191 = fla((fp as u64).wrapping_add(18432), 8);
																				v1192 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v1193 = ic17a712a4daf8197(cx, fp.wrapping_add(20480), v1188, a1, a4, v800, v1192);
																				v1195 = cne_r(v1193, splat(4294967295u32 as u32));
																				v1196 = and_r(v1188, v1195);
																				v1197 = any(&v1196);
																				if v1197 {
																					'b254: {
																						v1205 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1193, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1196);
																						v1207 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v1205.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1208 = clt_r(v1207, splat(6u32 as u32));
																						v1209 = v1208;
																						v1210 = and_r(v1196, v1209);
																						v1211 = any(&v1210);
																						if v1211 {
																							v1215 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v1205.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1217 = ceq_r(v1207, splat(2u32 as u32));
																							v1218 = bic_r(v1210, v1217);
																							v1220 = ceq_r(v1207, splat(3u32 as u32));
																							v1221 = bic_r(v1218, v1220);
																							v1223 = ceq_r(v1207, splat(6u32 as u32));
																							v1224 = bic_r(v1221, v1223);
																							v1229 = bsl_r(v1210, ceq_r(v1215, bsl_r(v1218, bsl_r(v1221, bsl_r(v1224, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1208);
																							v1232 = v1229;
																							break 'b254;
																						} else {
																							v1232 = v1208;
																							break 'b254;
																						}
																					}
																					v1233 = v1232;
																					v1234 = and_r(v1196, v1233);
																					v1235 = bsl_r(v1234, v1205, splat(4294967295u32 as u32));
																					v1172 = v1235;
																					break 'b229;
																				} else {
																					v1172 = splat(4294967295u32 as u32);
																					break 'b229;
																				}
																			} else {
																				v1172 = splat(4294967295u32 as u32);
																				break 'b229;
																			}
																		} else {
																			v1172 = splat(4294967295u32 as u32);
																			break 'b229;
																		}
																	}
																	'b240: {
																		v1174 = cne_r(v1172, splat(4294967295u32 as u32));
																		v1175 = and_r(v1080, v1174);
																		v1176 = bic_r(v1080, v1174);
																		v1177 = any(&v1175);
																		if v1177 {
																			v1238 = bsl_r(v1175, and_r(v1172, splat(255u32 as u32)), splat(255u32 as u32));
																			v1241 = v1238;
																			break 'b240;
																		} else {
																			v1241 = splat(255u32 as u32);
																			break 'b240;
																		}
																	}
																	v1246 = orr_r(ceq_r(and_r(v128, ceq_r(v923, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v821);
																	v1247 = and_r(v1176, v1246);
																	v1248 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																	v1249 = bsl_r(v1247, v1248, splat(4294967295u32 as u32));
																	v1250 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																	v1251 = bsl_r(v1247, v1250, v1241);
																	v1252 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																	{ let v = add_r(v1252, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1247, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	(v1090, v1091) = (v1249, v1251);
																	break 'b216;
																} else {
																	(v1090, v1091) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b216;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v800)), R([vdupq_n_u32(0); 2]))), v1029, v1024);
															v1101 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1101, v1029, (lo::<2, 4>(v777)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1029, v779);
															v1114 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1116 = orr_r(v1025, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v834.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1114, v1029, orr_r(v1116, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v1026.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1124 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1125 = ld64n((fp as u64).wrapping_add(13824) as u64);
															sta_u32(v1124, v1029, (lo::<2, 4>(v1125)));
															v1132 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1132, v1029, (lo::<2, 4>(v753)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1029, v1090);
															(v1256, v1257, v1258) = (v1029, 0u32, splat(0u32 as u32));
															'l220: loop {
																'b232: {
																	v1259 = any(&v1256);
																	if v1259 {
																		v1278 = clt_r(splat(v1257 as u32), v779);
																		v1279 = and_r(v1256, v1278);
																		v1280 = any(&v1279);
																		if v1280 {
																			'b243: {
																				v1283 = ld64n((fp as u64).wrapping_add(13824) as u64);
																				v1285 = if7a4ad48f00c35aa(cx, fp.wrapping_add(20480), v1279, a0, v103, v115, v1283, v753, splat64(((v1257 as i64)) as u64));
																				v1286 = cat_w(v1285, R([vdupq_n_u32(0); 2]));
																				v1287 = fla((fp as u64).wrapping_add(18432), 8);
																				v1288 = i76202ac903ad4937(cx, fp.wrapping_add(20480), v1279, a0, v103, v1286, v1287);
																				v1289 = add_r(v800, splat(8u32 as u32));
																				v1291 = add_r(v1289, splat(4u32.wrapping_mul(v1257) as u32));
																				v1295 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1291)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1295, v1279, splat(0u32 as u32));
																				v1298 = ceq_r(v1288, splat(1u32 as u32));
																				v1299 = and_r(v1279, v1298);
																				v1300 = any(&v1299);
																				if v1300 {
																					v1303 = ld64n((fp as u64).wrapping_add(18432) as u64);
																					v1304 = ic17a712a4daf8197(cx, fp.wrapping_add(20480), v1299, a1, a4, v1291, v1303);
																					v1305 = cne_r(v1304, splat(4294967295u32 as u32));
																					v1308 = and_r(v1305, cge_r(v1304, v800));
																					v1309 = and_r(v1299, v1308);
																					v1310 = bic_r(v1299, v1308);
																					v1311 = bsl_r(v1309, splat(3u32 as u32), v1288);
																					v1316 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1304, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1317 = lda_u32(v1316, v1309);
																					v1318 = bsl_r(v1309, v1317, splat(0u32 as u32));
																					v1319 = any(&v1310);
																					if v1319 {
																						v1362 = v1305;
																						v1363 = and_r(v1310, v1362);
																						v1364 = bic_r(v1310, v1362);
																						v1365 = bsl_r(v1363, splat(2u32 as u32), v1311);
																						v1366 = lda_u32(v1316, v1363);
																						v1367 = bsl_r(v1363, v1366, v1318);
																						v1368 = any(&v1364);
																						if v1368 {
																							'b255: {
																								v1372 = and_r(v128, cne_r(v923, splat(4294967295u32 as u32)));
																								v1375 = and_r(v1372, splat(if ((v1257 == 0u32)) { u32::MAX } else { 0 }));
																								v1376 = and_r(v1364, v1375);
																								v1377 = bic_r(v1364, v1375);
																								v1378 = any(&v1376);
																								if v1378 {
																									v1381 = bsl_r(v1376, splat(65535u32 as u32), v1367);
																									v1384 = v1381;
																									break 'b255;
																								} else {
																									v1384 = v1367;
																									break 'b255;
																								}
																							}
																							v1385 = any(&v1377);
																							if v1385 {
																								v1388 = ceq_r(v923, splat(4294967295u32 as u32));
																								v1389 = bic_r(v1377, v1388);
																								v1392 = orr_r(v1091, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(bsl_r(v1389, v923, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1395 = bsl_r(v1377, orr_r(v1392, splat(v1257.wrapping_shl(16u32 as u32) as u32)), v1384);
																								(v1322, v1323) = (v1365, v1395);
																								break 'b243;
																							} else {
																								(v1322, v1323) = (v1365, v1384);
																								break 'b243;
																							}
																						} else {
																							(v1322, v1323) = (v1365, v1367);
																							break 'b243;
																						}
																					} else {
																						(v1322, v1323) = (v1311, v1318);
																						break 'b243;
																					}
																				} else {
																					(v1322, v1323) = (v1288, splat(0u32 as u32));
																					break 'b243;
																				}
																			}
																			v1324 = ceq_r(v1322, splat(2u32 as u32));
																			v1326 = orr_r(v1324, ceq_r(v1322, splat(4u32 as u32)));
																			v1329 = orr_r(v1326, ceq_r(v1322, splat(5u32 as u32)));
																			v1330 = and_r(v1279, v1329);
																			v1333 = bsl_r(v1330, orr_r(v1258, splat(1u32.wrapping_shl(v1257 as u32) as u32)), v1258);
																			sta_u32(v1295, v1279, v1322);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1291, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1279, v1323);
																			v1345 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1291, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1346 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1345, v1279, (lo::<2, 4>(v1346)));
																			v1353 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1291, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1354 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1353, v1279, (lo::<2, 4>(shr64(v1354, (32u64 as u32) % 64))));
																			v1359 = bic_r(v1279, v1023);
																			v1360 = any(&v1359);
																			if v1360 {
																				v1398 = v1257.wrapping_add(1u32);
																				(v1256, v1257, v1258) = (v1359, v1398, v1333);
																				continue 'l220;
																			} else {
																				v1261 = v1333;
																				break 'b232;
																			}
																		} else {
																			v1261 = v1258;
																			break 'b232;
																		}
																	} else {
																		v1261 = v1258;
																		break 'b232;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1029, v1261);
																v1271 = bsl_r(v1029, add_r(v800, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v779))), v800);
																v1273 = ne64(v765, v131);
																v1274 = and_r(v1029, v1273);
																v1275 = bsl_r(v1274, splat(if false { u32::MAX } else { 0 }), v495);
																(v808, v809, v810, v811, v812, v813) = (v1023, v1271, v1027, v1024, v1025, v1275);
																break 'b143;
															}
														} else {
															(v808, v809, v810, v811, v812, v813) = (v1023, v800, v1027, v1024, v1025, v495);
															break 'b143;
														}
													} else {
														(v808, v809, v810, v811, v812, v813) = (v845, v800, v846, v849, v494, v495);
														break 'b143;
													}
												}
											} else {
												(v808, v809, v810, v811, v812, v813) = (v799, v800, v801, v493, v494, v495);
												break 'b143;
											}
										}
										v814 = bic_r(v506, v808);
										v815 = any(&v814);
										if v815 {
											v1401 = v488.wrapping_add(1u32);
											(v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v814, v1401, v531, v809, v808, v810, v811, v812, v813);
											continue 'l38;
										} else {
											(v498, v499, v500) = (v808, v809, v810);
											break 'b53;
										}
									} else {
										(v498, v499, v500) = (v491, v490, v492);
										break 'b53;
									}
								} else {
									(v498, v499, v500) = (v491, v490, v492);
									break 'b53;
								}
							}
							v501 = bic_r(v341, v498);
							v502 = any(&v501);
							if v502 {
								'b72: {
									v1404 = and_r(v501, v191);
									v1405 = any(&v1404);
									if v1405 {
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v499)), R([vdupq_n_u32(0); 2]))), v1404, splat(8u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, v175);
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(0u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(255u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(0u32 as u32));
										v1455 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
										sta_u32(v205, v1404, v1455);
										v1457 = bsl_r(v1404, splat(0u32 as u32), v500);
										v1458 = orr_r(v498, v1404);
										(v1461, v1462) = (v1458, v1457);
										break 'b72;
									} else {
										(v1461, v1462) = (v498, v500);
										break 'b72;
									}
								}
								v1463 = bic_r(v501, v1461);
								v1464 = any(&v1463);
								if v1464 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v499)), R([vdupq_n_u32(0); 2]))), v1463, splat(6u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, v175);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, v161);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, splat(255u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, splat(4294967295u32 as u32));
									(v1509, v1510, v1511, v1512, v1513) = (v1463, 0u32, v1462, v1461, splat(0u32 as u32));
									'l81: loop {
										'b92: {
											v1514 = any(&v1509);
											if v1514 {
												v1523 = clt_r(splat(v1510 as u32), v161);
												v1524 = and_r(v1509, v1523);
												v1525 = any(&v1524);
												if v1525 {
													'b108: {
														v1529 = if7a4ad48f00c35aa(cx, fp.wrapping_add(20480), v1524, a0, v103, v115, splat64(v160 as u64), splat64(v160 as u64), splat64(((v1510 as i64)) as u64));
														v1531 = ceq_r(v1529, splat(4294967295u32 as u32));
														v1532 = and_r(v1524, v1531);
														v1533 = bsl_r(v1532, splat(8u32 as u32), v1511);
														v1534 = orr_r(v1512, v1532);
														v1535 = bic_r(v1524, v1534);
														v1536 = any(&v1535);
														if v1536 {
															'b113: {
																v1539 = cat_w(v1529, R([vdupq_n_u32(0); 2]));
																v1540 = fla((fp as u64).wrapping_add(13824), 8);
																v1541 = i76202ac903ad4937(cx, fp.wrapping_add(20480), v1535, a0, v103, v1539, v1540);
																v1542 = add_r(v499, splat(8u32 as u32));
																v1544 = add_r(v1542, splat(4u32.wrapping_mul(v1510) as u32));
																v1546 = ceq_r(v1541, splat(1u32 as u32));
																v1547 = and_r(v1535, v1546);
																v1548 = bic_r(v1535, v1546);
																v1549 = any(&v1547);
																if v1549 {
																	v1558 = ld64n((fp as u64).wrapping_add(13824) as u64);
																	v1559 = ic17a712a4daf8197(cx, fp.wrapping_add(20480), v1547, a1, a4, v499, v1558);
																	v1561 = ceq_r(v1559, splat(4294967295u32 as u32));
																	v1562 = and_r(v1547, v1561);
																	v1563 = bsl_r(v1562, splat(6u32 as u32), v1533);
																	v1564 = orr_r(v1534, v1562);
																	v1565 = bic_r(v1547, v1564);
																	v1566 = bsl_r(v1565, splat(2u32 as u32), v1541);
																	v1572 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1559, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1565);
																	v1573 = bsl_r(v1565, v1572, splat(0u32 as u32));
																	(v1576, v1577, v1578, v1579) = (v1566, v1563, v1564, v1573);
																	break 'b113;
																} else {
																	(v1576, v1577, v1578, v1579) = (v1541, v1533, v1534, splat(0u32 as u32));
																	break 'b113;
																}
															}
															v1581 = ceq_r(v1576, splat(6u32 as u32));
															v1582 = and_r(v1548, v1581);
															v1583 = bic_r(v1548, v1581);
															v1584 = bsl_r(v1582, splat(6u32 as u32), v1577);
															v1585 = orr_r(v1578, v1582);
															v1587 = ceq_r(v1576, splat(0u32 as u32));
															v1588 = and_r(v1583, v1587);
															v1589 = bsl_r(v1588, splat(8u32 as u32), v1584);
															v1590 = orr_r(v1585, v1588);
															v1591 = bic_r(v1535, v1590);
															v1592 = any(&v1591);
															if v1592 {
																v1596 = bsl_r(v1591, orr_r(v1513, splat(1u32.wrapping_shl(v1510 as u32) as u32)), v1513);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1544)), R([vdupq_n_u32(0); 2]))), v1591, v1576);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1544, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1591, v1579);
																v1612 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1544, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1613 = ld64n((fp as u64).wrapping_add(13824) as u64);
																sta_u32(v1612, v1591, (lo::<2, 4>(v1613)));
																v1620 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1544, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1621 = ld64n((fp as u64).wrapping_add(13824) as u64);
																sta_u32(v1620, v1591, (lo::<2, 4>(shr64(v1621, (32u64 as u32) % 64))));
																(v1552, v1553, v1554) = (v1590, v1589, v1596);
																break 'b108;
															} else {
																(v1552, v1553, v1554) = (v1590, v1589, v1513);
																break 'b108;
															}
														} else {
															(v1552, v1553, v1554) = (v1534, v1533, v1513);
															break 'b108;
														}
													}
													v1555 = bic_r(v1524, v1552);
													v1556 = any(&v1555);
													if v1556 {
														v1628 = v1510.wrapping_add(1u32);
														(v1509, v1510, v1511, v1512, v1513) = (v1555, v1628, v1553, v1552, v1554);
														continue 'l81;
													} else {
														(v1516, v1517, v1518) = (v1552, v1554, v1553);
														break 'b92;
													}
												} else {
													(v1516, v1517, v1518) = (v1512, v1513, v1511);
													break 'b92;
												}
											} else {
												(v1516, v1517, v1518) = (v1512, v1513, v1511);
												break 'b92;
											}
										}
										v1519 = bic_r(v1463, v1516);
										v1520 = any(&v1519);
										if v1520 {
											sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1519, v1517);
											v1637 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
											sta_u32(v205, v1519, v1637);
											v1639 = bsl_r(v1519, splat(0u32 as u32), v1518);
											v82 = v1639;
											break 'b5;
										} else {
											v82 = v1518;
											break 'b5;
										}
									}
								} else {
									v82 = v1462;
									break 'b5;
								}
							} else {
								v82 = v500;
								break 'b5;
							}
						}
					} else {
						v82 = v339;
						break 'b5;
					}
				}
			} else {
				v82 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v80 = i09855a614263fa8b(cx, fp.wrapping_add(0), v24, v57, v61, a2, a3, a4, v66, a6, a7);
			v82 = v80;
			break 'b5;
		}
	}
	return v82;
}

/// `wave_head_claim`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i79ee766226f7db3e(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ie3b4f2f9fa38a66f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7a1e5a7208ba8189(cx: Cx) {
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i7a5546239bd36397(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `semi_change_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7a27c04ada8cd8f6(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i35fec698e4bf5357(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7a5546239bd36397(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i81472c7df5287549(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i9abab277705457a5(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_doc`, called.
pub(super) unsafe extern "C" fn iab1e514a895bba4d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u64, a5: u64) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	'b3: {
		v0 = k;
		v15 = mul_r(splat(8u32 as u32), a2);
		v18 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32))));
		v21 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
		v23 = { let c0: R<2> = (lo::<2, 4>(v21)); if29bf7ac1a461212(cx, fp.wrapping_add(23552), v0[0], v0[1], a0, c0[0], c0[1]) };
		v26 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32))));
		v29 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v26), 1);
		v32 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32))));
		v35 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v32), 1);
		v37 = { let c0: R<2> = (lo::<2, 4>(v35)); if29bf7ac1a461212(cx, fp.wrapping_add(23552), v0[0], v0[1], a0, c0[0], c0[1]) };
		v40 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32))));
		v43 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v40), 1);
		v46 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32))));
		v49 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v46), 1);
		v52 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32))));
		v55 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v52), 1);
		v57 = { let c0: R<2> = (lo::<2, 4>(v55)); if29bf7ac1a461212(cx, fp.wrapping_add(23552), v0[0], v0[1], a0, c0[0], c0[1]) };
		v58 = (l64(v23)[first(&v0) & 7] as u64);
		v60 = eq64(v23, splat64(v58 as u64));
		v61 = bic_r(v0, v60);
		v62 = (l64(v37)[first(&v0) & 7] as u64);
		v64 = eq64(v37, splat64(v62 as u64));
		v65 = bic_r(v0, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(v57)[first(&v0) & 7] as u64);
		v69 = eq64(v57, splat64(v67 as u64));
		v70 = bic_r(v0, v69);
		v71 = orr_r(v66, v70);
		v72 = any(&v71);
		if v72 {
			v74 = (fp as u64).wrapping_add(6656);
			v75 = (fp as u64).wrapping_add(31232);
			{ let c0: R<4> = splat64(a3 as u64); i3e5d5e6249b0e739(cx, fp.wrapping_add(23552), v0[0], v0[1], v23[0], v23[1], v23[2], v23[3], v29[0], v29[1], v29[2], v29[3], v37[0], v37[1], v37[2], v37[3], v43[0], v43[1], v43[2], v43[3], v49[0], v49[1], v49[2], v49[3], v57[0], v57[1], v57[2], v57[3], c0[0], c0[1], c0[2], c0[3], v74.wrapping_sub(v75)) };
			break 'b3;
		} else {
			v79 = (fp as u64).wrapping_add(6656);
			v80 = (fp as u64).wrapping_add(31232);
			i8d5349478961d439(cx, fp.wrapping_add(23552), v0[0], v0[1], v58, v29[0], v29[1], v29[2], v29[3], v62, v43[0], v43[1], v43[2], v43[3], v49[0], v49[1], v49[2], v49[3], v67, a3, v79.wrapping_sub(v80));
			break 'b3;
		}
	}
	v84 = fla((fp as u64).wrapping_add(6688), 176);
	stj_u64(v0, splat64(a4 as u64), |j| (((fp as u64).wrapping_add(6688)).wrapping_add(j as u64 * 176)) as *mut u8);
	v86 = fla((fp as u64).wrapping_add(6656), 176);
	v87 = fla((fp as u64).wrapping_add(17920), 176);
	cpyb((fp as u64).wrapping_add(17920).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(6656), &v0, 176);
	return ;
}

/// `phase_dscan`, called.
pub(super) unsafe extern "C" fn iab219a592834429f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v50: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v63: R<4>;
	let mut v64: bool;
	let mut v66: u32;
	'b4: {
		v2 = k;
		v15 = (((a0 as u64)) as *const u64).read_unaligned();
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v20 = (((v15.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v23 = v20.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		if ((0u32 < v23)) {
			(v26, v27) = (0u32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v28 = add_r(splat(v26 as u32), a2);
					v30 = clt_r(v28, splat(v23 as u32));
					v31 = and_r(v2, v30);
					v32 = bic_r(v2, v30);
					v34 = add_r(splat(v18 as u32), mul_r(splat(8u32 as u32), v28));
					v36 = add64(splat64(v16 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
					v37 = ld_u64(base_on(&v31, 0u64.wrapping_add((v16 as u64))), ix_on(v31, v34), 1);
					v38 = bsl_w(v32, splat64(0u64 as u64), v37);
					v39 = fla((fp as u64).wrapping_add(7936), 16);
					v40 = (fp as u64).wrapping_add(7936);
					v41 = (fp as u64).wrapping_add(12288);
					i65659a2ddf0d24d1(cx, fp.wrapping_add(9216), v2[0], v2[1], v38[0], v38[1], v38[2], v38[3], a2[0], a2[1], a3, a4, v40.wrapping_sub(v41));
					v45 = ld_u64(((fp as u64).wrapping_add(7936).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v47 = ld_u64(((fp as u64).wrapping_add(7936).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v48 = any(&v31);
					if v48 {
						{ let i = words2(v34); stj_u64(v31, add64(v27, v45), |j| ((0u64.wrapping_add((v16 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b9;
					} else {
						break 'b9;
					}
				}
				v63 = add64(v27, v47);
				v64 = any(&v2);
				if v64 {
					v66 = v26.wrapping_add(a3);
					if v64 {
						if ((v66 < v23)) {
							(v26, v27) = (v66, v63);
							continue 'l3;
						} else {
							v50 = v63;
							break 'b4;
						}
					} else {
						v50 = v63;
						break 'b4;
					}
				} else {
					v50 = v63;
					break 'b4;
				}
			}
		} else {
			v50 = splat64(0u64 as u64);
			break 'b4;
		}
	}
	v52 = cne_r(a2, splat(0u32 as u32));
	v53 = and_r(v2, v52);
	v54 = bic_r(v2, v53);
	v55 = any(&v54);
	if v55 {
		(((v16.wrapping_add(((v18.wrapping_add(8u32.wrapping_mul(v23)) as u64))) as u64)) as *mut u64).write_unaligned((l64(v50)[last(&v54)] as u64));
		(((v15.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned((l64(v50)[last(&v54)] as u64));
		return ;
	} else {
		return ;
	}
}

/// `pl_fold`, called.
pub(super) unsafe extern "C" fn iab52ff7402f816e1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u64, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v10: R<2>;
	let mut v48: R<2>;
	let mut v50: u32;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<4>;
	let mut v93: u64;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: u64;
	let mut v101: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v135: R<4>;
	let mut v283: R<2>;
	let mut v284: u32;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v285: bool;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v202: R<2>;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v189: R<4>;
	let mut v300: u32;
	let mut v301: R<2>;
	let mut v306: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v205: bool;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v314: u32;
	let mut v317: R<2>;
	let mut v321: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v207: R<2>;
	let mut v280: u32;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v343: R<2>;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v252: R<4>;
	let mut v253: u32;
	let mut v346: R<4>;
	let mut v569: u64;
	let mut v347: R<4>;
	let mut v570: u64;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v344: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<4>;
	let mut v265: R<4>;
	let mut v365: R<4>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v427: R<2>;
	let mut v245: u32;
	let mut v266: R<4>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v370: bool;
	let mut v429: R<2>;
	let mut v432: R<4>;
	let mut v433: R<2>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v448: R<4>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<4>;
	let mut v455: R<2>;
	let mut v456: u32;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v372: R<2>;
	let mut v459: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v481: R<2>;
	let mut v482: u32;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v497: R<4>;
	let mut v498: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v404: R<2>;
	let mut v405: u32;
	let mut v406: R<4>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v502: R<4>;
	let mut v504: R<4>;
	let mut v507: R<4>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v547: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: u32;
	let mut v558: R<4>;
	let mut v560: R<2>;
	let mut v563: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v416: R<2>;
	let mut v564: R<2>;
	v10 = k;
	v48 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v50 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a4));
	v55 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v52), 1);
	v56 = add_r(v48, splat(416u32 as u32));
	v58 = add64(splat64(a3 as u64), cat_w(v56, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v56); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v60 = add_r(v55, splat(16u32 as u32));
	v63 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v60), 1);
	v64 = add_r(v55, splat(20u32 as u32));
	v67 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v64), 1);
	v68 = add_r(v55, splat(36u32 as u32));
	v71 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v68), 1);
	v72 = add_r(v55, splat(24u32 as u32));
	v75 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 1);
	v76 = ceq_r(v67, splat(0u32 as u32));
	v77 = v76;
	v78 = bic_r(v10, v77);
	v81 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v71)), splat(12u32 as u32));
	v84 = ldg_u32_o(base_on(&v78, 0u64.wrapping_add((a1 as u64))), ix_on(v78, v81), 1);
	v87 = orr_r(v76, cne_r(v84, splat(0u32 as u32)));
	v88 = and_r(v10, v87);
	v89 = bic_r(v10, v88);
	v90 = any(&v89);
	if v90 {
		'b5: {
			v92 = fla((fp as u64).wrapping_add(9472), 64);
			v93 = (l64(a0)[first(&v89) & 7] as u64);
			v95 = eq64(a0, splat64(v93 as u64));
			v96 = bic_r(v89, v95);
			v97 = any(&v96);
			if v97 {
				v100 = (fp as u64).wrapping_add(9472);
				v101 = (fp as u64).wrapping_add(28672);
				{ let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a2 as u64); let c2: R<4> = splat64(a3 as u64); i2a9ba523f8136b23(cx, fp.wrapping_add(17920), v89[0], v89[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], a4[0], a4[1], v55[0], v55[1], v100.wrapping_sub(v101)) };
				break 'b5;
			} else {
				v105 = (fp as u64).wrapping_add(9472);
				v106 = (fp as u64).wrapping_add(28672);
				i6999f791a9112f08(cx, fp.wrapping_add(17920), v89[0], v89[1], v93, a1, a2, a3, a4[0], a4[1], v55[0], v55[1], v105.wrapping_sub(v106));
				break 'b5;
			}
		}
		v111 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(24u64)) as *const u8, iota(0), 64);
		v113 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(32u64)) as *const u8, iota(0), 64);
		v115 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 64);
		v116 = add_r(v48, splat(424u32 as u32));
		v117 = add_r(v116, splat(0u32 as u32));
		v120 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v117), 1);
		v122 = ne64(cat_w(v120, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
		v123 = add_r(v116, splat(4u32 as u32));
		v126 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v123), 1);
		v127 = add_r(v55, splat(48u32 as u32));
		(v129, v130, v131, v132) = (v89, 0u32, splat64(0u64 as u64), v127);
		'l6: loop {
			'b11: {
				v133 = any(&v129);
				if v133 {
					v137 = clt_r(splat(v130 as u32), v75);
					v138 = (v130 < 64u32);
					v140 = and_r(v137, splat(if v138 { u32::MAX } else { 0 }));
					v141 = and_r(v129, v140);
					v142 = any(&v141);
					if v142 {
						'b15: {
							if v138 {
								v147 = 4u32.wrapping_mul(v130);
								v148 = add_r(v116, splat(v147 as u32));
								v151 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v148), 1);
								v152 = cat_w(v151, R([vdupq_n_u32(0); 2]));
								v155 = v152;
								break 'b15;
							} else {
								v155 = splat64(0u64 as u64);
								break 'b15;
							}
						}
						'b24: {
							v156 = add_r(v48, splat(680u32 as u32));
							v157 = 4u32.wrapping_mul(v130);
							v158 = add_r(v156, splat(v157 as u32));
							v161 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v158), 1);
							v162 = cat_w(v161, R([vdupq_n_u32(0); 2]));
							v164 = lt64(splat64(0u64 as u64), v155);
							v165 = and_r(v141, v164);
							v166 = any(&v165);
							if v166 {
								v169 = add64(v131, add64(v155, v162));
								v171 = lt64(v169, v131);
								v172 = bic_r(v165, v171);
								v174 = bsl_w(v165, bsl_w(v172, v169, splat64(18446744073709551615u64 as u64)), v131);
								v175 = add_r(v132, splat(16u32 as u32));
								v178 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v175), 1);
								v180 = sx64(v178);
								v181 = add_r(v132, splat(20u32 as u32));
								v184 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v181), 1);
								v186 = sx64(v184);
								(v202, v203, v204) = (v165, 0u32, splat(4294967295u32 as u32));
								'l23: loop {
									'b36: {
										v205 = any(&v202);
										if v205 {
											v214 = clt_r(splat(v203 as u32), v115);
											v217 = and_r(v214, ceq_r(v204, splat(4294967295u32 as u32)));
											v218 = and_r(v202, v217);
											v219 = any(&v218);
											if v219 {
												'b46: {
													v222 = { let c0: R<2> = splat(v203 as u32); ie97a88538db2f705(cx, fp.wrapping_add(17920), v218[0], v218[1], a0[0], a0[1], a0[2], a0[3], v111[0], v111[1], v111[2], v111[3], v113[0], v113[1], v113[2], v113[3], c0[0], c0[1]) };
													v223 = add64(a0, splat64(180u64 as u64));
													v224 = lda_u32(v223, v218);
													v225 = { let c0: R<2> = splat(2u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(25600), v218[0], v218[1], a0[0], a0[1], a0[2], a0[3], v224[0], v224[1], v222[0], v222[1], c0[0], c0[1]) };
													v226 = eq64(v225, v180);
													v227 = v226;
													v228 = and_r(v218, v227);
													v229 = any(&v228);
													if v229 {
														v232 = lda_u32(v223, v228);
														v233 = { let c0: R<2> = splat(3u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(25600), v228[0], v228[1], a0[0], a0[1], a0[2], a0[3], v232[0], v232[1], v222[0], v222[1], c0[0], c0[1]) };
														v235 = bsl_r(v228, eq64(v233, v186), v226);
														v238 = v235;
														break 'b46;
													} else {
														v238 = v226;
														break 'b46;
													}
												}
												v239 = v238;
												v240 = and_r(v218, v239);
												v241 = bsl_r(v240, splat(v203 as u32), v204);
												v242 = bic_r(v218, v88);
												v243 = any(&v242);
												if v243 {
													v245 = v203.wrapping_add(1u32);
													(v202, v203, v204) = (v242, v245, v241);
													continue 'l23;
												} else {
													v207 = v241;
													break 'b36;
												}
											} else {
												v207 = v204;
												break 'b36;
											}
										} else {
											v207 = v204;
											break 'b36;
										}
									}
									v208 = bic_r(v165, v88);
									v210 = cne_r(v207, splat(4294967295u32 as u32));
									v211 = and_r(v208, v210);
									v212 = any(&v211);
									if v212 {
										'b54: {
											v248 = add_r(v48, splat(936u32 as u32));
											v250 = add_r(v248, mul_r(splat(8u32 as u32), v207));
											v252 = add64(splat64(a3 as u64), cat_w(v250, R([vdupq_n_u32(0); 2])));
											v253 = v130.wrapping_add(1u32);
											if ((v253 < 64u32)) {
												v257 = 4u32.wrapping_mul(v253);
												v258 = add_r(v116, splat(v257 as u32));
												v261 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v211, v258), 1);
												v262 = cat_w(v261, R([vdupq_n_u32(0); 2]));
												v265 = v262;
												break 'b54;
											} else {
												v265 = splat64(0u64 as u64);
												break 'b54;
											}
										}
										v266 = i07c44e30126233ed(cx, fp.wrapping_add(17920), v211[0], v211[1], v265[0], v265[1], v265[2], v265[3], 65536u64);
										{ let i = words2(v250); stj_u64(v211, bsl_w(v211, { let w0 = l64(v266); let w1 = l64(v155); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v269 = add_r(v48, splat(1448u32 as u32));
										v271 = add_r(v269, mul_r(splat(4u32 as u32), v207));
										v273 = add64(splat64(a3 as u64), cat_w(v271, R([vdupq_n_u32(0); 2])));
										v274 = add_r(v132, splat(28u32 as u32));
										v277 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v211, v274), 1);
										{ let i = words2(v271); stj_u32(v211, v277, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v189 = v174;
										break 'b24;
									} else {
										v189 = v174;
										break 'b24;
									}
								}
							} else {
								v189 = v131;
								break 'b24;
							}
						}
						v190 = add_r(v132, splat(8u32 as u32));
						v193 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v141, v190), 1);
						v198 = bsl_r(v141, add_r(v132, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v193)))), v132);
						v199 = bic_r(v141, v88);
						v200 = any(&v199);
						if v200 {
							v280 = v130.wrapping_add(1u32);
							(v129, v130, v131, v132) = (v199, v280, v189, v198);
							continue 'l6;
						} else {
							v135 = v189;
							break 'b11;
						}
					} else {
						v135 = v131;
						break 'b11;
					}
				} else {
					v135 = v131;
					break 'b11;
				}
			}
			(v283, v284) = (v89, 0u32);
			'l14: loop {
				'b22: {
					v285 = any(&v283);
					if v285 {
						v292 = clt_r(splat(v284 as u32), add_r(v75, splat(1u32 as u32)));
						v295 = and_r(v292, splat(if ((v284 < 64u32)) { u32::MAX } else { 0 }));
						v296 = and_r(v283, v295);
						v297 = any(&v296);
						if v297 {
							v300 = 4u32.wrapping_mul(v284);
							v301 = add_r(v116, splat(v300 as u32));
							{ let i = words2(v301); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v306 = add_r(add_r(v48, splat(680u32 as u32)), splat(v300 as u32));
							{ let i = words2(v306); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v310 = bic_r(v296, v88);
							v311 = any(&v310);
							if v311 {
								v314 = v284.wrapping_add(1u32);
								(v283, v284) = (v310, v314);
								continue 'l14;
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
				'b33: {
					v287 = v122;
					v288 = and_r(v89, v287);
					v289 = any(&v288);
					if v289 {
						v317 = add_r(v48, splat(420u32 as u32));
						stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v317, 1, v288, v126);
						v321 = add_r(v48, splat(408u32 as u32));
						stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v321, 1, v288, v135);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b45: {
					v327 = add_r(v48, splat(16u32 as u32));
					v330 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v327), 1);
					v332 = ceq_r(v330, splat(0u32 as u32));
					v333 = and_r(v89, v332);
					v334 = bic_r(v89, v332);
					v335 = any(&v333);
					if v335 {
						'b49: {
							v338 = cne_r(v63, splat(4294967295u32 as u32));
							v339 = and_r(v333, v338);
							v340 = any(&v339);
							if v340 {
								v346 = fla((fp as u64).wrapping_add(15360), 4);
								v569 = (fp as u64).wrapping_add(15360);
								v347 = fla((fp as u64).wrapping_add(15616), 4);
								v570 = (fp as u64).wrapping_add(15616);
								v348 = i91645266fbc77311(cx, fp.wrapping_add(17920), v339[0], v339[1], a0[0], a0[1], a0[2], a0[3], v92[0], v92[1], v92[2], v92[3], v63[0], v63[1], v569, v570);
								v349 = cne_r(v348, splat(4294967295u32 as u32));
								v350 = v349;
								v351 = and_r(v339, v350);
								v352 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v354 = and_r(v349, cne_r(v352, splat(4294967295u32 as u32)));
								v355 = v354;
								v356 = and_r(v339, v355);
								v357 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v358 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v361 = bsl_r(v339, and_r(v354, cne_r(v357, v358)), splat(if false { u32::MAX } else { 0 }));
								v364 = v361;
								break 'b49;
							} else {
								v364 = splat(if false { u32::MAX } else { 0 });
								break 'b49;
							}
						}
						v365 = fla((fp as u64).wrapping_add(15360), 4);
						{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v333, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						(v368, v369) = (v333, v364);
						'l55: loop {
							'b66: {
								v370 = any(&v368);
								if v370 {
									v378 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v379 = clt_r(v378, v115);
									v382 = and_r(v379, ceq_r(v369, R([vdupq_n_u32(0); 2])));
									v383 = and_r(v368, v382);
									v384 = any(&v383);
									if v384 {
										'b74: {
											v387 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v388 = cne_r(v387, v63);
											v389 = v388;
											v390 = and_r(v383, v389);
											v391 = any(&v390);
											if v391 {
												v394 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v395 = icd1aace546419018(cx, fp.wrapping_add(17920), v390[0], v390[1], a0[0], a0[1], a0[2], a0[3], v92[0], v92[1], v92[2], v92[3], v394[0], v394[1]);
												v396 = bsl_r(v390, v395, v388);
												v399 = v396;
												break 'b74;
											} else {
												v399 = v388;
												break 'b74;
											}
										}
										'b86: {
											v400 = v399;
											v401 = and_r(v383, v400);
											v402 = any(&v401);
											if v402 {
												v404 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v405 = (((fp as u64).wrapping_add(15360).wrapping_add(first(&v401) as u64 * 4)) as *const u32).read_unaligned();
												v406 = i76628b35d16e8d45(cx, fp.wrapping_add(17920), v401[0], v401[1], a0[0], a0[1], a0[2], a0[3], v92[0], v92[1], v92[2], v92[3], v405);
												v408 = bsl_r(v401, lt64(splat64(0u64 as u64), v406), v399);
												v411 = v408;
												break 'b86;
											} else {
												v411 = v399;
												break 'b86;
											}
										}
										v412 = bsl_r(v383, v411, v369);
										v413 = bic_r(v383, v88);
										v414 = any(&v413);
										if v414 {
											v416 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											{ let v = add_r(v416, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v413, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											(v368, v369) = (v413, v412);
											continue 'l55;
										} else {
											v372 = v412;
											break 'b66;
										}
									} else {
										v372 = v369;
										break 'b66;
									}
								} else {
									v372 = v369;
									break 'b66;
								}
							}
							v373 = bic_r(v333, v88);
							v374 = v372;
							v375 = and_r(v373, v374);
							v376 = bsl_r(v375, splat(1u32 as u32), splat(0u32 as u32));
							v343 = v376;
							break 'b45;
						}
					} else {
						v343 = splat(0u32 as u32);
						break 'b45;
					}
				}
				'b58: {
					v344 = any(&v334);
					if v344 {
						v422 = cne_r(v330, splat(4u32 as u32));
						v423 = and_r(v334, v422);
						v424 = any(&v423);
						if v424 {
							v429 = add_r(v48, splat(408u32 as u32));
							v432 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v423, v429), 1);
							v433 = add_r(v48, splat(0u32 as u32));
							v436 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v423, v433), 1);
							v437 = v436;
							v438 = add_r(v48, splat(420u32 as u32));
							v441 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v423, v438), 1);
							v442 = cat_w(v441, R([vdupq_n_u32(0); 2]));
							v443 = v437;
							v445 = lt64(splat64(1u64 as u64), v442);
							v446 = bic_r(v423, v445);
							v448 = { let c0: R<4> = bsl_w(v446, splat64(1u64 as u64), v442); i4ff0ee04162d288b(cx, fp.wrapping_add(17920), v423[0], v423[1], v443[0], v443[1], v443[2], v443[3], c0[0], c0[1], c0[2], c0[3]) };
							v450 = lt64(splat64(1u64 as u64), v432);
							v451 = bic_r(v423, v450);
							v452 = bsl_w(v451, splat64(1u64 as u64), v432);
							(v455, v456, v457, v458) = (v423, 0u32, v452, splat(if false { u32::MAX } else { 0 }));
							'l61: loop {
								'b73: {
									v459 = any(&v455);
									if v459 {
										v467 = clt_r(splat(v456 as u32), v115);
										v468 = and_r(v455, v467);
										v469 = any(&v468);
										if v469 {
											'b83: {
												v472 = { let c0: R<2> = splat(v456 as u32); icd1aace546419018(cx, fp.wrapping_add(17920), v468[0], v468[1], a0[0], a0[1], a0[2], a0[3], v92[0], v92[1], v92[2], v92[3], c0[0], c0[1]) };
												v474 = ceq_r(v472, R([vdupq_n_u32(0); 2]));
												v475 = and_r(v468, v474);
												v476 = bic_r(v468, v475);
												v477 = bic_r(v476, v88);
												v478 = any(&v477);
												if v478 {
													'b87: {
														v481 = add_r(v48, splat(152u32 as u32));
														v482 = 4u32.wrapping_mul(v456);
														v483 = add_r(v481, splat(v482 as u32));
														v486 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v477, v483), 1);
														v487 = cat_w(v486, R([vdupq_n_u32(0); 2]));
														v488 = i76628b35d16e8d45(cx, fp.wrapping_add(17920), v477[0], v477[1], a0[0], a0[1], a0[2], a0[3], v92[0], v92[1], v92[2], v92[3], v456);
														v489 = lt64(splat64(0u64 as u64), v487);
														v492 = and_r(v489, lt64(v487, v488));
														v493 = and_r(v477, v492);
														v494 = any(&v493);
														if v494 {
															v502 = i4ff0ee04162d288b(cx, fp.wrapping_add(17920), v493[0], v493[1], v457[0], v457[1], v457[2], v457[3], v488[0], v488[1], v488[2], v488[3]);
															v504 = bsl_w(v493, bsl_w(v493, { let w0 = l64(v502); let w1 = l64(v487); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), v457);
															v507 = v504;
															break 'b87;
														} else {
															v507 = v457;
															break 'b87;
														}
													}
													v508 = eq64(v432, splat64(0u64 as u64));
													v509 = v508;
													v510 = and_r(v477, v509);
													v512 = add_r(add_r(v48, splat(88u32 as u32)), splat(v456 as u32));
													v515 = ld_u8(base_on(&v510, 0u64.wrapping_add((a3 as u64))), ix_on(v510, v512), 1);
													v518 = and_r(v508, cne_r(v515, splat(0u32 as u32)));
													v519 = v518;
													v520 = and_r(v477, v519);
													v522 = lt64(splat64(1u64 as u64), v487);
													v523 = bic_r(v520, v522);
													v528 = and_r(v518, ge64(v488, mul64(splat64(2u64 as u64), bsl_w(v523, splat64(1u64 as u64), v487))));
													v529 = and_r(v477, v528);
													v530 = bsl_r(v529, splat(if true { u32::MAX } else { 0 }), v458);
													(v497, v498) = (v507, v530);
													break 'b83;
												} else {
													(v497, v498) = (v457, v458);
													break 'b83;
												}
											}
											v499 = bic_r(v468, v88);
											v500 = any(&v499);
											if v500 {
												v532 = v456.wrapping_add(1u32);
												(v455, v456, v457, v458) = (v499, v532, v497, v498);
												continue 'l61;
											} else {
												(v461, v462) = (v497, v498);
												break 'b73;
											}
										} else {
											(v461, v462) = (v457, v458);
											break 'b73;
										}
									} else {
										(v461, v462) = (v457, v458);
										break 'b73;
									}
								}
								v463 = bic_r(v423, v88);
								v464 = any(&v463);
								if v464 {
									'b92: {
										v535 = and_r(v463, v287);
										v536 = any(&v535);
										if v536 {
											'b95: {
												v539 = lt64(v448, splat64(250u64 as u64));
												v541 = and_r(v539, ge64(v432, splat64(250u64 as u64)));
												v542 = v541;
												v543 = bic_r(v535, v542);
												v544 = any(&v543);
												if v544 {
													v558 = ie234a8addc60a727(cx, fp.wrapping_add(17920), v543[0], v543[1], 8u64, v448[0], v448[1], v448[2], v448[3]);
													v560 = bsl_r(v543, lt64(v558, v432), v541);
													v563 = v560;
													break 'b95;
												} else {
													v563 = v541;
													break 'b95;
												}
											}
											v564 = bsl_r(v535, v563, v122);
											v547 = v564;
											break 'b92;
										} else {
											v547 = v122;
											break 'b92;
										}
									}
									v548 = v547;
									v549 = and_r(v463, v548);
									v550 = bic_r(v463, v548);
									v551 = bsl_r(v549, splat(2u32 as u32), v343);
									v554 = orr_r(ge64(v461, splat64(250u64 as u64)), v462);
									v555 = and_r(v550, v554);
									v556 = bsl_r(v555, splat(1u32 as u32), v551);
									v427 = v556;
									break 'b58;
								} else {
									v427 = v343;
									break 'b58;
								}
							}
						} else {
							v427 = v343;
							break 'b58;
						}
					} else {
						v427 = v343;
						break 'b58;
					}
				}
				if v90 {
					{ let i = words2(v56); stj_u32(v89, v427, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `merge_header`'s chunk of every lane.
pub(super) unsafe fn iac0ed429a076d15b(cx: Cx) {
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
	i4d9b18fc3919374d(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe extern "C" fn iac3b5f1e787af695(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	v3 = k;
	v13 = i05f56ea94553912a(cx, fp.wrapping_add(2048), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 3u32);
	v15 = { let c0: R<2> = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))); r += 1; } R(_o) }); i670813c80ae001a7(cx, fp.wrapping_add(2048), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 4u32, c0[0], c0[1]) };
	v20 = { let c0: R<2> = mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v13); idb86b833c9d4c261(cx, fp.wrapping_add(4096), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], v15[0], v15[1], c0[0], c0[1], 8u32) };
	v22 = cge_r(v13, splat(8u32 as u32));
	v23 = bic_r(v3, v22);
	v24 = (!0u64);
	return and_r(v20, bsl_w(v23, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v13, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v24 as u64)));
}

/// `wave_retract_header_inner`, called.
pub(super) unsafe extern "C" fn iac3cf29765c5d88a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v10: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v120: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v136: u32;
	let mut v144: u32;
	let mut v139: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v157: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v185: u32;
	let mut v189: u32;
	let mut v171: u32;
	let mut v197: u32;
	let mut v192: u32;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v210: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u64;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v238: u32;
	let mut v242: u32;
	let mut v224: u32;
	let mut v250: u32;
	let mut v245: u32;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v272: u64;
	let mut v285: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: u32;
	let mut v295: u32;
	let mut v277: u32;
	let mut v303: u32;
	let mut v298: u32;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v310: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v325: u64;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v348: u32;
	let mut v330: u32;
	let mut v356: u32;
	let mut v351: u32;
	let mut v358: u32;
	let mut v359: u64;
	let mut v360: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v369: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v378: u64;
	let mut v391: u64;
	let mut v392: u32;
	let mut v393: u64;
	let mut v395: u32;
	let mut v397: u32;
	let mut v401: u32;
	let mut v383: u32;
	let mut v409: u32;
	let mut v404: u32;
	let mut v411: u32;
	let mut v412: u64;
	let mut v413: u32;
	let mut v416: u64;
	let mut v417: u32;
	let mut v418: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v431: u64;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: u64;
	let mut v448: u32;
	let mut v450: u32;
	let mut v454: u32;
	let mut v436: u32;
	let mut v462: u32;
	let mut v457: u32;
	let mut v464: u32;
	let mut v465: u64;
	let mut v466: u32;
	let mut v469: u64;
	let mut v470: u32;
	let mut v471: u64;
	let mut v475: u32;
	let mut v478: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v484: u64;
	let mut v497: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v501: u32;
	let mut v503: u32;
	let mut v507: u32;
	let mut v489: u32;
	let mut v510: u32;
	let mut v512: u32;
	let mut v513: u64;
	let mut v514: u32;
	let mut v517: u64;
	let mut v518: u32;
	let mut v519: u64;
	let mut v523: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v532: u64;
	let mut v537: u32;
	v10 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(37888);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20992), v10[0], v10[1], v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v10) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v72 = (((v64.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v73 = i21caf6f2fed31640(cx, fp.wrapping_add(20992), v10[0], v10[1], a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20992), v10[0], v10[1], v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v62) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v10, v114);
			v116 = bic_r(v10, v115);
			v117 = any(&v116);
			if v117 {
				'b14: {
					v119 = v84.wrapping_add(16u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v120.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v126 = v81.wrapping_add(0u64);
							v127 = (((v126 as u64)) as *const u32).read_unaligned();
							v128 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v127);
							v130 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v132 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v136 = v130.wrapping_add(128u32.wrapping_mul(v132.wrapping_mul(8u32).wrapping_add(0u32)));
							if v117 {
								v144 = 0u32;
								'l15: loop {
									v146 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v147 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v146);
									v148 = 4u32.wrapping_mul(v144);
									v151 = v147.wrapping_add(((344u32.wrapping_add(v148) as u64)));
									v152 = (((v126 as u64)) as *const u32).read_unaligned();
									v153 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v152);
									v157 = (((v153.wrapping_add(((v136.wrapping_add(v148) as u64))) as u64)) as *const u32).read_unaligned();
									(((v151 as u64)) as *mut u32).write_unaligned(v157);
									if v117 {
										v171 = v144.wrapping_add(1u32);
										if v117 {
											if ((v171 < 32u32)) {
												v144 = v171;
												continue 'l15;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						}
						v160 = v81.wrapping_add(8u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v161);
						v163 = (((v160 as u64)) as *const u32).read_unaligned();
						v164 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v163);
						v166 = (((v164.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v162, v166);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v139 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v139.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v179 = v81.wrapping_add(0u64);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							v181 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v180);
							v183 = (((v181.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v185 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v189 = v183.wrapping_add(128u32.wrapping_mul(v185.wrapping_mul(8u32).wrapping_add(1u32)));
							if v117 {
								v197 = 0u32;
								'l26: loop {
									v199 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v200 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v199);
									v201 = 4u32.wrapping_mul(v197);
									v204 = v200.wrapping_add(((344u32.wrapping_add(v201) as u64)));
									v205 = (((v179 as u64)) as *const u32).read_unaligned();
									v206 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v205);
									v210 = (((v206.wrapping_add(((v189.wrapping_add(v201) as u64))) as u64)) as *const u32).read_unaligned();
									(((v204 as u64)) as *mut u32).write_unaligned(v210);
									if v117 {
										v224 = v197.wrapping_add(1u32);
										if v117 {
											if ((v224 < 32u32)) {
												v197 = v224;
												continue 'l26;
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								}
							} else {
								break 'b27;
							}
						}
						v213 = v81.wrapping_add(12u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v214);
						v216 = (((v213 as u64)) as *const u32).read_unaligned();
						v217 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v216);
						v219 = (((v217.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v215, v219);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v192 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v192.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v232 = v81.wrapping_add(0u64);
							v233 = (((v232 as u64)) as *const u32).read_unaligned();
							v234 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v233);
							v236 = (((v234.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v238 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v242 = v236.wrapping_add(128u32.wrapping_mul(v238.wrapping_mul(8u32).wrapping_add(2u32)));
							if v117 {
								v250 = 0u32;
								'l39: loop {
									v252 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v253 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v252);
									v254 = 4u32.wrapping_mul(v250);
									v257 = v253.wrapping_add(((344u32.wrapping_add(v254) as u64)));
									v258 = (((v232 as u64)) as *const u32).read_unaligned();
									v259 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v258);
									v263 = (((v259.wrapping_add(((v242.wrapping_add(v254) as u64))) as u64)) as *const u32).read_unaligned();
									(((v257 as u64)) as *mut u32).write_unaligned(v263);
									if v117 {
										v277 = v250.wrapping_add(1u32);
										if v117 {
											if ((v277 < 32u32)) {
												v250 = v277;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v266 = v81.wrapping_add(16u64);
						v267 = (((v266 as u64)) as *const u32).read_unaligned();
						v268 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v267);
						v269 = (((v266 as u64)) as *const u32).read_unaligned();
						v270 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v269);
						v272 = (((v270.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v268, v272);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v245 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v245.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v285 = v81.wrapping_add(0u64);
							v286 = (((v285 as u64)) as *const u32).read_unaligned();
							v287 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v286);
							v289 = (((v287.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v291 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v295 = v289.wrapping_add(128u32.wrapping_mul(v291.wrapping_mul(8u32).wrapping_add(3u32)));
							if v117 {
								v303 = 0u32;
								'l52: loop {
									v305 = (((v81.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v306 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v305);
									v307 = 4u32.wrapping_mul(v303);
									v310 = v306.wrapping_add(((344u32.wrapping_add(v307) as u64)));
									v311 = (((v285 as u64)) as *const u32).read_unaligned();
									v312 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v311);
									v316 = (((v312.wrapping_add(((v295.wrapping_add(v307) as u64))) as u64)) as *const u32).read_unaligned();
									(((v310 as u64)) as *mut u32).write_unaligned(v316);
									if v117 {
										v330 = v303.wrapping_add(1u32);
										if v117 {
											if ((v330 < 32u32)) {
												v303 = v330;
												continue 'l52;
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
							} else {
								break 'b53;
							}
						}
						v319 = v81.wrapping_add(20u64);
						v320 = (((v319 as u64)) as *const u32).read_unaligned();
						v321 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v320);
						v322 = (((v319 as u64)) as *const u32).read_unaligned();
						v323 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v322);
						v325 = (((v323.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v321, v325);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v298 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v298.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v338 = v81.wrapping_add(0u64);
							v339 = (((v338 as u64)) as *const u32).read_unaligned();
							v340 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v339);
							v342 = (((v340.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v344 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v348 = v342.wrapping_add(128u32.wrapping_mul(v344.wrapping_mul(8u32).wrapping_add(4u32)));
							if v117 {
								v356 = 0u32;
								'l65: loop {
									v358 = (((v81.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v359 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v358);
									v360 = 4u32.wrapping_mul(v356);
									v363 = v359.wrapping_add(((344u32.wrapping_add(v360) as u64)));
									v364 = (((v338 as u64)) as *const u32).read_unaligned();
									v365 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v364);
									v369 = (((v365.wrapping_add(((v348.wrapping_add(v360) as u64))) as u64)) as *const u32).read_unaligned();
									(((v363 as u64)) as *mut u32).write_unaligned(v369);
									if v117 {
										v383 = v356.wrapping_add(1u32);
										if v117 {
											if ((v383 < 32u32)) {
												v356 = v383;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v372 = v81.wrapping_add(24u64);
						v373 = (((v372 as u64)) as *const u32).read_unaligned();
						v374 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v373);
						v375 = (((v372 as u64)) as *const u32).read_unaligned();
						v376 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v375);
						v378 = (((v376.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v374, v378);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v351 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v351.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v391 = v81.wrapping_add(0u64);
							v392 = (((v391 as u64)) as *const u32).read_unaligned();
							v393 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v392);
							v395 = (((v393.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v397 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v401 = v395.wrapping_add(128u32.wrapping_mul(v397.wrapping_mul(8u32).wrapping_add(5u32)));
							if v117 {
								v409 = 0u32;
								'l78: loop {
									v411 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v412 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v411);
									v413 = 4u32.wrapping_mul(v409);
									v416 = v412.wrapping_add(((344u32.wrapping_add(v413) as u64)));
									v417 = (((v391 as u64)) as *const u32).read_unaligned();
									v418 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v417);
									v422 = (((v418.wrapping_add(((v401.wrapping_add(v413) as u64))) as u64)) as *const u32).read_unaligned();
									(((v416 as u64)) as *mut u32).write_unaligned(v422);
									if v117 {
										v436 = v409.wrapping_add(1u32);
										if v117 {
											if ((v436 < 32u32)) {
												v409 = v436;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v425 = v81.wrapping_add(28u64);
						v426 = (((v425 as u64)) as *const u32).read_unaligned();
						v427 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v426);
						v428 = (((v425 as u64)) as *const u32).read_unaligned();
						v429 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v428);
						v431 = (((v429.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v427, v431);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v404 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v404.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v444 = v81.wrapping_add(0u64);
							v445 = (((v444 as u64)) as *const u32).read_unaligned();
							v446 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v445);
							v448 = (((v446.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v450 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v454 = v448.wrapping_add(128u32.wrapping_mul(v450.wrapping_mul(8u32).wrapping_add(6u32)));
							if v117 {
								v462 = 0u32;
								'l91: loop {
									v464 = (((v81.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v465 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v464);
									v466 = 4u32.wrapping_mul(v462);
									v469 = v465.wrapping_add(((344u32.wrapping_add(v466) as u64)));
									v470 = (((v444 as u64)) as *const u32).read_unaligned();
									v471 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v470);
									v475 = (((v471.wrapping_add(((v454.wrapping_add(v466) as u64))) as u64)) as *const u32).read_unaligned();
									(((v469 as u64)) as *mut u32).write_unaligned(v475);
									if v117 {
										v489 = v462.wrapping_add(1u32);
										if v117 {
											if ((v489 < 32u32)) {
												v462 = v489;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v478 = v81.wrapping_add(32u64);
						v479 = (((v478 as u64)) as *const u32).read_unaligned();
						v480 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v479);
						v481 = (((v478 as u64)) as *const u32).read_unaligned();
						v482 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v481);
						v484 = (((v482.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v480, v484);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v457 = (((v119 as u64)) as *const u32).read_unaligned();
				if ((((v457.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v497 = v81.wrapping_add(0u64);
						v498 = (((v497 as u64)) as *const u32).read_unaligned();
						v499 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v498);
						v501 = (((v499.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v503 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v507 = v501.wrapping_add(128u32.wrapping_mul(v503.wrapping_mul(8u32).wrapping_add(7u32)));
						if v117 {
							v510 = 0u32;
							'l103: loop {
								v512 = (((v81.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v513 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v512);
								v514 = 4u32.wrapping_mul(v510);
								v517 = v513.wrapping_add(((344u32.wrapping_add(v514) as u64)));
								v518 = (((v497 as u64)) as *const u32).read_unaligned();
								v519 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v518);
								v523 = (((v519.wrapping_add(((v507.wrapping_add(v514) as u64))) as u64)) as *const u32).read_unaligned();
								(((v517 as u64)) as *mut u32).write_unaligned(v523);
								if v117 {
									v537 = v510.wrapping_add(1u32);
									if v117 {
										if ((v537 < 32u32)) {
											v510 = v537;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v526 = v81.wrapping_add(36u64);
					v527 = (((v526 as u64)) as *const u32).read_unaligned();
					v528 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v527);
					v529 = (((v526 as u64)) as *const u32).read_unaligned();
					v530 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v529);
					v532 = (((v530.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v528, v532);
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


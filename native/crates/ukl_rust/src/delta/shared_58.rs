//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `drop_parts_header_inner`, called.
pub(super) unsafe fn i9d98e48bc559b240(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 37376);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(8u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id7434d327b2510db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_first_child`, called.
#[inline]
pub(super) unsafe fn i9da153bbf2fe2722(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v7 = iccf940a4f8ee7e46(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `k0_relation`, called.
pub(super) unsafe fn i9da2a3fe2516af49(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a3)[first(&v0)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = i5ebbc0328ebc01c0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
				v28 = ceq_r(v26, splat(4294967295u32 as u32));
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					sta_u32(a3, v29, a1);
					(v39, v40) = (v29, 3u32);
					break 'b6;
				} else {
					(v39, v40) = (v5, v9);
					break 'b6;
				}
			}
			v41 = bic_r(v0, v39);
			v42 = any(&v41);
			if v42 {
				v44 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v41, a0, v26);
				sta_u64(a2, v41, v44);
				v46 = bsl_r(v41, splat(4294967295u32 as u32), splat(v40 as u32));
				v34 = v46;
				break 'b5;
			} else {
				v34 = splat(v40 as u32);
				break 'b5;
			}
		} else {
			v32 = ic8842ceefb6a958a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, v14, v19);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `wv_xwalk`, called.
pub(super) unsafe fn i9da8c8eff281cd12(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v331: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v356: R<4>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	let mut v360: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v374: bool;
	let mut v434: R<4>;
	let mut v436: R<4>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v442: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v454: R<4>;
	let mut v455: R<2>;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<4>;
	let mut v472: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v389: R<4>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: u64;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v397: R<2>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: u64;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v204: R<4>;
	let mut v208: R<4>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v518: R<4>;
	let mut v522: R<4>;
	let mut v585: R<4>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v409: R<4>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v592: R<2>;
	let mut v595: R<2>;
	let mut v220: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v533: bool;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v431: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v603: bool;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v624: R<2>;
	let mut v673: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: bool;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v688: bool;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v695: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v643: R<2>;
	let mut v645: R<2>;
	let mut v648: R<2>;
	let mut v703: R<4>;
	let mut v704: u64;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v712: R<4>;
	let mut v716: R<4>;
	let mut v724: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v738: bool;
	let mut v730: R<2>;
	let mut v731: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v670: R<2>;
	let mut v750: R<4>;
	let mut v751: R<4>;
	let mut v752: u64;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v868: bool;
	let mut v760: R<4>;
	let mut v764: R<4>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: bool;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v768: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v775: bool;
	let mut v889: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v780: R<2>;
	let mut v781: R<4>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v902: R<2>;
	let mut v798: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: bool;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: bool;
	let mut v907: R<2>;
	let mut v909: R<2>;
	let mut v912: R<2>;
	let mut v809: R<4>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v813: R<2>;
	let mut v816: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v917: R<2>;
	let mut v919: R<2>;
	let mut v922: R<2>;
	let mut v821: R<2>;
	let mut v823: R<2>;
	let mut v826: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: bool;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v831: R<2>;
	let mut v833: R<2>;
	let mut v836: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v936: R<2>;
	let mut v937: bool;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v944: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v858: R<2>;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v31 = (l64(a0)[first(&v3)] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = (l64(a3)[first(&v3)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			v42 = add64(a0, splat64(184u64 as u64));
			v43 = lda_u64(v42, v3);
			v44 = add64(a0, splat64(176u64 as u64));
			v45 = lda_u64(v44, v3);
			v49 = lda_u32(add64(v45, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v50 = ife10b38941e68c64(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v43, v49);
			v52 = ceq_r(v50, splat(4294967295u32 as u32));
			v53 = and_r(v3, v52);
			v54 = bic_r(v3, v53);
			v55 = any(&v54);
			if v55 {
				'b10: {
					v61 = lda_u64(v44, v54);
					v63 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v65 = lda_u32(add64(v61, v63), v54);
					v69 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v70 = and_r(v54, v69);
					v71 = any(&v70);
					if v71 {
						'b13: {
							v74 = lda_u64(v44, v70);
							v76 = lda_u32(add64(v74, v63), v70);
							v78 = and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v79 = add64(a0, splat64(192u64 as u64));
							v80 = lda_u64(v79, v70);
							v81 = lda_u64(v79, v70);
							v82 = add64(a0, splat64(200u64 as u64));
							v83 = lda_u32(v82, v70);
							v85 = lda_u32(add64(v81, splat64(324u64 as u64)), v70);
							v92 = lda_u32(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
							v94 = ib78626ddcbee4117(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v70, a0, v50, v78, v92);
							v95 = lda_u64(v42, v70);
							v96 = add64(a0, splat64(208u64 as u64));
							v97 = ide3fa496e19242bc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v70, v95, v96, v50);
							v99 = ceq_r(v94, splat(4294967295u32 as u32));
							v100 = and_r(v70, v99);
							v101 = any(&v100);
							if v101 {
								'b16: {
									v111 = cne_r(v97, splat(4294967295u32 as u32));
									v112 = and_r(v100, v111);
									v113 = bic_r(v100, v111);
									v114 = any(&v112);
									if v114 {
										v122 = i8e04ec399efe19f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
										v125 = v122;
										break 'b16;
									} else {
										v125 = splat(v14 as u32);
										break 'b16;
									}
								}
								v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
								v128 = orr_r(v53, v100);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v53, splat(0u32 as u32));
								break 'b13;
							}
						}
						v119 = bic_r(v70, v117);
						v120 = any(&v119);
						if v120 {
							v130 = lda_u64(v44, v119);
							v132 = lda_u32(add64(v130, v63), v119);
							v135 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v136 = lda_u64(v42, v119);
							v143 = lda_u32(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
							v146 = and_r(v135, ceq_r(v143, splat(4294967295u32 as u32)));
							v147 = and_r(v119, v146);
							v148 = bsl_r(v147, splat(0u32 as u32), v118);
							v149 = orr_r(v117, v147);
							v150 = bic_r(v119, v149);
							v151 = any(&v150);
							if v151 {
								'b31: {
									v154 = v135;
									v155 = and_r(v150, v154);
									v156 = bic_r(v150, v154);
									v157 = any(&v155);
									if v157 {
										v160 = i8752ad69ce110ddd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v155, a0, v143);
										v163 = v160;
										break 'b31;
									} else {
										v163 = splat(v14 as u32);
										break 'b31;
									}
								}
								'b43: {
									v164 = bsl_r(v156, splat(0u32 as u32), v163);
									v165 = lda_u64(v42, v150);
									v166 = ide3fa496e19242bc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, v165, v96, v50);
									v167 = lda_u64(v44, v150);
									v169 = lda_u32(add64(v167, v63), v150);
									v172 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v173 = v172;
									v174 = and_r(v150, v173);
									v175 = any(&v174);
									if v175 {
										v177 = lda_u64(v79, v174);
										v178 = lda_u64(v79, v174);
										v179 = lda_u32(v82, v174);
										v181 = lda_u32(add64(v178, splat64(324u64 as u64)), v174);
										v188 = lda_u32(add64(v177, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v181, v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v174);
										v191 = bsl_r(v174, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v188.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v172);
										v194 = v191;
										break 'b43;
									} else {
										v194 = v172;
										break 'b43;
									}
								}
								'b56: {
									v195 = fla(cx.fp as u64 + 12288, 368);
									v196 = fla(cx.fp as u64 + 24064, 368);
									v197 = (l64(a0)[first(&v150)] as u64);
									v199 = eq64(a0, splat64(v197 as u64));
									v200 = bic_r(v150, v199);
									v201 = any(&v200);
									if v201 {
										ibf424f1bd5e5e7a3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, a0, a1, v50, v94);
										v204 = fla(cx.fp as u64 + 71680, 368);
										cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v150, 368);
										break 'b56;
									} else {
										ie76a72f4668cd0f0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, v197, a1, v50, v94);
										v208 = fla(cx.fp as u64 + 71680, 368);
										cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v150, 368);
										break 'b56;
									}
								}
								cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v150, 368);
								ied16c6fc4a84c810(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, a0, v195, v50, v166);
								v213 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, v195);
								(v215, v216, v217, v218, v219) = (v150, v213, v149, splat(0u32 as u32), v148);
								'l62: loop {
									'b77: {
										v220 = any(&v215);
										if v220 {
											v229 = cne_r(v216, splat(4294967295u32 as u32));
											v230 = and_r(v215, v229);
											v231 = any(&v230);
											if v231 {
												'b94: {
													v234 = and_r(v230, v154);
													v235 = any(&v234);
													if v235 {
														'b102: {
															v238 = cge_r(v216, v164);
															v239 = v238;
															v240 = bic_r(v234, v239);
															v241 = any(&v240);
															if v241 {
																v251 = icfeb273f2fca7594(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v240, a0, v143, v216);
																v253 = bsl_r(v240, ceq_r(v251, R([vdupq_n_u32(0); 2])), v238);
																v256 = v253;
																break 'b102;
															} else {
																v256 = v238;
																break 'b102;
															}
														}
														v257 = bsl_r(v234, v256, v135);
														v244 = v257;
														break 'b94;
													} else {
														v244 = v135;
														break 'b94;
													}
												}
												'b113: {
													v245 = v244;
													v246 = and_r(v230, v245);
													v247 = bic_r(v230, v246);
													v248 = bic_r(v247, v217);
													v249 = any(&v248);
													if v249 {
														v259 = i9c77b0ce3e836f2a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v248, a0, a1, v50, v94, v216);
														v261 = ceq_r(v259, R([vdupq_n_u32(0); 2]));
														v262 = and_r(v248, v261);
														v263 = orr_r(v246, v262);
														v264 = bic_r(v248, v263);
														v265 = bic_r(v264, v217);
														v266 = any(&v265);
														if v266 {
															'b129: {
																v275 = cne_r(v166, splat(4294967295u32 as u32));
																v276 = v275;
																v277 = and_r(v265, v276);
																v278 = any(&v277);
																if v278 {
																	v281 = lda_u64(v42, v277);
																	v282 = i4d08f6de89a138ea(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, a0, v281, v96, v50, v166, v94, v216, v194);
																	v284 = bsl_r(v277, ceq_r(v282, R([vdupq_n_u32(0); 2])), v275);
																	v287 = v284;
																	break 'b129;
																} else {
																	v287 = v275;
																	break 'b129;
																}
															}
															v288 = v287;
															v289 = and_r(v265, v288);
															v290 = orr_r(v263, v289);
															v291 = bic_r(v265, v290);
															v292 = bic_r(v291, v217);
															v293 = any(&v292);
															if v293 {
																v295 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v292, a0, a1, v216, splat((1i64 as i32) as u32), a3, a4, v218);
																v296 = bsl_r(v292, v295, v218);
																if a2 {
																	v299 = bsl_r(v292, v295, v219);
																	v300 = orr_r(v217, v292);
																	(v269, v270, v271) = (v300, v296, v299);
																	break 'b113;
																} else {
																	(v269, v270, v271) = (v217, v296, v219);
																	break 'b113;
																}
															} else {
																(v269, v270, v271) = (v217, v218, v219);
																break 'b113;
															}
														} else {
															(v269, v270, v271) = (v217, v218, v219);
															break 'b113;
														}
													} else {
														(v269, v270, v271) = (v217, v218, v219);
														break 'b113;
													}
												}
												v272 = bic_r(v230, v269);
												v273 = any(&v272);
												if v273 {
													v303 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v272, v195);
													v304 = bsl_r(v272, v303, v216);
													(v215, v216, v217, v218, v219) = (v272, v304, v269, v270, v271);
													continue 'l62;
												} else {
													(v222, v223, v224) = (v269, v270, v271);
													break 'b77;
												}
											} else {
												(v222, v223, v224) = (v217, v218, v219);
												break 'b77;
											}
										} else {
											(v222, v223, v224) = (v217, v218, v219);
											break 'b77;
										}
									}
									v225 = bic_r(v150, v222);
									v226 = any(&v225);
									if v226 {
										'b105: {
											v308 = cne_r(v166, splat(4294967295u32 as u32));
											v309 = and_r(v225, v308);
											v310 = bic_r(v225, v308);
											v311 = any(&v309);
											if v311 {
												v314 = i8e04ec399efe19f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v309, a0, a1, v166, a2, a3, a4, v223);
												v317 = v314;
												break 'b105;
											} else {
												v317 = splat(v14 as u32);
												break 'b105;
											}
										}
										v319 = bsl_r(v225, bsl_r(v310, v223, v317), v224);
										v320 = orr_r(v222, v225);
										(v104, v105, v106) = (v320, v319, v223);
										break 'b10;
									} else {
										(v104, v105, v106) = (v222, v224, v223);
										break 'b10;
									}
								}
							} else {
								(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v104, v105, v106) = (v53, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v107 = bic_r(v54, v104);
				v108 = any(&v107);
				if v108 {
					'b25: {
						v322 = lda_u64(v42, v107);
						v323 = add64(a0, splat64(208u64 as u64));
						v324 = ia1fba282ddb0c832(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v322, v323, v50);
						v326 = cne_r(v324, splat(4294967295u32 as u32));
						v327 = and_r(v107, v326);
						v328 = any(&v327);
						if v328 {
							v331 = fla(cx.fp as u64 + 36864, 48);
							cpy(at((cx.fp as u64 + 36864), iota(0), 48), l64(v323), &v327, 48);
							v333 = fla(cx.fp as u64 + 36872, 48);
							v334 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
							v339 = lda_u32(add64(v334, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v324)), R([vdupq_n_u32(0); 2]))), v327);
							v340 = i09fcc11a5b441ed2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v327, v323, v324);
							v342 = cge_r(v339, v340);
							v343 = and_r(v327, v342);
							v344 = bsl_r(v343, splat(0u32 as u32), v105);
							v345 = orr_r(v104, v343);
							v346 = bic_r(v327, v345);
							v347 = any(&v346);
							if v347 {
								v356 = fla(cx.fp as u64 + 42496, 48);
								cpy(at((cx.fp as u64 + 42496), iota(0), 48), l64(v323), &v346, 48);
								v358 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
								v359 = fla(cx.fp as u64 + 42520, 48);
								v360 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
								v365 = lda_u32(add64(v358, mul64(cat_w(add_r(v360, v324), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v346);
								v366 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v346, a0, v365);
								(v369, v370, v371, v372, v373) = (v346, v339, v345, v106, v344);
								'l28: loop {
									'b40: {
										v374 = any(&v369);
										if v374 {
											v384 = clt_r(v370, v340);
											v385 = and_r(v369, v384);
											v386 = any(&v385);
											if v386 {
												'b51: {
													v389 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v385, a0);
													v391 = ne64(v389, splat64(0u64 as u64));
													v392 = and_r(v385, v391);
													v393 = any(&v392);
													if v393 {
														{ let a = l64(add64(v389, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v392); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b51;
													} else {
														break 'b51;
													}
												}
												'b65: {
													v400 = i9beb5854b8bce912(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v385, a0, a1, v366, v370);
													v402 = ceq_r(v400, R([vdupq_n_u32(0); 2]));
													v403 = and_r(v385, v402);
													v404 = bic_r(v385, v403);
													v405 = bic_r(v404, v371);
													v406 = any(&v405);
													if v406 {
														v409 = lda_u64(add64(v366, splat64(600u64 as u64)), v405);
														v415 = lda_u32(add64(v366, add64(v409, cat_w(mul_r(splat(4u32 as u32), v370), R([vdupq_n_u32(0); 2])))), v405);
														v416 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v405, a0, a1, v370, v415, a3, a4, v372);
														v417 = bsl_r(v405, v416, v372);
														if a2 {
															v426 = bsl_r(v405, v416, v373);
															v427 = orr_r(v371, v405);
															(v420, v421, v422) = (v427, v417, v426);
															break 'b65;
														} else {
															(v420, v421, v422) = (v371, v417, v373);
															break 'b65;
														}
													} else {
														(v420, v421, v422) = (v371, v372, v373);
														break 'b65;
													}
												}
												v423 = bic_r(v385, v420);
												v424 = any(&v423);
												if v424 {
													v431 = bsl_r(v423, add_r(v370, splat(1u32 as u32)), v370);
													(v369, v370, v371, v372, v373) = (v423, v431, v420, v421, v422);
													continue 'l28;
												} else {
													(v376, v377, v378) = (v420, v421, v422);
													break 'b40;
												}
											} else {
												(v376, v377, v378) = (v371, v372, v373);
												break 'b40;
											}
										} else {
											(v376, v377, v378) = (v371, v372, v373);
											break 'b40;
										}
									}
									v379 = bic_r(v346, v376);
									v380 = bsl_r(v379, v377, v378);
									v381 = orr_r(v376, v379);
									(v350, v351, v352) = (v381, v380, v377);
									break 'b25;
								}
							} else {
								(v350, v351, v352) = (v345, v344, v106);
								break 'b25;
							}
						} else {
							(v350, v351, v352) = (v104, v105, v106);
							break 'b25;
						}
					}
					v353 = bic_r(v107, v350);
					v354 = any(&v353);
					if v354 {
						v434 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), l64(v323), &v353, 48);
						v436 = fla(cx.fp as u64 + 36896, 48);
						v437 = ld_u32(((cx.fp as u64 + 36896)) as *const u8, iota(0), 48);
						v438 = cle_r(v437, splat(1u32 as u32));
						v439 = v438;
						v440 = bic_r(v353, v439);
						v441 = fla(cx.fp as u64 + 36900, 48);
						v442 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 48);
						v446 = ceq_r(orr_r(v438, ceq_r(v442, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v447 = and_r(v353, v446);
						v448 = bsl_r(v447, splat(0u32 as u32), v351);
						v449 = orr_r(v350, v447);
						v450 = bic_r(v353, v449);
						v451 = any(&v450);
						if v451 {
							'b48: {
								v454 = lda_u64(v42, v450);
								v455 = mul_r(splat(8u32 as u32), v50);
								v461 = lda_u32(add64(v454, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v450);
								v462 = lda_u64(v42, v450);
								v468 = lda_u32(add64(v462, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v450);
								v469 = i8752ad69ce110ddd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, a0, v461);
								v470 = lda_u64(v44, v450);
								v472 = lda_u32(add64(v470, v63), v450);
								v476 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v472.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v477 = bic_r(v450, v476);
								v479 = bsl_r(v477, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v480 = i103b66d7976e3be4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, a0);
								v481 = v479;
								v482 = i5967fccdd1435f2c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, v323, v481, v480);
								v483 = sub_r(R([vdupq_n_u32(0); 2]), v481);
								v484 = i5967fccdd1435f2c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, v323, v483, v480);
								v486 = ceq_r(v468, splat(4294967295u32 as u32));
								v487 = and_r(v450, v486);
								v488 = any(&v487);
								if v488 {
									v491 = ceq_r(v461, splat(4294967295u32 as u32));
									v494 = orr_r(v491, ceq_r(v484, R([vdupq_n_u32(0); 2])));
									v495 = and_r(v487, v494);
									v496 = bsl_r(v495, splat(0u32 as u32), v448);
									v497 = orr_r(v449, v495);
									v498 = bic_r(v487, v497);
									v499 = any(&v498);
									if v499 {
										'b59: {
											v508 = fla(cx.fp as u64 + 12544, 368);
											v509 = fla(cx.fp as u64 + 24320, 368);
											v510 = (l64(a0)[first(&v498)] as u64);
											v512 = eq64(a0, splat64(v510 as u64));
											v513 = bic_r(v498, v512);
											v514 = any(&v513);
											if v514 {
												i16def05f881e01d2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v498, a0, v461);
												v518 = fla(cx.fp as u64 + 54784, 368);
												cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v498, 368);
												break 'b59;
											} else {
												i86a79ec3fb1deacf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v498, v510, v461);
												v522 = fla(cx.fp as u64 + 54784, 368);
												cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v498, 368);
												break 'b59;
											}
										}
										cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v498, 368);
										v526 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v498, v508);
										(v528, v529, v530, v531, v532) = (v498, v526, v497, v352, v496);
										'l66: loop {
											'b80: {
												v533 = any(&v528);
												if v533 {
													v543 = cne_r(v529, splat(4294967295u32 as u32));
													v544 = and_r(v528, v543);
													v545 = any(&v544);
													if v545 {
														'b97: {
															v548 = i9c77b0ce3e836f2a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v544, a0, a1, v50, v461, v529);
															v549 = ceq_r(v548, R([vdupq_n_u32(0); 2]));
															v550 = v549;
															v551 = bic_r(v544, v550);
															v552 = any(&v551);
															if v552 {
																v555 = ida2be56f33859411(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v551, a0, a1, v50, v529, (-1i64 as i32));
																v557 = bsl_r(v551, ceq_r(v555, R([vdupq_n_u32(0); 2])), v549);
																v560 = v557;
																break 'b97;
															} else {
																v560 = v549;
																break 'b97;
															}
														}
														'b116: {
															v561 = v560;
															v562 = and_r(v544, v561);
															v563 = bic_r(v544, v562);
															v564 = bic_r(v563, v530);
															v565 = any(&v564);
															if v565 {
																v567 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v564, a0, a1, v529, v483, a3, a4, v531);
																v568 = bsl_r(v564, v567, v531);
																if a2 {
																	v577 = bsl_r(v564, v567, v532);
																	v578 = orr_r(v530, v564);
																	(v571, v572, v573) = (v578, v568, v577);
																	break 'b116;
																} else {
																	(v571, v572, v573) = (v530, v568, v532);
																	break 'b116;
																}
															} else {
																(v571, v572, v573) = (v530, v531, v532);
																break 'b116;
															}
														}
														v574 = bic_r(v544, v571);
														v575 = any(&v574);
														if v575 {
															v581 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v574, v508);
															v582 = bsl_r(v574, v581, v529);
															(v528, v529, v530, v531, v532) = (v574, v582, v571, v572, v573);
															continue 'l66;
														} else {
															(v535, v536, v537) = (v571, v572, v573);
															break 'b80;
														}
													} else {
														(v535, v536, v537) = (v530, v531, v532);
														break 'b80;
													}
												} else {
													(v535, v536, v537) = (v530, v531, v532);
													break 'b80;
												}
											}
											v538 = bic_r(v498, v535);
											v539 = bsl_r(v538, v536, v537);
											v540 = orr_r(v535, v538);
											(v502, v503, v504) = (v540, v536, v539);
											break 'b48;
										}
									} else {
										(v502, v503, v504) = (v497, v352, v496);
										break 'b48;
									}
								} else {
									(v502, v503, v504) = (v449, v352, v448);
									break 'b48;
								}
							}
							v505 = bic_r(v450, v502);
							v506 = any(&v505);
							if v506 {
								'b67: {
									v585 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v505, a0);
									v586 = v482;
									v587 = and_r(v505, v586);
									v588 = bic_r(v505, v586);
									v589 = any(&v587);
									if v589 {
										v592 = i8752ad69ce110ddd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v587, a0, v468);
										v595 = v592;
										break 'b67;
									} else {
										v595 = splat(v14 as u32);
										break 'b67;
									}
								}
								v596 = bsl_r(v588, v469, v595);
								(v598, v599, v600, v601, v602) = (v505, v469, v502, v503, v504);
								'l74: loop {
									'b91: {
										v603 = any(&v598);
										if v603 {
											v612 = clt_r(v599, v596);
											v613 = and_r(v598, v612);
											v614 = any(&v613);
											if v614 {
												'b108: {
													v618 = ne64(v585, splat64(0u64 as u64));
													v619 = and_r(v613, v618);
													v620 = any(&v619);
													if v620 {
														{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v619); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b108;
													} else {
														break 'b108;
													}
												}
												'b126: {
													v627 = icfeb273f2fca7594(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v613, a0, v468, v599);
													v628 = ceq_r(v627, R([vdupq_n_u32(0); 2]));
													v629 = v628;
													v630 = bic_r(v613, v629);
													v631 = any(&v630);
													if v631 {
														v633 = i9c77b0ce3e836f2a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v630, a0, a1, v50, v468, v599);
														v635 = bsl_r(v630, ceq_r(v633, R([vdupq_n_u32(0); 2])), v628);
														v638 = v635;
														break 'b126;
													} else {
														v638 = v628;
														break 'b126;
													}
												}
												'b137: {
													v639 = v638;
													v640 = bic_r(v613, v639);
													v641 = any(&v640);
													if v641 {
														v643 = ida2be56f33859411(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v640, a0, a1, v50, v599, (1i64 as i32));
														v645 = bsl_r(v640, ceq_r(v643, R([vdupq_n_u32(0); 2])), v638);
														v648 = v645;
														break 'b137;
													} else {
														v648 = v638;
														break 'b137;
													}
												}
												'b151: {
													v649 = v648;
													v650 = and_r(v613, v649);
													v651 = bic_r(v613, v650);
													v652 = bic_r(v651, v600);
													v653 = any(&v652);
													if v653 {
														v655 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v652, a0, a1, v599, v481, a3, a4, v601);
														v656 = bsl_r(v652, v655, v601);
														if a2 {
															v665 = bsl_r(v652, v655, v602);
															v666 = orr_r(v600, v652);
															(v659, v660, v661) = (v666, v656, v665);
															break 'b151;
														} else {
															(v659, v660, v661) = (v600, v656, v602);
															break 'b151;
														}
													} else {
														(v659, v660, v661) = (v600, v601, v602);
														break 'b151;
													}
												}
												v662 = bic_r(v613, v659);
												v663 = any(&v662);
												if v663 {
													v670 = bsl_r(v662, add_r(v599, splat(1u32 as u32)), v599);
													(v598, v599, v600, v601, v602) = (v662, v670, v659, v660, v661);
													continue 'l74;
												} else {
													(v605, v606, v607) = (v659, v660, v661);
													break 'b91;
												}
											} else {
												(v605, v606, v607) = (v600, v601, v602);
												break 'b91;
											}
										} else {
											(v605, v606, v607) = (v600, v601, v602);
											break 'b91;
										}
									}
									v608 = bic_r(v505, v605);
									v609 = any(&v608);
									if v609 {
										v673 = ceq_r(v461, splat(4294967295u32 as u32));
										v676 = orr_r(v673, ceq_r(v484, R([vdupq_n_u32(0); 2])));
										v677 = and_r(v608, v676);
										v678 = bsl_r(v677, v606, v607);
										v679 = orr_r(v605, v677);
										v680 = bic_r(v608, v679);
										v681 = any(&v680);
										if v681 {
											(v686, v687) = (v680, v468);
											'l119: loop {
												'b134: {
													v688 = any(&v686);
													if v688 {
														v695 = cne_r(v687, splat(4294967295u32 as u32));
														v698 = and_r(v695, cne_r(v687, v461));
														v699 = and_r(v686, v698);
														v700 = any(&v699);
														if v700 {
															'b146: {
																v703 = fla(cx.fp as u64 + 13056, 80);
																v704 = (l64(a0)[first(&v699)] as u64);
																v706 = eq64(a0, splat64(v704 as u64));
																v707 = bic_r(v699, v706);
																v708 = any(&v707);
																if v708 {
																	i109159ceb49c965c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v699, a0, v687);
																	v712 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v699, 80);
																	break 'b146;
																} else {
																	i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v699, v704, v687);
																	v716 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v699, 80);
																	break 'b146;
																}
															}
															v720 = ld_u32(((cx.fp as u64 + 13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v721 = bsl_r(v699, v720, v687);
															v722 = bic_r(v699, v679);
															(v686, v687) = (v722, v721);
															continue 'l119;
														} else {
															break 'b134;
														}
													} else {
														break 'b134;
													}
												}
												'b148: {
													v691 = ceq_r(v687, v461);
													v692 = and_r(v680, v691);
													v693 = any(&v692);
													if v693 {
														v724 = bsl_r(v692, v468, v687);
														(v733, v734, v735, v736, v737) = (v692, v724, v679, v606, v678);
														'l147: loop {
															'b160: {
																v738 = any(&v733);
																if v738 {
																	v745 = cne_r(v734, v461);
																	v746 = and_r(v733, v745);
																	v747 = any(&v746);
																	if v747 {
																		'b166: {
																			v750 = fla(cx.fp as u64 + 13056, 80);
																			v751 = fla(cx.fp as u64 + 15616, 80);
																			v752 = (l64(a0)[first(&v746)] as u64);
																			v754 = eq64(a0, splat64(v752 as u64));
																			v755 = bic_r(v746, v754);
																			v756 = any(&v755);
																			if v756 {
																				i109159ceb49c965c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v746, a0, v734);
																				v760 = fla(cx.fp as u64 + 45568, 80);
																				cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v746, 80);
																				break 'b166;
																			} else {
																				i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v746, v752, v734);
																				v764 = fla(cx.fp as u64 + 45568, 80);
																				cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v746, 80);
																				break 'b166;
																			}
																		}
																		cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v746, 80);
																		v768 = ie9cddeb60a0e0146(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v746, v750);
																		(v770, v771, v772, v773, v774) = (v746, splat(0u32 as u32), v735, v736, v737);
																		'l170: loop {
																			'b178: {
																				v775 = any(&v770);
																				if v775 {
																					v786 = clt_r(v771, v768);
																					v787 = and_r(v770, v786);
																					v788 = any(&v787);
																					if v788 {
																						'b184: {
																							v792 = ne64(v585, splat64(0u64 as u64));
																							v793 = and_r(v787, v792);
																							v794 = any(&v793);
																							if v794 {
																								{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v793); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																								break 'b184;
																							} else {
																								break 'b184;
																							}
																						}
																						'b190: {
																							v801 = i02710481ba8f8949(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v787, a0, v750, v771);
																							v802 = ceq_r(v801, splat(4294967295u32 as u32));
																							v804 = orr_r(v802, cge_r(v801, v469));
																							v805 = v804;
																							v806 = bic_r(v787, v805);
																							v807 = any(&v806);
																							if v807 {
																								v809 = fla(cx.fp as u64 + 13108, 80);
																								v810 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																								v811 = icfeb273f2fca7594(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v806, a0, v810, v801);
																								v813 = bsl_r(v806, ceq_r(v811, R([vdupq_n_u32(0); 2])), v804);
																								v816 = v813;
																								break 'b190;
																							} else {
																								v816 = v804;
																								break 'b190;
																							}
																						}
																						'b196: {
																							v817 = v816;
																							v818 = bic_r(v787, v817);
																							v819 = any(&v818);
																							if v819 {
																								v821 = i9c77b0ce3e836f2a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v818, a0, a1, v50, v461, v801);
																								v823 = bsl_r(v818, ceq_r(v821, R([vdupq_n_u32(0); 2])), v816);
																								v826 = v823;
																								break 'b196;
																							} else {
																								v826 = v816;
																								break 'b196;
																							}
																						}
																						'b204: {
																							v827 = v826;
																							v828 = bic_r(v787, v827);
																							v829 = any(&v828);
																							if v829 {
																								v831 = ida2be56f33859411(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v828, a0, a1, v50, v801, (-1i64 as i32));
																								v833 = bsl_r(v828, ceq_r(v831, R([vdupq_n_u32(0); 2])), v826);
																								v836 = v833;
																								break 'b204;
																							} else {
																								v836 = v826;
																								break 'b204;
																							}
																						}
																						'b211: {
																							v837 = v836;
																							v838 = and_r(v787, v837);
																							v839 = bic_r(v787, v838);
																							v840 = bic_r(v839, v772);
																							v841 = any(&v840);
																							if v841 {
																								v843 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v840, a0, a1, v801, v483, a3, a4, v773);
																								v844 = bsl_r(v840, v843, v773);
																								if a2 {
																									v853 = bsl_r(v840, v843, v774);
																									v854 = orr_r(v772, v840);
																									(v847, v848, v849) = (v854, v844, v853);
																									break 'b211;
																								} else {
																									(v847, v848, v849) = (v772, v844, v774);
																									break 'b211;
																								}
																							} else {
																								(v847, v848, v849) = (v772, v773, v774);
																								break 'b211;
																							}
																						}
																						v850 = bic_r(v787, v847);
																						v851 = any(&v850);
																						if v851 {
																							v858 = bsl_r(v850, add_r(v771, splat(1u32 as u32)), v771);
																							(v770, v771, v772, v773, v774) = (v850, v858, v847, v848, v849);
																							continue 'l170;
																						} else {
																							(v777, v778, v779) = (v847, v848, v849);
																							break 'b178;
																						}
																					} else {
																						(v777, v778, v779) = (v772, v773, v774);
																						break 'b178;
																					}
																				} else {
																					(v777, v778, v779) = (v772, v773, v774);
																					break 'b178;
																				}
																			}
																			v780 = bic_r(v746, v777);
																			v781 = fla(cx.fp as u64 + 13108, 80);
																			v782 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																			v783 = bsl_r(v780, v782, v734);
																			(v733, v734, v735, v736, v737) = (v780, v783, v777, v778, v779);
																			continue 'l147;
																		}
																	} else {
																		break 'b160;
																	}
																} else {
																	break 'b160;
																}
															}
															v740 = bic_r(v692, v735);
															v741 = bsl_r(v740, v736, v737);
															v742 = orr_r(v735, v740);
															(v727, v728, v729) = (v742, v736, v741);
															break 'b148;
														}
													} else {
														(v727, v728, v729) = (v679, v606, v678);
														break 'b148;
													}
												}
												v730 = bic_r(v680, v727);
												v731 = any(&v730);
												if v731 {
													(v863, v864, v865, v866, v867) = (v730, splat(0u32 as u32), v727, v728, v729);
													'l161: loop {
														'b169: {
															v868 = any(&v863);
															if v868 {
																v877 = clt_r(v864, v469);
																v878 = and_r(v863, v877);
																v879 = any(&v878);
																if v879 {
																	'b175: {
																		v883 = ne64(v585, splat64(0u64 as u64));
																		v884 = and_r(v878, v883);
																		v885 = any(&v884);
																		if v885 {
																			{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v884); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																			break 'b175;
																		} else {
																			break 'b175;
																		}
																	}
																	'b183: {
																		v892 = icfeb273f2fca7594(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v878, a0, v461, v864);
																		v893 = ceq_r(v892, R([vdupq_n_u32(0); 2]));
																		v894 = v893;
																		v895 = bic_r(v878, v894);
																		v896 = any(&v895);
																		if v896 {
																			v898 = icfeb273f2fca7594(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v895, a0, v468, v864);
																			v899 = bsl_r(v895, v898, v893);
																			v902 = v899;
																			break 'b183;
																		} else {
																			v902 = v893;
																			break 'b183;
																		}
																	}
																	'b189: {
																		v903 = v902;
																		v904 = bic_r(v878, v903);
																		v905 = any(&v904);
																		if v905 {
																			v907 = i9c77b0ce3e836f2a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v904, a0, a1, v50, v461, v864);
																			v909 = bsl_r(v904, ceq_r(v907, R([vdupq_n_u32(0); 2])), v902);
																			v912 = v909;
																			break 'b189;
																		} else {
																			v912 = v902;
																			break 'b189;
																		}
																	}
																	'b195: {
																		v913 = v912;
																		v914 = bic_r(v878, v913);
																		v915 = any(&v914);
																		if v915 {
																			v917 = ida2be56f33859411(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v914, a0, a1, v50, v864, (-1i64 as i32));
																			v919 = bsl_r(v914, ceq_r(v917, R([vdupq_n_u32(0); 2])), v912);
																			v922 = v919;
																			break 'b195;
																		} else {
																			v922 = v912;
																			break 'b195;
																		}
																	}
																	'b203: {
																		v923 = v922;
																		v924 = and_r(v878, v923);
																		v925 = bic_r(v878, v924);
																		v926 = bic_r(v925, v865);
																		v927 = any(&v926);
																		if v927 {
																			v929 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v926, a0, a1, v864, v483, a3, a4, v866);
																			v930 = bsl_r(v926, v929, v866);
																			if a2 {
																				v939 = bsl_r(v926, v929, v867);
																				v940 = orr_r(v865, v926);
																				(v933, v934, v935) = (v940, v930, v939);
																				break 'b203;
																			} else {
																				(v933, v934, v935) = (v865, v930, v867);
																				break 'b203;
																			}
																		} else {
																			(v933, v934, v935) = (v865, v866, v867);
																			break 'b203;
																		}
																	}
																	v936 = bic_r(v878, v933);
																	v937 = any(&v936);
																	if v937 {
																		v944 = bsl_r(v936, add_r(v864, splat(1u32 as u32)), v864);
																		(v863, v864, v865, v866, v867) = (v936, v944, v933, v934, v935);
																		continue 'l161;
																	} else {
																		(v870, v871, v872) = (v933, v934, v935);
																		break 'b169;
																	}
																} else {
																	(v870, v871, v872) = (v865, v866, v867);
																	break 'b169;
																}
															} else {
																(v870, v871, v872) = (v865, v866, v867);
																break 'b169;
															}
														}
														v873 = bic_r(v730, v870);
														v874 = bsl_r(v873, v871, v872);
														v59 = v874;
														break 'b5;
													}
												} else {
													v59 = v729;
													break 'b5;
												}
											}
										} else {
											v59 = v678;
											break 'b5;
										}
									} else {
										v59 = v607;
										break 'b5;
									}
								}
							} else {
								v59 = v504;
								break 'b5;
							}
						} else {
							v59 = v448;
							break 'b5;
						}
					} else {
						v59 = v351;
						break 'b5;
					}
				} else {
					v59 = v105;
					break 'b5;
				}
			} else {
				v59 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v57 = i445a68fa3d322ffd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v31, a1, a2, v35, a4);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `delta_start`, called.
pub(super) unsafe fn i9db47c377e116315(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v23: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 2]);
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
						v32 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a0, v17);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = iac627d3a4786591f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, v32);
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

/// `merge_sketch_items_inner`, called.
pub(super) unsafe fn i9db6bcba5328de4b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i2ddfca99f6446d30(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end_stated`, called.
#[inline]
pub(super) unsafe fn i9dd35b93cd6f0903(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = i9013746354073038(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = ia7604d8d0b80464c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	return add_r(v5, v6);
}

/// `merge_encruns_items_inner`, called.
pub(super) unsafe fn i9de442c26bac91b4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i06764e6170067f56(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_sort_items_inner`, called.
pub(super) unsafe fn i9de4e95359221ce1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i555ad0a21f1f347b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_source_write_inner`, called.
pub(super) unsafe fn i9df1c8df7a1eec44(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v56: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: R<4>;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v182: R<4>;
	let mut v186: u64;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u64;
	let mut v202: bool;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: R<4>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: R<2>;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v259: R<2>;
	let mut v262: u32;
	let mut v263: u64;
	let mut v264: u64;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v287: u32;
	let mut v288: u64;
	let mut v289: u64;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v299: R<2>;
	v13 = k;
	v56 = 0u64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64 + 7936);
	v64 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64 + 43520);
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v63 as u64) as *mut u8, 176); }
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v110, v63, v126);
			v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v91), splat(3u32 as u32))));
			v136 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v110, v133), 1);
			v137 = (((v80 as u64)) as *const u32).read_unaligned();
			v140 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
			v141 = and_r(v110, v140);
			v142 = orr_r(v109, v141);
			v143 = bic_r(v110, v142);
			v144 = any(&v143);
			if v144 {
				v147 = v77.wrapping_add(20u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v143, v63, v148);
				v150 = i36e9aaa82034b0f9(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v143, splat64(v124 as u64), splat64(v149 as u64), splat64(v127 as u64), v91, v137, 1u32);
				v152 = ceq_r(v150, splat(4294967295u32 as u32));
				v153 = and_r(v143, v152);
				v154 = orr_r(v142, v153);
				v155 = bic_r(v143, v154);
				v156 = any(&v155);
				if v156 {
					'b17: {
						v159 = fla(cx.fp as u64 + 21248, 48);
						v160 = v77.wrapping_add(24u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v161);
						v164 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v165 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v164);
						v167 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v170 = fla(cx.fp as u64 + 22784, 48);
						v172 = splat(if ((v162 == v162)) { u32::MAX } else { 0 });
						v173 = bic_r(v155, v172);
						v175 = splat(if ((v165 == v165)) { u32::MAX } else { 0 });
						v176 = bic_r(v155, v175);
						v177 = orr_r(v173, v176);
						v178 = any(&v177);
						if v178 {
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v77, splat64(v162 as u64), splat64(v165 as u64), 8u32, v167, v169);
							v182 = fla(cx.fp as u64 + 29696, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 29696), iota(0), 48), &v155, 48);
							break 'b17;
						} else {
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v77, v162, v165, 8u32, v167, v169);
							v186 = (cx.fp as u64 + 29696);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v186 as u64); 8], &v155, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v155, 48);
						v190 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, splat64(v124 as u64), splat64(v127 as u64), v91, v137);
						v191 = v190;
						v192 = and_r(v155, v191);
						v193 = bic_r(v155, v191);
						v194 = any(&v192);
						if v194 {
							v197 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v198 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v192, v63, v197);
							v201 = v198;
							break 'b20;
						} else {
							v201 = v56;
							break 'b20;
						}
					}
					'b23: {
						v202 = any(&v193);
						if v202 {
							v205 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v206 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v193, v63, v205);
							v207 = bsl_w(v193, splat64(v206 as u64), splat64(v201 as u64));
							v210 = v207;
							break 'b23;
						} else {
							v210 = splat64(v201 as u64);
							break 'b23;
						}
					}
					v211 = and_r(v136, splat(268435455u32 as u32));
					v212 = v77.wrapping_add(8u64);
					v213 = (((v212 as u64)) as *const u32).read_unaligned();
					v214 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v213);
					v215 = v77.wrapping_add(12u64);
					v216 = (((v215 as u64)) as *const u32).read_unaligned();
					v217 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v216);
					v218 = (((v147 as u64)) as *const u32).read_unaligned();
					v219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v218);
					v220 = (((v160 as u64)) as *const u32).read_unaligned();
					v221 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v220);
					v222 = i727832a93663edab(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, splat64(v63 as u64), splat64(v124 as u64), splat64(v214 as u64), splat64(v217 as u64), splat64(v219 as u64), splat64(v221 as u64), v159, splat64(v127 as u64), v91, v150, 1u32);
					v223 = (((v212 as u64)) as *const u32).read_unaligned();
					v224 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v223);
					v225 = (((v215 as u64)) as *const u32).read_unaligned();
					v226 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v225);
					v227 = (((v147 as u64)) as *const u32).read_unaligned();
					v228 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v227);
					v229 = (((v160 as u64)) as *const u32).read_unaligned();
					v230 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v229);
					v231 = i4850a0c273ef2f93(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, splat64(v63 as u64), splat64(v124 as u64), splat64(v224 as u64), splat64(v226 as u64), splat64(v228 as u64), splat64(v230 as u64), v159, splat64(v127 as u64), v91, v150, 1u32, v210, v211);
					v232 = add_r(v211, v231);
					(v234, v235) = (v155, v232);
					'l24: loop {
						'b29: {
							v236 = any(&v234);
							if v236 {
								v248 = clt_r(v235, add_r(v211, v222));
								v249 = and_r(v234, v248);
								v250 = any(&v249);
								if v250 {
									i4cabbcc459a23bc6(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v249, v210, v235);
									v254 = bic_r(v249, v154);
									v255 = any(&v254);
									if v255 {
										v259 = bsl_r(v254, add_r(v235, splat(1u32 as u32)), v235);
										(v234, v235) = (v254, v259);
										continue 'l24;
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
						'b36: {
							v239 = and_r(splat(if true { u32::MAX } else { 0 }), ceq_r(v190, R([vdupq_n_u32(0); 2])));
							v241 = and_r(v239, cne_r(v231, splat(0u32 as u32)));
							v242 = v241;
							v243 = and_r(v155, v242);
							v244 = any(&v243);
							if v244 {
								v262 = (((v160 as u64)) as *const u32).read_unaligned();
								v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v243, v63, v262);
								v264 = v263.wrapping_add(328u64);
								v265 = { let a = [(v264 as u64); 8]; let xs = words2(v231); let ys = [0; 8]; let b = bits(&v243); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v268 = clt_r(add_r(v265, v231), v265);
								v269 = and_r(v243, v268);
								v270 = any(&v269);
								if v270 {
									{ let b = bits(&v269); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v264.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b36;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
						'b39: {
							if v244 {
								v278 = i67985303265a9577(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v243, splat64(v124 as u64), v150);
								v279 = bsl_r(v243, v278, v241);
								v282 = v279;
								break 'b39;
							} else {
								v282 = v241;
								break 'b39;
							}
						}
						v283 = v282;
						v284 = and_r(v155, v283);
						v285 = any(&v284);
						if v285 {
							v287 = (((v160 as u64)) as *const u32).read_unaligned();
							v288 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v284, v63, v287);
							v289 = v288.wrapping_add(376u64);
							v290 = { let a = [(v289 as u64); 8]; let xs = words2(v231); let ys = [0; 8]; let b = bits(&v284); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v293 = clt_r(add_r(v290, v231), v290);
							v294 = and_r(v284, v293);
							v295 = any(&v294);
							if v295 {
								{ let b = bits(&v294); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v289.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
		} else {
			return ;
		}
	}
}

/// `state_owner`, called.
pub(super) unsafe fn i9e14621fd5ce3c26(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v22: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21) = (v0, a1, splat(v6 as u32), v4);
			'l3: loop {
				'b9: {
					v22 = any(&v18);
					if v22 {
						v28 = cne_r(v19, splat(4294967295u32 as u32));
						v29 = and_r(v18, v28);
						v30 = any(&v29);
						if v30 {
							'b12: {
								v33 = fla(cx.fp as u64 + 6400, 80);
								v34 = fla(cx.fp as u64 + 8960, 80);
								v35 = (l64(a0)[first(&v29)] as u64);
								v37 = eq64(a0, splat64(v35 as u64));
								v38 = bic_r(v29, v37);
								v39 = any(&v38);
								if v39 {
									i109159ceb49c965c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, a0, v19);
									v43 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v29, 80);
									break 'b12;
								} else {
									i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, v35, v19);
									v47 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v29, 80);
									break 'b12;
								}
							}
							cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v29, 80);
							v51 = fla(cx.fp as u64 + 6444, 80);
							v52 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
							v54 = cge_r(a2, v52);
							v55 = and_r(v29, v54);
							v56 = fla(cx.fp as u64 + 6448, 80);
							v57 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
							v59 = clt_r(a2, v57);
							v60 = bic_r(v55, v59);
							v62 = bsl_r(v55, bsl_r(v60, splat(4294967295u32 as u32), v19), v20);
							v63 = orr_r(v21, v55);
							v64 = bic_r(v29, v63);
							v65 = fla(cx.fp as u64 + 6452, 80);
							v66 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
							v67 = bsl_r(v64, v66, v19);
							(v18, v19, v20, v21) = (v64, v67, v62, v63);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v24 = bic_r(v0, v21);
				v25 = bsl_r(v24, splat(4294967295u32 as u32), v20);
				v16 = v25;
				break 'b4;
			}
		} else {
			v14 = ibb79e985dd21c162(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `k0_atom`, called.
pub(super) unsafe fn i9e54dd56644dd4b9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: i64;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	'b5: {
		v0 = k;
		v13 = (l64(a0)[first(&v0)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = (l64(a1)[first(&v0)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a6)[first(&v0)] as u64);
		v24 = eq64(a6, splat64(v22 as u64));
		v25 = bic_r(v0, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = fla(cx.fp as u64 + 1792, 8);
			v30 = i9da2a3fe2516af49(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a5, v29, a6);
			v32 = cne_r(v30, splat(4294967295u32 as u32));
			v33 = and_r(v0, v32);
			v34 = bic_r(v0, v33);
			v35 = any(&v34);
			if v35 {
				'b8: {
					v42 = lda_u64(add64(a0, splat64(168u64 as u64)), v34);
					v43 = cat_w(a2, R([vdupq_n_u32(0); 2]));
					v44 = sx64(a3);
					v45 = ((-1i64 as i32) as i64);
					v46 = ld64n((cx.fp as u64 + 1792) as u64);
					i1eceaa740057572c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v34, a1, 1u32, v42, v43, v44, splat64(v45 as u64), a4, v46);
					v48 = i5ebbc0328ebc01c0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v34, a0, a5, 30u32);
					v50 = ceq_r(v48, splat(4294967295u32 as u32));
					v51 = bic_r(v34, v50);
					v52 = any(&v51);
					if v52 {
						v55 = if3fd51807ed80602(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v51, a0, a1, a2, a3, v48, a6);
						v56 = bsl_r(v51, v55, splat(4294967295u32 as u32));
						v59 = v56;
						break 'b8;
					} else {
						v59 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v60 = bsl_r(v34, v59, v30);
				v39 = v60;
				break 'b5;
			} else {
				v39 = v30;
				break 'b5;
			}
		} else {
			v37 = i02fc059ad9b69ebc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v13, v17, a2, a3, a4, a5, v22);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wave_retract_write_inner`, called.
pub(super) unsafe fn i9e78f101d8042bcb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v234: R<4>;
	let mut v274: u32;
	let mut v276: R<4>;
	let mut v281: R<4>;
	let mut v282: i32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<4>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v306: R<4>;
	let mut v307: u64;
	let mut v308: u32;
	let mut v309: u64;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v271: R<2>;
	let mut v322: R<4>;
	let mut v326: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v342: u32;
	let mut v343: u64;
	let mut v345: u32;
	v8 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 48640);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v8, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v8, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v8, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v8, v109);
		v111 = bic_r(v8, v110);
		v112 = any(&v111);
		if v112 {
			v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v111, v64, v124);
			v127 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v111, v64, v127);
			v130 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v132 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v133 = i2567b3c28247c5c0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v111, splat64(v125 as u64), splat64(v128 as u64), v92, v130, v132);
			v134 = mul_r(splat(8u32 as u32), v92);
			v137 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(3u32 as u32))));
			v140 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v137), 1);
			v141 = ceq_r(v133, splat(4294967295u32 as u32));
			v144 = orr_r(v141, ceq_r(v140, splat(268435455u32 as u32)));
			v145 = and_r(v111, v144);
			v146 = orr_r(v110, v145);
			v147 = bic_r(v111, v146);
			v148 = any(&v147);
			if v148 {
				v153 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(5u32 as u32))));
				v155 = add64(splat64(v128 as u64), cat_w(v153, R([vdupq_n_u32(0); 2])));
				v156 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v153), 1);
				v159 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(0u32 as u32))));
				v162 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v159), 1);
				v163 = mul_r(splat(8u32 as u32), v162);
				v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v163, splat(2u32 as u32))));
				v169 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v147, v166), 1);
				v172 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(1u32 as u32))));
				v175 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v172), 1);
				v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v163, splat(1u32 as u32))));
				v181 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v147, v178), 1);
				v182 = cne_r(v156, splat(6u32 as u32));
				v183 = ceq_r(v156, splat(6u32 as u32));
				v184 = ceq_r(v156, splat(7u32 as u32));
				v185 = orr_r(v183, v184);
				v186 = v184;
				v187 = and_r(v147, v186);
				v188 = bic_r(v147, v186);
				v191 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(6u32 as u32))));
				v194 = ld_u32(base_on(&v187, 0u64.wrapping_add((v128 as u64))), ix_on(v187, v191), 1);
				v195 = bsl_r(v188, v140, v194);
				v197 = ceq_r(v195, splat(268435455u32 as u32));
				v198 = and_r(v147, v197);
				v199 = orr_r(v146, v198);
				v200 = bic_r(v147, v199);
				v201 = any(&v200);
				if v201 {
					v204 = add_r(splat(2u32 as u32), v133);
					v208 = ld_u32((0u64.wrapping_add((v78 as u64))) as *const u8, ix_on(v200, v204), 4);
					v209 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, v64, v208);
					(v212, v213) = (v200, splat(0u32 as u32));
					'l15: loop {
						'b20: {
							v214 = any(&v212);
							if v214 {
								v221 = clt_r(v213, v181);
								v222 = and_r(v212, v221);
								v223 = any(&v222);
								if v223 {
									'b25: {
										v226 = i5c76404f53f9ad08(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v64, v169, v175, v213);
										v227 = add_r(v213, splat(1u32 as u32));
										v229 = clt_r(v227, v181);
										v230 = and_r(v222, v229);
										v231 = any(&v230);
										if v231 {
											v234 = fla(cx.fp as u64 + 23808, 128);
											sta_u64(add64(v234, mul64(cat_w(v213, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v230, v226);
											break 'b25;
										} else {
											break 'b25;
										}
									}
									'b31: {
										v241 = v182;
										v242 = and_r(v222, v241);
										v243 = any(&v242);
										if v243 {
											i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v242, v209, v140, v213, v226);
											break 'b31;
										} else {
											break 'b31;
										}
									}
									'b37: {
										v248 = v185;
										v249 = and_r(v222, v248);
										v250 = any(&v249);
										if v250 {
											v253 = ceq_r(v227, v181);
											v254 = and_r(v249, v253);
											v255 = bic_r(v249, v253);
											v258 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(2u32 as u32))));
											v261 = ld_u32(base_on(&v254, 0u64.wrapping_add((v128 as u64))), ix_on(v254, v258), 1);
											i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v249, v209, v195, v213, bsl_w(v255, v226, cat_w(sub_r(splat(4294967295u32 as u32), v261), R([vdupq_n_u32(0); 2]))));
											break 'b37;
										} else {
											break 'b37;
										}
									}
									v268 = bic_r(v222, v199);
									v269 = any(&v268);
									if v269 {
										v271 = bsl_r(v268, v227, v213);
										(v212, v213) = (v268, v271);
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
						'b26: {
							v216 = v182;
							v217 = and_r(v200, v216);
							v218 = any(&v217);
							if v218 {
								v274 = ((-1i64 as i32) as u32);
								v276 = lda_u64(add64(v209, splat64(600u64 as u64)), v217);
								v281 = add64(v209, add64(v276, cat_w(mul_r(splat(4u32 as u32), v140), R([vdupq_n_u32(0); 2]))));
								v282 = (v274 as i32);
								sta_u32(v281, v217, splat(v282 as u32));
								i148855b411981120(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v217, v209, v140, splat(v282 as u32));
								break 'b26;
							} else {
								break 'b26;
							}
						}
						'b32: {
							v287 = v185;
							v288 = and_r(v200, v287);
							v289 = any(&v288);
							if v289 {
								v292 = lda_u64(add64(v209, splat64(600u64 as u64)), v288);
								sta_u32(add64(v209, add64(v292, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 2])))), v288, splat((1i64 as i32) as u32));
								i148855b411981120(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v288, v209, v195, splat((1i64 as i32) as u32));
								break 'b32;
							} else {
								break 'b32;
							}
						}
						if ((v132 != 4u32)) {
							return ;
						} else {
							if v201 {
								'b44: {
									v306 = fla(cx.fp as u64 + 27904, 48);
									v307 = v78.wrapping_add(40u64);
									v308 = (((v307 as u64)) as *const u32).read_unaligned();
									v309 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, v64, v308);
									v310 = fla(cx.fp as u64 + 29440, 48);
									v312 = splat(if ((v128 == v128)) { u32::MAX } else { 0 });
									v313 = bic_r(v200, v312);
									v315 = splat(if ((v309 == v309)) { u32::MAX } else { 0 });
									v316 = bic_r(v200, v315);
									v317 = orr_r(v313, v316);
									v318 = any(&v317);
									if v318 {
										i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, v78, splat64(v128 as u64), splat64(v309 as u64), 2u32, v130, v132);
										v322 = fla(cx.fp as u64 + 34816, 48);
										cpy(at((cx.fp as u64 + 29440), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v200, 48);
										break 'b44;
									} else {
										i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, v78, v128, v309, 2u32, v130, v132);
										v326 = (cx.fp as u64 + 34816);
										cpy(at((cx.fp as u64 + 29440), iota(0), 48), [(v326 as u64); 8], &v200, 48);
										break 'b44;
									}
								}
								cpy(at((cx.fp as u64 + 27904), iota(0), 48), at((cx.fp as u64 + 29440), iota(0), 48), &v200, 48);
								v330 = (((v307 as u64)) as *const u32).read_unaligned();
								v331 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, v64, v330);
								v332 = fla(cx.fp as u64 + 23808, 128);
								v333 = sub_r(v181, splat(1u32 as u32));
								v334 = R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
								ic5aea62531a8da3c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, splat64(v64 as u64), splat64(v125 as u64), v306, splat64(v331 as u64), v133, v332, v333, splat(if true { u32::MAX } else { 0 }), orr_r(v334, add_r(v195, splat(1u32 as u32))));
								v338 = bic_r(v200, v287);
								{ let i = words2(v153); stj_u32(v200, bsl_r(v338, splat(3u32 as u32), splat(4u32 as u32)), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v289 {
									v342 = (((v307 as u64)) as *const u32).read_unaligned();
									v343 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v288, v64, v342);
									v345 = (((v128.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									ieea7f061766ec529(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v288, splat64(v343 as u64), splat(v345 as u32), v133, v209, v195);
									return ;
								} else {
									return ;
								}
							} else {
								return ;
							}
						}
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
	}
}

/// `delta_refer`, called.
pub(super) unsafe fn i9ea3d6a1763f9dd0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: bool;
	let mut v61: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = any(&v4);
							if v41 {
								v43 = 8u32.wrapping_mul(v21);
								v46 = a0.wrapping_add(((72u32.wrapping_add(v43) as u64)));
								v47 = (((v25 as u64)) as *const u32).read_unaligned();
								(((v46 as u64)) as *mut u32).write_unaligned(v47);
								v51 = a0.wrapping_add(((76u32.wrapping_add(v43) as u64)));
								v56 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								(((v51 as u64)) as *mut u32).write_unaligned(v56);
								v58 = v21.wrapping_add(1u32);
								v34 = v58;
								break 'b9;
							} else {
								v34 = v21;
								break 'b9;
							}
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v61 = v20.wrapping_add(1u32);
					if v35 {
						if ((v61 < a2)) {
							(v20, v21) = (v61, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f9f1186d54c007d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla(cx.fp as u64 + 25188, 104);
				v104 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
				v106 = cne_r(v104, splat(0u32 as u32));
				v107 = and_r(v100, v106);
				v108 = bic_r(v100, v106);
				v109 = ld_u64(((cx.fp as u64 + 25088)) as *const u8, iota(0), 104);
				v110 = fla(cx.fp as u64 + 25148, 104);
				v111 = ld_u32(((cx.fp as u64 + 25148)) as *const u8, iota(0), 104);
				v115 = lda_u32(add64(v109, cat_w(add_r(v111, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v107);
				v117 = bsl_r(v100, bsl_r(v108, splat(0u32 as u32), v115), splat(0u32 as u32));
				v29 = v117;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = if40cf0bf0f9c70c1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `wv_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fa30ab67d3014e6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v16: u32;
	let mut v19: i64;
	let mut v32: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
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
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v130: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v132: R<2>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v133: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v431: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v338: R<1>;
	let mut v343: R<1>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v378: R<2>;
	let mut v380: R<1>;
	let mut v385: R<1>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v399: bool;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	'b4: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v19 = 0i64;
		v32 = false;
		v33 = 0u64;
		v34 = (l64(a0)[first(&v5)] as u64);
		v36 = eq64(a0, splat64(v34 as u64));
		v37 = bic_r(v5, v36);
		v38 = (l64(a1)[first(&v5)] as u64);
		v40 = eq64(a1, splat64(v38 as u64));
		v41 = bic_r(v5, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a2)[first(&v5)] as u64);
		v45 = eq64(a2, splat64(v43 as u64));
		v46 = bic_r(v5, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a3)[first(&v5)] as u64);
		v50 = eq64(a3, splat64(v48 as u64));
		v51 = bic_r(v5, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a4)[first(&v5)] as u64);
		v55 = eq64(a4, splat64(v53 as u64));
		v56 = bic_r(v5, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			v60 = add64(a4, splat64(324u64 as u64));
			v61 = lda_u32(v60, v5);
			v68 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v5);
			v70 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
			v75 = lda_u32(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 1]))), v5);
			v79 = lda_u32(add64(a1, cat_w(add_r(v75, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v5);
			v80 = fla(cx.fp as u64 + 8704, 256);
			v81 = fla(cx.fp as u64 + 35840, 256);
			cpy(at((cx.fp as u64 + 35840), iota(0), 256), l64(a0), &v5, 176);
			v83 = fla(cx.fp as u64 + 36016, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a1, |j| (((cx.fp as u64 + 36016)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v85 = fla(cx.fp as u64 + 36024, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a2, |j| (((cx.fp as u64 + 36024)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v87 = fla(cx.fp as u64 + 36032, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a4, |j| (((cx.fp as u64 + 36032)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v89 = fla(cx.fp as u64 + 36040, 256);
			{ let i = words1(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64 + 36040)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			cpy(at((cx.fp as u64 + 35840).wrapping_add(208u64), iota(0), 256), l64(a3), &v5, 48);
			v93 = fla(cx.fp as u64 + 44032, 256);
			cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 35840), &v5, 256);
			v95 = fla(cx.fp as u64 + 16896, 256);
			cpyb((cx.fp as u64 + 16896), (cx.fp as u64 + 44032), &v5, 256);
			cpyb((cx.fp as u64 + 8704), (cx.fp as u64 + 16896), &v5, 256);
			(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), v12, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v33 as u64), splat(v16 as u32), splat64(v19 as u64), splat64(v33 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v130 = any(&v103);
					if v130 {
						v136 = clt_r(v104, v79);
						v137 = and_r(v103, v136);
						v138 = any(&v137);
						if v138 {
							'b14: {
								v141 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v137, a1, v68, v104);
								v143 = add64(a1, cat_w(v141, R([vdupq_n_u32(0); 1])));
								v144 = lda_u32(v143, v137);
								v145 = bsl_r(v137, v144, v105);
								v146 = ceq_r(v145, splat(6u32 as u32));
								v149 = bsl_r(v137, orr_r(v146, ceq_r(v145, splat(8u32 as u32))), v106);
								v150 = v149;
								v151 = and_r(v137, v150);
								v152 = orr_r(v107, v151);
								v153 = bic_r(v137, v152);
								v154 = any(&v153);
								if v154 {
									'b15: {
										v159 = add64(a1, cat_w(add_r(v141, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
										v160 = lda_u32(v159, v153);
										v161 = bsl_r(v153, v160, v108);
										v162 = ceq_r(v161, splat(4294967295u32 as u32));
										v163 = v162;
										v164 = bic_r(v153, v163);
										v165 = any(&v164);
										if v165 {
											v194 = lda_u32(add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v164);
											v196 = bsl_r(v164, and_r(v194, splat(255u32 as u32)), v109);
											v198 = bsl_r(v164, cne_r(v196, splat(255u32 as u32)), v162);
											(v201, v202) = (v198, v196);
											break 'b15;
										} else {
											(v201, v202) = (v162, v109);
											break 'b15;
										}
									}
									'b20: {
										v203 = v201;
										v204 = bic_r(v153, v203);
										v205 = any(&v204);
										if v205 {
											v207 = lda_u32(v143, v204);
											v208 = bsl_r(v204, v207, v110);
											v210 = bsl_r(v204, ceq_r(v208, splat(7u32 as u32)), v201);
											(v213, v214) = (v210, v208);
											break 'b20;
										} else {
											(v213, v214) = (v201, v110);
											break 'b20;
										}
									}
									v215 = v213;
									v216 = and_r(v153, v215);
									v217 = bic_r(v153, v216);
									v218 = any(&v217);
									if v218 {
										'b25: {
											v223 = lda_u32(add64(a1, cat_w(add_r(v141, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v217);
											v224 = bsl_r(v217, v223, v111);
											v225 = i0edc04eb6a76f480(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v217, a2, v224);
											v226 = ceq_r(v225, splat(4294967295u32 as u32));
											v227 = v226;
											v228 = bic_r(v217, v227);
											v229 = any(&v228);
											if v229 {
												v238 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v228);
												v239 = bsl_r(v228, v238, v112);
												v241 = bsl_r(v228, ceq_r(v239, splat(4294967295u32 as u32)), v226);
												(v244, v245) = (v241, v239);
												break 'b25;
											} else {
												(v244, v245) = (v226, v112);
												break 'b25;
											}
										}
										'b28: {
											v246 = v244;
											v247 = bic_r(v217, v246);
											v248 = any(&v247);
											if v248 {
												v256 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v247);
												v257 = bsl_r(v247, v256, v113);
												v259 = lda_u32(add64(a2, splat64(324u64 as u64)), v247);
												v265 = lda_u32(add64(a2, cat_w(add_r(add_r(v259, mul_r(splat(128u32 as u32), v257)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v247);
												v267 = bsl_r(v247, cne_r(v265, splat(0u32 as u32)), v114);
												v269 = bsl_r(v247, ceq_r(v267, R([vdupq_n_u32(0); 1])), v244);
												(v272, v273, v274) = (v269, v257, v267);
												break 'b28;
											} else {
												(v272, v273, v274) = (v244, v113, v114);
												break 'b28;
											}
										}
										v275 = v272;
										v276 = and_r(v217, v275);
										v277 = orr_r(v216, v276);
										v278 = bic_r(v217, v152);
										v279 = bic_r(v278, v277);
										v280 = any(&v279);
										if v280 {
											'b33: {
												v282 = lda_u32(v159, v279);
												v283 = bsl_r(v279, v282, v115);
												v284 = add_r(splat(4u32 as u32), v283);
												v285 = lda_u32(v60, v279);
												v286 = bsl_r(v279, v285, v116);
												v291 = bsl_r(v279, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v286, a5), v284))), v117);
												v294 = lda_u32(add64(a4, cat_w(v291, R([vdupq_n_u32(0); 1]))), v279);
												v297 = add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
												v298 = lda_u32(v297, v279);
												v301 = bsl_r(v279, and_r(R(core::array::from_fn(|r| vshlq_u32(v298.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v118);
												v303 = ceq_r(v301, splat(2u32 as u32));
												v304 = and_r(v279, v303);
												v305 = bic_r(v279, v303);
												v306 = any(&v304);
												if v306 {
													v309 = i30c6e2184892dbae(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v304, a2, a3, v225);
													v310 = bsl_r(v304, v309, v119);
													v313 = v310;
													break 'b33;
												} else {
													v313 = v119;
													break 'b33;
												}
											}
											'b36: {
												v314 = bsl_r(v305, splat(4294967295u32 as u32), v313);
												v315 = ceq_r(v314, splat(4294967295u32 as u32));
												v318 = and_r(v315, cne_r(and_r(v294, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v319 = v318;
												v320 = and_r(v279, v319);
												v321 = any(&v320);
												if v321 {
													v323 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v320, a2, a3, v225);
													v325 = bsl_r(v320, cne_r(v323, splat(4294967295u32 as u32)), v318);
													v328 = v325;
													break 'b36;
												} else {
													v328 = v318;
													break 'b36;
												}
											}
											'b39: {
												v329 = v328;
												v330 = and_r(v279, v329);
												v331 = bic_r(v279, v329);
												v332 = any(&v330);
												if v332 {
													v334 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v335 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v336 = lda_u64(a3, v330);
													v338 = lda_u32(add64(a3, splat64(24u64 as u64)), v330);
													v343 = lda_u32(add64(v336, mul64(cat_w(add_r(v338, v335), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v330);
													v344 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v330, a0, v343);
													v345 = bsl_w(v330, v344, v120);
													v347 = lda_u32(add64(v345, splat64(344u64 as u64)), v330);
													v348 = bsl_r(v330, v347, v121);
													v350 = if164e9b0e1239784(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a0, a3, v334, v294, sub_r(v348, splat(1u32 as u32)));
													v351 = bsl_w(v330, v350, v122);
													(v354, v355, v356) = (v351, v345, v348);
													break 'b39;
												} else {
													(v354, v355, v356) = (v122, v120, v121);
													break 'b39;
												}
											}
											'b44: {
												v357 = any(&v331);
												if v357 {
													'b45: {
														v360 = cne_r(v314, splat(4294967295u32 as u32));
														v361 = and_r(v331, v360);
														v362 = bic_r(v331, v360);
														v363 = any(&v361);
														if v363 {
															v378 = lda_u64(a3, v361);
															v380 = lda_u32(add64(a3, splat64(24u64 as u64)), v361);
															v385 = lda_u32(add64(v378, mul64(cat_w(add_r(v380, v314), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v361);
															v386 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v361, a0, v385);
															v387 = bsl_w(v361, v386, v123);
															v389 = lda_u32(add64(v387, splat64(344u64 as u64)), v361);
															v390 = bsl_r(v361, v389, v124);
															v392 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v361, v387, v294, sub_r(v390, splat(1u32 as u32)));
															v393 = bsl_w(v361, v392, v354);
															(v396, v397, v398) = (v393, v387, v390);
															break 'b45;
														} else {
															(v396, v397, v398) = (v354, v123, v124);
															break 'b45;
														}
													}
													v399 = any(&v362);
													if v399 {
														v401 = lda_u32(v297, v362);
														v404 = bsl_r(v362, and_r(R(core::array::from_fn(|r| vshlq_u32(v401.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v125);
														v405 = lda_u32(v60, v362);
														v406 = bsl_r(v362, v405, v126);
														v411 = bsl_r(v362, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v406, a5), splat(2u32 as u32)))), v127);
														v414 = lda_u32(add64(a4, cat_w(v411, R([vdupq_n_u32(0); 1]))), v362);
														v416 = i985c5da37faf2a20(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, v80, v225, v404, v414);
														v423 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v362);
														v424 = bsl_r(v362, v423, v128);
														v426 = i2918e3187ff021f6(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, a0, v416, v294, sub_r(v424, splat(1u32 as u32)));
														v427 = bsl_w(v362, v426, v396);
														(v366, v367, v368, v369, v370, v371, v372) = (v427, v397, v398, v404, v406, v411, v424);
														break 'b44;
													} else {
														(v366, v367, v368, v369, v370, v371, v372) = (v396, v397, v398, v125, v126, v127, v128);
														break 'b44;
													}
												} else {
													(v366, v367, v368, v369, v370, v371, v372) = (v354, v123, v124, v125, v126, v127, v128);
													break 'b44;
												}
											}
											v374 = lt64s(v129, v366);
											v375 = and_r(v279, v374);
											v376 = bsl_w(v375, v366, v129);
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v283, v286, v291, v301, v314, v355, v356, v366, v367, v368, v369, v370, v371, v372, v376);
											break 'b14;
										} else {
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
											break 'b14;
										}
									} else {
										(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
										break 'b14;
									}
								} else {
									(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
									break 'b14;
								}
							}
							if v154 {
								v431 = bsl_r(v153, add_r(v104, splat(1u32 as u32)), v104);
								(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v153, v431, v145, v149, v152, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189);
								continue 'l3;
							} else {
								v132 = v189;
								break 'b9;
							}
						} else {
							v132 = v129;
							break 'b9;
						}
					} else {
						v132 = v129;
						break 'b9;
					}
				}
				v133 = add64(v132, splat64((1i64 as i64) as u64));
				v101 = v133;
				break 'b4;
			}
		} else {
			v99 = icc7b674142592192(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v34, v38, v43, v48, v53, a5);
			v101 = v99;
			break 'b4;
		}
	}
	return v101;
}

/// `sort_items`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fa6dcc9a8281d10(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) -> R<1> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v18 = (l64(a0)[first(&v8)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v8, v20);
		v22 = (l64(a1)[first(&v8)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v8, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i78054d33ea983d7a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
				v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
				v32 = and_r(v8, v31);
				v33 = any(&v32);
				if v33 {
					(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
					(v43, v44) = (v32, 0u32);
					break 'b6;
				} else {
					(v43, v44) = (v12, v15);
					break 'b6;
				}
			}
			v45 = bic_r(v8, v43);
			v46 = any(&v45);
			if v46 {
				v48 = lda_u64(a1, v45);
				sta_u32(add64(v48, splat64(8u64 as u64)), v45, splat(0u32 as u32));
				v51 = lda_u64(a1, v45);
				sta_u32(add64(v51, splat64(12u64 as u64)), v45, splat(64u32 as u32));
				sta_u32(add64(v51, splat64(16u64 as u64)), v45, splat(0u32 as u32));
				v56 = lda_u64(a1, v45);
				sta_u32(add64(v56, splat64(24u64 as u64)), v45, splat(64u32 as u32));
				sta_u32(add64(v56, splat64(28u64 as u64)), v45, splat(0u32 as u32));
				v61 = lda_u64(a1, v45);
				sta_u32(add64(v61, splat64(32u64 as u64)), v45, splat(64u32 as u32));
				sta_u32(add64(v61, splat64(36u64 as u64)), v45, splat(0u32 as u32));
				v67 = lda_u32(add64(a0, splat64(204u64 as u64)), v45);
				v68 = bsl_r(v45, v67, splat(v44 as u32));
				v37 = v68;
				break 'b5;
			} else {
				v37 = splat(v44 as u32);
				break 'b5;
			}
		} else {
			v35 = i8001fc7989b94c01(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v18, v22, a2);
			v37 = splat(v35 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `chains_names_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ff0ce786953830a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v174: R<1>;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v206: u32;
	let mut v214: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v255: R<2>;
	let mut v264: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v279: R<1>;
	let mut v277: R<1>;
	let mut v289: u32;
	let mut v280: R<2>;
	let mut v281: u64;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	v24 = k;
	v54 = 0u32;
	v68 = (l64(a3)[first(&v24)] as u64);
	v70 = eq64(a3, splat64(v68 as u64));
	v71 = bic_r(v24, v70);
	v72 = any(&v71);
	if v72 {
		v74 = (cx.fp as u64 + 7936);
		v75 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v77 = (cx.fp as u64 + 40960);
		{ let f = [(v77 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v75 as u64) as *mut u8, 176); }
		{ let f = [(v75 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v74 as u64) as *mut u8, 176); }
		v80 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, a27);
		v82 = ceq_r(v80, splat(4294967295u32 as u32));
		v83 = and_r(v24, v82);
		v84 = bic_r(v24, v83);
		v85 = any(&v84);
		if v85 {
			'b7: {
				v89 = (words1(v80)[first(&v84)] as u32);
				v90 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v84, a5, a3, v89);
				v92 = lda_u32(add64(a3, splat64(12u64 as u64)), v84);
				v97 = bsl_w(v84, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v80, v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v103 = mul64(cat_w(mul_r(v80, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v105 = bsl_w(v84, add64(splat64(a4 as u64), v103), splat64(a4 as u64));
				v107 = bsl_w(v84, add64(splat64(a5 as u64), v103), splat64(a5 as u64));
				v110 = add_r(mul_r(sub_r(splat(a27 as u32), v90), splat(16u32 as u32)), a28);
				v111 = lda_u32(a3, v84);
				v116 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(0u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v84);
				v117 = cge_r(v110, v116);
				v118 = v117;
				v119 = bic_r(v84, v118);
				v120 = any(&v119);
				if v120 {
					v124 = lda_u32(add64(v107, splat64(360u64 as u64)), v119);
					v125 = cne_r(v124, splat(0u32 as u32));
					v126 = v125;
					v127 = bic_r(v119, v126);
					v129 = lda_u32(add64(v107, splat64(364u64 as u64)), v127);
					v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v117);
					v135 = v132;
					break 'b7;
				} else {
					v135 = v117;
					break 'b7;
				}
			}
			v136 = v135;
			v137 = and_r(v84, v136);
			v138 = orr_r(v83, v137);
			v139 = bic_r(v84, v138);
			v140 = any(&v139);
			if v140 {
				v143 = cne_r(v110, splat(0u32 as u32));
				v144 = and_r(v139, v143);
				v145 = orr_r(v138, v144);
				v146 = bic_r(v139, v145);
				v147 = any(&v146);
				if v147 {
					'b15: {
						v151 = lda_u32(add64(v97, splat64(40u64 as u64)), v146);
						v152 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v146, v74, v151);
						v154 = lda_u32(add64(v97, splat64(36u64 as u64)), v146);
						v155 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v146, v74, v154);
						v156 = fla(cx.fp as u64 + 20480, 16);
						v158 = lda_u32(add64(v97, splat64(32u64 as u64)), v146);
						v159 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v146, v74, v158);
						v160 = fla(cx.fp as u64 + 24320, 16);
						zrob((cx.fp as u64 + 24320), &v146, 16);
						{ let i = words1(iota(0)); stj_u64(v146, v159, |j| (((cx.fp as u64 + 24320)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v163 = fla(cx.fp as u64 + 24328, 16);
						v165 = lda_u32(add64(v159, splat64(40u64 as u64)), v146);
						{ let i = words1(iota(0)); stj_u32(v146, v165, |j| (((cx.fp as u64 + 24328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v167 = fla(cx.fp as u64 + 25088, 16);
						cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 24320), &v146, 16);
						v169 = fla(cx.fp as u64 + 20992, 16);
						cpyb((cx.fp as u64 + 20992), (cx.fp as u64 + 25088), &v146, 16);
						cpyb((cx.fp as u64 + 20480), (cx.fp as u64 + 20992), &v146, 16);
						if v147 {
							(v174, v175, v176) = (splat(v54 as u32), 0u32, splat(v54 as u32));
							'l14: loop {
								v177 = fla(cx.fp as u64 + 21760, 24);
								v179 = lda_u32(add64(v155, splat64(332u64 as u64)), v146);
								v180 = bsl_r(v146, v179, v174);
								v182 = add_r(sub_r(v180, splat(24u32 as u32)), splat(v175 as u32));
								v183 = fla(cx.fp as u64 + 22528, 24);
								v184 = (l64(v155)[first(&v146)] as u64);
								i9d416cb6ba80dd3a(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v146, v184, v182);
								v186 = fla(cx.fp as u64 + 26624, 24);
								cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 26624), &v146, 24);
								cpyb((cx.fp as u64 + 21760), (cx.fp as u64 + 22528), &v146, 24);
								v189 = i6d3f32bac17ba758(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v146, v177);
								v190 = i6649d81bc3cefb36(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v146, v156, v177, v189);
								v194 = add64(v152, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v175)) as u64)) as u64));
								v196 = ceq_r(v190, splat(4294967295u32 as u32));
								v197 = and_r(v146, v196);
								v198 = bic_r(v146, v196);
								v200 = bsl_r(v198, v190, bsl_r(v197, splat(0u32 as u32), v176));
								sta_u32(v194, v146, v200);
								if v147 {
									v206 = v175.wrapping_add(1u32);
									if v147 {
										if ((v206 < 24u32)) {
											(v174, v175, v176) = (v180, v206, v200);
											continue 'l14;
										} else {
											break 'b15;
										}
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							}
						} else {
							break 'b15;
						}
					}
					'b23: {
						if v147 {
							(v214, v215, v216) = (0u32, splat(v54 as u32), splat(v54 as u32));
							'l22: loop {
								'b30: {
									if ((v214 != 0u32)) {
										if ((v214 != 111u32)) {
											'b35: {
												v255 = fla(cx.fp as u64 + 22016, 24);
												if ((v214 < 111u32)) {
													v274 = bsl_r(v146, splat(v214.wrapping_sub(1u32) as u32), v215);
													v279 = v274;
													break 'b35;
												} else {
													v277 = bsl_r(v146, splat(v214.wrapping_sub(2u32) as u32), v215);
													v279 = v277;
													break 'b35;
												}
											}
											v280 = fla(cx.fp as u64 + 22784, 24);
											v281 = (l64(v155)[first(&v146)] as u64);
											i9d416cb6ba80dd3a(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v146, v281, v279);
											v283 = fla(cx.fp as u64 + 26624, 24);
											cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 26624), &v146, 24);
											cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 22784), &v146, 24);
											v286 = i6d3f32bac17ba758(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v146, v255);
											v287 = i6649d81bc3cefb36(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v146, v156, v255, v286);
											(v259, v260) = (v287, v279);
											break 'b30;
										} else {
											(v259, v260) = (splat(4294967295u32 as u32), v215);
											break 'b30;
										}
									} else {
										(v259, v260) = (splat(4294967295u32 as u32), v215);
										break 'b30;
									}
								}
								v264 = add64(v152, splat64(((576u32.wrapping_add(4u32.wrapping_mul(v214)) as u64)) as u64));
								v266 = ceq_r(v259, splat(4294967295u32 as u32));
								v267 = and_r(v146, v266);
								v268 = bic_r(v146, v266);
								v270 = bsl_r(v268, v259, bsl_r(v267, splat(0u32 as u32), v216));
								sta_u32(v264, v146, v270);
								if v147 {
									v289 = v214.wrapping_add(1u32);
									if v147 {
										if ((v289 < 156u32)) {
											(v214, v215, v216) = (v289, v260, v270);
											continue 'l22;
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
						} else {
							break 'b23;
						}
					}
					sta_u32(add64(v152, splat64(452u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(456u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(460u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(464u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(468u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(472u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(476u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(480u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(496u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(500u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(508u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(512u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(520u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(528u64 as u64)), v146, splat(0u32 as u32));
					sta_u32(add64(v152, splat64(536u64 as u64)), v146, splat(0u32 as u32));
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
	} else {
		i64c24e6e96a90bd6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v68, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `state_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i300307f5d034b2ba(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v16: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<1>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v16 = splat(0u32 as u32);
			break 'b3;
		} else {
			v9 = fla(cx.fp as u64 + 5888, 80);
			i2cc79c3f942f47ef(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, a0, a1);
			v11 = fla(cx.fp as u64 + 17920, 80);
			cpyb((cx.fp as u64 + 5888), (cx.fp as u64 + 17920), &v0, 80);
			v14 = ld_u32(((cx.fp as u64 + 5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3061d01c521ef5ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: u64;
	let mut v245: u32;
	let mut v247: R<2>;
	let mut v250: u64;
	let mut v251: u32;
	let mut v253: u64;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v275: u32;
	let mut v276: u32;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v286: R<1>;
	let mut v290: R<1>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v303: R<1>;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v340: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v488: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v353: u32;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v400: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v361: R<1>;
	let mut v364: R<2>;
	let mut v408: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v557: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v561: R<1>;
	let mut v567: R<1>;
	let mut v573: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v579: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v432: u32;
	let mut v433: R<2>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v410: R<1>;
	let mut v412: u32;
	let mut v414: R<2>;
	let mut v419: R<2>;
	let mut v420: i32;
	let mut v424: R<1>;
	let mut v449: bool;
	let mut v445: R<1>;
	let mut v586: R<2>;
	let mut v618: R<1>;
	let mut v619: R<2>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v440: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v602: R<1>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v606: R<1>;
	let mut v624: bool;
	let mut v469: u32;
	let mut v470: R<2>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v451: R<1>;
	let mut v454: R<2>;
	let mut v612: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v477: R<1>;
	let mut v636: u32;
	let mut v637: R<2>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v644: R<1>;
	let mut v647: u32;
	let mut v648: u32;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v662: R<1>;
	let mut v668: R<1>;
	let mut v670: R<2>;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v682: R<1>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v699: R<1>;
	let mut v700: R<2>;
	let mut v701: R<1>;
	let mut v702: R<2>;
	let mut v704: R<1>;
	v13 = k;
	v43 = 0u32;
	v72 = (l64(a3)[first(&v13)] as u64);
	v74 = eq64(a3, splat64(v72 as u64));
	v75 = bic_r(v13, v74);
	v76 = any(&v75);
	if v76 {
		v78 = (cx.fp as u64 + 7936);
		v79 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v81 = (cx.fp as u64 + 49664);
		{ let f = [(v81 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v79 as u64) as *mut u8, 176); }
		{ let f = [(v79 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v78 as u64) as *mut u8, 176); }
		v84 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
		v86 = ceq_r(v84, splat(4294967295u32 as u32));
		v87 = and_r(v13, v86);
		v88 = bic_r(v13, v87);
		v89 = any(&v88);
		if v89 {
			'b7: {
				v93 = (words1(v84)[first(&v88)] as u32);
				v94 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v88, a5, a3, v93);
				v96 = lda_u32(add64(a3, splat64(12u64 as u64)), v88);
				v101 = bsl_w(v88, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v84, v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v103 = lda_u32(add64(a3, splat64(16u64 as u64)), v88);
				v107 = bsl_w(v88, add64(splat64(a2 as u64), cat_w(mul_r(v84, v103), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v113 = mul64(cat_w(mul_r(v84, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v115 = bsl_w(v88, add64(splat64(a4 as u64), v113), splat64(a4 as u64));
				v117 = bsl_w(v88, add64(splat64(a5 as u64), v113), splat64(a5 as u64));
				v120 = add_r(mul_r(sub_r(splat(a27 as u32), v94), splat(16u32 as u32)), a28);
				v121 = lda_u32(a3, v88);
				v126 = lda_u32(add64(v115, mul64(cat_w(add_r(splat(0u32 as u32), v121), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v88);
				v127 = cge_r(v120, v126);
				v128 = v127;
				v129 = bic_r(v88, v128);
				v130 = any(&v129);
				if v130 {
					v134 = lda_u32(add64(v117, splat64(360u64 as u64)), v129);
					v135 = cne_r(v134, splat(0u32 as u32));
					v136 = v135;
					v137 = bic_r(v129, v136);
					v139 = lda_u32(add64(v117, splat64(364u64 as u64)), v137);
					v142 = bsl_r(v129, orr_r(v135, cne_r(v139, splat(0u32 as u32))), v127);
					v145 = v142;
					break 'b7;
				} else {
					v145 = v127;
					break 'b7;
				}
			}
			v146 = v145;
			v147 = and_r(v88, v146);
			v148 = orr_r(v87, v147);
			v149 = bic_r(v88, v148);
			v150 = any(&v149);
			if v150 {
				v153 = lda_u32(add64(v101, splat64(0u64 as u64)), v149);
				v154 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v153);
				v156 = lda_u32(add64(v101, splat64(8u64 as u64)), v149);
				v157 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v156);
				v159 = lda_u32(add64(v101, splat64(12u64 as u64)), v149);
				v160 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v159);
				v162 = lda_u32(add64(v101, splat64(52u64 as u64)), v149);
				v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v162);
				v165 = lda_u32(add64(v101, splat64(4u64 as u64)), v149);
				v166 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v165);
				v168 = lda_u32(add64(v101, splat64(16u64 as u64)), v149);
				v169 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v168);
				v170 = add64(v166, splat64(324u64 as u64));
				v171 = lda_u32(v170, v149);
				v178 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v171, v120), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v149);
				v181 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v178.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v182 = and_r(v149, v181);
				v183 = orr_r(v148, v182);
				v184 = bic_r(v149, v183);
				v185 = any(&v184);
				if v185 {
					v188 = lda_u32(v107, v184);
					v190 = lda_u32(add64(v107, splat64(12u64 as u64)), v184);
					v191 = (words1(v188)[first(&v184)] as u32);
					v192 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v184, v154, v163, v166, v120, v191);
					v193 = (words1(v190)[first(&v184)] as u32);
					v194 = ie094f5493c6b5387(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v184, v154, v163, v166, v120, v191, v193);
					v195 = cne_r(v194, splat(4294967295u32 as u32));
					v197 = and_r(v195, cne_r(v194, splat(4294967294u32 as u32)));
					v199 = and_r(v197, cne_r(v194, splat(4294967293u32 as u32)));
					v203 = ceq_r(and_r(v199, cne_r(v194, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v204 = and_r(v184, v203);
					v205 = orr_r(v183, v204);
					v206 = bic_r(v184, v205);
					v207 = any(&v206);
					if v207 {
						'b16: {
							v210 = lda_u32(v170, v206);
							v217 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v210, v120), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v206);
							v218 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v154, v217, v188);
							v219 = and_r(v178, splat(268435455u32 as u32));
							v223 = lda_u32(add64(v154, cat_w(add_r(v218, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v206);
							v224 = fla(cx.fp as u64 + 23552, 48);
							v225 = add64(v101, splat64(56u64 as u64));
							v226 = lda_u32(v225, v206);
							v227 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v78, v226);
							v228 = add64(v101, splat64(60u64 as u64));
							v229 = lda_u32(v228, v206);
							v230 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v78, v229);
							v231 = fla(cx.fp as u64 + 25088, 48);
							v232 = (l64(v227)[first(&v206)] as u64);
							v234 = eq64(v227, splat64(v232 as u64));
							v235 = bic_r(v206, v234);
							v236 = (l64(v230)[first(&v206)] as u64);
							v238 = eq64(v230, splat64(v236 as u64));
							v239 = bic_r(v206, v238);
							v240 = orr_r(v235, v239);
							v241 = any(&v240);
							if v241 {
								v244 = (l64(v101)[first(&v206)] as u64);
								v245 = (words1(v190)[first(&v206)] as u32);
								ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v244, v227, v230, 5u32, v245, 2u32);
								v247 = fla(cx.fp as u64 + 35840, 48);
								cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 35840), &v206, 48);
								break 'b16;
							} else {
								v250 = (l64(v101)[first(&v206)] as u64);
								v251 = (words1(v190)[first(&v206)] as u32);
								i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v250, v232, v236, 5u32, v251, 2u32);
								v253 = (cx.fp as u64 + 35840);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v253 as u64); 16], &v206, 48);
								break 'b16;
							}
						}
						'b21: {
							cpyb((cx.fp as u64 + 23552), (cx.fp as u64 + 25088), &v206, 48);
							v258 = add_r(mul_r(v190, splat(8u32 as u32)), v194);
							v260 = lda_u32(add64(v163, splat64(324u64 as u64)), v206);
							v266 = lda_u32(add64(v163, cat_w(add_r(add_r(v260, mul_r(splat(128u32 as u32), v258)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v206);
							v267 = cne_r(v266, splat(0u32 as u32));
							v268 = (words1(v188)[first(&v206)] as u32);
							v269 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v154, v163, v166, v120, v268);
							v271 = cne_r(v269, splat(4294967295u32 as u32));
							v272 = and_r(v206, v271);
							v273 = any(&v272);
							if v273 {
								v275 = (words1(v188)[first(&v272)] as u32);
								v276 = (words1(v190)[first(&v272)] as u32);
								v277 = i0ab91415733565b6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v272, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v169, v120, v275, v276);
								v279 = ceq_r(v277, splat(4294967295u32 as u32));
								v280 = and_r(v272, v279);
								v281 = orr_r(v205, v280);
								v282 = bic_r(v272, v281);
								v283 = any(&v282);
								if v283 {
									'b27: {
										v290 = mul_r(splat(4u32 as u32), v277);
										v296 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
										v297 = cat_w(v296, R([vdupq_n_u32(0); 1]));
										v303 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
										v306 = add64(v297, sx64(v303));
										v307 = cne_r(v219, splat(268435455u32 as u32));
										v310 = and_r(v307, cne_r(v219, splat(268435454u32 as u32)));
										v311 = and_r(v282, v310);
										v312 = any(&v311);
										if v312 {
											v319 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v194), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v311);
											v320 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v311, v78, v319);
											(v338, v339) = (v311, splat(0u32 as u32));
											'l26: loop {
												'b38: {
													v340 = any(&v338);
													if v340 {
														v348 = clt_r(v339, v223);
														v349 = and_r(v338, v348);
														v350 = any(&v349);
														if v350 {
															v353 = (words1(v339)[first(&v349)] as u32);
															v354 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v349, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v353);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v349, v320, v219, v339, v354);
															v356 = bic_r(v349, v281);
															v357 = any(&v356);
															if v357 {
																v361 = bsl_r(v356, add_r(v339, splat(1u32 as u32)), v339);
																(v338, v339) = (v356, v361);
																continue 'l26;
															} else {
																break 'b38;
															}
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												}
												'b50: {
													v342 = bic_r(v311, v281);
													v343 = v267;
													v344 = and_r(v342, v343);
													v345 = any(&v344);
													if v345 {
														v364 = i2fa30ab67d3014e6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v344, splat64(v78 as u64), v154, v163, v224, v166, v120);
														i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v344, v320, v219, v223, v364);
														break 'b50;
													} else {
														break 'b50;
													}
												}
												v369 = eq64(v297, splat64((0i64 as i64) as u64));
												v370 = bic_r(v342, v369);
												v372 = bsl_r(v370, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v374 = lda_u64(add64(v320, splat64(600u64 as u64)), v342);
												v379 = add64(v320, add64(v374, cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 1]))));
												v380 = v372;
												sta_u32(v379, v342, v380);
												ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v342, v320, v219, v380);
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
									v328 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
									v329 = eq64(v297, v306);
									v332 = orr_r(v329, ceq_r(v328, splat(268435455u32 as u32)));
									v333 = and_r(v282, v332);
									v334 = orr_r(v281, v333);
									v335 = bic_r(v282, v334);
									v336 = any(&v335);
									if v336 {
										'b47: {
											v384 = (words1(v188)[first(&v335)] as u32);
											v385 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v335, v154, v163, v166, v120, v384);
											v390 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v385), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v335);
											v391 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v335, v78, v390);
											v393 = lt64s(splat64((0i64 as i64) as u64), v297);
											v394 = and_r(v335, v393);
											v395 = any(&v394);
											if v395 {
												(v406, v407) = (v394, splat(0u32 as u32));
												'l46: loop {
													'b60: {
														v408 = any(&v406);
														if v408 {
															v427 = clt_r(v407, v223);
															v428 = and_r(v406, v427);
															v429 = any(&v428);
															if v429 {
																v432 = (words1(v407)[first(&v428)] as u32);
																v433 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v428, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v432);
																i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v428, v391, v328, v407, v433);
																v435 = bic_r(v428, v334);
																v436 = any(&v435);
																if v436 {
																	v440 = bsl_r(v435, add_r(v407, splat(1u32 as u32)), v407);
																	(v406, v407) = (v435, v440);
																	continue 'l46;
																} else {
																	break 'b60;
																}
															} else {
																break 'b60;
															}
														} else {
															break 'b60;
														}
													}
													v410 = bic_r(v394, v334);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v410, v391, v328, v223, v297);
													v412 = ((-1i64 as i32) as u32);
													v414 = lda_u64(add64(v391, splat64(600u64 as u64)), v410);
													v419 = add64(v391, add64(v414, cat_w(mul_r(splat(4u32 as u32), v328), R([vdupq_n_u32(0); 1]))));
													v420 = (v412 as i32);
													sta_u32(v419, v410, splat(v420 as u32));
													ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v410, v391, v328, splat(v420 as u32));
													v424 = bsl_r(v410, add_r(v328, splat(1u32 as u32)), v328);
													v400 = v424;
													break 'b47;
												}
											} else {
												v400 = v328;
												break 'b47;
											}
										}
										'b62: {
											v402 = lt64s(splat64((0i64 as i64) as u64), v306);
											v403 = and_r(v335, v402);
											v404 = any(&v403);
											if v404 {
												(v447, v448) = (v403, splat(0u32 as u32));
												'l61: loop {
													'b75: {
														v449 = any(&v447);
														if v449 {
															v464 = clt_r(v448, v223);
															v465 = and_r(v447, v464);
															v466 = any(&v465);
															if v466 {
																v469 = (words1(v448)[first(&v465)] as u32);
																v470 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v465, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v469);
																i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v465, v391, v400, v448, v470);
																v472 = bic_r(v465, v334);
																v473 = any(&v472);
																if v473 {
																	v477 = bsl_r(v472, add_r(v448, splat(1u32 as u32)), v448);
																	(v447, v448) = (v472, v477);
																	continue 'l61;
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
													v451 = bic_r(v403, v334);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v451, v391, v400, v223, v306);
													v454 = lda_u64(add64(v391, splat64(600u64 as u64)), v451);
													sta_u32(add64(v391, add64(v454, cat_w(mul_r(splat(4u32 as u32), v400), R([vdupq_n_u32(0); 1])))), v451, splat((1i64 as i32) as u32));
													ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v451, v391, v400, splat((1i64 as i32) as u32));
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										v445 = orr_r(v334, v335);
										v286 = v445;
										break 'b21;
									} else {
										v286 = v334;
										break 'b21;
									}
								} else {
									v286 = v281;
									break 'b21;
								}
							} else {
								v286 = v205;
								break 'b21;
							}
						}
						v287 = bic_r(v206, v286);
						v288 = any(&v287);
						if v288 {
							v481 = ceq_r(v219, splat(268435455u32 as u32));
							v482 = and_r(v287, v481);
							v483 = orr_r(v286, v482);
							v484 = bic_r(v287, v483);
							v485 = any(&v484);
							if v485 {
								'b41: {
									v488 = lda_u32(v170, v484);
									v495 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v488, v120), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v484);
									v497 = v495;
									v498 = v267;
									v499 = and_r(v484, v498);
									v500 = fla(cx.fp as u64 + 23584, 48);
									v501 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
									v503 = and_r(v267, cne_r(v501, splat(0u32 as u32)));
									v504 = v503;
									v505 = and_r(v484, v504);
									v506 = any(&v505);
									if v506 {
										v509 = fla(cx.fp as u64 + 27392, 128);
										v510 = ib6f24230e7253e04(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v505, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v509);
										break 'b41;
									} else {
										break 'b41;
									}
								}
								'b57: {
									v513 = v497;
									v515 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v513.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v516 = and_r(v484, v515);
									v517 = any(&v516);
									if v517 {
										'b63: {
											v519 = lda_u32(v225, v516);
											v520 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v516, v78, v519);
											v521 = i8077e3c64521d566(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v516, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v192);
											v522 = mul_r(splat(8u32 as u32), v219);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, v192);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, v521);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(268435455u32 as u32));
											v551 = add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
											v552 = and_r(v516, v504);
											v553 = bic_r(v516, v504);
											v554 = any(&v552);
											if v554 {
												v561 = mul_r(splat(8u32 as u32), v192);
												v567 = lda_u32(add64(v163, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v561, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v552);
												v573 = lda_u32(add64(v163, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v561, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v552);
												v575 = ia036021d7ec5c288(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, v78, v567, v521, sub_r(v573, splat(1u32 as u32)));
												v576 = lo::<1, 2>(v575);
												v579 = v576;
												break 'b63;
											} else {
												v579 = splat(v43 as u32);
												break 'b63;
											}
										}
										'b76: {
											sta_u32(v551, v516, bsl_r(v553, splat(0u32 as u32), v579));
											v586 = add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
											sta_u32(v586, v516, bsl_r(v553, splat(0u32 as u32), splat(1u32 as u32)));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											if v554 {
												v602 = lda_u32(v228, v552);
												v603 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, v78, v602);
												v604 = fla(cx.fp as u64 + 27392, 128);
												v606 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i4877eccb6480ccb5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, splat64(v78 as u64), v163, v224, v603, v194, v604, v223, splat(if false { u32::MAX } else { 0 }), orr_r(v606, add_r(v219, splat(1u32 as u32))));
												break 'b76;
											} else {
												break 'b76;
											}
										}
										v612 = orr_r(v483, v516);
										v557 = v612;
										break 'b57;
									} else {
										v557 = v483;
										break 'b57;
									}
								}
								v558 = bic_r(v484, v557);
								v559 = any(&v558);
								if v559 {
									v618 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v194), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v558);
									v619 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v558, v78, v618);
									(v622, v623) = (v558, splat(0u32 as u32));
									'l72: loop {
										'b83: {
											v624 = any(&v622);
											if v624 {
												v631 = clt_r(v623, v223);
												v632 = and_r(v622, v631);
												v633 = any(&v632);
												if v633 {
													v636 = (words1(v623)[first(&v632)] as u32);
													v637 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v632, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v636);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v632, v619, v219, v623, v637);
													v639 = bic_r(v632, v557);
													v640 = any(&v639);
													if v640 {
														v644 = bsl_r(v639, add_r(v623, splat(1u32 as u32)), v623);
														(v622, v623) = (v639, v644);
														continue 'l72;
													} else {
														break 'b83;
													}
												} else {
													break 'b83;
												}
											} else {
												break 'b83;
											}
										}
										'b88: {
											v626 = and_r(v558, v498);
											v627 = bic_r(v558, v498);
											v628 = any(&v626);
											if v628 {
												v647 = (words1(v188)[first(&v626)] as u32);
												v648 = (words1(v190)[first(&v626)] as u32);
												v649 = i86f2dd5ef38c4d1e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v154, v163, v166, v120, v647, v648);
												v650 = i884ed138d57c8f01(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v169, v120, v218, v649, v647, v648);
												v653 = v650;
												break 'b88;
											} else {
												v653 = splat(v43 as u32);
												break 'b88;
											}
										}
										'b91: {
											v654 = bsl_r(v627, splat(4294967295u32 as u32), v653);
											if v628 {
												v662 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v654), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v626);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v619, v219, v223, cat_w(sub_r(splat(4294967295u32 as u32), v662), R([vdupq_n_u32(0); 1])));
												break 'b91;
											} else {
												break 'b91;
											}
										}
										'b94: {
											v668 = v513;
											v670 = lda_u64(add64(v619, splat64(600u64 as u64)), v558);
											v675 = add64(v619, add64(v670, cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 1]))));
											v676 = v668;
											sta_u32(v675, v558, v676);
											ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v558, v619, v219, v676);
											v679 = and_r(v558, v504);
											v680 = any(&v679);
											if v680 {
												v682 = lda_u32(v228, v679);
												v683 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, v78, v682);
												v684 = fla(cx.fp as u64 + 27392, 128);
												v685 = i8077e3c64521d566(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v192);
												v686 = cne_r(v685, splat(4294967295u32 as u32));
												v687 = R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i4877eccb6480ccb5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, splat64(v78 as u64), v163, v224, v683, v194, v684, v223, v686, orr_r(v687, add_r(v219, splat(1u32 as u32))));
												break 'b94;
											} else {
												break 'b94;
											}
										}
										v695 = and_r(v503, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v513.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v696 = and_r(v558, v695);
										v697 = any(&v696);
										if v697 {
											v699 = lda_u32(v228, v696);
											v700 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v78, v699);
											v701 = lda_u32(v225, v696);
											v702 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v78, v701);
											v704 = lda_u32(add64(v702, splat64(360u64 as u64)), v696);
											ib5bd39bcad519a13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v700, v704, v194, v619, v219);
											return ;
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
			return ;
		}
	} else {
		i2f807048c8697e68(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v72, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30b6921c3d82564d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30c6e2184892dbae(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b5: {
		v0 = k;
		v7 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v27 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-3))));
				v33 = lda_u32(add64(a1, splat64(28u64 as u64)), v30);
				v36 = and_r(v28, ceq_r(v31, v33));
				v37 = and_r(v0, v36);
				v38 = bic_r(v0, v36);
				v39 = any(&v37);
				if v39 {
					v45 = and_r(v27, splat(7));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(v7 as u32);
					break 'b6;
				}
			}
			v49 = bsl_r(v38, splat(4294967295u32 as u32), v48);
			v43 = v49;
			break 'b5;
		} else {
			v41 = id687ab86a2f283ec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30d0b6efbffa2ea9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, a3);
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31586aae9a52ea90(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		i92231ef2c64d5e02(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `member_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i315fb0eab477fe60(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v130: bool;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v132: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 1]));
				v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
				v33 = and_r(v3, v32);
				v34 = any(&v33);
				if v34 {
					v40 = add64(a1, splat64(16u64 as u64));
					v41 = lda_u64(v40, v33);
					v42 = lda_u64(v40, v33);
					v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v33);
					v46 = i23eddca8be20f964(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
					v48 = lo::<1, 2>(v46);
					(v51, v52) = (v33, v48);
					break 'b6;
				} else {
					(v51, v52) = (v7, splat(v10 as u32));
					break 'b6;
				}
			}
			v53 = bic_r(v3, v51);
			v54 = any(&v53);
			if v54 {
				'b11: {
					v56 = lda_u64(a1, v53);
					v57 = id9dc8e3bd3ac843c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = i2d3fc037d43fe222(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v60, v64, a2);
						v67 = bsl_r(v60, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v58);
						v70 = v67;
						break 'b11;
					} else {
						v70 = v58;
						break 'b11;
					}
				}
				v71 = v70;
				v72 = and_r(v53, v71);
				v73 = bsl_r(v72, splat(4294967295u32 as u32), v52);
				v74 = orr_r(v51, v72);
				v75 = bic_r(v53, v74);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = fla(cx.fp as u64 + 8448, 352);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla(cx.fp as u64 + 19712, 352);
						v85 = (l64(a0)[first(&v75)] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75)] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							i27fc84ca220b04a7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v75, a0, v80, v81, a2, v83);
							v98 = fla(cx.fp as u64 + 50688, 352);
							cpyb((cx.fp as u64 + 19712), (cx.fp as u64 + 50688), &v75, 352);
							break 'b16;
						} else {
							i781d9b3a2ff50e36(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v75, v85, v80, v89, a2, v83);
							v102 = fla(cx.fp as u64 + 50688, 352);
							cpyb((cx.fp as u64 + 19712), (cx.fp as u64 + 50688), &v75, 352);
							break 'b16;
						}
					}
					cpyb((cx.fp as u64 + 8448), (cx.fp as u64 + 19712), &v75, 352);
					v106 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v75, v78);
					(v108, v109, v110, v111) = (v75, v106, v74, v73);
					'l17: loop {
						'b22: {
							v112 = any(&v108);
							if v112 {
								v120 = cne_r(v109, splat(4294967295u32 as u32));
								v121 = and_r(v108, v120);
								v122 = any(&v121);
								if v122 {
									(v127, v128, v129) = (v121, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
									'l23: loop {
										'b28: {
											v130 = any(&v127);
											if v130 {
												v141 = lda_u32(v82, v127);
												v144 = and_r(clt_r(v128, v141), v129);
												v145 = and_r(v127, v144);
												v146 = any(&v145);
												if v146 {
													v150 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v145, add64(v78, splat64(184u64 as u64)), v109, v128);
													v151 = lda_u64(a1, v145);
													v152 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v145, v151, a2, v128);
													v154 = bsl_r(v145, eq64(v150, v152), v129);
													v155 = bic_r(v145, v110);
													v156 = any(&v155);
													if v156 {
														v160 = bsl_r(v155, add_r(v128, splat(1u32 as u32)), v128);
														(v127, v128, v129) = (v155, v160, v154);
														continue 'l23;
													} else {
														v132 = v154;
														break 'b28;
													}
												} else {
													v132 = v129;
													break 'b28;
												}
											} else {
												v132 = v129;
												break 'b28;
											}
										}
										v133 = bic_r(v121, v110);
										v134 = v132;
										v135 = and_r(v133, v134);
										v136 = bsl_r(v135, v109, v111);
										v137 = orr_r(v110, v135);
										v138 = bic_r(v121, v137);
										v139 = any(&v138);
										if v139 {
											v163 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v138, v78);
											v164 = bsl_r(v138, v163, v109);
											(v108, v109, v110, v111) = (v138, v164, v137, v136);
											continue 'l17;
										} else {
											(v114, v115) = (v137, v136);
											break 'b22;
										}
									}
								} else {
									(v114, v115) = (v110, v111);
									break 'b22;
								}
							} else {
								(v114, v115) = (v110, v111);
								break 'b22;
							}
						}
						v116 = bic_r(v75, v114);
						v117 = bsl_r(v116, splat(4294967295u32 as u32), v115);
						v38 = v117;
						break 'b5;
					}
				} else {
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v52;
				break 'b5;
			}
		} else {
			v36 = i4d255afe6c0911eb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `delta_set_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3162c420fef433e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(16u32).wrapping_sub(1u32).checked_div(16u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i316379b510c665fd(cx: Cx) {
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
	i700033dd2834b686(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}


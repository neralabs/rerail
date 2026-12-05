//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xown`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f0a0046b409592f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = add64(a0, splat64(184u64 as u64));
				v19 = lda_u64(v18, v0);
				v20 = add64(a0, splat64(176u64 as u64));
				v21 = lda_u64(v20, v0);
				v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
				v26 = i12db7c124e0f3a5f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v19, v25);
				v27 = ceq_r(v26, splat(4294967295u32 as u32));
				v28 = v27;
				v29 = bic_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v36 = lda_u64(v20, v29);
					v40 = lda_u32(add64(v36, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v29);
					v44 = bsl_r(v29, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v27);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v27;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = bic_r(v0, v48);
			v50 = any(&v49);
			if v50 {
				v52 = lda_u64(v18, v49);
				v54 = i88190622a4da30e0(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v49, v52, add64(a0, splat64(208u64 as u64)), v26);
				v56 = bsl_r(v49, cne_r(v54, splat(4294967295u32 as u32)), v47);
				v34 = v56;
				break 'b5;
			} else {
				v34 = v47;
				break 'b5;
			}
		} else {
			v32 = ie9279617a7034eff(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f21cbd76d86c2a3(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v9 = false;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla((cx.fp as u64).wrapping_add(768), 4);
			v18 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			{ let i = words1(iota(0)); stj_u32(v2, v18, |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v25, v26, v27, v28) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v34 = fla((cx.fp as u64).wrapping_add(1024), 4);
						v35 = i7cd21c528e97d4b0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v25, a0, v16, v34);
						v36 = bsl_r(v25, v35, v26);
						v38 = cne_r(v35, splat(0u32 as u32));
						v39 = and_r(v25, v38);
						v40 = any(&v39);
						if v40 {
							v44 = ceq_r(v36, splat(4294967295u32 as u32));
							v45 = and_r(v39, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v27);
							v47 = orr_r(v28, v45);
							v48 = bic_r(v39, v47);
							(v25, v26, v27, v28) = (v48, v36, v46, v47);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v31 = bic_r(v2, v28);
				v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
				v23 = v32;
				break 'b4;
			}
		} else {
			v21 = ibb15e2dfbb4d9512(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f80d778df47461d(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u64;
	let mut v14: bool;
	let mut v17: bool;
	let mut v20: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v39: u64;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = (cx.fp as u64).wrapping_add(3072);
		v8 = (cx.fp as u64).wrapping_add(11008);
		i175d3a475b5ea721(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
		v10 = (cx.fp as u64).wrapping_add(40960);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 248);
		core::ptr::copy((v8 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		v13 = if76c5c0243acb744(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		v14 = (v13 >= 2u64);
		if v14 {
			v17 = (((a1 as u64)) <= v13);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v14;
			break 'b3;
		}
	}
	'b8: {
		v21 = splat(if v20 { u32::MAX } else { 0 });
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v25 = (cx.fp as u64).wrapping_add(19200);
			v26 = (cx.fp as u64).wrapping_add(21248);
			i9cfb18ac134a8664(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v22, v7, a1);
			v28 = (cx.fp as u64).wrapping_add(38912);
			core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
			core::ptr::copy((v26 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
			v31 = (((v25 as u64)) as *const u32).read_unaligned();
			if ((v31 == 5u32)) {
				v39 = (cx.fp as u64).wrapping_add(23552);
				core::ptr::copy((v25 as u64) as *const u8, (v39 as u64) as *mut u8, 64);
				v35 = v22;
				break 'b8;
			} else {
				v35 = v5;
				break 'b8;
			}
		} else {
			v35 = v5;
			break 'b8;
		}
	}
	v36 = bic_r(v1, v35);
	v37 = any(&v36);
	if v37 {
		v43 = (cx.fp as u64).wrapping_add(19200);
		i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v36, v7);
		v45 = (cx.fp as u64).wrapping_add(38400);
		core::ptr::copy((v45 as u64) as *const u8, (v43 as u64) as *mut u8, 64);
		v47 = (cx.fp as u64).wrapping_add(23552);
		core::ptr::copy((v43 as u64) as *const u8, (v47 as u64) as *mut u8, 64);
		return ;
	} else {
		return ;
	}
}

/// `po_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fb9c5a2a91658b1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: i64;
	let mut v9: i64;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	v0 = k;
	v7 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v9 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v10 = ia81b5224ae3d4b7d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v7, v9, a2);
	v11 = ibd57bf154af6778e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10);
	v12 = i5c15224620eab1ec(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10);
	v13 = i79329d8b6ee26fab(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v7, v9, v11, v12);
	return v13;
}

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fe0412e56ce183d(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v13: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v170: u32;
	let mut v171: bool;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v141: R<2>;
	let mut v150: R<2>;
	let mut v151: i64;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v183: u32;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: u32;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v212: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: u64;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v255: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v257: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v295: R<2>;
	let mut v297: u64;
	let mut v301: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v308: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v312: R<2>;
	let mut v313: i64;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v323: R<2>;
	let mut v327: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v360: R<1>;
	let mut v529: bool;
	let mut v332: u64;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v367: bool;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v511: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v375: u32;
	let mut v376: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v417: u32;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v408: R<1>;
	let mut v425: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: u64;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v452: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v507: R<1>;
	let mut v491: u32;
	let mut v475: R<2>;
	let mut v468: R<2>;
	let mut v469: u32;
	let mut v476: R<2>;
	let mut v477: u32;
	let mut v478: R<2>;
	let mut v485: u32;
	let mut v489: R<1>;
	let mut v470: R<2>;
	let mut v471: i64;
	let mut v473: R<2>;
	let mut v497: u32;
	let mut v500: u32;
	'b3: {
		v13 = k;
		v43 = fla((cx.fp as u64).wrapping_add(512), 80);
		v44 = fla((cx.fp as u64).wrapping_add(3072), 80);
		if638b58d2263850a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
		v46 = fla((cx.fp as u64).wrapping_add(17408), 80);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
		v49 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v13) & 7] as *const u8, (v49 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
		v53 = a0.wrapping_add(316u64);
		v54 = fla((cx.fp as u64).wrapping_add(564), 80);
		v55 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
		(((v53 as u64)) as *mut u32).write_unaligned((words1(v55)[last(&v13)] as u32));
		v57 = a0.wrapping_add(328u64);
		v58 = fla((cx.fp as u64).wrapping_add(556), 80);
		v59 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v13)] as u32));
		v61 = a0.wrapping_add(332u64);
		v62 = fla((cx.fp as u64).wrapping_add(560), 80);
		v63 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		(((v61 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v13)] as u32));
		v65 = a0.wrapping_add(320u64);
		(((v65 as u64)) as *mut u32).write_unaligned(2u32);
		v67 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		v69 = ceq_r(v67, v68);
		v70 = v69;
		v71 = bic_r(v13, v70);
		v72 = a0.wrapping_add(304u64);
		v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
		v74 = (v73 == 0u32);
		if v74 {
			v77 = (((base_on(&v71, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v79 = bsl_r(v71, splat(if ((v77 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v74 { u32::MAX } else { 0 }));
			v82 = v79;
			break 'b3;
		} else {
			v82 = splat(if v74 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v84 = orr_r(v69, v82);
	v85 = and_r(v13, v84);
	v86 = bic_r(v13, v85);
	v87 = any(&v86);
	if v87 {
		'b10: {
			v89 = fla((cx.fp as u64).wrapping_add(576), 80);
			v90 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v91 = v90;
			v92 = and_r(v86, v91);
			v93 = any(&v92);
			if v93 {
				v96 = (((v72 as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					v104 = orr_r(v85, v92);
					v100 = v104;
					break 'b10;
				} else {
					if v93 {
						'b19: {
							v107 = a0.wrapping_add(280u64);
							v108 = (((v107 as u64)) as *const u64).read_unaligned();
							if ((((((v108.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v115 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
								v116 = (((v107 as u64)) as *const u64).read_unaligned();
								v124 = lda_u64(add64(v115, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v116.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v92);
								v127 = v124;
								break 'b19;
							} else {
								v127 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v129 = eq64(v127, splat64(0u64 as u64));
						v130 = and_r(v92, v129);
						v131 = orr_r(v85, v130);
						v132 = bic_r(v92, v131);
						v133 = any(&v132);
						if v133 {
							v135 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v137 = lda_u32(add64(v135, splat64(632u64 as u64)), v132);
							(((v65 as u64)) as *mut u32).write_unaligned(3u32);
							v139 = a0.wrapping_add(344u64);
							v141 = v127;
							(((v139 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v141, mul64(splat64(4u64 as u64), add64(cat_w(v137, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v132)] as u64));
							v150 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v151 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v132, a0, 0u32);
							v164 = lda_u32(add64(v150, add64(v127, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v151 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v137)), R([vdupq_n_u32(0); 1])))), v132);
							(((v57 as u64)) as *mut u32).write_unaligned((words1(v164)[last(&v132)] as u32));
							(((v61 as u64)) as *mut u32).write_unaligned(0u32);
							v167 = orr_r(v131, v132);
							v100 = v167;
							break 'b10;
						} else {
							v100 = v131;
							break 'b10;
						}
					} else {
						v100 = v85;
						break 'b10;
					}
				}
			} else {
				v100 = v85;
				break 'b10;
			}
		}
		v101 = bic_r(v86, v100);
		v102 = any(&v101);
		if v102 {
			'b20: {
				v170 = (((v72 as u64)) as *const u32).read_unaligned();
				v171 = (v170 != 0u32);
				if v171 {
					v174 = i24ed63cc0834dddb(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v101, a0, a1);
					v175 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
					v178 = v175;
					break 'b20;
				} else {
					v178 = splat(if v171 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v179 = v178;
				v180 = and_r(v101, v179);
				v181 = any(&v180);
				if v181 {
					v183 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v183);
					v185 = orr_r(v100, v180);
					v188 = v185;
					break 'b25;
				} else {
					v188 = v100;
					break 'b25;
				}
			}
			v189 = bic_r(v101, v188);
			v190 = any(&v189);
			if v190 {
				v192 = ibb0f333e1aa561c9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v189, splat64(a0 as u64), v43);
				v193 = v192;
				v194 = and_r(v189, v193);
				v195 = orr_r(v188, v194);
				v196 = bic_r(v189, v195);
				v197 = any(&v196);
				if v197 {
					v200 = (((v72 as u64)) as *const u32).read_unaligned();
					if ((v200 == 0u32)) {
						return ;
					} else {
						if v197 {
							(v208, v209) = (v196, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v210 = any(&v208);
									if v210 {
										'b40: {
											v212 = (((v72 as u64)) as *const u32).read_unaligned();
											v213 = clt_r(v209, splat(v212 as u32));
											v214 = v213;
											v215 = and_r(v208, v214);
											v216 = fla((cx.fp as u64).wrapping_add(568), 80);
											v217 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
											v219 = and_r(v213, clt_r(v209, v217));
											v220 = v219;
											v221 = and_r(v208, v220);
											v222 = any(&v221);
											if v222 {
												v225 = fla((cx.fp as u64).wrapping_add(536), 80);
												v226 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
												v229 = lda_u8(add64(v226, cat_w(v209, R([vdupq_n_u32(0); 1]))), v221);
												v230 = v229;
												v232 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v239 = bsl_r(v221, ceq_r(v230, and_r((lo::<1, 2>(shrv64(splat64(v232 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v209), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v219);
												v242 = v239;
												break 'b40;
											} else {
												v242 = v219;
												break 'b40;
											}
										}
										v243 = v242;
										v244 = and_r(v208, v243);
										v245 = any(&v244);
										if v245 {
											v248 = bsl_r(v244, add_r(v209, splat(1u32 as u32)), v209);
											v249 = bic_r(v244, v195);
											(v208, v209) = (v249, v248);
											continue 'l34;
										} else {
											(v252, v253, v254) = (v196, splat(0u32 as u32), v195);
											break 'b39;
										}
									} else {
										(v252, v253, v254) = (v196, splat(0u32 as u32), v195);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v255 = any(&v252);
										if v255 {
											v261 = clt_r(v253, splat(2u32 as u32));
											v262 = v261;
											v263 = and_r(v252, v262);
											v264 = (((base_on(&v263, (v72 as u64)) as u64)) as *const u32).read_unaligned();
											v267 = and_r(v261, clt_r(v209, splat(v264 as u32)));
											v268 = and_r(v252, v267);
											v269 = any(&v268);
											if v269 {
												'b54: {
													v272 = ceq_r(v253, splat(1u32 as u32));
													v273 = v272;
													v274 = and_r(v268, v273);
													v275 = (((base_on(&v274, (v72 as u64)) as u64)) as *const u32).read_unaligned();
													v277 = and_r(v272, splat(if ((v275 == 1u32)) { u32::MAX } else { 0 }));
													v278 = v277;
													v279 = and_r(v268, v278);
													v280 = fla((cx.fp as u64).wrapping_add(544), 80);
													v281 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
													v283 = and_r(v277, ne64(v281, splat64(0u64 as u64)));
													v284 = v283;
													v285 = and_r(v268, v284);
													v286 = fla((cx.fp as u64).wrapping_add(552), 80);
													v287 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
													v290 = and_r(v283, cne_r(v287, splat(2u32 as u32)));
													v291 = and_r(v268, v290);
													v292 = any(&v291);
													if v292 {
														v295 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
														v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v301 = i5296aa4eb0c132ee(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v291, v295, splat(((((v297.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v303 = ne64(v301, splat64(0u64 as u64));
														v304 = and_r(v291, v303);
														v305 = any(&v304);
														if v305 {
															'b62: {
																v312 = fla((cx.fp as u64).wrapping_add(6400), 8);
																v313 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, a0, 0u32);
																v314 = fla((cx.fp as u64).wrapping_add(6656), 8);
																v315 = (l64(v301)[first(&v304) & 7] as u64);
																v317 = eq64(v301, splat64(v315 as u64));
																v318 = bic_r(v304, v317);
																v319 = any(&v318);
																if v319 {
																	i24b9d1c835c8b5d1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, v301, splat64(v313 as u64));
																	v323 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v304, 8);
																	break 'b62;
																} else {
																	i6d9bd31146c082b1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, v315, v313);
																	v327 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v304, 8);
																	break 'b62;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v304, 8);
															(((v65 as u64)) as *mut u32).write_unaligned(5u32);
															v332 = a0.wrapping_add(340u64);
															v334 = add64(v301, splat64(136u64 as u64));
															v335 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
															v337 = sub64(v334, v335);
															(((v332 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v337); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v304)] as u32));
															v341 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v57 as u64)) as *mut u32).write_unaligned((words1(v341)[last(&v304)] as u32));
															v343 = fla((cx.fp as u64).wrapping_add(6404), 8);
															v344 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v61 as u64)) as *mut u32).write_unaligned((words1(v344)[last(&v304)] as u32));
															v346 = orr_r(v254, v304);
															v308 = v346;
															break 'b54;
														} else {
															v308 = v254;
															break 'b54;
														}
													} else {
														v308 = v254;
														break 'b54;
													}
												}
												'b64: {
													v309 = bic_r(v268, v308);
													v310 = any(&v309);
													if v310 {
														v348 = fla((cx.fp as u64).wrapping_add(8704), 80);
														cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v309, 80);
														v350 = fla((cx.fp as u64).wrapping_add(8768), 80);
														v351 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v352 = v351;
														v353 = bic_r(v309, v352);
														v354 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
														v356 = lda_u32(add64(v354, splat64(36u64 as u64)), v353);
														v357 = bsl_r(v353, v356, splat(0u32 as u32));
														(v364, v365, v366) = (v309, splat(0u32 as u32), v308);
														'l63: loop {
															v367 = any(&v364);
															if v367 {
																v370 = clt_r(v365, v357);
																v371 = and_r(v364, v370);
																v372 = any(&v371);
																if v372 {
																	v375 = (words1(v365)[first(&v371) & 7] as u32);
																	v376 = i19bab90c717a5fd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v371, v43, v375);
																	v378 = lda_u32(add64(v376, splat64(0u64 as u64)), v371);
																	v380 = lda_u32(add64(v376, splat64(4u64 as u64)), v371);
																	v382 = ceq_r(v253, splat(0u32 as u32));
																	v383 = and_r(v371, v382);
																	v384 = bic_r(v371, v382);
																	v385 = ceq_r(v380, splat(2u32 as u32));
																	v386 = v385;
																	v387 = and_r(v383, v386);
																	v388 = (((base_on(&v387, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v391 = and_r(and_r(v385, cge_r(v378, splat(v388 as u32))), splat(1));
																	v392 = ceq_r(v380, splat(0u32 as u32));
																	v393 = v392;
																	v394 = and_r(v384, v393);
																	v395 = (((base_on(&v394, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v400 = cne_r(bsl_r(v384, and_r(and_r(v392, ceq_r(v378, splat(v395 as u32))), splat(1)), v391), R([vdupq_n_u32(0); 1]));
																	(v403, v404, v405) = (v371, splat(0u32 as u32), v400);
																	'l76: loop {
																		'b81: {
																			v406 = any(&v403);
																			if v406 {
																				v417 = (((v72 as u64)) as *const u32).read_unaligned();
																				v420 = and_r(clt_r(v404, splat(v417 as u32)), v405);
																				v421 = and_r(v403, v420);
																				v422 = any(&v421);
																				if v422 {
																					v425 = add64(v376, splat64(8u64 as u64));
																					v429 = lda_u16(add64(v425, cat_w(mul_r(splat(2u32 as u32), v404), R([vdupq_n_u32(0); 1]))), v421);
																					v430 = v429;
																					v432 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v439 = bsl_r(v421, ceq_r(v430, and_r((lo::<1, 2>(shrv64(splat64(v432 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v404), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v405);
																					v440 = bic_r(v421, v366);
																					v441 = any(&v440);
																					if v441 {
																						v445 = bsl_r(v440, add_r(v404, splat(1u32 as u32)), v404);
																						(v403, v404, v405) = (v440, v445, v439);
																						continue 'l76;
																					} else {
																						v408 = v439;
																						break 'b81;
																					}
																				} else {
																					v408 = v405;
																					break 'b81;
																				}
																			} else {
																				v408 = v405;
																				break 'b81;
																			}
																		}
																		'b88: {
																			v409 = bic_r(v371, v366);
																			v411 = ceq_r(v408, R([vdupq_n_u32(0); 1]));
																			v412 = and_r(v409, v411);
																			v413 = bic_r(v409, v412);
																			v414 = bic_r(v413, v366);
																			v415 = any(&v414);
																			if v415 {
																				'b89: {
																					v448 = and_r(v414, v382);
																					v449 = any(&v448);
																					if v449 {
																						(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																						i2c7007aee2417bd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v448, splat64(a0 as u64), v376);
																						v458 = orr_r(v366, v448);
																						v461 = v458;
																						break 'b89;
																					} else {
																						v461 = v366;
																						break 'b89;
																					}
																				}
																				v462 = bic_r(v414, v412);
																				v463 = bic_r(v462, v461);
																				v464 = any(&v463);
																				if v464 {
																					'b98: {
																						if v464 {
																							v491 = (((v72 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v491)) {
																								(v468, v469) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l99: loop {
																									v470 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																									v471 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, a0, v469);
																									v473 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, v470, 0u32, v468, splat64(((v471 as u64)) as u64));
																									if v464 {
																										v497 = v469.wrapping_add(1u32);
																										if v464 {
																											v500 = (((v72 as u64)) as *const u32).read_unaligned();
																											if ((v497 < v500)) {
																												(v468, v469) = (v473, v497);
																												continue 'l99;
																											} else {
																												v475 = v473;
																												break 'b98;
																											}
																										} else {
																											v475 = v473;
																											break 'b98;
																										}
																									} else {
																										v475 = v473;
																										break 'b98;
																									}
																								}
																							} else {
																								v475 = splat64(2611923443488327891u64 as u64);
																								break 'b98;
																							}
																						} else {
																							v475 = splat64(2611923443488327891u64 as u64);
																							break 'b98;
																						}
																					}
																					v476 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																					v477 = (words1(v365)[first(&v463) & 7] as u32);
																					v478 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, v476, 0u32, v477, v475);
																					(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v365)[last(&v463)] as u32));
																					(((v57 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v478, (32u64 as u32) % 64))))[last(&v463)] as u32));
																					v485 = (((v57 as u64)) as *const u32).read_unaligned();
																					(((v61 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v485 as u32), (lo::<1, 2>(v478))))[last(&v463)] as u32));
																					v489 = orr_r(v461, v463);
																					v452 = v489;
																					break 'b88;
																				} else {
																					v452 = v461;
																					break 'b88;
																				}
																			} else {
																				v452 = v366;
																				break 'b88;
																			}
																		}
																		v453 = bic_r(v371, v452);
																		v454 = any(&v453);
																		if v454 {
																			v507 = bsl_r(v453, add_r(v365, splat(1u32 as u32)), v365);
																			(v364, v365, v366) = (v453, v507, v452);
																			continue 'l63;
																		} else {
																			v360 = v452;
																			break 'b64;
																		}
																	}
																} else {
																	v360 = v366;
																	break 'b64;
																}
															} else {
																v360 = v366;
																break 'b64;
															}
														}
													} else {
														v360 = v308;
														break 'b64;
													}
												}
												v361 = bic_r(v268, v360);
												v362 = any(&v361);
												if v362 {
													v511 = bsl_r(v361, add_r(v253, splat(1u32 as u32)), v253);
													(v252, v253, v254) = (v361, v511, v360);
													continue 'l39;
												} else {
													v257 = v360;
													break 'b47;
												}
											} else {
												v257 = v254;
												break 'b47;
											}
										} else {
											v257 = v254;
											break 'b47;
										}
									}
									v258 = bic_r(v196, v257);
									v259 = any(&v258);
									if v259 {
										v515 = ceq_r(v209, splat(0u32 as u32));
										v516 = and_r(v258, v515);
										v517 = orr_r(v257, v516);
										v518 = bic_r(v258, v517);
										v519 = any(&v518);
										if v519 {
											v522 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
											v523 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
											(v526, v527, v528) = (v518, v522, v523);
											'l61: loop {
												'b73: {
													v529 = any(&v526);
													if v529 {
														v537 = clt_r(v527, v528);
														v538 = and_r(v526, v537);
														v539 = any(&v538);
														if v539 {
															v543 = R(core::array::from_fn(|r| vshlq_u32(add_r(v527, v528).0[r], vdupq_n_s32(-1))));
															v544 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v538, splat64(a0 as u64), v43, v543, v209);
															v546 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v544.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v547 = and_r(v538, v546);
															v548 = bic_r(v538, v546);
															v550 = bsl_r(v547, add_r(v543, splat(1u32 as u32)), v527);
															v551 = bsl_r(v548, v543, v528);
															v552 = bic_r(v538, v517);
															(v526, v527, v528) = (v552, v550, v551);
															continue 'l61;
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												(((v65 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v518)] as u32));
												(((v57 as u64)) as *mut u32).write_unaligned((words1(v527)[last(&v518)] as u32));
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
}

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20049eb446bcdcc5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2008a006d721cfe0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v76: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v101: R<1>;
	'b5: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i87415fffbb99f236(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v3, v24);
			v26 = bic_r(v3, v25);
			v27 = any(&v26);
			if v27 {
				v33 = add64(a0, splat64(16u64 as u64));
				v34 = lda_u64(v33, v26);
				v36 = lda_u32(add64(v34, splat64(8u64 as u64)), v26);
				v37 = add64(a0, splat64(8u64 as u64));
				v38 = lda_u64(v37, v26);
				v39 = i3f8f3c5f6f1ea4b6(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v26, v38, 0u32, v22, splat(5u32 as u32), 0u64);
				v42 = add_r(v36, (lo::<1, 2>(v39)));
				v43 = lda_u64(v37, v26);
				v44 = i3f8f3c5f6f1ea4b6(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v26, v43, 0u32, v22, splat(3u32 as u32), 0u64);
				v47 = add_r(v42, (lo::<1, 2>(v44)));
				(v50, v51, v52) = (v26, v42, v47);
				'l6: loop {
					'b11: {
						v53 = any(&v50);
						if v53 {
							v61 = clt_r(v51, v52);
							v62 = and_r(v50, v61);
							v63 = any(&v62);
							if v63 {
								'b16: {
									v67 = R(core::array::from_fn(|r| vshlq_u32(add_r(v51, v52).0[r], vdupq_n_s32(-1))));
									v69 = lda_u64(add64(a0, splat64(72u64 as u64)), v62);
									v71 = ne64(v69, splat64(0u64 as u64));
									v72 = and_r(v62, v71);
									v73 = any(&v72);
									if v73 {
										{ let a = l64(v69); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v72); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b16;
									} else {
										break 'b16;
									}
								}
								v79 = lda_u64(v33, v62);
								v80 = i3f8f3c5f6f1ea4b6(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v62, v79, 0u32, v67, splat(1u32 as u32), 0u64);
								v84 = clt_r((lo::<1, 2>(v80)), a2);
								v85 = and_r(v62, v84);
								v86 = bic_r(v62, v84);
								v88 = bsl_r(v85, add_r(v67, splat(1u32 as u32)), v51);
								v89 = bsl_r(v86, v67, v52);
								v90 = bic_r(v62, v25);
								(v50, v51, v52) = (v90, v88, v89);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b17: {
						v55 = clt_r(v51, v47);
						v56 = v55;
						v57 = and_r(v26, v56);
						v58 = any(&v57);
						if v58 {
							v92 = lda_u64(v33, v57);
							v93 = i3f8f3c5f6f1ea4b6(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v57, v92, 0u32, v51, splat(1u32 as u32), 0u64);
							v97 = bsl_r(v57, ceq_r((lo::<1, 2>(v93)), a2), v55);
							v100 = v97;
							break 'b17;
						} else {
							v100 = v55;
							break 'b17;
						}
					}
					v101 = bsl_r(v26, v100, splat(if false { u32::MAX } else { 0 }));
					v31 = v101;
					break 'b5;
				}
			} else {
				v31 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v29 = i4693759cbc7bd17e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2009c7b50835d947(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v107 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v61, v64, true);
			v109 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v94, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v94, 216);
			v112 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v118 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v123);
			v125 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v127 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v127);
			v129 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v94, 64);
			v131 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v133 = lda_u32(add64(v131, splat64(4u64 as u64)), v94);
			v134 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i898f5127b822d8c5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v128 as u64), v106, v133);
			v136 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v94, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v94, 104);
			v139 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i94136ea543843865(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v106, v112, splat64(v124 as u64), v125);
			v141 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v94, 360);
			iab95b5c09ae1f91d(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v139, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `rr_view`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20157f5e26775d20(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v24: R<1>;
	let mut v49: u32;
	let mut v54: bool;
	let mut v77: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v86: u8;
	let mut v87: u32;
	let mut v89: u8;
	let mut v90: u32;
	let mut v92: u8;
	let mut v93: u32;
	let mut v95: u32;
	let mut v97: u32;
	let mut v99: u8;
	let mut v102: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v143: u32;
	let mut v163: u8;
	let mut v164: u32;
	let mut v168: u32;
	let mut v145: u64;
	let mut v194: u32;
	let mut v149: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v183: u64;
	let mut v184: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v191: u32;
	let mut v202: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v156: u32;
	let mut v136: u32;
	let mut v206: u64;
	let mut v211: u32;
	let mut v137: u64;
	let mut v221: u32;
	let mut v231: u32;
	let mut v234: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v219: u32;
	v24 = k;
	v49 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v49 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v54 = any(&v24);
			if v54 {
				v77 = v49.wrapping_add(1u32);
				if v54 {
					if ((v77 < 34u32)) {
						v49 = v77;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b29: {
			'b13: {
				v56 = a2.wrapping_add(4u64);
				v58 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v56 as u64)) as *mut u32).write_unaligned(v58);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v64 = a2.wrapping_add(92u64);
				v66 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v64 as u64)) as *mut u32).write_unaligned(v66);
				v68 = a2.wrapping_add(100u64);
				v70 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v68 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1u32));
				v74 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v74 == 1414548820u32)) {
					v105 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v105 == 927092801u32)) {
						'b17: {
							v109 = a0.wrapping_add(60u64);
							v110 = (((v109 as u64)) as *const u32).read_unaligned();
							v111 = (v110 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v114 = a2.wrapping_add(20u64);
							v116 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v114 as u64)) as *mut u32).write_unaligned(v116);
							v118 = a2.wrapping_add(24u64);
							v120 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v118 as u64)) as *mut u32).write_unaligned(v120);
							v122 = a2.wrapping_add(28u64);
							v124 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v122 as u64)) as *mut u32).write_unaligned(v124);
							v126 = a2.wrapping_add(32u64);
							v127 = (((v109 as u64)) as *const u32).read_unaligned();
							(((v126 as u64)) as *mut u32).write_unaligned(v127);
							v129 = a2.wrapping_add(36u64);
							v131 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v129 as u64)) as *mut u32).write_unaligned(v131);
							v133 = a2.wrapping_add(40u64);
							if v111 {
								v143 = 12u32;
								break 'b17;
							} else {
								v143 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v133 as u64)) as *mut u32).write_unaligned(v143);
							v145 = a2.wrapping_add(44u64);
							if v111 {
								v149 = 2863311531u32;
								break 'b25;
							} else {
								v149 = 2290649225u32;
								break 'b25;
							}
						}
						(((v145 as u64)) as *mut u32).write_unaligned(v149);
						v151 = a2.wrapping_add(96u64);
						v153 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v151 as u64)) as *mut u32).write_unaligned(v153);
						v156 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v136 = v156;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v86 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v87 = (v86 as u32);
			v89 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v90 = (v89 as u32);
			v92 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v93 = (v92 as u32);
			v95 = (v87 | v90.wrapping_shl(4u32 as u32));
			v97 = (v95 | v93.wrapping_shl(8u32 as u32));
			v99 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v102 = (v97 | (((v99 as u32)).wrapping_shl(12u32 as u32)));
			(v158, v159) = (0u32, v102);
			'l16: loop {
				'b24: {
					v163 = (((a0.wrapping_add(((32u32.wrapping_add(v158) as u64))) as u64)) as *const u8).read_unaligned();
					v164 = (v163 as u32);
					v168 = (v159 | v164.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v158)) as u32));
					if v54 {
						v194 = v158.wrapping_add(1u32);
						if v54 {
							if ((v194 < 4u32)) {
								(v158, v159) = (v194, v168);
								continue 'l16;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					} else {
						break 'b24;
					}
				}
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v168);
				v174 = a2.wrapping_add(20u64);
				v176 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v174 as u64)) as *mut u32).write_unaligned(v176);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v180 = a2.wrapping_add(28u64);
				v181 = 1u32.wrapping_add(v87);
				(((v180 as u64)) as *mut u32).write_unaligned(v181);
				v183 = a2.wrapping_add(32u64);
				v184 = v181.wrapping_add(v90);
				(((v183 as u64)) as *mut u32).write_unaligned(v184);
				v186 = a2.wrapping_add(36u64);
				(((v186 as u64)) as *mut u32).write_unaligned(v184.wrapping_add(v93));
				v189 = a2.wrapping_add(40u64);
				v191 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(v191);
				v202 = 0u32;
				'l28: loop {
					'b36: {
						v206 = a2.wrapping_add((((11u32.wrapping_add(v202) as u64)).wrapping_mul(4u64)));
						v211 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v202)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v206 as u64)) as *mut u32).write_unaligned(v211);
						if v54 {
							v221 = v202.wrapping_add(1u32);
							if v54 {
								if ((v221 < 8u32)) {
									v202 = v221;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v214 = a2.wrapping_add(96u64);
					v216 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v214 as u64)) as *mut u32).write_unaligned(v216);
					v219 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v136 = v219;
					break 'b29;
				}
			}
		}
		'b37: {
			v137 = a2.wrapping_add(120u64);
			if ((a1 > ((v136 as u64)))) {
				v231 = v136.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v234 = v231;
				break 'b37;
			} else {
				v234 = 0u32;
				break 'b37;
			}
		}
		(((v137 as u64)) as *mut u32).write_unaligned(v234);
		return ;
	}
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20173d7e6929ab06(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i0f39545e57cbac04(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i8a1b30256f4025fd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2079c905ba9d8edb(cx: Cx) {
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
	i3cd5bd6146266d72(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_enc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21b906fe605fda4e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v19: i64;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: i64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v174: bool;
	let mut v167: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v176: R<1>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v201: bool;
	let mut v315: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v334: R<1>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v306: R<1>;
	let mut v310: R<1>;
	let mut v404: R<1>;
	v6 = k;
	v19 = 0i64;
	v31 = add64(a0, splat64(336u64 as u64));
	v32 = lda_u32(v31, v6);
	v33 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v32); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v34 = lda_u32(v31, v6);
	v35 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v36 = add64(a0, splat64(248u64 as u64));
	v38 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v39 = ic2b76847e9a5c89a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v36, v38, v33);
	v41 = ceq_r(v39, splat(0u32 as u32));
	v42 = and_r(v6, v41);
	v43 = bic_r(v6, v42);
	v44 = any(&v43);
	if v44 {
		'b5: {
			v46 = fla((cx.fp as u64).wrapping_add(12544), 32);
			v48 = lda_u32(add64(a0, splat64(320u64 as u64)), v43);
			v50 = ceq_r(v48, splat(2u32 as u32));
			v51 = bic_r(v43, v50);
			v52 = mul_r(v35, splat(128u32 as u32));
			v54 = bsl_r(v51, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v55 = fla((cx.fp as u64).wrapping_add(13568), 32);
			v56 = (l64(v36)[first(&v43) & 7] as u64);
			v58 = eq64(v36, splat64(v56 as u64));
			v59 = bic_r(v43, v58);
			v60 = any(&v59);
			if v60 {
				ic560e69ceaad8712(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, v36, v33, splat(0u32 as u32), v54);
				v64 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v43, 32);
				break 'b5;
			} else {
				i220876b0faa297cd(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, v56, v33, 0u32, v54);
				v68 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v43, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v43, 32);
			v72 = fla((cx.fp as u64).wrapping_add(12560), 32);
			v73 = ld_u32(((cx.fp as u64).wrapping_add(12560)) as *const u8, iota(0), 32);
			v74 = sub_r(v52, v73);
			v75 = fla((cx.fp as u64).wrapping_add(12564), 32);
			v76 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v77 = add_r(v74, splat(128u32 as u32));
			v79 = clt_r(v76, v77);
			v80 = bic_r(v43, v79);
			v81 = bsl_r(v80, v77, v76);
			v82 = ceq_r(v39, splat(6u32 as u32));
			v83 = idad241516a9e06f3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, splat(0u32 as u32));
			v84 = i1853cc8236dbc792(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, splat(0u32 as u32), v82);
			v85 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v87 = idad241516a9e06f3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, sub_r(v85, splat(1u32 as u32)));
			v88 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v90 = i1853cc8236dbc792(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, sub_r(v88, splat(1u32 as u32)), v82);
			v91 = cgt_r(v74, splat(0u32 as u32));
			v92 = v91;
			v93 = and_r(v43, v92);
			v94 = bic_r(v43, v92);
			v95 = any(&v93);
			if v95 {
				v98 = idad241516a9e06f3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v93, a0, v46, sub_r(v74, splat(1u32 as u32)));
				v101 = v98;
				break 'b8;
			} else {
				v101 = splat64(v19 as u64);
				break 'b8;
			}
		}
		'b11: {
			v102 = bsl_w(v94, splat64((0i64 as i64) as u64), v101);
			if v95 {
				v105 = i1853cc8236dbc792(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v93, a0, v46, sub_r(v74, splat(1u32 as u32)), v82);
				v108 = v105;
				break 'b11;
			} else {
				v108 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v109 = bsl_w(v94, splat64((0i64 as i64) as u64), v108);
		(v111, v112) = (v43, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v113 = any(&v111);
				if v113 {
					v116 = clt_r(v112, v39);
					v117 = and_r(v111, v116);
					v118 = any(&v117);
					if v118 {
						v121 = fla((cx.fp as u64).wrapping_add(15360), 48);
						v122 = cat_w(v112, R([vdupq_n_u32(0); 1]));
						v123 = mul64(v122, splat64(8u64 as u64));
						v124 = add64(v121, v123);
						v125 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v112, v83, v84);
						sta_u64(v124, v117, v125);
						v127 = fla((cx.fp as u64).wrapping_add(16896), 48);
						v128 = add64(v127, v123);
						v129 = lda_u64(v124, v117);
						v130 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v112, v87, v90);
						v131 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
						v132 = iecaa55c08abd065e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v129, v130, v131);
						sta_u64(v128, v117, v132);
						v134 = fla((cx.fp as u64).wrapping_add(18432), 48);
						sta_u64(add64(v134, v123), v117, splat64((9223372036854775807i64 as i64) as u64));
						v137 = fla((cx.fp as u64).wrapping_add(19968), 48);
						v138 = add64(v137, v123);
						v139 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v138, v117, splat64(v139 as u64));
						v141 = fla((cx.fp as u64).wrapping_add(21504), 48);
						v142 = add64(v141, v123);
						v143 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v112, v102, v109);
						sta_u64(v142, v117, v143);
						v145 = fla((cx.fp as u64).wrapping_add(23040), 48);
						v146 = add64(v145, v123);
						sta_u64(v146, v117, splat64(((!0u64)) as u64));
						v149 = fla((cx.fp as u64).wrapping_add(26112), 48);
						sta_u64(add64(v149, v123), v117, splat64((9223372036854775807i64 as i64) as u64));
						v152 = fla((cx.fp as u64).wrapping_add(24576), 48);
						sta_u64(add64(v152, v123), v117, splat64(0u64 as u64));
						v155 = fla((cx.fp as u64).wrapping_add(27648), 48);
						sta_u64(add64(v155, v123), v117, splat64(v139 as u64));
						v158 = fla((cx.fp as u64).wrapping_add(29184), 24);
						sta_u32(add64(v158, mul64(v122, splat64(4u64 as u64))), v117, splat(0u32 as u32));
						v162 = bic_r(v117, v42);
						v163 = any(&v162);
						if v163 {
							v167 = bsl_r(v162, add_r(v112, splat(1u32 as u32)), v112);
							(v111, v112) = (v162, v167);
							continue 'l12;
						} else {
							(v170, v171, v172, v173) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v91);
							break 'b17;
						}
					} else {
						(v170, v171, v172, v173) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v91);
						break 'b17;
					}
				} else {
					(v170, v171, v172, v173) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v91);
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v174 = any(&v170);
					if v174 {
						v179 = clt_r(v171, v81);
						v180 = and_r(v170, v179);
						v181 = any(&v180);
						if v181 {
							v184 = idad241516a9e06f3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v180, a0, v46, v171);
							v185 = i1853cc8236dbc792(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v180, a0, v46, v171, v82);
							v186 = v184;
							v189 = sub64(v186, v185);
							v190 = eor_r(v184, v185);
							v196 = bsl_r(v180, orr_r(v172, and_r(v82, lt64s(and_r(v190, eor_r(v184, v189)), splat64((0i64 as i64) as u64)))), v172);
							(v199, v200) = (v180, splat(0u32 as u32));
							'l25: loop {
								'b33: {
									v201 = any(&v199);
									if v201 {
										v208 = clt_r(v200, v39);
										v209 = and_r(v199, v208);
										v210 = any(&v209);
										if v210 {
											v213 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v200, v184, v185);
											v214 = fla((cx.fp as u64).wrapping_add(18432), 48);
											v215 = cat_w(v200, R([vdupq_n_u32(0); 1]));
											v216 = mul64(v215, splat64(8u64 as u64));
											v217 = add64(v214, v216);
											v218 = lda_u64(v217, v209);
											v220 = lt64s(v213, v218);
											v221 = bic_r(v209, v220);
											v222 = lda_u64(v217, v221);
											sta_u64(v217, v209, bsl_w(v221, v222, v213));
											v225 = fla((cx.fp as u64).wrapping_add(19968), 48);
											v226 = add64(v225, v216);
											v227 = lda_u64(v226, v209);
											v229 = lt64s(v227, v213);
											v230 = bic_r(v209, v229);
											v231 = lda_u64(v226, v230);
											sta_u64(v226, v209, bsl_w(v230, v231, v213));
											v234 = fla((cx.fp as u64).wrapping_add(29184), 24);
											v236 = add64(v234, mul64(v215, splat64(4u64 as u64)));
											v237 = ceq_r(v173, R([vdupq_n_u32(0); 1]));
											v238 = v237;
											v239 = bic_r(v209, v238);
											v240 = fla((cx.fp as u64).wrapping_add(21504), 48);
											v241 = add64(v240, v216);
											v242 = lda_u64(v241, v239);
											v245 = orr_r(v237, ne64(v213, v242));
											v246 = bic_r(v209, v245);
											v247 = bsl_r(v246, splat(0u32 as u32), splat(1u32 as u32));
											v248 = lda_u32(v236, v209);
											sta_u32(v236, v209, add_r(v248, v247));
											sta_u64(v241, v209, v213);
											v252 = fla((cx.fp as u64).wrapping_add(33536), 16);
											v253 = fla((cx.fp as u64).wrapping_add(15360), 48);
											v255 = lda_u64(add64(v253, v216), v209);
											v256 = fla((cx.fp as u64).wrapping_add(16896), 48);
											v258 = lda_u64(add64(v256, v216), v209);
											v259 = fla((cx.fp as u64).wrapping_add(34048), 16);
											ibea618a69efb74bd(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v213, v255, v171, v258);
											v261 = fla((cx.fp as u64).wrapping_add(41984), 16);
											cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(41984), &v209, 16);
											cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(34048), &v209, 16);
											v264 = fla((cx.fp as u64).wrapping_add(34560), 16);
											v265 = fla((cx.fp as u64).wrapping_add(23040), 48);
											v266 = add64(v265, v216);
											v267 = lda_u64(v266, v209);
											{ let i = words1(iota(0)); stj_u64(v209, v267, |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v269 = fla((cx.fp as u64).wrapping_add(34568), 16);
											v270 = fla((cx.fp as u64).wrapping_add(26112), 48);
											v271 = add64(v270, v216);
											v272 = lda_u64(v271, v209);
											{ let i = words1(iota(0)); stj_u64(v209, v272, |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v274 = fla((cx.fp as u64).wrapping_add(35072), 16);
											v275 = fla((cx.fp as u64).wrapping_add(24576), 48);
											v276 = add64(v275, v216);
											v277 = lda_u64(v276, v209);
											{ let i = words1(iota(0)); stj_u64(v209, v277, |j| (((cx.fp as u64).wrapping_add(35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v279 = fla((cx.fp as u64).wrapping_add(35080), 16);
											v280 = fla((cx.fp as u64).wrapping_add(27648), 48);
											v281 = add64(v280, v216);
											v282 = lda_u64(v281, v209);
											{ let i = words1(iota(0)); stj_u64(v209, v282, |j| (((cx.fp as u64).wrapping_add(35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v284 = fla((cx.fp as u64).wrapping_add(35584), 16);
											i4703cd2a0ded8678(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v264, v252);
											v286 = fla((cx.fp as u64).wrapping_add(38912), 16);
											cpyb((cx.fp as u64).wrapping_add(35584), (cx.fp as u64).wrapping_add(38912), &v209, 16);
											cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(35584), &v209, 16);
											v289 = fla((cx.fp as u64).wrapping_add(36096), 16);
											i153bdae4b9c9d3f8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v274, v252);
											cpyb((cx.fp as u64).wrapping_add(36096), (cx.fp as u64).wrapping_add(38912), &v209, 16);
											cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(36096), &v209, 16);
											v293 = ld_u64(((cx.fp as u64).wrapping_add(34560)) as *const u8, iota(0), 16);
											sta_u64(v266, v209, v293);
											v295 = ld_u64(((cx.fp as u64).wrapping_add(34568)) as *const u8, iota(0), 16);
											sta_u64(v271, v209, v295);
											v297 = ld_u64(((cx.fp as u64).wrapping_add(35072)) as *const u8, iota(0), 16);
											sta_u64(v276, v209, v297);
											v299 = ld_u64(((cx.fp as u64).wrapping_add(35080)) as *const u8, iota(0), 16);
											sta_u64(v281, v209, v299);
											v301 = bic_r(v209, v42);
											v302 = any(&v301);
											if v302 {
												v306 = bsl_r(v301, add_r(v200, splat(1u32 as u32)), v200);
												(v199, v200) = (v301, v306);
												continue 'l25;
											} else {
												break 'b33;
											}
										} else {
											break 'b33;
										}
									} else {
										break 'b33;
									}
								}
								v203 = bic_r(v180, v42);
								v204 = bsl_r(v203, splat(if true { u32::MAX } else { 0 }), v173);
								v205 = any(&v203);
								if v205 {
									v310 = bsl_r(v203, add_r(v171, splat(1u32 as u32)), v171);
									(v170, v171, v172, v173) = (v203, v310, v196, v204);
									continue 'l17;
								} else {
									v176 = v196;
									break 'b24;
								}
							}
						} else {
							v176 = v172;
							break 'b24;
						}
					} else {
						v176 = v172;
						break 'b24;
					}
				}
				(v313, v314) = (v43, splat(0u32 as u32));
				'l26: loop {
					v315 = any(&v313);
					if v315 {
						v318 = clt_r(v314, v39);
						v319 = and_r(v313, v318);
						v320 = any(&v319);
						if v320 {
							v323 = fla((cx.fp as u64).wrapping_add(37376), 104);
							cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 104), l64(v36), &v319, 104);
							v325 = fla((cx.fp as u64).wrapping_add(37412), 104);
							v326 = ld_u32(((cx.fp as u64).wrapping_add(37412)) as *const u8, iota(0), 104);
							v327 = fla((cx.fp as u64).wrapping_add(37464), 104);
							v328 = ld_u32(((cx.fp as u64).wrapping_add(37464)) as *const u8, iota(0), 104);
							v334 = add_r(v326, mul_r(add_r(mul_r(add_r(mul_r(v33, v328), v35), splat(6u32 as u32)), v314), splat(64u32 as u32)));
							v335 = lda_u64(v36, v319);
							v337 = add64(v335, cat_w(v334, R([vdupq_n_u32(0); 1])));
							v338 = fla((cx.fp as u64).wrapping_add(18432), 48);
							v339 = cat_w(v314, R([vdupq_n_u32(0); 1]));
							v340 = mul64(v339, splat64(8u64 as u64));
							v342 = lda_u64(add64(v338, v340), v319);
							sta_u64(v337, v319, v342);
							v344 = lda_u64(v36, v319);
							v347 = add64(v344, cat_w(add_r(v334, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v348 = fla((cx.fp as u64).wrapping_add(19968), 48);
							v350 = lda_u64(add64(v348, v340), v319);
							sta_u64(v347, v319, v350);
							v352 = lda_u64(v36, v319);
							v355 = add64(v352, cat_w(add_r(v334, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
							v356 = fla((cx.fp as u64).wrapping_add(23040), 48);
							v358 = lda_u64(add64(v356, v340), v319);
							sta_u64(v355, v319, v358);
							v360 = lda_u64(v36, v319);
							v363 = add64(v360, cat_w(add_r(v334, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
							v364 = fla((cx.fp as u64).wrapping_add(26112), 48);
							v366 = lda_u64(add64(v364, v340), v319);
							sta_u64(v363, v319, v366);
							v368 = lda_u64(v36, v319);
							v371 = add64(v368, cat_w(add_r(v334, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
							v372 = fla((cx.fp as u64).wrapping_add(24576), 48);
							v374 = lda_u64(add64(v372, v340), v319);
							sta_u64(v371, v319, v374);
							v376 = lda_u64(v36, v319);
							v379 = add64(v376, cat_w(add_r(v334, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
							v380 = fla((cx.fp as u64).wrapping_add(27648), 48);
							v382 = lda_u64(add64(v380, v340), v319);
							sta_u64(v379, v319, v382);
							v384 = lda_u64(v36, v319);
							v387 = add64(v384, cat_w(add_r(v334, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
							v388 = fla((cx.fp as u64).wrapping_add(29184), 24);
							v391 = lda_u32(add64(v388, mul64(v339, splat64(4u64 as u64))), v319);
							v394 = and_r(ceq_r(v314, splat(0u32 as u32)), v176);
							v395 = bic_r(v319, v394);
							sta_u32(v387, v319, orr_r(v391, bsl_r(v395, splat(0u32 as u32), splat(65536u32 as u32))));
							v399 = bic_r(v319, v42);
							v400 = any(&v399);
							if v400 {
								v404 = bsl_r(v399, add_r(v314, splat(1u32 as u32)), v314);
								(v313, v314) = (v399, v404);
								continue 'l26;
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
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21ba19182b9d146b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(512), 24);
	zrob((cx.fp as u64).wrapping_add(512), &v1, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v8 as u64), |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla((cx.fp as u64).wrapping_add(520), 24);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ie071c19671407830(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(524), 24);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = i20173d7e6929ab06(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(528), 24);
	{ let i = words1(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(1536), 24);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21d3b81b8b3750b8(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i9403162b5acd01c2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = ic95f4a92d04dfbd1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22021e4ce0f4b23b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v16: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v39: R<1>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v25 = clt_r(v12, a4);
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = cat_w(v12, R([vdupq_n_u32(0); 1]));
					v35 = bsl_w(v26, orr_r(v13, shlv64(v30, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v12), R([vdupq_n_u32(0); 1]))), splat(63)))), v13);
					if v27 {
						v39 = bsl_r(v26, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v26, v39, v35);
						continue 'l1;
					} else {
						v16 = v35;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		v17 = fla((cx.fp as u64).wrapping_add(6912), 368);
		id9b2da6886a069df(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, a0, a1, a2, a3, v16, a4);
		v19 = fla((cx.fp as u64).wrapping_add(61440), 368);
		cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
		v21 = fla((cx.fp as u64).wrapping_add(18944), 368);
		cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(6912), &v1, 368);
		return ;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i220876b0faa297cd(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla((cx.fp as u64).wrapping_add(4096), 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words1(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(4108), 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v2, v64, |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla((cx.fp as u64).wrapping_add(4116), 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v79 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22849caecf9fe18d(cx: Cx) {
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
	ie84ed5999a7329d4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_digests`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22909ee6bba770ef(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i84e41180dadb4235(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22d6af6622e0b950(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words1(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		{ let i = words1(v29); stj_u32(v0, (lo::<1, 2>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `k0_index_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23093c26a52ea121(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v21: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: u64;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = a0.wrapping_add(360u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		if ((v12 == 0u32)) {
			v21 = 0u32;
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((v12.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = v19;
			break 'b3;
		}
	}
	v22 = (((v10 as u64)) as *const u64).read_unaligned();
	v24 = ((v22 as u32)).wrapping_add(32u32);
	v25 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (cx.fp as u64).wrapping_add(1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (cx.fp as u64).wrapping_add(1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (cx.fp as u64).wrapping_add(1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = i981ce767e04151ca(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v36, 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let a = at(0u64.wrapping_add((v45 as u64)), v46, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a1); let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v59 = bsl_r(v54, and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32)), v42);
			if v55 {
				(v41, v42, v43) = (v54, v59, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i233c4be73b3041f8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = ia51f675b8403b51f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = ia51f675b8403b51f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `extra_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i233c73bdcd164c8c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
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
	let mut v45: R<1>;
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
	let mut v70: R<1>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v37 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v39 = clt_r(v24, v37);
						v40 = and_r(v23, v39);
						v41 = any(&v40);
						if v41 {
							v45 = add_r(splat(64u32 as u32), mul_r(v24, splat(16u32 as u32)));
							v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 1]))), v40);
							v49 = ceq_r(v48, splat(32u32 as u32));
							v50 = v49;
							v51 = and_r(v40, v50);
							v53 = bsl_r(v51, sub_r(v25, splat(1u32 as u32)), v25);
							v56 = bsl_r(v51, ceq_r(v25, splat(0u32 as u32)), v49);
							v57 = and_r(v40, v56);
							v61 = lda_u8(add64(a0, cat_w(add_r(v45, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v57);
							v63 = bsl_r(v57, v61, v26);
							v64 = orr_r(v27, v57);
							v65 = bic_r(v40, v64);
							v66 = any(&v65);
							if v66 {
								v70 = bsl_r(v65, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26, v27) = (v65, v70, v53, v63, v64);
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
			v19 = i020bff17a73646c9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `wave_join_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i235189f1b3274f1f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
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
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23898f968db98891(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i1e6ecc623586b89d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}


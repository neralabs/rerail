//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `rg_read`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i13f8f35c94a74e91(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u64, a4: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v169: R<2>;
	'b3: {
		v3 = k;
		v24 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v25 = ceq_r(v24, splat(4294967295u32 as u32));
		v26 = v25;
		v27 = bic_r(v3, v26);
		v30 = lda_u32_o(add64(a0, cat_w(a2, R([vdupq_n_u32(0); 2]))), v27);
		v32 = orr_r(v25, cne_r(v30, splat(5u32 as u32)));
		v33 = v32;
		v34 = bic_r(v3, v33);
		v35 = any(&v34);
		if v35 {
			v40 = lda_u32_o(add64(a0, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
			v41 = and_r(v40, splat(255u32 as u32));
			v42 = cge_r(v41, splat(2u32 as u32));
			v46 = bsl_r(v34, ceq_r(and_r(v42, cle_r(v41, splat(5u32 as u32))), R([vdupq_n_u32(0); 2])), v32);
			v49 = v46;
			break 'b3;
		} else {
			v49 = v32;
			break 'b3;
		}
	}
	'b8: {
		v50 = v49;
		v51 = and_r(v3, v50);
		v52 = bic_r(v3, v51);
		v53 = any(&v52);
		if v53 {
			v55 = add_r(a2, splat(32u32 as u32));
			v56 = add_r(v55, splat(16u32 as u32));
			v59 = lda_u32_o(add64(a0, cat_w(v55, R([vdupq_n_u32(0); 2]))), v52);
			v60 = ceq_r(v59, splat(2u32 as u32));
			v61 = v60;
			v62 = and_r(v52, v61);
			v66 = lda_u32_o(add64(a0, cat_w(add_r(v55, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
			v69 = and_r(v60, ceq_r(and_r(v66, splat(255u32 as u32)), v24));
			v70 = and_r(v69, splat(1));
			v73 = lda_u32_o(add64(a0, cat_w(v56, R([vdupq_n_u32(0); 2]))), v52);
			v74 = ceq_r(v73, splat(2u32 as u32));
			v75 = v74;
			v76 = and_r(v52, v75);
			v80 = lda_u32_o(add64(a0, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
			v86 = ceq_r(v70, and_r(and_r(v74, ceq_r(and_r(v80, splat(255u32 as u32)), v24)), splat(1)));
			v87 = and_r(v52, v86);
			v88 = orr_r(v51, v87);
			v89 = bic_r(v52, v88);
			v90 = any(&v89);
			if v90 {
				v95 = v69;
				v96 = bic_r(v89, v95);
				v97 = bsl_r(v96, v56, v55);
				v98 = bsl_r(v96, v55, v56);
				v101 = lda_u32_o(add64(a0, cat_w(v98, R([vdupq_n_u32(0); 2]))), v89);
				v102 = ceq_r(v101, splat(4u32 as u32));
				v104 = orr_r(v102, ceq_r(v101, splat(5u32 as u32)));
				v105 = v104;
				v106 = bic_r(v89, v105);
				v107 = ceq_r(v101, splat(2u32 as u32));
				v108 = v107;
				v109 = and_r(v106, v108);
				v113 = lda_u32_o(add64(a0, cat_w(add_r(v98, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v109);
				v117 = orr_r(v104, and_r(v107, cne_r(and_r(v113, splat(255u32 as u32)), v24)));
				v121 = lda_u32_o(add64(a0, cat_w(add_r(v97, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v89);
				v123 = and_r(R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v124 = ceq_r(v117, R([vdupq_n_u32(0); 2]));
				v125 = v124;
				v126 = bic_r(v89, v125);
				v130 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v126);
				v133 = orr_r(v124, cge_r(v123, v130));
				v134 = and_r(v89, v133);
				v135 = orr_r(v88, v134);
				v136 = bic_r(v89, v135);
				v137 = any(&v136);
				if v137 {
					v146 = lda_u32_o(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v123)))), R([vdupq_n_u32(0); 2]))), v136);
					v147 = cne_r(v146, splat(1u32 as u32));
					v148 = v147;
					v149 = bic_r(v136, v148);
					v153 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v149);
					v158 = orr_r(v147, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v153.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v123.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)));
					v159 = and_r(v136, v158);
					v160 = orr_r(v135, v159);
					v161 = bic_r(v136, v160);
					v162 = any(&v161);
					if v162 {
						v165 = bic_r(v161, v95);
						(((a3 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v165, splat(1u32 as u32), splat(0u32 as u32)))[last(&v161)] as u32));
						(((a4 as u64)) as *mut u32).write_unaligned((words2(v123)[last(&v161)] as u32));
						v169 = bsl_r(v161, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v93 = v169;
						break 'b8;
					} else {
						v93 = splat(if false { u32::MAX } else { 0 });
						break 'b8;
					}
				} else {
					v93 = splat(if false { u32::MAX } else { 0 });
					break 'b8;
				}
			} else {
				v93 = splat(if false { u32::MAX } else { 0 });
				break 'b8;
			}
		} else {
			v93 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v93;
}

/// `wv_counts`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i140a2c3371caa86a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = i00a5e79ac4ebf4c5(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = i7ee742356a8b8fcc(cx, fp.wrapping_add(2048), v18, a0, v29, a4);
			v31 = add_r(v30, splat(12u32 as u32));
			v34 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v31), 1);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `sk_group_emit`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i140e42221572eabc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u64) -> R<2> {
	let mut v9: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u64;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v121: u64;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v107: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v139: R<2>;
	let mut v150: bool;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v168: R<2>;
	let mut v159: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v163: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v184: u32;
	let mut v193: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v332: u64;
	let mut v333: u32;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v335: bool;
	let mut v202: u32;
	let mut v205: bool;
	let mut v340: bool;
	let mut v522: u64;
	let mut v526: u64;
	let mut v524: u64;
	let mut v209: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v233: u32;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v342: R<2>;
	let mut v219: u64;
	let mut v222: u64;
	let mut v224: i64;
	let mut v226: i64;
	let mut v227: i64;
	let mut v230: u64;
	let mut v351: u64;
	let mut v354: R<4>;
	let mut v356: R<4>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<4>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v343: u32;
	let mut v530: u32;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v239: u32;
	let mut v243: i64;
	let mut v244: u64;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v535: bool;
	let mut v249: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v292: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v537: R<2>;
	let mut v259: u32;
	let mut v263: u32;
	let mut v295: R<2>;
	let mut v329: R<2>;
	let mut v387: u64;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v555: R<2>;
	let mut v538: u32;
	let mut v267: u64;
	let mut v275: u32;
	let mut v297: R<2>;
	let mut v298: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v394: u32;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v564: R<2>;
	let mut v299: u64;
	let mut v302: u64;
	let mut v304: i64;
	let mut v306: i64;
	let mut v307: i64;
	let mut v311: R<2>;
	let mut v313: i64;
	let mut v315: R<2>;
	let mut v392: u32;
	let mut v395: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v321: u32;
	let mut v400: u64;
	let mut v408: u32;
	let mut v409: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: u64;
	let mut v417: R<4>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v427: R<2>;
	let mut v428: R<4>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v578: i64;
	let mut v580: i64;
	let mut v581: i64;
	let mut v585: R<2>;
	let mut v574: u64;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v440: R<2>;
	let mut v588: u32;
	let mut v589: u64;
	let mut v592: u32;
	let mut v450: bool;
	let mut v441: R<2>;
	let mut v442: R<4>;
	let mut v590: u32;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v452: R<2>;
	let mut v494: R<2>;
	let mut v596: u64;
	let mut v605: i64;
	let mut v607: i64;
	let mut v608: i64;
	let mut v611: u64;
	let mut v615: u32;
	let mut v463: R<2>;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v470: R<2>;
	let mut v471: R<4>;
	let mut v472: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v621: u32;
	let mut v622: u64;
	let mut v618: u32;
	let mut v619: R<2>;
	let mut v467: R<4>;
	let mut v473: bool;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<4>;
	let mut v504: R<2>;
	let mut v505: R<4>;
	let mut v507: R<2>;
	let mut v623: u32;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v475: R<2>;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v627: u64;
	let mut v485: R<2>;
	let mut v476: R<2>;
	let mut v514: u32;
	let mut v489: R<4>;
	'b4: {
		v9 = k;
		v24 = 0u64;
		v25 = 0u32;
		v36 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (v36 as u32);
		v38 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((v38 >= 128u64)) {
			(v41, v42) = (1u32, v38);
			'l3: loop {
				v43 = v41.wrapping_add(1u32);
				v44 = any(&v9);
				if v44 {
					v52 = v42.wrapping_shr(7u64 as u32);
					if v44 {
						if ((v52 >= 128u64)) {
							(v41, v42) = (v43, v52);
							continue 'l3;
						} else {
							v46 = v43;
							break 'b4;
						}
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v47 = 2u32.wrapping_add(v46);
		v48 = (a1 != 0u64);
		if v48 {
			v60 = ceq_r(a3, splat(0u32 as u32));
			v63 = v60;
			break 'b11;
		} else {
			v63 = splat(if v48 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	'b16: {
		v64 = v63;
		v65 = and_r(v9, v64);
		v66 = any(&v65);
		if v66 {
			(((a1.wrapping_add(((a2 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
			v73 = a1.wrapping_add(((a2.wrapping_add(1u32) as u64)));
			(((v73 as u64)) as *mut u8).write_unaligned(((v37 as u8)));
			v76 = a2.wrapping_add(2u32);
			v77 = (((a0 as u64)) as *const u64).read_unaligned();
			v78 = i96cc1f1ca3cd4be5(cx, fp.wrapping_add(4608), v65, a1, v76, v77);
			break 'b16;
		} else {
			break 'b16;
		}
	}
	'b20: {
		if v48 {
			(v86, v87) = (v9, a3);
			'l19: loop {
				v88 = any(&v86);
				if v88 {
					v91 = clt_r(v87, splat(256u32 as u32));
					v92 = and_r(v86, v91);
					v93 = any(&v92);
					if v93 {
						v96 = a2.wrapping_add(v47);
						v97 = add_r(splat(v96 as u32), v87);
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 2])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words2(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v93 {
							v107 = add_r(v87, splat(a4 as u32));
							(v86, v87) = (v92, v107);
							continue 'l19;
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
	}
	v84 = v47.wrapping_add(256u32);
	(v110, v111) = (0u32, splat(v84 as u32));
	'l23: loop {
		'b30: {
			v112 = add_r(splat(v110 as u32), a3);
			v113 = clt_r(v112, splat(256u32 as u32));
			v114 = v113;
			v115 = and_r(v9, v114);
			v116 = bic_r(v9, v114);
			v117 = any(&v115);
			if v117 {
				v121 = a0.wrapping_add(336u64);
				v125 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v115, v112), 4);
				v126 = sx64(v125);
				v127 = shl64(v126, ((1i64 as i64) as u32) % 64);
				v130 = eor_r(v127, sar64(v126, ((63i64 as i64) as u32) % 64));
				v133 = v130;
				break 'b30;
			} else {
				v133 = splat64(v24 as u64);
				break 'b30;
			}
		}
		'b34: {
			v134 = bsl_w(v116, splat64(0u64 as u64), v133);
			v135 = fla((fp as u64).wrapping_add(2816), 8);
			if v117 {
				(v147, v148, v149) = (v115, v134, splat(1u32 as u32));
				'l33: loop {
					v150 = any(&v147);
					if v150 {
						v153 = ge64(v148, splat64(128u64 as u64));
						v154 = and_r(v147, v153);
						v155 = any(&v154);
						if v155 {
							v159 = bsl_r(v154, add_r(v149, splat(1u32 as u32)), v149);
							if v155 {
								v163 = bsl_w(v154, shr64(v148, (7u64 as u32) % 64), v148);
								(v147, v148, v149) = (v154, v163, v159);
								continue 'l33;
							} else {
								v139 = v159;
								break 'b34;
							}
						} else {
							v139 = v149;
							break 'b34;
						}
					} else {
						v139 = v149;
						break 'b34;
					}
				}
			} else {
				v139 = splat(v25 as u32);
				break 'b34;
			}
		}
		'b41: {
			v140 = bsl_r(v116, splat(0u32 as u32), v139);
			v141 = fla((fp as u64).wrapping_add(3072), 8);
			ib9044d1bbeaeff39(cx, fp.wrapping_add(4608), v9, v140, a3, a4, a5);
			v143 = fla((fp as u64).wrapping_add(7680), 8);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(7680), &v9, 8);
			cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(3072), &v9, 8);
			if v48 {
				v168 = v113;
				break 'b41;
			} else {
				v168 = splat(if v48 { u32::MAX } else { 0 });
				break 'b41;
			}
		}
		'b46: {
			v169 = v168;
			v170 = and_r(v9, v169);
			v171 = any(&v170);
			if v171 {
				v173 = add_r(splat(a2 as u32), v111);
				v174 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v176 = idaca70592dabdca0(cx, fp.wrapping_add(4608), v170, a1, add_r(v173, v174), v134);
				break 'b46;
			} else {
				break 'b46;
			}
		}
		'b51: {
			v179 = fla((fp as u64).wrapping_add(2820), 8);
			v180 = ld_u32(((fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v181 = add_r(v111, v180);
			v182 = any(&v9);
			if v182 {
				v184 = v110.wrapping_add(a4);
				if v182 {
					if ((v184 < 256u32)) {
						(v110, v111) = (v184, v181);
						continue 'l23;
					} else {
						break 'b51;
					}
				} else {
					break 'b51;
				}
			} else {
				break 'b51;
			}
		}
		'b126: {
			if ((v37 == 0u32)) {
				'b61: {
					v193 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v194 = (v193 as u32);
					v195 = (v194 as u64);
					if ((v195 >= 128u64)) {
						(v200, v201) = (1u32, v195);
						'l60: loop {
							v202 = v200.wrapping_add(1u32);
							if v182 {
								v209 = v201.wrapping_shr(7u64 as u32);
								if v182 {
									if ((v209 >= 128u64)) {
										(v200, v201) = (v202, v209);
										continue 'l60;
									} else {
										v204 = v202;
										break 'b61;
									}
								} else {
									v204 = v202;
									break 'b61;
								}
							} else {
								v204 = v202;
								break 'b61;
							}
						}
					} else {
						v204 = 1u32;
						break 'b61;
					}
				}
				'b75: {
					v205 = (0u32 < v194);
					if v205 {
						(v217, v218) = (0u32, v204);
						'l74: loop {
							'b93: {
								v219 = a0.wrapping_add(1360u64);
								v222 = v219.wrapping_add((((v217 as u64)).wrapping_mul(16u64)));
								v224 = (((v222.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v226 = (((v224 as u64)) as i64);
								v227 = v226.wrapping_shl((1i64 as i64) as u32);
								v230 = (((v227 ^ v226.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v230 >= 128u64)) {
									(v237, v238) = (1u32, v230);
									'l92: loop {
										v239 = v237.wrapping_add(1u32);
										if v182 {
											v249 = v238.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v249 >= 128u64)) {
													(v237, v238) = (v239, v249);
													continue 'l92;
												} else {
													v241 = v239;
													break 'b93;
												}
											} else {
												v241 = v239;
												break 'b93;
											}
										} else {
											v241 = v239;
											break 'b93;
										}
									}
								} else {
									v241 = 1u32;
									break 'b93;
								}
							}
							'b110: {
								v243 = (((v222.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v244 = (v243 as u64);
								if ((v244 >= 128u64)) {
									(v257, v258) = (1u32, v244);
									'l109: loop {
										v259 = v257.wrapping_add(1u32);
										if v182 {
											v267 = v258.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v267 >= 128u64)) {
													(v257, v258) = (v259, v267);
													continue 'l109;
												} else {
													v261 = v259;
													break 'b110;
												}
											} else {
												v261 = v259;
												break 'b110;
											}
										} else {
											v261 = v259;
											break 'b110;
										}
									}
								} else {
									v261 = 1u32;
									break 'b110;
								}
							}
							v263 = v218.wrapping_add(v241.wrapping_add(v261));
							if v182 {
								v275 = v217.wrapping_add(1u32);
								if v182 {
									if ((v275 < v194)) {
										(v217, v218) = (v275, v263);
										continue 'l74;
									} else {
										v233 = v263;
										break 'b75;
									}
								} else {
									v233 = v263;
									break 'b75;
								}
							} else {
								v233 = v263;
								break 'b75;
							}
						}
					} else {
						v233 = v204;
						break 'b75;
					}
				}
				'b94: {
					if v48 {
						v283 = ceq_r(a3, splat(0u32 as u32));
						v286 = v283;
						break 'b94;
					} else {
						v286 = splat(if v48 { u32::MAX } else { 0 });
						break 'b94;
					}
				}
				'b113: {
					v287 = v286;
					v288 = and_r(v9, v287);
					v289 = any(&v288);
					if v289 {
						v292 = i5122acf9e5a56634(cx, fp.wrapping_add(4608), v288, a1, add_r(splat(a2 as u32), v181), v195);
						if v289 {
							if v205 {
								(v297, v298) = (v292, 0u32);
								'l137: loop {
									v299 = a0.wrapping_add(1360u64);
									v302 = v299.wrapping_add((((v298 as u64)).wrapping_mul(16u64)));
									v304 = (((v302.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v306 = (((v304 as u64)) as i64);
									v307 = v306.wrapping_shl((1i64 as i64) as u32);
									v311 = idaca70592dabdca0(cx, fp.wrapping_add(4608), v288, a1, v297, splat64(((((v307 ^ v306.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64));
									v313 = (((v302.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v315 = idaca70592dabdca0(cx, fp.wrapping_add(4608), v288, a1, v311, splat64(((v313 as u64)) as u64));
									if v289 {
										v321 = v298.wrapping_add(1u32);
										if v289 {
											if ((v321 < v194)) {
												(v297, v298) = (v315, v321);
												continue 'l137;
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									} else {
										break 'b113;
									}
								}
							} else {
								break 'b113;
							}
						} else {
							break 'b113;
						}
					} else {
						break 'b113;
					}
				}
				v295 = add_r(v181, splat(v233 as u32));
				v329 = v295;
				break 'b126;
			} else {
				if ((v37 == 2u32)) {
					v332 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v333 = (v332 as u32);
					(v337, v338, v339) = (v9, a3, splat(0u32 as u32));
					'l62: loop {
						'b78: {
							v340 = any(&v337);
							if v340 {
								v346 = clt_r(v338, splat(v333 as u32));
								v347 = and_r(v337, v346);
								v348 = any(&v347);
								if v348 {
									v351 = a0.wrapping_add(18768u64);
									v354 = add64(splat64(v351 as u64), mul64(cat_w(v338, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v356 = ld_u64((0u64.wrapping_add((v351 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v347, v338), 16);
									v357 = ne64(v356, splat64((-1i64 as i64) as u64));
									v358 = v357;
									v359 = and_r(v347, v358);
									v361 = ld_u64(base_on(&v359, 0u64.wrapping_add((v351 as u64)).wrapping_add(8u64)), ix_on(v359, v338), 16);
									v364 = and_r(v357, lt64s(splat64((0i64 as i64) as u64), v361));
									v365 = bic_r(v347, v364);
									v368 = bsl_r(v347, add_r(v339, bsl_r(v365, splat(0u32 as u32), splat(1u32 as u32))), v339);
									if v348 {
										v371 = add_r(v338, splat(a4 as u32));
										(v337, v338, v339) = (v347, v371, v368);
										continue 'l62;
									} else {
										v342 = v368;
										break 'b78;
									}
								} else {
									v342 = v339;
									break 'b78;
								}
							} else {
								v342 = v339;
								break 'b78;
							}
						}
						'b95: {
							v343 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(4608), v9, v342, a3, a4, a5);
							if v48 {
								v374 = ceq_r(a3, splat(0u32 as u32));
								v377 = v374;
								break 'b95;
							} else {
								v377 = splat(if v48 { u32::MAX } else { 0 });
								break 'b95;
							}
						}
						'b114: {
							v378 = v377;
							v379 = and_r(v9, v378);
							v380 = any(&v379);
							if v380 {
								v382 = add_r(splat(a2 as u32), v181);
								v384 = i5122acf9e5a56634(cx, fp.wrapping_add(4608), v379, a1, v382, ((v343 as u64)));
								break 'b114;
							} else {
								break 'b114;
							}
						}
						'b139: {
							v387 = (v343 as u64);
							if ((v387 >= 128u64)) {
								(v390, v391) = (1u32, v387);
								'l138: loop {
									v392 = v390.wrapping_add(1u32);
									if v182 {
										v400 = v391.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v400 >= 128u64)) {
												(v390, v391) = (v392, v400);
												continue 'l138;
											} else {
												v394 = v392;
												break 'b139;
											}
										} else {
											v394 = v392;
											break 'b139;
										}
									} else {
										v394 = v392;
										break 'b139;
									}
								}
							} else {
								v394 = 1u32;
								break 'b139;
							}
						}
						v395 = add_r(v181, splat(v394 as u32));
						if ((0u32 < v333)) {
							(v408, v409) = (0u32, v395);
							'l157: loop {
								'b170: {
									v410 = add_r(splat(v408 as u32), a3);
									v411 = clt_r(v410, splat(v333 as u32));
									v412 = v411;
									v413 = and_r(v9, v412);
									v414 = a0.wrapping_add(18768u64);
									v417 = add64(splat64(v414 as u64), mul64(cat_w(v410, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v418 = add64(v417, splat64(0u64 as u64));
									v419 = ld_u64(base_on(&v413, 0u64.wrapping_add((v414 as u64)).wrapping_add(0u64)), ix_on(v413, v410), 16);
									v421 = and_r(v411, ne64(v419, splat64((-1i64 as i64) as u64)));
									v422 = v421;
									v423 = and_r(v9, v422);
									v424 = add64(v417, splat64(8u64 as u64));
									v425 = ld_u64(base_on(&v423, 0u64.wrapping_add((v414 as u64)).wrapping_add(8u64)), ix_on(v423, v410), 16);
									v427 = and_r(v421, lt64s(splat64((0i64 as i64) as u64), v425));
									v428 = fla((fp as u64).wrapping_add(3328), 8);
									v429 = v427;
									v430 = and_r(v9, v429);
									v431 = bic_r(v9, v429);
									v432 = any(&v430);
									if v432 {
										v436 = ld_u64((0u64.wrapping_add((v414 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v430, v410), 16);
										v437 = v436;
										(v447, v448, v449) = (v430, v437, splat(1u32 as u32));
										'l169: loop {
											'b183: {
												v450 = any(&v447);
												if v450 {
													v457 = ge64(v448, splat64(128u64 as u64));
													v458 = and_r(v447, v457);
													v459 = any(&v458);
													if v459 {
														v463 = bsl_r(v458, add_r(v449, splat(1u32 as u32)), v449);
														if v459 {
															v467 = bsl_w(v458, shr64(v448, (7u64 as u32) % 64), v448);
															(v447, v448, v449) = (v458, v467, v463);
															continue 'l169;
														} else {
															v452 = v463;
															break 'b183;
														}
													} else {
														v452 = v449;
														break 'b183;
													}
												} else {
													v452 = v449;
													break 'b183;
												}
											}
											v453 = ld_u64((0u64.wrapping_add((v414 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v430, v410), 16);
											v454 = v453;
											(v470, v471, v472) = (v430, v454, splat(1u32 as u32));
											'l192: loop {
												'b205: {
													v473 = any(&v470);
													if v473 {
														v479 = ge64(v471, splat64(128u64 as u64));
														v480 = and_r(v470, v479);
														v481 = any(&v480);
														if v481 {
															v485 = bsl_r(v480, add_r(v472, splat(1u32 as u32)), v472);
															if v481 {
																v489 = bsl_w(v480, shr64(v471, (7u64 as u32) % 64), v471);
																(v470, v471, v472) = (v480, v489, v485);
																continue 'l192;
															} else {
																v475 = v485;
																break 'b205;
															}
														} else {
															v475 = v472;
															break 'b205;
														}
													} else {
														v475 = v472;
														break 'b205;
													}
												}
												v476 = add_r(v452, v475);
												v440 = v476;
												break 'b170;
											}
										}
									} else {
										v440 = splat(v25 as u32);
										break 'b170;
									}
								}
								'b184: {
									v441 = bsl_r(v431, splat(0u32 as u32), v440);
									v442 = fla((fp as u64).wrapping_add(3584), 8);
									ib9044d1bbeaeff39(cx, fp.wrapping_add(4608), v9, v441, a3, a4, a5);
									cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(7680), &v9, 8);
									cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(3584), &v9, 8);
									if v48 {
										v494 = v427;
										break 'b184;
									} else {
										v494 = splat(if v48 { u32::MAX } else { 0 });
										break 'b184;
									}
								}
								'b200: {
									v495 = v494;
									v496 = and_r(v9, v495);
									v497 = any(&v496);
									if v497 {
										v499 = add_r(splat(a2 as u32), v409);
										v500 = ld_u32(((fp as u64).wrapping_add(3328)) as *const u8, iota(0), 8);
										v501 = add_r(v499, v500);
										v502 = ld_u64((0u64.wrapping_add((v414 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v496, v410), 16);
										v504 = idaca70592dabdca0(cx, fp.wrapping_add(4608), v496, a1, v501, v502);
										v505 = ld_u64((0u64.wrapping_add((v414 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v496, v410), 16);
										v507 = idaca70592dabdca0(cx, fp.wrapping_add(4608), v496, a1, v504, v505);
										break 'b200;
									} else {
										break 'b200;
									}
								}
								v510 = fla((fp as u64).wrapping_add(3332), 8);
								v511 = ld_u32(((fp as u64).wrapping_add(3332)) as *const u8, iota(0), 8);
								v512 = add_r(v409, v511);
								if v182 {
									v514 = v408.wrapping_add(a4);
									if v182 {
										if ((v514 < v333)) {
											(v408, v409) = (v514, v512);
											continue 'l157;
										} else {
											v329 = v512;
											break 'b126;
										}
									} else {
										v329 = v512;
										break 'b126;
									}
								} else {
									v329 = v512;
									break 'b126;
								}
							}
						} else {
							v329 = v395;
							break 'b126;
						}
					}
				} else {
					'b71: {
						v335 = (v37 == 1u32);
						if v335 {
							v522 = a0.wrapping_add(2384u64);
							v526 = v522;
							break 'b71;
						} else {
							v524 = a0.wrapping_add(51536u64);
							v526 = v524;
							break 'b71;
						}
					}
					'b91: {
						if v335 {
							v530 = 4096u32;
							break 'b91;
						} else {
							v530 = 8192u32;
							break 'b91;
						}
					}
					(v532, v533, v534) = (v9, a3, splat(0u32 as u32));
					'l96: loop {
						'b117: {
							v535 = any(&v532);
							if v535 {
								v541 = clt_r(v533, splat(v530 as u32));
								v542 = and_r(v532, v541);
								v543 = any(&v542);
								if v543 {
									v549 = ld_u32((0u64.wrapping_add((v526 as u64))) as *const u8, ix_on(v542, v533), 4);
									v551 = cne_r(v549, splat(0u32 as u32));
									v552 = bic_r(v542, v551);
									v555 = bsl_r(v542, add_r(v534, bsl_r(v552, splat(0u32 as u32), splat(1u32 as u32))), v534);
									if v543 {
										v558 = add_r(v533, splat(a4 as u32));
										(v532, v533, v534) = (v542, v558, v555);
										continue 'l96;
									} else {
										v537 = v555;
										break 'b117;
									}
								} else {
									v537 = v534;
									break 'b117;
								}
							} else {
								v537 = v534;
								break 'b117;
							}
						}
						'b140: {
							v538 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(4608), v9, v537, a3, a4, a5);
							if v48 {
								v561 = ceq_r(a3, splat(0u32 as u32));
								v564 = v561;
								break 'b140;
							} else {
								v564 = splat(if v48 { u32::MAX } else { 0 });
								break 'b140;
							}
						}
						'b160: {
							v565 = v564;
							v566 = and_r(v9, v565);
							v567 = any(&v566);
							if v567 {
								v569 = add_r(splat(a2 as u32), v181);
								v571 = i5122acf9e5a56634(cx, fp.wrapping_add(4608), v566, a1, v569, ((v538 as u64)));
								if v335 {
									v578 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v580 = (((v578 as u64)) as i64);
									v581 = v580.wrapping_shl((1i64 as i64) as u32);
									v585 = i5122acf9e5a56634(cx, fp.wrapping_add(4608), v566, a1, v571, ((((v581 ^ v580.wrapping_shr((63i64 as i64) as u32))) as u64)));
									break 'b160;
								} else {
									break 'b160;
								}
							} else {
								break 'b160;
							}
						}
						'b172: {
							v574 = (v538 as u64);
							if ((v574 >= 128u64)) {
								(v588, v589) = (1u32, v574);
								'l171: loop {
									v590 = v588.wrapping_add(1u32);
									if v182 {
										v596 = v589.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v596 >= 128u64)) {
												(v588, v589) = (v590, v596);
												continue 'l171;
											} else {
												v592 = v590;
												break 'b172;
											}
										} else {
											v592 = v590;
											break 'b172;
										}
									} else {
										v592 = v590;
										break 'b172;
									}
								}
							} else {
								v592 = 1u32;
								break 'b172;
							}
						}
						'b189: {
							if v335 {
								v605 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v607 = (((v605 as u64)) as i64);
								v608 = v607.wrapping_shl((1i64 as i64) as u32);
								v611 = (((v608 ^ v607.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v611 >= 128u64)) {
									(v621, v622) = (1u32, v611);
									'l197: loop {
										v623 = v621.wrapping_add(1u32);
										if v182 {
											v627 = v622.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v627 >= 128u64)) {
													(v621, v622) = (v623, v627);
													continue 'l197;
												} else {
													v615 = v623;
													break 'b189;
												}
											} else {
												v615 = v623;
												break 'b189;
											}
										} else {
											v615 = v623;
											break 'b189;
										}
									}
								} else {
									v615 = 1u32;
									break 'b189;
								}
							} else {
								v615 = 0u32;
								break 'b189;
							}
						}
						v618 = (words2(add_r(v181, splat(v592.wrapping_add(v615) as u32)))[first(&v9) & 7] as u32);
						v619 = i3caa0ba49334cb85(cx, fp.wrapping_add(4608), v9, v526, v530, a1, a2, v618, a3, a4, a5);
						v329 = v619;
						break 'b126;
					}
				}
			}
		}
		return v329;
	}
}

/// `text_byte`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1417db1e4c4d858c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: i32;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v9 = 0i32;
		v15 = add64(a0, splat64(36u64 as u64));
		v16 = lda_u32(v15, v0);
		v17 = add64(a0, splat64(32u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v16, v18);
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(24u64 as u64));
			v26 = ib44a0411d672d02a(cx, fp.wrapping_add(1024), v21, a0, v24, add64(a0, splat64(28u64 as u64)));
			sta_u32(v17, v21, v26);
			sta_u32(v15, v21, splat(0u32 as u32));
			v29 = lda_u32(v17, v21);
			v31 = ceq_r(v29, splat(0u32 as u32));
			v32 = and_r(v21, v31);
			v33 = bic_r(v21, v32);
			v34 = lda_u32(v17, v33);
			v36 = ceq_r(v34, splat(4294967295u32 as u32));
			v37 = and_r(v33, v36);
			v38 = bsl_r(v37, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
			v39 = orr_r(v32, v37);
			(v42, v43) = (v39, v38);
			break 'b3;
		} else {
			(v42, v43) = (v4, splat(v9 as u32));
			break 'b3;
		}
	}
	'b6: {
		v44 = bic_r(v0, v42);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(a0, splat64(28u64 as u64)), v44);
			v49 = lda_u32(v15, v44);
			sta_u32(v15, v44, add_r(v49, splat(1u32 as u32)));
			v56 = bsl_r(v44, and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v49).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), v43);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v43;
			break 'b6;
		}
	}
	return v59;
}

/// `merge_sketch_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1419419e77b82164(cx: Cx) {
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
	i344a61047f74f62f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `bloom_word_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14943d9463094eb5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v10 = i81bbcc5bd6a96492(cx, fp.wrapping_add(2048), v2, a1, bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
	v15 = lda_u64_o(add64(a0, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10)), R([vdupq_n_u32(0); 2]))), v2);
	v16 = lo::<2, 4>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v22 = lda_u32_o(add64(a0, cat_w(v16, R([vdupq_n_u32(0); 2]))), v2);
	v26 = lo::<2, 4>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
}

/// `uglycl_op`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14a31df07a060a30(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
	let mut v71: u32;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v13: bool;
	let mut v17: bool;
	let mut v21: bool;
	let mut v25: bool;
	let mut v29: bool;
	let mut v33: bool;
	let mut v37: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v49: bool;
	let mut v53: bool;
	let mut v57: bool;
	let mut v61: bool;
	let mut v65: bool;
	let mut v69: bool;
	let mut v89: u32;
	let mut v9: u32;
	let mut v93: u32;
	let mut v185: bool;
	let mut v199: bool;
	let mut v213: u32;
	let mut v102: u32;
	let mut v100: u32;
	let mut v113: u32;
	let mut v109: u32;
	let mut v126: u32;
	let mut v134: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v158: u32;
	let mut v166: u32;
	let mut v174: u32;
	let mut v182: u32;
	let mut v189: bool;
	let mut v192: bool;
	let mut v206: bool;
	let mut v204: bool;
	let mut v103: u32;
	let mut v114: u32;
	let mut v118: u32;
	let mut v127: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v167: u32;
	let mut v175: u32;
	let mut v183: u32;
	let mut v119: u32;
	let mut v196: u32;
	let mut v210: u32;
	let mut v197: u32;
	let mut v211: u32;
	'b62: {
		'b31: {
			'b30: {
				'b29: {
					'b28: {
						'b27: {
							'b26: {
								'b25: {
									'b24: {
										'b23: {
											'b22: {
												'b21: {
													'b20: {
														'b19: {
															'b18: {
																'b17: {
																	v0 = k;
																	v4 = R([vdupq_n_u32(0); 2]);
																	v5 = 0u32;
																	match a0 {
																		4u32 => {
																			v71 = a1.wrapping_add(a2);
																			(v11, v12) = (v4, v71);
																			break 'b17;
																		}
																		5u32 => {
																			(v11, v12) = (v0, v5);
																			break 'b17;
																		}
																		6u32 => {
																			(v15, v16) = (v0, v5);
																			break 'b18;
																		}
																		7u32 => {
																			(v19, v20) = (v0, v5);
																			break 'b19;
																		}
																		8u32 => {
																			(v23, v24) = (v0, v5);
																			break 'b20;
																		}
																		9u32 => {
																			(v27, v28) = (v0, v5);
																			break 'b21;
																		}
																		10u32 => {
																			(v31, v32) = (v0, v5);
																			break 'b22;
																		}
																		11u32 => {
																			(v35, v36) = (v0, v5);
																			break 'b23;
																		}
																		12u32 => {
																			(v39, v40) = (v0, v5);
																			break 'b24;
																		}
																		13u32 => {
																			(v43, v44) = (v0, v5);
																			break 'b25;
																		}
																		14u32 => {
																			(v47, v48) = (v0, v5);
																			break 'b26;
																		}
																		15u32 => {
																			(v51, v52) = (v0, v5);
																			break 'b27;
																		}
																		16u32 => {
																			(v55, v56) = (v0, v5);
																			break 'b28;
																		}
																		17u32 => {
																			(v59, v60) = (v0, v5);
																			break 'b29;
																		}
																		18u32 => {
																			(v63, v64) = (v0, v5);
																			break 'b30;
																		}
																		_ => {
																			(v67, v68) = (v0, v5);
																			break 'b31;
																		}
																	}
																}
																v13 = any(&v11);
																if v13 {
																	v89 = if any(&v11) { a1.wrapping_sub(a2) } else { v12 };
																	(v15, v16) = (v4, v89);
																	break 'b18;
																} else {
																	v9 = v12;
																	break 'b62;
																}
															}
															v17 = any(&v15);
															if v17 {
																v93 = if any(&v15) { a1.wrapping_mul(a2) } else { v16 };
																(v19, v20) = (v4, v93);
																break 'b19;
															} else {
																v9 = v16;
																break 'b62;
															}
														}
														v21 = any(&v19);
														if v21 {
															'b87: {
																if ((a2 == 0u32)) {
																	v102 = 0u32;
																	break 'b87;
																} else {
																	v100 = a1.checked_div(a2).unwrap_or(0);
																	v102 = v100;
																	break 'b87;
																}
															}
															v103 = if any(&v19) { v102 } else { v20 };
															(v23, v24) = (v4, v103);
															break 'b20;
														} else {
															v9 = v20;
															break 'b62;
														}
													}
													v25 = any(&v23);
													if v25 {
														'b88: {
															if ((a2 == 0u32)) {
																v113 = 0u32;
																break 'b88;
															} else {
																'b101: {
																	v109 = a1.checked_div(a2).unwrap_or(0);
																	if ((a1.checked_rem(a2).unwrap_or(0) != 0u32)) {
																		v118 = 1u32;
																		break 'b101;
																	} else {
																		v118 = 0u32;
																		break 'b101;
																	}
																}
																v119 = v109.wrapping_add(v118);
																v113 = v119;
																break 'b88;
															}
														}
														v114 = if any(&v23) { v113 } else { v24 };
														(v27, v28) = (v4, v114);
														break 'b21;
													} else {
														v9 = v24;
														break 'b62;
													}
												}
												v29 = any(&v27);
												if v29 {
													'b91: {
														if ((a1 < a2)) {
															v126 = a1;
															break 'b91;
														} else {
															v126 = a2;
															break 'b91;
														}
													}
													v127 = if any(&v27) { v126 } else { v28 };
													(v31, v32) = (v4, v127);
													break 'b22;
												} else {
													v9 = v28;
													break 'b62;
												}
											}
											v33 = any(&v31);
											if v33 {
												'b92: {
													if ((a1 > a2)) {
														v134 = a1;
														break 'b92;
													} else {
														v134 = a2;
														break 'b92;
													}
												}
												v135 = if any(&v31) { v134 } else { v32 };
												(v35, v36) = (v4, v135);
												break 'b23;
											} else {
												v9 = v32;
												break 'b62;
											}
										}
										v37 = any(&v35);
										if v37 {
											'b93: {
												if ((a1 < a2)) {
													v142 = 1u32;
													break 'b93;
												} else {
													v142 = 0u32;
													break 'b93;
												}
											}
											v143 = if any(&v35) { v142 } else { v36 };
											(v39, v40) = (v4, v143);
											break 'b24;
										} else {
											v9 = v36;
											break 'b62;
										}
									}
									v41 = any(&v39);
									if v41 {
										'b94: {
											if ((a1 <= a2)) {
												v150 = 1u32;
												break 'b94;
											} else {
												v150 = 0u32;
												break 'b94;
											}
										}
										v151 = if any(&v39) { v150 } else { v40 };
										(v43, v44) = (v4, v151);
										break 'b25;
									} else {
										v9 = v40;
										break 'b62;
									}
								}
								v45 = any(&v43);
								if v45 {
									'b95: {
										if ((a1 == a2)) {
											v158 = 1u32;
											break 'b95;
										} else {
											v158 = 0u32;
											break 'b95;
										}
									}
									v159 = if any(&v43) { v158 } else { v44 };
									(v47, v48) = (v4, v159);
									break 'b26;
								} else {
									v9 = v44;
									break 'b62;
								}
							}
							v49 = any(&v47);
							if v49 {
								'b96: {
									if ((a1 != a2)) {
										v166 = 1u32;
										break 'b96;
									} else {
										v166 = 0u32;
										break 'b96;
									}
								}
								v167 = if any(&v47) { v166 } else { v48 };
								(v51, v52) = (v4, v167);
								break 'b27;
							} else {
								v9 = v48;
								break 'b62;
							}
						}
						v53 = any(&v51);
						if v53 {
							'b97: {
								if ((a1 > a2)) {
									v174 = 1u32;
									break 'b97;
								} else {
									v174 = 0u32;
									break 'b97;
								}
							}
							v175 = if any(&v51) { v174 } else { v52 };
							(v55, v56) = (v4, v175);
							break 'b28;
						} else {
							v9 = v52;
							break 'b62;
						}
					}
					v57 = any(&v55);
					if v57 {
						'b98: {
							if ((a1 >= a2)) {
								v182 = 1u32;
								break 'b98;
							} else {
								v182 = 0u32;
								break 'b98;
							}
						}
						v183 = if any(&v55) { v182 } else { v56 };
						(v59, v60) = (v4, v183);
						break 'b29;
					} else {
						v9 = v56;
						break 'b62;
					}
				}
				v61 = any(&v59);
				if v61 {
					'b99: {
						v185 = (a1 != 0u32);
						if v185 {
							v189 = if any(&v59) { ((a2 != 0u32)) } else { v185 };
							v192 = v189;
							break 'b99;
						} else {
							v192 = v185;
							break 'b99;
						}
					}
					'b106: {
						if v192 {
							v196 = 1u32;
							break 'b106;
						} else {
							v196 = 0u32;
							break 'b106;
						}
					}
					v197 = if any(&v59) { v196 } else { v60 };
					(v63, v64) = (v4, v197);
					break 'b30;
				} else {
					v9 = v60;
					break 'b62;
				}
			}
			v65 = any(&v63);
			if v65 {
				'b100: {
					v199 = (a1 != 0u32);
					if v199 {
						v206 = v199;
						break 'b100;
					} else {
						v204 = if any(&v63) { ((a2 != 0u32)) } else { v199 };
						v206 = v204;
						break 'b100;
					}
				}
				'b107: {
					if v206 {
						v210 = 1u32;
						break 'b107;
					} else {
						v210 = 0u32;
						break 'b107;
					}
				}
				v211 = if any(&v63) { v210 } else { v64 };
				(v67, v68) = (v4, v211);
				break 'b31;
			} else {
				v9 = v64;
				break 'b62;
			}
		}
		v69 = any(&v67);
		if v69 {
			v213 = if any(&v67) { 0u32 } else { v68 };
			v9 = v213;
			break 'b62;
		} else {
			v9 = v68;
			break 'b62;
		}
	}
	return v9;
}

/// `atoms_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14afccd77b74230f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32_o(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32_o(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32_o(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32_o(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 2]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<2, 4>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 2]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = i8ed9d233c0cf4009(cx, fp.wrapping_add(4096), v85, a0, sub_r(v73, v24), a1);
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v106 = and_r(add_r(v56, splat(1u32 as u32)), v37);
			if v92 {
				(v55, v56, v57, v58) = (v91, v106, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `merge_sketch_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14d8b5701653d4c9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v44: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	'b3: {
		v3 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(14336);
		i6be6210647bbee44(cx, fp.wrapping_add(26112), v3, a0, a1, a2, false);
		v13 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v17 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(26112), v3, v21, v17);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			v37 = (fp as u64).wrapping_add(26112);
			core::ptr::copy((v10 as u64) as *const u8, (v37 as u64) as *mut u8, 216);
			v39 = (fp as u64).wrapping_add(26296);
			v40 = (((v39 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `ch_in_part`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14dbad1c0bf99c6b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	'b5: {
		v4 = k;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v18 = ie86b9a480c4ed17b(cx, fp.wrapping_add(16896), v4, a0, v17, a4, 2u32);
		v19 = ie86b9a480c4ed17b(cx, fp.wrapping_add(16896), v4, a0, v17, a4, 3u32);
		v21 = ceq_r(a2, splat(0u32 as u32));
		v22 = and_r(v4, v21);
		v23 = lt64s(v19, splat64((0i64 as i64) as u64));
		v24 = bic_r(v4, v22);
		v25 = any(&v24);
		if v25 {
			'b8: {
				v28 = ceq_r(a2, splat(1u32 as u32));
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					'b9: {
						v36 = and_r(v23, ge64s(v18, splat64((0i64 as i64) as u64)));
						v38 = and_r(v36, lt64s(v18, splat64((64i64 as i64) as u64)));
						v39 = v38;
						v40 = and_r(v29, v39);
						v41 = any(&v40);
						if v41 {
							v49 = add_r(a3, splat(24u32 as u32));
							v52 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v40, v49), 1);
							v57 = bsl_r(v40, ne64(and_r(shrv64(v52, and_r(lo::<2, 4>(v18), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v38);
							v60 = v57;
							break 'b9;
						} else {
							v60 = v38;
							break 'b9;
						}
					}
					v61 = bsl_r(v29, v60, v23);
					v62 = orr_r(v22, v29);
					(v44, v45) = (v62, v61);
					break 'b8;
				} else {
					(v44, v45) = (v22, v23);
					break 'b8;
				}
			}
			v46 = bic_r(v24, v44);
			v47 = any(&v46);
			if v47 {
				'b14: {
					v64 = ge64s(v19, splat64((0i64 as i64) as u64));
					v65 = v64;
					v66 = and_r(v46, v65);
					v67 = any(&v66);
					if v67 {
						v70 = add_r(a3, splat(0u32 as u32));
						v73 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v66, v70), 1);
						v77 = bsl_r(v66, eq64(v18, sx64(v73)), v64);
						v80 = v77;
						break 'b14;
					} else {
						v80 = v64;
						break 'b14;
					}
				}
				v81 = bsl_r(v46, v80, v45);
				v33 = v81;
				break 'b5;
			} else {
				v33 = v45;
				break 'b5;
			}
		} else {
			v33 = v23;
			break 'b5;
		}
	}
	return v33;
}

/// `merge_digests_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1506d42c83d7dbfe(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v7: R<2>;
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
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(46592), v7);
	v56 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ic2c17aa8155b9af3(cx, fp.wrapping_add(46592), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ib9bd12cf59c960a7(cx, fp.wrapping_add(46592), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			i32d713b5d5dc8157(cx, fp.wrapping_add(46592), v7, v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v7, v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 64);
			i509e0dfa102905f4(cx, fp.wrapping_add(46592), v7, v133, v129);
			v136 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v7, v53, v139);
			v141 = fla((fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v7, v53, v143);
			v145 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32_o(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((fp as u64).wrapping_add(42496), 104);
			i27d32677c3d45b01(cx, fp.wrapping_add(46592), v7, splat64(v144 as u64), v122, v149);
			v152 = fla((fp as u64).wrapping_add(60416), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(60416), &v7, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v7, 104);
			i08db0fab1f5e21e2(cx, fp.wrapping_add(46592), v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i151545931e671c59(cx: Cx) {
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
	ibe5abd9db353fbfe(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_head_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i15225263e3d2c854(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	v0 = k;
	v18 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = i45bd650a5cef596c(cx, fp.wrapping_add(10752), v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, splat(v21 as u32));
				sta_u64(v32, v26, v33);
				if v27 {
					v37 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v37);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `ch_ctx_var`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i153db26c6fdf64fb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v21: R<2>;
	let mut v45: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v48: u32;
	v0 = k;
	v11 = add_r(a1, splat(16u32 as u32));
	v14 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v16, v17, v18) = (v0, 0u32, v14);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v38 = clt_r(splat(v17 as u32), a2);
				v39 = and_r(v16, v38);
				v40 = any(&v39);
				if v40 {
					v45 = bsl_r(v39, and_r(v18, sub_r(v18, splat(1u32 as u32))), v18);
					if v40 {
						v48 = v17.wrapping_add(1u32);
						(v16, v17, v18) = (v39, v48, v45);
						continue 'l1;
					} else {
						v21 = v45;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		v23 = ceq_r(v21, splat(0u32 as u32));
		v24 = bic_r(v0, v23);
		v27 = R(core::array::from_fn(|r| vclzq_u32(and_r(v21, sub_r(splat(0u32 as u32), v21)).0[r])));
		v29 = bsl_r(v24, sub_r(splat(31u32 as u32), v27), splat(32u32 as u32));
		v30 = add_r(a1, splat(40u32 as u32));
		v32 = add_r(v30, mul_r(splat(8u32 as u32), v29));
		v35 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v32), 1);
		return v35;
	}
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i155403259e68f81e(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i035f76e350d1ed86(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `k0_index_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i156c0e60f1d2b103(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v4: R<2>;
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
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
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
	v25 = (fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (fp as u64).wrapping_add(1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (fp as u64).wrapping_add(1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (fp as u64).wrapping_add(1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = ie7cc1f6abb289822(cx, fp.wrapping_add(2560), v1, v36, 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let a = at(0u64.wrapping_add((v45 as u64)), v46, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(a1); let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v58 = and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32));
			if v55 {
				(v41, v42, v43) = (v54, v58, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_count_before`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i15b3a2b75c0fcd5a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = i065a62550934bf2f(cx, fp.wrapping_add(8192), v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ia4308b50906eeef5(cx, fp.wrapping_add(8192), v23, a0, v19, v20, a4);
			v27 = bsl_w(v23, v26, splat64((0i64 as i64) as u64));
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v30;
}

/// `drop_parts_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i15e0e1bfd031738f(cx: Cx) {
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
	i4d8dc3a60d587165(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `plan_order_order_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1627c6eac26144ed(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v10: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(28672), v10);
	v60 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ic2c17aa8155b9af3(cx, fp.wrapping_add(28672), v10, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = ib9bd12cf59c960a7(cx, fp.wrapping_add(28672), v10, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v110 = (((v71.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v111 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v106, v57, v110);
					v113 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v114 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v106, v57, v113);
					v116 = (((v111.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
					v118 = (((v74.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
					if ((v118 != 0u64)) {
						v123 = 336u32.wrapping_add(4480u32.wrapping_mul(v116));
						v125 = add_r(splat(v123 as u32), mul_r(splat(4u32 as u32), v97));
						v128 = ldg_u32_o((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v106, v125), 1);
						v131 = v128;
						break 'b12;
					} else {
						v131 = v97;
						break 'b12;
					}
				}
				v132 = fla((fp as u64).wrapping_add(20992), 216);
				i9c748aba5827ed91(cx, fp.wrapping_add(28672), v106, splat64(v57 as u64), splat64(v74 as u64));
				v134 = fla((fp as u64).wrapping_add(44032), 216);
				cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(44032), &v106, 216);
				v137 = (((v71.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v138 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v106, v57, v137);
				v140 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v106, v57, v140);
				v143 = (((v74.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				ia6cb7a65f818b296(cx, fp.wrapping_add(28672), v106, v132, v111, v114, v138, v141, v131, v143);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i162d2c7e0974e5c0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v35: R<2>;
	let mut v39: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v42: R<2>;
	'b3: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v18 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v3);
		v20 = ceq_r(v18, splat(17u32 as u32));
		v21 = and_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i226f8af13f8b63de(cx, fp.wrapping_add(1536), v21, a0, a1, a2, a3);
			(v27, v28) = (v21, v24);
			break 'b3;
		} else {
			(v27, v28) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b7: {
		v29 = bic_r(v3, v27);
		v30 = any(&v29);
		if v30 {
			v32 = i1d33eeba8917934e(cx, fp.wrapping_add(3584), v29, a0, a1, a2, a3);
			(v37, v38) = (v29, v32);
			'l6: loop {
				'b12: {
					v39 = any(&v37);
					if v39 {
						v47 = ne64(and_r(v38, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v48 = and_r(v37, v47);
						v49 = any(&v48);
						if v49 {
							v53 = i1d33eeba8917934e(cx, fp.wrapping_add(3584), v48, a0, a1, a2, (lo::<2, 4>(v38)));
							v54 = bsl_w(v48, v53, v38);
							(v37, v38) = (v48, v54);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_r(v29, (lo::<2, 4>(v38)), v28);
				v35 = v42;
				break 'b7;
			}
		} else {
			v35 = v28;
			break 'b7;
		}
	}
	return v35;
}

/// `sk_end_few`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i167cf2c3b9e4698c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v8: R<2>;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<2>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<2>;
	let mut v212: i64;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v215: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<2>;
	let mut v154: R<4>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v217: u64;
	let mut v167: u32;
	let mut v226: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u64;
	let mut v240: i64;
	let mut v242: i64;
	let mut v260: u32;
	let mut v252: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u8;
	let mut v268: u64;
	let mut v276: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<2, 4>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let i = words2(v151); stj_u32(v65, splat(((v155 as u32)) as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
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
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = i86ec611f0b80de44(cx, fp.wrapping_add(2560), v65, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					ie4f57b4c7c9eb137(cx, fp.wrapping_add(2560), v176, a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								i0ca0d278053a0189(cx, fp.wrapping_add(2560), v176, a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = ib547c256d356d71f(cx, fp.wrapping_add(2560), v176, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				v212 = (a0 as i64);
				if v184 {
					v215 = 0u32;
					'l56: loop {
						v217 = ((v212 as u64)).wrapping_add(51536u64);
						(((v217.wrapping_add((((v215 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v226 = v215.wrapping_add(1u32);
							if v184 {
								if ((v226 < 8192u32)) {
									v215 = v226;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v234 = 0u32;
						'l79: loop {
							v235 = a0.wrapping_add(1360u64);
							v238 = v235.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
							v240 = (((v238.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v242 = (((v238.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							ic7d83aa20fab171b(cx, fp.wrapping_add(2560), v177, a0, v240, ((v242 as u64)));
							if v184 {
								v252 = v234.wrapping_add(1u32);
								if v184 {
									if ((v252 < v32)) {
										v234 = v252;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i506bb8e45218801c(cx, fp.wrapping_add(2560), v177, a0, a1, a2);
				if v184 {
					v260 = 0u32;
					'l84: loop {
						v261 = (v212 as u64);
						v262 = v261.wrapping_add(80u64);
						v264 = v262.wrapping_add(((v260 as u64)));
						v265 = i8e1358a9c0d3aa36(cx, fp.wrapping_add(3584), v177, v261, v260);
						(((v264 as u64)) as *mut u8).write_unaligned(v265);
						if v184 {
							v276 = v260.wrapping_add(1u32);
							if v184 {
								if ((v276 < 256u32)) {
									v260 = v276;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v268 = (v212 as u64);
			(((v268.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v268.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i168adf9b5494baf1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = i96ae57636e6ae6d0(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			i7f2369e7e182d623(cx, fp.wrapping_add(9728), v8, a0, v5);
			v13 = fla((fp as u64).wrapping_add(18432), 80);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v8, 80);
			v15 = ia157a287e9e0b1d6(cx, fp.wrapping_add(9728), v8, splat64(a0 as u64), a1, v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `rr_entry`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i16be3bd6569fe594(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = if27271229fa68ebe(cx, fp.wrapping_add(1024), v0, v11, v12, v13, a1);
	v16 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14));
	v19 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v16), 1);
	return v19;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_srow`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a6c970c6d0b81a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v22: i64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v71: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: i64;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v22 = 0i64;
		v24 = (l64(a0)[first(&v3) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = (l64(a1)[first(&v3) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v3) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v3, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a3)[first(&v3) & 7] as u64);
		v40 = eq64(a3, splat64(v38 as u64));
		v41 = bic_r(v3, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b6: {
				v45 = and_r(a5, splat(255u32 as u32));
				v47 = and_r(R([{ let r = 0usize; vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
				v48 = add64(a3, splat64(324u64 as u64));
				v49 = lda_u32(v48, v3);
				v56 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v49, a4), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
				v57 = ie3126c270062d0e5(cx, fp.wrapping_add(8704), v3, a1, v56, v45);
				v61 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v62 = idebbd5fad8a1e61e(cx, fp.wrapping_add(8704), v3, a2, v61);
				v63 = add_r(splat(4u32 as u32), v45);
				v64 = lda_u32(v48, v3);
				v71 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v64, a4), v63))), R([vdupq_n_u32(0); 1]))), v3);
				v75 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v77 = cne_r(and_r(v75, splat(536870912u32 as u32)), splat(0u32 as u32));
				v81 = and_r(v77, cne_r(and_r(v71, splat(1073741824u32 as u32)), splat(0u32 as u32)));
				v82 = and_r(v3, v81);
				v83 = any(&v82);
				if v83 {
					v92 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v82);
					v94 = ceq_r(v47, sub_r(v92, splat(1u32 as u32)));
					v97 = orr_r(v94, ceq_r(v71, splat(2147483647u32 as u32)));
					v98 = and_r(v82, v97);
					v99 = bic_r(v82, v98);
					v101 = bsl_r(v99, and_r(v71, splat(1073741823u32 as u32)), v71);
					(v104, v105, v106) = (v98, v101, (0i64 as i64));
					break 'b6;
				} else {
					(v104, v105, v106) = (v10, v71, v22);
					break 'b6;
				}
			}
			v107 = bic_r(v3, v104);
			v108 = any(&v107);
			if v108 {
				v116 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v62), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v107);
				v117 = ie899a2b9ed4755a0(cx, fp.wrapping_add(8704), v107, a0, a2, v62, v116, v105, v47);
				v118 = bsl_w(v107, v117, splat64(v106 as u64));
				v87 = v118;
				break 'b5;
			} else {
				v87 = splat64(v106 as u64);
				break 'b5;
			}
		} else {
			v85 = i8a2934b4535bfa0c(cx, fp.wrapping_add(0), v3, v24, v28, v33, v38, a4, a5);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a70367540d01442(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v69: u32;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v14 = (l64(a0)[first(&v5) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, 0u32, splat64(v13 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, splat64(((v39.wrapping_mul(200u32) as u64)) as u64));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v65, v69, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = icd71efc386037b86(cx, fp.wrapping_add(0), v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `wv_crows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a8a9ef419bcf103(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a931607139a80c3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i6c8307ce4e80357b(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
		v15 = i80d60ece612cdf63(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v20 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4096), v3, a0, v15, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v13)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return ((v20 & v30));
}

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a998ee151fdff86(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aa58f24cc5f5de5(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v17: R<1>;
	let mut v48: R<1>;
	let mut v66: bool;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v170: u32;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u32;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v199: u32;
	let mut v200: u32;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: u64;
	let mut v375: u64;
	let mut v377: u64;
	let mut v378: u64;
	let mut v381: R<2>;
	let mut v382: u64;
	let mut v388: R<2>;
	let mut v393: R<1>;
	let mut v269: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v394: bool;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v401: R<1>;
	let mut v289: u32;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: u64;
	let mut v295: u64;
	let mut v297: u64;
	let mut v298: u64;
	let mut v301: R<2>;
	let mut v302: u64;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v314: u32;
	let mut v335: u32;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v590: u32;
	let mut v594: R<1>;
	let mut v417: u64;
	let mut v420: R<1>;
	let mut v422: R<2>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v435: u32;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v448: u64;
	let mut v451: R<1>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v457: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v488: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v502: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v505: u64;
	let mut v510: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v519: R<1>;
	let mut v503: bool;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: u64;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v588: R<1>;
	let mut v529: u64;
	let mut v531: u64;
	let mut v533: u64;
	let mut v534: u64;
	let mut v535: u32;
	let mut v536: R<1>;
	let mut v540: R<1>;
	let mut v541: R<2>;
	let mut v543: R<1>;
	let mut v545: R<2>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v66 = false;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (fp as u64).wrapping_add(7936);
	v78 = (fp as u64).wrapping_add(51200);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(34304), v17, v77.wrapping_sub(v78));
	v81 = fla((fp as u64).wrapping_add(7936), 176);
	v82 = (l64(v81)[first(&v17) & 7] as u64);
	core::ptr::copy((v82 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v84 = i1589d6829c219f01(cx, fp.wrapping_add(34304), v17, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v88 = i31c96e1c255d59d3(cx, fp.wrapping_add(34304), v17, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v75) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v105 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 != 0u32);
			if v106 {
				v113 = v106;
				break 'b5;
			} else {
				v110 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v111 = (v110 != 0u32);
				v113 = v111;
				break 'b5;
			}
		}
		if v113 {
			return ;
		} else {
			v118 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(8u32) as u32), a28);
			v123 = (((v102.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v17, v125);
			v127 = bic_r(v17, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i3da52405010071fc(cx, fp.wrapping_add(34304), v127, v77, v131);
				v134 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = i3da52405010071fc(cx, fp.wrapping_add(34304), v127, v77, v134);
				v137 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = i3da52405010071fc(cx, fp.wrapping_add(34304), v127, v77, v137);
				v140 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v141 = i3da52405010071fc(cx, fp.wrapping_add(34304), v127, v77, v140);
				v143 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = i3da52405010071fc(cx, fp.wrapping_add(34304), v127, v77, v143);
				v146 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v147 = i3da52405010071fc(cx, fp.wrapping_add(34304), v127, v77, v146);
				v148 = v144.wrapping_add(324u64);
				v149 = (((v148 as u64)) as *const u32).read_unaligned();
				v153 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v149 as u32), v118), splat(3u32 as u32))));
				v156 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v127, v153), 1);
				v159 = cne_r(R([{ let r = 0usize; vshlq_u32(v156.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v160 = and_r(v127, v159);
				v161 = orr_r(v126, v160);
				v162 = bic_r(v127, v161);
				v163 = any(&v162);
				if v163 {
					'b16: {
						v166 = (((v95 as u64)) as *const u32).read_unaligned();
						v168 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = i1e0a36bc7699a9aa(cx, fp.wrapping_add(34304), v162, v132, v141, v144, v118, v166);
						v170 = (((v148 as u64)) as *const u32).read_unaligned();
						v174 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v170 as u32), v118), splat(0u32 as u32))));
						v177 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v162, v174), 1);
						v178 = i628f59762b6af472(cx, fp.wrapping_add(34304), v162, v132, v177, v166);
						v179 = v147.wrapping_add(320u64);
						v180 = (((v179 as u64)) as *const u32).read_unaligned();
						v181 = v180.wrapping_sub(1u32);
						v183 = (((v92.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
						v184 = i3da52405010071fc(cx, fp.wrapping_add(34304), v162, v77, v183);
						v186 = (((v92.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v187 = i3da52405010071fc(cx, fp.wrapping_add(34304), v162, v77, v186);
						v189 = (((v92.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v190 = i3da52405010071fc(cx, fp.wrapping_add(34304), v162, v77, v189);
						v191 = (fp as u64).wrapping_add(22784);
						v192 = (fp as u64).wrapping_add(37888);
						i457f0031d8d30ec0(cx, fp.wrapping_add(34304), v162, v92, v184, v187, 5u32, v168, 2u32, v190, v191.wrapping_sub(v192));
						v195 = fla((fp as u64).wrapping_add(22784), 56);
						v196 = (l64(v195)[first(&v162) & 7] as u64);
						core::ptr::copy((v196 as u64) as *const u8, (v191 as u64) as *mut u8, 56);
						v199 = (((v191.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v200 = (((v148 as u64)) as *const u32).read_unaligned();
						v204 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v200 as u32), v118), splat(2u32 as u32))));
						v207 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v162, v204), 1);
						v208 = v207;
						v209 = id96d42b3ec16b207(cx, fp.wrapping_add(34304), v162, v132, v141, v144, v118, v166);
						v210 = cne_r(v209, splat(4294967295u32 as u32));
						v211 = i93d4d20bceb9fc92(cx, fp.wrapping_add(34304), v162, v132, v141, v144, v118, v166, v168);
						v212 = ie66c98f1dc85310a(cx, fp.wrapping_add(34304), v162, v77, v132, v135, v138, v141, v191, v144, v118, v178, v211);
						v213 = and_r(v212, splat(v181 as u32));
						if v163 {
							if ((0u32 <= v181)) {
								(v216, v217, v218, v219, v220) = (v162, v213, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
								'l17: loop {
									'b24: {
										v221 = v147.wrapping_add(384u64);
										v222 = mul_r(splat(16u32 as u32), v217);
										v224 = add64(splat64(v221 as u64), cat_w(v222, R([vdupq_n_u32(0); 1])));
										v225 = { let mut b = bits(&v216); let mut o = [0; 8]; if b != 0 { let _ix = words1(v222); let _ab: u64 = 0u64.wrapping_add((v221 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v227 = ceq_r(v225, splat(0u32 as u32));
										v228 = and_r(v216, v227);
										v229 = any(&v228);
										if v229 {
											v240 = { let mut b = bits(&v228); let mut o = [0; 8]; if b != 0 { let _ix = words1(v222); let _ab: u64 = 0u64.wrapping_add((v221 as u64)); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v118, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v241 = bsl_r(v228, v240, v225);
											v244 = v241;
											break 'b24;
										} else {
											v244 = v225;
											break 'b24;
										}
									}
									'b31: {
										v246 = ceq_r(v244, splat(0u32 as u32));
										v247 = and_r(v216, v246);
										v248 = any(&v247);
										if v248 {
											v250 = bsl_r(v247, splat(if true { u32::MAX } else { 0 }), v218);
											v251 = (((v179 as u64)) as *const u32).read_unaligned();
											v253 = 384u32.wrapping_add(16u32.wrapping_mul(v251));
											v255 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v256 = 8u32.wrapping_mul(v255);
											v258 = add_r(splat(v253 as u32), mul_r(splat(v256 as u32), v217));
											(v267, v268) = (v247, 0u32);
											'l30: loop {
												'b41: {
													v269 = any(&v267);
													if v269 {
														v274 = add_r(v178, splat(8u32 as u32));
														v277 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v267, v274), 1);
														v278 = i73febd2a303ef46e(cx, fp.wrapping_add(35328), v267, v132, v178);
														v279 = v278;
														v280 = bic_r(v267, v279);
														v284 = clt_r(splat(v268 as u32), sub_r(v277, bsl_r(v280, splat(0u32 as u32), splat(1u32 as u32))));
														v285 = and_r(v267, v284);
														v286 = any(&v285);
														if v286 {
															v289 = 8u32.wrapping_mul(v268);
															v290 = add_r(v258, splat(v289 as u32));
															v292 = add64(splat64(v147 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
															v293 = (fp as u64).wrapping_add(34304);
															core::ptr::copy((v77 as u64) as *const u8, (v293 as u64) as *mut u8, 176);
															v295 = (fp as u64).wrapping_add(40960);
															core::ptr::copy((v191 as u64) as *const u8, (v295 as u64) as *mut u8, 56);
															v297 = (fp as u64).wrapping_add(43776);
															v298 = (fp as u64).wrapping_add(81408);
															i034482c08bcce23d(cx, fp.wrapping_add(53760), v285, v293, v132, v135, v138, v141, v295, v144, v297.wrapping_sub(v298));
															v301 = fla((fp as u64).wrapping_add(43776), 296);
															v302 = (l64(v301)[first(&v285) & 7] as u64);
															core::ptr::copy((v302 as u64) as *const u8, (v297 as u64) as *mut u8, 296);
															v308 = ib89a9cfaa4d50177(cx, fp.wrapping_add(53760), v285, v297, v118, add_r(v178, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v268))) as u32)));
															{ let i = words1(v290); stj_u64(v285, v308, |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v310 = bic_r(v285, v161);
															v311 = any(&v310);
															if v311 {
																v314 = v268.wrapping_add(1u32);
																(v267, v268) = (v310, v314);
																continue 'l30;
															} else {
																break 'b41;
															}
														} else {
															break 'b41;
														}
													} else {
														break 'b41;
													}
												}
												v271 = bic_r(v247, v161);
												v272 = orr_r(v219, v271);
												(v261, v262) = (v272, v250);
												break 'b31;
											}
										} else {
											(v261, v262) = (v219, v218);
											break 'b31;
										}
									}
									'b42: {
										v263 = bic_r(v216, v261);
										v264 = bic_r(v263, v161);
										v265 = any(&v264);
										if v265 {
											v318 = i43f943806fd7e63a(cx, fp.wrapping_add(34304), v264, v77, v132, v135, v138, v141, v191, v144, v118, v178, v211, sub_r(v244, splat(1u32 as u32)), v166, v168);
											v319 = v318;
											v320 = and_r(v264, v319);
											v321 = orr_r(v261, v320);
											v322 = bic_r(v264, v321);
											v323 = bic_r(v322, v161);
											v326 = bsl_r(v323, and_r(add_r(v217, splat(1u32 as u32)), splat(v181 as u32)), v217);
											(v329, v330) = (v321, v326);
											break 'b42;
										} else {
											(v329, v330) = (v261, v217);
											break 'b42;
										}
									}
									v331 = bic_r(v216, v329);
									v332 = bic_r(v331, v161);
									v333 = any(&v332);
									if v333 {
										v335 = v220.wrapping_add(1u32);
										if v333 {
											if ((v335 <= v181)) {
												(v216, v217, v218, v219, v220) = (v332, v330, v262, v329, v335);
												continue 'l17;
											} else {
												(v231, v232) = (v330, v262);
												break 'b16;
											}
										} else {
											(v231, v232) = (v330, v262);
											break 'b16;
										}
									} else {
										(v231, v232) = (v330, v262);
										break 'b16;
									}
								}
							} else {
								(v231, v232) = (v213, splat(if false { u32::MAX } else { 0 }));
								break 'b16;
							}
						} else {
							(v231, v232) = (v213, splat(if false { u32::MAX } else { 0 }));
							break 'b16;
						}
					}
					if v163 {
						'b25: {
							v343 = fla((fp as u64).wrapping_add(27648), 24);
							v344 = ied80af8b37b360d3(cx, fp.wrapping_add(34304), v162, splat64(v132 as u64), splat64(v141 as u64), splat64(v144 as u64), v118, v166, v168, v343);
							v345 = v344;
							v346 = and_r(v162, v345);
							v347 = any(&v346);
							if v347 {
								i92a35352c7d480cd(cx, fp.wrapping_add(34304), v346, splat64(v77 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v191 as u64), splat64(v144 as u64), splat64(v147 as u64), v118, v178, v343, v166, v168);
								break 'b25;
							} else {
								break 'b25;
							}
						}
						'b32: {
							v353 = i73febd2a303ef46e(cx, fp.wrapping_add(34304), v162, v132, v178);
							v354 = v353;
							v355 = and_r(v162, v354);
							v356 = bic_r(v162, v354);
							v357 = any(&v355);
							if v357 {
								v362 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v231), splat(1u32 as u32))));
								v363 = sx64(v208);
								v364 = add_r(v178, splat(8u32 as u32));
								v367 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v355, v364), 1);
								v368 = i73febd2a303ef46e(cx, fp.wrapping_add(35328), v355, v132, v178);
								v369 = v368;
								v370 = bic_r(v355, v369);
								v372 = sub_r(v367, bsl_r(v370, splat(0u32 as u32), splat(1u32 as u32)));
								v373 = (fp as u64).wrapping_add(34304);
								core::ptr::copy((v77 as u64) as *const u8, (v373 as u64) as *mut u8, 176);
								v375 = (fp as u64).wrapping_add(40960);
								core::ptr::copy((v191 as u64) as *const u8, (v375 as u64) as *mut u8, 56);
								v377 = (fp as u64).wrapping_add(43776);
								v378 = (fp as u64).wrapping_add(81408);
								i034482c08bcce23d(cx, fp.wrapping_add(53760), v355, v373, v132, v135, v138, v141, v375, v144, v377.wrapping_sub(v378));
								v381 = fla((fp as u64).wrapping_add(43776), 296);
								v382 = (l64(v381)[first(&v355) & 7] as u64);
								core::ptr::copy((v382 as u64) as *const u8, (v377 as u64) as *mut u8, 296);
								v388 = ib89a9cfaa4d50177(cx, fp.wrapping_add(53760), v355, v377, v118, add_r(v178, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v372)))));
								i530ae54268427d0e(cx, fp.wrapping_add(34304), v355, v147, v362, mul64(v363, v388));
								v393 = v232;
								break 'b32;
							} else {
								v393 = splat(if v66 { u32::MAX } else { 0 });
								break 'b32;
							}
						}
						'b45: {
							v394 = any(&v356);
							if v394 {
								'b50: {
									v396 = v210;
									v397 = bic_r(v356, v396);
									v398 = any(&v397);
									if v398 {
										v407 = ie96f70585dc76d8a(cx, fp.wrapping_add(34304), v397, v132, v178);
										v408 = bsl_r(v397, v407, v210);
										v411 = v408;
										break 'b50;
									} else {
										v411 = v210;
										break 'b50;
									}
								}
								'b59: {
									v412 = v411;
									v413 = and_r(v356, v412);
									v414 = bic_r(v356, v412);
									v415 = any(&v413);
									if v415 {
										v417 = v147.wrapping_add(384u64);
										v420 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v231), splat(1u32 as u32)));
										v422 = add64(splat64(v417 as u64), cat_w(v420, R([vdupq_n_u32(0); 1])));
										{ let mut b = bits(&v413); if b != 0 { let _ix = words1(v420); let _ab: u64 = 0u64.wrapping_add((v417 as u64)); let xs = words1(v208);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
										v425 = bsl_r(v413, v232, v393);
										v428 = v425;
										break 'b59;
									} else {
										v428 = v393;
										break 'b59;
									}
								}
								v429 = any(&v414);
								if v429 {
									'b64: {
										v431 = and_r(v211, splat(2147483647u32 as u32));
										v433 = add_r(splat(v168.wrapping_mul(8u32) as u32), v431);
										v435 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v438 = add_r(add_r(splat(v435 as u32), mul_r(splat(128u32 as u32), v433)), splat(8u32 as u32));
										v441 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v414, v438), 1);
										v442 = cne_r(v441, splat(0u32 as u32));
										v443 = v442;
										v444 = and_r(v414, v443);
										v445 = any(&v444);
										if v445 {
											v448 = v147.wrapping_add(384u64);
											v451 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v231), splat(2u32 as u32)));
											v453 = add64(splat64(v448 as u64), cat_w(v451, R([vdupq_n_u32(0); 1])));
											v454 = i461fb5abb2d83784(cx, fp.wrapping_add(34304), v444, v77, v132, v141, v191, v144, v118);
											{ let mut b = bits(&v444); if b != 0 { let _ix = words1(v451); let _ab: u64 = 0u64.wrapping_add((v448 as u64)); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v454))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b64;
										} else {
											break 'b64;
										}
									}
									v461 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
									v462 = and_r(v414, v461);
									v463 = bic_r(v414, v461);
									v464 = bsl_r(v462, splat(if false { u32::MAX } else { 0 }), v428);
									v465 = any(&v463);
									if v465 {
										'b71: {
											v469 = and_r(v442, splat(if ((v199 != 0u32)) { u32::MAX } else { 0 }));
											v470 = and_r(v463, v469);
											v471 = bic_r(v463, v469);
											v472 = any(&v470);
											if v472 {
												v475 = fla((fp as u64).wrapping_add(29184), 128);
												v476 = i8d12a7aa4bd83d6f(cx, fp.wrapping_add(34304), v470, splat64(v77 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v191 as u64), splat64(v144 as u64), v118, v178, v475);
												v477 = ib8f5301a29079498(cx, fp.wrapping_add(34304), v470, splat64(v77 as u64), splat64(v141 as u64), splat64(v191 as u64), v431, v475, v476);
												v479 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v208.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v480 = and_r(v470, v479);
												v481 = bic_r(v470, v479);
												v482 = ceq_r(v477, splat(0u32 as u32));
												v483 = bsl_r(v480, v482, v464);
												v484 = any(&v481);
												if v484 {
													'b78: {
														v490 = v482;
														v491 = and_r(v481, v490);
														v492 = bic_r(v481, v490);
														v493 = any(&v491);
														if v493 {
															'b81: {
																v496 = ceq_r(v169, splat(4294967295u32 as u32));
																v497 = v496;
																v498 = bic_r(v491, v497);
																v499 = any(&v498);
																if v499 {
																	v505 = (fp as u64).wrapping_add(34304);
																	core::ptr::copy((v77 as u64) as *const u8, (v505 as u64) as *mut u8, 176);
																	v510 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(2u32 as u32))));
																	v513 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v498, v510), 1);
																	v514 = i392ca9ffc67f56bc(cx, fp.wrapping_add(41984), v498, v505, v147, v231, v476, v513);
																	v516 = bsl_r(v498, ceq_r(v514, splat(4294967295u32 as u32)), v496);
																	v519 = v516;
																	break 'b81;
																} else {
																	v519 = v496;
																	break 'b81;
																}
															}
															v520 = bsl_r(v491, v519, v483);
															v502 = v520;
															break 'b78;
														} else {
															v502 = v483;
															break 'b78;
														}
													}
													v503 = any(&v492);
													if v503 {
														'b87: {
															v523 = ceq_r(and_r(v477, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v524 = v523;
															v525 = and_r(v492, v524);
															v526 = any(&v525);
															if v526 {
																v529 = (fp as u64).wrapping_add(34304);
																core::ptr::copy((v77 as u64) as *const u8, (v529 as u64) as *mut u8, 176);
																v531 = (fp as u64).wrapping_add(39936);
																core::ptr::copy((v191 as u64) as *const u8, (v531 as u64) as *mut u8, 56);
																v533 = (((v531 as u64)) as *const u64).read_unaligned();
																v534 = (fp as u64).wrapping_add(39968);
																v535 = (((v534 as u64)) as *const u32).read_unaligned();
																v536 = add_r(splat(v535 as u32), v431);
																v540 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v533 as u64))) as *const u32, v536.0[r], v525.0[r]) }]);
																v541 = i6c2029adf23c09f0(cx, fp.wrapping_add(42496), v525, v529, v540);
																v543 = sub_r(and_r(v477, splat(268435455u32 as u32)), splat(1u32 as u32));
																v545 = lda_u64_o(add64(v541, splat64(600u64 as u64)), v525);
																v551 = lda_u32_o(add64(v541, add64(v545, mul64(splat64(4u64 as u64), cat_w(v543, R([vdupq_n_u32(0); 1]))))), v525);
																v553 = bsl_r(v525, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v551.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v523);
																v556 = v553;
																break 'b87;
															} else {
																v556 = v523;
																break 'b87;
															}
														}
														v557 = bsl_r(v492, v556, v502);
														v487 = v557;
														break 'b71;
													} else {
														v487 = v502;
														break 'b71;
													}
												} else {
													v487 = v483;
													break 'b71;
												}
											} else {
												v487 = v464;
												break 'b71;
											}
										}
										v488 = any(&v471);
										if v488 {
											'b84: {
												v559 = ceq_r(v169, splat(4294967295u32 as u32));
												v560 = v559;
												v561 = bic_r(v471, v560);
												v562 = any(&v561);
												if v562 {
													v565 = add_r(v178, splat(8u32 as u32));
													v568 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v561, v565), 1);
													v569 = (fp as u64).wrapping_add(34304);
													core::ptr::copy((v77 as u64) as *const u8, (v569 as u64) as *mut u8, 176);
													v574 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(2u32 as u32))));
													v577 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v561, v574), 1);
													v578 = i392ca9ffc67f56bc(cx, fp.wrapping_add(41984), v561, v569, v147, v231, v568, v577);
													v579 = cne_r(v578, splat(4294967295u32 as u32));
													v580 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v208.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
													v581 = and_r(v579, splat(1));
													v584 = bsl_r(v561, ceq_r(v581, and_r(v580, splat(1))), v559);
													v587 = v584;
													break 'b84;
												} else {
													v587 = v559;
													break 'b84;
												}
											}
											v588 = bsl_r(v471, v587, v487);
											v401 = v588;
											break 'b45;
										} else {
											v401 = v487;
											break 'b45;
										}
									} else {
										v401 = v464;
										break 'b45;
									}
								} else {
									v401 = v428;
									break 'b45;
								}
							} else {
								v401 = v393;
								break 'b45;
							}
						}
						v403 = ceq_r(v401, R([vdupq_n_u32(0); 1]));
						v404 = and_r(v162, v403);
						v405 = any(&v404);
						if v405 {
							v590 = (((v148 as u64)) as *const u32).read_unaligned();
							v594 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v590 as u32), v118), splat(3u32 as u32))));
							stg_u32_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v594, 1, v404, splat(1879048191u32 as u32));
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
				return ;
			}
		}
	}
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ab5cf44c6e2029e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v21: u32;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v185: bool;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v117: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v215: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v412: R<2>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v223: bool;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v157: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v253: R<1>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v234: R<1>;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v266: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v172: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v308: R<1>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v283: R<2>;
	let mut v285: R<1>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v277: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v358: R<1>;
	let mut v364: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v380: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v394: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v401: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v409: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45) = (v2, v4, splat(v21 as u32));
			'l3: loop {
				(v47, v48, v49, v50) = (v43, v4, v44, v45);
				'l5: loop {
					'b10: {
						v51 = any(&v47);
						if v51 {
							v57 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
							v58 = ceq_r(v57, splat(3u32 as u32));
							v59 = v58;
							v60 = and_r(v47, v59);
							v61 = add64(a0, splat64(328u64 as u64));
							v62 = lda_u32(v61, v60);
							v65 = and_r(v58, cne_r(v62, splat(0u32 as u32)));
							v66 = and_r(v47, v65);
							v67 = any(&v66);
							if v67 {
								'b15: {
									v70 = add64(a0, splat64(332u64 as u64));
									v71 = lda_u32(v70, v66);
									v73 = ceq_r(v71, splat(0u32 as u32));
									v74 = and_r(v66, v73);
									v75 = any(&v74);
									if v75 {
										sta_u32(v61, v74, splat(0u32 as u32));
										v79 = orr_r(v48, v74);
										v82 = v79;
										break 'b15;
									} else {
										v82 = v48;
										break 'b15;
									}
								}
								'b26: {
									v83 = bic_r(v66, v82);
									v84 = bic_r(v83, v49);
									v85 = any(&v84);
									if v85 {
										'b30: {
											v87 = lda_u32(v70, v84);
											sta_u32(v70, v84, sub_r(v87, splat(1u32 as u32)));
											v90 = lda_u32(v61, v84);
											v91 = sub_r(v90, splat(1u32 as u32));
											v92 = add64(a0, splat64(184u64 as u64));
											v94 = lda_u32(add64(v92, splat64(44u64 as u64)), v84);
											v95 = add_r(v94, v91);
											v96 = lda_u64(v92, v84);
											v98 = lda_u64(add64(a0, splat64(352u64 as u64)), v84);
											v104 = lda_u32(add64(v96, add64(v98, mul64(splat64(4u64 as u64), cat_w(v91, R([vdupq_n_u32(0); 1]))))), v84);
											sta_u32(v61, v84, v104);
											v107 = lda_u32(add64(a0, splat64(304u64 as u64)), v84);
											v108 = i26a427403e572dc5(cx, fp.wrapping_add(1536), v84, a0, v92, v95, v107);
											v109 = cne_r(v108, splat((0i64 as i32) as u32));
											v110 = v109;
											v111 = bic_r(v84, v110);
											v112 = any(&v111);
											if v112 {
												v119 = i5465471a0ca83a0e(cx, fp.wrapping_add(1536), v111, a0, v92, v95);
												v120 = bsl_r(v111, v119, v109);
												v123 = v120;
												break 'b30;
											} else {
												v123 = v109;
												break 'b30;
											}
										}
										v124 = v123;
										v125 = and_r(v84, v124);
										v126 = bic_r(v84, v82);
										v127 = bic_r(v126, v125);
										v128 = bic_r(v127, v49);
										v129 = any(&v128);
										if v129 {
											'b48: {
												v132 = lda_u32(add64(a0, splat64(308u64 as u64)), v128);
												v134 = lda_u32(add64(a0, splat64(312u64 as u64)), v128);
												v135 = i8d2e60e6210b3c36(cx, fp.wrapping_add(1536), v128, a0, v132, v134, v92, v95);
												v136 = v135;
												v137 = and_r(v128, v136);
												v138 = any(&v137);
												if v138 {
													'b53: {
														v142 = lda_u64(add64(v92, splat64(72u64 as u64)), v137);
														v144 = ne64(v142, splat64(0u64 as u64));
														v145 = and_r(v137, v144);
														v146 = any(&v145);
														if v146 {
															{ let mut b = bits(&v145); if b != 0 { let a = l64(add64(v142, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
															break 'b53;
														} else {
															break 'b53;
														}
													}
													v160 = bsl_r(v137, v95, v50);
													v161 = orr_r(v49, v137);
													(v149, v150) = (v161, v160);
													break 'b48;
												} else {
													(v149, v150) = (v49, v50);
													break 'b48;
												}
											}
											v151 = bic_r(v128, v82);
											v152 = bic_r(v151, v125);
											v153 = bic_r(v152, v149);
											v154 = any(&v153);
											if v154 {
												v164 = lda_u64(add64(v92, splat64(72u64 as u64)), v153);
												v166 = ne64(v164, splat64(0u64 as u64));
												v167 = and_r(v153, v166);
												v168 = any(&v167);
												if v168 {
													{ let mut b = bits(&v167); if b != 0 { let a = l64(add64(v164, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													(v115, v116) = (v149, v150);
													break 'b26;
												} else {
													(v115, v116) = (v149, v150);
													break 'b26;
												}
											} else {
												(v115, v116) = (v149, v150);
												break 'b26;
											}
										} else {
											(v115, v116) = (v49, v50);
											break 'b26;
										}
									} else {
										(v115, v116) = (v49, v50);
										break 'b26;
									}
								}
								v117 = bic_r(v83, v115);
								(v47, v48, v49, v50) = (v117, v82, v115, v116);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b17: {
						v53 = bic_r(v43, v49);
						v54 = any(&v53);
						if v54 {
							(v182, v183, v184) = (v53, v49, v50);
							'l16: loop {
								'b29: {
									v185 = any(&v182);
									if v185 {
										v190 = add64(a0, splat64(320u64 as u64));
										v191 = lda_u32(v190, v182);
										v192 = cne_r(v191, splat(3u32 as u32));
										v193 = v192;
										v194 = and_r(v182, v193);
										v195 = add64(a0, splat64(328u64 as u64));
										v196 = lda_u32(v195, v194);
										v197 = add64(a0, splat64(332u64 as u64));
										v198 = lda_u32(v197, v194);
										v201 = and_r(v192, clt_r(v196, v198));
										v202 = and_r(v182, v201);
										v203 = any(&v202);
										if v203 {
											'b37: {
												v206 = lda_u32(v190, v202);
												v208 = ceq_r(v206, splat(1u32 as u32));
												v209 = and_r(v202, v208);
												v210 = bic_r(v202, v208);
												v211 = any(&v209);
												if v211 {
													v215 = lda_u64(add64(a0, splat64(184u64 as u64)), v209);
													v217 = lda_u32(add64(a0, splat64(324u64 as u64)), v209);
													v218 = lda_u32(v195, v209);
													v219 = i3989f82e6d21a7bd(cx, fp.wrapping_add(1536), v209, v215, 0u32, v217, v218);
													v222 = v219;
													break 'b37;
												} else {
													v222 = splat(v21 as u32);
													break 'b37;
												}
											}
											'b51: {
												v223 = any(&v210);
												if v223 {
													'b56: {
														v225 = lda_u32(v190, v210);
														v227 = ceq_r(v225, splat(4u32 as u32));
														v228 = and_r(v210, v227);
														v229 = bic_r(v210, v227);
														v230 = any(&v228);
														if v230 {
															v253 = lda_u32(v195, v228);
															v255 = lda_u64(add64(a0, splat64(184u64 as u64)), v228);
															v257 = lda_u32(add64(a0, splat64(340u64 as u64)), v228);
															v262 = lda_u32(add64(v255, cat_w(add_r(v257, mul_r(splat(4u32 as u32), v253)), R([vdupq_n_u32(0); 1]))), v228);
															v265 = v262;
															break 'b56;
														} else {
															v265 = splat(v21 as u32);
															break 'b56;
														}
													}
													'b70: {
														v266 = any(&v229);
														if v266 {
															'b72: {
																v268 = lda_u32(v190, v229);
																v270 = ceq_r(v268, splat(5u32 as u32));
																v271 = and_r(v229, v270);
																v272 = bic_r(v229, v270);
																v273 = any(&v271);
																if v273 {
																	v279 = add64(a0, splat64(184u64 as u64));
																	v281 = lda_u32(add64(v279, splat64(44u64 as u64)), v271);
																	v283 = lda_u64(add64(v279, splat64(32u64 as u64)), v271);
																	v285 = lda_u32(add64(a0, splat64(340u64 as u64)), v271);
																	v287 = add64(v283, cat_w(v285, R([vdupq_n_u32(0); 1])));
																	v288 = lda_u32(v195, v271);
																	v289 = ib617dd8545fa088d(cx, fp.wrapping_add(1536), v271, v287, v288);
																	v291 = add_r(v281, (lo::<1, 2>(v289)));
																	v294 = v291;
																	break 'b72;
																} else {
																	v294 = splat(v21 as u32);
																	break 'b72;
																}
															}
															v295 = lda_u32(v195, v272);
															v297 = bsl_r(v229, bsl_r(v272, v295, v294), v265);
															v276 = v297;
															break 'b70;
														} else {
															v276 = v265;
															break 'b70;
														}
													}
													v277 = bsl_r(v210, v276, v222);
													v233 = v277;
													break 'b51;
												} else {
													v233 = v222;
													break 'b51;
												}
											}
											'b67: {
												v234 = lda_u32(v195, v202);
												sta_u32(v195, v202, add_r(v234, splat(1u32 as u32)));
												v237 = add64(a0, splat64(184u64 as u64));
												v239 = lda_u32(add64(v237, splat64(44u64 as u64)), v202);
												v240 = clt_r(v233, v239);
												v241 = v240;
												v242 = bic_r(v202, v241);
												v244 = lda_u32(add64(v237, splat64(48u64 as u64)), v242);
												v247 = orr_r(v240, cge_r(v233, v244));
												v248 = and_r(v202, v247);
												v249 = bic_r(v202, v248);
												v250 = bic_r(v249, v183);
												v251 = any(&v250);
												if v251 {
													'b71: {
														v299 = lda_u32(v190, v250);
														v300 = ceq_r(v299, splat(0u32 as u32));
														v301 = v300;
														v302 = and_r(v250, v301);
														v303 = any(&v302);
														if v303 {
															v311 = lda_u32(add64(a0, splat64(336u64 as u64)), v302);
															v312 = i26a427403e572dc5(cx, fp.wrapping_add(1536), v302, a0, v237, v233, v311);
															v314 = bsl_r(v302, cne_r(v312, splat((0i64 as i32) as u32)), v300);
															v317 = v314;
															break 'b71;
														} else {
															v317 = v300;
															break 'b71;
														}
													}
													'b75: {
														v318 = v317;
														v319 = and_r(v250, v318);
														v320 = any(&v319);
														if v320 {
															v322 = lda_u32(v197, v319);
															sta_u32(v195, v319, v322);
															v324 = orr_r(v248, v319);
															v327 = v324;
															break 'b75;
														} else {
															v327 = v248;
															break 'b75;
														}
													}
													v328 = bic_r(v250, v327);
													v329 = bic_r(v328, v183);
													v330 = any(&v329);
													if v330 {
														'b80: {
															v333 = lda_u32(add64(a0, splat64(304u64 as u64)), v329);
															v334 = i26a427403e572dc5(cx, fp.wrapping_add(1536), v329, a0, v237, v233, v333);
															v335 = cne_r(v334, splat((0i64 as i32) as u32));
															v336 = v335;
															v337 = bic_r(v329, v336);
															v338 = any(&v337);
															if v338 {
																v341 = i5465471a0ca83a0e(cx, fp.wrapping_add(1536), v337, a0, v237, v233);
																v342 = bsl_r(v337, v341, v335);
																v345 = v342;
																break 'b80;
															} else {
																v345 = v335;
																break 'b80;
															}
														}
														'b85: {
															v346 = v345;
															v347 = and_r(v329, v346);
															v348 = any(&v347);
															if v348 {
																'b86: {
																	v351 = lda_u64(add64(v237, splat64(72u64 as u64)), v347);
																	v353 = ne64(v351, splat64(0u64 as u64));
																	v354 = and_r(v347, v353);
																	v355 = any(&v354);
																	if v355 {
																		{ let mut b = bits(&v354); if b != 0 { let a = l64(add64(v351, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b86;
																	} else {
																		break 'b86;
																	}
																}
																v367 = orr_r(v327, v347);
																v358 = v367;
																break 'b85;
															} else {
																v358 = v327;
																break 'b85;
															}
														}
														v359 = bic_r(v329, v358);
														v360 = bic_r(v359, v183);
														v361 = any(&v360);
														if v361 {
															'b93: {
																v370 = lda_u32(add64(a0, splat64(308u64 as u64)), v360);
																v372 = lda_u32(add64(a0, splat64(312u64 as u64)), v360);
																v373 = i8d2e60e6210b3c36(cx, fp.wrapping_add(1536), v360, a0, v370, v372, v237, v233);
																v374 = v373;
																v375 = and_r(v360, v374);
																v376 = any(&v375);
																if v376 {
																	'b94: {
																		v380 = lda_u64(add64(v237, splat64(72u64 as u64)), v375);
																		v382 = ne64(v380, splat64(0u64 as u64));
																		v383 = and_r(v375, v382);
																		v384 = any(&v383);
																		if v384 {
																			{ let mut b = bits(&v383); if b != 0 { let a = l64(add64(v380, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b94;
																		} else {
																			break 'b94;
																		}
																	}
																	v397 = bsl_r(v375, v233, v184);
																	v398 = orr_r(v183, v375);
																	(v387, v388) = (v398, v397);
																	break 'b93;
																} else {
																	(v387, v388) = (v183, v184);
																	break 'b93;
																}
															}
															v389 = bic_r(v360, v358);
															v390 = bic_r(v389, v387);
															v391 = any(&v390);
															if v391 {
																v401 = lda_u64(add64(v237, splat64(72u64 as u64)), v390);
																v403 = ne64(v401, splat64(0u64 as u64));
																v404 = and_r(v390, v403);
																v405 = any(&v404);
																if v405 {
																	{ let mut b = bits(&v404); if b != 0 { let a = l64(add64(v401, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																	(v306, v307) = (v387, v388);
																	break 'b67;
																} else {
																	(v306, v307) = (v387, v388);
																	break 'b67;
																}
															} else {
																(v306, v307) = (v387, v388);
																break 'b67;
															}
														} else {
															(v306, v307) = (v183, v184);
															break 'b67;
														}
													} else {
														(v306, v307) = (v183, v184);
														break 'b67;
													}
												} else {
													(v306, v307) = (v183, v184);
													break 'b67;
												}
											}
											v308 = bic_r(v202, v306);
											(v182, v183, v184) = (v308, v306, v307);
											continue 'l16;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v187 = bic_r(v53, v183);
								v188 = any(&v187);
								if v188 {
									v412 = add64(a0, splat64(316u64 as u64));
									v413 = lda_u32(v412, v187);
									v415 = ceq_r(v413, splat(4294967295u32 as u32));
									v416 = and_r(v187, v415);
									v417 = bsl_r(v416, splat(4294967295u32 as u32), v184);
									v418 = orr_r(v183, v416);
									v419 = bic_r(v187, v418);
									v420 = any(&v419);
									if v420 {
										'b52: {
											v423 = add64(a0, splat64(344u64 as u64));
											v424 = lda_u32(v423, v419);
											v426 = ceq_r(v424, splat(0u32 as u32));
											v427 = and_r(v419, v426);
											v428 = any(&v427);
											if v428 {
												sta_u32(v412, v427, splat(4294967295u32 as u32));
												v432 = bsl_r(v427, splat(4294967295u32 as u32), v417);
												v433 = orr_r(v418, v427);
												(v436, v437) = (v433, v432);
												break 'b52;
											} else {
												(v436, v437) = (v418, v417);
												break 'b52;
											}
										}
										v438 = bic_r(v419, v436);
										v439 = any(&v438);
										if v439 {
											v441 = lda_u32(v423, v438);
											sta_u32(v423, v438, sub_r(v441, splat(1u32 as u32)));
											v444 = lda_u32(v412, v438);
											i79177fd24f32caa6(cx, fp.wrapping_add(1536), v438, a0, v444);
											(v177, v178) = (v436, v437);
											break 'b17;
										} else {
											(v177, v178) = (v436, v437);
											break 'b17;
										}
									} else {
										(v177, v178) = (v418, v417);
										break 'b17;
									}
								} else {
									(v177, v178) = (v183, v184);
									break 'b17;
								}
							}
						} else {
							(v177, v178) = (v49, v50);
							break 'b17;
						}
					}
					v179 = bic_r(v43, v177);
					v180 = any(&v179);
					if v180 {
						(v43, v44, v45) = (v179, v177, v178);
						continue 'l3;
					} else {
						v41 = v178;
						break 'b4;
					}
				}
			}
		} else {
			v39 = i379b4f8e7de0e575(cx, fp.wrapping_add(0), v2, v32);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `text_unicode`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ad814f665bb8d9b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v91: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8_o(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 1]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 1]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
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
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = i62180a1f116824c3(cx, fp.wrapping_add(3584), v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v8);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i811f3fd88973f490(cx, fp.wrapping_add(3584), v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = lda_u32(v32, v129);
						v132 = and_r(v127, clt_r(v108, v130));
						v133 = v132;
						v134 = and_r(v121, v133);
						v135 = lda_u32(v32, v134);
						v138 = and_r(v132, cgt_r(sub_r(v135, v108), splat(1u32 as u32)));
						v139 = v138;
						v140 = and_r(v121, v139);
						v141 = lda_u64(a0, v140);
						v144 = lda_u8_o(add64(v141, cat_w(v108, R([vdupq_n_u32(0); 1]))), v140);
						v147 = and_r(v138, ceq_r(v144, splat((92i64 as i32) as u32)));
						v148 = v147;
						v149 = and_r(v121, v148);
						v150 = lda_u64(a0, v149);
						v154 = lda_u8_o(add64(v150, cat_w(add_r(v108, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), v149);
						v158 = and_r(v147, ceq_r(v154, splat((117i64 as i32) as u32)));
						v159 = and_r(v121, v158);
						v160 = any(&v159);
						if v160 {
							'b27: {
								v163 = lda_u64(a0, v159);
								v164 = add_r(v108, splat(2u32 as u32));
								v165 = lda_u32(v32, v159);
								v166 = i62180a1f116824c3(cx, fp.wrapping_add(3584), v159, v163, v164, v165, 4u32);
								v168 = ceq_r(v166, splat(4294967295u32 as u32));
								v169 = bic_r(v159, v168);
								v170 = any(&v169);
								if v170 {
									v178 = lda_u64(a0, v169);
									v179 = i811f3fd88973f490(cx, fp.wrapping_add(3584), v169, v178, v164, v166);
									v180 = bsl_r(v169, v179, splat(4294967295u32 as u32));
									v183 = v180;
									break 'b27;
								} else {
									v183 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v184 = cge_r(v183, splat(56320u32 as u32));
							v187 = and_r(v184, clt_r(v183, splat(57344u32 as u32)));
							v188 = and_r(v159, v187);
							v189 = any(&v188);
							if v189 {
								sta_u32(a1, v188, v166);
								v194 = add_r(splat(65536u32 as u32), R([{ let r = 0usize; vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))) }]));
								v197 = bsl_r(v188, add_r(v194, sub_r(v183, splat(56320u32 as u32))), v119);
								v198 = orr_r(v120, v188);
								(v173, v174) = (v198, v197);
								break 'b26;
							} else {
								(v173, v174) = (v120, v119);
								break 'b26;
							}
						} else {
							(v173, v174) = (v120, v119);
							break 'b26;
						}
					}
					v175 = bic_r(v121, v173);
					v176 = any(&v175);
					if v176 {
						v201 = clt_r(v114, splat(55296u32 as u32));
						v202 = cge_r(v114, splat(57344u32 as u32));
						v206 = orr_r(v201, and_r(v202, cle_r(v114, splat(1114111u32 as u32))));
						v207 = bic_r(v175, v206);
						v209 = bsl_r(v175, bsl_r(v207, splat(4294967295u32 as u32), v114), v174);
						v51 = v209;
						break 'b5;
					} else {
						v51 = v174;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = if82f60a4040899bf(cx, fp.wrapping_add(0), v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5adf1c4b97a4d534(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v68: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v120: R<1>;
	'b5: {
		v8 = k;
		v23 = R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))) }]);
		v24 = i3e40f285bdb5daf2(cx, fp.wrapping_add(3584), v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i6c8307ce4e80357b(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = i254147a8e8173894(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 2u32, R([{ let r = 0usize; vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]));
						v43 = i3e31df5fbb8a8c8a(cx, fp.wrapping_add(5632), v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<1, 2>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = ibefeb5bb0cc90dd5(cx, fp.wrapping_add(3584), v109, a0, a1, a2, 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v120 = add_r(v98, splat(1u32 as u32));
									(v97, v98, v99) = (v116, v120, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<1, 2>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `ch_pv_binds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ae91134acf4d8d5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v15: i64;
	let mut v17: i64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v44: R<1>;
	let mut v50: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v79: u32;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v15 = (((a2 as u64)) as *const i64).read_unaligned();
		v17 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v18 = cne_r(a3, splat(4294967294u32 as u32));
		v19 = v18;
		v20 = and_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i798813911137675c(cx, fp.wrapping_add(10752), v20, a0, a1, a2, a3);
			v25 = bsl_r(v20, ceq_r(v23, splat(4294967295u32 as u32)), v18);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v18;
			break 'b3;
		}
	}
	'b6: {
		v29 = v28;
		v30 = and_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = ib6a83dce26eeb4d4(cx, fp.wrapping_add(10752), v30, a0, a1, v15, v17, a3, a4);
			(v36, v37) = (v30, v33);
			break 'b6;
		} else {
			(v36, v37) = (v9, splat(if v12 { u32::MAX } else { 0 }));
			break 'b6;
		}
	}
	'b10: {
		v38 = bic_r(v2, v36);
		v39 = any(&v38);
		if v39 {
			v41 = ibcf55937dd263532(cx, fp.wrapping_add(10752), v38, a0, a1, a2, a3);
			(v46, v47, v48, v49) = (v38, 0u32, v37, v36);
			'l9: loop {
				'b15: {
					v50 = any(&v46);
					if v50 {
						v58 = clt_r(splat(v47 as u32), v41);
						v59 = and_r(v46, v58);
						v60 = any(&v59);
						if v60 {
							v63 = fla((fp as u64).wrapping_add(9984), 8);
							v64 = i378cb545533f5d83(cx, fp.wrapping_add(10752), v59, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a3, splat(v47 as u32), v63);
							v65 = ceq_r(v64, splat(1u32 as u32));
							v66 = v65;
							v67 = and_r(v59, v66);
							v68 = ld64n((fp as u64).wrapping_add(9984) as u64);
							v71 = and_r(v65, eq64(v68, a4));
							v72 = and_r(v59, v71);
							v73 = bsl_r(v72, splat(if true { u32::MAX } else { 0 }), v48);
							v74 = orr_r(v49, v72);
							v75 = bic_r(v59, v74);
							v76 = any(&v75);
							if v76 {
								v79 = v47.wrapping_add(1u32);
								(v46, v47, v48, v49) = (v75, v79, v73, v74);
								continue 'l9;
							} else {
								(v52, v53) = (v74, v73);
								break 'b15;
							}
						} else {
							(v52, v53) = (v49, v48);
							break 'b15;
						}
					} else {
						(v52, v53) = (v49, v48);
						break 'b15;
					}
				}
				v54 = bic_r(v38, v52);
				v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v53);
				v44 = v55;
				break 'b10;
			}
		} else {
			v44 = v37;
			break 'b10;
		}
	}
	return v44;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b2156cf2fa26ed3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v60: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v61: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(184u64 as u64));
			v19 = lda_u32(v18, v0);
			v21 = ceq_r(v19, splat(4294967295u32 as u32));
			v22 = and_r(v0, v21);
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = fla((fp as u64).wrapping_add(8192), 384);
					v31 = lda_u32(v18, v23);
					v32 = fla((fp as u64).wrapping_add(20480), 384);
					v33 = (l64(a0)[first(&v23) & 7] as u64);
					v35 = eq64(a0, splat64(v33 as u64));
					v36 = bic_r(v23, v35);
					v37 = any(&v36);
					if v37 {
						v40 = (words1(v31)[first(&v23) & 7] as u32);
						v41 = (fp as u64).wrapping_add(20480);
						v42 = (fp as u64).wrapping_add(65536);
						i5169fd7bdedc3cd5(cx, fp.wrapping_add(33792), v23, a0, v40, 0u32, a1, 1u32, a2, v41.wrapping_sub(v42));
						break 'b8;
					} else {
						v46 = (words1(v31)[first(&v23) & 7] as u32);
						v47 = (fp as u64).wrapping_add(20480);
						v48 = (fp as u64).wrapping_add(65536);
						i5141742507aeb56d(cx, fp.wrapping_add(33792), v23, v33, v46, 0u32, a1, 1u32, a2, v47.wrapping_sub(v48));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v23, 384);
				v53 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(33792), v23, v30);
				(v55, v56, v57) = (v23, v53, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v58 = any(&v55);
						if v58 {
							v64 = cne_r(v56, splat(4294967295u32 as u32));
							v65 = and_r(v55, v64);
							v66 = any(&v65);
							if v66 {
								'b17: {
									v69 = lda_u32(v18, v65);
									v70 = i2a8758219f01828e(cx, fp.wrapping_add(33792), v65, a0, v69, v56, splat(2u32 as u32));
									v71 = eq64(v70, a3);
									v72 = v71;
									v73 = and_r(v65, v72);
									v74 = any(&v73);
									if v74 {
										v77 = lda_u32(v18, v73);
										v78 = i2a8758219f01828e(cx, fp.wrapping_add(33792), v73, a0, v77, v56, splat(3u32 as u32));
										v80 = bsl_r(v73, eq64(v78, a4), v71);
										v83 = v80;
										break 'b17;
									} else {
										v83 = v71;
										break 'b17;
									}
								}
								v84 = v83;
								v85 = and_r(v65, v84);
								v87 = bsl_r(v85, add_r(v57, splat(1u32 as u32)), v57);
								v88 = bic_r(v65, v22);
								v89 = any(&v88);
								if v89 {
									v91 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(33792), v88, v30);
									(v55, v56, v57) = (v88, v91, v87);
									continue 'l9;
								} else {
									v60 = v87;
									break 'b14;
								}
							} else {
								v60 = v57;
								break 'b14;
							}
						} else {
							v60 = v57;
							break 'b14;
						}
					}
					v61 = bsl_r(v23, v60, splat(0u32 as u32));
					v28 = v61;
					break 'b5;
				}
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i3e03084596fe6114(cx, fp.wrapping_add(0), v0, v12, a1, a2, a3, a4);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `runs_net_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b64bcb3e21158fa(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let mut b = bits(&v1); let mut o = [0; 8]; if b != 0 { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i0e330a0ea2bcae40(cx, fp.wrapping_add(0), v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}


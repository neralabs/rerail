//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd3defe6ce7daa5e(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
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
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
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
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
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
				v43 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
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
					i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				} else {
					ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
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
			v101 = fla(cx.fp as u64 + 25164, 104);
			v102 = ld_u32(((cx.fp as u64 + 25164)) as *const u8, iota(0), 104);
			v103 = mul_r(splat(2u32 as u32), v102);
			v104 = fla(cx.fp as u64 + 25180, 104);
			v105 = ld_u32(((cx.fp as u64 + 25180)) as *const u8, iota(0), 104);
			v107 = bsl_r(v100, mul_r(v103, v105), splat(0u32 as u32));
			v29 = v107;
			break 'b5;
		} else {
			v27 = idd57e4c22aea2fa7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd57392b283eeafe(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ld_u32(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd611e0c8def50e8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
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
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i554e3708c0005b58(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i350009a89bccb692(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ib451894ddfd5014e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd80f968e08dc288(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(8u64 as u64));
			v18 = lda_u64(v17, v0);
			v19 = add64(a0, splat64(32u64 as u64));
			v20 = lda_u64(v17, v0);
			v21 = if3649891c73247cb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v18, v19, v20, a1);
			(v27, v28, v29, v30, v31) = (v0, v21, splat(v7 as u32), splat(v7 as u32), v4);
			'l3: loop {
				'b9: {
					v32 = any(&v27);
					if v32 {
						v40 = cne_r(v28, splat(4294967295u32 as u32));
						v41 = and_r(v27, v40);
						v42 = any(&v41);
						if v42 {
							v45 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v41, a0, v28);
							v49 = bsl_r(v41, R(core::array::from_fn(|r| vshlq_u32(and_r(v45, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v29);
							v51 = ceq_r(v49, splat(a2 as u32));
							v52 = and_r(v41, v51);
							v53 = bsl_r(v52, v28, v30);
							v54 = orr_r(v31, v52);
							v55 = bic_r(v41, v54);
							v56 = any(&v55);
							if v56 {
								v59 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v55, a0, a1, v28);
								v60 = bsl_r(v55, v59, v28);
								(v27, v28, v29, v30, v31) = (v55, v60, v49, v53, v54);
								continue 'l3;
							} else {
								(v34, v35) = (v54, v53);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v0, v34);
				v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
				v25 = v37;
				break 'b4;
			}
		} else {
			v23 = i501e8cab84a03f87(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `enc_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdb2fd9dcbb280e3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v54: u32;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v191: R<2>;
	let mut v193: u64;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v70: bool;
	let mut v225: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v78: R<1>;
	let mut v90: bool;
	let mut v233: R<1>;
	let mut v245: bool;
	let mut v85: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v240: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v107: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v253: R<1>;
	let mut v265: bool;
	let mut v114: R<1>;
	let mut v121: bool;
	let mut v260: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v275: R<1>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v282: R<1>;
	let mut v287: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v288: R<1>;
	let mut v292: R<1>;
	let mut v296: R<1>;
	let mut v152: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v182: R<1>;
	let mut v301: u32;
	let mut v330: bool;
	let mut v171: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v304: R<2>;
	let mut v306: u64;
	let mut v307: R<2>;
	let mut v311: u8;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v178: R<1>;
	let mut v320: u32;
	let mut v350: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v332: R<1>;
	let mut v340: R<1>;
	let mut v360: R<1>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v31 > 1u32)) {
			v36 = v31;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b8: {
		v38 = (((v29.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v38 == 2u32)) {
			'b9: {
				v43 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v43 > 1u32)) {
					v54 = v43;
					break 'b9;
				} else {
					v54 = 1u32;
					break 'b9;
				}
			}
			v55 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, 16u32, 4u32);
			v56 = 24u32.wrapping_mul(v36);
			v57 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, v56, 4u32);
			v58 = ceq_r(v55, splat(4294967295u32 as u32));
			v61 = orr_r(v58, ceq_r(v57, splat(4294967295u32 as u32)));
			v62 = and_r(v3, v61);
			v63 = bic_r(v3, v62);
			v64 = any(&v63);
			if v64 {
				(v68, v69) = (v63, splat(0u32 as u32));
				'l17: loop {
					'b25: {
						v70 = any(&v68);
						if v70 {
							v73 = clt_r(v69, splat(16u32 as u32));
							v74 = and_r(v68, v73);
							v75 = any(&v74);
							if v75 {
								v78 = add_r(v55, v69);
								{ let i = words1(v78); stj_u32(v74, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v75 {
									v85 = bsl_r(v74, add_r(v69, splat(4u32 as u32)), v69);
									(v68, v69) = (v74, v85);
									continue 'l17;
								} else {
									(v88, v89) = (v63, splat(0u32 as u32));
									break 'b25;
								}
							} else {
								(v88, v89) = (v63, splat(0u32 as u32));
								break 'b25;
							}
						} else {
							(v88, v89) = (v63, splat(0u32 as u32));
							break 'b25;
						}
					}
					'l25: loop {
						'b39: {
							v90 = any(&v88);
							if v90 {
								v102 = clt_r(v89, splat(v56 as u32));
								v103 = and_r(v88, v102);
								v104 = any(&v103);
								if v104 {
									v107 = add_r(v57, v89);
									{ let i = words1(v107); stj_u32(v103, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v104 {
										v114 = bsl_r(v103, add_r(v89, splat(4u32 as u32)), v89);
										(v88, v89) = (v103, v114);
										continue 'l25;
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							} else {
								break 'b39;
							}
						}
						v92 = add_r(v55, splat(0u32 as u32));
						{ let i = words1(v92); stj_u32(v63, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v96 = add_r(v55, splat(4u32 as u32));
						{ let i = words1(v96); stj_u32(v63, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v117, v118, v119, v120) = (v63, splat(0u32 as u32), splat(4294967295u32 as u32), v62);
						'l45: loop {
							'b57: {
								v121 = any(&v117);
								if v121 {
									v129 = clt_r(v118, splat(v31 as u32));
									v130 = and_r(v117, v129);
									v131 = any(&v130);
									if v131 {
										'b68: {
											v135 = add_r(v57, mul_r(v118, splat(24u32 as u32)));
											v136 = 64u32.wrapping_mul(v54);
											v137 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v130, a3, 1u32, v136, 8u32);
											v139 = ceq_r(v137, splat(4294967295u32 as u32));
											v140 = and_r(v130, v139);
											v141 = bsl_r(v140, splat(4294967295u32 as u32), v119);
											v142 = orr_r(v120, v140);
											v143 = bic_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												(v150, v151) = (v143, splat(0u32 as u32));
												'l67: loop {
													'b80: {
														v152 = any(&v150);
														if v152 {
															v166 = clt_r(v151, splat(v136 as u32));
															v167 = and_r(v150, v166);
															v168 = any(&v167);
															if v168 {
																v171 = add_r(v137, v151);
																{ let i = words1(v171); stj_u32(v167, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v168 {
																	v178 = bsl_r(v167, add_r(v151, splat(4u32 as u32)), v151);
																	(v150, v151) = (v167, v178);
																	continue 'l67;
																} else {
																	break 'b80;
																}
															} else {
																break 'b80;
															}
														} else {
															break 'b80;
														}
													}
													v154 = add_r(v135, splat(0u32 as u32));
													{ let i = words1(v154); stj_u32(v143, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v158 = add_r(v135, splat(8u32 as u32));
													{ let i = words1(v158); stj_u32(v143, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a1, add_r(v135, splat(16u32 as u32)), v137, v43, 8u32);
													break 'b68;
												}
											} else {
												break 'b68;
											}
										}
										if v144 {
											v182 = bsl_r(v143, add_r(v118, splat(1u32 as u32)), v118);
											(v117, v118, v119, v120) = (v143, v182, v141, v142);
											continue 'l45;
										} else {
											(v123, v124) = (v142, v141);
											break 'b57;
										}
									} else {
										(v123, v124) = (v120, v119);
										break 'b57;
									}
								} else {
									(v123, v124) = (v120, v119);
									break 'b57;
								}
							}
							v125 = bic_r(v63, v123);
							v126 = any(&v125);
							if v126 {
								ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v125, a1, add_r(v55, splat(8u32 as u32)), v57, v31, 4u32);
								v187 = bsl_r(v125, v55, v124);
								v188 = orr_r(v123, v125);
								(v47, v48, v49) = (v8, v187, v188);
								break 'b8;
							} else {
								(v47, v48, v49) = (v125, v124, v123);
								break 'b8;
							}
						}
					}
				}
			} else {
				(v47, v48, v49) = (v63, splat(4294967295u32 as u32), v62);
				break 'b8;
			}
		} else {
			(v47, v48, v49) = (v3, splat(v11 as u32), v8);
			break 'b8;
		}
	}
	'b16: {
		v50 = any(&v47);
		if v50 {
			v191 = fla(cx.fp as u64 + 8192, 216);
			i694b21298f970716(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a0);
			v193 = (cx.fp as u64 + 32768);
			cpy(at((cx.fp as u64 + 8192), iota(0), 216), [(v193 as u64); 8], &v47, 216);
			v196 = ld_u32(((cx.fp as u64 + 8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v198 = cgt_r(v196, splat(1u32 as u32));
			v199 = bic_r(v47, v198);
			v200 = bsl_r(v199, splat(1u32 as u32), v196);
			v201 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 112u32, 8u32);
			v202 = 136u32.wrapping_mul(v36);
			v203 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v202, 8u32);
			v204 = mul_r(splat(200u32 as u32), v200);
			v205 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v204, 8u32);
			v206 = ceq_r(v201, splat(4294967295u32 as u32));
			v208 = orr_r(v206, ceq_r(v203, splat(4294967295u32 as u32)));
			v211 = orr_r(v208, ceq_r(v205, splat(4294967295u32 as u32)));
			v212 = and_r(v47, v211);
			v213 = bsl_r(v212, splat(4294967295u32 as u32), v48);
			v214 = orr_r(v49, v212);
			v215 = bic_r(v47, v214);
			v216 = any(&v215);
			if v216 {
				(v223, v224) = (v215, splat(0u32 as u32));
				'l18: loop {
					'b28: {
						v225 = any(&v223);
						if v225 {
							v228 = clt_r(v224, splat(112u32 as u32));
							v229 = and_r(v223, v228);
							v230 = any(&v229);
							if v230 {
								v233 = add_r(v201, v224);
								{ let i = words1(v233); stj_u32(v229, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v230 {
									v240 = bsl_r(v229, add_r(v224, splat(4u32 as u32)), v224);
									(v223, v224) = (v229, v240);
									continue 'l18;
								} else {
									(v243, v244) = (v215, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v243, v244) = (v215, splat(0u32 as u32));
								break 'b28;
							}
						} else {
							(v243, v244) = (v215, splat(0u32 as u32));
							break 'b28;
						}
					}
					'l28: loop {
						'b42: {
							v245 = any(&v243);
							if v245 {
								v248 = clt_r(v244, splat(v202 as u32));
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									v253 = add_r(v203, v244);
									{ let i = words1(v253); stj_u32(v249, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v250 {
										v260 = bsl_r(v249, add_r(v244, splat(4u32 as u32)), v244);
										(v243, v244) = (v249, v260);
										continue 'l28;
									} else {
										(v263, v264) = (v215, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v263, v264) = (v215, splat(0u32 as u32));
									break 'b42;
								}
							} else {
								(v263, v264) = (v215, splat(0u32 as u32));
								break 'b42;
							}
						}
						'l42: loop {
							'b54: {
								v265 = any(&v263);
								if v265 {
									v270 = clt_r(v264, v204);
									v271 = and_r(v263, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v205, v264);
										{ let i = words1(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v264, splat(4u32 as u32)), v264);
											(v263, v264) = (v271, v282);
											continue 'l42;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
							'b66: {
								if ((v31 < 8u32)) {
									v287 = v31;
									break 'b66;
								} else {
									v287 = 8u32;
									break 'b66;
								}
							}
							'b77: {
								v288 = add_r(v201, splat(0u32 as u32));
								{ let i = words1(v288); stj_u32(v215, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v292 = add_r(v201, splat(4u32 as u32));
								{ let i = words1(v292); stj_u32(v215, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v296 = add_r(v201, splat(8u32 as u32));
								{ let i = words1(v296); stj_u32(v215, splat(v287 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v216 {
									if ((0u32 < v287)) {
										v301 = 0u32;
										'l81: loop {
											v304 = add64(add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
											v306 = (2u32.wrapping_mul(v301) as u64);
											v307 = add64(v304, splat64(v306 as u64));
											v311 = (((v29.wrapping_add(((48u32.wrapping_add(v301) as u64))) as u64)) as *const u8).read_unaligned();
											{ let i = words1(v201); stj_u16(v215, splat(((v311 as u16)) as u32), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v306 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v216 {
												v320 = v301.wrapping_add(1u32);
												if v216 {
													if ((v320 < v287)) {
														v301 = v320;
														continue 'l81;
													} else {
														(v328, v329) = (v215, splat(0u32 as u32));
														break 'b77;
													}
												} else {
													(v328, v329) = (v215, splat(0u32 as u32));
													break 'b77;
												}
											} else {
												(v328, v329) = (v215, splat(0u32 as u32));
												break 'b77;
											}
										}
									} else {
										(v328, v329) = (v215, splat(0u32 as u32));
										break 'b77;
									}
								} else {
									(v328, v329) = (v215, splat(0u32 as u32));
									break 'b77;
								}
							}
							'l77: loop {
								'b90: {
									v330 = any(&v328);
									if v330 {
										v343 = clt_r(v329, v196);
										v344 = and_r(v328, v343);
										v345 = any(&v344);
										if v345 {
											v350 = add_r(add_r(v205, mul_r(v329, splat(200u32 as u32))), splat(0u32 as u32));
											v352 = add64(splat64(a1 as u64), cat_w(v350, R([vdupq_n_u32(0); 1])));
											v353 = ic13463d04c5ad273(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v344, v29, v329);
											{ let i = words1(v350); stj_u32(v344, v353, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v355 = bic_r(v344, v214);
											v356 = any(&v355);
											if v356 {
												v360 = bsl_r(v355, add_r(v329, splat(1u32 as u32)), v329);
												(v328, v329) = (v355, v360);
												continue 'l77;
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									} else {
										break 'b90;
									}
								}
								v332 = add_r(v201, splat(12u32 as u32));
								{ let i = words1(v332); stj_u32(v215, v196, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(32u32 as u32)), v203, v31, 8u32);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(40u32 as u32)), v205, v196, 8u32);
								v340 = bsl_r(v215, v201, v213);
								v219 = v340;
								break 'b16;
							}
						}
					}
				}
			} else {
				v219 = v213;
				break 'b16;
			}
		} else {
			v219 = v48;
			break 'b16;
		}
	}
	return v219;
}

/// `merge_rowsout_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdda9678f52296b0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: u64;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v213: u64;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v224: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: u64;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v265: R<2>;
	let mut v269: u64;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v291: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v294: R<2>;
	let mut v295: u64;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: u64;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v308: R<2>;
	let mut v312: u64;
	v6 = k;
	v49 = (l64(a3)[first(&v6)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 105984);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v6, v63);
		v65 = bic_r(v6, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(8u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v129 = fla(cx.fp as u64 + 19968, 208);
					v130 = fla(cx.fp as u64 + 26624, 208);
					v131 = (l64(v78)[first(&v126)] as u64);
					v132 = (l64(v84)[first(&v126)] as u64);
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v131, v132, false);
					v134 = fla(cx.fp as u64 + 108544, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 108544), &v126, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v126, 208);
					v137 = fla(cx.fp as u64 + 33280, 64);
					v138 = add64(v78, splat64(4u64 as u64));
					v139 = lda_u32(v138, v126);
					v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v139);
					v141 = fla(cx.fp as u64 + 20172, 208);
					v142 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v143 = fla(cx.fp as u64 + 35328, 64);
					v144 = (l64(v140)[first(&v126)] as u64);
					v146 = eq64(v140, splat64(v144 as u64));
					v147 = bic_r(v126, v146);
					v148 = any(&v147);
					if v148 {
						i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v140, v142);
						v152 = fla(cx.fp as u64 + 92160, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 92160), &v126, 64);
						break 'b12;
					} else {
						i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v144, v142);
						v156 = fla(cx.fp as u64 + 92160, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 92160), &v126, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v126, 64);
					v160 = lda_u32(v138, v126);
					v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v160);
					v162 = fla(cx.fp as u64 + 37632, 104);
					v164 = lda_u32(add64(v78, splat64(8u64 as u64)), v126);
					v165 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v164);
					v166 = fla(cx.fp as u64 + 89088, 64);
					cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v126, 64);
					v168 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
					v170 = lda_u32(add64(v168, splat64(4u64 as u64)), v126);
					v171 = fla(cx.fp as u64 + 40960, 104);
					v172 = (l64(v165)[first(&v126)] as u64);
					v174 = eq64(v165, splat64(v172 as u64));
					v175 = bic_r(v126, v174);
					v176 = (l64(v129)[first(&v126)] as u64);
					v178 = eq64(v129, splat64(v176 as u64));
					v179 = bic_r(v126, v178);
					v180 = orr_r(v175, v179);
					v181 = any(&v180);
					if v181 {
						i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v165, v129, v170);
						v184 = fla(cx.fp as u64 + 114688, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 114688), &v126, 104);
						break 'b15;
					} else {
						ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v172, v176, v170);
						v188 = fla(cx.fp as u64 + 114688, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 114688), &v126, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v126, 104);
					cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v126, 64);
					v193 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
					v195 = lda_u32(add64(v193, splat64(0u64 as u64)), v126);
					v197 = clt_r(v97, v195);
					v198 = and_r(v126, v197);
					v199 = any(&v198);
					if v199 {
						i68ed24292b0e5774(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v198, v129, v137, v97);
						i5a7b4b4612845392(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v198, v129, v137, v97);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v205 = fla(cx.fp as u64 + 44288, 216);
					v206 = any(&v179);
					if v206 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v129);
						v209 = fla(cx.fp as u64 + 104448, 216);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 104448), &v126, 216);
						break 'b21;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v176);
						v213 = (cx.fp as u64 + 104448);
						cpy(at((cx.fp as u64 + 44288), iota(0), 216), [(v213 as u64); 8], &v126, 216);
						break 'b21;
					}
				}
				'b24: {
					v216 = ld_u32(((cx.fp as u64 + 44288)) as *const u8, iota(0), 216);
					v217 = fla(cx.fp as u64 + 51200, 216);
					if v206 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v129);
						v220 = fla(cx.fp as u64 + 104448, 216);
						cpyb((cx.fp as u64 + 51200), (cx.fp as u64 + 104448), &v126, 216);
						break 'b24;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v176);
						v224 = (cx.fp as u64 + 104448);
						cpy(at((cx.fp as u64 + 51200), iota(0), 216), [(v224 as u64); 8], &v126, 216);
						break 'b24;
					}
				}
				'b29: {
					v228 = ld_u32(((cx.fp as u64 + 51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v229 = add_r(v216, v228);
					cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v126, 64);
					v231 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
					v233 = lda_u32(add64(v231, splat64(4u64 as u64)), v126);
					v236 = clt_r(v97, mul_r(v229, v233));
					v237 = and_r(v126, v236);
					v238 = any(&v237);
					if v238 {
						'b30: {
							v240 = fla(cx.fp as u64 + 58112, 472);
							v241 = (l64(v129)[first(&v237)] as u64);
							v243 = eq64(v129, splat64(v241 as u64));
							v244 = bic_r(v237, v243);
							v245 = (l64(v161)[first(&v237)] as u64);
							v247 = eq64(v161, splat64(v245 as u64));
							v248 = bic_r(v237, v247);
							v249 = orr_r(v244, v248);
							v250 = any(&v249);
							if v250 {
								ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v129, v161);
								v265 = fla(cx.fp as u64 + 125952, 472);
								cpyb((cx.fp as u64 + 58112), (cx.fp as u64 + 125952), &v237, 472);
								break 'b30;
							} else {
								i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v241, v245);
								v269 = (cx.fp as u64 + 125952);
								cpy(at((cx.fp as u64 + 58112), iota(0), 472), [(v269 as u64); 8], &v237, 472);
								break 'b30;
							}
						}
						i91afc7d7d5947380(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v161, v162, v240, v97);
						break 'b29;
					} else {
						break 'b29;
					}
				}
				v253 = fla(cx.fp as u64 + 20152, 208);
				v254 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
				v255 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v254);
				cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v126, 64);
				v257 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v259 = lda_u32(add64(v257, splat64(4u64 as u64)), v126);
				v262 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v259, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v274, v275) = (v126, splat(1u32 as u32));
				'l31: loop {
					'b36: {
						v276 = any(&v274);
						if v276 {
							v285 = clt_r(v275, v262);
							v286 = and_r(v274, v285);
							v287 = any(&v286);
							if v287 {
								v291 = bsl_r(v286, mul_r(v275, splat(2u32 as u32)), v275);
								(v274, v275) = (v286, v291);
								continue 'l31;
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v280 = clt_r(v97, mul_r(v255, v275));
					v281 = and_r(v126, v280);
					v282 = any(&v281);
					if v282 {
						'b41: {
							v294 = fla(cx.fp as u64 + 73216, 472);
							v295 = (l64(v129)[first(&v281)] as u64);
							v297 = eq64(v129, splat64(v295 as u64));
							v298 = bic_r(v281, v297);
							v299 = (l64(v161)[first(&v281)] as u64);
							v301 = eq64(v161, splat64(v299 as u64));
							v302 = bic_r(v281, v301);
							v303 = orr_r(v298, v302);
							v304 = any(&v303);
							if v304 {
								ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v129, v161);
								v308 = fla(cx.fp as u64 + 125952, 472);
								cpyb((cx.fp as u64 + 73216), (cx.fp as u64 + 125952), &v281, 472);
								break 'b41;
							} else {
								i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v295, v299);
								v312 = (cx.fp as u64 + 125952);
								cpy(at((cx.fp as u64 + 73216), iota(0), 472), [(v312 as u64); 8], &v281, 472);
								break 'b41;
							}
						}
						i73ada1ac712e10e4(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v129, v161, v294, v97);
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
		i3ef188af7cb0cdc6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_digests_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdfb8aeec928de1f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	'b3: {
		v3 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v19);
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v20, v22);
			v34 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v38);
		v40 = fla(cx.fp as u64 + 25600, 64);
		cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v3, 64);
		v42 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v3);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v47, 64);
			v51 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
			v57 = bsl_r(v47, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v53, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), splat(0u32 as u32));
			v60 = v57;
			break 'b6;
		} else {
			v60 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v60;
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice7e62389eb2b8cb(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `consolidate_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice821dce7433f670(cx: Cx) {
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
	icf392679e245ddc0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_crows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icecd4b974ad6b926(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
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

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf392679e245ddc0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i7a14fb2629761b9d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf784aa5dda0eb28(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v41: u32;
	'b3: {
		v4 = k;
		v12 = (l64(a0)[first(&v4)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v4, v14);
		v16 = (l64(a3)[first(&v4)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v24 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v25 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(v24 as u32));
			v26 = (((a2 as u64)) as *const u64).read_unaligned();
			v28 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, splat(((v26 as u32)) as u32));
			v30 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v31 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(v30 as u32));
			v33 = lda_u64(add64(v28, splat64(328u64 as u64)), v4);
			v39 = lda_u32(add64(v25, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), (lo::<1, 2>(v33)))), R([vdupq_n_u32(0); 1]))), v4);
			v43 = v39;
			break 'b3;
		} else {
			v41 = if90b96f63ff7f142(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v12, a1, a2, v16, a4, a5);
			v43 = splat(v41 as u32);
			break 'b3;
		}
	}
	return v43;
}

/// `order_open_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf7e688d6a5a7392(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 7424, 144);
	v8 = fla(cx.fp as u64 + 12032, 144);
	ib0d37af9cd1aa4eb(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v10 = fla(cx.fp as u64 + 31744, 144);
	cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v0, 144);
	cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 12032), &v0, 144);
	v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v15 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v14);
	v16 = fla(cx.fp as u64 + 7560, 144);
	v17 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v18 = v17;
	v19 = bic_r(v0, v18);
	return bsl_r(v19, splat(1u32 as u32), splat(0u32 as u32));
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfb0fa75585f581a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v7 = fla(cx.fp as u64 + 6912, 352);
		v8 = fla(cx.fp as u64 + 18176, 352);
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			iaee38f141c0a8ef0(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
			v16 = fla(cx.fp as u64 + 58368, 352);
			cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v0, 352);
			break 'b3;
		} else {
			i09b12fcc914a4d7b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, v9, a1);
			v20 = fla(cx.fp as u64 + 58368, 352);
			cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v0, 352);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v0, 352);
	v24 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v26 = fla(cx.fp as u64 + 7088, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 7208, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 7192, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 7200, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v0, 352);
	return ;
}

/// `intern_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfbe66c6658690c8(cx: Cx) {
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
	i2cf0beb36e075fb6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `bi_kept`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfd90cba3497794e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	'b3: {
		v0 = k;
		v5 = (((a1 as u64)) as *const u32).read_unaligned();
		v7 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v8 = i274e302d21843019(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, v5, a2);
		v9 = v8;
		v10 = and_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i274e302d21843019(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v10, a0, v7, a2);
			v14 = bsl_r(v10, v13, v8);
			v17 = v14;
			break 'b3;
		} else {
			v17 = v8;
			break 'b3;
		}
	}
	return v17;
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfed05923b676919(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u64, a5: u32) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 352);
	v8 = (cx.fp as u64 + 18176);
	i94c6d4f9acf8f49a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
	v10 = (cx.fp as u64 + 58368);
	{ let f = [(v10 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v8 as u64) as *mut u8, 352); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 352), [(v8 as u64); 8], &v0, 352);
	v13 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a5 as u32), |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v0, 352);
	return ;
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icff9dfde47948717(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v101: u64;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v112: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, false);
					v34 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v4, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v14, a1, a2, false);
					v38 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v4, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v4, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v4)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v4, v51);
				v53 = any(&v52);
				if v53 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v45, v47);
					v56 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v49, v47);
					v60 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v4, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 39424, 64);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v4, 64);
			v68 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v4);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v4, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					v76 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v73, 64);
					v78 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v80 = lda_u32(add64(v78, splat64(0u64 as u64)), v73);
					v82 = lda_u32(add64(v76, splat64(24u64 as u64)), v73);
					v84 = clt_r(v82, v80);
					v85 = bic_r(v73, v84);
					v86 = bsl_r(v85, splat(0u32 as u32), v80);
					v87 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v88 = fla(cx.fp as u64 + 25088, 216);
					v89 = (l64(v25)[first(&v73)] as u64);
					v91 = eq64(v25, splat64(v89 as u64));
					v92 = bic_r(v73, v91);
					v93 = any(&v92);
					if v93 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v97 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v73, 216);
						break 'b14;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v101 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v101 as u64); 8], &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v104 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v105 = fla(cx.fp as u64 + 32000, 216);
					if v93 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v108 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v73, 216);
						break 'b17;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v112 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v112 as u64); 8], &v73, 216);
						break 'b17;
					}
				}
				v116 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v117 = add_r(v104, v116);
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v73, 64);
				v119 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v121 = lda_u32(add64(v119, splat64(4u64 as u64)), v73);
				v122 = mul_r(v117, v121);
				v124 = lda_u32(add64(v87, splat64(32u64 as u64)), v73);
				v126 = clt_r(v124, v122);
				v127 = bic_r(v73, v126);
				v130 = bsl_r(v73, add_r(v86, bsl_r(v127, splat(0u32 as u32), v122)), splat(0u32 as u32));
				v31 = v130;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i87d7a0445280c354(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `delta_begin_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id003b536ab6149f8(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v23: R<1>;
	let mut v38: u32;
	let mut v40: u32;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: bool;
	let mut v79: u64;
	let mut v85: u8;
	let mut v90: u64;
	let mut v95: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v112: u64;
	let mut v115: u64;
	let mut v113: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: bool;
	let mut v146: bool;
	let mut v149: bool;
	let mut v153: u64;
	let mut v157: u64;
	let mut v167: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v141: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v209: u32;
	let mut v205: u64;
	v23 = k;
	v38 = i482841f689e32da5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, a1);
	v40 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v38);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v50 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v52, v53) = (0u32, v50);
	'l1: loop {
		'b4: {
			v57 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v52)) as u64)));
			v58 = (v52 < v40);
			if v58 {
				v79 = v53;
				break 'b4;
			} else {
				v79 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v57 as u64)) as *mut u64).write_unaligned(v79);
			if v58 {
				'b10: {
					v85 = (((a0.wrapping_add(((376u32.wrapping_add(v52) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v85 as u32)) == 1u32)) {
						v95 = 8u32;
						break 'b10;
					} else {
						v95 = 4u32;
						break 'b10;
					}
				}
				v96 = (v95 as u64);
				v102 = v53.wrapping_add(v96.wrapping_mul(((v38 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v90 = v102;
				break 'b9;
			} else {
				v90 = v53;
				break 'b9;
			}
		}
		'b15: {
			v91 = any(&v23);
			if v91 {
				v104 = v52.wrapping_add(1u32);
				if v91 {
					if ((v104 < 16u32)) {
						(v52, v53) = (v104, v90);
						continue 'l1;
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
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v90);
			v62 = (v38 as u64);
			v63 = 4u64.wrapping_mul(v62);
			v67 = v90.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v67);
			v73 = v67.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v74 = 2u64.wrapping_mul(v62);
			if ((16u64 < v74)) {
				v112 = 16u64;
				'l20: loop {
					v113 = v112.wrapping_mul(2u64);
					if v91 {
						if ((v113 < v74)) {
							v112 = v113;
							continue 'l20;
						} else {
							v115 = v113;
							break 'b21;
						}
					} else {
						v115 = v113;
						break 'b21;
					}
				}
			} else {
				v115 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v73);
		v118 = 4u64.wrapping_mul(v115);
		v122 = v73.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v122);
		v128 = v122.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v137, v138) = (0u32, v128);
		'l24: loop {
			'b29: {
				v139 = (v137 < v40);
				if v139 {
					v146 = i1e1d6904d7f2777f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, v137);
					v149 = v146;
					break 'b29;
				} else {
					v149 = v139;
					break 'b29;
				}
			}
			'b32: {
				v153 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v137)) as u64)));
				if v149 {
					v157 = v138;
					break 'b32;
				} else {
					v157 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v153 as u64)) as *mut u64).write_unaligned(v157);
				if v149 {
					v167 = v138.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v170 = v167;
					break 'b35;
				} else {
					v170 = v138;
					break 'b35;
				}
			}
			'b40: {
				if v91 {
					v172 = v137.wrapping_add(1u32);
					if v91 {
						if ((v172 < 16u32)) {
							(v137, v138) = (v172, v170);
							continue 'l24;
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
			v141 = a0.wrapping_add(632u64);
			(((v141 as u64)) as *mut u32).write_unaligned(((v115.wrapping_sub(1u64) as u32)));
			v180 = 0u32;
			'l43: loop {
				'b48: {
					v182 = 776u32.wrapping_add(16u32.wrapping_mul(v180));
					(((a0.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v182.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v91 {
						v209 = v180.wrapping_add(1u32);
						if v91 {
							if ((v209 < 16u32)) {
								v180 = v209;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = a0.wrapping_add(320u64);
				(((v205 as u64)) as *mut u64).write_unaligned(v170.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id012129b556a3d4e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
		sta_u32(v40, v23, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `intern_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id021f01e7e19a37b(cx: Cx) {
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
	i3d0cfc22c3c47e5e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0a0979a90ef3934(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = i76b3a5fab0d84d22(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i750166aa705ecc8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0b0dbc7c272f264(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = idd57e4c22aea2fa7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encwords_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0f4113250e07b67(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v188: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 75776, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v95, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v95, 64);
					break 'b13;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v95, 64);
				v135 = (((v114 as u64)) as *const u32).read_unaligned();
				v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v135);
				v137 = fla(cx.fp as u64 + 37632, 104);
				v139 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v139);
				v141 = fla(cx.fp as u64 + 56320, 64);
				cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v95, 64);
				v143 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v95);
				v146 = fla(cx.fp as u64 + 40960, 104);
				v148 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v149 = bic_r(v95, v148);
				v150 = (l64(v107)[first(&v95)] as u64);
				v152 = eq64(v107, splat64(v150 as u64));
				v153 = bic_r(v95, v152);
				v154 = orr_r(v149, v153);
				v155 = any(&v154);
				if v155 {
					i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v140 as u64), v107, v145);
					v158 = fla(cx.fp as u64 + 81920, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v95, 104);
					break 'b16;
				} else {
					ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v150, v145);
					v162 = fla(cx.fp as u64 + 81920, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v95, 104);
				v166 = fla(cx.fp as u64 + 44288, 352);
				v167 = (l64(v113)[first(&v95)] as u64);
				v169 = eq64(v113, splat64(v167 as u64));
				v170 = bic_r(v95, v169);
				v171 = orr_r(v153, v170);
				v173 = splat(if ((v136 == v136)) { u32::MAX } else { 0 });
				v174 = bic_r(v95, v173);
				v175 = orr_r(v171, v174);
				v176 = (l64(v137)[first(&v95)] as u64);
				v178 = eq64(v137, splat64(v176 as u64));
				v179 = bic_r(v95, v178);
				v180 = orr_r(v175, v179);
				v181 = any(&v180);
				if v181 {
					i523f9eb2a3a03fbe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v136 as u64), v137);
					v184 = fla(cx.fp as u64 + 87552, 352);
					cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v95, 352);
					break 'b19;
				} else {
					i199bf6cc4f5f1dfc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v150, v167, v136, v176);
					v188 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v188 as u64); 8], &v95, 352);
					break 'b19;
				}
			}
			i78dadcbf0aeecbdf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v166, splat64(v136 as u64), v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `drop_parts_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id11fddc773260317(cx: Cx) {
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
	iefd5c3f2215ee702(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1327af68140e535(cx: Cx) {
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
	ib901728fb39e4d96(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_probe_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1609ae82605e29a(cx: Cx) {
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
	i3cc68ecc43859449(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1637f3e7969ee5e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ia4f8468d15c39fe5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}


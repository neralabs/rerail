//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bb2e20c366a9767(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v96: u64;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: u64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	'b5: {
		v2 = k;
		v17 = (l64(a0)[first(&v2)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(a3)[first(&v2)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla(cx.fp as u64 + 7424, 208);
				v29 = fla(cx.fp as u64 + 14080, 208);
				v30 = any(&v20);
				if v30 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v2, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v17, a1, a2, false);
					v41 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v45 = fla(cx.fp as u64 + 20736, 64);
				v46 = a1.wrapping_add(4u64);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v47 as u32));
				v49 = fla(cx.fp as u64 + 7628, 208);
				v50 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v51 = fla(cx.fp as u64 + 22784, 64);
				v52 = (l64(v48)[first(&v2)] as u64);
				v54 = eq64(v48, splat64(v52 as u64));
				v55 = bic_r(v2, v54);
				v56 = any(&v55);
				if v56 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v48, v50);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v2, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v52, v50);
					v63 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v2, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
			v67 = (((v46 as u64)) as *const u32).read_unaligned();
			v68 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v67 as u32));
			v69 = fla(cx.fp as u64 + 39424, 64);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v2, 64);
			v71 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v2);
			v75 = cne_r(v73, splat(0u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = any(&v76);
			if v77 {
				'b14: {
					cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v76, 64);
					v80 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v82 = lda_u32(add64(v80, splat64(0u64 as u64)), v76);
					v83 = fla(cx.fp as u64 + 25088, 216);
					v84 = (l64(v28)[first(&v76)] as u64);
					v86 = eq64(v28, splat64(v84 as u64));
					v87 = bic_r(v76, v86);
					v88 = any(&v87);
					if v88 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v92 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v76, 216);
						break 'b14;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v96 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v96 as u64); 8], &v76, 216);
						break 'b14;
					}
				}
				'b17: {
					v99 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v100 = fla(cx.fp as u64 + 32000, 216);
					if v88 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v103 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v76, 216);
						break 'b17;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v107 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v107 as u64); 8], &v76, 216);
						break 'b17;
					}
				}
				v111 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v112 = add_r(v99, v111);
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v76, 64);
				v114 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v116 = lda_u32(add64(v114, splat64(4u64 as u64)), v76);
				v117 = mul_r(v112, v116);
				v119 = cgt_r(v82, v117);
				v120 = bic_r(v76, v119);
				v121 = bsl_r(v120, v117, v82);
				v122 = fla(cx.fp as u64 + 7608, 208);
				v123 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
				v124 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v123);
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v76, 64);
				v126 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v128 = lda_u32(add64(v126, splat64(4u64 as u64)), v76);
				v131 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v128, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v133, v134) = (v76, splat(1u32 as u32));
				'l18: loop {
					'b23: {
						v135 = any(&v133);
						if v135 {
							v145 = clt_r(v134, v131);
							v146 = and_r(v133, v145);
							v147 = any(&v146);
							if v147 {
								v151 = bsl_r(v146, mul_r(v134, splat(2u32 as u32)), v134);
								(v133, v134) = (v146, v151);
								continue 'l18;
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					v137 = mul_r(v124, v134);
					v139 = cgt_r(v121, v137);
					v140 = bic_r(v76, v139);
					v142 = bsl_r(v76, bsl_r(v140, v137, v121), splat(0u32 as u32));
					v34 = v142;
					break 'b5;
				}
			} else {
				v34 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v32 = i28376b6393495a18(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, a1, a2, v21, a4, a5);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bc1e1ff51309115(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v37: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	v1 = k;
	v16 = 0u32;
	v18 = R([vdupq_n_u32(0); 1]);
	v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
	v24 = v23.wrapping_sub(1u32);
	v25 = i5ca695b1b85ebd2c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
	v26 = and_r(v25, splat(v24 as u32));
	(v28, v29, v30, v31, v32) = (v1, splat(0u32 as u32), v26, splat(v16 as u32), v18);
	'l1: loop {
		'b6: {
			v33 = any(&v28);
			if v33 {
				v41 = cle_r(v29, splat(v24 as u32));
				v42 = and_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
						v52 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v42, v49), 1);
						v54 = ceq_r(v52, splat(0u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v31);
						v57 = orr_r(v32, v55);
						v58 = bic_r(v42, v57);
						v59 = any(&v58);
						if v59 {
							v63 = id420f508631165cc(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v58, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a8, a9, a10, sub_r(v52, splat(1u32 as u32)), a11, a12);
							v64 = v63;
							v65 = and_r(v58, v64);
							v66 = bsl_r(v65, v30, v56);
							v67 = orr_r(v57, v65);
							v68 = bic_r(v58, v67);
							v71 = bsl_r(v68, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
							(v74, v75, v76) = (v67, v71, v66);
							break 'b9;
						} else {
							(v74, v75, v76) = (v57, v30, v56);
							break 'b9;
						}
					}
					v77 = bic_r(v42, v74);
					v78 = any(&v77);
					if v78 {
						v81 = bsl_r(v77, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31, v32) = (v77, v81, v75, v76, v74);
						continue 'l1;
					} else {
						(v35, v36) = (v74, v76);
						break 'b6;
					}
				} else {
					(v35, v36) = (v32, v31);
					break 'b6;
				}
			} else {
				(v35, v36) = (v32, v31);
				break 'b6;
			}
		}
		v37 = bic_r(v1, v35);
		return bsl_r(v37, splat(4294967295u32 as u32), v36);
	}
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7beb776b6c69f7b6(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = add64(a0, splat64(192u64 as u64));
				v28 = lda_u64(v27, v3);
				v29 = lda_u64(v27, v3);
				v31 = lda_u32(add64(a0, splat64(200u64 as u64)), v3);
				v33 = lda_u32(add64(v29, splat64(324u64 as u64)), v3);
				v40 = lda_u32(add64(v28, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, v31), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
				v41 = add64(a0, splat64(176u64 as u64));
				v42 = lda_u64(v41, v3);
				v43 = lda_u64(v41, v3);
				v44 = lda_u64(v41, v3);
				v46 = lda_u32(add64(v44, splat64(488u64 as u64)), v3);
				v51 = lda_u32(add64(v44, cat_w(add_r(v46, mul_r(splat(4u32 as u32), v40)), R([vdupq_n_u32(0); 1]))), v3);
				v55 = lda_u32(add64(v43, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v56 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v3, v42, v40, v55);
				v57 = lda_u64(v41, v3);
				v60 = lda_u32(add64(v57, cat_w(v56, R([vdupq_n_u32(0); 1]))), v3);
				v61 = cne_r(v60, splat(6u32 as u32));
				v62 = v61;
				v63 = bic_r(v3, v62);
				v64 = any(&v63);
				if v64 {
					v70 = lda_u64(v41, v63);
					v74 = lda_u32(add64(v70, cat_w(add_r(v56, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v63);
					v77 = bsl_r(v63, cne_r(and_r(v74, splat(16777216u32 as u32)), splat(0u32 as u32)), v61);
					v80 = v77;
					break 'b6;
				} else {
					v80 = v61;
					break 'b6;
				}
			}
			v81 = v80;
			v82 = and_r(v3, v81);
			v83 = bic_r(v3, v82);
			v84 = any(&v83);
			if v84 {
				'b11: {
					v86 = add64(a0, splat64(184u64 as u64));
					v87 = lda_u64(v86, v83);
					v88 = lda_u64(v41, v83);
					v92 = lda_u32(add64(v88, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					v93 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v83, v87, v92);
					v95 = ceq_r(v93, splat(4294967295u32 as u32));
					v96 = bic_r(v83, v95);
					v97 = any(&v96);
					if v97 {
						v100 = lda_u64(v86, v96);
						v102 = id453c3419d3622a6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v96, v100, add64(a0, splat64(208u64 as u64)), v93);
						v103 = bsl_r(v96, v102, splat(4294967295u32 as u32));
						v106 = v103;
						break 'b11;
					} else {
						v106 = splat(4294967295u32 as u32);
						break 'b11;
					}
				}
				'b14: {
					v107 = cne_r(v106, splat(4294967295u32 as u32));
					v108 = v107;
					v109 = and_r(v83, v108);
					v110 = any(&v109);
					if v110 {
						v112 = lda_u64(v86, v109);
						v114 = lda_u32(add64(a0, splat64(236u64 as u64)), v109);
						v116 = add_r(mul_r(v114, splat(8u32 as u32)), v106);
						v118 = lda_u32(add64(v112, splat64(324u64 as u64)), v109);
						v124 = lda_u32(add64(v112, cat_w(add_r(add_r(v118, mul_r(splat(128u32 as u32), v116)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v109);
						v126 = bsl_r(v109, cne_r(v124, splat(0u32 as u32)), v107);
						v129 = v126;
						break 'b14;
					} else {
						v129 = v107;
						break 'b14;
					}
				}
				v130 = bsl_r(v83, v129, splat(if false { u32::MAX } else { 0 }));
				v68 = v130;
				break 'b5;
			} else {
				v68 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v66 = i2b76643f49129d2e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v21);
			v68 = splat(if v66 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v68;
}

/// `k0_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bfb9848e0336429(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: i64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v52: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: i64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v122: i64;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v136: i64;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v26 = ia53a539db4d0c20a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
			v36 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v37 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a0, a2);
			i3236b4581a18f598(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a1, 3u32, v35, v36, v37, (0i64 as i64), (0i64 as i64), (0i64 as i64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = a0.wrapping_add(16u64);
						v56 = (((v55 as u64)) as *const u64).read_unaligned();
						v58 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
						v61 = add64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v63 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v56 as u64))) as *const u8, ix_on(v45, v58), 1);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v66)] as u32));
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v9);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
						v84 = cat_w(a2, R([vdupq_n_u32(0); 1]));
						v85 = (((v55 as u64)) as *const u64).read_unaligned();
						v87 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v85 as u64))) as *const u8, ix_on(v79, v58), 1);
						i3236b4581a18f598(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v79, a1, 4u32, v83, v84, cat_w(v87, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v9, v7);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla(cx.fp as u64 + 1280, 8);
							v100 = i1049a92f58293b73(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v94, splat64(a0 as u64), a2, v99);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v103)] as u32));
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v123 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v124 = ld64n((cx.fp as u64 + 1280) as u64);
							i3236b4581a18f598(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v118, a1, 5u32, v122, v123, v124, (0i64 as i64), (0i64 as i64), (0i64 as i64));
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							i97ba5ae16b8e56cf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v130, a1, 6u32, v136, cat_w(a2, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64), (0i64 as i64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v131)] as u32));
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v7, splat(v9 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c0a46f66ae83b00(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v212: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v241: R<2>;
	let mut v242: u64;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v254: R<2>;
	let mut v255: u64;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v296: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v316: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v352: bool;
	let mut v371: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v360: R<1>;
	let mut v362: R<2>;
	let mut v367: R<1>;
	v13 = k;
	v43 = 0u32;
	v58 = (l64(a3)[first(&v13)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v13, v60);
	v62 = any(&v61);
	if v62 {
		v64 = (cx.fp as u64 + 7936);
		v65 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v67 = (cx.fp as u64 + 41984);
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
		v70 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v13, v72);
		v74 = bic_r(v13, v73);
		v75 = any(&v74);
		if v75 {
			'b7: {
				v79 = (words1(v70)[first(&v74)] as u32);
				v80 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v74, a5, a3, v79);
				v82 = lda_u32(add64(a3, splat64(12u64 as u64)), v74);
				v87 = bsl_w(v74, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v70, v82), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v89 = lda_u32(add64(a3, splat64(16u64 as u64)), v74);
				v93 = bsl_w(v74, add64(splat64(a2 as u64), cat_w(mul_r(v70, v89), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v99 = mul64(cat_w(mul_r(v70, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v101 = bsl_w(v74, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v74, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v80), splat(8u32 as u32)), a28);
				v107 = lda_u32(a3, v74);
				v112 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(0u32 as u32), v107), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v74);
				v113 = cge_r(v106, v112);
				v114 = v113;
				v115 = bic_r(v74, v114);
				v116 = any(&v115);
				if v116 {
					v120 = lda_u32(add64(v103, splat64(360u64 as u64)), v115);
					v121 = cne_r(v120, splat(0u32 as u32));
					v122 = v121;
					v123 = bic_r(v115, v122);
					v125 = lda_u32(add64(v103, splat64(364u64 as u64)), v123);
					v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v113);
					v131 = v128;
					break 'b7;
				} else {
					v131 = v113;
					break 'b7;
				}
			}
			v132 = v131;
			v133 = and_r(v74, v132);
			v134 = orr_r(v73, v133);
			v135 = bic_r(v74, v134);
			v136 = any(&v135);
			if v136 {
				v139 = lda_u32(add64(v87, splat64(0u64 as u64)), v135);
				v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v64, v139);
				v142 = lda_u32(add64(v87, splat64(4u64 as u64)), v135);
				v143 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v64, v142);
				v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v135);
				v147 = lda_u32(add64(v140, splat64(496u64 as u64)), v135);
				v148 = add_r(splat(4u32 as u32), v147);
				v149 = lda_u32(v93, v135);
				(v152, v153, v154, v155, v156, v157, v158) = (v135, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v159 = any(&v152);
						if v159 {
							v166 = clt_r(v153, v145);
							v167 = and_r(v152, v166);
							v168 = any(&v167);
							if v168 {
								'b20: {
									v172 = lda_u32(add64(v143, splat64(324u64 as u64)), v167);
									v173 = bsl_r(v167, v172, v154);
									v178 = bsl_r(v167, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v173, v153), splat(3u32 as u32)))), v155);
									v181 = lda_u32(add64(v143, cat_w(v178, R([vdupq_n_u32(0); 1]))), v167);
									v184 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
									v185 = and_r(v167, v184);
									v186 = bic_r(v167, v185);
									v187 = bic_r(v186, v134);
									v188 = any(&v187);
									if v188 {
										v191 = (words1(v149)[first(&v187)] as u32);
										v192 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v187, v140, v143, v153, v191);
										v193 = v192;
										v194 = and_r(v187, v193);
										v195 = bic_r(v187, v193);
										v196 = and_r(v181, splat(268435455u32 as u32));
										v198 = bsl_r(v194, add_r(v156, v196), v156);
										v200 = bsl_r(v195, add_r(v157, v196), v157);
										v202 = bsl_r(v195, add_r(v158, splat(1u32 as u32)), v158);
										(v205, v206, v207) = (v198, v200, v202);
										break 'b20;
									} else {
										(v205, v206, v207) = (v156, v157, v158);
										break 'b20;
									}
								}
								v208 = bic_r(v167, v134);
								v209 = any(&v208);
								if v209 {
									v212 = bsl_r(v208, add_r(v153, splat(1u32 as u32)), v153);
									(v152, v153, v154, v155, v156, v157, v158) = (v208, v212, v173, v178, v205, v206, v207);
									continue 'l10;
								} else {
									(v161, v162, v163) = (v206, v205, v207);
									break 'b15;
								}
							} else {
								(v161, v162, v163) = (v157, v156, v158);
								break 'b15;
							}
						} else {
							(v161, v162, v163) = (v157, v156, v158);
							break 'b15;
						}
					}
					if v136 {
						'b25: {
							v216 = lda_u32(add64(v93, splat64(4u64 as u64)), v135);
							v218 = cne_r(v216, splat(0u32 as u32));
							v219 = bic_r(v135, v218);
							v220 = any(&v219);
							if v220 {
								v224 = lda_u32(add64(v87, splat64(16u64 as u64)), v219);
								v225 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v219, v64, v224);
								v227 = lda_u32(add64(v225, splat64(320u64 as u64)), v219);
								v228 = bsl_r(v219, v227, splat(0u32 as u32));
								v231 = v228;
								break 'b25;
							} else {
								v231 = splat(0u32 as u32);
								break 'b25;
							}
						}
						v232 = add64(v87, splat64(28u64 as u64));
						v233 = lda_u32(v232, v135);
						v234 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v64, v233);
						v236 = lda_u32(add64(v234, splat64(320u64 as u64)), v135);
						v237 = mul_r(splat(4u32 as u32), v148);
						v241 = cat_w(add_r(splat(384u32 as u32), mul_r(v237, add_r(v231, v161))), R([vdupq_n_u32(0); 1]));
						v242 = (l64(v103)[first(&v135)] as u64);
						v243 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v242, 4u32, v241);
						v245 = ceq_r(v243, R([vdupq_n_u32(0); 1]));
						v246 = and_r(v135, v245);
						v247 = orr_r(v134, v246);
						v248 = bic_r(v135, v247);
						v249 = any(&v248);
						if v249 {
							v254 = cat_w(add_r(splat(384u32 as u32), mul_r(v237, add_r(v236, v162))), R([vdupq_n_u32(0); 1]));
							v255 = (l64(v103)[first(&v248)] as u64);
							v256 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v248, v255, 7u32, v254);
							v258 = ceq_r(v256, R([vdupq_n_u32(0); 1]));
							v259 = and_r(v248, v258);
							v260 = orr_r(v247, v259);
							v261 = bic_r(v248, v260);
							v262 = any(&v261);
							if v262 {
								v266 = lda_u32(add64(v87, splat64(16u64 as u64)), v261);
								v267 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v261, v64, v266);
								v268 = lda_u32(v232, v261);
								v269 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v261, v64, v268);
								v271 = lda_u32(add64(v87, splat64(24u64 as u64)), v261);
								v272 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v261, v64, v271);
								(v275, v276, v277, v278, v279, v280, v281, v282, v283, v284) = (v261, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v236, splat(v43 as u32), splat(v43 as u32), v231);
								'l30: loop {
									'b35: {
										v285 = any(&v275);
										if v285 {
											v291 = clt_r(v276, v145);
											v292 = and_r(v275, v291);
											v293 = any(&v292);
											if v293 {
												'b42: {
													v296 = add64(v143, splat64(324u64 as u64));
													v297 = lda_u32(v296, v292);
													v298 = bsl_r(v292, v297, v277);
													v303 = bsl_r(v292, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v298, v276), splat(3u32 as u32)))), v278);
													v306 = lda_u32(add64(v143, cat_w(v303, R([vdupq_n_u32(0); 1]))), v292);
													v309 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v306.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
													v310 = and_r(v292, v309);
													v311 = bic_r(v292, v310);
													v312 = bic_r(v311, v260);
													v313 = any(&v312);
													if v313 {
														'b43: {
															v316 = (words1(v149)[first(&v312)] as u32);
															v317 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v312, v140, v143, v276, v316);
															v318 = v317;
															v319 = and_r(v312, v318);
															v320 = bic_r(v312, v318);
															v321 = any(&v319);
															if v321 {
																v333 = lda_u32(v296, v319);
																v334 = bsl_r(v319, v333, v279);
																v339 = bsl_r(v319, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v334, v276), splat(3u32 as u32)))), v280);
																v341 = add64(v143, cat_w(v339, R([vdupq_n_u32(0); 1])));
																sta_u32(v341, v319, orr_r(splat(268435456u32 as u32), v281));
																v346 = bsl_r(v319, add_r(v281, and_r(v306, splat(268435455u32 as u32))), v281);
																(v349, v350, v351) = (v334, v339, v346);
																break 'b43;
															} else {
																(v349, v350, v351) = (v279, v280, v281);
																break 'b43;
															}
														}
														v352 = any(&v320);
														if v352 {
															v354 = lda_u32(v296, v320);
															v355 = bsl_r(v320, v354, v282);
															v360 = bsl_r(v320, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v355, v276), splat(3u32 as u32)))), v283);
															v362 = add64(v143, cat_w(v360, R([vdupq_n_u32(0); 1])));
															sta_u32(v362, v320, orr_r(splat(268435456u32 as u32), v284));
															v367 = bsl_r(v320, add_r(v284, and_r(v306, splat(268435455u32 as u32))), v284);
															(v324, v325, v326, v327, v328, v329) = (v349, v350, v351, v355, v360, v367);
															break 'b42;
														} else {
															(v324, v325, v326, v327, v328, v329) = (v349, v350, v351, v282, v283, v284);
															break 'b42;
														}
													} else {
														(v324, v325, v326, v327, v328, v329) = (v279, v280, v281, v282, v283, v284);
														break 'b42;
													}
												}
												v330 = bic_r(v292, v260);
												v331 = any(&v330);
												if v331 {
													v371 = bsl_r(v330, add_r(v276, splat(1u32 as u32)), v276);
													(v275, v276, v277, v278, v279, v280, v281, v282, v283, v284) = (v330, v371, v298, v303, v324, v325, v326, v327, v328, v329);
													continue 'l30;
												} else {
													(v287, v288) = (v329, v326);
													break 'b35;
												}
											} else {
												(v287, v288) = (v284, v281);
												break 'b35;
											}
										} else {
											(v287, v288) = (v284, v281);
											break 'b35;
										}
									}
									if v262 {
										sta_u32(add64(v267, splat64(320u64 as u64)), v261, v287);
										sta_u32(add64(v267, splat64(324u64 as u64)), v261, v148);
										sta_u32(add64(v269, splat64(320u64 as u64)), v261, v288);
										sta_u32(add64(v269, splat64(324u64 as u64)), v261, v148);
										v382 = add64(v272, splat64(336u64 as u64));
										v383 = cat_w(v163, R([vdupq_n_u32(0); 1]));
										v384 = lda_u64(v382, v261);
										sta_u64(v382, v261, add64(v384, v383));
										v387 = add64(v272, splat64(328u64 as u64));
										v388 = cat_w(v161, R([vdupq_n_u32(0); 1]));
										v389 = lda_u64(v387, v261);
										sta_u64(v387, v261, add64(v389, v388));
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ibf16893f2ff5baef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v58, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c238fa1fab11436(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v213: R<1>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v242: R<2>;
	let mut v243: u64;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v255: R<2>;
	let mut v256: u64;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v317: u32;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v340: R<1>;
	let mut v342: R<2>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v353: bool;
	let mut v372: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v361: R<1>;
	let mut v363: R<2>;
	let mut v368: R<1>;
	v13 = k;
	v43 = 0u32;
	v59 = (l64(a3)[first(&v13)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v13, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 41984);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v13, v73);
		v75 = bic_r(v13, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				v140 = lda_u32(add64(v88, splat64(0u64 as u64)), v136);
				v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v65, v140);
				v143 = lda_u32(add64(v88, splat64(4u64 as u64)), v136);
				v144 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v65, v143);
				v146 = lda_u32(add64(v144, splat64(320u64 as u64)), v136);
				v148 = lda_u32(add64(v141, splat64(496u64 as u64)), v136);
				v149 = add_r(splat(4u32 as u32), v148);
				v150 = lda_u32(v94, v136);
				(v153, v154, v155, v156, v157, v158, v159) = (v136, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v160 = any(&v153);
						if v160 {
							v167 = clt_r(v154, v146);
							v168 = and_r(v153, v167);
							v169 = any(&v168);
							if v169 {
								'b20: {
									v173 = lda_u32(add64(v144, splat64(324u64 as u64)), v168);
									v174 = bsl_r(v168, v173, v155);
									v179 = bsl_r(v168, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v174, v154), splat(3u32 as u32)))), v156);
									v182 = lda_u32(add64(v144, cat_w(v179, R([vdupq_n_u32(0); 1]))), v168);
									v185 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
									v186 = and_r(v168, v185);
									v187 = bic_r(v168, v186);
									v188 = bic_r(v187, v135);
									v189 = any(&v188);
									if v189 {
										v192 = (words1(v150)[first(&v188)] as u32);
										v193 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v188, v141, v144, v154, v192);
										v194 = v193;
										v195 = and_r(v188, v194);
										v196 = bic_r(v188, v194);
										v197 = and_r(v182, splat(268435455u32 as u32));
										v199 = bsl_r(v195, add_r(v157, v197), v157);
										v201 = bsl_r(v196, add_r(v158, v197), v158);
										v203 = bsl_r(v196, add_r(v159, splat(1u32 as u32)), v159);
										(v206, v207, v208) = (v199, v201, v203);
										break 'b20;
									} else {
										(v206, v207, v208) = (v157, v158, v159);
										break 'b20;
									}
								}
								v209 = bic_r(v168, v135);
								v210 = any(&v209);
								if v210 {
									v213 = bsl_r(v209, add_r(v154, splat(1u32 as u32)), v154);
									(v153, v154, v155, v156, v157, v158, v159) = (v209, v213, v174, v179, v206, v207, v208);
									continue 'l10;
								} else {
									(v162, v163, v164) = (v207, v206, v208);
									break 'b15;
								}
							} else {
								(v162, v163, v164) = (v158, v157, v159);
								break 'b15;
							}
						} else {
							(v162, v163, v164) = (v158, v157, v159);
							break 'b15;
						}
					}
					if v137 {
						'b25: {
							v217 = lda_u32(add64(v94, splat64(4u64 as u64)), v136);
							v219 = cne_r(v217, splat(0u32 as u32));
							v220 = bic_r(v136, v219);
							v221 = any(&v220);
							if v221 {
								v225 = lda_u32(add64(v88, splat64(16u64 as u64)), v220);
								v226 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v220, v65, v225);
								v228 = lda_u32(add64(v226, splat64(320u64 as u64)), v220);
								v229 = bsl_r(v220, v228, splat(0u32 as u32));
								v232 = v229;
								break 'b25;
							} else {
								v232 = splat(0u32 as u32);
								break 'b25;
							}
						}
						v233 = add64(v88, splat64(28u64 as u64));
						v234 = lda_u32(v233, v136);
						v235 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v65, v234);
						v237 = lda_u32(add64(v235, splat64(320u64 as u64)), v136);
						v238 = mul_r(splat(4u32 as u32), v149);
						v242 = cat_w(add_r(splat(384u32 as u32), mul_r(v238, add_r(v232, v162))), R([vdupq_n_u32(0); 1]));
						v243 = (l64(v104)[first(&v136)] as u64);
						v244 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v243, 4u32, v242);
						v246 = ceq_r(v244, R([vdupq_n_u32(0); 1]));
						v247 = and_r(v136, v246);
						v248 = orr_r(v135, v247);
						v249 = bic_r(v136, v248);
						v250 = any(&v249);
						if v250 {
							v255 = cat_w(add_r(splat(384u32 as u32), mul_r(v238, add_r(v237, v163))), R([vdupq_n_u32(0); 1]));
							v256 = (l64(v104)[first(&v249)] as u64);
							v257 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v256, 7u32, v255);
							v259 = ceq_r(v257, R([vdupq_n_u32(0); 1]));
							v260 = and_r(v249, v259);
							v261 = orr_r(v248, v260);
							v262 = bic_r(v249, v261);
							v263 = any(&v262);
							if v263 {
								v267 = lda_u32(add64(v88, splat64(16u64 as u64)), v262);
								v268 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v262, v65, v267);
								v269 = lda_u32(v233, v262);
								v270 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v262, v65, v269);
								v272 = lda_u32(add64(v88, splat64(24u64 as u64)), v262);
								v273 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v262, v65, v272);
								(v276, v277, v278, v279, v280, v281, v282, v283, v284, v285) = (v262, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v237, splat(v43 as u32), splat(v43 as u32), v232);
								'l30: loop {
									'b35: {
										v286 = any(&v276);
										if v286 {
											v292 = clt_r(v277, v146);
											v293 = and_r(v276, v292);
											v294 = any(&v293);
											if v294 {
												'b42: {
													v297 = add64(v144, splat64(324u64 as u64));
													v298 = lda_u32(v297, v293);
													v299 = bsl_r(v293, v298, v278);
													v304 = bsl_r(v293, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v299, v277), splat(3u32 as u32)))), v279);
													v307 = lda_u32(add64(v144, cat_w(v304, R([vdupq_n_u32(0); 1]))), v293);
													v310 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v307.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
													v311 = and_r(v293, v310);
													v312 = bic_r(v293, v311);
													v313 = bic_r(v312, v261);
													v314 = any(&v313);
													if v314 {
														'b43: {
															v317 = (words1(v150)[first(&v313)] as u32);
															v318 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v313, v141, v144, v277, v317);
															v319 = v318;
															v320 = and_r(v313, v319);
															v321 = bic_r(v313, v319);
															v322 = any(&v320);
															if v322 {
																v334 = lda_u32(v297, v320);
																v335 = bsl_r(v320, v334, v280);
																v340 = bsl_r(v320, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v335, v277), splat(3u32 as u32)))), v281);
																v342 = add64(v144, cat_w(v340, R([vdupq_n_u32(0); 1])));
																sta_u32(v342, v320, orr_r(splat(536870912u32 as u32), v282));
																v347 = bsl_r(v320, add_r(v282, and_r(v307, splat(268435455u32 as u32))), v282);
																(v350, v351, v352) = (v335, v340, v347);
																break 'b43;
															} else {
																(v350, v351, v352) = (v280, v281, v282);
																break 'b43;
															}
														}
														v353 = any(&v321);
														if v353 {
															v355 = lda_u32(v297, v321);
															v356 = bsl_r(v321, v355, v283);
															v361 = bsl_r(v321, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v356, v277), splat(3u32 as u32)))), v284);
															v363 = add64(v144, cat_w(v361, R([vdupq_n_u32(0); 1])));
															sta_u32(v363, v321, orr_r(splat(536870912u32 as u32), v285));
															v368 = bsl_r(v321, add_r(v285, and_r(v307, splat(268435455u32 as u32))), v285);
															(v325, v326, v327, v328, v329, v330) = (v350, v351, v352, v356, v361, v368);
															break 'b42;
														} else {
															(v325, v326, v327, v328, v329, v330) = (v350, v351, v352, v283, v284, v285);
															break 'b42;
														}
													} else {
														(v325, v326, v327, v328, v329, v330) = (v280, v281, v282, v283, v284, v285);
														break 'b42;
													}
												}
												v331 = bic_r(v293, v261);
												v332 = any(&v331);
												if v332 {
													v372 = bsl_r(v331, add_r(v277, splat(1u32 as u32)), v277);
													(v276, v277, v278, v279, v280, v281, v282, v283, v284, v285) = (v331, v372, v299, v304, v325, v326, v327, v328, v329, v330);
													continue 'l30;
												} else {
													(v288, v289) = (v330, v327);
													break 'b35;
												}
											} else {
												(v288, v289) = (v285, v282);
												break 'b35;
											}
										} else {
											(v288, v289) = (v285, v282);
											break 'b35;
										}
									}
									if v263 {
										sta_u32(add64(v268, splat64(320u64 as u64)), v262, v288);
										sta_u32(add64(v268, splat64(324u64 as u64)), v262, v149);
										sta_u32(add64(v270, splat64(320u64 as u64)), v262, v289);
										sta_u32(add64(v270, splat64(324u64 as u64)), v262, v149);
										v383 = add64(v273, splat64(336u64 as u64));
										v384 = cat_w(v164, R([vdupq_n_u32(0); 1]));
										v385 = lda_u64(v383, v262);
										sta_u64(v383, v262, add64(v385, v384));
										v388 = add64(v273, splat64(328u64 as u64));
										v389 = cat_w(v162, R([vdupq_n_u32(0); 1]));
										v390 = lda_u64(v388, v262);
										sta_u64(v388, v262, add64(v390, v389));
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ib6256f05783614a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c637844c36f704b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>) {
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
		v17 = fla(cx.fp as u64 + 6912, 352);
		ib22d04c50709f002(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v16, a4);
		v19 = fla(cx.fp as u64 + 59392, 352);
		cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 59392), &v1, 352);
		v21 = fla(cx.fp as u64 + 18432, 352);
		cpyb((cx.fp as u64 + 18432), (cx.fp as u64 + 6912), &v1, 352);
		return ;
	}
}

/// `blooms_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c85f44953c445eb(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c8e1d5105a55b3e(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v12: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v23: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v8 {
			v16 = v10.wrapping_sub(v12);
			v23 = v16;
			break 'b3;
		} else {
			v18 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v14);
			v20 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = v18.wrapping_sub(v20);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7caae31a8c93bcf8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v162: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v184: u64;
	let mut v238: bool;
	let mut v228: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v212: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v291: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v249: u64;
	let mut v250: u64;
	let mut v304: bool;
	let mut v294: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v278: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v357: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v333: R<2>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v316: u64;
	let mut v370: bool;
	let mut v360: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v344: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v423: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v392: R<1>;
	let mut v393: R<2>;
	let mut v394: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v372: R<1>;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: u64;
	let mut v377: R<1>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: u64;
	let mut v382: u64;
	let mut v436: bool;
	let mut v426: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v410: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v479: R<2>;
	let mut v480: R<1>;
	let mut v481: R<2>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v489: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v460: R<1>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v465: R<2>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v438: R<1>;
	let mut v439: R<2>;
	let mut v440: R<1>;
	let mut v441: R<2>;
	let mut v442: u64;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: u64;
	let mut v448: u64;
	let mut v502: bool;
	let mut v492: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v476: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v545: R<2>;
	let mut v546: R<1>;
	let mut v547: R<2>;
	let mut v549: R<1>;
	let mut v551: R<1>;
	let mut v555: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v524: R<1>;
	let mut v525: R<2>;
	let mut v526: R<1>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: R<2>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v506: R<1>;
	let mut v507: R<2>;
	let mut v508: u64;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: u64;
	let mut v514: u64;
	let mut v568: bool;
	let mut v558: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v542: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v611: R<2>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v615: R<1>;
	let mut v617: R<1>;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v590: R<1>;
	let mut v591: R<2>;
	let mut v592: R<1>;
	let mut v595: R<2>;
	let mut v596: R<1>;
	let mut v597: R<2>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: u64;
	let mut v575: R<1>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: u64;
	let mut v580: u64;
	let mut v626: bool;
	let mut v608: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v648: R<1>;
	let mut v649: R<2>;
	let mut v650: R<1>;
	let mut v653: R<2>;
	let mut v654: R<1>;
	let mut v655: R<2>;
	let mut v659: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v631: R<2>;
	let mut v632: u64;
	let mut v633: R<1>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v637: u64;
	let mut v638: u64;
	let mut v666: R<1>;
	v11 = k;
	v59 = (l64(a3)[first(&v11)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v11, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 37888);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v11, v73);
		v75 = bic_r(v11, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				'b13: {
					v139 = add64(v94, splat64(16u64 as u64));
					v140 = lda_u32(v139, v136);
					v144 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v145 = and_r(v136, v144);
					v146 = any(&v145);
					if v146 {
						v149 = add64(v88, splat64(0u64 as u64));
						v150 = lda_u32(v149, v145);
						v151 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v145, v65, v150);
						v153 = lda_u32(add64(v151, splat64(324u64 as u64)), v145);
						v155 = lda_u32(add64(v94, splat64(12u64 as u64)), v145);
						v159 = add_r(v153, mul_r(splat(128u32 as u32), add_r(mul_r(v155, splat(8u32 as u32)), splat(0u32 as u32))));
						(v170, v171) = (v145, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v172 = any(&v170);
								if v172 {
									v188 = clt_r(v171, splat(32u32 as u32));
									v189 = and_r(v170, v188);
									v190 = any(&v189);
									if v190 {
										v194 = lda_u32(add64(v88, splat64(8u64 as u64)), v189);
										v195 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v189, v65, v194);
										v196 = mul_r(splat(4u32 as u32), v171);
										v199 = add64(v195, cat_w(add_r(splat(344u32 as u32), v196), R([vdupq_n_u32(0); 1])));
										v200 = lda_u32(v149, v189);
										v201 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v189, v65, v200);
										v205 = lda_u32(add64(v201, cat_w(add_r(v159, v196), R([vdupq_n_u32(0); 1]))), v189);
										sta_u32(v199, v189, v205);
										v207 = bic_r(v189, v135);
										v208 = any(&v207);
										if v208 {
											v212 = bsl_r(v207, add_r(v171, splat(1u32 as u32)), v171);
											(v170, v171) = (v207, v212);
											continue 'l12;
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
							v174 = bic_r(v145, v135);
							v175 = add64(v88, splat64(8u64 as u64));
							v176 = lda_u32(v175, v174);
							v177 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v174, v65, v176);
							v178 = (((base_on(&v174, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v179 = lda_u32(v175, v174);
							v180 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v174, v178, v179);
							v182 = lda_u64(add64(v180, splat64(24u64 as u64)), v174);
							v183 = (l64(v177)[first(&v174)] as u64);
							v184 = (l64(v182)[first(&v174)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v174, v183, v184);
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b22: {
					v162 = lda_u32(v139, v136);
					v166 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v167 = and_r(v136, v166);
					v168 = any(&v167);
					if v168 {
						v215 = add64(v88, splat64(0u64 as u64));
						v216 = lda_u32(v215, v167);
						v217 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v167, v65, v216);
						v219 = lda_u32(add64(v217, splat64(324u64 as u64)), v167);
						v221 = lda_u32(add64(v94, splat64(12u64 as u64)), v167);
						v225 = add_r(v219, mul_r(splat(128u32 as u32), add_r(mul_r(v221, splat(8u32 as u32)), splat(1u32 as u32))));
						(v236, v237) = (v167, splat(0u32 as u32));
						'l21: loop {
							'b31: {
								v238 = any(&v236);
								if v238 {
									v254 = clt_r(v237, splat(32u32 as u32));
									v255 = and_r(v236, v254);
									v256 = any(&v255);
									if v256 {
										v260 = lda_u32(add64(v88, splat64(12u64 as u64)), v255);
										v261 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v255, v65, v260);
										v262 = mul_r(splat(4u32 as u32), v237);
										v265 = add64(v261, cat_w(add_r(splat(344u32 as u32), v262), R([vdupq_n_u32(0); 1])));
										v266 = lda_u32(v215, v255);
										v267 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v255, v65, v266);
										v271 = lda_u32(add64(v267, cat_w(add_r(v225, v262), R([vdupq_n_u32(0); 1]))), v255);
										sta_u32(v265, v255, v271);
										v273 = bic_r(v255, v135);
										v274 = any(&v273);
										if v274 {
											v278 = bsl_r(v273, add_r(v237, splat(1u32 as u32)), v237);
											(v236, v237) = (v273, v278);
											continue 'l21;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							v240 = bic_r(v167, v135);
							v241 = add64(v88, splat64(12u64 as u64));
							v242 = lda_u32(v241, v240);
							v243 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v240, v65, v242);
							v244 = (((base_on(&v240, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v245 = lda_u32(v241, v240);
							v246 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v240, v244, v245);
							v248 = lda_u64(add64(v246, splat64(24u64 as u64)), v240);
							v249 = (l64(v243)[first(&v240)] as u64);
							v250 = (l64(v248)[first(&v240)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v240, v249, v250);
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v228 = lda_u32(v139, v136);
					v232 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v228.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v233 = and_r(v136, v232);
					v234 = any(&v233);
					if v234 {
						v281 = add64(v88, splat64(0u64 as u64));
						v282 = lda_u32(v281, v233);
						v283 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v233, v65, v282);
						v285 = lda_u32(add64(v283, splat64(324u64 as u64)), v233);
						v287 = lda_u32(add64(v94, splat64(12u64 as u64)), v233);
						v291 = add_r(v285, mul_r(splat(128u32 as u32), add_r(mul_r(v287, splat(8u32 as u32)), splat(2u32 as u32))));
						(v302, v303) = (v233, splat(0u32 as u32));
						'l32: loop {
							'b42: {
								v304 = any(&v302);
								if v304 {
									v320 = clt_r(v303, splat(32u32 as u32));
									v321 = and_r(v302, v320);
									v322 = any(&v321);
									if v322 {
										v326 = lda_u32(add64(v88, splat64(16u64 as u64)), v321);
										v327 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v321, v65, v326);
										v328 = mul_r(splat(4u32 as u32), v303);
										v331 = add64(v327, cat_w(add_r(splat(344u32 as u32), v328), R([vdupq_n_u32(0); 1])));
										v332 = lda_u32(v281, v321);
										v333 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v321, v65, v332);
										v337 = lda_u32(add64(v333, cat_w(add_r(v291, v328), R([vdupq_n_u32(0); 1]))), v321);
										sta_u32(v331, v321, v337);
										v339 = bic_r(v321, v135);
										v340 = any(&v339);
										if v340 {
											v344 = bsl_r(v339, add_r(v303, splat(1u32 as u32)), v303);
											(v302, v303) = (v339, v344);
											continue 'l32;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								} else {
									break 'b42;
								}
							}
							v306 = bic_r(v233, v135);
							v307 = add64(v88, splat64(16u64 as u64));
							v308 = lda_u32(v307, v306);
							v309 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v306, v65, v308);
							v310 = (((base_on(&v306, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v311 = lda_u32(v307, v306);
							v312 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v306, v310, v311);
							v314 = lda_u64(add64(v312, splat64(24u64 as u64)), v306);
							v315 = (l64(v309)[first(&v306)] as u64);
							v316 = (l64(v314)[first(&v306)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v306, v315, v316);
							break 'b33;
						}
					} else {
						break 'b33;
					}
				}
				'b44: {
					v294 = lda_u32(v139, v136);
					v298 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v299 = and_r(v136, v298);
					v300 = any(&v299);
					if v300 {
						v347 = add64(v88, splat64(0u64 as u64));
						v348 = lda_u32(v347, v299);
						v349 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v299, v65, v348);
						v351 = lda_u32(add64(v349, splat64(324u64 as u64)), v299);
						v353 = lda_u32(add64(v94, splat64(12u64 as u64)), v299);
						v357 = add_r(v351, mul_r(splat(128u32 as u32), add_r(mul_r(v353, splat(8u32 as u32)), splat(3u32 as u32))));
						(v368, v369) = (v299, splat(0u32 as u32));
						'l43: loop {
							'b53: {
								v370 = any(&v368);
								if v370 {
									v386 = clt_r(v369, splat(32u32 as u32));
									v387 = and_r(v368, v386);
									v388 = any(&v387);
									if v388 {
										v392 = lda_u32(add64(v88, splat64(20u64 as u64)), v387);
										v393 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v387, v65, v392);
										v394 = mul_r(splat(4u32 as u32), v369);
										v397 = add64(v393, cat_w(add_r(splat(344u32 as u32), v394), R([vdupq_n_u32(0); 1])));
										v398 = lda_u32(v347, v387);
										v399 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v387, v65, v398);
										v403 = lda_u32(add64(v399, cat_w(add_r(v357, v394), R([vdupq_n_u32(0); 1]))), v387);
										sta_u32(v397, v387, v403);
										v405 = bic_r(v387, v135);
										v406 = any(&v405);
										if v406 {
											v410 = bsl_r(v405, add_r(v369, splat(1u32 as u32)), v369);
											(v368, v369) = (v405, v410);
											continue 'l43;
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
							v372 = bic_r(v299, v135);
							v373 = add64(v88, splat64(20u64 as u64));
							v374 = lda_u32(v373, v372);
							v375 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v372, v65, v374);
							v376 = (((base_on(&v372, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v377 = lda_u32(v373, v372);
							v378 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v372, v376, v377);
							v380 = lda_u64(add64(v378, splat64(24u64 as u64)), v372);
							v381 = (l64(v375)[first(&v372)] as u64);
							v382 = (l64(v380)[first(&v372)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v372, v381, v382);
							break 'b44;
						}
					} else {
						break 'b44;
					}
				}
				'b55: {
					v360 = lda_u32(v139, v136);
					v364 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v360.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v365 = and_r(v136, v364);
					v366 = any(&v365);
					if v366 {
						v413 = add64(v88, splat64(0u64 as u64));
						v414 = lda_u32(v413, v365);
						v415 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v365, v65, v414);
						v417 = lda_u32(add64(v415, splat64(324u64 as u64)), v365);
						v419 = lda_u32(add64(v94, splat64(12u64 as u64)), v365);
						v423 = add_r(v417, mul_r(splat(128u32 as u32), add_r(mul_r(v419, splat(8u32 as u32)), splat(4u32 as u32))));
						(v434, v435) = (v365, splat(0u32 as u32));
						'l54: loop {
							'b64: {
								v436 = any(&v434);
								if v436 {
									v452 = clt_r(v435, splat(32u32 as u32));
									v453 = and_r(v434, v452);
									v454 = any(&v453);
									if v454 {
										v458 = lda_u32(add64(v88, splat64(24u64 as u64)), v453);
										v459 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v453, v65, v458);
										v460 = mul_r(splat(4u32 as u32), v435);
										v463 = add64(v459, cat_w(add_r(splat(344u32 as u32), v460), R([vdupq_n_u32(0); 1])));
										v464 = lda_u32(v413, v453);
										v465 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v453, v65, v464);
										v469 = lda_u32(add64(v465, cat_w(add_r(v423, v460), R([vdupq_n_u32(0); 1]))), v453);
										sta_u32(v463, v453, v469);
										v471 = bic_r(v453, v135);
										v472 = any(&v471);
										if v472 {
											v476 = bsl_r(v471, add_r(v435, splat(1u32 as u32)), v435);
											(v434, v435) = (v471, v476);
											continue 'l54;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							}
							v438 = bic_r(v365, v135);
							v439 = add64(v88, splat64(24u64 as u64));
							v440 = lda_u32(v439, v438);
							v441 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v438, v65, v440);
							v442 = (((base_on(&v438, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v443 = lda_u32(v439, v438);
							v444 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v438, v442, v443);
							v446 = lda_u64(add64(v444, splat64(24u64 as u64)), v438);
							v447 = (l64(v441)[first(&v438)] as u64);
							v448 = (l64(v446)[first(&v438)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v438, v447, v448);
							break 'b55;
						}
					} else {
						break 'b55;
					}
				}
				'b66: {
					v426 = lda_u32(v139, v136);
					v430 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v426.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v431 = and_r(v136, v430);
					v432 = any(&v431);
					if v432 {
						v479 = add64(v88, splat64(0u64 as u64));
						v480 = lda_u32(v479, v431);
						v481 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v431, v65, v480);
						v483 = lda_u32(add64(v481, splat64(324u64 as u64)), v431);
						v485 = lda_u32(add64(v94, splat64(12u64 as u64)), v431);
						v489 = add_r(v483, mul_r(splat(128u32 as u32), add_r(mul_r(v485, splat(8u32 as u32)), splat(5u32 as u32))));
						(v500, v501) = (v431, splat(0u32 as u32));
						'l65: loop {
							'b75: {
								v502 = any(&v500);
								if v502 {
									v518 = clt_r(v501, splat(32u32 as u32));
									v519 = and_r(v500, v518);
									v520 = any(&v519);
									if v520 {
										v524 = lda_u32(add64(v88, splat64(28u64 as u64)), v519);
										v525 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v519, v65, v524);
										v526 = mul_r(splat(4u32 as u32), v501);
										v529 = add64(v525, cat_w(add_r(splat(344u32 as u32), v526), R([vdupq_n_u32(0); 1])));
										v530 = lda_u32(v479, v519);
										v531 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v519, v65, v530);
										v535 = lda_u32(add64(v531, cat_w(add_r(v489, v526), R([vdupq_n_u32(0); 1]))), v519);
										sta_u32(v529, v519, v535);
										v537 = bic_r(v519, v135);
										v538 = any(&v537);
										if v538 {
											v542 = bsl_r(v537, add_r(v501, splat(1u32 as u32)), v501);
											(v500, v501) = (v537, v542);
											continue 'l65;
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
							v504 = bic_r(v431, v135);
							v505 = add64(v88, splat64(28u64 as u64));
							v506 = lda_u32(v505, v504);
							v507 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v504, v65, v506);
							v508 = (((base_on(&v504, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v509 = lda_u32(v505, v504);
							v510 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v504, v508, v509);
							v512 = lda_u64(add64(v510, splat64(24u64 as u64)), v504);
							v513 = (l64(v507)[first(&v504)] as u64);
							v514 = (l64(v512)[first(&v504)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v504, v513, v514);
							break 'b66;
						}
					} else {
						break 'b66;
					}
				}
				'b77: {
					v492 = lda_u32(v139, v136);
					v496 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v492.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v497 = and_r(v136, v496);
					v498 = any(&v497);
					if v498 {
						v545 = add64(v88, splat64(0u64 as u64));
						v546 = lda_u32(v545, v497);
						v547 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v497, v65, v546);
						v549 = lda_u32(add64(v547, splat64(324u64 as u64)), v497);
						v551 = lda_u32(add64(v94, splat64(12u64 as u64)), v497);
						v555 = add_r(v549, mul_r(splat(128u32 as u32), add_r(mul_r(v551, splat(8u32 as u32)), splat(6u32 as u32))));
						(v566, v567) = (v497, splat(0u32 as u32));
						'l76: loop {
							'b86: {
								v568 = any(&v566);
								if v568 {
									v584 = clt_r(v567, splat(32u32 as u32));
									v585 = and_r(v566, v584);
									v586 = any(&v585);
									if v586 {
										v590 = lda_u32(add64(v88, splat64(32u64 as u64)), v585);
										v591 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v585, v65, v590);
										v592 = mul_r(splat(4u32 as u32), v567);
										v595 = add64(v591, cat_w(add_r(splat(344u32 as u32), v592), R([vdupq_n_u32(0); 1])));
										v596 = lda_u32(v545, v585);
										v597 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v585, v65, v596);
										v601 = lda_u32(add64(v597, cat_w(add_r(v555, v592), R([vdupq_n_u32(0); 1]))), v585);
										sta_u32(v595, v585, v601);
										v603 = bic_r(v585, v135);
										v604 = any(&v603);
										if v604 {
											v608 = bsl_r(v603, add_r(v567, splat(1u32 as u32)), v567);
											(v566, v567) = (v603, v608);
											continue 'l76;
										} else {
											break 'b86;
										}
									} else {
										break 'b86;
									}
								} else {
									break 'b86;
								}
							}
							v570 = bic_r(v497, v135);
							v571 = add64(v88, splat64(32u64 as u64));
							v572 = lda_u32(v571, v570);
							v573 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v570, v65, v572);
							v574 = (((base_on(&v570, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v575 = lda_u32(v571, v570);
							v576 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v570, v574, v575);
							v578 = lda_u64(add64(v576, splat64(24u64 as u64)), v570);
							v579 = (l64(v573)[first(&v570)] as u64);
							v580 = (l64(v578)[first(&v570)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v570, v579, v580);
							break 'b77;
						}
					} else {
						break 'b77;
					}
				}
				v558 = lda_u32(v139, v136);
				v562 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v558.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v563 = and_r(v136, v562);
				v564 = any(&v563);
				if v564 {
					v611 = add64(v88, splat64(0u64 as u64));
					v612 = lda_u32(v611, v563);
					v613 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v563, v65, v612);
					v615 = lda_u32(add64(v613, splat64(324u64 as u64)), v563);
					v617 = lda_u32(add64(v94, splat64(12u64 as u64)), v563);
					v621 = add_r(v615, mul_r(splat(128u32 as u32), add_r(mul_r(v617, splat(8u32 as u32)), splat(7u32 as u32))));
					(v624, v625) = (v563, splat(0u32 as u32));
					'l87: loop {
						'b94: {
							v626 = any(&v624);
							if v626 {
								v642 = clt_r(v625, splat(32u32 as u32));
								v643 = and_r(v624, v642);
								v644 = any(&v643);
								if v644 {
									v648 = lda_u32(add64(v88, splat64(36u64 as u64)), v643);
									v649 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v643, v65, v648);
									v650 = mul_r(splat(4u32 as u32), v625);
									v653 = add64(v649, cat_w(add_r(splat(344u32 as u32), v650), R([vdupq_n_u32(0); 1])));
									v654 = lda_u32(v611, v643);
									v655 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v643, v65, v654);
									v659 = lda_u32(add64(v655, cat_w(add_r(v621, v650), R([vdupq_n_u32(0); 1]))), v643);
									sta_u32(v653, v643, v659);
									v661 = bic_r(v643, v135);
									v662 = any(&v661);
									if v662 {
										v666 = bsl_r(v661, add_r(v625, splat(1u32 as u32)), v625);
										(v624, v625) = (v661, v666);
										continue 'l87;
									} else {
										break 'b94;
									}
								} else {
									break 'b94;
								}
							} else {
								break 'b94;
							}
						}
						v628 = bic_r(v563, v135);
						v629 = add64(v88, splat64(36u64 as u64));
						v630 = lda_u32(v629, v628);
						v631 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v628, v65, v630);
						v632 = (((base_on(&v628, (v65 as u64)) as u64)) as *const u64).read_unaligned();
						v633 = lda_u32(v629, v628);
						v634 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v628, v632, v633);
						v636 = lda_u64(add64(v634, splat64(24u64 as u64)), v628);
						v637 = (l64(v631)[first(&v628)] as u64);
						v638 = (l64(v636)[first(&v628)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v628, v637, v638);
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
		ia23630eaf9035730(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cd30643281a2aba(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `replace_rows_replace_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ceb8a3b242ca95f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		if131d38a3dba9d1b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cef173fa23c53a4(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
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
		v6 = (l64(a0)[first(&v1)] as u64);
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
				v24 = i169cb36a20f02523(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v15, v23);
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

/// `ch_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d757f88f06b2b3e(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v9: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b3: {
		v1 = k;
		v7 = 0u32;
		v9 = R([vdupq_n_u32(0); 1]);
		v20 = (((a0.wrapping_add(188u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		(((a3 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v28 = ief0feec27a8945a9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v20, a1, a2);
		v30 = cne_r(v28, splat(4294967295u32 as u32));
		v31 = and_r(v1, v30);
		v32 = any(&v31);
		if v32 {
			v34 = i440d407ab6ad1878(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v31, a0, v20, v28, 2u32);
			(((a3 as u64)) as *mut i64).write_unaligned((l64(v34)[last(&v31)] as i64));
			(v38, v39) = (v31, 1u32);
			break 'b3;
		} else {
			(v38, v39) = (v9, v7);
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v1, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = ief0feec27a8945a9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v40, a0, v22, a1, a2);
				v44 = bsl_r(v40, v43, v28);
				v46 = cne_r(v44, splat(4294967295u32 as u32));
				v47 = and_r(v40, v46);
				v48 = any(&v47);
				if v48 {
					v53 = i440d407ab6ad1878(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, a0, v22, v44, 2u32);
					(((a3 as u64)) as *mut i64).write_unaligned((l64(v53)[last(&v47)] as i64));
					v55 = bsl_r(v47, splat(4u32 as u32), splat(v39 as u32));
					v56 = orr_r(v38, v47);
					(v59, v60) = (v56, v55);
					break 'b9;
				} else {
					(v59, v60) = (v38, splat(v39 as u32));
					break 'b9;
				}
			}
			v61 = bic_r(v40, v59);
			v62 = any(&v61);
			if v62 {
				'b14: {
					v64 = ief0feec27a8945a9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v61, a0, v24, a1, a2);
					v65 = bsl_r(v61, v64, v44);
					v67 = cne_r(v65, splat(4294967295u32 as u32));
					v68 = and_r(v61, v67);
					v69 = any(&v68);
					if v69 {
						v72 = i440d407ab6ad1878(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v68, a0, v24, v65, 2u32);
						(((a3 as u64)) as *mut i64).write_unaligned((l64(v72)[last(&v68)] as i64));
						v74 = bsl_r(v68, splat(5u32 as u32), v60);
						v75 = orr_r(v59, v68);
						(v78, v79) = (v75, v74);
						break 'b14;
					} else {
						(v78, v79) = (v59, v60);
						break 'b14;
					}
				}
				v80 = bic_r(v61, v78);
				v81 = any(&v80);
				if v81 {
					v83 = ief0feec27a8945a9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v80, a0, v26, a1, a2);
					v85 = cne_r(v83, splat(4294967295u32 as u32));
					v86 = and_r(v80, v85);
					v87 = bsl_r(v86, splat(6u32 as u32), v79);
					v88 = orr_r(v78, v86);
					v89 = bic_r(v80, v88);
					v90 = bsl_r(v89, splat(0u32 as u32), v87);
					v51 = v90;
					break 'b8;
				} else {
					v51 = v79;
					break 'b8;
				}
			} else {
				v51 = v60;
				break 'b8;
			}
		} else {
			v51 = splat(v39 as u32);
			break 'b8;
		}
	}
	return v51;
}

/// `k0_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d978cd292d0ad2c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v97: R<1>;
	let mut v98: u32;
	let mut v92: bool;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v129: bool;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v156: R<2>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	'b5: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v26 = (l64(a0)[first(&v2)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v2, v28);
		v30 = (l64(a1)[first(&v2)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v2)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v2, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v42 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2);
				v43 = and_r(v42, splat(65535u32 as u32));
				v45 = ceq_r(v43, splat(42u32 as u32));
				v46 = and_r(v2, v45);
				v47 = bic_r(v2, v45);
				v48 = any(&v46);
				if v48 {
					v55 = lda_u64(add64(a0, splat64(168u64 as u64)), v46);
					v56 = cat_w(a2, R([vdupq_n_u32(0); 1]));
					v57 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v46, a0, a2);
					i07cbd5adc1dd9805(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v46, a1, 3u32, v55, v56, v57, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b11: {
				v61 = any(&v47);
				if v61 {
					'b14: {
						v64 = ceq_r(v43, splat(46u32 as u32));
						v65 = and_r(v47, v64);
						v66 = bic_r(v47, v64);
						v67 = any(&v65);
						if v67 {
							'b15: {
								v75 = add64(a0, splat64(16u64 as u64));
								v76 = lda_u64(v75, v65);
								v81 = add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v83 = lda_u32(add64(v76, v81), v65);
								v85 = ceq_r(v83, splat(0u32 as u32));
								v86 = and_r(v65, v85);
								v87 = any(&v86);
								if v87 {
									sta_u32(a3, v86, a2);
									(v97, v98) = (v86, 0u32);
									break 'b15;
								} else {
									(v97, v98) = (v7, v9);
									break 'b15;
								}
							}
							v99 = bic_r(v65, v97);
							v100 = any(&v99);
							if v100 {
								v103 = lda_u64(add64(a0, splat64(168u64 as u64)), v99);
								v104 = cat_w(a2, R([vdupq_n_u32(0); 1]));
								v105 = lda_u64(v75, v99);
								v107 = lda_u32(add64(v105, v81), v99);
								i07cbd5adc1dd9805(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v99, a1, 4u32, v103, v104, cat_w(v107, R([vdupq_n_u32(0); 1])), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
								(v90, v91) = (v98, v97);
								break 'b14;
							} else {
								(v90, v91) = (v98, v97);
								break 'b14;
							}
						} else {
							(v90, v91) = (v9, v7);
							break 'b14;
						}
					}
					v92 = any(&v66);
					if v92 {
						'b24: {
							v113 = ceq_r(v43, splat(44u32 as u32));
							v114 = and_r(v66, v113);
							v115 = bic_r(v66, v113);
							v116 = any(&v114);
							if v116 {
								'b25: {
									v119 = fla(cx.fp as u64 + 1280, 8);
									v120 = i1049a92f58293b73(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v114, a0, a2, v119);
									v122 = ceq_r(v120, R([vdupq_n_u32(0); 1]));
									v123 = and_r(v114, v122);
									v124 = any(&v123);
									if v124 {
										sta_u32(a3, v123, a2);
										v132 = bsl_r(v123, splat(1u32 as u32), splat(v90 as u32));
										v133 = orr_r(v91, v123);
										(v136, v137) = (v133, v132);
										break 'b25;
									} else {
										(v136, v137) = (v91, splat(v90 as u32));
										break 'b25;
									}
								}
								v138 = bic_r(v114, v136);
								v139 = any(&v138);
								if v139 {
									v142 = lda_u64(add64(a0, splat64(168u64 as u64)), v138);
									v143 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v144 = ld64n((cx.fp as u64 + 1280) as u64);
									i07cbd5adc1dd9805(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v138, a1, 5u32, v142, v143, v144, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									(v127, v128) = (v137, v136);
									break 'b24;
								} else {
									(v127, v128) = (v137, v136);
									break 'b24;
								}
							} else {
								(v127, v128) = (splat(v90 as u32), v91);
								break 'b24;
							}
						}
						v129 = any(&v115);
						if v129 {
							'b32: {
								v149 = ceq_r(v43, splat(43u32 as u32));
								v150 = and_r(v115, v149);
								v151 = bic_r(v115, v149);
								v152 = any(&v150);
								if v152 {
									v156 = lda_u64(add64(a0, splat64(168u64 as u64)), v150);
									i07cbd5adc1dd9805(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v150, a1, 6u32, v156, cat_w(a2, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									break 'b32;
								} else {
									break 'b32;
								}
							}
							v161 = any(&v151);
							if v161 {
								sta_u32(a3, v151, a2);
								v164 = bsl_r(v151, splat(2u32 as u32), v127);
								v165 = orr_r(v128, v151);
								(v70, v71) = (v165, v164);
								break 'b11;
							} else {
								(v70, v71) = (v128, v127);
								break 'b11;
							}
						} else {
							(v70, v71) = (v128, v127);
							break 'b11;
						}
					} else {
						(v70, v71) = (v91, splat(v90 as u32));
						break 'b11;
					}
				} else {
					(v70, v71) = (v7, splat(v9 as u32));
					break 'b11;
				}
			}
			v72 = bic_r(v2, v70);
			v73 = bsl_r(v72, splat(4294967295u32 as u32), v71);
			v52 = v73;
			break 'b5;
		} else {
			v50 = i7bfb9848e0336429(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v26, v30, a2, v35);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7da01aa309fb8cf5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i4bde60a055802403(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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


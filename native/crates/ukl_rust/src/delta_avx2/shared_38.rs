//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9db702c17d04c86a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v38: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = i7b3ab3aea877805d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
		v19 = add_r(v17, splat(v18 as u32));
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v29 = sub_r(splat(v27 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = i7b3ab3aea877805d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dc3657398a7d23a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v24: u32;
	let mut v30: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v72: u32;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: u64;
	let mut v80: u32;
	let mut v82: u32;
	let mut v85: u64;
	let mut v88: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v114: R<1>;
	let mut v91: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v111: u32;
	let mut v119: u32;
	let mut v123: u32;
	let mut v126: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: u64;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v153: R<2>;
	let mut v151: R<2>;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v161: u32;
	'b3: {
		v5 = k;
		v13 = 0u32;
		v24 = 4u32.wrapping_mul(a3);
		v30 = (((a1.wrapping_add((((44u32.wrapping_add(v24).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v36 = (((a1.wrapping_add((((60u32.wrapping_add(v24).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v38 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v39 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v36, v38, 4u32);
		v40 = (v39 as u32);
		v42 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v36, v38.wrapping_add(4u32), 4u32);
		v43 = (v42 as u32);
		v48 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v51 = v48.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v38);
		if ((4u32 < v51)) {
			v56 = 4u32;
			break 'b3;
		} else {
			v56 = v51;
			break 'b3;
		}
	}
	'b6: {
		v58 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v58 == 0u32)) {
			v72 = 0u32;
			break 'b6;
		} else {
			v64 = v40.wrapping_add(2u32.wrapping_mul(v58.wrapping_sub(1u32)));
			v66 = splat(if ((v64 < v43)) { u32::MAX } else { 0 });
			v67 = bic_r(v5, v66);
			v69 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v30, (if any(&v67) { v43 } else { v64 }), 2u32);
			v70 = (v69 as u32);
			v72 = v70;
			break 'b6;
		}
	}
	'b10: {
		v74 = v40.wrapping_add(2u32.wrapping_mul(v58));
		v76 = splat(if ((v74 < v43)) { u32::MAX } else { 0 });
		v77 = bic_r(v5, v76);
		v79 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v30, (if any(&v77) { v43 } else { v74 }), 2u32);
		v80 = (v79 as u32);
		v82 = v40.wrapping_add(2u32.wrapping_mul(v56));
		v85 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v72 < v80)) {
			(v88, v89, v90) = (v72, v13, splat(v72 as u32));
			'l9: loop {
				'b15: {
					v91 = v82.wrapping_add(v88);
					v93 = splat(if ((v91 < v43)) { u32::MAX } else { 0 });
					v94 = and_r(v5, v93);
					v95 = bic_r(v5, v93);
					v97 = if any(&v95) { v43 } else { (if any(&v94) { v91 } else { v89 }) };
					v98 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, splat64(a0 as u64), splat(v30 as u32), splat(v97 as u32), 8u32);
					v99 = orr_r(v98, splat64(9259542123273814144u64 as u64));
					v102 = sub64(v99, splat64(((v85 & ((!9259542123273814144u64)))) as u64));
					v104 = and_r(mvn_r(v98), splat64(v85 as u64));
					v106 = mvn_r(eor_r(v98, splat64(v85 as u64)));
					v110 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v104, and_r(v106, mvn_r(v102))));
					v111 = v80.wrapping_sub(v88);
					if ((v111 >= 8u32)) {
						v153 = v110;
						break 'b15;
					} else {
						v151 = and_r(v110, splat64(1u64.wrapping_shl(((8u32.wrapping_mul(v111) as u64)) as u32).wrapping_sub(1u64) as u64));
						v153 = v151;
						break 'b15;
					}
				}
				v155 = v153;
				v156 = { let w0 = l64(v155); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
				v158 = add_r(v90, (lo::<1, 2>(v156)));
				v159 = any(&v5);
				if v159 {
					v161 = v88.wrapping_add(8u32);
					if v159 {
						if ((v161 < v80)) {
							(v88, v89, v90) = (v161, v97, v158);
							continue 'l9;
						} else {
							v114 = v158;
							break 'b10;
						}
					} else {
						v114 = v158;
						break 'b10;
					}
				} else {
					v114 = v158;
					break 'b10;
				}
			}
		} else {
			v114 = splat(v72 as u32);
			break 'b10;
		}
	}
	'b16: {
		v119 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v123 = (v119.wrapping_shr(((v24.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v126 = v40.wrapping_add(2u32.wrapping_mul(v56.wrapping_sub(1u32)));
		v128 = splat(if ((v126 < v43)) { u32::MAX } else { 0 });
		v129 = bic_r(v5, v128);
		v131 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v30, (if any(&v129) { v43 } else { v126 }), 2u32);
		v133 = v82.wrapping_add(((v131 as u32)));
		v135 = add_r(splat(v133 as u32), mul_r(v114, splat(v123 as u32)));
		v137 = clt_r(v135, splat(v43 as u32));
		v138 = bic_r(v5, v137);
		v140 = (words1(bsl_r(v138, splat(v43 as u32), v135))[first(&v5) & 7] as u32);
		v141 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v30, v140, 8u32);
		if ((v123 >= 8u32)) {
			v169 = (!0u64);
			v176 = v169;
			break 'b16;
		} else {
			v174 = 1u64.wrapping_shl(((v123.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v176 = v174;
			break 'b16;
		}
	}
	return ((v141 & v176));
}

/// `enc_forms`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e6b8728cba7daaf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v25 = add64(a0, splat64(68u64 as u64));
				v26 = lda_u32(v25, v0);
				v28 = clt_r(a2, v26);
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(72u64 as u64)), v29);
					v39 = cne_r(v37, splat(1u32 as u32));
					v40 = bic_r(v29, v39);
					v41 = any(&v40);
					if v41 {
						v49 = lda_u32(v25, v40);
						v50 = ic38a317ea92a0941(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, a1, v49, a2);
						v52 = cne_r(v50, splat(0u32 as u32));
						v53 = bic_r(v40, v52);
						v55 = bsl_r(v40, bsl_r(v53, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
						(v44, v45) = (v29, v55);
						break 'b8;
					} else {
						(v44, v45) = (v29, splat(1u32 as u32));
						break 'b8;
					}
				} else {
					(v44, v45) = (v4, splat(v8 as u32));
					break 'b8;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v58 = lda_u32(v25, v46);
				v59 = add64(a0, splat64(80u64 as u64));
				v60 = lda_u32(v59, v46);
				v62 = cge_r(a2, add_r(v58, v60));
				v63 = v62;
				v64 = and_r(v46, v63);
				v65 = lda_u32(v25, v64);
				v66 = sub_r(a2, v65);
				v67 = lda_u32(v59, v64);
				v68 = sub_r(v66, v67);
				v70 = lda_u32(add64(a0, splat64(76u64 as u64)), v64);
				v73 = and_r(v62, cge_r(v68, v70));
				v74 = and_r(v46, v73);
				v75 = bsl_r(v74, splat(0u32 as u32), v45);
				v76 = orr_r(v44, v74);
				v77 = bic_r(v46, v76);
				v78 = bsl_r(v77, splat(1u32 as u32), v75);
				v34 = v78;
				break 'b5;
			} else {
				v34 = v45;
				break 'b5;
			}
		} else {
			v32 = i2b91e206a284762c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8955a00d9091ad(cx: Cx, k: R<1>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e9dcfc9885bd09f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `house_probe_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eb3f59b034d1fad(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v9: R<1>;
	let mut v42: u32;
	let mut v57: i64;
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
	let mut v89: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v115: R<1>;
	let mut v112: u32;
	let mut v113: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: u32;
	let mut v128: R<1>;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v132: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v157: u32;
	let mut v159: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v129: R<1>;
	let mut v169: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v171: R<1>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v172: u32;
	let mut v193: R<1>;
	let mut v196: u64;
	let mut v197: u32;
	let mut v203: u32;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v256: R<2>;
	let mut v258: u32;
	let mut v259: R<2>;
	let mut v271: R<2>;
	let mut v261: R<1>;
	let mut v262: u32;
	let mut v263: R<1>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v310: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v320: R<1>;
	let mut v275: u32;
	let mut v283: u32;
	let mut v321: R<2>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v284: u32;
	let mut v285: R<2>;
	let mut v289: u64;
	let mut v290: R<1>;
	let mut v327: u32;
	let mut v300: u32;
	v9 = k;
	v42 = 0u32;
	v57 = 0i64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(8704);
	v64 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a5, a3, a29);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v89 = a29.wrapping_sub(v73);
			v91 = ceq_r(a30, splat(0u32 as u32));
			v92 = and_r(v9, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v95 = a27.wrapping_add(0u64);
					v100 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v101 = (v89 >= v100);
					if v101 {
						v115 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v112 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v113 = (v112 != 0u32);
							if v113 {
								v128 = splat(if v113 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v124 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v126 = bsl_r(v92, splat(if ((v124 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
								v128 = v126;
								break 'b13;
							}
						}
						v129 = bsl_r(v92, v128, splat(if v101 { u32::MAX } else { 0 }));
						v115 = v129;
						break 'b8;
					}
				}
				v116 = v115;
				v117 = bic_r(v92, v116);
				v119 = (words1(bsl_r(v117, splat(0u32 as u32), splat(1u32 as u32)))[first(&v92) & 7] as u32);
				(((v95 as u64)) as *mut u32).write_unaligned(v119);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v106 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v107 = (v106 != 0u32);
		if v107 {
			return ;
		} else {
			v132 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v80 as u64) as *const u8, (v132 as u64) as *mut u8, 144);
			v134 = (cx.fp as u64).wrapping_add(30464);
			core::ptr::copy((v63 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
			v137 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, v134, v137);
			v139 = (((v80 as u64)) as *const u64).read_unaligned();
			v141 = v138.wrapping_add(((v139 as u64)));
			v143 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v63, v143);
			v146 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v63, v146);
			v149 = (((v141.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v151 = (((v141.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			v153 = splat(if ((v149 < v151)) { u32::MAX } else { 0 });
			v154 = bic_r(v9, v153);
			v155 = if any(&v154) { v151 } else { v149 };
			v157 = (((v147.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v159 = (((v147.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			v161 = splat(if ((v157 < v159)) { u32::MAX } else { 0 });
			v162 = bic_r(v9, v161);
			v163 = if any(&v162) { v159 } else { v157 };
			(v165, v166, v167, v168) = (v9, a30, splat(v42 as u32), splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v169 = any(&v165);
					if v169 {
						v175 = clt_r(v166, splat(v155 as u32));
						v176 = and_r(v165, v175);
						v177 = any(&v176);
						if v177 {
							v180 = (cx.fp as u64).wrapping_add(21000);
							v181 = (((v180 as u64)) as *const u32).read_unaligned();
							v182 = idcb99c3061b03eba(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v176, splat64(v63 as u64), splat64(v144 as u64), splat64(v147 as u64), splat(v163 as u32), v181, v166);
							v183 = v182;
							v184 = and_r(v176, v183);
							v185 = bic_r(v176, v183);
							v187 = bsl_r(v185, splat(0u32 as u32), bsl_r(v184, splat(1u32 as u32), v167));
							v189 = bsl_r(v176, add_r(v168, v187), v168);
							if v177 {
								v193 = bsl_r(v176, add_r(v166, splat(a31 as u32)), v166);
								(v165, v166, v167, v168) = (v176, v193, v187, v189);
								continue 'l14;
							} else {
								v171 = v189;
								break 'b19;
							}
						} else {
							v171 = v168;
							break 'b19;
						}
					} else {
						v171 = v168;
						break 'b19;
					}
				}
				'b24: {
					v172 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v171, a30, a31, a27);
					if v93 {
						v196 = a28.wrapping_add(0u64);
						v197 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v92, v147, v172);
						(((v196 as u64)) as *mut u32).write_unaligned(v197);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v203 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(v205, v206, v207, v208, v209, v210) = (v9, 0u32, splat(v42 as u32), splat(0u32 as u32), splat64(v57 as u64), splat(v42 as u32));
				'l25: loop {
					v211 = any(&v205);
					if v211 {
						v214 = splat(if ((v206 < v155)) { u32::MAX } else { 0 });
						v215 = and_r(v205, v214);
						v216 = any(&v215);
						if v216 {
							'b32: {
								v219 = add_r(splat(v206 as u32), a30);
								v220 = clt_r(v219, splat(v155 as u32));
								v221 = v220;
								v222 = and_r(v215, v221);
								v223 = any(&v222);
								if v223 {
									v226 = (cx.fp as u64).wrapping_add(21000);
									v227 = (((v226 as u64)) as *const u32).read_unaligned();
									v228 = idcb99c3061b03eba(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v222, splat64(v63 as u64), splat64(v144 as u64), splat64(v147 as u64), splat(v163 as u32), v227, v219);
									v229 = bsl_r(v222, v228, v220);
									v232 = v229;
									break 'b32;
								} else {
									v232 = v220;
									break 'b32;
								}
							}
							'b37: {
								v233 = v232;
								v234 = and_r(v215, v233);
								v235 = bic_r(v215, v233);
								v237 = bsl_r(v235, splat(0u32 as u32), bsl_r(v234, splat(1u32 as u32), v207));
								v238 = fla((cx.fp as u64).wrapping_add(28416), 8);
								v239 = fla((cx.fp as u64).wrapping_add(28672), 8);
								ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v215, v237, a30, a31, a27);
								v241 = fla((cx.fp as u64).wrapping_add(33280), 8);
								cpyb((cx.fp as u64).wrapping_add(28672), (cx.fp as u64).wrapping_add(33280), &v215, 8);
								cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(28672), &v215, 8);
								v244 = cne_r(v237, splat(0u32 as u32));
								v247 = and_r(v244, splat(if ((v203 != 4294967295u32)) { u32::MAX } else { 0 }));
								v248 = and_r(v215, v247);
								v249 = any(&v248);
								if v249 {
									'b39: {
										v251 = add_r(splat(v203 as u32), v208);
										v252 = ld_u32(((cx.fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
										v253 = add_r(v251, v252);
										if v249 {
											(v258, v259) = (0u32, v209);
											'l38: loop {
												v261 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v219));
												v262 = 8u32.wrapping_mul(v258);
												v263 = add_r(v261, splat(v262 as u32));
												v266 = ld_u64((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v248, v263), 1);
												v268 = bsl_w(v248, v266, v259);
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v248, splat64(v147 as u64), v253, splat(v258 as u32), v268);
												if v249 {
													v275 = v258.wrapping_add(1u32);
													if v249 {
														if ((v275 < 4u32)) {
															(v258, v259) = (v275, v268);
															continue 'l38;
														} else {
															v271 = v268;
															break 'b39;
														}
													} else {
														v271 = v268;
														break 'b39;
													}
												} else {
													v271 = v268;
													break 'b39;
												}
											}
										} else {
											v271 = v209;
											break 'b39;
										}
									}
									'b50: {
										if v249 {
											v283 = 0u32;
											'l49: loop {
												v284 = 4u32.wrapping_add(v283);
												v285 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v248, splat64(v141 as u64), v219, splat(v283 as u32));
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v248, splat64(v147 as u64), v253, splat(v284 as u32), v285);
												if v249 {
													v300 = v283.wrapping_add(1u32);
													if v249 {
														if ((v300 < 3u32)) {
															v283 = v300;
															continue 'l49;
														} else {
															break 'b50;
														}
													} else {
														break 'b50;
													}
												} else {
													break 'b50;
												}
											}
										} else {
											break 'b50;
										}
									}
									v289 = (((v147.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v290 = mul_r(splat(4u32 as u32), v253);
									{ let i = words1(v290); stj_u32(v248, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v289 as u64)).wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if99257bc265765b5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v248, splat64(v147 as u64), v253, splat((1i64 as i32) as u32));
									v256 = v271;
									break 'b37;
								} else {
									v256 = v209;
									break 'b37;
								}
							}
							'b46: {
								if v223 {
									v310 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v219)), splat(32u32 as u32));
									v312 = add64(splat64(v144 as u64), cat_w(v310, R([vdupq_n_u32(0); 1])));
									v313 = and_r(v222, v247);
									v314 = bic_r(v222, v247);
									v316 = bsl_r(v314, splat(0u32 as u32), bsl_r(v313, splat(1u32 as u32), v210));
									{ let i = words1(v310); stj_u32(v222, v316, |j| ((0u64.wrapping_add((v144 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v320 = v316;
									break 'b46;
								} else {
									v320 = v210;
									break 'b46;
								}
							}
							v321 = fla((cx.fp as u64).wrapping_add(28420), 8);
							v322 = ld_u32(((cx.fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
							v324 = bsl_r(v215, add_r(v208, v322), v208);
							if v216 {
								v327 = if any(&v215) { v206.wrapping_add(a31) } else { v206 };
								(v205, v206, v207, v208, v209, v210) = (v215, v327, v237, v324, v256, v320);
								continue 'l25;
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
	}
}

/// `order_rank_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ed7387d9228e00e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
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
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	v4 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v4, v82);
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
		v93 = and_r(v4, v92);
		v94 = bic_r(v4, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v107 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i7d8623f87fb9e900(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, v61, v64);
			v109 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v94, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v94, 144);
			v113 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v114 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, v113);
			v115 = ic3472fd33ad5fce3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106);
			v116 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v118 = (((cx.fp as u64).wrapping_add(20076).wrapping_add(first(&v94) as u64 * 144)) as *const u32).read_unaligned();
			v119 = i697a03356ec968d5(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106, v118, v75);
			v121 = add_r(v115, mul_r(splat(4u32 as u32), v119));
			v123 = add64(splat64(v114 as u64), cat_w(v121, R([vdupq_n_u32(0); 1])));
			v124 = fla((cx.fp as u64).wrapping_add(20012), 144);
			v125 = ld_u32(((cx.fp as u64).wrapping_add(20012)) as *const u8, iota(0), 144);
			{ let i = words1(v121); stj_u32(v94, add_r(v125, v75), |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f428abcdae97fe7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v63: bool;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = 0i64;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v15 = add64(a0, splat64(176u64 as u64));
				v16 = lda_u64(v15, v1);
				v18 = ne64(v16, splat64(0u64 as u64));
				v19 = and_r(v1, v18);
				v20 = any(&v19);
				if v20 {
					v26 = lda_u64(v15, v19);
					v27 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, v26, a1, a2);
					(v30, v31) = (v19, v27);
					break 'b6;
				} else {
					(v30, v31) = (v5, splat64(v7 as u64));
					break 'b6;
				}
			}
			v32 = bic_r(v1, v30);
			v33 = any(&v32);
			if v33 {
				'b13: {
					v35 = fla((cx.fp as u64).wrapping_add(7680), 80);
					v36 = fla((cx.fp as u64).wrapping_add(7168), 4);
					v37 = fla((cx.fp as u64).wrapping_add(7424), 1);
					v38 = fla((cx.fp as u64).wrapping_add(10240), 80);
					i5e0f162791a0b99f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, a0, a1, v36, v37);
					v40 = fla((cx.fp as u64).wrapping_add(29184), 80);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29184), &v32, 80);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v32, 80);
					v43 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
					v44 = v43;
					v45 = and_r(v32, v44);
					v46 = bic_r(v32, v44);
					v47 = any(&v45);
					if v47 {
						'b14: {
							v51 = lda_u32(add64(a0, splat64(192u64 as u64)), v45);
							v52 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(8 * r))));
							v53 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v45, a0, v51, v52);
							v54 = fla((cx.fp as u64).wrapping_add(19712), 80);
							v55 = (l64(a0)[first(&v45) & 7] as u64);
							v57 = eq64(a0, splat64(v55 as u64));
							v58 = bic_r(v45, v57);
							v59 = any(&v58);
							if v59 {
								i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v45, a0, v53);
								v66 = fla((cx.fp as u64).wrapping_add(31744), 80);
								cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(31744), &v45, 80);
								break 'b14;
							} else {
								i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v45, v55, v53);
								v70 = fla((cx.fp as u64).wrapping_add(31744), 80);
								cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(31744), &v45, 80);
								break 'b14;
							}
						}
						v73 = i06d8e9a095c818d0(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v45, v54, v52, a2);
						v62 = v73;
						break 'b13;
					} else {
						v62 = splat64(v7 as u64);
						break 'b13;
					}
				}
				'b17: {
					v63 = any(&v46);
					if v63 {
						v75 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(8 * r))));
						v76 = i06d8e9a095c818d0(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v46, v35, v75, a2);
						v77 = bsl_w(v46, v76, v62);
						v80 = v77;
						break 'b17;
					} else {
						v80 = v62;
						break 'b17;
					}
				}
				v81 = bsl_w(v32, v80, v31);
				v24 = v81;
				break 'b5;
			} else {
				v24 = v31;
				break 'b5;
			}
		} else {
			v22 = i37f5826b62f6cbaf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f4d85f2eb2da109(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v23: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<2>;
	let mut v139: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v171: R<1>;
	let mut v153: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v221: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v23 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v25 = (((a2 & 63u32)) as u64);
		v27 = add64(shr64(v23, (v25 as u32) % 64), splat64(1u64 as u64));
		v28 = { let w0 = l64(v27); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v30 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v28)));
		v36 = sub64(v23, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v30, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v25 as u32) % 64));
		v37 = add_r(splat(a2 as u32), v30);
		v38 = (18446744073709551614u64 as u32);
		v39 = add_r(v37, splat(v38 as u32));
		v40 = and_r(v39, splat(63u32 as u32));
		v43 = lo::<1, 2>(shrv64(v36, and_r(lo::<1, 2>(cat_w(v40, R([vdupq_n_u32(0); 1]))), splat(63))));
		v45 = add_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v43);
		v47 = clt_r(v40, splat(32u32 as u32));
		v48 = bic_r(v4, v47);
		v51 = bsl_r(v48, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v39, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v53 = add_r(v51, splat(((18446744073709551615u64 as u32)) as u32));
		v55 = and_r((lo::<1, 2>(v36)), v53);
		v58 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v61 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v58), 1);
		v66 = cne_r(and_r(ne64(and_r(v61, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v67 = and_r(v4, v66);
		v68 = bic_r(v4, v66);
		v69 = any(&v67);
		if v69 {
			v74 = i08d805556ce46720(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, add_r(a1, and_r((lo::<1, 2>(v61)), splat(v38 as u32))), v55);
			v75 = bsl_w(v67, v74, splat64(0u64 as u64));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v79 = any(&v68);
		if v79 {
			'b11: {
				v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, a1), 1);
				v84 = i4b953f0061a90d1f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v68, a0, a1, a2, a3);
				v85 = bsl_r(v68, v84, splat(0u32 as u32));
				v89 = cne_r(and_r(ceq_r(v83, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v90 = and_r(v68, v89);
				v91 = bic_r(v68, v89);
				v92 = any(&v90);
				if v92 {
					'b14: {
						v99 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v85), 1);
						v100 = bsl_r(v90, v99, splat(0u32 as u32));
						v102 = bsl_w(v90, cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v103 = add_r(a1, splat(4u32 as u32));
						v106 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v103), 1);
						v107 = bsl_r(v90, v106, splat(0u32 as u32));
						v111 = cne_r(and_r(ceq_r(v107, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v112 = and_r(v90, v111);
						v113 = bic_r(v90, v111);
						v114 = bsl_w(v112, v102, splat64(0u64 as u64));
						v115 = any(&v113);
						if v115 {
							'b17: {
								v129 = cne_r(and_r(ceq_r(v107, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v130 = and_r(v113, v129);
								v131 = bic_r(v113, v129);
								v134 = bsl_w(v130, sx64(v100), splat64(0u64 as u64));
								v135 = any(&v131);
								if v135 {
									'b19: {
										v145 = bsl_r(v131, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v107.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v148 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v145), 1);
										v149 = bsl_r(v131, v148, splat(0u32 as u32));
										if v135 {
											(v155, v156, v157, v158, v159, v160, v161, v162) = (v131, splat(0u32 as u32), v149, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), v13);
											'l18: loop {
												'b24: {
													v166 = cne_r(and_r(clt_r(v156, v157), splat(1)), splat((0i64 as i32) as u32));
													v167 = and_r(v155, v166);
													v168 = bic_r(v155, v166);
													v169 = any(&v167);
													if v169 {
														v177 = add_r(v156, R(core::array::from_fn(|r| vshlq_u32(sub_r(v157, v156).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v179 = bsl_r(v167, R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v158);
														v181 = add_r(add_r(v145, v179), splat(8u32 as u32));
														v184 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v167, v181), 1);
														v186 = and_r(cle_r(v184, a3), splat(1));
														v187 = add_r(v177, splat(1u32 as u32));
														v189 = cne_r(v186, splat((0i64 as i32) as u32));
														v190 = and_r(v167, v189);
														v191 = bic_r(v167, v189);
														v193 = bsl_r(v191, v156, bsl_r(v190, v187, v159));
														v195 = bsl_r(v191, v177, bsl_r(v190, v157, v160));
														v196 = bsl_r(v167, v193, v156);
														v197 = bsl_r(v167, v195, v157);
														(v200, v201, v202, v203, v204) = (v196, v197, v179, v193, v195);
														break 'b24;
													} else {
														(v200, v201, v202, v203, v204) = (v156, v157, v158, v159, v160);
														break 'b24;
													}
												}
												v205 = bsl_r(v168, v200, v161);
												v206 = orr_r(v162, v168);
												v207 = bic_r(v155, v206);
												v208 = any(&v207);
												if v208 {
													(v155, v156, v157, v158, v159, v160, v161, v162) = (v207, v200, v201, v202, v203, v204, v205, v206);
													continue 'l18;
												} else {
													v171 = v205;
													break 'b19;
												}
											}
										} else {
											v171 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v135 {
										v214 = add_r(add_r(v145, R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v217 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v214), 1);
										v221 = bsl_w(v131, orr_r(shl64(cat_w(v217, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v102), v134);
										v152 = v221;
										break 'b17;
									} else {
										v152 = v134;
										break 'b17;
									}
								} else {
									v152 = v134;
									break 'b17;
								}
							}
							v153 = bsl_w(v113, v152, v114);
							v138 = v153;
							break 'b14;
						} else {
							v138 = v114;
							break 'b14;
						}
					}
					v139 = bsl_w(v90, v138, splat64(0u64 as u64));
					v118 = v139;
					break 'b11;
				} else {
					v118 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v121 = ld_u64(base_on(&v91, 0u64.wrapping_add((a0 as u64))), ix_on(v91, v85), 1);
			v123 = bsl_w(v68, bsl_w(v91, v121, v118), v78);
			v95 = v123;
			break 'b8;
		} else {
			v95 = v78;
			break 'b8;
		}
	}
	return v95;
}

/// `src_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f5aec11f143f18d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i8a9c0ecf5897b6dc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `wv_held_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f61cf7067a55eb9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: i64;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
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
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v141: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: u32;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	'b5: {
		v2 = k;
		v18 = 0i64;
		v19 = (l64(a0)[first(&v2) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = (l64(a1)[first(&v2) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a2)[first(&v2) & 7] as u64);
		v30 = eq64(a2, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a3)[first(&v2) & 7] as u64);
		v35 = eq64(a3, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a4)[first(&v2) & 7] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a5)[first(&v2) & 7] as u64);
		v45 = eq64(a5, splat64(v43 as u64));
		v46 = bic_r(v2, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a6)[first(&v2) & 7] as u64);
		v50 = eq64(a6, splat64(v48 as u64));
		v51 = bic_r(v2, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			v58 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v60 = ceq_r(a9, splat(4294967295u32 as u32));
			v61 = and_r(v2, v60);
			v62 = bic_r(v2, v61);
			v63 = any(&v62);
			if v63 {
				'b8: {
					v69 = fla((cx.fp as u64).wrapping_add(9472), 352);
					v70 = fla((cx.fp as u64).wrapping_add(20736), 352);
					v71 = (l64(a0)[first(&v62) & 7] as u64);
					v73 = eq64(a0, splat64(v71 as u64));
					v74 = bic_r(v62, v73);
					v75 = any(&v74);
					if v75 {
						i83fa060f6a16bf69(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v62, a0, a9);
						v79 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b8;
					} else {
						i205733c755cb4a20(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v62, v71, a9);
						v83 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b8;
					}
				}
				'b11: {
					cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(20736), &v62, 352);
					v87 = fla((cx.fp as u64).wrapping_add(9772), 352);
					v89 = clt_r(v58, splat(2u32 as u32));
					v90 = bic_r(v62, v89);
					{ let i = words1(iota(0)); stj_u32(v62, bsl_r(v90, splat(2u32 as u32), v58), |j| (((cx.fp as u64).wrapping_add(9772)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v93 = fla((cx.fp as u64).wrapping_add(9752), 352);
					{ let i = words1(iota(0)); stj_u64(v62, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(9752)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v96 = cgt_r(v58, splat(0u32 as u32));
					v97 = and_r(v62, v96);
					v98 = any(&v97);
					if v98 {
						v100 = fla((cx.fp as u64).wrapping_add(9736), 352);
						v101 = i877e9b50ea62c46a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v97, a0, a1, a2, a3, a4, a5, a6, a7, a8, 0u32);
						{ let i = words1(iota(0)); stj_u64(v97, v101, |j| (((cx.fp as u64).wrapping_add(9736)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b14: {
					v106 = cgt_r(v58, splat(1u32 as u32));
					v107 = and_r(v62, v106);
					v108 = any(&v107);
					if v108 {
						v110 = fla((cx.fp as u64).wrapping_add(9744), 352);
						v111 = i877e9b50ea62c46a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v107, a0, a1, a2, a3, a4, a5, a6, a7, a8, 1u32);
						{ let i = words1(iota(0)); stj_u64(v107, v111, |j| (((cx.fp as u64).wrapping_add(9744)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b14;
					} else {
						break 'b14;
					}
				}
				v115 = ia4718eb63b0747b4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v62, v69);
				(v117, v118, v119, v120, v121) = (v62, v115, splat64(v18 as u64), v61, splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v122 = any(&v117);
						if v122 {
							v130 = cne_r(v118, splat(4294967295u32 as u32));
							v131 = and_r(v117, v130);
							v132 = any(&v131);
							if v132 {
								(v137, v138, v139, v140) = (v131, splat(2u32 as u32), splat(if true { u32::MAX } else { 0 }), v119);
								'l21: loop {
									'b26: {
										v141 = any(&v137);
										if v141 {
											v155 = and_r(clt_r(v138, v58), v139);
											v156 = and_r(v137, v155);
											v157 = any(&v156);
											if v157 {
												'b31: {
													v160 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v156, a0, a9, v118);
													v161 = fla((cx.fp as u64).wrapping_add(39680), 80);
													v162 = (l64(a0)[first(&v156) & 7] as u64);
													v164 = eq64(a0, splat64(v162 as u64));
													v165 = bic_r(v156, v164);
													v166 = any(&v165);
													if v166 {
														i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v156, a0, v160);
														v170 = fla((cx.fp as u64).wrapping_add(51712), 80);
														cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v156, 80);
														break 'b31;
													} else {
														i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v156, v162, v160);
														v174 = fla((cx.fp as u64).wrapping_add(51712), 80);
														cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v156, 80);
														break 'b31;
													}
												}
												v177 = i06d8e9a095c818d0(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v156, v161, v118, v138);
												v178 = bsl_w(v156, v177, v140);
												v179 = (words1(v138)[first(&v156) & 7] as u32);
												v180 = i877e9b50ea62c46a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v156, a0, a1, a2, a3, a4, a5, a6, a7, a8, v179);
												v182 = bsl_r(v156, eq64(v178, v180), v139);
												v183 = bic_r(v156, v120);
												v184 = any(&v183);
												if v184 {
													v187 = bsl_r(v183, add_r(v138, splat(1u32 as u32)), v138);
													(v137, v138, v139, v140) = (v183, v187, v182, v178);
													continue 'l21;
												} else {
													(v143, v144) = (v182, v178);
													break 'b26;
												}
											} else {
												(v143, v144) = (v139, v140);
												break 'b26;
											}
										} else {
											(v143, v144) = (v139, v140);
											break 'b26;
										}
									}
									v145 = bic_r(v131, v120);
									v146 = v143;
									v147 = and_r(v145, v146);
									v148 = bsl_r(v147, v118, v121);
									v149 = orr_r(v120, v147);
									v150 = bic_r(v131, v149);
									v151 = any(&v150);
									if v151 {
										v190 = ia4718eb63b0747b4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v150, v69);
										v191 = bsl_r(v150, v190, v118);
										(v117, v118, v119, v120, v121) = (v150, v191, v144, v149, v148);
										continue 'l15;
									} else {
										(v124, v125) = (v149, v148);
										break 'b20;
									}
								}
							} else {
								(v124, v125) = (v120, v121);
								break 'b20;
							}
						} else {
							(v124, v125) = (v120, v121);
							break 'b20;
						}
					}
					v126 = bic_r(v62, v124);
					v127 = bsl_r(v126, splat(4294967295u32 as u32), v125);
					v67 = v127;
					break 'b5;
				}
			} else {
				v67 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v65 = i04fcf8d9dc2e059a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v19, v23, v28, v33, v38, v43, v48, a7, a8, a9);
			v67 = v65;
			break 'b5;
		}
	}
	return v67;
}

/// `k0_args`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f9b6532c8ab2133(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v51: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(32u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = if5905a162296b0ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v11 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i5eefe1268527d1d8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, splat64(a0 as u64), v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v52 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i4d2143a46b97d1e5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, splat64(a1 as u64), 2u32, splat64(v51 as u64), v52, v53, v54, v57, cat_w(v24, R([vdupq_n_u32(0); 1])));
							v60 = i9feb4b01e408738a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, splat64(a0 as u64), splat64(a1 as u64), v24, splat64(a5 as u64));
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = i329adc3f9a760a2a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, splat64(a0 as u64), a4, v24);
						v75 = bsl_r(v71, v74, v24);
						(v23, v24, v25, v26, v27) = (v71, v75, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `ukl_sg_inclusive_sum_ref`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fa451395d682382(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: R<1>;
	let mut v8: u32;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	v0 = k;
	v4 = 0u32;
	(v7, v8, v9) = (a0, 1u32, splat(v4 as u32));
	'l1: loop {
		v10 = { let v = words1(v7); let l = words1(splat(v8 as u32)); let b = bits(&v0); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
		v11 = iota(cx.lid0 % 32);
		v13 = cge_r(v11, splat(v8 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v17 = bsl_r(v15, v7, bsl_r(v14, v10, v9));
		v19 = cge_r(a1, splat(v8 as u32));
		v20 = and_r(v0, v19);
		v22 = bsl_r(v20, add_r(v7, v17), v7);
		v23 = any(&v0);
		if v23 {
			v25 = v8.wrapping_shl(1u32 as u32);
			if v23 {
				if ((v25 < 8u32)) {
					(v7, v8, v9) = (v22, v25, v17);
					continue 'l1;
				} else {
					return v22;
				}
			} else {
				return v22;
			}
		} else {
			return v22;
		}
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_join_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2f2dde74903810e1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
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
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v171: R<2>;
	let mut v173: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v11, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v11, v103);
		v105 = bic_r(v11, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i0d44c202ff2ec7f0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v119, v125, v122, v86, v126, 2u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v149 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v148);
				v150 = (cx.fp as u64).wrapping_add(22528);
				i25af0ca7ff695dab(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v72, v139, v142, 8u32, v144, v146, v149);
				v152 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 56);
				core::ptr::copy((v150 as u64) as *const u8, (v136 as u64) as *mut u8, 56);
				v156 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v156);
				v159 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v159);
				v161 = (((v123 as u64)) as *const u32).read_unaligned();
				v162 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v161);
				v163 = (((v137 as u64)) as *const u32).read_unaligned();
				v164 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v163);
				v165 = id4596546f123f588(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v119, v157, v160, v162, v164, v136, v122, v86, v127, 2u32);
				v167 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v86), splat(3u32 as u32))));
				v173 = add64(splat64(v122 as u64), cat_w(v171, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v171); stj_u32(v132, orr_r(splat(536870912u32 as u32), v165), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2f4349b477161cc0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v26: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: u8;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: u8;
	let mut v59: u32;
	let mut v64: u32;
	let mut v66: R<2>;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, 0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v36 = clt_r(a1, splat(8u32 as u32));
						v37 = bic_r(v21, v36);
						v40 = clt_r(splat(v22 as u32), bsl_r(v37, splat(8u32 as u32), a1));
						v41 = and_r(v21, v40);
						v42 = any(&v41);
						if v42 {
							v45 = v23;
							v46 = bic_r(v41, v45);
							v50 = (((base_on(&v46, (a0.wrapping_add(((48u32.wrapping_add(v22) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v54 = bsl_r(v41, orr_r(v23, ceq_r(splat(((v50 as u32)) as u32), a2)), v23);
							v55 = bic_r(v41, v13);
							v56 = any(&v55);
							if v56 {
								v59 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v55, v59, v54);
								continue 'l3;
							} else {
								v26 = v54;
								break 'b9;
							}
						} else {
							v26 = v23;
							break 'b9;
						}
					} else {
						v26 = v23;
						break 'b9;
					}
				}
				'b14: {
					v28 = ceq_r(v26, R([vdupq_n_u32(0); 2]));
					v29 = bic_r(v14, v28);
					v31 = (((base_on(&v29, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v31 as u32)) == 0u32)) {
						v64 = 1u32;
						break 'b14;
					} else {
						v64 = 0u32;
						break 'b14;
					}
				}
				v66 = bsl_r(v14, bsl_r(v29, splat(v64 as u32), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v66;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `wv_adder`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2f4dd418370a44fe(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v32: R<2>;
	let mut v55: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27) = (v1, 0u32, splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(splat(v25 as u32), v22);
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = if22de45d850b7652(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v30, v31) = (v50, v49);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v1, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2fef7dcd01862a02(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = ic4256cba8748c470(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2ff92641cc42540f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `probe_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3009caa4533308c1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<4>;
	'b4: {
		v3 = k;
		v17 = 0u64;
		v18 = 0u32;
		v19 = false;
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v3, a1, splat64(v17 as u64), splat(v18 as u32), splat(v18 as u32), splat(v18 as u32), splat(if v19 { u32::MAX } else { 0 }), splat64(0u64 as u64));
			'l3: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = fla((cx.fp as u64).wrapping_add(6912), 80);
							v48 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v49 = (l64(a0)[first(&v43) & 7] as u64);
							v51 = eq64(a0, splat64(v49 as u64));
							v52 = bic_r(v43, v51);
							v53 = any(&v52);
							if v53 {
								i4645fe5f6341f6c1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v43, a0, v32);
								v57 = fla((cx.fp as u64).wrapping_add(22016), 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v43, 80);
								break 'b11;
							} else {
								i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v43, v49, v32);
								v61 = fla((cx.fp as u64).wrapping_add(22016), 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v43, 80);
								break 'b11;
							}
						}
						'b14: {
							cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v43, 80);
							v66 = ld_u64(((cx.fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
							v68 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(44u64)) as *const u8, iota(0), 80);
							v70 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v72 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v74 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
							v75 = bsl_w(v43, v66, v33);
							v76 = bsl_r(v43, v68, v34);
							v77 = bsl_r(v43, v70, v35);
							v78 = bsl_r(v43, v72, v36);
							v79 = bsl_r(v43, v74, v37);
							v81 = and_r((lo::<2, 4>(a2)), splat(15u32 as u32));
							v82 = v79;
							v83 = and_r(v43, v82);
							v84 = bic_r(v43, v82);
							v85 = cgt_r(a3, splat(0u32 as u32));
							v86 = v85;
							v87 = and_r(v83, v86);
							v92 = lda_u64(add64(v75, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v81)), R([vdupq_n_u32(0); 2]))), v87);
							v95 = and_r(and_r(v85, ne64(v92, splat64(0u64 as u64))), splat(1));
							v96 = any(&v84);
							if v96 {
								v98 = i409e18fdd79b925a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v84, v47, a2, a3);
								v100 = bsl_r(v84, and_r(v98, splat(1)), v95);
								v103 = v100;
								break 'b14;
							} else {
								v103 = v95;
								break 'b14;
							}
						}
						v105 = cne_r(v103, R([vdupq_n_u32(0); 2]));
						v106 = bic_r(v43, v105);
						v111 = bsl_w(v43, add64(v38, bsl_w(v106, cat_w(sub_r(v77, v76), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v38);
						(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v78, v75, v76, v77, v78, v79, v111);
						continue 'l3;
					} else {
						v29 = v38;
						break 'b4;
					}
				} else {
					v29 = v38;
					break 'b4;
				}
			}
		} else {
			v27 = i08235f04b1fcdab6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, a1, a2, a3);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `own_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i306586942c560146(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v24: R<4>;
	let mut v26: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v39: u32;
	let mut v44: R<4>;
	v3 = k;
	v13 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = fla((cx.fp as u64).wrapping_add(7168), 248);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(7176), 248);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(7184), 248);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v3, splat(((v26 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(7188), 248);
	v30 = fla((cx.fp as u64).wrapping_add(15104), 64);
	ief1b1165bfe1b058(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a1, splat(v13 as u32));
	v32 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(28672), &v3, 64);
	v35 = ld_u32(((cx.fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words2(iota(0)); stj_u32(v3, v35, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(7192), 248);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u8(v3, and_r(splat(if ((v39 != 0u32)) { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), [(a0 as u64); 8], &v3, 216);
	v44 = fla((cx.fp as u64).wrapping_add(17408), 248);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(7168), &v3, 248);
	return ;
}

/// `rl_head`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3066c8d1c17e1c2f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					v61 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `rel_create`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i309dc7e81f24dae9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<4>, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v58: u32;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v94: R<2>;
	let mut v98: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i0ea8af255f7529e4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (cx.fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words2(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				{ let i = words2(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words2(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				{ let i = words2(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words2(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i8e1b34ae76dd5331(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			iea5a21932b0b1a78(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i12fd8080b015acc9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i30c6d054b2b5a638(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31538c793a1336ef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v34: u32;
	let mut v31: u32;
	let mut v32: u32;
	'b5: {
		v1 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			'b6: {
				v19 = i0fa77283a09b995e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, a3);
				v21 = (v19.wrapping_shr(32u64 as u32) as u32);
				v23 = i34dfa6362e029765(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, v21, ((v19 as u32)), 0u32, 1u32, a3);
				if ((v23 < 1u32)) {
					v31 = 1u32;
					break 'b6;
				} else {
					v31 = v23;
					break 'b6;
				}
			}
			v32 = i121fdb7be61f6581(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, v31);
			v34 = v32;
			break 'b5;
		} else {
			v26 = i2e02b9bbbc8d9ff5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v27 = i121fdb7be61f6581(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, v26);
			v34 = v27;
			break 'b5;
		}
	}
	return v34;
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i315987a89fa50570(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = if2d1f7700a1a9fc2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i6b3dd00495345690(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = i50ff2b5b950ca891(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words2(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v55 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v56 = i88d8731d7af0c849(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = i7ba9930abef8dc61(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 2])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `rx_feed`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3171a6c4310bdb0a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) {
	let mut v10: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v107: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v173: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v201: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v220: R<2>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v244: bool;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v268: bool;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v283: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v303: bool;
	'b3: {
		v10 = k;
		v33 = add64(a0, splat64(40u64 as u64));
		v34 = lda_u32(v33, v10);
		v36 = ceq_r(v34, splat(0u32 as u32));
		v37 = and_r(v10, v36);
		v38 = bic_r(v10, v36);
		v39 = any(&v37);
		if v39 {
			i07d95fe58695c361(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v37, a0, a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v44 = any(&v38);
	if v44 {
		'b8: {
			v47 = ceq_r(v34, splat(1u32 as u32));
			v48 = and_r(v38, v47);
			v49 = bic_r(v38, v47);
			v50 = any(&v48);
			if v50 {
				v53 = add64(a0, splat64(56u64 as u64));
				v54 = cge_r(a1, splat(48u32 as u32));
				v57 = and_r(and_r(v54, cle_r(a1, splat(57u32 as u32))), splat(1));
				v58 = lda_u32(v53, v48);
				sta_u32(v53, v48, orr_r(v58, v57));
				sta_u32(v33, v48, splat(0u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v64 = any(&v49);
		if v64 {
			'b13: {
				v66 = ceq_r(v34, splat(2u32 as u32));
				v69 = and_r(v66, ceq_r(a1, splat(63u32 as u32)));
				v70 = and_r(v49, v69);
				v71 = bic_r(v49, v69);
				v72 = any(&v70);
				if v72 {
					sta_u32(v33, v70, splat(3u32 as u32));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v78 = any(&v71);
			if v78 {
				'b18: {
					v80 = ceq_r(v34, splat(3u32 as u32));
					v83 = and_r(v80, ceq_r(a1, splat(80u32 as u32)));
					v84 = and_r(v71, v83);
					v85 = bic_r(v71, v83);
					v86 = any(&v84);
					if v86 {
						sta_u32(v33, v84, splat(4u32 as u32));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v92 = any(&v85);
				if v92 {
					'b23: {
						v94 = ceq_r(v34, splat(4u32 as u32));
						v95 = orr_r(v80, v94);
						v98 = and_r(v95, ceq_r(a1, splat(60u32 as u32)));
						v99 = and_r(v85, v98);
						v100 = bic_r(v85, v98);
						v101 = any(&v99);
						if v101 {
							sta_u32(v33, v99, splat(5u32 as u32));
							break 'b23;
						} else {
							break 'b23;
						}
					}
					v107 = any(&v100);
					if v107 {
						'b28: {
							v111 = orr_r(orr_r(v66, v80), v94);
							v112 = and_r(v100, v111);
							v113 = bic_r(v100, v111);
							v114 = any(&v112);
							if v114 {
								i07d95fe58695c361(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v112, a0, a1);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						v120 = any(&v113);
						if v120 {
							'b33: {
								v122 = ceq_r(v34, splat(5u32 as u32));
								v123 = ceq_r(a1, splat(61u32 as u32));
								v125 = orr_r(v123, ceq_r(a1, splat(33u32 as u32)));
								v126 = ceq_r(a1, splat(62u32 as u32));
								v129 = and_r(v122, orr_r(v125, v126));
								v130 = and_r(v113, v129);
								v131 = bic_r(v113, v129);
								v132 = any(&v130);
								if v132 {
									sta_u32(v33, v130, splat(0u32 as u32));
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v138 = any(&v131);
							if v138 {
								'b40: {
									v140 = v122;
									v141 = and_r(v131, v140);
									v142 = bic_r(v131, v140);
									v143 = any(&v141);
									if v143 {
										'b41: {
											sta_u32(v33, v141, splat(6u32 as u32));
											v147 = fla((cx.fp as u64).wrapping_add(4352), 40);
											cpy(at((cx.fp as u64).wrapping_add(4352), iota(0), 40), l64(a2), &v141, 24);
											v149 = fla((cx.fp as u64).wrapping_add(4376), 40);
											v151 = lda_u32(add64(a2, splat64(8u64 as u64)), v141);
											{ let i = words2(iota(0)); stj_u32(v141, v151, |j| (((cx.fp as u64).wrapping_add(4376)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v153 = fla((cx.fp as u64).wrapping_add(4380), 40);
											{ let i = words2(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4380)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v155 = fla((cx.fp as u64).wrapping_add(4384), 40);
											{ let i = words2(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4384)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v157 = fla((cx.fp as u64).wrapping_add(4388), 40);
											{ let i = words2(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4388)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v159 = fla((cx.fp as u64).wrapping_add(5632), 40);
											cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(4352), &v141, 40);
											v161 = fla((cx.fp as u64).wrapping_add(1536), 40);
											cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v141, 40);
											cpy(l64(a0), at((cx.fp as u64).wrapping_add(1536), iota(0), 40), &v141, 40);
											v164 = add64(a0, splat64(60u64 as u64));
											sta_u32(v164, v141, splat(1u32 as u32));
											v166 = lda_u32(v164, v141);
											v167 = cne_r(v166, splat(0u32 as u32));
											v168 = v167;
											v169 = and_r(v141, v168);
											v170 = any(&v169);
											if v170 {
												v175 = i0802cc2f499376a6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v169, a0);
												v178 = bsl_r(v169, ceq_r(v175, a1), v167);
												v181 = v178;
												break 'b41;
											} else {
												v181 = v167;
												break 'b41;
											}
										}
										sta_u32(v164, v141, and_r(v181, splat(1)));
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v173 = any(&v142);
								if v173 {
									'b48: {
										v185 = ceq_r(v34, splat(6u32 as u32));
										v187 = and_r(v185, v126);
										v188 = and_r(v142, v187);
										v189 = bic_r(v142, v187);
										v190 = any(&v188);
										if v190 {
											'b49: {
												v194 = lda_u32(add64(a0, splat64(60u64 as u64)), v188);
												v195 = cne_r(v194, splat(0u32 as u32));
												v196 = v195;
												v197 = and_r(v188, v196);
												v198 = any(&v197);
												if v198 {
													v203 = i0802cc2f499376a6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v197, a0);
													v205 = bsl_r(v197, ceq_r(v203, splat((-1i64 as i32) as u32)), v195);
													v208 = v205;
													break 'b49;
												} else {
													v208 = v195;
													break 'b49;
												}
											}
											'b56: {
												v209 = v208;
												v210 = and_r(v188, v209);
												v211 = add64(a0, splat64(52u64 as u64));
												v212 = lda_u32(v211, v210);
												v215 = and_r(v208, ceq_r(v212, splat(4294967295u32 as u32)));
												v216 = and_r(v188, v215);
												v217 = any(&v216);
												if v217 {
													v220 = lda_u32(add64(a0, splat64(48u64 as u64)), v216);
													sta_u32(v211, v216, v220);
													break 'b56;
												} else {
													break 'b56;
												}
											}
											v224 = add64(a0, splat64(48u64 as u64));
											v225 = lda_u32(v224, v188);
											sta_u32(v224, v188, add_r(v225, splat(1u32 as u32)));
											sta_u32(v33, v188, splat(0u32 as u32));
											break 'b48;
										} else {
											break 'b48;
										}
									}
									v201 = any(&v189);
									if v201 {
										'b59: {
											v230 = v185;
											v231 = and_r(v189, v230);
											v232 = bic_r(v189, v230);
											v233 = any(&v231);
											if v233 {
												'b60: {
													v236 = add64(a0, splat64(60u64 as u64));
													v237 = lda_u32(v236, v231);
													v238 = cne_r(v237, splat(0u32 as u32));
													v239 = v238;
													v240 = and_r(v231, v239);
													v241 = any(&v240);
													if v241 {
														v246 = i0802cc2f499376a6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, a0);
														v249 = bsl_r(v240, ceq_r(v246, a1), v238);
														v252 = v249;
														break 'b60;
													} else {
														v252 = v238;
														break 'b60;
													}
												}
												sta_u32(v236, v231, and_r(v252, splat(1)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v244 = any(&v232);
										if v244 {
											'b65: {
												v256 = ceq_r(v34, splat(7u32 as u32));
												v259 = and_r(v256, ceq_r(a1, splat(94u32 as u32)));
												v260 = and_r(v232, v259);
												v261 = bic_r(v232, v259);
												v262 = any(&v260);
												if v262 {
													sta_u32(v33, v260, splat(8u32 as u32));
													break 'b65;
												} else {
													break 'b65;
												}
											}
											v268 = any(&v261);
											if v268 {
												'b70: {
													v271 = orr_r(v256, ceq_r(v34, splat(8u32 as u32)));
													v274 = and_r(v271, ceq_r(a1, splat(93u32 as u32)));
													v275 = and_r(v261, v274);
													v276 = bic_r(v261, v274);
													v277 = any(&v275);
													if v277 {
														sta_u32(v33, v275, splat(9u32 as u32));
														break 'b70;
													} else {
														break 'b70;
													}
												}
												v283 = any(&v276);
												if v283 {
													'b75: {
														v286 = ceq_r(v34, splat(10u32 as u32));
														v287 = and_r(v276, v286);
														v288 = bic_r(v276, v286);
														v289 = any(&v287);
														if v289 {
															v292 = add64(a0, splat64(56u64 as u64));
															v293 = cge_r(a1, splat(48u32 as u32));
															v296 = and_r(and_r(v293, cle_r(a1, splat(57u32 as u32))), splat(1));
															v297 = lda_u32(v292, v287);
															sta_u32(v292, v287, orr_r(v297, v296));
															sta_u32(v33, v287, splat(9u32 as u32));
															break 'b75;
														} else {
															break 'b75;
														}
													}
													v303 = any(&v288);
													if v303 {
														i38a59dffc467ee08(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v288, a0, a1);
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
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3181bce9599a9230(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3197ebd1058b841f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b7: {
		v0 = k;
		v14 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 17u32)) {
			v17 = i3e4e459e95137c2d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v22 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 < v22)) {
				v35 = v17;
				break 'b7;
			} else {
				v35 = v22;
				break 'b7;
			}
		} else {
			v25 = i772d453434a18546(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v30 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 < v30)) {
				v35 = v25;
				break 'b7;
			} else {
				v35 = v30;
				break 'b7;
			}
		}
	}
	return v35;
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31aa70cc8c014511(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v11: i64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = idd35c0d974ecc5dc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i7e37d714eba3dd51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = i8ce294c2d4db2b58(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = i8cde38733617405d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, v28, a1);
			v31 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 2]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<2, 4>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<2, 4>(cat_w(v33, R([vdupq_n_u32(0); 2]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `rl_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31b05b456dad48e1(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v30: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23) = (0u32, v6, v11);
					'l6: loop {
						'b10: {
							v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v30 == a1)) {
								v40 = orr_r(v22, v1);
								(v43, v44) = (v40, v21);
								break 'b10;
							} else {
								(v43, v44) = (v22, v23);
								break 'b10;
							}
						}
						v45 = bic_r(v1, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v21.wrapping_add(1u32);
							if v46 {
								v51 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v48 < v51)) {
									(v21, v22, v23) = (v48, v43, v44);
									continue 'l6;
								} else {
									(v33, v34) = (v43, v44);
									break 'b7;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b7;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v6, v11);
					break 'b7;
				}
			}
			v35 = bic_r(v1, v33);
			v36 = if any(&v35) { 4294967295u32 } else { v34 };
			v19 = v36;
			break 'b3;
		}
	}
	return v19;
}

/// `layer_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31b08881b6f0db7c(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v6: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = i803aa747e981cb81(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `src_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31bd9219138ce333(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v30: R<4>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: u32;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v60: u64;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: u32;
	let mut v67: R<4>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v75: R<4>;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v86: u32;
	let mut v90: R<4>;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: R<2>;
	let mut v97: u32;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: bool;
	let mut v118: R<4>;
	let mut v123: u32;
	let mut v126: u32;
	v6 = k;
	v21 = fla((cx.fp as u64).wrapping_add(6400), 216);
	cpy(at((cx.fp as u64).wrapping_add(6400), iota(0), 216), [(a0 as u64); 8], &v6, 176);
	v23 = fla((cx.fp as u64).wrapping_add(6584), 216);
	v25 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v25);
	{ let i = words2(iota(0)); stj_u64(v6, splat64(v26.wrapping_add(432u64) as u64), |j| (((cx.fp as u64).wrapping_add(6584)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	if a3 {
		v30 = fla((cx.fp as u64).wrapping_add(6576), 216);
		v32 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v33 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v32);
		{ let i = words2(iota(0)); stj_u64(v6, splat64(v33 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v35 = fla((cx.fp as u64).wrapping_add(6592), 216);
		v36 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		{ let i = words2(iota(0)); stj_u64(v6, add64(v36, splat64(344u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(6608), 216);
		v40 = (((a2 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v6, splat(v40 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v42 = fla((cx.fp as u64).wrapping_add(6612), 216);
		v43 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		v45 = lda_u32(add64(v43, splat64(336u64 as u64)), v6);
		v47 = lda_u32(add64(v43, splat64(332u64 as u64)), v6);
		v49 = clt_r(v45, v47);
		v50 = bic_r(v6, v49);
		{ let i = words2(iota(0)); stj_u32(v6, bsl_r(v50, v47, v45), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v53 = fla((cx.fp as u64).wrapping_add(6600), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v55 = fla((cx.fp as u64).wrapping_add(6604), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v57 = fla((cx.fp as u64).wrapping_add(19968), 216);
		cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
		return ;
	} else {
		'b5: {
			v60 = (cx.fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v60 as u64) as *mut u8, 20);
			v62 = fla((cx.fp as u64).wrapping_add(6576), 216);
			{ let i = words2(iota(0)); stj_u64(v6, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v64 = fla((cx.fp as u64).wrapping_add(6600), 216);
			v65 = (((v60 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v6, splat(v65 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v67 = fla((cx.fp as u64).wrapping_add(6604), 216);
			v68 = (cx.fp as u64).wrapping_add(13316);
			v69 = (((v68 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v6, splat(v69 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v71 = fla((cx.fp as u64).wrapping_add(6608), 216);
			v72 = (cx.fp as u64).wrapping_add(13320);
			v73 = (((v72 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v6, splat(v73 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v75 = fla((cx.fp as u64).wrapping_add(6592), 216);
			v76 = (((v60 as u64)) as *const u32).read_unaligned();
			v77 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v76);
			v78 = (((v60 as u64)) as *const u32).read_unaligned();
			v79 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v78);
			v81 = (((v79.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v81 == 810440018u32)) {
				v86 = 344u32;
				break 'b5;
			} else {
				v86 = 432u32;
				break 'b5;
			}
		}
		'b9: {
			{ let i = words2(iota(0)); stj_u64(v6, splat64(v77.wrapping_add(((v86 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6612), 216);
			{ let i = words2(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v92 = (((v60 as u64)) as *const u32).read_unaligned();
			v93 = (((v68 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v93)) {
				(v96, v97) = (splat(v92 as u32), 0u32);
				'l8: loop {
					v98 = fla((cx.fp as u64).wrapping_add(14592), 80);
					v99 = fla((cx.fp as u64).wrapping_add(17152), 80);
					i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v96);
					v101 = fla((cx.fp as u64).wrapping_add(35840), 80);
					cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(35840), &v6, 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(17152), &v6, 80);
					v105 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v107 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v109 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v110 = sub_r(v107, v105);
					v111 = i73dc42a164bd9452(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, v98);
					v112 = add_r(v110, v111);
					v113 = ld_u32(((cx.fp as u64).wrapping_add(6612)) as *const u8, iota(0), 216);
					{ let i = words2(iota(0)); stj_u32(v6, add_r(v113, v112), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					v116 = any(&v6);
					if v116 {
						v123 = v97.wrapping_add(1u32);
						if v116 {
							v126 = (((v68 as u64)) as *const u32).read_unaligned();
							if ((v123 < v126)) {
								(v96, v97) = (v109, v123);
								continue 'l8;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
			} else {
				break 'b9;
			}
		}
		v118 = fla((cx.fp as u64).wrapping_add(19968), 216);
		cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
		return ;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i32bc5aa2c6c86453(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v2: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: R<2>;
	let mut v77: R<4>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = a3.wrapping_shl(12u32 as u32);
			v63 = v60;
			break 'b6;
		} else {
			v63 = 0u32;
			break 'b6;
		}
	}
	'b11: {
		if v58 {
			v65 = v35.wrapping_sub(v63);
			if ((4096u32 < v65)) {
				v69 = 4096u32;
				break 'b11;
			} else {
				v69 = v65;
				break 'b11;
			}
		} else {
			v69 = v35;
			break 'b11;
		}
	}
	v70 = v63.checked_div(128u32).unwrap_or(0);
	v76 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), splat(v70 as u32)), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v77 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words2(iota(0)); stj_u32(v2, v48, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, splat(v63 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, splat(v69 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `merge_segments_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i330d1b2016744be2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<4>;
	let mut v70: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: u64;
	let mut v151: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: R<4>;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v173: u32;
	let mut v176: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 7] as u64);
				v71 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v84, v85) = (0u32, splat(v45 as u32));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v115, 176);
								v148 = fla((cx.fp as u64).wrapping_add(34816), 216);
								v149 = (l64(v146)[first(&v115) & 7] as u64);
								i45df7419d53e68e4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v142, v145, false);
								v151 = (cx.fp as u64).wrapping_add(66560);
								cpy(at((cx.fp as u64).wrapping_add(34816), iota(0), 216), [(v151 as u64); 8], &v115, 216);
								v154 = ld_u32(((cx.fp as u64).wrapping_add(34816).wrapping_add(212u64)) as *const u8, iota(0), 216);
								v155 = bsl_r(v115, v154, v85);
								v156 = fla((cx.fp as u64).wrapping_add(41728), 64);
								v157 = v142.wrapping_add(4u64);
								v158 = (((v157 as u64)) as *const u32).read_unaligned();
								v159 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v158);
								v160 = (words2(v155)[first(&v115) & 7] as u32);
								v161 = fla((cx.fp as u64).wrapping_add(43776), 64);
								icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v159, v160);
								v163 = (cx.fp as u64).wrapping_add(49664);
								cpy(at((cx.fp as u64).wrapping_add(43776), iota(0), 64), [(v163 as u64); 8], &v115, 64);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v166 = (((v157 as u64)) as *const u32).read_unaligned();
								v167 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v166);
								(v170, v171) = (v160, v155);
								break 'b25;
							} else {
								(v170, v171) = (v45, v85);
								break 'b25;
							}
						}
						v173 = (words2(bsl_r(v137, splat(0u32 as u32), splat(v170 as u32)))[first(&v62) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v92, a3, v173);
						if v63 {
							v176 = v84.wrapping_add(1u32);
							if v63 {
								if ((v176 < v48)) {
									(v84, v85) = (v176, v171);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i330dc2ea4e850cfe(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: R<2>;
	let mut v21: bool;
	let mut v28: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v34: i64;
	let mut v36: i64;
	let mut v38: u32;
	let mut v39: bool;
	let mut v42: u32;
	let mut v45: u64;
	let mut v46: u8;
	let mut v51: u8;
	let mut v52: u32;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v105: i64;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v69: u8;
	let mut v71: bool;
	let mut v75: R<2>;
	let mut v113: bool;
	let mut v59: bool;
	let mut v79: u32;
	let mut v84: i64;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v159: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v117: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v97: u32;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v161: R<2>;
	let mut v162: u32;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v165: u64;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v154: u32;
	let mut v185: R<2>;
	let mut v193: R<2>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v197: bool;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v224: u32;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: u32;
	'b13: {
		'b5: {
			v4 = k;
			v16 = R([vdupq_n_u32(0); 2]);
			v21 = false;
			v28 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v30 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
			v32 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v34 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
			v36 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
			v38 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v39 = (v28 != 0u32);
			if v39 {
				v42 = v32.wrapping_add(1704u32);
				v45 = v30.wrapping_add(((v42.wrapping_add(1536u32) as u64)));
				v46 = (((v45 as u64)) as *const u8).read_unaligned();
				if ((((v46 as u32)) != 255u32)) {
					'b11: {
						v51 = (((v45 as u64)) as *const u8).read_unaligned();
						v52 = (v51 as u32);
						if ((0u32 < v52)) {
							(v61, v62, v63, v64) = (v4, 0u32, splat(if v21 { u32::MAX } else { 0 }), v16);
							'l10: loop {
								'b20: {
									v69 = (((base_on(&v61, (v30.wrapping_add(((v42.wrapping_add(1544u32).wrapping_add(v62) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
									v71 = (((v69 as u32)) == 1u32);
									if v71 {
										v79 = v42.wrapping_add(1560u32);
										v84 = (((base_on(&v61, (v30.wrapping_add(((v79.wrapping_add(8u32.wrapping_mul(v62)) as u64))) as u64)) as u64)) as *const i64).read_unaligned();
										v86 = bsl_r(v61, eq64(splat64(v84 as u64), a2), splat(if v71 { u32::MAX } else { 0 }));
										v89 = v86;
										break 'b20;
									} else {
										v89 = splat(if v71 { u32::MAX } else { 0 });
										break 'b20;
									}
								}
								v90 = v89;
								v91 = and_r(v61, v90);
								v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), v63);
								v93 = orr_r(v64, v91);
								v94 = bic_r(v61, v93);
								v95 = any(&v94);
								if v95 {
									v97 = v62.wrapping_add(1u32);
									if v95 {
										if ((v97 < v52)) {
											(v61, v62, v63, v64) = (v94, v97, v92, v93);
											continue 'l10;
										} else {
											(v73, v74) = (v93, v92);
											break 'b11;
										}
									} else {
										(v73, v74) = (v93, v92);
										break 'b11;
									}
								} else {
									(v73, v74) = (v93, v92);
									break 'b11;
								}
							}
						} else {
							(v73, v74) = (v16, splat(if v21 { u32::MAX } else { 0 }));
							break 'b11;
						}
					}
					v75 = bic_r(v4, v73);
					(v56, v57, v58) = (v75, v73, v74);
					break 'b13;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v39 {
			v105 = ((-1i64 as i32) as i64);
			v106 = i5613bbcc497169b1(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v4, a0, splat64(v34 as u64), splat64(v36 as u64), v105, v105);
			(v109, v110, v111, v112) = (v4, 0u32, splat(if v21 { u32::MAX } else { 0 }), v16);
			'l12: loop {
				'b23: {
					v113 = any(&v109);
					if v113 {
						v120 = clt_r(splat(v110 as u32), v106);
						v121 = and_r(v109, v120);
						v122 = any(&v121);
						if v122 {
							'b36: {
								v126 = i8b1dbbe5de9a4d66(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v121, a0, splat64(v34 as u64), splat64(v36 as u64), v105, v105, ((v110 as i64)));
								v127 = cne_r(v126, splat(4294967295u32 as u32));
								v128 = v127;
								v129 = and_r(v121, v128);
								v130 = any(&v129);
								if v130 {
									v133 = cat_w(v126, R([vdupq_n_u32(0); 2]));
									v134 = fla((cx.fp as u64).wrapping_add(10240), 8);
									v135 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v129, splat64(a0 as u64), splat64(v34 as u64), v133, v134);
									v137 = bsl_r(v129, ceq_r(v135, splat(1u32 as u32)), v127);
									v140 = v137;
									break 'b36;
								} else {
									v140 = v127;
									break 'b36;
								}
							}
							v141 = v140;
							v142 = and_r(v121, v141);
							v143 = fla((cx.fp as u64).wrapping_add(10240), 8);
							v144 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
							v147 = and_r(v140, eq64(v144, a2));
							v148 = and_r(v121, v147);
							v149 = bsl_r(v148, splat(if true { u32::MAX } else { 0 }), v111);
							v150 = orr_r(v112, v148);
							v151 = bic_r(v121, v150);
							v152 = any(&v151);
							if v152 {
								v154 = v110.wrapping_add(1u32);
								(v109, v110, v111, v112) = (v151, v154, v149, v150);
								continue 'l12;
							} else {
								(v115, v116) = (v150, v149);
								break 'b23;
							}
						} else {
							(v115, v116) = (v112, v111);
							break 'b23;
						}
					} else {
						(v115, v116) = (v112, v111);
						break 'b23;
					}
				}
				v117 = bic_r(v4, v115);
				(v56, v57, v58) = (v117, v115, v116);
				break 'b13;
			}
		} else {
			(v56, v57, v58) = (v4, v16, splat(if v21 { u32::MAX } else { 0 }));
			break 'b13;
		}
	}
	'b26: {
		v59 = any(&v56);
		if v59 {
			'b33: {
				if v59 {
					if ((0u32 < v38)) {
						(v161, v162, v163, v164) = (v56, 0u32, v57, v58);
						'l37: loop {
							'b45: {
								v165 = (v162 as u64);
								v169 = eq64(and_r(shr64(a3, (v165 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
								v170 = and_r(v161, v169);
								v171 = bic_r(v161, v170);
								v172 = bic_r(v171, v163);
								v173 = any(&v172);
								if v173 {
									v185 = iff93b1bf65c7c391(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v172, a0, a1, v162);
									(v193, v194, v195, v196) = (v172, 0u32, v164, v163);
									'l44: loop {
										v197 = any(&v193);
										if v197 {
											v200 = clt_r(splat(v194 as u32), v185);
											v201 = and_r(v193, v200);
											v202 = any(&v201);
											if v202 {
												v205 = fla((cx.fp as u64).wrapping_add(10240), 8);
												v206 = idbc859e47c53acec(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v201, splat64(a0 as u64), splat64(a1 as u64), splat(v162 as u32), v194, v205);
												v207 = ceq_r(v206, splat(1u32 as u32));
												v208 = v207;
												v209 = and_r(v201, v208);
												v210 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
												v213 = and_r(v207, eq64(v210, a2));
												v214 = and_r(v201, v213);
												v215 = bsl_r(v214, splat(if true { u32::MAX } else { 0 }), v195);
												v216 = orr_r(v196, v214);
												v217 = bic_r(v201, v216);
												v218 = any(&v217);
												if v218 {
													v221 = v194.wrapping_add(1u32);
													(v193, v194, v195, v196) = (v217, v221, v215, v216);
													continue 'l44;
												} else {
													(v188, v189) = (v216, v215);
													break 'b45;
												}
											} else {
												(v188, v189) = (v196, v195);
												break 'b45;
											}
										} else {
											(v188, v189) = (v196, v195);
											break 'b45;
										}
									}
								} else {
									(v188, v189) = (v163, v164);
									break 'b45;
								}
							}
							v190 = bic_r(v161, v188);
							v191 = any(&v190);
							if v191 {
								v224 = v162.wrapping_add(1u32);
								if v191 {
									if ((v224 < v38)) {
										(v161, v162, v163, v164) = (v190, v224, v188, v189);
										continue 'l37;
									} else {
										(v175, v176) = (v188, v189);
										break 'b33;
									}
								} else {
									(v175, v176) = (v188, v189);
									break 'b33;
								}
							} else {
								(v175, v176) = (v188, v189);
								break 'b33;
							}
						}
					} else {
						(v175, v176) = (v57, v58);
						break 'b33;
					}
				} else {
					(v175, v176) = (v57, v58);
					break 'b33;
				}
			}
			v177 = bic_r(v56, v175);
			v178 = bsl_r(v177, splat(if false { u32::MAX } else { 0 }), v176);
			v159 = v178;
			break 'b26;
		} else {
			v159 = v58;
			break 'b26;
		}
	}
	return v159;
}

/// `wv_claimant`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i33130ede9f523579(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32) -> u32 {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v51: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v59: u32;
	let mut v61: bool;
	let mut v64: bool;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a8).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v29.wrapping_shr(28u32 as u32) != 6u32)) {
			v51 = 4294967295u32;
			break 'b3;
		} else {
			v34 = i8a0523236757e367(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, a4, a6, a8, a9);
			if ((v34 == 4294967295u32)) {
				v51 = 4294967295u32;
				break 'b3;
			} else {
				'b8: {
					v38 = (((v21 as u64)) as *const u32).read_unaligned();
					v45 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v38.wrapping_mul(a8).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v46 = ida31f755c971c697(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, v45, a9);
					v47 = i73317229875e3e21(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, a4, a6, a8, a9, a10);
					v48 = i6032568d1ca215aa(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v46, v47, a9, a10);
					v49 = (v48 != 4294967295u32);
					if v49 {
						v59 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v48).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v61 = (v59 == a8.wrapping_add(1u32));
						v64 = v61;
						break 'b8;
					} else {
						v64 = v49;
						break 'b8;
					}
				}
				if v64 {
					v51 = v48;
					break 'b3;
				} else {
					v51 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v51;
}

/// `i128_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i331a960b87c04f2f(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>) {
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	v5 = k;
	v10 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v11 = a1;
	v12 = mul64(v10, v11);
	v13 = { let w0 = l64(v10); let w1 = l64(v11); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
	v15 = lt64s(a1, splat64((0i64 as i64) as u64));
	v16 = bic_r(v5, v15);
	v18 = sub64(v13, bsl_w(v16, splat64(0u64 as u64), v10));
	v19 = shr64(v12, (16u64 as u32) % 64);
	v21 = orr_r(v19, shl64(v18, (48u64 as u32) % 64));
	v23 = sar64(v18, ((16i64 as i64) as u32) % 64);
	v24 = fla((cx.fp as u64).wrapping_add(1536), 16);
	{ let i = words2(iota(0)); stj_u64(v5, v21, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v5, v23, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	return ;
}

/// `consolidate_ranges_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i335d9d951b35c1fb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v63: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14336);
		i45df7419d53e68e4(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(47616);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(30720);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(27648);
		core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			v38 = (cx.fp as u64).wrapping_add(27648);
			core::ptr::copy((v11 as u64) as *const u8, (v38 as u64) as *mut u8, 216);
			v40 = (cx.fp as u64).wrapping_add(27832);
			v41 = (((v40 as u64)) as *const u64).read_unaligned();
			v43 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v43.wrapping_add(8u32);
			v45 = (cx.fp as u64).wrapping_add(25600);
			i53a2147a315af48c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, v11);
			v47 = (cx.fp as u64).wrapping_add(37376);
			core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 20);
			v49 = (((v45 as u64)) as *const u32).read_unaligned();
			v50 = (cx.fp as u64).wrapping_add(26368);
			i53a2147a315af48c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, v11);
			core::ptr::copy((v47 as u64) as *const u8, (v50 as u64) as *mut u8, 20);
			v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v55 = v49.wrapping_add(v54);
			core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v57 = (((v30 as u64)) as *const u64).read_unaligned();
			v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v60 = v55.wrapping_mul(v59);
			if ((v44 > v60)) {
				v63 = v44;
				break 'b3;
			} else {
				v63 = v60;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `ix_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3370650854cd63aa(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<4>;
	let mut v21: u64;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v8 = fla((cx.fp as u64).wrapping_add(7168), 288);
		v9 = fla((cx.fp as u64).wrapping_add(16384), 20);
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			ic9041d1eced699bc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v1, a0);
			v17 = fla((cx.fp as u64).wrapping_add(44032), 20);
			cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(44032), &v1, 20);
			break 'b3;
		} else {
			i53a2147a315af48c(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v1, v10);
			v21 = (cx.fp as u64).wrapping_add(44032);
			cpy(at((cx.fp as u64).wrapping_add(16384), iota(0), 20), [(v21 as u64); 8], &v1, 20);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64).wrapping_add(7168), iota(0), 288), at((cx.fp as u64).wrapping_add(16384), iota(0), 20), &v1, 20);
		v25 = fla((cx.fp as u64).wrapping_add(7188), 288);
		v27 = lda_u64(add64(a1, splat64(336u64 as u64)), v1);
		{ let i = words2(iota(0)); stj_u32(v1, (lo::<2, 4>(v27)), |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
		v30 = add64(v8, splat64(40u64 as u64));
		v31 = fla((cx.fp as u64).wrapping_add(17152), 248);
		v32 = (l64(a1)[first(&v1) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v1, v34);
		v36 = orr_r(v13, v35);
		v37 = any(&v36);
		if v37 {
			ia96a09af015d29d0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v1, a0, a1);
			v40 = fla((cx.fp as u64).wrapping_add(51712), 248);
			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(51712), &v1, 248);
			break 'b6;
		} else {
			i306586942c560146(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v1, v10, v32);
			v44 = fla((cx.fp as u64).wrapping_add(51712), 248);
			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(51712), &v1, 248);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(40u64), iota(0), 288), at((cx.fp as u64).wrapping_add(17152), iota(0), 248), &v1, 248);
	v48 = fla((cx.fp as u64).wrapping_add(7192), 288);
	v49 = ie56d354f114c5acc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v1, v30);
	{ let i = words2(iota(0)); stj_u32(v1, v49, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(7196), 288);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(7188)) as *const u8, iota(0), 288);
	v56 = lda_u32(add64(a1, cat_w(add_r(v52, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	{ let i = words2(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64).wrapping_add(7196)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v58 = fla((cx.fp as u64).wrapping_add(7200), 288);
	{ let i = words2(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v61 = v1;
	'l7: loop {
		'b12: {
			v62 = any(&v61);
			if v62 {
				v67 = ld_u32(((cx.fp as u64).wrapping_add(7200)) as *const u8, iota(0), 288);
				v68 = ld_u32(((cx.fp as u64).wrapping_add(7192)) as *const u8, iota(0), 288);
				v70 = clt_r(v67, v68);
				v71 = and_r(v61, v70);
				v72 = any(&v71);
				if v72 {
					v75 = ld_u32(((cx.fp as u64).wrapping_add(7200)) as *const u8, iota(0), 288);
					{ let i = words2(iota(0)); stj_u32(v71, mul_r(v75, splat(2u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
					v61 = v71;
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v64 = fla((cx.fp as u64).wrapping_add(25088), 288);
		cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(7168), &v1, 288);
		return ;
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i33948733b07ce3ff(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: R<4>;
	let mut v74: R<4>;
	let mut v55: u32;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v72: R<4>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = id4c560c1ec0cf16e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = id4c560c1ec0cf16e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = id4c560c1ec0cf16e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `phase_ixplace`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i339b176020b78d5f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v7: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v110: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v168: R<4>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v188: R<4>;
	let mut v191: R<2>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v150: R<2>;
	v7 = k;
	v27 = add64(a2, splat64(24u64 as u64));
	v28 = lda_u32(v27, v7);
	v29 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v28); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v30 = lda_u32(v27, v7);
	v31 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v30); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v32 = lda_u32(a2, v7);
	v34 = cge_r(v29, v32);
	v35 = and_r(v7, v34);
	v36 = bic_r(v7, v35);
	v37 = any(&v36);
	if v37 {
		'b7: {
			v39 = iae4b34c407b57e78(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v36, a0, a2, v29);
			v40 = lda_u64(a1, v36);
			v45 = lda_u32(add64(v40, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v36);
			v47 = lda_u32(add64(a2, splat64(4u64 as u64)), v36);
			v49 = cge_r(v29, v47);
			v50 = and_r(v36, v49);
			v51 = any(&v50);
			if v51 {
				'b8: {
					v54 = lda_u32(v27, v50);
					v55 = bsl_r(v50, { let w0 = words2(v45); let w1 = words2(v54); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v56 = add_r(v39, splat(40u32 as u32));
					v59 = cat_w(and_r(v56, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v62 = lda_u32(add64(a0, cat_w(v56, R([vdupq_n_u32(0); 2]))), v50);
					v66 = lo::<2, 4>(add64(v59, mul64(sx64(v62), splat64((4i64 as i64) as u64))));
					v70 = add64(a0, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 2])));
					v72 = lda_u32(add64(a2, splat64(28u64 as u64)), v50);
					sta_u32(v70, v50, add_r(v72, v55));
					v75 = add_r(v39, splat(72u32 as u32));
					v79 = lda_u32(add64(a0, cat_w(add_r(v75, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v50);
					v81 = cne_r(v79, splat(0u32 as u32));
					v82 = and_r(v50, v81);
					v83 = any(&v82);
					if v83 {
						v92 = cat_w(and_r(v75, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v95 = lda_u32(add64(a0, cat_w(v75, R([vdupq_n_u32(0); 2]))), v82);
						v101 = add64(a0, cat_w((lo::<2, 4>(add64(v92, mul64(sx64(v95), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v103 = add64(v101, cat_w(v31, R([vdupq_n_u32(0); 2])));
						v105 = i03f0f2381b687d9c(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v82, add64(a2, splat64(40u64 as u64)), v55, a0, v39);
						sta_u8(v103, v82, and_r(v105, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v110 = add_r(v39, splat(56u32 as u32));
					v114 = lda_u32(add64(a0, cat_w(add_r(v110, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v50);
					v115 = cne_r(v114, splat(0u32 as u32));
					v116 = v115;
					v117 = and_r(v50, v116);
					v121 = and_r(v115, ceq_r(and_r(v31, splat(63)), splat(0u32 as u32)));
					v122 = and_r(v50, v121);
					v123 = any(&v122);
					if v123 {
						v127 = cat_w(and_r(v110, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v130 = lda_u32(add64(a0, cat_w(v110, R([vdupq_n_u32(0); 2]))), v122);
						v134 = lo::<2, 4>(add64(v127, mul64(sx64(v130), splat64((8i64 as i64) as u64))));
						v139 = add64(a0, cat_w(add_r(v134, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2])));
						v140 = add64(a2, splat64(40u64 as u64));
						v144 = lda_u16(add64(add64(a0, cat_w(v39, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64)), v122);
						v146 = i111ac79876a98ebe(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v122, v140, v55, v144);
						sta_u64(v139, v122, v146);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v150 = orr_r(v35, v50);
				v86 = v150;
				break 'b7;
			} else {
				v86 = v35;
				break 'b7;
			}
		}
		v87 = bic_r(v36, v86);
		v88 = any(&v87);
		if v88 {
			v152 = iae4b34c407b57e78(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v87, a0, a2, v29);
			v156 = lda_u32(add64(a0, cat_w(add_r(v152, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v87);
			v158 = cne_r(v156, splat(0u32 as u32));
			v159 = and_r(v87, v158);
			v160 = orr_r(v86, v159);
			v161 = bic_r(v87, v160);
			v162 = any(&v161);
			if v162 {
				v165 = add_r(v39, splat(40u32 as u32));
				v166 = (!3u32);
				v168 = cat_w(and_r(v165, splat(v166 as u32)), R([vdupq_n_u32(0); 2]));
				v171 = lda_u32(add64(a0, cat_w(v165, R([vdupq_n_u32(0); 2]))), v161);
				v175 = lo::<2, 4>(add64(v168, mul64(sx64(v171), splat64((4i64 as i64) as u64))));
				v176 = mul_r(splat(4u32 as u32), v31);
				v179 = add64(a0, cat_w(add_r(v175, v176), R([vdupq_n_u32(0); 2])));
				v181 = lda_u32(add64(a2, splat64(28u64 as u64)), v161);
				v182 = lda_u32(v27, v161);
				sta_u32(v179, v161, add_r(v181, bsl_r(v161, { let w0 = words2(v45); let w1 = words2(v182); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
				v186 = add_r(v39, splat(48u32 as u32));
				v188 = cat_w(and_r(v186, splat(v166 as u32)), R([vdupq_n_u32(0); 2]));
				v191 = lda_u32(add64(a0, cat_w(v186, R([vdupq_n_u32(0); 2]))), v161);
				v198 = add64(a0, cat_w(add_r((lo::<2, 4>(add64(v188, mul64(sx64(v191), splat64((4i64 as i64) as u64))))), v176), R([vdupq_n_u32(0); 2])));
				v199 = lda_u64(a1, v161);
				v201 = lda_u32(add64(a1, splat64(20u64 as u64)), v161);
				v206 = lda_u64(add64(v199, cat_w(add_r(v201, mul_r(splat(8u32 as u32), v45)), R([vdupq_n_u32(0); 2]))), v161);
				v208 = lo::<2, 4>(shr64(v206, (32u64 as u32) % 64));
				sta_u32(v198, v161, and_r(v208, splat(((!1u32)) as u32)));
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
}


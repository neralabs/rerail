//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_measure`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6c712cdfb34089bc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v4: R<2>;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<4>;
	let mut v119: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v161: i64;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v158: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	v4 = k;
	v25 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v29 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v31 = add64(splat64(a1 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v29); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v33 = add_r(v29, splat(4u32 as u32));
	v35 = add64(splat64(a1 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v33); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v37 = add_r(v29, splat(8u32 as u32));
	v39 = add64(splat64(a1 as u64), cat_w(v37, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v37); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v41 = add_r(v29, splat(12u32 as u32));
	v43 = add64(splat64(a1 as u64), cat_w(v41, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v41); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v45 = i9744a9b0f89c7f8f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v47 = ceq_r(v45, splat(4294967295u32 as u32));
	v48 = and_r(v4, v47);
	v49 = bic_r(v4, v48);
	v50 = any(&v49);
	if v50 {
		v52 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v49, a0, v25, a2);
		v53 = fla((cx.fp as u64).wrapping_add(18176), 80);
		i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v49, a0, v52);
		v55 = fla((cx.fp as u64).wrapping_add(30208), 80);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v49, 80);
		v57 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v49, v53, a2, splat(0u32 as u32));
		v58 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v49, a0, v25, a2);
		i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v49, a0, v58);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v49, 80);
		v61 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v49, v53, a2, splat(1u32 as u32));
		v62 = i6a626450e17201f9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, a1, v57, v61);
		v63 = i70e7409743b88399(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, v57, v61, true, (0i64 as i64), (0i64 as i64));
		(v66, v67, v68, v69, v70, v71, v72, v73, v74, v75) = (v49, v63, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v76 = any(&v66);
				if v76 {
					v85 = cne_r(v67, splat(4294967295u32 as u32));
					v86 = and_r(v66, v85);
					v87 = any(&v86);
					if v87 {
						'b13: {
							v90 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v86, a0, v27, v67);
							v91 = fla((cx.fp as u64).wrapping_add(25856), 80);
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v86, a0, v90);
							v93 = fla((cx.fp as u64).wrapping_add(37888), 80);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v86, 80);
							v95 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v86, v91, v67, splat(2u32 as u32));
							v96 = bsl_w(v86, v95, v68);
							v97 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v86, a0, v27, v67);
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v86, a0, v97);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v86, 80);
							v100 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v86, v91, v67, splat(3u32 as u32));
							v101 = bsl_w(v86, v100, v69);
							v102 = bsl_r(v86, splat(if false { u32::MAX } else { 0 }), v70);
							v103 = i2212c4844f1412f7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v86, a0, v57, v61, v96, v101);
							v105 = bsl_r(v86, add_r(v71, splat(1u32 as u32)), v71);
							v107 = bsl_r(v86, add_r(v72, v103), v72);
							v108 = cgt_r(v103, splat(16u32 as u32));
							v111 = and_r(v108, ceq_r(v73, splat(0u32 as u32)));
							v112 = and_r(v86, v111);
							v113 = bsl_r(v112, splat(2u32 as u32), v73);
							v114 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v86, a0, v27, v67);
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v86, a0, v114);
							cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v86, 80);
							v117 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v86, v53, v67, splat(4u32 as u32));
							v119 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
							v122 = eq64(v117, splat64(((v119 as i64)) as u64));
							v123 = and_r(v86, v122);
							v124 = bic_r(v86, v123);
							v125 = bic_r(v124, v48);
							v126 = any(&v125);
							if v126 {
								v130 = bsl_r(v125, add_r(v74, splat(1u32 as u32)), v74);
								v131 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v125, a0, v27, v67);
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v125, a0, v131);
								cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v125, 80);
								v134 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v125, v53, v67, splat(5u32 as u32));
								v135 = i5e4e180ccef886ff(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v125, a1, v134, v103);
								v137 = ceq_r(v135, splat(4294967295u32 as u32));
								v138 = and_r(v125, v137);
								v139 = bic_r(v125, v137);
								v141 = bsl_r(v138, add_r(v75, splat(1u32 as u32)), v75);
								v142 = ceq_r(v62, R([vdupq_n_u32(0); 2]));
								v144 = and_r(v142, cne_r(v135, splat(6u32 as u32)));
								v147 = and_r(v144, ceq_r(v113, splat(0u32 as u32)));
								v148 = and_r(v139, v147);
								v149 = bsl_r(v148, splat(3u32 as u32), v113);
								(v152, v153, v154) = (v149, v130, v141);
								break 'b13;
							} else {
								(v152, v153, v154) = (v113, v74, v75);
								break 'b13;
							}
						}
						v155 = bic_r(v86, v48);
						v156 = any(&v155);
						if v156 {
							v158 = ib2050ca45e12beff(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, v57, v61, v102, v96, v101);
							(v66, v67, v68, v69, v70, v71, v72, v73, v74, v75) = (v155, v158, v96, v101, v102, v105, v107, v152, v153, v154);
							continue 'l3;
						} else {
							(v78, v79, v80, v81, v82) = (v105, v152, v107, v153, v154);
							break 'b8;
						}
					} else {
						(v78, v79, v80, v81, v82) = (v71, v73, v72, v74, v75);
						break 'b8;
					}
				} else {
					(v78, v79, v80, v81, v82) = (v71, v73, v72, v74, v75);
					break 'b8;
				}
			}
			if v50 {
				'b18: {
					v161 = ((-1i64 as i32) as i64);
					v162 = ib6499c4316e5e6eb(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, v57, v61, v161, v161);
					v164 = cgt_r(v78, splat(64u32 as u32));
					v165 = and_r(v49, v164);
					v166 = bic_r(v49, v164);
					v167 = bsl_r(v165, splat(1u32 as u32), v79);
					v168 = cgt_r(v162, splat(16u32 as u32));
					v171 = and_r(v168, ceq_r(v167, splat(0u32 as u32)));
					v172 = and_r(v166, v171);
					v173 = bsl_r(v172, splat(2u32 as u32), v167);
					v175 = cne_r(v173, splat(0u32 as u32));
					v176 = and_r(v49, v175);
					v177 = any(&v176);
					if v177 {
						{ let i = words2(v41); stj_u32(v176, v173, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v181 = orr_r(v48, v176);
						v184 = v181;
						break 'b18;
					} else {
						v184 = v48;
						break 'b18;
					}
				}
				v185 = bic_r(v49, v184);
				v186 = any(&v185);
				if v186 {
					v188 = v62;
					v189 = bic_r(v185, v188);
					v191 = add_r(v78, bsl_r(v189, splat(1u32 as u32), splat(0u32 as u32)));
					v194 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v191, splat(1u32 as u32))));
					{ let i = words2(v29); stj_u32(v185, add_r(v194, mul_r(splat(4u32 as u32), add_r(v80, v162))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v33); stj_u32(v185, bsl_r(v189, add_r(splat(2u32 as u32), v81), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v37); stj_u32(v185, orr_r(v191, R(core::array::from_fn(|r| vshlq_u32(v82.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
}

/// `own_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6cd5e48983d8258e(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = if95ae0038e5d7f2f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i6d7f91bd425486b5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `rr_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6d59274f99a3b9f7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v28: R<2>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v14 = a0.wrapping_add(8u64);
	v15 = (((v14 as u64)) as *const u64).read_unaligned();
	v16 = a0.wrapping_add(32u64);
	v17 = (((v14 as u64)) as *const u64).read_unaligned();
	v18 = i925e182526251616(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v15, v16, v17, a1);
	(v20, v21, v22, v23) = (v0, v18, splat(v11 as u32), v4);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v32 = cne_r(v21, splat(4294967295u32 as u32));
				v33 = and_r(v20, v32);
				v34 = any(&v33);
				if v34 {
					v38 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					v39 = (((v14 as u64)) as *const u64).read_unaligned();
					v40 = (((v14 as u64)) as *const u64).read_unaligned();
					v41 = ice38525a99021318(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v33, v39, v16, v40, v21);
					v43 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v41));
					v46 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v33, v43), 1);
					v51 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v46, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v52 = and_r(v33, v51);
					v53 = bsl_r(v52, v21, v22);
					v54 = orr_r(v23, v52);
					v55 = bic_r(v33, v54);
					v56 = any(&v55);
					if v56 {
						v59 = (((v14 as u64)) as *const u64).read_unaligned();
						v60 = (((v14 as u64)) as *const u64).read_unaligned();
						v61 = i2771c92429ec0ecb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v59, v16, v60, v21);
						v62 = (((v14 as u64)) as *const u64).read_unaligned();
						v63 = (((v14 as u64)) as *const u64).read_unaligned();
						v64 = i3df3335a28dd8138(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v62, v16, v63, a1);
						v66 = clt_r(v61, v64);
						v67 = bic_r(v55, v66);
						v68 = bsl_r(v67, splat(4294967295u32 as u32), v61);
						(v20, v21, v22, v23) = (v55, v68, v53, v54);
						continue 'l1;
					} else {
						(v26, v27) = (v54, v53);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v0, v26);
		return bsl_r(v28, splat(4294967295u32 as u32), v27);
	}
}

/// `wv_run_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6d5ad1fcf0cf3191(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> i64 {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: i64;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v16 = (((v9.wrapping_add((((v11.wrapping_add(a2) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v17 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = i8803d78fb8fd4cba(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, ((a3 & 268435455u32)), a4);
	return v19;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6d6f735215adb952(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((cx.fp as u64).wrapping_add(1536), 24);
	zrob((cx.fp as u64).wrapping_add(1536), &v3, 24);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64).wrapping_add(1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64).wrapping_add(1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(1552), 24);
	{ let i = words2(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6d7f91bd425486b5(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v39: R<2>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = i0ebb812a2adb5fe1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `enc_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6d8336715eb602e7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v16: u32;
	let mut v14: bool;
	let mut v26: u32;
	let mut v18: bool;
	let mut v19: u32;
	let mut v21: bool;
	let mut v39: bool;
	let mut v35: u8;
	let mut v37: bool;
	let mut v56: u8;
	let mut v40: bool;
	let mut v42: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		if ((a2 == 0u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v14 = (a1 < 8u32);
				if v14 {
					v26 = a1;
					break 'b6;
				} else {
					v26 = 8u32;
					break 'b6;
				}
			}
			'b10: {
				if ((0u32 < v26)) {
					(v18, v19) = (false, 0u32);
					'l9: loop {
						'b15: {
							if v18 {
								v39 = v18;
								break 'b15;
							} else {
								v35 = (((a0.wrapping_add(((48u32.wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
								v37 = (((v35 as u32)) == a2);
								v39 = v37;
								break 'b15;
							}
						}
						v40 = any(&v2);
						if v40 {
							v42 = v19.wrapping_add(1u32);
							if v40 {
								'b24: {
									if v14 {
										v49 = a1;
										break 'b24;
									} else {
										v49 = 8u32;
										break 'b24;
									}
								}
								if ((v42 < v49)) {
									(v18, v19) = (v39, v42);
									continue 'l9;
								} else {
									v21 = v39;
									break 'b10;
								}
							} else {
								v21 = v39;
								break 'b10;
							}
						} else {
							v21 = v39;
							break 'b10;
						}
					}
				} else {
					v21 = false;
					break 'b10;
				}
			}
			if ((!v21)) {
				v16 = 2u32;
				break 'b3;
			} else {
				v56 = (((a0.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
				if ((((v56 as u32)) == 0u32)) {
					v16 = 1u32;
					break 'b3;
				} else {
					v16 = 0u32;
					break 'b3;
				}
			}
		}
	}
	return v16;
}

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6d870290975e0ff2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = if5971c32147b91aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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

/// `wv_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6db4928740f7b05c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	v0 = k;
	v14 = 8u32.wrapping_mul(a2);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v54 as u32)));
	v57 = (cx.fp as u64).wrapping_add(19200);
	(((v57 as u64)) as *mut u64).write_unaligned(v22.wrapping_add(((v28 as u64))));
	v61 = (cx.fp as u64).wrapping_add(19208);
	(((v61 as u64)) as *mut u64).write_unaligned(v36.wrapping_add(((v42 as u64))));
	v65 = (cx.fp as u64).wrapping_add(19216);
	(((v65 as u64)) as *mut u64).write_unaligned(v56);
	v67 = (cx.fp as u64).wrapping_add(19224);
	(((v67 as u64)) as *mut u64).write_unaligned(a3);
	v69 = (((v61 as u64)) as *const u64).read_unaligned();
	id18ab976201eeddb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, v57.wrapping_add(32u64));
	v72 = (cx.fp as u64).wrapping_add(24576);
	core::ptr::copy((v57 as u64) as *const u8, (v72 as u64) as *mut u8, 168);
	v74 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((v72 as u64) as *const u8, (v74 as u64) as *mut u8, 168);
	v76 = (cx.fp as u64).wrapping_add(11776);
	core::ptr::copy((v74 as u64) as *const u8, (v76 as u64) as *mut u8, 168);
	return ;
}

/// `probe_open`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6dce3a09b6e8233a(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v13: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v47: u64;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v55: u64;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: u64;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: u64;
	let mut v71: u32;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: u64;
	let mut v87: u64;
	let mut v94: R<2>;
	let mut v98: R<4>;
	let mut v99: u64;
	let mut v107: R<4>;
	let mut v110: R<4>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v122: u64;
	let mut v124: R<4>;
	let mut v133: R<4>;
	let mut v134: i64;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v160: u32;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v215: R<2>;
	let mut v216: u32;
	let mut v217: R<2>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: u64;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v218: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v224: bool;
	let mut v220: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v227: u32;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v237: bool;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v240: u32;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v488: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v262: R<4>;
	let mut v264: u64;
	let mut v268: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v275: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v279: R<4>;
	let mut v280: i64;
	let mut v281: R<4>;
	let mut v282: u64;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v290: R<4>;
	let mut v294: R<4>;
	let mut v315: R<4>;
	let mut v317: R<4>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v331: R<2>;
	let mut v332: u32;
	let mut v333: R<2>;
	let mut v327: R<2>;
	let mut v299: u64;
	let mut v301: R<4>;
	let mut v302: R<4>;
	let mut v304: R<4>;
	let mut v308: R<2>;
	let mut v310: R<4>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v334: bool;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v470: u32;
	let mut v342: R<4>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: u32;
	let mut v356: R<2>;
	let mut v366: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: u32;
	let mut v364: R<2>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: u32;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v383: u32;
	let mut v384: bool;
	let mut v374: R<2>;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v419: R<2>;
	let mut v395: R<4>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: u64;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v425: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v414: u32;
	let mut v467: u32;
	let mut v452: u32;
	let mut v437: R<4>;
	let mut v430: R<4>;
	let mut v431: u32;
	let mut v438: R<4>;
	let mut v439: R<4>;
	let mut v446: u32;
	let mut v450: R<2>;
	let mut v432: R<4>;
	let mut v433: i64;
	let mut v435: R<4>;
	let mut v458: u32;
	let mut v461: u32;
	v13 = k;
	v41 = fla((cx.fp as u64).wrapping_add(512), 80);
	v42 = fla((cx.fp as u64).wrapping_add(3072), 80);
	ibb01a748e291a2df(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
	v44 = fla((cx.fp as u64).wrapping_add(17408), 80);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
	cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
	v47 = a0.wrapping_add(184u64);
	{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v13) & 7] as *const u8, (v47 as u64) as *mut u8, 80); }
	(((a0.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned(a1);
	v51 = a0.wrapping_add(312u64);
	v52 = fla((cx.fp as u64).wrapping_add(564), 80);
	v53 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
	(((v51 as u64)) as *mut u32).write_unaligned((words2(v53)[last(&v13)] as u32));
	v55 = a0.wrapping_add(324u64);
	v56 = fla((cx.fp as u64).wrapping_add(556), 80);
	v57 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
	(((v55 as u64)) as *mut u32).write_unaligned((words2(v57)[last(&v13)] as u32));
	v59 = a0.wrapping_add(328u64);
	v60 = fla((cx.fp as u64).wrapping_add(560), 80);
	v61 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
	(((v59 as u64)) as *mut u32).write_unaligned((words2(v61)[last(&v13)] as u32));
	v63 = a0.wrapping_add(316u64);
	(((v63 as u64)) as *mut u32).write_unaligned(2u32);
	v65 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
	v66 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
	v67 = ceq_r(v65, v66);
	v68 = v67;
	v69 = bic_r(v13, v68);
	v70 = a0.wrapping_add(300u64);
	v71 = (((base_on(&v69, (v70 as u64)) as u64)) as *const u32).read_unaligned();
	v74 = orr_r(v67, splat(if ((v71 == 0u32)) { u32::MAX } else { 0 }));
	v75 = and_r(v13, v74);
	v76 = bic_r(v13, v75);
	v77 = any(&v76);
	if v77 {
		'b7: {
			v79 = fla((cx.fp as u64).wrapping_add(576), 80);
			v80 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
			v81 = v80;
			v82 = and_r(v76, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = a0.wrapping_add(280u64);
					v87 = (((v86 as u64)) as *const u64).read_unaligned();
					if ((((((v87.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v98 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
						v99 = (((v86 as u64)) as *const u64).read_unaligned();
						v107 = lda_u64(add64(v98, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v99.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v82);
						v110 = v107;
						break 'b8;
					} else {
						v110 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				v112 = eq64(v110, splat64(0u64 as u64));
				v113 = and_r(v82, v112);
				v114 = orr_r(v75, v113);
				v115 = bic_r(v82, v114);
				v116 = any(&v115);
				if v116 {
					v118 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
					v120 = lda_u32(add64(v118, splat64(632u64 as u64)), v115);
					(((v63 as u64)) as *mut u32).write_unaligned(3u32);
					v122 = a0.wrapping_add(344u64);
					v124 = v110;
					(((v122 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v124, mul64(splat64(4u64 as u64), add64(cat_w(v120, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v115)] as u64));
					v133 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
					v134 = if54c151f71646278(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v115, a0, 0u32);
					v147 = lda_u32(add64(v133, add64(v110, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v134 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v120)), R([vdupq_n_u32(0); 2])))), v115);
					(((v55 as u64)) as *mut u32).write_unaligned((words2(v147)[last(&v115)] as u32));
					(((v59 as u64)) as *mut u32).write_unaligned(0u32);
					v150 = orr_r(v114, v115);
					v94 = v150;
					break 'b7;
				} else {
					v94 = v114;
					break 'b7;
				}
			} else {
				v94 = v75;
				break 'b7;
			}
		}
		v95 = bic_r(v76, v94);
		v96 = any(&v95);
		if v96 {
			'b15: {
				v153 = id8bffc49ba4be4bd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v95, a0, a1);
				v155 = ceq_r(v153, R([vdupq_n_u32(0); 2]));
				v156 = and_r(v95, v155);
				v157 = any(&v156);
				if v157 {
					v160 = (((v55 as u64)) as *const u32).read_unaligned();
					(((v59 as u64)) as *mut u32).write_unaligned(v160);
					v162 = orr_r(v94, v156);
					v165 = v162;
					break 'b15;
				} else {
					v165 = v94;
					break 'b15;
				}
			}
			v166 = bic_r(v95, v165);
			v167 = any(&v166);
			if v167 {
				(v171, v172) = (v166, splat(0u32 as u32));
				'l18: loop {
					'b23: {
						v173 = any(&v171);
						if v173 {
							'b24: {
								v175 = (((v70 as u64)) as *const u32).read_unaligned();
								v176 = clt_r(v172, splat(v175 as u32));
								v177 = v176;
								v178 = and_r(v171, v177);
								v179 = fla((cx.fp as u64).wrapping_add(568), 80);
								v180 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
								v182 = and_r(v176, clt_r(v172, v180));
								v183 = v182;
								v184 = and_r(v171, v183);
								v185 = any(&v184);
								if v185 {
									v188 = fla((cx.fp as u64).wrapping_add(536), 80);
									v189 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
									v192 = lda_u8(add64(v189, cat_w(v172, R([vdupq_n_u32(0); 2]))), v184);
									v193 = v192;
									v195 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v202 = bsl_r(v184, ceq_r(v193, and_r((lo::<2, 4>(shrv64(splat64(v195 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v172), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v182);
									v205 = v202;
									break 'b24;
								} else {
									v205 = v182;
									break 'b24;
								}
							}
							v206 = v205;
							v207 = and_r(v171, v206);
							v208 = any(&v207);
							if v208 {
								v211 = bsl_r(v207, add_r(v172, splat(1u32 as u32)), v172);
								v212 = bic_r(v207, v165);
								(v171, v172) = (v212, v211);
								continue 'l18;
							} else {
								(v215, v216, v217) = (v166, 0u32, v165);
								break 'b23;
							}
						} else {
							(v215, v216, v217) = (v166, 0u32, v165);
							break 'b23;
						}
					}
					'l23: loop {
						'b31: {
							v218 = any(&v215);
							if v218 {
								'b32: {
									v224 = (v216 < 2u32);
									if v224 {
										v227 = (((v70 as u64)) as *const u32).read_unaligned();
										v229 = bsl_r(v215, clt_r(v172, splat(v227 as u32)), splat(if v224 { u32::MAX } else { 0 }));
										v232 = v229;
										break 'b32;
									} else {
										v232 = splat(if v224 { u32::MAX } else { 0 });
										break 'b32;
									}
								}
								v233 = v232;
								v234 = and_r(v215, v233);
								v235 = any(&v234);
								if v235 {
									'b42: {
										v237 = (v216 == 1u32);
										if v237 {
											v240 = (((v70 as u64)) as *const u32).read_unaligned();
											v242 = bsl_r(v234, splat(if ((v240 == 1u32)) { u32::MAX } else { 0 }), splat(if v237 { u32::MAX } else { 0 }));
											v245 = v242;
											break 'b42;
										} else {
											v245 = splat(if v237 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									'b52: {
										v246 = v245;
										v247 = and_r(v234, v246);
										v248 = fla((cx.fp as u64).wrapping_add(544), 80);
										v249 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
										v251 = and_r(v245, ne64(v249, splat64(0u64 as u64)));
										v252 = v251;
										v253 = and_r(v234, v252);
										v254 = fla((cx.fp as u64).wrapping_add(552), 80);
										v255 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
										v258 = and_r(v251, cne_r(v255, splat(2u32 as u32)));
										v259 = and_r(v234, v258);
										v260 = any(&v259);
										if v260 {
											v262 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
											v264 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v268 = id5857985c94ee1b0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v259, v262, splat(((((v264.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
											v270 = ne64(v268, splat64(0u64 as u64));
											v271 = and_r(v259, v270);
											v272 = any(&v271);
											if v272 {
												'b57: {
													v279 = fla((cx.fp as u64).wrapping_add(6400), 8);
													v280 = if54c151f71646278(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v271, a0, 0u32);
													v281 = fla((cx.fp as u64).wrapping_add(6656), 8);
													v282 = (l64(v268)[first(&v271) & 7] as u64);
													v284 = eq64(v268, splat64(v282 as u64));
													v285 = bic_r(v271, v284);
													v286 = any(&v285);
													if v286 {
														i398580042e012710(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v271, v268, splat64(v280 as u64));
														v290 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v271, 8);
														break 'b57;
													} else {
														i36477fec884f2468(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v271, v282, v280);
														v294 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v271, 8);
														break 'b57;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v271, 8);
												(((v63 as u64)) as *mut u32).write_unaligned(5u32);
												v299 = a0.wrapping_add(336u64);
												v301 = add64(v268, splat64(136u64 as u64));
												v302 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
												v304 = sub64(v301, v302);
												(((v299 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(({ let w0 = l64(v304); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v271)] as u32));
												v308 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
												(((v55 as u64)) as *mut u32).write_unaligned((words2(v308)[last(&v271)] as u32));
												v310 = fla((cx.fp as u64).wrapping_add(6404), 8);
												v311 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
												(((v59 as u64)) as *mut u32).write_unaligned((words2(v311)[last(&v271)] as u32));
												v313 = orr_r(v217, v271);
												v275 = v313;
												break 'b52;
											} else {
												v275 = v217;
												break 'b52;
											}
										} else {
											v275 = v217;
											break 'b52;
										}
									}
									'b59: {
										v276 = bic_r(v234, v275);
										v277 = any(&v276);
										if v277 {
											v315 = fla((cx.fp as u64).wrapping_add(8704), 80);
											cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v276, 80);
											v317 = fla((cx.fp as u64).wrapping_add(8768), 80);
											v318 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
											v319 = v318;
											v320 = bic_r(v276, v319);
											v321 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
											v323 = lda_u32(add64(v321, splat64(36u64 as u64)), v320);
											v324 = bsl_r(v320, v323, splat(0u32 as u32));
											(v331, v332, v333) = (v276, 0u32, v275);
											'l58: loop {
												v334 = any(&v331);
												if v334 {
													v337 = clt_r(splat(v332 as u32), v324);
													v338 = and_r(v331, v337);
													v339 = any(&v338);
													if v339 {
														'b68: {
															v342 = i510445097ca77c33(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v338, v41, v332);
															v344 = lda_u32(add64(v342, splat64(0u64 as u64)), v338);
															v346 = lda_u32(add64(v342, splat64(4u64 as u64)), v338);
															v347 = (v216 == 0u32);
															if v347 {
																v350 = ceq_r(v346, splat(2u32 as u32));
																v351 = v350;
																v352 = and_r(v338, v351);
																v353 = (((base_on(&v352, (v70 as u64)) as u64)) as *const u32).read_unaligned();
																v356 = and_r(and_r(v350, cge_r(v344, splat(v353 as u32))), splat(1));
																v366 = v356;
																break 'b68;
															} else {
																v358 = ceq_r(v346, splat(0u32 as u32));
																v359 = v358;
																v360 = and_r(v338, v359);
																v361 = (((base_on(&v360, (v70 as u64)) as u64)) as *const u32).read_unaligned();
																v364 = and_r(and_r(v358, ceq_r(v344, splat(v361 as u32))), splat(1));
																v366 = v364;
																break 'b68;
															}
														}
														v367 = cne_r(v366, R([vdupq_n_u32(0); 2]));
														(v369, v370, v371) = (v338, 0u32, v367);
														'l69: loop {
															'b74: {
																v372 = any(&v369);
																if v372 {
																	'b75: {
																		v383 = (((v70 as u64)) as *const u32).read_unaligned();
																		v384 = (v370 < v383);
																		if v384 {
																			v387 = bsl_r(v369, v371, splat(if v384 { u32::MAX } else { 0 }));
																			v390 = v387;
																			break 'b75;
																		} else {
																			v390 = splat(if v384 { u32::MAX } else { 0 });
																			break 'b75;
																		}
																	}
																	v391 = v390;
																	v392 = and_r(v369, v391);
																	v393 = any(&v392);
																	if v393 {
																		v395 = add64(v342, splat64(8u64 as u64));
																		v399 = lda_u16(add64(v395, splat64(((2u32.wrapping_mul(v370) as u64)) as u64)), v392);
																		v400 = v399;
																		v402 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																		v409 = bsl_r(v392, ceq_r(v400, splat(((((v402.wrapping_shr(((4u32.wrapping_mul(v370) as u64)) as u32) as u32)) & 15u32)) as u32)), v371);
																		v410 = bic_r(v392, v333);
																		v411 = any(&v410);
																		if v411 {
																			v414 = v370.wrapping_add(1u32);
																			(v369, v370, v371) = (v410, v414, v409);
																			continue 'l69;
																		} else {
																			v374 = v409;
																			break 'b74;
																		}
																	} else {
																		v374 = v371;
																		break 'b74;
																	}
																} else {
																	v374 = v371;
																	break 'b74;
																}
															}
															'b82: {
																v375 = bic_r(v338, v333);
																v377 = ceq_r(v374, R([vdupq_n_u32(0); 2]));
																v378 = and_r(v375, v377);
																v379 = bic_r(v375, v378);
																v380 = bic_r(v379, v333);
																v381 = any(&v380);
																if v381 {
																	if v347 {
																		(((v63 as u64)) as *mut u32).write_unaligned(4u32);
																		idf0c0d454a12af9d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v380, splat64(a0 as u64), v342);
																		v425 = orr_r(v333, v380);
																		v419 = v425;
																		break 'b82;
																	} else {
																		if v381 {
																			'b93: {
																				if v381 {
																					v452 = (((v70 as u64)) as *const u32).read_unaligned();
																					if ((0u32 < v452)) {
																						(v430, v431) = (splat64(2611923443488327891u64 as u64), 0u32);
																						'l94: loop {
																							v432 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																							v433 = if54c151f71646278(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v380, a0, v431);
																							v435 = i5a7d6956e4d7ee6c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v380, v432, 0u32, v430, splat64(((v433 as u64)) as u64));
																							if v381 {
																								v458 = v431.wrapping_add(1u32);
																								if v381 {
																									v461 = (((v70 as u64)) as *const u32).read_unaligned();
																									if ((v458 < v461)) {
																										(v430, v431) = (v435, v458);
																										continue 'l94;
																									} else {
																										v437 = v435;
																										break 'b93;
																									}
																								} else {
																									v437 = v435;
																									break 'b93;
																								}
																							} else {
																								v437 = v435;
																								break 'b93;
																							}
																						}
																					} else {
																						v437 = splat64(2611923443488327891u64 as u64);
																						break 'b93;
																					}
																				} else {
																					v437 = splat64(2611923443488327891u64 as u64);
																					break 'b93;
																				}
																			}
																			v438 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																			v439 = id76d4e68c49b1dbd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v380, v438, 0u32, v332, v437);
																			(((v63 as u64)) as *mut u32).write_unaligned(1u32);
																			(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v332);
																			(((v55 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(shr64(v439, (32u64 as u32) % 64))))[last(&v380)] as u32));
																			v446 = (((v55 as u64)) as *const u32).read_unaligned();
																			(((v59 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v446 as u32), (lo::<2, 4>(v439))))[last(&v380)] as u32));
																			v450 = orr_r(v333, v380);
																			v419 = v450;
																			break 'b82;
																		} else {
																			v419 = v333;
																			break 'b82;
																		}
																	}
																} else {
																	v419 = v333;
																	break 'b82;
																}
															}
															v420 = bic_r(v338, v419);
															v421 = any(&v420);
															if v421 {
																v467 = v332.wrapping_add(1u32);
																(v331, v332, v333) = (v420, v467, v419);
																continue 'l58;
															} else {
																v327 = v419;
																break 'b59;
															}
														}
													} else {
														v327 = v333;
														break 'b59;
													}
												} else {
													v327 = v333;
													break 'b59;
												}
											}
										} else {
											v327 = v275;
											break 'b59;
										}
									}
									v328 = bic_r(v234, v327);
									v329 = any(&v328);
									if v329 {
										v470 = v216.wrapping_add(1u32);
										(v215, v216, v217) = (v328, v470, v327);
										continue 'l23;
									} else {
										v220 = v327;
										break 'b31;
									}
								} else {
									v220 = v217;
									break 'b31;
								}
							} else {
								v220 = v217;
								break 'b31;
							}
						}
						v221 = bic_r(v166, v220);
						v222 = any(&v221);
						if v222 {
							v474 = ceq_r(v172, splat(0u32 as u32));
							v475 = and_r(v221, v474);
							v476 = orr_r(v220, v475);
							v477 = bic_r(v221, v476);
							v478 = any(&v477);
							if v478 {
								v481 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
								v482 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
								(v485, v486, v487) = (v477, v481, v482);
								'l41: loop {
									'b49: {
										v488 = any(&v485);
										if v488 {
											v496 = clt_r(v486, v487);
											v497 = and_r(v485, v496);
											v498 = any(&v497);
											if v498 {
												v502 = R(core::array::from_fn(|r| vshlq_u32(add_r(v486, v487).0[r], vdupq_n_s32(-1))));
												v503 = ieccfc9aa2ab59414(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v497, splat64(a0 as u64), v41, v502, v172);
												v505 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v503.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v506 = and_r(v497, v505);
												v507 = bic_r(v497, v505);
												v509 = bsl_r(v506, add_r(v502, splat(1u32 as u32)), v486);
												v510 = bsl_r(v507, v502, v487);
												v511 = bic_r(v497, v476);
												(v485, v486, v487) = (v511, v509, v510);
												continue 'l41;
											} else {
												break 'b49;
											}
										} else {
											break 'b49;
										}
									}
									(((v63 as u64)) as *mut u32).write_unaligned(0u32);
									(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v172)[last(&v477)] as u32));
									(((v55 as u64)) as *mut u32).write_unaligned((words2(v486)[last(&v477)] as u32));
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
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `px_insert`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6dfcf4b363c99f27(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v78: R<2>;
	let mut v87: u32;
	v0 = k;
	v15 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = lda_u32(add64(a0, cat_w(v15, R([vdupq_n_u32(0); 2]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v30 = add_r(v15, splat(4u32 as u32));
					v31 = 5u32.wrapping_mul(v21);
					v37 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 2]))), v26);
					v39 = cne_r(v37, a2);
					v40 = and_r(v26, v39);
					v41 = bic_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v56 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v62 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v63 = i7cc9a419ad894dc6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v41, a3, a4, a2, v50);
						v70 = add64(a0, cat_w(add_r(v62, mul_r(splat(4u32 as u32), and_r(and_r(v63, sub_r(v56, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 2])));
						v72 = { let a = l64(v70); let xs = words2(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						v78 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						sta_u32(add64(a0, cat_w(add_r(v78, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v41, v72);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				if v27 {
					v87 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v87);
					continue 'l1;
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

/// `phase_bloom_clear`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6e0c7245d24dc5c0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32(add64(a2, splat64(220u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = ib5a9654e43e9913d(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v1, a1, v14, v22, a3);
		sta_u64(add64(a1, cat_w(v25, R([vdupq_n_u32(0); 2]))), v1, splat64(0u64 as u64));
		return ;
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6e441ac99b16c07b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i0ebb812a2adb5fe1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6e8e294db238b619(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v59: R<2>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v119: R<2>;
	let mut v124: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v147: R<2>;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v178: R<2>;
	let mut v179: u32;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v250: R<2>;
	let mut v251: u32;
	let mut v189: u32;
	let mut v192: u32;
	let mut v196: u32;
	let mut v200: u32;
	let mut v201: bool;
	let mut v252: bool;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v302: R<2>;
	let mut v303: u32;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v261: u32;
	let mut v264: u64;
	let mut v265: u32;
	let mut v267: bool;
	let mut v304: bool;
	let mut v217: u32;
	let mut v221: u32;
	let mut v222: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v272: u32;
	let mut v277: u32;
	let mut v281: u32;
	let mut v282: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v352: R<2>;
	let mut v353: u32;
	let mut v240: bool;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v231: u64;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v235: u32;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v313: u32;
	let mut v317: u32;
	let mut v318: bool;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v324: u32;
	let mut v326: bool;
	let mut v354: bool;
	let mut v245: R<2>;
	let mut v247: u32;
	let mut v291: u32;
	let mut v329: bool;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v387: R<2>;
	let mut v388: u32;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v363: u32;
	let mut v367: u32;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v394: bool;
	let mut v299: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v409: u32;
	let mut v412: u32;
	let mut v416: u32;
	let mut v420: u32;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v349: u32;
	let mut v384: u32;
	let mut v429: bool;
	let mut v440: R<2>;
	let mut v441: u32;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v569: u32;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v447: bool;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v582: bool;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v557: u32;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v460: u32;
	let mut v464: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v478: u32;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v484: u32;
	let mut v599: u32;
	let mut v602: u32;
	let mut v606: u32;
	let mut v610: u32;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v618: R<2>;
	let mut v619: u64;
	let mut v620: u32;
	let mut v621: u64;
	let mut v623: u32;
	let mut v624: u64;
	let mut v626: u64;
	let mut v628: i64;
	let mut v629: i32;
	let mut v630: u32;
	let mut v632: u32;
	let mut v635: i64;
	let mut v636: u32;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: bool;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v660: bool;
	let mut v674: R<2>;
	let mut v675: u32;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v1019: u64;
	let mut v1021: u32;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1027: bool;
	let mut v554: u32;
	let mut v505: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v684: bool;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v1029: u64;
	let mut v513: bool;
	let mut v516: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v977: u32;
	let mut v530: u32;
	let mut v534: u32;
	let mut v535: bool;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v541: R<2>;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v692: u32;
	let mut v697: u32;
	let mut v701: u32;
	let mut v702: u32;
	let mut v706: u32;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v720: u32;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v726: u32;
	let mut v547: bool;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v552: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v748: u64;
	let mut v749: u32;
	let mut v752: R<2>;
	let mut v753: u32;
	let mut v754: R<2>;
	let mut v974: u32;
	let mut v755: bool;
	let mut v780: bool;
	let mut v757: R<2>;
	let mut v784: R<2>;
	let mut v787: R<2>;
	let mut v758: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v772: u64;
	let mut v773: u32;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: u32;
	let mut v778: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v816: R<2>;
	let mut v818: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v792: bool;
	let mut v895: R<2>;
	let mut v896: u32;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v832: R<2>;
	let mut v834: R<2>;
	let mut v839: bool;
	let mut v800: u32;
	let mut v802: R<2>;
	let mut v805: R<2>;
	let mut v899: bool;
	let mut v844: u32;
	let mut v845: u32;
	let mut v846: bool;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: bool;
	let mut v852: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: bool;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: bool;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v858: bool;
	let mut v859: R<2>;
	let mut v862: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: bool;
	let mut v812: u32;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v931: R<2>;
	let mut v934: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v863: R<2>;
	let mut v866: R<2>;
	let mut v868: R<2>;
	let mut v874: R<2>;
	let mut v943: R<2>;
	let mut v944: u32;
	let mut v945: u32;
	let mut v946: bool;
	let mut v947: R<2>;
	let mut v950: R<2>;
	let mut v966: R<2>;
	let mut v968: R<4>;
	let mut v969: R<2>;
	let mut v875: bool;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v954: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: bool;
	let mut v963: u32;
	let mut v880: R<2>;
	let mut v882: R<2>;
	let mut v888: R<2>;
	let mut v890: R<2>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 2]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (cx.fp as u64).wrapping_add(7936);
	v92 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v94 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v101 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v119 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(8u32) as u32), a28);
			v124 = (((v115.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v119, splat(v124 as u32));
			v126 = v125;
			v127 = bic_r(v28, v126);
			v128 = any(&v127);
			if v128 {
				'b8: {
					v131 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v132 = (v131 != 0u32);
					if v132 {
						v147 = splat(if v132 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v143 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v145 = bsl_r(v127, splat(if ((v143 != 0u32)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
						v147 = v145;
						break 'b8;
					}
				}
				v148 = bsl_r(v127, v147, v125);
				v135 = v148;
				break 'b7;
			} else {
				v135 = v125;
				break 'b7;
			}
		}
		v136 = v135;
		v137 = and_r(v28, v136);
		v138 = bic_r(v28, v137);
		v139 = any(&v138);
		if v139 {
			v151 = cne_r(v119, splat(0u32 as u32));
			v152 = and_r(v138, v151);
			v153 = orr_r(v137, v152);
			v154 = bic_r(v138, v153);
			v155 = any(&v154);
			if v155 {
				v158 = (cx.fp as u64).wrapping_add(19968);
				v159 = (cx.fp as u64).wrapping_add(26624);
				id13e49ac5b147d50(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v154, v91, v108);
				v161 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v161 as u64) as *const u8, (v159 as u64) as *mut u8, 208);
				core::ptr::copy((v159 as u64) as *const u8, (v158 as u64) as *mut u8, 208);
				v165 = (((v105.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v166 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v154, v91, v165);
				v167 = ie92b2e3cabc0a872(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v154, v91, v108);
				v169 = (((v166.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v171 = (((v166.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v173 = (((v166.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v174 = v166.wrapping_add(504u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				(v178, v179) = (v154, 0u32);
				'l13: loop {
					'b18: {
						v180 = any(&v178);
						if v180 {
							v183 = splat(if ((v179 < v167)) { u32::MAX } else { 0 });
							v184 = and_r(v178, v183);
							v185 = any(&v184);
							if v185 {
								'b23: {
									v189 = 1200u32.wrapping_add(16u32.wrapping_mul(v179));
									v192 = (((v166.wrapping_add(((v189 as u64))) as u64)) as *const u32).read_unaligned();
									v196 = (((v166.wrapping_add(((v189.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v200 = (((v166.wrapping_add(((v189.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v201 = (v200 == 0u32);
									if v201 {
										v205 = bsl_r(v184, splat(if ((v196 > 0u32)) { u32::MAX } else { 0 }), splat(if v201 { u32::MAX } else { 0 }));
										v208 = v205;
										break 'b23;
									} else {
										v208 = splat(if v201 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								'b35: {
									v209 = v208;
									v210 = and_r(v184, v209);
									v211 = any(&v210);
									if v211 {
										'b40: {
											v217 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v192)) as u64))) as u64)) as *const u32).read_unaligned();
											v221 = (((v166.wrapping_add(((v217.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v222 = (v221 != 0u32);
											v223 = splat(if v222 { u32::MAX } else { 0 });
											v224 = and_r(v210, v223);
											v225 = any(&v224);
											if v225 {
												v240 = if0074251648a9ddf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v224, v166, v217);
												v241 = bsl_r(v224, splat(if v240 { u32::MAX } else { 0 }), splat(if v222 { u32::MAX } else { 0 }));
												v244 = v241;
												break 'b40;
											} else {
												v244 = splat(if v222 { u32::MAX } else { 0 });
												break 'b40;
											}
										}
										v245 = bsl_r(v210, v244, splat(if false { u32::MAX } else { 0 }));
										v228 = v245;
										break 'b35;
									} else {
										v228 = splat(if false { u32::MAX } else { 0 });
										break 'b35;
									}
								}
								v231 = v166.wrapping_add(((v189.wrapping_add(8u32) as u64)));
								v232 = v228;
								v233 = bic_r(v184, v232);
								v235 = (words2(bsl_r(v233, splat(0u32 as u32), splat(1u32 as u32)))[first(&v184) & 7] as u32);
								(((v231 as u64)) as *mut u32).write_unaligned(v235);
								v237 = bic_r(v184, v153);
								v238 = any(&v237);
								if v238 {
									v247 = v179.wrapping_add(1u32);
									(v178, v179) = (v237, v247);
									continue 'l13;
								} else {
									(v250, v251) = (v154, 0u32);
									break 'b18;
								}
							} else {
								(v250, v251) = (v154, 0u32);
								break 'b18;
							}
						} else {
							(v250, v251) = (v154, 0u32);
							break 'b18;
						}
					}
					'l18: loop {
						'b26: {
							v252 = any(&v250);
							if v252 {
								v255 = splat(if ((v251 < v167)) { u32::MAX } else { 0 });
								v256 = and_r(v250, v255);
								v257 = any(&v256);
								if v257 {
									'b36: {
										v261 = 1200u32.wrapping_add(16u32.wrapping_mul(v251));
										v264 = v166.wrapping_add(((v261.wrapping_add(8u32) as u64)));
										v265 = (((v264 as u64)) as *const u32).read_unaligned();
										v267 = (((v265 & 1u32)) != 0u32);
										if v267 {
											v272 = (((v166.wrapping_add(((v261 as u64))) as u64)) as *const u32).read_unaligned();
											v277 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v272)) as u64))) as u64)) as *const u32).read_unaligned();
											v281 = (((v166.wrapping_add(((v277.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v282 = i002756620a584eb6(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v256, v166, v167, v173, v281, v281);
											v283 = bsl_r(v256, splat(if v282 { u32::MAX } else { 0 }), splat(if v267 { u32::MAX } else { 0 }));
											v286 = v283;
											break 'b36;
										} else {
											v286 = splat(if v267 { u32::MAX } else { 0 });
											break 'b36;
										}
									}
									'b49: {
										v287 = v286;
										v288 = and_r(v256, v287);
										v289 = any(&v288);
										if v289 {
											v291 = (((v264 as u64)) as *const u32).read_unaligned();
											(((v264 as u64)) as *mut u32).write_unaligned(((v291 | 2u32)));
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v296 = bic_r(v256, v153);
									v297 = any(&v296);
									if v297 {
										v299 = v251.wrapping_add(1u32);
										(v250, v251) = (v296, v299);
										continue 'l18;
									} else {
										(v302, v303) = (v154, 0u32);
										break 'b26;
									}
								} else {
									(v302, v303) = (v154, 0u32);
									break 'b26;
								}
							} else {
								(v302, v303) = (v154, 0u32);
								break 'b26;
							}
						}
						'l26: loop {
							'b39: {
								v304 = any(&v302);
								if v304 {
									v307 = splat(if ((v303 < v167)) { u32::MAX } else { 0 });
									v308 = and_r(v302, v307);
									v309 = any(&v308);
									if v309 {
										'b50: {
											v313 = 1200u32.wrapping_add(16u32.wrapping_mul(v303));
											v317 = (((v166.wrapping_add(((v313.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v318 = (v317 == 0u32);
											v319 = splat(if v318 { u32::MAX } else { 0 });
											v320 = and_r(v308, v319);
											v324 = (((base_on(&v320, (v166.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v326 = (v318 & ((v324 > 0u32)));
											if v326 {
												v329 = i69cb06f3d2cc2042(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v308, v166, v167, v173, v303);
												v330 = bsl_r(v308, splat(if v329 { u32::MAX } else { 0 }), splat(if v326 { u32::MAX } else { 0 }));
												v333 = v330;
												break 'b50;
											} else {
												v333 = splat(if v326 { u32::MAX } else { 0 });
												break 'b50;
											}
										}
										'b62: {
											v334 = v333;
											v335 = and_r(v308, v334);
											v336 = any(&v335);
											if v336 {
												v340 = v166.wrapping_add(((v313.wrapping_add(8u32) as u64)));
												v341 = (((v340 as u64)) as *const u32).read_unaligned();
												(((v340 as u64)) as *mut u32).write_unaligned(((v341 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v346 = bic_r(v308, v153);
										v347 = any(&v346);
										if v347 {
											v349 = v303.wrapping_add(1u32);
											(v302, v303) = (v346, v349);
											continue 'l26;
										} else {
											(v352, v353) = (v154, 0u32);
											break 'b39;
										}
									} else {
										(v352, v353) = (v154, 0u32);
										break 'b39;
									}
								} else {
									(v352, v353) = (v154, 0u32);
									break 'b39;
								}
							}
							'l39: loop {
								'b53: {
									v354 = any(&v352);
									if v354 {
										v357 = splat(if ((v353 < v167)) { u32::MAX } else { 0 });
										v358 = and_r(v352, v357);
										v359 = any(&v358);
										if v359 {
											'b63: {
												v363 = 1200u32.wrapping_add(16u32.wrapping_mul(v353));
												v367 = (((v166.wrapping_add(((v363.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v370 = splat(if ((((v367 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v371 = and_r(v358, v370);
												v372 = any(&v371);
												if v372 {
													(((v166.wrapping_add(((v363.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v381 = bic_r(v358, v153);
											v382 = any(&v381);
											if v382 {
												v384 = v353.wrapping_add(1u32);
												(v352, v353) = (v381, v384);
												continue 'l39;
											} else {
												(v387, v388, v389, v390, v391, v392, v393) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v387, v388, v389, v390, v391, v392, v393) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v387, v388, v389, v390, v391, v392, v393) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v394 = any(&v387);
										if v394 {
											v403 = splat(if ((v388 < v167)) { u32::MAX } else { 0 });
											v404 = and_r(v387, v403);
											v405 = any(&v404);
											if v405 {
												'b76: {
													v409 = 1200u32.wrapping_add(16u32.wrapping_mul(v388));
													v412 = (((v166.wrapping_add(((v409 as u64))) as u64)) as *const u32).read_unaligned();
													v416 = (((v166.wrapping_add(((v409.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v420 = (((v166.wrapping_add(((v409.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v422 = splat(if ((v420 != 0u32)) { u32::MAX } else { 0 });
													v423 = and_r(v404, v422);
													v424 = bic_r(v404, v423);
													v425 = bic_r(v424, v153);
													v426 = any(&v425);
													if v426 {
														v429 = ib62080b5e4aa1d23(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v425, v166, v167, v173, v388);
														(v440, v441, v442, v443, v444, v445, v446) = (v425, 0u32, v389, v390, v391, v392, v393);
														'l75: loop {
															v447 = any(&v440);
															if v447 {
																v450 = splat(if ((v441 < v416)) { u32::MAX } else { 0 });
																v451 = and_r(v440, v450);
																v452 = any(&v451);
																if v452 {
																	'b101: {
																		'b97: {
																			v460 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v412.wrapping_add(v441))) as u64))) as u64)) as *const u32).read_unaligned();
																			v464 = (((v166.wrapping_add(((v460.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v466 = splat(if ((v464 == 0u32)) { u32::MAX } else { 0 });
																			v467 = and_r(v451, v466);
																			v468 = bic_r(v451, v467);
																			v470 = splat(if ((v464 == 2u32)) { u32::MAX } else { 0 });
																			v471 = and_r(v468, v470);
																			v472 = bsl_r(v471, splat(3u32 as u32), splat(0u32 as u32));
																			v473 = orr_r(v467, v471);
																			v474 = bic_r(v468, v473);
																			v478 = (((base_on(&v474, (v166.wrapping_add(((v460.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v480 = splat(if ((v478 == 4294967295u32)) { u32::MAX } else { 0 });
																			v481 = bic_r(v474, v480);
																			v484 = (words2(bsl_r(v474, bsl_r(v481, splat(2u32 as u32), splat(1u32 as u32)), v472))[first(&v451) & 7] as u32);
																			if v429 {
																				if ((v484 == 3u32)) {
																					(v493, v494, v495, v496, v497) = (v442, v443, v444, v445, v446);
																					break 'b101;
																				} else {
																					break 'b97;
																				}
																			} else {
																				break 'b97;
																			}
																		}
																		if v452 {
																			'b115: {
																				if ((v484 == 0u32)) {
																					v505 = bsl_r(v451, add_r(v442, splat(1u32 as u32)), v442);
																					(v509, v510, v511, v512) = (v505, v443, v444, v445);
																					break 'b115;
																				} else {
																					if ((v484 == 1u32)) {
																						v516 = bsl_r(v451, add_r(v443, splat(1u32 as u32)), v443);
																						(v509, v510, v511, v512) = (v442, v516, v444, v445);
																						break 'b115;
																					} else {
																						if ((v484 == 2u32)) {
																							v521 = bsl_r(v451, add_r(v444, splat(1u32 as u32)), v444);
																							(v509, v510, v511, v512) = (v442, v443, v521, v445);
																							break 'b115;
																						} else {
																							v524 = bsl_r(v451, add_r(v445, splat(1u32 as u32)), v445);
																							(v509, v510, v511, v512) = (v442, v443, v444, v524);
																							break 'b115;
																						}
																					}
																				}
																			}
																			'b130: {
																				v513 = (v484 == 2u32);
																				if v513 {
																					'b133: {
																						v530 = (((v166.wrapping_add(((v460.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v534 = (((v166.wrapping_add(((v460.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v535 = (v530 == v534);
																						v536 = splat(if v535 { u32::MAX } else { 0 });
																						v537 = bic_r(v451, v536);
																						v538 = any(&v537);
																						if v538 {
																							v547 = i002756620a584eb6(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v537, v166, v167, v173, v530, v534);
																							v548 = bsl_r(v537, splat(if v547 { u32::MAX } else { 0 }), splat(if v535 { u32::MAX } else { 0 }));
																							v551 = v548;
																							break 'b133;
																						} else {
																							v551 = splat(if v535 { u32::MAX } else { 0 });
																							break 'b133;
																						}
																					}
																					v552 = bsl_r(v451, v551, splat(if v513 { u32::MAX } else { 0 }));
																					v541 = v552;
																					break 'b130;
																				} else {
																					v541 = splat(if v513 { u32::MAX } else { 0 });
																					break 'b130;
																				}
																			}
																			v542 = v541;
																			v543 = and_r(v451, v542);
																			v545 = bsl_r(v543, add_r(v446, splat(1u32 as u32)), v446);
																			(v493, v494, v495, v496, v497) = (v509, v510, v511, v512, v545);
																			break 'b101;
																		} else {
																			(v493, v494, v495, v496, v497) = (v442, v443, v444, v445, v446);
																			break 'b101;
																		}
																	}
																	v498 = bic_r(v451, v153);
																	v499 = any(&v498);
																	if v499 {
																		v554 = v441.wrapping_add(1u32);
																		(v440, v441, v442, v443, v444, v445, v446) = (v498, v554, v493, v494, v495, v496, v497);
																		continue 'l75;
																	} else {
																		(v432, v433, v434, v435, v436) = (v493, v494, v495, v496, v497);
																		break 'b76;
																	}
																} else {
																	(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																	break 'b76;
																}
															} else {
																(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																break 'b76;
															}
														}
													} else {
														(v432, v433, v434, v435, v436) = (v389, v390, v391, v392, v393);
														break 'b76;
													}
												}
												v437 = bic_r(v404, v153);
												v438 = any(&v437);
												if v438 {
													v557 = v388.wrapping_add(1u32);
													(v387, v388, v389, v390, v391, v392, v393) = (v437, v557, v432, v433, v434, v435, v436);
													continue 'l53;
												} else {
													(v396, v397, v398, v399, v400) = (v432, v433, v434, v436, v435);
													break 'b66;
												}
											} else {
												(v396, v397, v398, v399, v400) = (v389, v390, v391, v393, v392);
												break 'b66;
											}
										} else {
											(v396, v397, v398, v399, v400) = (v389, v390, v391, v393, v392);
											break 'b66;
										}
									}
									if v155 {
										v561 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), v396));
										v563 = add_r(v561, mul_r(splat(4u32 as u32), v397));
										v565 = add_r(v563, mul_r(splat(4u32 as u32), v398));
										(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v399, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v582 = any(&v568);
												if v582 {
													v593 = splat(if ((v569 < v167)) { u32::MAX } else { 0 });
													v594 = and_r(v568, v593);
													v595 = any(&v594);
													if v595 {
														'b98: {
															v599 = 1200u32.wrapping_add(16u32.wrapping_mul(v569));
															v602 = (((v166.wrapping_add(((v599 as u64))) as u64)) as *const u32).read_unaligned();
															v606 = (((v166.wrapping_add(((v599.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v610 = (((v166.wrapping_add(((v599.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v612 = splat(if ((v610 != 0u32)) { u32::MAX } else { 0 });
															v613 = and_r(v594, v612);
															v614 = any(&v613);
															if v614 {
																v618 = bsl_r(v613, add_r(v570, splat(1u32 as u32)), v570);
																v619 = (cx.fp as u64).wrapping_add(20144);
																v620 = (((v619 as u64)) as *const u32).read_unaligned();
																v621 = (cx.fp as u64).wrapping_add(45568);
																core::ptr::copy((v91 as u64) as *const u8, (v621 as u64) as *mut u8, 176);
																v623 = ibb80c4dccdb3f343(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v620, v569);
																v624 = (cx.fp as u64).wrapping_add(51968);
																ifb27514bbc292a9c(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v623);
																v626 = (cx.fp as u64).wrapping_add(64000);
																core::ptr::copy((v626 as u64) as *const u8, (v624 as u64) as *mut u8, 80);
																v628 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v624, v569, 0u32);
																v629 = (v628 as i32);
																v630 = (((v619 as u64)) as *const u32).read_unaligned();
																core::ptr::copy((v91 as u64) as *const u8, (v621 as u64) as *mut u8, 176);
																v632 = ibb80c4dccdb3f343(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v630, v569);
																ifb27514bbc292a9c(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v632);
																core::ptr::copy((v626 as u64) as *const u8, (v624 as u64) as *mut u8, 80);
																v635 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v624, v569, 1u32);
																v636 = (v635 as u32);
																v637 = ceq_r(v571, splat(0u32 as u32));
																v639 = orr_r(v637, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v629 as u32).0[r]), vreinterpretq_s32_u32(v572.0[r])))));
																v640 = ceq_r(splat(v629 as u32), v572);
																v644 = orr_r(v639, and_r(v640, clt_r(splat(v636 as u32), v573)));
																v645 = and_r(v613, v644);
																v646 = bsl_r(v645, splat(v629 as u32), v572);
																v647 = bsl_r(v645, splat(v636 as u32), v573);
																v648 = bsl_r(v645, splat(v610 as u32), v571);
																(v651, v652, v653, v654, v655) = (v613, v618, v648, v646, v647);
																break 'b98;
															} else {
																(v651, v652, v653, v654, v655) = (v59, v570, v571, v572, v573);
																break 'b98;
															}
														}
														'b112: {
															v656 = bic_r(v594, v651);
															v657 = bic_r(v656, v153);
															v658 = any(&v657);
															if v658 {
																v660 = ib62080b5e4aa1d23(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v657, v166, v167, v173, v569);
																(v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v657, 0u32, v574, v575, v576, v577, v578, v579, v580, v581);
																'l111: loop {
																	v684 = any(&v674);
																	if v684 {
																		v687 = splat(if ((v675 < v606)) { u32::MAX } else { 0 });
																		v688 = and_r(v674, v687);
																		v689 = any(&v688);
																		if v689 {
																			'b137: {
																				'b136: {
																					v692 = v602.wrapping_add(v675);
																					v697 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v692)) as u64))) as u64)) as *const u32).read_unaligned();
																					v701 = (((v166.wrapping_add(((v697.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v702 = v697.wrapping_add(48u32);
																					v706 = (((v166.wrapping_add(((v697.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v708 = splat(if ((v706 == 0u32)) { u32::MAX } else { 0 });
																					v709 = and_r(v688, v708);
																					v710 = bic_r(v688, v709);
																					v712 = splat(if ((v706 == 2u32)) { u32::MAX } else { 0 });
																					v713 = and_r(v710, v712);
																					v714 = bsl_r(v713, splat(3u32 as u32), splat(0u32 as u32));
																					v715 = orr_r(v709, v713);
																					v716 = bic_r(v710, v715);
																					v720 = (((base_on(&v716, (v166.wrapping_add(((v697.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v722 = splat(if ((v720 == 4294967295u32)) { u32::MAX } else { 0 });
																					v723 = bic_r(v716, v722);
																					v726 = (words2(bsl_r(v716, bsl_r(v723, splat(2u32 as u32), splat(1u32 as u32)), v714))[first(&v688) & 7] as u32);
																					if v660 {
																						if ((v726 == 3u32)) {
																							(v735, v736, v737, v738, v739, v740, v741, v742) = (v676, v677, v678, v679, v680, v681, v682, v683);
																							break 'b137;
																						} else {
																							break 'b136;
																						}
																					} else {
																						break 'b136;
																					}
																				}
																				if v689 {
																					v748 = v166.wrapping_add(((v697.wrapping_add(8u32) as u64)));
																					v749 = (((v748 as u64)) as *const u32).read_unaligned();
																					(v752, v753, v754) = (v688, 0u32, splat(4294967295u32 as u32));
																					'l142: loop {
																						'b147: {
																							v755 = any(&v752);
																							if v755 {
																								'b148: {
																									v780 = (v753 < 8u32);
																									if v780 {
																										v784 = bsl_r(v752, ceq_r(v754, splat(4294967295u32 as u32)), splat(if v780 { u32::MAX } else { 0 }));
																										v787 = v784;
																										break 'b148;
																									} else {
																										v787 = splat(if v780 { u32::MAX } else { 0 });
																										break 'b148;
																									}
																								}
																								v788 = v787;
																								v789 = and_r(v752, v788);
																								v790 = any(&v789);
																								if v790 {
																									'b161: {
																										v792 = (v749 != 0u32);
																										if v792 {
																											v800 = (((v166.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v753))) as u64))) as u64)) as *const u32).read_unaligned();
																											v802 = bsl_r(v789, splat(if ((v800 == v749)) { u32::MAX } else { 0 }), splat(if v792 { u32::MAX } else { 0 }));
																											v805 = v802;
																											break 'b161;
																										} else {
																											v805 = splat(if v792 { u32::MAX } else { 0 });
																											break 'b161;
																										}
																									}
																									v806 = v805;
																									v807 = and_r(v789, v806);
																									v808 = bsl_r(v807, splat(v753 as u32), v754);
																									v809 = bic_r(v789, v153);
																									v810 = any(&v809);
																									if v810 {
																										v812 = v753.wrapping_add(1u32);
																										(v752, v753, v754) = (v809, v812, v808);
																										continue 'l142;
																									} else {
																										v757 = v808;
																										break 'b147;
																									}
																								} else {
																									v757 = v754;
																									break 'b147;
																								}
																							} else {
																								v757 = v754;
																								break 'b147;
																							}
																						}
																						'b153: {
																							v758 = bic_r(v688, v153);
																							if any(&v758) { (((v166.wrapping_add(((v697.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v757)[last(&v758)] as u32)); }
																							v763 = ceq_r(v757, splat(4294967295u32 as u32));
																							v764 = (v726 == 0u32);
																							v766 = and_r(v763, splat(if v764 { u32::MAX } else { 0 }));
																							v767 = and_r(v758, v766);
																							v769 = bsl_r(v767, add_r(v676, splat(1u32 as u32)), v676);
																							v772 = v166.wrapping_add(((v697.wrapping_add(28u32) as u64)));
																							v773 = (((base_on(&v758, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																							v775 = cgt_r(splat(v773 as u32), v677);
																							v776 = and_r(v758, v775);
																							v777 = (((base_on(&v776, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																							v778 = bsl_r(v776, splat(v777 as u32), v677);
																							if v764 {
																								v816 = bsl_r(v758, add_r(v678, splat(1u32 as u32)), v678);
																								v818 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), v678));
																								{ let i = words2(v818); stj_u32(v758, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v825, v826, v827, v828, v829) = (v816, v679, v680, v681, v682);
																								break 'b153;
																							} else {
																								if ((v726 == 1u32)) {
																									v832 = bsl_r(v758, add_r(v679, splat(1u32 as u32)), v679);
																									v834 = add_r(v561, mul_r(splat(4u32 as u32), v679));
																									{ let i = words2(v834); stj_u32(v758, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v825, v826, v827, v828, v829) = (v678, v832, v680, v681, v682);
																									break 'b153;
																								} else {
																									'b166: {
																										v839 = (v726 == 2u32);
																										if v839 {
																											'b172: {
																												v844 = (((base_on(&v758, (v166.wrapping_add(((v702.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v845 = (((base_on(&v758, (v748 as u64)) as u64)) as *const u32).read_unaligned();
																												v846 = (v844 == v845);
																												v847 = splat(if v846 { u32::MAX } else { 0 });
																												v848 = bic_r(v758, v847);
																												v849 = any(&v848);
																												if v849 {
																													v858 = i002756620a584eb6(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v848, v166, v167, v173, v844, v845);
																													v859 = bsl_r(v848, splat(if v858 { u32::MAX } else { 0 }), splat(if v846 { u32::MAX } else { 0 }));
																													v862 = v859;
																													break 'b172;
																												} else {
																													v862 = splat(if v846 { u32::MAX } else { 0 });
																													break 'b172;
																												}
																											}
																											v863 = bsl_r(v758, v862, splat(if v839 { u32::MAX } else { 0 }));
																											v852 = v863;
																											break 'b166;
																										} else {
																											v852 = splat(if v839 { u32::MAX } else { 0 });
																											break 'b166;
																										}
																									}
																									'b179: {
																										v853 = v852;
																										v854 = and_r(v758, v853);
																										v855 = bic_r(v758, v853);
																										v856 = any(&v854);
																										if v856 {
																											v866 = bsl_r(v854, add_r(v680, splat(1u32 as u32)), v680);
																											v868 = add_r(v563, mul_r(splat(4u32 as u32), v680));
																											{ let i = words2(v868); stj_u32(v854, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v874 = v866;
																											break 'b179;
																										} else {
																											v874 = v680;
																											break 'b179;
																										}
																									}
																									v875 = any(&v855);
																									if v875 {
																										if v839 {
																											v880 = bsl_r(v855, add_r(v681, splat(1u32 as u32)), v681);
																											v882 = add_r(v563, mul_r(splat(4u32 as u32), v681));
																											{ let i = words2(v882); stj_u32(v855, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v825, v826, v827, v828, v829) = (v678, v679, v874, v880, v682);
																											break 'b153;
																										} else {
																											v888 = bsl_r(v855, add_r(v682, splat(1u32 as u32)), v682);
																											v890 = add_r(v565, mul_r(splat(4u32 as u32), v682));
																											{ let i = words2(v890); stj_u32(v855, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v825, v826, v827, v828, v829) = (v678, v679, v874, v681, v888);
																											break 'b153;
																										}
																									} else {
																										(v825, v826, v827, v828, v829) = (v678, v679, v874, v681, v682);
																										break 'b153;
																									}
																								}
																							}
																						}
																						(v895, v896, v897, v898) = (v758, 0u32, splat(v702 as u32), v683);
																						'l158: loop {
																							'b171: {
																								v899 = any(&v895);
																								if v899 {
																									v905 = splat(if ((v896 < v701)) { u32::MAX } else { 0 });
																									v906 = and_r(v895, v905);
																									v907 = any(&v906);
																									if v907 {
																										'b180: {
																											v912 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v897), 1);
																											v913 = add_r(v897, splat(4u32 as u32));
																											v916 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v913), 1);
																											v917 = add_r(v897, splat(8u32 as u32));
																											v920 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v917), 1);
																											v921 = add_r(v897, splat(12u32 as u32));
																											v924 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v921), 1);
																											v925 = add_r(v897, splat(28u32 as u32));
																											v928 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v925), 1);
																											v929 = cne_r(v912, splat(5u32 as u32));
																											v931 = and_r(v929, cne_r(v912, splat(7u32 as u32)));
																											v934 = and_r(v931, ceq_r(and_r(v924, splat(255u32 as u32)), splat(255u32 as u32)));
																											v936 = and_r(v934, cne_r(v928, splat(0u32 as u32)));
																											v937 = v936;
																											v938 = and_r(v906, v937);
																											v939 = any(&v938);
																											if v939 {
																												v943 = orr_r(v920, R(core::array::from_fn(|r| vshlq_u32(v928.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v944 = (words2(v916)[first(&v938) & 7] as u32);
																												v945 = (words2(v943)[first(&v938) & 7] as u32);
																												v946 = ie4634470f9f2d275(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v938, v166, v169, v171, v944, v945);
																												v947 = bsl_r(v938, splat(if v946 { u32::MAX } else { 0 }), v936);
																												v950 = v947;
																												break 'b180;
																											} else {
																												v950 = v936;
																												break 'b180;
																											}
																										}
																										v951 = v950;
																										v952 = and_r(v906, v951);
																										v954 = bsl_r(v952, add_r(v898, splat(1u32 as u32)), v898);
																										v959 = bsl_r(v906, add_r(v897, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v920)))), v897);
																										v960 = bic_r(v906, v153);
																										v961 = any(&v960);
																										if v961 {
																											v963 = v896.wrapping_add(1u32);
																											(v895, v896, v897, v898) = (v960, v963, v959, v954);
																											continue 'l158;
																										} else {
																											(v901, v902) = (v959, v954);
																											break 'b171;
																										}
																									} else {
																										(v901, v902) = (v897, v898);
																										break 'b171;
																									}
																								} else {
																									(v901, v902) = (v897, v898);
																									break 'b171;
																								}
																							}
																							if v660 {
																								v966 = add_r(v901, splat(12u32 as u32));
																								v968 = add64(splat64(v166 as u64), cat_w(v966, R([vdupq_n_u32(0); 2])));
																								v969 = ld_u32(base_on(&v758, 0u64.wrapping_add((v166 as u64))), ix_on(v758, v966), 1);
																								{ let i = words2(v966); stj_u32(v758, orr_r(v969, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v735, v736, v737, v738, v739, v740, v741, v742) = (v769, v778, v825, v826, v827, v828, v829, v902);
																								break 'b137;
																							} else {
																								(v735, v736, v737, v738, v739, v740, v741, v742) = (v769, v778, v825, v826, v827, v828, v829, v902);
																								break 'b137;
																							}
																						}
																					}
																				} else {
																					(v735, v736, v737, v738, v739, v740, v741, v742) = (v676, v677, v678, v679, v680, v681, v682, v683);
																					break 'b137;
																				}
																			}
																			v743 = bic_r(v688, v153);
																			v744 = any(&v743);
																			if v744 {
																				v974 = v675.wrapping_add(1u32);
																				(v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v743, v974, v735, v736, v737, v738, v739, v740, v741, v742);
																				continue 'l111;
																			} else {
																				(v663, v664, v665, v666, v667, v668, v669, v670) = (v735, v736, v737, v738, v739, v740, v741, v742);
																				break 'b112;
																			}
																		} else {
																			(v663, v664, v665, v666, v667, v668, v669, v670) = (v676, v677, v678, v679, v680, v681, v682, v683);
																			break 'b112;
																		}
																	} else {
																		(v663, v664, v665, v666, v667, v668, v669, v670) = (v676, v677, v678, v679, v680, v681, v682, v683);
																		break 'b112;
																	}
																}
															} else {
																(v663, v664, v665, v666, v667, v668, v669, v670) = (v574, v575, v576, v577, v578, v579, v580, v581);
																break 'b112;
															}
														}
														v671 = bic_r(v594, v153);
														v672 = any(&v671);
														if v672 {
															v977 = v569.wrapping_add(1u32);
															(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581) = (v671, v977, v652, v653, v654, v655, v663, v664, v665, v666, v667, v668, v669, v670);
															continue 'l77;
														} else {
															(v584, v585, v586, v587, v588, v589, v590) = (v670, v652, v664, v663, v653, v654, v655);
															break 'b88;
														}
													} else {
														(v584, v585, v586, v587, v588, v589, v590) = (v581, v570, v575, v574, v571, v572, v573);
														break 'b88;
													}
												} else {
													(v584, v585, v586, v587, v588, v589, v590) = (v581, v570, v575, v574, v571, v572, v573);
													break 'b88;
												}
											}
											if v155 {
												'b106: {
													(((v166.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v584)[last(&v154)] as u32));
													(((v166.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v585)[last(&v154)] as u32));
													(((v166.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v586)[last(&v154)] as u32));
													(((v166.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v396)[last(&v154)] as u32));
													(((v174 as u64)) as *mut u32).write_unaligned(v175);
													(((v166.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v397)[last(&v154)] as u32));
													(((v166.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v561)[last(&v154)] as u32));
													(((v166.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v398)[last(&v154)] as u32));
													(((v166.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v563)[last(&v154)] as u32));
													(((v166.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v400)[last(&v154)] as u32));
													(((v166.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v565)[last(&v154)] as u32));
													(((v166.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v587)[last(&v154)] as u32));
													(((v166.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v399)[last(&v154)] as u32));
													v1006 = cne_r(v588, splat(0u32 as u32));
													v1007 = and_r(v154, v1006);
													v1008 = any(&v1007);
													if v1008 {
														(((v166.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v588)[last(&v1007)] as u32));
														(((v166.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v589)[last(&v1007)] as i32));
														(((v166.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v590)[last(&v1007)] as u32));
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v1019 = v116.wrapping_add(408u64);
												v1021 = (((v166.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1019 as u64)) as *mut u32).write_unaligned(v1021.wrapping_sub(320u32));
												v1025 = cne_r(v585, splat(0u32 as u32));
												v1026 = and_r(v154, v1025);
												v1027 = any(&v1026);
												if v1027 {
													v1029 = v116.wrapping_add(360u64);
													(((v1029 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v588))[last(&v1026)] as u32));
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
								}
							}
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}


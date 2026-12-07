//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wv_live`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i498d94bc1036d172(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<4>;
	let mut v153: u64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	'b5: {
		v3 = k;
		v21 = cle_r(a1, splat(1u32 as u32));
		v22 = and_r(v3, v21);
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			'b8: {
				v27 = ceq_r(a1, splat(2u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v34 = i87425a14fadf81a6(cx, fp.wrapping_add(3584), v28, a0, a2);
						v38 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0u32 as u32));
						v39 = v38;
						v40 = and_r(v28, v39);
						v41 = any(&v40);
						if v41 {
							v49 = add64(a0, splat64(8u64 as u64));
							v50 = lda_u64(v49, v40);
							v51 = add64(a0, splat64(40u64 as u64));
							v52 = lda_u64(v49, v40);
							v53 = i706c9b29c5111f0c(cx, fp.wrapping_add(4096), v40, v50, v51, v52, a2);
							v55 = ceq_r(v53, splat(4294967295u32 as u32));
							v56 = bic_r(v40, v55);
							v59 = bsl_r(v40, cne_r(bsl_r(v56, v53, splat(4294967295u32 as u32)), splat(4294967295u32 as u32)), v38);
							v62 = v59;
							break 'b9;
						} else {
							v62 = v38;
							break 'b9;
						}
					}
					v63 = bsl_r(v28, v62, splat(if true { u32::MAX } else { 0 }));
					v64 = orr_r(v22, v28);
					(v44, v45) = (v64, v63);
					break 'b8;
				} else {
					(v44, v45) = (v22, splat(if true { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v46 = bic_r(v23, v44);
			v47 = any(&v46);
			if v47 {
				'b16: {
					v67 = ceq_r(a1, splat(3u32 as u32));
					v68 = and_r(v46, v67);
					v69 = any(&v68);
					if v69 {
						'b17: {
							v72 = i6cca202d189e8eb4(cx, fp.wrapping_add(2560), v68, a0, a2);
							v73 = v72;
							v74 = and_r(v68, v73);
							v75 = any(&v74);
							if v75 {
								v83 = add64(a0, splat64(8u64 as u64));
								v84 = lda_u64(v83, v74);
								v85 = add64(a0, splat64(40u64 as u64));
								v86 = lda_u64(v83, v74);
								v87 = i706c9b29c5111f0c(cx, fp.wrapping_add(4096), v74, v84, v85, v86, a2);
								v89 = ceq_r(v87, splat(4294967295u32 as u32));
								v90 = bic_r(v74, v89);
								v93 = bsl_r(v74, cne_r(bsl_r(v90, v87, splat(4294967295u32 as u32)), splat(4294967295u32 as u32)), v72);
								v96 = v93;
								break 'b17;
							} else {
								v96 = v72;
								break 'b17;
							}
						}
						v97 = bsl_r(v68, v96, v45);
						v98 = orr_r(v44, v68);
						(v78, v79) = (v98, v97);
						break 'b16;
					} else {
						(v78, v79) = (v44, v45);
						break 'b16;
					}
				}
				v80 = bic_r(v46, v78);
				v81 = any(&v80);
				if v81 {
					'b22: {
						v101 = ceq_r(a1, splat(4u32 as u32));
						v102 = and_r(v80, v101);
						v103 = any(&v102);
						if v103 {
							v107 = lda_u64(add64(a0, splat64(16u64 as u64)), v102);
							v113 = lda_u32_o(add64(v107, add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))))), v102);
							v115 = bsl_r(v102, cne_r(v113, splat(0u32 as u32)), v79);
							v116 = orr_r(v78, v102);
							(v119, v120) = (v116, v115);
							break 'b22;
						} else {
							(v119, v120) = (v78, v79);
							break 'b22;
						}
					}
					v121 = bic_r(v80, v119);
					v122 = any(&v121);
					if v122 {
						'b29: {
							v125 = ceq_r(a1, splat(5u32 as u32));
							v126 = and_r(v121, v125);
							v127 = any(&v126);
							if v127 {
								'b30: {
									v130 = fla((fp as u64).wrapping_add(768), 4);
									v153 = (fp as u64).wrapping_add(768);
									{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v126, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v126, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v132 = ica4a4a3ee3941a8a(cx, fp.wrapping_add(2560), v126, a0, a2, v153);
									v133 = v132;
									v134 = bic_r(v126, v133);
									v135 = any(&v134);
									if v135 {
										v144 = fla((fp as u64).wrapping_add(1024), 24);
										v145 = i4101a708b220f744(cx, fp.wrapping_add(2560), v134, a0, a2, v144);
										v146 = bsl_r(v134, v145, v132);
										v149 = v146;
										break 'b30;
									} else {
										v149 = v132;
										break 'b30;
									}
								}
								v150 = bsl_r(v126, v149, v120);
								v151 = orr_r(v119, v126);
								(v138, v139) = (v151, v150);
								break 'b29;
							} else {
								(v138, v139) = (v119, v120);
								break 'b29;
							}
						}
						v140 = bic_r(v121, v138);
						v142 = bsl_r(v140, ceq_r(a2, splat(0u32 as u32)), v139);
						v32 = v142;
						break 'b5;
					} else {
						v32 = v120;
						break 'b5;
					}
				} else {
					v32 = v79;
					break 'b5;
				}
			} else {
				v32 = v45;
				break 'b5;
			}
		} else {
			v32 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v32;
}

/// `names_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49b8c94eb6580932(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v63: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v14 = i87425a14fadf81a6(cx, fp.wrapping_add(6656), v1, a0, a1);
		v15 = and_r(v14, splat(65535u32 as u32));
		v16 = fla((fp as u64).wrapping_add(768), 56);
		v17 = fla((fp as u64).wrapping_add(6144), 24);
		zrob((fp as u64).wrapping_add(6144), &v1, 24);
		v19 = lda_u64(a0, v1);
		stj_u64(v1, v19, |j| (((fp as u64).wrapping_add(6144)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(6152), 24);
		v22 = add64(a0, splat64(8u64 as u64));
		v23 = lda_u64(v22, v1);
		v24 = add64(a0, splat64(40u64 as u64));
		v25 = lda_u64(v22, v1);
		v26 = i4712a5583ceeac0e(cx, fp.wrapping_add(8192), v1, v23, v24, v25, a1);
		stj_u32(v1, v26, |j| (((fp as u64).wrapping_add(6152)).wrapping_add(j as u64 * 24)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(6156), 24);
		v29 = lda_u64(v22, v1);
		v30 = lda_u64(v22, v1);
		v31 = i91b0862719a8d221(cx, fp.wrapping_add(8192), v1, v29, v24, v30, a1);
		stj_u32(v1, v31, |j| (((fp as u64).wrapping_add(6156)).wrapping_add(j as u64 * 24)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(6160), 24);
		stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(6160)).wrapping_add(j as u64 * 24)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(7168), 24);
		cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(6144), &v1, 24);
		v37 = fla((fp as u64).wrapping_add(2560), 24);
		cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(7168), &v1, 24);
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v1, 24);
		v40 = fla((fp as u64).wrapping_add(817), 56);
		v41 = ceq_r(v15, splat(41u32 as u32));
		stj_u8(v1, and_r(orr_r(v41, ceq_r(v15, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v45 = fla((fp as u64).wrapping_add(816), 56);
		v46 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v47 = v46;
		v48 = bic_r(v1, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = cge_r(v15, splat(51u32 as u32));
				v52 = v51;
				v53 = and_r(v48, v52);
				v54 = any(&v53);
				if v54 {
					'b9: {
						v66 = i87425a14fadf81a6(cx, fp.wrapping_add(7680), v53, a0, a1);
						v69 = ceq_r(cne_r(and_r(v66, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
						v70 = v69;
						v71 = and_r(v53, v70);
						v72 = any(&v71);
						if v72 {
							v78 = lda_u64(v22, v71);
							v79 = lda_u64(v22, v71);
							v80 = icd8d686c3b7d3440(cx, fp.wrapping_add(6656), v71, v78, v24, v79, a1);
							v82 = bsl_r(v71, ceq_r(v80, splat(4294967295u32 as u32)), v69);
							v85 = v82;
							break 'b9;
						} else {
							v85 = v69;
							break 'b9;
						}
					}
					v86 = bsl_r(v53, v85, v51);
					v75 = v86;
					break 'b8;
				} else {
					v75 = v51;
					break 'b8;
				}
			}
			v76 = bsl_r(v48, v75, v46);
			v57 = v76;
			break 'b5;
		} else {
			v57 = v46;
			break 'b5;
		}
	}
	stj_u8(v1, and_r(v57, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v59 = fla((fp as u64).wrapping_add(818), 56);
	v61 = i4101a708b220f744(cx, fp.wrapping_add(5632), v1, a0, a1, add64(v16, splat64(24u64 as u64)));
	stj_u8(v1, and_r(v61, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v63 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(768), &v1, 56);
	return ;
}

/// `po_kind`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49f43a127dd7da5d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v8: R<4>;
	v0 = k;
	v5 = (((a1 as u64)) as *const u64).read_unaligned();
	v6 = a1.wrapping_add(72u64);
	v7 = i76764f3cbebc174b(cx, fp.wrapping_add(11776), v0, a0, v5, v6, a2);
	v8 = iaa3b3c1cca010f4a(cx, fp.wrapping_add(11776), v0, a0, splat64(v5 as u64), v6, v7);
	return v8;
}

/// `enc_region`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49f98886da33fffa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `clif_f17_end_stated`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4a1979a2a846bb66(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v10 = ib345f05c3d481ee2(cx, fp.wrapping_add(1536), v1, a0, a1, a2, a3);
		v11 = i9e3906336ff01df5(cx, fp.wrapping_add(3584), v1, a0, a1, a2, a3);
		v12 = lo::<2, 4>(v11);
		v14 = ceq_r(v12, splat(4294967295u32 as u32));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v21 = i713308ca3211122f(cx, fp.wrapping_add(3584), v16, a0, a1, a2, (lo::<2, 4>(shr64(v11, (32u64 as u32) % 64))), v12, 2u32, 3u32, a3);
			v22 = bsl_r(v16, v21, splat(0u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return add_r(v10, v25);
}

/// `clif_f16_width`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4a2f800bba0423f2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v11: u32;
	v0 = k;
	v11 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v11.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32));
}

/// `wv_head_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4a7134b55312e61b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v20: i64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: u32;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v88: R<2>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v101: R<4>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v25 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v26 = a6.wrapping_add(324u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v31 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v27 as u32), a7), splat(0u32 as u32))));
		v34 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v2, v31), 1);
		v36 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v38 = add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), v34));
		v41 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v38), 1);
		v42 = add_r(v41, splat(20u32 as u32));
		v45 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v42), 1);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = and_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			v51 = fla((fp as u64).wrapping_add(39680), 288);
			if3dae36106848bb6(cx, fp.wrapping_add(58368), v48, a0, a1, a4, a6, a7, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v53 = fla((fp as u64).wrapping_add(77824), 288);
			cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(77824), &v48, 288);
			v55 = fla((fp as u64).wrapping_add(49152), 288);
			cpyb((fp as u64).wrapping_add(49152), (fp as u64).wrapping_add(39680), &v48, 288);
			v57 = fla((fp as u64).wrapping_add(9472), 288);
			cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(49152), &v48, 288);
			v63 = i914556e921494bb7(cx, fp.wrapping_add(31232), v48, v57, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v66, v67) = (v48, v63);
			break 'b3;
		} else {
			(v66, v67) = (v14, splat64(v20 as u64));
			break 'b3;
		}
	}
	'b6: {
		v68 = bic_r(v2, v66);
		v69 = any(&v68);
		if v69 {
			v71 = (((v26 as u64)) as *const u32).read_unaligned();
			v75 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v71 as u32), a7), splat(1u32 as u32))));
			v78 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v68, v75), 1);
			v79 = fla((fp as u64).wrapping_add(18944), 184);
			v80 = fla((fp as u64).wrapping_add(24832), 184);
			i6ecc1865d8120c18(cx, fp.wrapping_add(31232), v68, a0, a2, v78, a3, v25);
			v82 = fla((fp as u64).wrapping_add(49664), 184);
			cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(49664), &v68, 184);
			cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(24832), &v68, 184);
			v88 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v78), splat(0u32 as u32))));
			v91 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v68, v88), 1);
			v92 = v91;
			v97 = i657938605c9376a8(cx, fp.wrapping_add(31232), v68, splat64(a1 as u64), v79, v92, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v98 = bsl_w(v68, v97, v67);
			v101 = v98;
			break 'b6;
		} else {
			v101 = v67;
			break 'b6;
		}
	}
	return v101;
}

/// `wave_source_write`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4a90acb6364f0b03(cx: Cx) {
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
	i4ac2a551ad12e838(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_xvalue`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4aaa4d29c37df426(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v57: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<4>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = 0i64;
		v31 = and_r(a1, splat(255u32 as u32));
		v33 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v37 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(253u32 as u32));
		v38 = and_r(v3, v37);
		v39 = any(&v38);
		if v39 {
			v42 = lda_u64(add64(a0, splat64(232u64 as u64)), v38);
			v43 = add64(a0, splat64(192u64 as u64));
			v44 = lda_u64(v43, v38);
			v45 = lda_u64(v43, v38);
			v47 = lda_u32(add64(a0, splat64(200u64 as u64)), v38);
			v48 = add_r(splat(4u32 as u32), v31);
			v50 = lda_u32_o(add64(v45, splat64(324u64 as u64)), v38);
			v57 = lda_u32_o(add64(v44, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v50, v47), v48))), R([vdupq_n_u32(0); 2]))), v38);
			v62 = lda_u64_o(add64(v42, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v57)), R([vdupq_n_u32(0); 2]))), v38);
			v63 = v62;
			(v66, v67) = (v38, v63);
			break 'b3;
		} else {
			(v66, v67) = (v10, splat64(v17 as u64));
			break 'b3;
		}
	}
	'b8: {
		v68 = bic_r(v3, v66);
		v69 = any(&v68);
		if v69 {
			'b9: {
				v71 = add64(a0, splat64(176u64 as u64));
				v72 = lda_u64(v71, v68);
				v73 = add64(a0, splat64(192u64 as u64));
				v74 = lda_u64(v73, v68);
				v75 = lda_u64(v73, v68);
				v76 = add64(a0, splat64(200u64 as u64));
				v77 = lda_u32(v76, v68);
				v79 = lda_u32_o(add64(v75, splat64(324u64 as u64)), v68);
				v86 = lda_u32_o(add64(v74, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v79, v77), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v68);
				v87 = i2856a13ffde33794(cx, fp.wrapping_add(12288), v68, v72, v86, v31);
				v88 = add64(a0, splat64(184u64 as u64));
				v89 = lda_u64(v88, v68);
				v90 = lda_u64(v71, v68);
				v94 = lda_u32_o(add64(v90, cat_w(add_r(v87, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v68);
				v95 = i7baeab61bf5819cd(cx, fp.wrapping_add(12288), v68, v89, v94);
				v96 = lda_u64(v71, v68);
				v98 = cat_w(add_r(v87, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v100 = lda_u32_o(add64(v96, v98), v68);
				v104 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v100.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v105 = and_r(v68, v104);
				v106 = bic_r(v68, v104);
				v107 = any(&v105);
				if v107 {
					v112 = lda_u64(v88, v105);
					v114 = i5ca7bb0157efcb52(cx, fp.wrapping_add(12288), v105, v112, add64(a0, splat64(208u64 as u64)), v95);
					v117 = v114;
					break 'b9;
				} else {
					v117 = splat(v16 as u32);
					break 'b9;
				}
			}
			'b12: {
				v118 = bsl_r(v106, splat(4294967295u32 as u32), v117);
				v120 = cne_r(v118, splat(4294967295u32 as u32));
				v121 = and_r(v68, v120);
				v122 = any(&v121);
				if v122 {
					v124 = add64(a0, splat64(208u64 as u64));
					v125 = fla((fp as u64).wrapping_add(17920), 56);
					cpy(at((fp as u64).wrapping_add(17920), iota(0), 56), l64(v124), &v121, 56);
					v127 = ld_u64(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 56);
					v128 = fla((fp as u64).wrapping_add(17952), 56);
					v129 = ld_u32(((fp as u64).wrapping_add(17952)) as *const u8, iota(0), 56);
					v134 = lda_u32_o(add64(v127, mul64(cat_w(add_r(v129, v118), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v121);
					v135 = if7c502eb9662b5bd(cx, fp.wrapping_add(20480), v121, a0, v134);
					v136 = lda_u64(v73, v121);
					v137 = lda_u64(v73, v121);
					v138 = lda_u32(v76, v121);
					v139 = add_r(splat(4u32 as u32), v31);
					v141 = lda_u32_o(add64(v137, splat64(324u64 as u64)), v121);
					v148 = lda_u32_o(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v141, v138), v139))), R([vdupq_n_u32(0); 2]))), v121);
					v149 = i155d2e55ed3cadb3(cx, fp.wrapping_add(12288), v121, v135, v148, v33);
					v150 = bsl_w(v121, v149, v67);
					v151 = orr_r(v66, v121);
					(v154, v155) = (v151, v150);
					break 'b12;
				} else {
					(v154, v155) = (v66, v67);
					break 'b12;
				}
			}
			v156 = bic_r(v68, v154);
			v157 = any(&v156);
			if v157 {
				'b17: {
					v159 = lda_u64(v73, v156);
					v160 = lda_u64(v73, v156);
					v161 = lda_u32(v76, v156);
					v163 = lda_u32_o(add64(v160, splat64(324u64 as u64)), v156);
					v170 = lda_u32_o(add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v163, v161), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v156);
					v171 = v170;
					v172 = lda_u64(v71, v156);
					v174 = lda_u32_o(add64(v172, v98), v156);
					v177 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v174.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
					v178 = v177;
					v179 = and_r(v156, v178);
					v180 = any(&v179);
					if v180 {
						v183 = lda_u64(v71, v179);
						v185 = lda_u32_o(add64(v183, v98), v179);
						v189 = bsl_r(v179, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v185.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), v177);
						v192 = v189;
						break 'b17;
					} else {
						v192 = v177;
						break 'b17;
					}
				}
				'b20: {
					v193 = v192;
					v194 = and_r(v156, v193);
					v196 = bsl_r(v194, sub_r(R([vdupq_n_u32(0); 2]), v171), v171);
					v197 = lda_u64(v73, v156);
					v198 = lda_u64(v73, v156);
					v199 = lda_u32(v76, v156);
					v200 = add_r(splat(4u32 as u32), v31);
					v202 = lda_u32_o(add64(v198, splat64(324u64 as u64)), v156);
					v209 = lda_u32_o(add64(v197, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v202, v199), v200))), R([vdupq_n_u32(0); 2]))), v156);
					v210 = lda_u64(v88, v156);
					v211 = add64(a0, splat64(208u64 as u64));
					v212 = i63d4ed76c17fa5d3(cx, fp.wrapping_add(12288), v156, v210, v211, v95);
					v214 = cne_r(and_r(v209, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v217 = and_r(v214, cne_r(v212, splat(4294967295u32 as u32)));
					v218 = and_r(v156, v217);
					v219 = any(&v218);
					if v219 {
						v221 = i1c2fea6ac2671c8c(cx, fp.wrapping_add(12288), v218, a0, v211, v212, v209, v33);
						v222 = bsl_w(v218, v221, v155);
						v223 = orr_r(v154, v218);
						(v226, v227) = (v223, v222);
						break 'b20;
					} else {
						(v226, v227) = (v154, v155);
						break 'b20;
					}
				}
				v228 = bic_r(v156, v226);
				v229 = any(&v228);
				if v229 {
					'b25: {
						v231 = lda_u64(v71, v228);
						v233 = lda_u32_o(add64(v231, v98), v228);
						v235 = cne_r(and_r(v233, splat(536870912u32 as u32)), splat(0u32 as u32));
						v239 = and_r(v235, cne_r(and_r(v209, splat(1073741824u32 as u32)), splat(0u32 as u32)));
						v240 = and_r(v228, v239);
						v241 = any(&v240);
						if v241 {
							v244 = lda_u64(v71, v240);
							v248 = lda_u32_o(add64(v244, cat_w(add_r(v87, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v240);
							v250 = ceq_r(v33, sub_r(v248, splat(1u32 as u32)));
							v253 = orr_r(v250, ceq_r(v209, splat(2147483647u32 as u32)));
							v254 = and_r(v240, v253);
							v255 = bsl_w(v254, splat64((0i64 as i64) as u64), v227);
							v256 = orr_r(v226, v254);
							v257 = bic_r(v240, v256);
							v259 = bsl_r(v257, sub_r(R([vdupq_n_u32(0); 2]), v196), v196);
							v261 = bsl_r(v257, and_r(v209, splat(1073741823u32 as u32)), v209);
							(v264, v265, v266, v267) = (v256, v259, v261, v255);
							break 'b25;
						} else {
							(v264, v265, v266, v267) = (v226, v196, v209, v227);
							break 'b25;
						}
					}
					v268 = bic_r(v228, v264);
					v269 = any(&v268);
					if v269 {
						v271 = lda_u64(v71, v268);
						v273 = lda_u32_o(add64(v271, v98), v268);
						v276 = i278157603036c9f3(cx, fp.wrapping_add(12288), v268, a0, v95, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v273.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), v265);
						v277 = lda_u64(v88, v268);
						v278 = i2b4ad4e69fe338a4(cx, fp.wrapping_add(12288), v268, a0, v277, v95, v276, v266, v33);
						v279 = bsl_w(v268, v278, v267);
						v110 = v279;
						break 'b8;
					} else {
						v110 = v267;
						break 'b8;
					}
				} else {
					v110 = v227;
					break 'b8;
				}
			} else {
				v110 = v155;
				break 'b8;
			}
		} else {
			v110 = v67;
			break 'b8;
		}
	}
	return v110;
}

/// `wave_source_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4ac2a551ad12e838(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: bool;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v240: R<2>;
	let mut v243: u32;
	let mut v244: u64;
	let mut v245: u64;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v268: u32;
	let mut v269: u64;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v280: R<2>;
	v13 = k;
	v56 = 0u64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(27136), v13);
	v66 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ia215259217eebe44(cx, fp.wrapping_add(27136), v13, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i6506bd37c82c5674(cx, fp.wrapping_add(27136), v13, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v13, v110);
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				v116 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v117 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v112, v63, v116);
				v119 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v120 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v112, v63, v119);
				v122 = (((v120.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v126 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v122 as u32), v103), splat(3u32 as u32))));
				v129 = ldg_u32_o((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v112, v126), 1);
				v130 = (((v80 as u64)) as *const u32).read_unaligned();
				v133 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v129.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32));
				v134 = and_r(v112, v133);
				v135 = orr_r(v111, v134);
				v136 = bic_r(v112, v135);
				v137 = any(&v136);
				if v137 {
					v140 = v77.wrapping_add(20u64);
					v141 = (((v140 as u64)) as *const u32).read_unaligned();
					v142 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v136, v63, v141);
					v143 = v80.wrapping_add(8u64);
					v144 = (((v143 as u64)) as *const u32).read_unaligned();
					v145 = ib271e6c0a9be6f6c(cx, fp.wrapping_add(27136), v136, v117, v142, v120, v103, v130, 1u32, v144);
					v147 = ceq_r(v145, splat(4294967295u32 as u32));
					v148 = and_r(v136, v147);
					v149 = orr_r(v135, v148);
					v150 = bic_r(v136, v149);
					v151 = any(&v150);
					if v151 {
						'b16: {
							v154 = (fp as u64).wrapping_add(21248);
							v155 = v77.wrapping_add(24u64);
							v156 = (((v155 as u64)) as *const u32).read_unaligned();
							v157 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v150, v63, v156);
							v159 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v160 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v150, v63, v159);
							v162 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v163 = (((v143 as u64)) as *const u32).read_unaligned();
							v165 = (((v77.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							v166 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v150, v63, v165);
							v167 = (fp as u64).wrapping_add(23040);
							i2eaf1d84988a9335(cx, fp.wrapping_add(27136), v150, v77, v157, v160, 8u32, v162, v163, v166);
							v169 = (fp as u64).wrapping_add(30720);
							core::ptr::copy((v169 as u64) as *const u8, (v167 as u64) as *mut u8, 56);
							core::ptr::copy((v167 as u64) as *const u8, (v154 as u64) as *mut u8, 56);
							v172 = ica17b239ec895bc1(cx, fp.wrapping_add(27136), v150, v117, v120, v103, v130);
							v173 = v172;
							v174 = and_r(v150, v173);
							v175 = bic_r(v150, v173);
							v176 = any(&v174);
							if v176 {
								v180 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v181 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v174, v63, v180);
								v184 = v181;
								break 'b16;
							} else {
								v184 = v56;
								break 'b16;
							}
						}
						'b19: {
							v185 = any(&v175);
							if v185 {
								v188 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v189 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v63, v188);
								v190 = bsl_w(v175, splat64(v189 as u64), splat64(v184 as u64));
								v193 = v190;
								break 'b19;
							} else {
								v193 = splat64(v184 as u64);
								break 'b19;
							}
						}
						v194 = and_r(v129, splat(268435455u32 as u32));
						v195 = v77.wrapping_add(8u64);
						v196 = (((v195 as u64)) as *const u32).read_unaligned();
						v197 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v150, v63, v196);
						v198 = v77.wrapping_add(12u64);
						v199 = (((v198 as u64)) as *const u32).read_unaligned();
						v200 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v150, v63, v199);
						v201 = (((v140 as u64)) as *const u32).read_unaligned();
						v202 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v150, v63, v201);
						v203 = (((v155 as u64)) as *const u32).read_unaligned();
						v204 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v150, v63, v203);
						v205 = if7c6703b8b8cbd1a(cx, fp.wrapping_add(27136), v150, v63, v117, v197, v200, v202, v204, v154, v120, v103, v145, 1u32);
						v206 = (((v195 as u64)) as *const u32).read_unaligned();
						v207 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v150, v63, v206);
						v208 = (((v198 as u64)) as *const u32).read_unaligned();
						v209 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v150, v63, v208);
						v210 = (((v140 as u64)) as *const u32).read_unaligned();
						v211 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v150, v63, v210);
						v212 = (((v155 as u64)) as *const u32).read_unaligned();
						v213 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v150, v63, v212);
						v214 = i74760d746670e612(cx, fp.wrapping_add(27136), v150, splat64(v63 as u64), splat64(v117 as u64), splat64(v207 as u64), splat64(v209 as u64), splat64(v211 as u64), splat64(v213 as u64), splat64(v154 as u64), splat64(v120 as u64), v103, v145, 1u32, v193, v194);
						v215 = add_r(v194, v214);
						(v217, v218) = (v150, v215);
						'l20: loop {
							'b25: {
								v219 = any(&v217);
								if v219 {
									v230 = clt_r(v218, add_r(v194, v205));
									v231 = and_r(v217, v230);
									v232 = any(&v231);
									if v232 {
										id260387f7575ac5c(cx, fp.wrapping_add(27136), v231, v193, v218);
										v236 = bic_r(v231, v149);
										v237 = any(&v236);
										if v237 {
											v240 = add_r(v218, splat(1u32 as u32));
											(v217, v218) = (v236, v240);
											continue 'l20;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							'b32: {
								v221 = ceq_r(v172, R([vdupq_n_u32(0); 2]));
								v223 = and_r(v221, cne_r(v214, splat(0u32 as u32)));
								v224 = v223;
								v225 = and_r(v150, v224);
								v226 = any(&v225);
								if v226 {
									v243 = (((v155 as u64)) as *const u32).read_unaligned();
									v244 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v225, v63, v243);
									v245 = v244.wrapping_add(328u64);
									v246 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let a = [(v245 as u64); 8]; let xs = words2(v214);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									v249 = clt_r(add_r(v246, v214), v246);
									v250 = and_r(v225, v249);
									v251 = any(&v250);
									if v251 {
										{ let b = bits(&v250); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v245.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b32;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							'b35: {
								if v226 {
									v259 = i9e3165f098fd437a(cx, fp.wrapping_add(27136), v225, v117, v145);
									v260 = bsl_r(v225, v259, v223);
									v263 = v260;
									break 'b35;
								} else {
									v263 = v223;
									break 'b35;
								}
							}
							v264 = v263;
							v265 = and_r(v150, v264);
							v266 = any(&v265);
							if v266 {
								v268 = (((v155 as u64)) as *const u32).read_unaligned();
								v269 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v265, v63, v268);
								v270 = v269.wrapping_add(376u64);
								v271 = { let mut b = bits(&v265); let mut o = [0; 8]; if b != 0 { let a = [(v270 as u64); 8]; let xs = words2(v214);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v274 = clt_r(add_r(v271, v214), v271);
								v275 = and_r(v265, v274);
								v276 = any(&v275);
								if v276 {
									{ let b = bits(&v275); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v270.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
}

/// `cache_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4afc38ce3c896216(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v41: R<2>;
	let mut v29: u32;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	let mut v82: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v41 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = v25.wrapping_sub(1u32);
			if ((((v25 & v29)) != 0u32)) {
				v41 = splat(4294967295u32 as u32);
				break 'b6;
			} else {
				'b12: {
					v34 = (((v14 as u64)) as *const u64).read_unaligned();
					v36 = ((v34 as u32)).wrapping_add(32u32);
					v37 = i06ccfcdda3f6aa2a(cx, fp.wrapping_add(3072), v1, a1, a2, a3);
					v38 = and_r(v37, splat(v29 as u32));
					if ((0u32 < v25)) {
						(v43, v44, v45, v46, v47) = (v1, v38, splat(v13 as u32), v6, 0u32);
						'l11: loop {
							'b15: {
								v49 = add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), v44));
								v52 = ld_u32(base_on(&v43, 0u64.wrapping_add((a0 as u64))), ix_on(v43, v49), 1);
								v54 = ceq_r(v52, splat(0u32 as u32));
								v55 = and_r(v43, v54);
								v56 = bsl_r(v55, splat(4294967295u32 as u32), v45);
								v57 = orr_r(v46, v55);
								v58 = bic_r(v43, v57);
								v59 = any(&v58);
								if v59 {
									v68 = icfa9995207386283(cx, fp.wrapping_add(3072), v58, a0, v52, a1, a2, a3);
									v69 = v68;
									v70 = and_r(v58, v69);
									v71 = bsl_r(v70, v52, v56);
									v72 = orr_r(v57, v70);
									(v75, v76) = (v72, v71);
									break 'b15;
								} else {
									(v75, v76) = (v57, v56);
									break 'b15;
								}
							}
							v77 = bic_r(v43, v75);
							v78 = any(&v77);
							if v78 {
								v80 = v47.wrapping_add(1u32);
								v82 = and_r(add_r(v44, splat(1u32 as u32)), splat(v29 as u32));
								if v78 {
									if ((v80 < v25)) {
										(v43, v44, v45, v46, v47) = (v77, v82, v76, v75, v80);
										continue 'l11;
									} else {
										(v61, v62) = (v75, v76);
										break 'b12;
									}
								} else {
									(v61, v62) = (v75, v76);
									break 'b12;
								}
							} else {
								(v61, v62) = (v75, v76);
								break 'b12;
							}
						}
					} else {
						(v61, v62) = (v6, splat(v13 as u32));
						break 'b12;
					}
				}
				v63 = bic_r(v1, v61);
				v64 = bsl_r(v63, splat(4294967295u32 as u32), v62);
				v41 = v64;
				break 'b6;
			}
		}
	}
	return v41;
}

/// `rl_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4affa985f4d68392(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = i67fa7c3f5b071640(cx, fp.wrapping_add(0), v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `by_cols`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4b355de9616df68e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v20: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = false;
		v10 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 104);
		v12 = (fp as u64).wrapping_add(96);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
			'l3: loop {
				v20 = v10.wrapping_add(80u64);
				v23 = v20.wrapping_add((((v17 as u64)).wrapping_mul(4u64)));
				v24 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v25 = i44e643b17bd4521f(cx, fp.wrapping_add(5120), v16, v10, a1, v24);
				v26 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v27 = i44e643b17bd4521f(cx, fp.wrapping_add(5120), v16, v10, a2, v26);
				v29 = ne64(v25, v27);
				v30 = and_r(v16, v29);
				v32 = bsl_r(v30, lt64s(v25, v27), v18);
				v33 = orr_r(v19, v30);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v45 = v17.wrapping_add(1u32);
					if v35 {
						v48 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v16, v17, v18, v19) = (v34, v45, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v5, splat(if v9 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v0, v37);
	return bsl_r(v39, clt_r(a1, a2), v38);
}

/// `sort_items`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4b5ab4a6667dd87f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = i0609c880218cee56(cx, fp.wrapping_add(9728), v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4bbabdb3a5a8aaf8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = if4d177b29973b08b(cx, fp.wrapping_add(10240), v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = if4d177b29973b08b(cx, fp.wrapping_add(10240), v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = if4d177b29973b08b(cx, fp.wrapping_add(10240), v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = if4d177b29973b08b(cx, fp.wrapping_add(10240), v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = if4d177b29973b08b(cx, fp.wrapping_add(10240), v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = if4d177b29973b08b(cx, fp.wrapping_add(10240), v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = if4d177b29973b08b(cx, fp.wrapping_add(10240), v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = if4d177b29973b08b(cx, fp.wrapping_add(10240), v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `enc_sampled`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4bcf52284557a124(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `wave_semi_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c1bc0ca90bfbeee(cx: Cx) {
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
	ia42ea5f54c3b8109(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_start`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c31e512dde94bf3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 428u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `probe_order`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c424add13d6e45b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v7: R<2>;
	let mut v13: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v97: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v182: R<2>;
	let mut v183: u32;
	let mut v184: R<4>;
	let mut v178: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v126: bool;
	let mut v185: bool;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v187: R<4>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v121: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v207: R<4>;
	let mut v211: R<4>;
	let mut v190: R<4>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v341: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v214: u32;
	let mut v221: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v173: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v223: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v373: bool;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v386: R<2>;
	let mut v387: R<4>;
	let mut v388: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v275: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v262: R<2>;
	let mut v283: bool;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v291: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v301: R<2>;
	let mut v306: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v314: R<2>;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	'b4: {
		v7 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v27 = add64(a0, splat64(184u64 as u64));
		v28 = lda_u64(v27, v7);
		v29 = a1;
		v31 = sub64(v29, v28);
		v33 = lo::<2, 4>(({ let w0 = l64(v31); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
		v34 = add_r(v33, splat(40u32 as u32));
		v38 = lda_u32_o(add64(v28, cat_w(add_r(v34, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v39 = add_r(v33, splat(56u32 as u32));
		v43 = lda_u32_o(add64(v28, cat_w(add_r(v39, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v44 = add64(a0, splat64(340u64 as u64));
		v47 = cat_w(and_r(v34, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v50 = lda_u32_o(add64(v28, cat_w(v34, R([vdupq_n_u32(0); 2]))), v7);
		sta_u32(v44, v7, (lo::<2, 4>(add64(v47, mul64(sx64(v50), splat64((4i64 as i64) as u64))))));
		v57 = cne_r(v43, splat(0u32 as u32));
		v58 = and_r(v7, v57);
		v59 = any(&v58);
		if v59 {
			v63 = cat_w(and_r(v39, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v66 = lda_u32_o(add64(v28, cat_w(v39, R([vdupq_n_u32(0); 2]))), v58);
			v70 = lo::<2, 4>(add64(v63, mul64(sx64(v66), splat64((8i64 as i64) as u64))));
			(v95, v96) = (v58, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v97 = any(&v95);
					if v97 {
						'b14: {
							v99 = clt_r(v96, v43);
							v100 = v99;
							v101 = and_r(v95, v100);
							v102 = any(&v101);
							if v102 {
								v109 = lda_u64(add64(v28, cat_w(add_r(v70, mul_r(splat(8u32 as u32), v96)), R([vdupq_n_u32(0); 2]))), v101);
								v110 = id26529dbbb28cb26(cx, fp.wrapping_add(4608), v101, a0, 0u32);
								v112 = bsl_r(v101, lt64s(v109, v110), v99);
								v115 = v112;
								break 'b14;
							} else {
								v115 = v99;
								break 'b14;
							}
						}
						v116 = v115;
						v117 = and_r(v95, v116);
						v118 = any(&v117);
						if v118 {
							v121 = bsl_r(v117, add_r(v96, splat(1u32 as u32)), v96);
							(v95, v96) = (v117, v121);
							continue 'l3;
						} else {
							(v124, v125) = (v58, v96);
							break 'b11;
						}
					} else {
						(v124, v125) = (v58, v96);
						break 'b11;
					}
				}
				'l11: loop {
					'b25: {
						v126 = any(&v124);
						if v126 {
							'b30: {
								v151 = clt_r(v125, v43);
								v152 = v151;
								v153 = and_r(v124, v152);
								v154 = any(&v153);
								if v154 {
									v161 = lda_u64(add64(v28, cat_w(add_r(v70, mul_r(splat(8u32 as u32), v125)), R([vdupq_n_u32(0); 2]))), v153);
									v162 = id26529dbbb28cb26(cx, fp.wrapping_add(4608), v153, a0, 0u32);
									v164 = bsl_r(v153, eq64(v161, v162), v151);
									v167 = v164;
									break 'b30;
								} else {
									v167 = v151;
									break 'b30;
								}
							}
							v168 = v167;
							v169 = and_r(v124, v168);
							v170 = any(&v169);
							if v170 {
								v173 = bsl_r(v169, add_r(v125, splat(1u32 as u32)), v125);
								(v124, v125) = (v169, v173);
								continue 'l11;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v129 = cgt_r(v96, splat(0u32 as u32));
					v130 = bic_r(v58, v129);
					v134 = mul64(cat_w(bsl_r(v130, splat(0u32 as u32), sub_r(v96, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v136 = mul64(cat_w(v125, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v137 = cat_w(v38, R([vdupq_n_u32(0); 2]));
					v139 = lt64(v134, v137);
					v140 = bic_r(v58, v139);
					v143 = bsl_r(v58, bsl_r(v140, v38, (lo::<2, 4>(v134))), splat(0u32 as u32));
					v145 = lt64(v136, v137);
					v146 = bic_r(v58, v145);
					v149 = bsl_r(v58, bsl_r(v146, v38, (lo::<2, 4>(v136))), v38);
					(v73, v74) = (v149, v143);
					break 'b4;
				}
			}
		} else {
			(v73, v74) = (v38, splat(0u32 as u32));
			break 'b4;
		}
	}
	'b13: {
		v76 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v7);
		v77 = add_r(v33, splat(72u32 as u32));
		v81 = lda_u32_o(add64(v28, cat_w(add_r(v77, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v82 = cne_r(v81, splat(0u32 as u32));
		v84 = and_r(v82, cle_r(v73, v81));
		v85 = v84;
		v86 = and_r(v7, v85);
		v87 = add64(a0, splat64(304u64 as u64));
		v88 = lda_u32(v87, v86);
		v91 = and_r(v84, cge_r(v88, v76));
		v92 = and_r(v7, v91);
		v93 = any(&v92);
		if v93 {
			(v182, v183, v184) = (v92, 0u32, splat64(2685821657736338717u64 as u64));
			'l12: loop {
				'b28: {
					v185 = any(&v182);
					if v185 {
						v202 = clt_r(splat(v183 as u32), v76);
						v203 = and_r(v182, v202);
						v204 = any(&v203);
						if v204 {
							v207 = id26529dbbb28cb26(cx, fp.wrapping_add(4608), v203, a0, v183);
							v211 = bsl_w(v203, mul64(eor_r(v184, v207), splat64(15485907386658061715u64 as u64)), v184);
							if v204 {
								v214 = v183.wrapping_add(1u32);
								(v182, v183, v184) = (v203, v214, v211);
								continue 'l12;
							} else {
								v187 = v211;
								break 'b28;
							}
						} else {
							v187 = v184;
							break 'b28;
						}
					} else {
						v187 = v184;
						break 'b28;
					}
				}
				v190 = cat_w(and_r(v77, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
				v193 = lda_u32_o(add64(v28, cat_w(v77, R([vdupq_n_u32(0); 2]))), v92);
				v197 = lo::<2, 4>(add64(v190, mul64(sx64(v193), splat64((1i64 as i64) as u64))));
				v199 = lo::<2, 4>(shr64(v187, (56u64 as u32) % 64));
				(v217, v218, v219, v220) = (v92, v74, v73, v13);
				'l33: loop {
					'b45: {
						v221 = any(&v217);
						if v221 {
							v226 = clt_r(v218, v73);
							v227 = and_r(v217, v226);
							v228 = any(&v227);
							if v228 {
								'b55: {
									v234 = lda_u8(add64(v28, cat_w(add_r(v197, v218), R([vdupq_n_u32(0); 2]))), v227);
									v236 = ceq_r(v234, v199);
									v237 = v236;
									v238 = and_r(v227, v237);
									v239 = any(&v238);
									if v239 {
										v242 = lda_u64(v27, v238);
										v243 = lda_u32(v44, v238);
										v248 = lda_u32(add64(v242, cat_w(add_r(v243, mul_r(splat(4u32 as u32), v218)), R([vdupq_n_u32(0); 2]))), v238);
										v249 = i0b2252ca7fa546ec(cx, fp.wrapping_add(6144), v238, a0, v27, v248, v76);
										v251 = bsl_r(v238, ceq_r(v249, splat((0i64 as i32) as u32)), v236);
										v254 = v251;
										break 'b55;
									} else {
										v254 = v236;
										break 'b55;
									}
								}
								v255 = v254;
								v256 = and_r(v227, v255);
								v257 = bsl_r(v256, v218, v219);
								v258 = orr_r(v220, v256);
								v259 = bic_r(v227, v258);
								v260 = any(&v259);
								if v260 {
									v262 = add_r(v218, splat(1u32 as u32));
									(v217, v218, v219, v220) = (v259, v262, v257, v258);
									continue 'l33;
								} else {
									v223 = v257;
									break 'b45;
								}
							} else {
								v223 = v219;
								break 'b45;
							}
						} else {
							v223 = v219;
							break 'b45;
						}
					}
					if v93 {
						'b62: {
							v266 = clt_r(v223, v73);
							v267 = and_r(v92, v266);
							v268 = any(&v267);
							if v268 {
								v271 = add_r(v223, splat(1u32 as u32));
								v272 = bsl_r(v267, v271, v223);
								(v281, v282) = (v267, v272);
								'l61: loop {
									'b69: {
										v283 = any(&v281);
										if v283 {
											v285 = clt_r(v282, v73);
											v286 = v285;
											v287 = and_r(v281, v286);
											v291 = lda_u8(add64(v28, cat_w(add_r(v197, v282), R([vdupq_n_u32(0); 2]))), v287);
											v295 = and_r(v285, ceq_r(v291, v199));
											v296 = and_r(v281, v295);
											v297 = any(&v296);
											if v297 {
												v301 = bsl_r(v296, add_r(v282, splat(1u32 as u32)), v282);
												(v281, v282) = (v296, v301);
												continue 'l61;
											} else {
												(v304, v305) = (v267, v282);
												break 'b69;
											}
										} else {
											(v304, v305) = (v267, v282);
											break 'b69;
										}
									}
									'l69: loop {
										v306 = any(&v304);
										if v306 {
											'b74: {
												v308 = cgt_r(v305, v271);
												v309 = v308;
												v310 = and_r(v304, v309);
												v311 = any(&v310);
												if v311 {
													v314 = sub_r(v305, splat(1u32 as u32));
													v315 = lda_u64(v27, v310);
													v316 = lda_u32(v44, v310);
													v321 = lda_u32(add64(v315, cat_w(add_r(v316, mul_r(splat(4u32 as u32), v314)), R([vdupq_n_u32(0); 2]))), v310);
													v322 = i0b2252ca7fa546ec(cx, fp.wrapping_add(6144), v310, a0, v27, v321, v76);
													v324 = bsl_r(v310, cne_r(v322, splat((0i64 as i32) as u32)), v308);
													v327 = v324;
													break 'b74;
												} else {
													v327 = v308;
													break 'b74;
												}
											}
											v328 = v327;
											v329 = and_r(v304, v328);
											v330 = any(&v329);
											if v330 {
												v333 = bsl_r(v329, sub_r(v305, splat(1u32 as u32)), v305);
												(v304, v305) = (v329, v333);
												continue 'l69;
											} else {
												v275 = v305;
												break 'b62;
											}
										} else {
											v275 = v305;
											break 'b62;
										}
									}
								}
							} else {
								v275 = v223;
								break 'b62;
							}
						}
						sta_u32(add64(a0, splat64(328u64 as u64)), v92, v223);
						sta_u32(add64(a0, splat64(332u64 as u64)), v92, v275);
						v178 = v92;
						break 'b13;
					} else {
						v178 = v13;
						break 'b13;
					}
				}
			}
		} else {
			v178 = v13;
			break 'b13;
		}
	}
	v179 = bic_r(v7, v178);
	v180 = any(&v179);
	if v180 {
		(v338, v339, v340) = (v179, v74, v73);
		'l29: loop {
			'b42: {
				v341 = any(&v338);
				if v341 {
					v344 = clt_r(v339, v340);
					v345 = and_r(v338, v344);
					v346 = any(&v345);
					if v346 {
						v351 = add_r(v339, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v340, v339).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v352 = lda_u32(v87, v345);
						v353 = lda_u64(v27, v345);
						v354 = lda_u32(v44, v345);
						v359 = lda_u32(add64(v353, cat_w(add_r(v354, mul_r(splat(4u32 as u32), v351)), R([vdupq_n_u32(0); 2]))), v345);
						v360 = i0b2252ca7fa546ec(cx, fp.wrapping_add(6144), v345, a0, v27, v359, v352);
						v362 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v360.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
						v363 = and_r(v345, v362);
						v364 = bic_r(v345, v362);
						v366 = bsl_r(v363, add_r(v351, splat(1u32 as u32)), v339);
						v367 = bsl_r(v364, v351, v340);
						v368 = bic_r(v345, v178);
						(v338, v339, v340) = (v368, v366, v367);
						continue 'l29;
					} else {
						(v371, v372) = (v179, v339);
						break 'b42;
					}
				} else {
					(v371, v372) = (v179, v339);
					break 'b42;
				}
			}
			'l42: loop {
				'b54: {
					v373 = any(&v371);
					if v373 {
						'b58: {
							v380 = clt_r(v372, v38);
							v381 = v380;
							v382 = and_r(v371, v381);
							v383 = any(&v382);
							if v383 {
								v386 = lda_u32(v87, v382);
								v387 = lda_u64(v27, v382);
								v388 = lda_u32(v44, v382);
								v393 = lda_u32(add64(v387, cat_w(add_r(v388, mul_r(splat(4u32 as u32), v372)), R([vdupq_n_u32(0); 2]))), v382);
								v394 = i0b2252ca7fa546ec(cx, fp.wrapping_add(6144), v382, a0, v27, v393, v386);
								v396 = bsl_r(v382, ceq_r(v394, splat((0i64 as i32) as u32)), v380);
								v399 = v396;
								break 'b58;
							} else {
								v399 = v380;
								break 'b58;
							}
						}
						v400 = v399;
						v401 = and_r(v371, v400);
						v402 = any(&v401);
						if v402 {
							v405 = bsl_r(v401, add_r(v372, splat(1u32 as u32)), v372);
							v406 = bic_r(v401, v178);
							(v371, v372) = (v406, v405);
							continue 'l42;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				sta_u32(add64(a0, splat64(328u64 as u64)), v179, v339);
				sta_u32(add64(a0, splat64(332u64 as u64)), v179, v372);
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `text_hex`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c542a297c5c9b87(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v103: R<2>;
	'b5: {
		v4 = k;
		v16 = (l64(a0)[first(&v4) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = any(&v19);
		if v20 {
			v22 = clt_r(a1, a2);
			v23 = v22;
			v24 = and_r(v4, v23);
			v27 = lda_u8_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v24);
			v31 = and_r(v22, ceq_r(v27, splat((43i64 as i32) as u32)));
			v32 = and_r(v4, v31);
			v34 = bsl_r(v32, add_r(a1, splat(1u32 as u32)), a1);
			v36 = ceq_r(v34, a2);
			v37 = and_r(v4, v36);
			v38 = bic_r(v4, v37);
			v39 = any(&v38);
			if v39 {
				(v47, v48, v49, v50, v51) = (v38, v34, splat(4294967295u32 as u32), v37, splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v52 = any(&v47);
						if v52 {
							v62 = clt_r(v48, a2);
							v63 = and_r(v47, v62);
							v64 = any(&v63);
							if v64 {
								v69 = lda_u8(add64(a0, cat_w(v48, R([vdupq_n_u32(0); 2]))), v63);
								v70 = v69;
								v71 = sub_r(v70, splat(48u32 as u32));
								v73 = clt_r(v71, splat(10u32 as u32));
								v74 = bic_r(v63, v73);
								v76 = sub_r(orr_r(v70, splat(32u32 as u32)), splat(97u32 as u32));
								v78 = clt_r(v76, splat(6u32 as u32));
								v79 = bic_r(v74, v78);
								v82 = bsl_r(v74, bsl_r(v79, splat(16u32 as u32), add_r(v76, splat(10u32 as u32))), v71);
								v84 = ceq_r(v82, splat(16u32 as u32));
								v85 = and_r(v63, v84);
								v86 = bsl_r(v85, splat(4294967295u32 as u32), v49);
								v87 = orr_r(v50, v85);
								v88 = bic_r(v63, v87);
								v89 = mul64(v51, splat64(16u64 as u64));
								v92 = bsl_w(v88, add64(v89, cat_w(v82, R([vdupq_n_u32(0); 2]))), v51);
								v94 = lt64(splat64(4294967295u64 as u64), v92);
								v95 = and_r(v88, v94);
								v96 = bsl_r(v95, splat(4294967295u32 as u32), v86);
								v97 = orr_r(v87, v95);
								v98 = bic_r(v63, v97);
								v99 = any(&v98);
								if v99 {
									v103 = bsl_r(v98, add_r(v48, splat(1u32 as u32)), v48);
									(v47, v48, v49, v50, v51) = (v98, v103, v96, v97, v92);
									continue 'l6;
								} else {
									(v54, v55, v56) = (v97, v92, v96);
									break 'b11;
								}
							} else {
								(v54, v55, v56) = (v50, v51, v49);
								break 'b11;
							}
						} else {
							(v54, v55, v56) = (v50, v51, v49);
							break 'b11;
						}
					}
					v57 = bic_r(v38, v54);
					v59 = bsl_r(v57, (lo::<2, 4>(v55)), v56);
					v43 = v59;
					break 'b5;
				}
			} else {
				v43 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i0cf61465c80c7b9b(cx, fp.wrapping_add(0), v4, v16, a1, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `rl_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c5e9a09f27d836d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
		v19 = cne_r(v17, splat(1u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v20);
		if ((a2 == 0u32)) {
			v27 = 0u32;
			break 'b3;
		} else {
			if ((a2 == 1u32)) {
				v27 = 1u32;
				break 'b3;
			} else {
				v27 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return bsl_r(v21, splat(v27 as u32), splat(a2 as u32));
}

/// `enc_dict`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c65d47ae3bd3385(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: bool;
	let mut v20: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const i64).read_unaligned();
		v18 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v23 = (fp as u64).wrapping_add(8192);
		v24 = (fp as u64).wrapping_add(10240);
		i6b6ba8943de18d04(cx, fp.wrapping_add(15360), v3, v15, v16);
		v26 = (fp as u64).wrapping_add(17920);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		if v18 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v15 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v20 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v22)) {
					v57 = (fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v23 as u64)) as *mut u32).write_unaligned(5u32);
					v61 = (fp as u64).wrapping_add(8196);
					(((v61 as u64)) as *mut u32).write_unaligned(v20);
					v63 = (fp as u64).wrapping_add(8200);
					(((v63 as u64)) as *mut u32).write_unaligned(v41);
					v65 = (fp as u64).wrapping_add(8204);
					(((v65 as u64)) as *mut u32).write_unaligned(a1);
					v67 = (fp as u64).wrapping_add(8240);
					(((v67 as u64)) as *mut u64).write_unaligned(v47);
					v69 = (fp as u64).wrapping_add(8248);
					(((v69 as u64)) as *mut u64).write_unaligned(v53);
					v71 = (fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v71 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v30 = (fp as u64).wrapping_add(13312);
	core::ptr::copy((v23 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `phase_scan`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c79a82fea0cadfa(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: u64) {
	let mut v2: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	v2 = k;
	v13 = lda_u64(a0, v2);
	v14 = add64(a0, splat64(28u64 as u64));
	v15 = lda_u32(v14, v2);
	v16 = add64(a0, splat64(12u64 as u64));
	v17 = lda_u32(v16, v2);
	v18 = (l64(v13)[first(&v2) & 7] as u64);
	v19 = (words2(v15)[first(&v2) & 7] as u32);
	v20 = (words2(v17)[first(&v2) & 7] as u32);
	v21 = ibcabc222a9e9c4ce(cx, fp.wrapping_add(4096), v2, v18, v19, v20, a1, a2, a3);
	v22 = lda_u64(a0, v2);
	v23 = add64(a0, splat64(32u64 as u64));
	v24 = lda_u32(v23, v2);
	v25 = lda_u32(v16, v2);
	v26 = (l64(v22)[first(&v2) & 7] as u64);
	v27 = (words2(v24)[first(&v2) & 7] as u32);
	v28 = (words2(v25)[first(&v2) & 7] as u32);
	v29 = ibcabc222a9e9c4ce(cx, fp.wrapping_add(4096), v2, v26, v27, v28, a1, a2, a3);
	v31 = cne_r(a1, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = lda_u64(a0, v33);
		v37 = lda_u32(v14, v33);
		v38 = lda_u32(v16, v33);
		sta_u32_o(add64(v36, cat_w(add_r(v37, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 2]))), v33, v21);
		v44 = lda_u64(a0, v33);
		v45 = lda_u32(v23, v33);
		v46 = lda_u32(v16, v33);
		sta_u32_o(add64(v44, cat_w(add_r(v45, mul_r(splat(4u32 as u32), v46)), R([vdupq_n_u32(0); 2]))), v33, v29);
		v52 = lda_u64(a0, v33);
		sta_u32_o(add64(v52, splat64(0u64 as u64)), v33, v21);
		v55 = lda_u64(a0, v33);
		sta_u32_o(add64(v55, splat64(4u64 as u64)), v33, v29);
		v58 = lda_u64(a0, v33);
		v60 = lda_u32(add64(a0, splat64(48u64 as u64)), v33);
		sta_u32_o(add64(v58, cat_w(add_r(v60, mul_r(splat(4u32 as u32), v21)), R([vdupq_n_u32(0); 2]))), v33, v29);
		return ;
	} else {
		return ;
	}
}

/// `fx_wants`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c87dfcee3c71876(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: bool) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v22: bool;
	let mut v28: bool;
	let mut v26: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				'b10: {
					v22 = (!a2);
					if v22 {
						v28 = v22;
						break 'b10;
					} else {
						v26 = (v14 != 1u32);
						v28 = v26;
						break 'b10;
					}
				}
				if v28 {
					v20 = splat(if v28 { u32::MAX } else { 0 });
					break 'b3;
				} else {
					v31 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
					v20 = v31;
					break 'b3;
				}
			} else {
				'b11: {
					if a2 {
						v33 = (v14 == 2u32);
						v36 = v33;
						break 'b11;
					} else {
						v36 = a2;
						break 'b11;
					}
				}
				if v36 {
					v38 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
					v20 = v38;
					break 'b3;
				} else {
					v20 = splat(if v36 { u32::MAX } else { 0 });
					break 'b3;
				}
			}
		}
	}
	return v20;
}

/// `state_reading`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c902acfafe20258(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v49: R<4>;
	let mut v53: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v106: u64;
	let mut v71: R<4>;
	let mut v107: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: u32;
	let mut v101: R<2>;
	v1 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v16 = 0u32;
	sta_u64(a3, v1, splat64(0u64 as u64));
	v18 = add64(a3, splat64(8u64 as u64));
	sta_u64(v18, v1, splat64(0u64 as u64));
	v20 = add64(a3, splat64(16u64 as u64));
	sta_u64(v20, v1, splat64(0u64 as u64));
	(v23, v24, v25, v26, v27, v28) = (v1, a1, 0u32, splat(v16 as u32), splat(if v14 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		v29 = any(&v23);
		if v29 {
			v31 = cne_r(v24, splat(4294967295u32 as u32));
			v34 = and_r(v31, splat(if ((v25 < 65u32)) { u32::MAX } else { 0 }));
			v35 = and_r(v23, v34);
			v36 = any(&v35);
			if v36 {
				'b8: {
					v39 = fla((fp as u64).wrapping_add(6912), 80);
					v40 = fla((fp as u64).wrapping_add(9472), 80);
					v41 = (l64(a0)[first(&v35) & 7] as u64);
					v43 = eq64(a0, splat64(v41 as u64));
					v44 = bic_r(v35, v43);
					v45 = any(&v44);
					if v45 {
						i84134519602428a4(cx, fp.wrapping_add(12800), v35, a0, v24);
						v49 = fla((fp as u64).wrapping_add(21504), 80);
						cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(21504), &v35, 80);
						break 'b8;
					} else {
						i0815234aaab6cd3b(cx, fp.wrapping_add(12800), v35, v41, v24);
						v53 = fla((fp as u64).wrapping_add(21504), 80);
						cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(21504), &v35, 80);
						break 'b8;
					}
				}
				'b13: {
					cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v35, 80);
					v58 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v60 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v61 = bsl_r(v35, v58, v26);
					v62 = bsl_r(v35, v60, v27);
					v64 = ceq_r(v62, R([vdupq_n_u32(0); 2]));
					v65 = and_r(v35, v64);
					v66 = any(&v65);
					if v66 {
						'b14: {
							v68 = fla((fp as u64).wrapping_add(12800), 80);
							cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(6912), &v65, 80);
							v70 = fla((fp as u64).wrapping_add(15872), 4);
							v106 = (fp as u64).wrapping_add(15872);
							v71 = fla((fp as u64).wrapping_add(16128), 4);
							v107 = (fp as u64).wrapping_add(16128);
							v72 = i61d45c7a492abbb4(cx, fp.wrapping_add(16896), v65, v68, a2, v106, v107);
							v73 = v72;
							v74 = and_r(v65, v73);
							v75 = any(&v74);
							if v75 {
								v83 = ld_u64(((fp as u64).wrapping_add(12800)) as *const u8, iota(0), 80);
								v84 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v85 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v86 = ifab051d4f4508da3(cx, fp.wrapping_add(16896), v74, v83, v84, v85, a3);
								v87 = bsl_r(v74, v86, v72);
								v90 = v87;
								break 'b14;
							} else {
								v90 = v72;
								break 'b14;
							}
						}
						'b19: {
							v92 = ceq_r(v90, R([vdupq_n_u32(0); 2]));
							v93 = and_r(v65, v92);
							v94 = any(&v93);
							if v94 {
								sta_u64(a3, v93, splat64(0u64 as u64));
								sta_u64(v18, v93, splat64(0u64 as u64));
								sta_u64(v20, v93, splat64(0u64 as u64));
								break 'b19;
							} else {
								break 'b19;
							}
						}
						v101 = orr_r(v28, v65);
						v78 = v101;
						break 'b13;
					} else {
						v78 = v28;
						break 'b13;
					}
				}
				v79 = bic_r(v35, v78);
				v80 = bsl_r(v79, v61, v24);
				v81 = any(&v79);
				if v81 {
					v103 = v25.wrapping_add(1u32);
					(v23, v24, v25, v26, v27, v28) = (v79, v80, v103, v61, v62, v78);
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

/// `enc_form`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4cd228033115ee3e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: i64, a2: i64) -> i64 {
	let mut v2: R<2>;
	let mut v16: i64;
	let mut v18: i64;
	let mut v22: i64;
	let mut v26: u64;
	let mut v29: i64;
	let mut v34: u64;
	let mut v38: i64;
	let mut v40: i64;
	let mut v42: i64;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = a1.wrapping_shr((18i64 as i64) as u32);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = (a1 & (262143i64 as i64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = (a1 as u64);
						v29 = (v26.wrapping_sub(((a2 as u64))) as i64);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = (a1.wrapping_shr((18i64 as i64) as u32) as u64);
							v38 = (v34.wrapping_sub(((a2.wrapping_shr((18i64 as i64) as u32) as u64))) as i64);
							v16 = v38;
							break 'b3;
						} else {
							v40 = (a1 & (262143i64 as i64));
							v42 = v40.wrapping_sub(((a2 & (262143i64 as i64))));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `po_kind`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4d40e3e6726027d7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v8: R<4>;
	v0 = k;
	v5 = (((a1 as u64)) as *const u64).read_unaligned();
	v6 = a1.wrapping_add(72u64);
	v7 = ie483df7d03964a2f(cx, fp.wrapping_add(11776), v0, a0, v5, v6, a2);
	v8 = iaa3b3c1cca010f4a(cx, fp.wrapping_add(11776), v0, a0, splat64(v5 as u64), v6, v7);
	return v8;
}

/// `ix_less`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4d6e230f53bb486b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v87: R<2>;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v99: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v140: u32;
	'b5: {
		v0 = k;
		v18 = add64(a0, splat64(20u64 as u64));
		v19 = lda_u32(v18, v0);
		v20 = bsl_r(v0, { let w0 = words2(a1); let w1 = words2(v19); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v21 = lda_u32(v18, v0);
		v22 = bsl_r(v0, { let w0 = words2(a2); let w1 = words2(v21); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v24 = cne_r(v20, v22);
		v25 = and_r(v0, v24);
		v26 = clt_r(v20, v22);
		v27 = bic_r(v0, v25);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = add64(a0, splat64(32u64 as u64));
				v31 = lda_u32(v30, v27);
				v33 = cge_r(v20, v31);
				v34 = and_r(v27, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(add64(a0, splat64(256u64 as u64)), v34);
					v42 = lda_u32(v30, v34);
					v44 = i9ad522aaee75f25e(cx, fp.wrapping_add(12288), v34, v41, sub_r(v20, v42));
					v45 = add64(a0, splat64(40u64 as u64));
					v46 = lda_u32(v18, v34);
					v48 = i52588b48fc24db42(cx, fp.wrapping_add(12288), v34, v45, bsl_r(v34, { let w0 = words2(a1); let w1 = words2(v46); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), v44);
					v49 = lda_u32(v18, v34);
					v51 = i52588b48fc24db42(cx, fp.wrapping_add(12288), v34, v45, bsl_r(v34, { let w0 = words2(a2); let w1 = words2(v49); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), v44);
					v53 = ne64(v48, v51);
					v54 = bic_r(v34, v53);
					v56 = and_r(lt64s(v48, v51), splat(1));
					v61 = bsl_r(v34, cne_r(bsl_r(v54, and_r(clt_r(a1, a2), splat(1)), v56), R([vdupq_n_u32(0); 2])), v26);
					v62 = orr_r(v25, v34);
					(v65, v66) = (v62, v61);
					break 'b6;
				} else {
					(v65, v66) = (v25, v26);
					break 'b6;
				}
			}
			v67 = bic_r(v27, v65);
			v68 = any(&v67);
			if v68 {
				'b12: {
					v71 = lda_u32(add64(a0, splat64(28u64 as u64)), v67);
					v73 = cge_r(v20, v71);
					v74 = and_r(v67, v73);
					v75 = any(&v74);
					if v75 {
						v79 = lda_u32(add64(a0, splat64(36u64 as u64)), v74);
						v81 = add_r(v79, mul_r(v20, splat(120u32 as u32)));
						v82 = add64(a0, splat64(8u64 as u64));
						v83 = lda_u64(v82, v74);
						v87 = lda_u32_o(add64(v83, cat_w(add_r(v81, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
						(v95, v96, v97, v98) = (v74, 0u32, v66, v65);
						'l11: loop {
							'b19: {
								v99 = any(&v95);
								if v99 {
									v109 = clt_r(splat(v96 as u32), v87);
									v110 = and_r(v95, v109);
									v111 = any(&v110);
									if v111 {
										v114 = lda_u64(v82, v110);
										v117 = add64(add64(v114, cat_w(v81, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, splat64(((2u32.wrapping_mul(v96) as u64)) as u64)), v110);
										v122 = v121;
										v123 = add64(a0, splat64(40u64 as u64));
										v124 = lda_u32(v18, v110);
										v126 = i52588b48fc24db42(cx, fp.wrapping_add(12288), v110, v123, bsl_r(v110, { let w0 = words2(a1); let w1 = words2(v124); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), v122);
										v127 = lda_u32(v18, v110);
										v129 = i52588b48fc24db42(cx, fp.wrapping_add(12288), v110, v123, bsl_r(v110, { let w0 = words2(a2); let w1 = words2(v127); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), v122);
										v131 = ne64(v126, v129);
										v132 = and_r(v110, v131);
										v134 = bsl_r(v132, lt64s(v126, v129), v97);
										v135 = orr_r(v98, v132);
										v136 = bic_r(v110, v135);
										v137 = any(&v136);
										if v137 {
											v140 = v96.wrapping_add(1u32);
											(v95, v96, v97, v98) = (v136, v140, v134, v135);
											continue 'l11;
										} else {
											(v101, v102) = (v135, v134);
											break 'b19;
										}
									} else {
										(v101, v102) = (v98, v97);
										break 'b19;
									}
								} else {
									(v101, v102) = (v98, v97);
									break 'b19;
								}
							}
							v103 = bic_r(v74, v101);
							v105 = bsl_r(v103, clt_r(a1, a2), v102);
							v106 = orr_r(v101, v103);
							(v90, v91) = (v106, v105);
							break 'b12;
						}
					} else {
						(v90, v91) = (v65, v66);
						break 'b12;
					}
				}
				v92 = bic_r(v67, v90);
				v93 = any(&v92);
				if v93 {
					v143 = lda_u64(a0, v92);
					v144 = add64(a0, splat64(16u64 as u64));
					v145 = lda_u32(v144, v92);
					v150 = lda_u64_o(add64(v143, cat_w(add_r(v145, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v92);
					v151 = lo::<2, 4>(v150);
					v152 = add64(a0, splat64(24u64 as u64));
					v153 = lda_u32(v152, v92);
					v154 = and_r(v151, v153);
					v155 = lda_u64(a0, v92);
					v156 = lda_u32(v144, v92);
					v161 = lda_u64_o(add64(v155, cat_w(add_r(v156, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v92);
					v162 = lo::<2, 4>(v161);
					v163 = lda_u32(v152, v92);
					v164 = and_r(v162, v163);
					v166 = cne_r(v154, v164);
					v167 = and_r(v92, v166);
					v169 = bsl_r(v167, clt_r(v154, v164), v91);
					v170 = orr_r(v90, v167);
					v171 = bic_r(v92, v170);
					v173 = bsl_r(v171, clt_r(a1, a2), v169);
					v38 = v173;
					break 'b5;
				} else {
					v38 = v91;
					break 'b5;
				}
			} else {
				v38 = v66;
				break 'b5;
			}
		} else {
			v38 = v26;
			break 'b5;
		}
	}
	return v38;
}

/// `wv_flips`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4de6851039450585(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v21 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
		v25 = lda_u32_o(add64(v21, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v30 = ceq_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v31 = and_r(v1, v30);
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v32);
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v51 = lda_u32_o(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32)))), R([vdupq_n_u32(0); 2]))), v32);
				v52 = lda_u64(v35, v32);
				if v37 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v62 = lda_u32_o(add64(v52, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v56 as u32)))), R([vdupq_n_u32(0); 2]))), v32);
				v63 = i0ddfcc68b9896010(cx, fp.wrapping_add(11264), v32, a0, a1, a2, v51, a3, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v32, v65);
				v67 = any(&v66);
				if v67 {
					v69 = i0ddfcc68b9896010(cx, fp.wrapping_add(11264), v66, a0, a1, a2, v51, a3, v51);
					v71 = bsl_r(v66, ceq_r(v69, a3), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v32, v74, splat(if true { u32::MAX } else { 0 }));
			v40 = v75;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}


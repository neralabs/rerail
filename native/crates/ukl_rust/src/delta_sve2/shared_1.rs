//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `chains_place_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i000fd272f46beaf2(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v8: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v166: u32;
	v8 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(53248);
	i9c8e94a77e689ade(cx, fp.wrapping_add(36352), v8, v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(7936), 176);
	v60 = (l64(v59)[first(&v8) & 7] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = ia215259217eebe44(cx, fp.wrapping_add(36352), v8, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i6506bd37c82c5674(cx, fp.wrapping_add(36352), v8, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v53) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v8, v103);
			v105 = bic_r(v8, v104);
			v106 = any(&v105);
			if v106 {
				v108 = (fp as u64).wrapping_add(19968);
				v109 = (fp as u64).wrapping_add(51200);
				i53fa0114472c34ed(cx, fp.wrapping_add(36352), v105, v55, v73, v108.wrapping_sub(v109));
				v112 = fla((fp as u64).wrapping_add(19968), 216);
				v113 = (l64(v112)[first(&v105) & 7] as u64);
				core::ptr::copy((v113 as u64) as *const u8, (v108 as u64) as *mut u8, 216);
				v116 = (((v70.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v117 = if4d177b29973b08b(cx, fp.wrapping_add(36352), v105, v55, v116);
				v119 = add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v96));
				v122 = ldg_u32_o((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v105, v119), 1);
				v123 = add_r(v119, splat(4u32 as u32));
				v126 = ldg_u32_o((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v105, v123), 1);
				v128 = (((v117.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				(v131, v132, v133) = (v105, 0u32, v104);
				'l10: loop {
					v134 = any(&v131);
					if v134 {
						v137 = clt_r(splat(v132 as u32), v126);
						v138 = and_r(v131, v137);
						v139 = any(&v138);
						if v139 {
							'b17: {
								v144 = add_r(splat(v128 as u32), mul_r(splat(4u32 as u32), add_r(v122, splat(v132 as u32))));
								v147 = ld_u32((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v138, v144), 1);
								v148 = ie97812c1c977b9ad(cx, fp.wrapping_add(36352), v138, v108, v117, v96, v132, v147, 0u64, 0u32, false);
								v150 = cne_r(v148, splat(0u32 as u32));
								v151 = and_r(v138, v150);
								v152 = any(&v151);
								if v152 {
									v155 = add_r(v119, splat(12u32 as u32));
									{ let i = words2(v155); stj_u32(v151, v148, |j| ((0u64.wrapping_add((v117 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v159 = orr_r(v133, v151);
									v162 = v159;
									break 'b17;
								} else {
									v162 = v133;
									break 'b17;
								}
							}
							v163 = bic_r(v138, v162);
							v164 = any(&v163);
							if v164 {
								v166 = v132.wrapping_add(1u32);
								(v131, v132, v133) = (v163, v166, v162);
								continue 'l10;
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
	}
}

/// `wv_run_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i004cafe80ab60ea8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v100: u64;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v72: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v73: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	'b5: {
		v0 = k;
		v13 = add64(a0, splat64(200u64 as u64));
		v14 = fla((fp as u64).wrapping_add(11776), 56);
		cpy(at((fp as u64).wrapping_add(11776), iota(0), 56), l64(v13), &v0, 56);
		v16 = fla((fp as u64).wrapping_add(11828), 56);
		v17 = ld_u32(((fp as u64).wrapping_add(11828)) as *const u8, iota(0), 56);
		v18 = ceq_r(v17, splat(2u32 as u32));
		v19 = v18;
		v20 = and_r(v0, v19);
		v21 = fla((fp as u64).wrapping_add(11820), 56);
		v22 = ld_u32(((fp as u64).wrapping_add(11820)) as *const u8, iota(0), 56);
		v24 = and_r(v18, ceq_r(v22, splat(1u32 as u32)));
		v25 = v24;
		v26 = and_r(v0, v25);
		v27 = fla((fp as u64).wrapping_add(11816), 56);
		v28 = ld_u32(((fp as u64).wrapping_add(11816)) as *const u8, iota(0), 56);
		v31 = and_r(v24, cne_r(v28, splat(0u32 as u32)));
		v32 = and_r(v0, v31);
		v33 = bic_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = fla((fp as u64).wrapping_add(9728), 4);
			v100 = (fp as u64).wrapping_add(9728);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v33, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v38 = ia8fd410df430dcfd(cx, fp.wrapping_add(11776), v33, a0, a1, a2, a3, v100);
			v40 = ceq_r(v38, splat(4294967295u32 as u32));
			v41 = and_r(v33, v40);
			v42 = orr_r(v32, v41);
			v43 = bic_r(v33, v42);
			v44 = any(&v43);
			if v44 {
				v49 = fla((fp as u64).wrapping_add(17408), 56);
				cpy(at((fp as u64).wrapping_add(17408), iota(0), 56), l64(v13), &v43, 56);
				v51 = ld_u64(((fp as u64).wrapping_add(17408)) as *const u8, iota(0), 56);
				v52 = fla((fp as u64).wrapping_add(17440), 56);
				v53 = ld_u32(((fp as u64).wrapping_add(17440)) as *const u8, iota(0), 56);
				v58 = lda_u32_o(add64(v51, mul64(cat_w(add_r(v53, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v43);
				v59 = i9ff0b010d8d0b0a8(cx, fp.wrapping_add(19968), v43, a0, v58);
				v60 = add64(a0, splat64(216u64 as u64));
				v61 = lda_u64(v60, v43);
				v64 = lda_u32_o(add64(v61, cat_w(v38, R([vdupq_n_u32(0); 2]))), v43);
				(v67, v68, v69) = (v43, v64, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v70 = any(&v67);
						if v70 {
							v76 = cne_r(v68, splat(0u32 as u32));
							v77 = and_r(v67, v76);
							v78 = any(&v77);
							if v78 {
								v81 = sub_r(v68, splat(1u32 as u32));
								v82 = i4db14a95b0ef0c9a(cx, fp.wrapping_add(11776), v77, a0, a1, a2, v59, v81);
								v83 = v82;
								v84 = and_r(v77, v83);
								v86 = bsl_r(v84, add_r(v69, splat(1u32 as u32)), v69);
								v87 = bic_r(v77, v42);
								v88 = any(&v87);
								if v88 {
									v91 = lda_u64(v60, v87);
									v92 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r))));
									v97 = lda_u32(add64(v91, cat_w(add_r(v92, mul_r(splat(4u32 as u32), v81)), R([vdupq_n_u32(0); 2]))), v87);
									(v67, v68, v69) = (v87, v97, v86);
									continue 'l6;
								} else {
									v72 = v86;
									break 'b11;
								}
							} else {
								v72 = v69;
								break 'b11;
							}
						} else {
							v72 = v69;
							break 'b11;
						}
					}
					v73 = bsl_r(v43, v72, splat(0u32 as u32));
					v47 = v73;
					break 'b5;
				}
			} else {
				v47 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v47 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v47;
}

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i009ec0c2af70ff7f(cx: Cx) {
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
	i0b6db909d654f2d2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_free`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i00aceb8250baabf2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v15: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	v1 = k;
	v8 = i9c10a4934312450e(cx, fp.wrapping_add(10752), v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((fp as u64).wrapping_add(9984), 8);
					stj_u64(v20, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(9984)).wrapping_add(j as u64 * 8)) as *mut u8);
					v26 = i4657eff6ccb861c8(cx, fp.wrapping_add(10752), v20, a0, a1, a2, v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `ch_measure`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i00cda8a1a895af71(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v5: R<2>;
	let mut v16: R<2>;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v190: i64;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: u32;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v187: R<2>;
	v5 = k;
	v16 = R([vdupq_n_u32(0); 2]);
	v28 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v32 = add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), a2));
	v34 = add64(splat64(a1 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v32); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v36 = add_r(v32, splat(4u32 as u32));
	v38 = add64(splat64(a1 as u64), cat_w(v36, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v36); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v40 = add_r(v32, splat(8u32 as u32));
	v42 = add64(splat64(a1 as u64), cat_w(v40, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v40); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v44 = add_r(v32, splat(12u32 as u32));
	v46 = add64(splat64(a1 as u64), cat_w(v44, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v44); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v48 = iffad2fa3a2d29c40(cx, fp.wrapping_add(12288), v5, a0, a2);
	v50 = ceq_r(v48, splat(4294967295u32 as u32));
	v51 = and_r(v5, v50);
	v52 = bic_r(v5, v51);
	v53 = any(&v52);
	if v53 {
		v55 = icaf1a6144efb40ee(cx, fp.wrapping_add(12288), v52, a0, v28, a2, 0u32);
		v56 = icaf1a6144efb40ee(cx, fp.wrapping_add(12288), v52, a0, v28, a2, 1u32);
		v57 = i8f956bdc4b9c6bc5(cx, fp.wrapping_add(12288), v52, a0, a1, v55, v56);
		v58 = i29bc629390c14d5e(cx, fp.wrapping_add(12288), v52, a0, v55, v56, true, (0i64 as i64), (0i64 as i64));
		(v61, v62, v63, v64, v65, v66, v67, v68, v69, v70) = (v52, v58, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v71 = any(&v61);
				if v71 {
					v80 = cne_r(v62, splat(4294967295u32 as u32));
					v81 = and_r(v61, v80);
					v82 = any(&v81);
					if v82 {
						'b15: {
							v85 = id8e586b7e60553dd(cx, fp.wrapping_add(19968), v81, a0, splat(v30 as u32), v62, splat(2u32 as u32));
							v86 = bsl_w(v81, v85, v63);
							v87 = id8e586b7e60553dd(cx, fp.wrapping_add(19968), v81, a0, splat(v30 as u32), v62, splat(3u32 as u32));
							v88 = bsl_w(v81, v87, v64);
							v89 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v65);
							v90 = ib2577952e43a4b4c(cx, fp.wrapping_add(12288), v81, a0, v55, v56, v86, v88);
							v92 = bsl_r(v81, add_r(v66, splat(1u32 as u32)), v66);
							v93 = cgt_r(v90, splat(16u32 as u32));
							v96 = and_r(v93, ceq_r(v67, splat(0u32 as u32)));
							v97 = and_r(v81, v96);
							v98 = bsl_r(v97, splat(2u32 as u32), v67);
							v99 = id8e586b7e60553dd(cx, fp.wrapping_add(12288), v81, a0, splat(v30 as u32), v62, splat(4u32 as u32));
							v101 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
							v104 = eq64(v99, splat64(((v101 as i64)) as u64));
							v105 = and_r(v81, v104);
							v106 = any(&v105);
							if v106 {
								'b18: {
									v109 = id8e586b7e60553dd(cx, fp.wrapping_add(12288), v105, a0, splat(v30 as u32), v62, splat(5u32 as u32));
									v111 = ceq_r(v90, splat(0u32 as u32));
									v112 = bic_r(v105, v111);
									v115 = i66eee1537295550b(cx, fp.wrapping_add(12288), v105, a1, v109, bsl_r(v112, sub_r(v90, splat(1u32 as u32)), splat(0u32 as u32)));
									v117 = cne_r(v115, splat(4294967295u32 as u32));
									v118 = and_r(v105, v117);
									v119 = bic_r(v105, v117);
									v120 = any(&v118);
									if v120 {
										v130 = ie02ddf6a12165c65(cx, fp.wrapping_add(12288), v118, a1, v115);
										v132 = cgt_r(v130, v90);
										v133 = bic_r(v118, v132);
										v136 = bsl_r(v118, add_r(v68, bsl_r(v133, v90, v130)), v68);
										v139 = v136;
										break 'b18;
									} else {
										v139 = v68;
										break 'b18;
									}
								}
								v141 = ceq_r(v98, splat(0u32 as u32));
								v142 = and_r(v119, v141);
								v143 = bsl_r(v142, splat(10u32 as u32), v98);
								(v123, v124, v125) = (v105, v139, v143);
								break 'b15;
							} else {
								(v123, v124, v125) = (v16, v68, v98);
								break 'b15;
							}
						}
						'b24: {
							v126 = bic_r(v81, v123);
							v127 = bic_r(v126, v51);
							v128 = any(&v127);
							if v128 {
								v146 = bsl_r(v127, add_r(v124, v90), v124);
								v147 = id8e586b7e60553dd(cx, fp.wrapping_add(12288), v127, a0, splat(v30 as u32), v62, splat(4u32 as u32));
								v149 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
								v152 = eq64(v147, splat64(((v149 as i64)) as u64));
								v153 = and_r(v127, v152);
								v154 = orr_r(v123, v153);
								v155 = bic_r(v127, v154);
								v156 = bic_r(v155, v51);
								v157 = any(&v156);
								if v157 {
									v168 = bsl_r(v156, add_r(v69, splat(1u32 as u32)), v69);
									v169 = id8e586b7e60553dd(cx, fp.wrapping_add(12288), v156, a0, splat(v30 as u32), v62, splat(5u32 as u32));
									v170 = i5b99a8197d686f2a(cx, fp.wrapping_add(12288), v156, a1, v169, v90);
									v172 = ceq_r(v170, splat(4294967295u32 as u32));
									v173 = and_r(v156, v172);
									v174 = bic_r(v156, v172);
									v176 = bsl_r(v173, add_r(v70, splat(1u32 as u32)), v70);
									v177 = ceq_r(v57, R([vdupq_n_u32(0); 2]));
									v179 = and_r(v177, cne_r(v170, splat(6u32 as u32)));
									v182 = and_r(v179, ceq_r(v125, splat(0u32 as u32)));
									v183 = and_r(v174, v182);
									v184 = bsl_r(v183, splat(3u32 as u32), v125);
									(v160, v161, v162, v163) = (v184, v146, v168, v176);
									break 'b24;
								} else {
									(v160, v161, v162, v163) = (v125, v146, v69, v70);
									break 'b24;
								}
							} else {
								(v160, v161, v162, v163) = (v125, v124, v69, v70);
								break 'b24;
							}
						}
						v164 = bic_r(v81, v51);
						v165 = any(&v164);
						if v165 {
							v187 = i28f18aceedadedcb(cx, fp.wrapping_add(12288), v164, a0, v55, v56, v89, v86, v88);
							(v61, v62, v63, v64, v65, v66, v67, v68, v69, v70) = (v164, v187, v86, v88, v89, v92, v160, v161, v162, v163);
							continue 'l3;
						} else {
							(v73, v74, v75, v76, v77) = (v92, v160, v161, v162, v163);
							break 'b8;
						}
					} else {
						(v73, v74, v75, v76, v77) = (v66, v67, v68, v69, v70);
						break 'b8;
					}
				} else {
					(v73, v74, v75, v76, v77) = (v66, v67, v68, v69, v70);
					break 'b8;
				}
			}
			if v53 {
				'b21: {
					v190 = ((-1i64 as i32) as i64);
					v191 = ib68151b1f9809cd4(cx, fp.wrapping_add(12288), v52, a0, v55, v56, v190, v190);
					v193 = cgt_r(v73, splat(64u32 as u32));
					v194 = and_r(v52, v193);
					v195 = bic_r(v52, v193);
					v196 = bsl_r(v194, splat(1u32 as u32), v74);
					v197 = cgt_r(v191, splat(16u32 as u32));
					v200 = and_r(v197, ceq_r(v196, splat(0u32 as u32)));
					v201 = and_r(v195, v200);
					v202 = bsl_r(v201, splat(2u32 as u32), v196);
					v204 = cne_r(v202, splat(0u32 as u32));
					v205 = and_r(v52, v204);
					v206 = any(&v205);
					if v206 {
						{ let i = words2(v44); stj_u32(v205, v202, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v210 = orr_r(v51, v205);
						v213 = v210;
						break 'b21;
					} else {
						v213 = v51;
						break 'b21;
					}
				}
				v214 = bic_r(v52, v213);
				v215 = any(&v214);
				if v215 {
					v217 = v57;
					v218 = bic_r(v214, v217);
					v220 = add_r(v73, bsl_r(v218, splat(1u32 as u32), splat(0u32 as u32)));
					v223 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v220, splat(1u32 as u32))));
					{ let i = words2(v32); stj_u32(v214, add_r(v223, mul_r(splat(4u32 as u32), add_r(v75, v191))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v36); stj_u32(v214, bsl_r(v218, add_r(splat(2u32 as u32), v76), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v40); stj_u32(v214, orr_r(v220, R(core::array::from_fn(|r| vshlq_u32(v77.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i00d2105d47768b6b(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v16: R<2>;
	let mut v50: R<2>;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<4>;
	let mut v80: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<2>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: u32;
	let mut v141: R<2>;
	let mut v137: u32;
	let mut v139: R<2>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<2>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v162: bool;
	let mut v164: u32;
	let mut v169: i64;
	let mut v170: u32;
	let mut v171: R<4>;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v222: R<2>;
	let mut v223: u32;
	let mut v224: R<2>;
	let mut v232: R<2>;
	let mut v229: u32;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v253: u64;
	let mut v255: u64;
	let mut v257: u64;
	let mut v259: u64;
	let mut v260: u32;
	let mut v265: u32;
	let mut v268: u32;
	let mut v209: u32;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v279: u32;
	let mut v212: u64;
	let mut v245: u32;
	let mut v271: u32;
	let mut v272: u32;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v291: R<2>;
	let mut v294: R<4>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v321: u32;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: u32;
	let mut v307: u32;
	let mut v324: u32;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v309: u32;
	let mut v334: u32;
	let mut v336: u32;
	let mut v338: u64;
	let mut v339: u32;
	let mut v348: u32;
	let mut v346: u32;
	let mut v352: u32;
	let mut v355: u32;
	let mut v356: u64;
	let mut v357: u64;
	let mut v358: u64;
	let mut v360: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v366: bool;
	let mut v370: u32;
	let mut v371: u32;
	let mut v377: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v393: u32;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v601: u64;
	let mut v602: u64;
	let mut v411: R<2>;
	let mut v414: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v455: R<2>;
	let mut v461: R<2>;
	let mut v462: u32;
	let mut v463: bool;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v507: R<2>;
	let mut v512: R<2>;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v471: u64;
	let mut v472: u64;
	let mut v473: u32;
	let mut v482: u32;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v529: R<2>;
	let mut v530: u32;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<4>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v489: u32;
	let mut v533: R<4>;
	let mut v535: u64;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v546: R<2>;
	let mut v550: bool;
	let mut v593: u32;
	let mut v554: u32;
	let mut v562: u32;
	let mut v563: R<2>;
	let mut v564: u32;
	let mut v565: R<2>;
	let mut v567: R<4>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v582: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 2]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (fp as u64).wrapping_add(8704);
	v76 = (fp as u64).wrapping_add(46592);
	i9c8e94a77e689ade(cx, fp.wrapping_add(29696), v16, v75.wrapping_sub(v76));
	v79 = fla((fp as u64).wrapping_add(8704), 176);
	v80 = (l64(v79)[first(&v16) & 7] as u64);
	core::ptr::copy((v80 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v82 = ia215259217eebe44(cx, fp.wrapping_add(29696), v16, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i6506bd37c82c5674(cx, fp.wrapping_add(29696), v16, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v73) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v16, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words2(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 7] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v16, v75, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v154 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v155 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v16, v75, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v16, v75, v157);
					if v106 {
						if v106 {
							v184 = v158.wrapping_add(328u64);
							v185 = (((v184 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v185 as u32)))) {
								v164 = 0u32;
								'l25: loop {
									'b32: {
										v169 = (((v158.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v164)) as u64))) as u64)) as *const i64).read_unaligned();
										v170 = (v169 as u32);
										v171 = fla((fp as u64).wrapping_add(30208), 16);
										zrob((fp as u64).wrapping_add(30208), &v105, 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 16)) as *mut u8);
										v174 = fla((fp as u64).wrapping_add(30212), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30212)).wrapping_add(j as u64 * 16)) as *mut u8);
										v176 = fla((fp as u64).wrapping_add(30216), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30216)).wrapping_add(j as u64 * 16)) as *mut u8);
										v178 = fla((fp as u64).wrapping_add(30220), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30220)).wrapping_add(j as u64 * 16)) as *mut u8);
										v180 = (l64(v171)[first(&v105) & 7] as u64);
										v181 = id7dbd3e5ede6526d(cx, fp.wrapping_add(31232), v105, v155, v170, 0u32, v180);
										if ((v181 == 4294967295u32)) {
											break 'b32;
										} else {
											if v106 {
												(((v155.wrapping_add(((v181 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v200 = v155.wrapping_add(((v181.wrapping_add(8u32) as u64)));
												v201 = v155.wrapping_add(376u64);
												v202 = (((v201 as u64)) as *const u64).read_unaligned();
												(((v200 as u64)) as *mut u32).write_unaligned(((v202 as u32)));
												(((v201 as u64)) as *mut u64).write_unaligned(((v181 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v106 {
										v209 = v164.wrapping_add(1u32);
										if v106 {
											v212 = (((v184 as u64)) as *const u64).read_unaligned();
											if ((v209 < ((v212 as u32)))) {
												v164 = v209;
												continue 'l25;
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
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v162 = any(&v16);
				if v162 {
					'b31: {
						if v162 {
							(v222, v223, v224) = (v16, 0u32, v50);
							'l30: loop {
								'b41: {
									v229 = (((base_on(&v222, (v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v223)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v229 == 4294967295u32)) {
										v238 = orr_r(v224, v222);
										v241 = v238;
										break 'b41;
									} else {
										v241 = v224;
										break 'b41;
									}
								}
								v242 = bic_r(v222, v241);
								v243 = any(&v242);
								if v243 {
									v245 = v223.wrapping_add(1u32);
									if v243 {
										if ((v245 < 9u32)) {
											(v222, v223, v224) = (v242, v245, v241);
											continue 'l30;
										} else {
											v232 = v241;
											break 'b31;
										}
									} else {
										v232 = v241;
										break 'b31;
									}
								} else {
									v232 = v241;
									break 'b31;
								}
							}
						} else {
							v232 = v50;
							break 'b31;
						}
					}
					v233 = bic_r(v16, v232);
					v234 = any(&v233);
					if v234 {
						'b50: {
							v253 = (fp as u64).wrapping_add(29696);
							core::ptr::copy((v75 as u64) as *const u8, (v253 as u64) as *mut u8, 176);
							v255 = (((v93 as u64)) as *const u64).read_unaligned();
							v257 = if4d177b29973b08b(cx, fp.wrapping_add(36352), v233, v253, ((v255 as u32)));
							v259 = (((v257.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v260 = (v259 as u32);
							v265 = (((v147.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v260)) as u64))) as u64)) as *const u32).read_unaligned();
							v268 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
							if v234 {
								if ((0u32 < v260)) {
									(v271, v272) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v273 = add_r(splat(v271 as u32), a30);
											v274 = clt_r(v273, splat(v260 as u32));
											v275 = v274;
											v276 = and_r(v233, v275);
											v277 = any(&v276);
											if v277 {
												v291 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v273), splat(0u32 as u32))));
												v294 = ld_u64((0u64.wrapping_add((v257 as u64))) as *const u8, ix_on(v276, v291), 1);
												v297 = if367cd7b15942637(cx, fp.wrapping_add(29696), v276, v155, (lo::<2, 4>(v294)));
												v299 = bsl_r(v276, ceq_r(v297, splat(4294967295u32 as u32)), v274);
												v302 = v299;
												break 'b63;
											} else {
												v302 = v274;
												break 'b63;
											}
										}
										v303 = v302;
										v304 = bic_r(v233, v303);
										v306 = iff7f0a316d72f3c0(cx, fp.wrapping_add(29696), v233, bsl_r(v304, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v307 = v272.wrapping_add(v306);
										if v234 {
											v309 = v271.wrapping_add(a31);
											if v234 {
												if ((v309 < v260)) {
													(v271, v272) = (v309, v307);
													continue 'l55;
												} else {
													v279 = v307;
													break 'b50;
												}
											} else {
												v279 = v307;
												break 'b50;
											}
										} else {
											v279 = v307;
											break 'b50;
										}
									}
								} else {
									v279 = 0u32;
									break 'b50;
								}
							} else {
								v279 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v280 = and_r(v233, v104);
							v281 = any(&v280);
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned(v279);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v321 = (((v118 as u64)) as *const u32).read_unaligned();
							if v281 {
								v324 = i5524bd7429f976f6(cx, fp.wrapping_add(29696), v280, v155, v321);
								v325 = bsl_r(v280, splat(v324 as u32), splat(0u32 as u32));
								v328 = v325;
								break 'b68;
							} else {
								v328 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned((words2(v328)[last(&v280)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v334 = (((v118 as u64)) as *const u32).read_unaligned();
							v336 = ibec33a6a7cf1b580(cx, fp.wrapping_add(29696), v233, v155, v321);
							v338 = (((v155.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v339 = (v338 as u32);
							if ((v339 == 0u32)) {
								v348 = 0u32;
								break 'b78;
							} else {
								v346 = (((v155.wrapping_add(((v339.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v348 = v346;
								break 'b78;
							}
						}
						'b81: {
							if ((v336 != v348)) {
								v352 = 32u32.wrapping_add(4u32.wrapping_mul(v336));
								v355 = v352;
								break 'b81;
							} else {
								v355 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v356 = v155.wrapping_add(352u64);
							v357 = (((v356 as u64)) as *const u64).read_unaligned();
							v358 = 384u64.wrapping_add(v357);
							v360 = v358.wrapping_add(((v355 as u64)));
							v361 = v321.wrapping_sub(v334);
							v362 = (v361 as u64);
							v366 = if537d84ca135c3d2(cx, fp.wrapping_add(29696), v233, v101, 13u32, v360.wrapping_add(v362.wrapping_mul(((v268 as u64)))));
							if v366 {
								v370 = 1u32;
								break 'b84;
							} else {
								v370 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v371 = i49520b95d1eba66b(cx, fp.wrapping_add(29696), v233, v370, a30, a31, a27);
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned(v371);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v377 = (((v118 as u64)) as *const u32).read_unaligned();
						if ((v377 == 0u32)) {
							return ;
						} else {
							if v234 {
								'b94: {
									if ((v355 != 0u32)) {
										id57df9ab9befc0fd(cx, fp.wrapping_add(29696), v233, v155, v336, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v389 = (((v356 as u64)) as *const u64).read_unaligned();
									v391 = 384u32.wrapping_add(((v389 as u32)));
									if v234 {
										if ((0u32 < v260)) {
											(v393, v394, v395) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v396 = add_r(splat(v393 as u32), a30);
													v397 = clt_r(v396, splat(v260 as u32));
													v398 = v397;
													v399 = and_r(v233, v398);
													v400 = any(&v399);
													if v400 {
														v411 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v396), splat(0u32 as u32))));
														v414 = ld_u64((0u64.wrapping_add((v257 as u64))) as *const u8, ix_on(v399, v411), 1);
														v417 = bsl_r(v399, (lo::<2, 4>(v414)), splat(0u32 as u32));
														v418 = if367cd7b15942637(cx, fp.wrapping_add(29696), v399, v155, v417);
														v419 = bsl_r(v399, v418, splat(4294967295u32 as u32));
														v421 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v396));
														v424 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v399, v421), 1);
														v425 = bsl_r(v399, v424, splat(0u32 as u32));
														(v428, v429, v430) = (v419, v425, v417);
														break 'b107;
													} else {
														(v428, v429, v430) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b111: {
													v433 = and_r(v397, ceq_r(v428, splat(4294967295u32 as u32)));
													v434 = bic_r(v233, v433);
													v435 = bsl_r(v434, splat(0u32 as u32), splat(1u32 as u32));
													v436 = (fp as u64).wrapping_add(26624);
													v437 = (fp as u64).wrapping_add(32768);
													i36358ee429c59dea(cx, fp.wrapping_add(29696), v233, v435, a30, a31, a27, v436.wrapping_sub(v437));
													v440 = (fp as u64).wrapping_add(27136);
													i36358ee429c59dea(cx, fp.wrapping_add(29696), v233, v429, a30, a31, a27, v440.wrapping_sub(v437));
													v444 = clt_r(v394, splat(v334 as u32));
													v445 = and_r(v233, v444);
													v446 = bic_r(v233, v444);
													v447 = sub_r(splat(v334 as u32), v394);
													v448 = fla((fp as u64).wrapping_add(26628), 8);
													v449 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v451 = clt_r(v447, v449);
													v452 = bic_r(v445, v451);
													v453 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v455 = bsl_r(v446, splat(0u32 as u32), bsl_r(v452, v453, v447));
													if v281 {
														(v461, v462) = (v280, 0u32);
														'l110: loop {
															v463 = any(&v461);
															if v463 {
																v466 = clt_r(splat(v462 as u32), v455);
																v467 = and_r(v461, v466);
																v468 = any(&v467);
																if v468 {
																	v471 = v155.wrapping_add(376u64);
																	v472 = (((v471 as u64)) as *const u64).read_unaligned();
																	v473 = (v472 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v462) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v473);
																	v482 = (((v155.wrapping_add(((v473.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v471 as u64)) as *mut u64).write_unaligned(((v482 as u64)));
																	v485 = bic_r(v467, v232);
																	v486 = any(&v485);
																	if v486 {
																		v489 = v462.wrapping_add(1u32);
																		(v461, v462) = (v485, v489);
																		continue 'l110;
																	} else {
																		break 'b111;
																	}
																} else {
																	break 'b111;
																}
															} else {
																break 'b111;
															}
														}
													} else {
														break 'b111;
													}
												}
												'b120: {
													if v400 {
														'b124: {
															v492 = fla((fp as u64).wrapping_add(26624), 8);
															v493 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v494 = add_r(v394, v493);
															v496 = cne_r(v428, splat(4294967295u32 as u32));
															v497 = bic_r(v399, v496);
															v499 = clt_r(v494, splat(v334 as u32));
															v500 = and_r(v497, v499);
															v501 = bic_r(v497, v499);
															v502 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v503 = add_r(splat(1u32 as u32), v502);
															v507 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a28 as u64))) as *const u32, v503.0[r], v500.0[r])));
															v512 = bsl_r(v497, bsl_r(v501, add_r(splat(v391 as u32), mul_r(sub_r(v494, splat(v334 as u32)), splat(v268 as u32))), v507), v428);
															v513 = fla((fp as u64).wrapping_add(27136), 8);
															v514 = ld_u32(((fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v515 = add_r(v395, v514);
															v516 = add_r(v512, splat(4u32 as u32));
															{ let i = words2(v516); stj_u32(v399, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v400 {
																(v529, v530) = (v399, 0u32);
																'l123: loop {
																	v533 = add64(add64(splat64(v155 as u64), cat_w(v512, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
																	v535 = (2u32.wrapping_mul(v530) as u64);
																	{ let i = words2(v512); stj_u16(v529, splat(0u16 as u32), |j| ((0u64.wrapping_add((v155 as u64)).wrapping_add(8u64).wrapping_add((v535 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v538 = bic_r(v529, v232);
																	v539 = any(&v538);
																	if v539 {
																		v554 = v530.wrapping_add(1u32);
																		if v539 {
																			if ((v554 < 4u32)) {
																				(v529, v530) = (v538, v554);
																				continue 'l123;
																			} else {
																				break 'b124;
																			}
																		} else {
																			break 'b124;
																		}
																	} else {
																		break 'b124;
																	}
																}
															} else {
																break 'b124;
															}
														}
														'b136: {
															v541 = bic_r(v399, v232);
															v542 = add_r(v512, splat(24u32 as u32));
															{ let i = words2(v542); stj_u32(v541, splat(9u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v546 = add_r(v512, splat(28u32 as u32));
															{ let i = words2(v546); stj_u32(v541, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v550 = any(&v541);
															if v550 {
																v562 = 0u32;
																'l135: loop {
																	v563 = add_r(v512, splat(32u32 as u32));
																	v564 = 4u32.wrapping_mul(v562);
																	v565 = add_r(v563, splat(v564 as u32));
																	v567 = add64(splat64(v155 as u64), cat_w(v565, R([vdupq_n_u32(0); 2])));
																	v569 = idd8bf9cadbe4e4aa(cx, fp.wrapping_add(29696), v541, v147, v260, v265, add_r(v515, v429), v562);
																	v570 = idd8bf9cadbe4e4aa(cx, fp.wrapping_add(29696), v541, v147, v260, v265, v515, v562);
																	{ let i = words2(v565); stj_u32(v541, sub_r(v569, v570), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v550 {
																		v582 = v562.wrapping_add(1u32);
																		if v550 {
																			if ((v582 < 9u32)) {
																				v562 = v582;
																				continue 'l135;
																			} else {
																				break 'b136;
																			}
																		} else {
																			break 'b136;
																		}
																	} else {
																		break 'b136;
																	}
																}
															} else {
																break 'b136;
															}
														}
														{ let i = words2(v512); stj_u32(v541, v430, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v577 = and_r(v541, v433);
														v578 = any(&v577);
														if v578 {
															icdc13cdc827f368a(cx, fp.wrapping_add(29696), v577, v155, v512);
															break 'b120;
														} else {
															break 'b120;
														}
													} else {
														break 'b120;
													}
												}
												v522 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v523 = add_r(v394, v522);
												v524 = fla((fp as u64).wrapping_add(27140), 8);
												v525 = ld_u32(((fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v526 = add_r(v395, v525);
												if v234 {
													v593 = v393.wrapping_add(a31);
													if v234 {
														if ((v593 < v260)) {
															(v393, v394, v395) = (v593, v523, v526);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								if v281 {
									v601 = v155.wrapping_add(368u64);
									v602 = (((v601 as u64)) as *const u64).read_unaligned();
									(((v601 as u64)) as *mut u64).write_unaligned(v602.wrapping_add(((v321 as u64))));
									if ((v321 > v334)) {
										(((v356 as u64)) as *mut u64).write_unaligned(((v391.wrapping_add(v361.wrapping_mul(v268)).wrapping_sub(384u32) as u64)));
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

/// `order_open_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i00e4c5ba0b44fabe(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v154: R<4>;
	let mut v156: u64;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: u64;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v192: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(51712);
	i9c8e94a77e689ade(cx, fp.wrapping_add(34816), v5, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7936), 176);
	v59 = (l64(v58)[first(&v5) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = ia215259217eebe44(cx, fp.wrapping_add(34816), v5, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = i6506bd37c82c5674(cx, fp.wrapping_add(34816), v5, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v52) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				v107 = (fp as u64).wrapping_add(19968);
				v108 = (fp as u64).wrapping_add(49152);
				v109 = v107.wrapping_sub(v108);
				ifcedf5f017c35e5c(cx, fp.wrapping_add(34816), v104, v54, v69, v72, v109);
				v112 = (((v69.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v113 = if4d177b29973b08b(cx, fp.wrapping_add(34816), v104, v54, v112);
				v114 = fla((fp as u64).wrapping_add(20100), 144);
				v115 = ld_u32(((fp as u64).wrapping_add(20100)) as *const u8, iota(0), 144);
				v116 = fla((fp as u64).wrapping_add(20076), 144);
				v117 = ld_u32(((fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
				v119 = add_r(v115, mul_r(splat(4u32 as u32), v117));
				v120 = i401a0d03905d7477(cx, fp.wrapping_add(34816), v104, v113);
				v123 = i17263e395bec945a(cx, fp.wrapping_add(34816), v104, v80, 1u32, cat_w(add_r(v119, splat(v120 as u32)), R([vdupq_n_u32(0); 2])));
				v125 = ceq_r(v123, R([vdupq_n_u32(0); 2]));
				v126 = and_r(v104, v125);
				v127 = orr_r(v103, v126);
				v128 = bic_r(v104, v127);
				v129 = any(&v128);
				if v129 {
					'b15: {
						id1b046fdb01760a0(cx, fp.wrapping_add(34816), v128, v113);
						ifcedf5f017c35e5c(cx, fp.wrapping_add(34816), v128, v54, v69, v72, v109);
						v134 = fla((fp as u64).wrapping_add(20084), 144);
						v135 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
						v137 = add64(splat64(v113 as u64), cat_w(v135, R([vdupq_n_u32(0); 2])));
						v138 = fla((fp as u64).wrapping_add(20072), 144);
						v139 = ld_u32(((fp as u64).wrapping_add(20072)) as *const u8, iota(0), 144);
						stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v135, 1, v128, v139);
						v141 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
						v142 = add_r(v141, splat(4u32 as u32));
						v144 = add64(splat64(v113 as u64), cat_w(v142, R([vdupq_n_u32(0); 2])));
						v145 = fla((fp as u64).wrapping_add(20064), 144);
						v146 = ld_u32(((fp as u64).wrapping_add(20064)) as *const u8, iota(0), 144);
						stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v142, 1, v128, v146);
						if v129 {
							v150 = 0u32;
							'l14: loop {
								v151 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
								v154 = add64(add64(splat64(v113 as u64), cat_w(v151, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
								v156 = (2u32.wrapping_mul(v150) as u64);
								v157 = add64(v154, splat64(v156 as u64));
								v158 = fla((fp as u64).wrapping_add(19968), 144);
								v159 = add64(v158, splat64(80u64 as u64));
								v161 = ((v150 as u64)).wrapping_mul(4u64);
								v163 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(80u64).wrapping_add((v161 as u64))) as *const u8, iota(0), 144);
								{ let i = words2(v151); stj_u16(v128, and_r(v163, splat(0xffff)), |j| ((0u64.wrapping_add((v113 as u64)).wrapping_add(8u64).wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v129 {
									v192 = v150.wrapping_add(1u32);
									if v129 {
										if ((v192 < 4u32)) {
											v150 = v192;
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
					v167 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v168 = add_r(v167, splat(24u32 as u32));
					v170 = add64(splat64(v113 as u64), cat_w(v168, R([vdupq_n_u32(0); 2])));
					v171 = ld_u32(((fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v168, 1, v128, v171);
					v173 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v174 = add_r(v173, splat(28u32 as u32));
					v176 = add64(splat64(v113 as u64), cat_w(v174, R([vdupq_n_u32(0); 2])));
					v177 = fla((fp as u64).wrapping_add(20080), 144);
					v178 = ld_u32(((fp as u64).wrapping_add(20080)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v174, 1, v128, v178);
					v180 = fla((fp as u64).wrapping_add(20096), 144);
					v181 = ld_u32(((fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v181, 1, v128, splat(64u32 as u32));
					v185 = add_r(v181, splat(4u32 as u32));
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v185, 1, v128, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `rr_leaf`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i01356e785362f1fd(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v8 = i81ca846644698d1c(cx, fp.wrapping_add(2048), v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v13);
			v18 = add64(a0, splat64(40u64 as u64));
			v19 = lda_u64(v16, v13);
			v20 = i1a7723451497073f(cx, fp.wrapping_add(1024), v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `po_group_walk`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i014522a8d3766676(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>, a4: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v32: u32;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v244: u64;
	let mut v38: R<4>;
	let mut v245: u64;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v240: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v242: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v217: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v114: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v192: R<4>;
	let mut v246: u64;
	let mut v194: R<4>;
	let mut v247: u64;
	let mut v196: R<4>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: u32;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = i0c1ea76e1c4ec5ad(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v19 = iac30b56990ec1262(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla((fp as u64).wrapping_add(11264), 4);
								v244 = (fp as u64).wrapping_add(11264);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v22, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v38 = fla((fp as u64).wrapping_add(11520), 4);
								v245 = (fp as u64).wrapping_add(11520);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v22, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v40 = fla((fp as u64).wrapping_add(11776), 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { store_masked_u32((((fp as u64).wrapping_add(11776)) as *mut u32).add(4 * r), v.0[r], v22.0[r]); } }
								v42 = ceq_r(splat(v32 as u32), a2);
								v43 = (v32 as u64);
								v47 = orr_r(v42, ne64(and_r(shr64(a3, (v43 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v48 = v47;
								v49 = bic_r(v22, v48);
								v50 = any(&v49);
								if v50 {
									v61 = i6b5b26c56302e2bc(cx, fp.wrapping_add(14848), v49, a0, a1, v32);
									v63 = bsl_r(v49, ceq_r(v61, R([vdupq_n_u32(0); 2])), v47);
									v66 = v63;
									break 'b16;
								} else {
									v66 = v47;
									break 'b16;
								}
							}
							'b20: {
								v67 = v66;
								v68 = bic_r(v22, v67);
								v69 = any(&v68);
								if v69 {
									v71 = i2912cca50fa9835f(cx, fp.wrapping_add(14848), v68, a0, a1, v32);
									v72 = bsl_r(v68, v71, v66);
									v75 = v72;
									break 'b20;
								} else {
									v75 = v66;
									break 'b20;
								}
							}
							'b23: {
								v76 = v75;
								v77 = bic_r(v22, v76);
								v78 = any(&v77);
								if v78 {
									v80 = i291d5eea01e3968f(cx, fp.wrapping_add(14848), v77, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v244, v245);
									v82 = bsl_r(v77, ceq_r(v80, splat(4294967295u32 as u32)), v75);
									v85 = v82;
									break 'b23;
								} else {
									v85 = v75;
									break 'b23;
								}
							}
							'b28: {
								v86 = v85;
								v87 = and_r(v22, v86);
								v88 = bic_r(v22, v87);
								v89 = bic_r(v88, v21);
								v90 = any(&v89);
								if v90 {
									v92 = ic4171f320a4a8703(cx, fp.wrapping_add(14848), v89, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v27, v40);
									v93 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)) as *const u32).add(4 * r))));
									v95 = ceq_r(v93, splat(0u32 as u32));
									v96 = and_r(v89, v95);
									v97 = orr_r(v87, v96);
									v98 = bic_r(v89, v97);
									v99 = bic_r(v98, v21);
									v100 = any(&v99);
									if v100 {
										(v109, v110, v111) = (v99, 0u32, splat(0u32 as u32));
										'l29: loop {
											'b38: {
												v112 = any(&v109);
												if v112 {
													v124 = clt_r(splat(v110 as u32), v18);
													v125 = and_r(v109, v124);
													v126 = any(&v125);
													if v126 {
														'b45: {
															v129 = fla((fp as u64).wrapping_add(12544), 8);
															stj_u64(v125, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(12544)).wrapping_add(j as u64 * 8)) as *mut u8);
															v131 = i4657eff6ccb861c8(cx, fp.wrapping_add(14848), v125, splat64(a0 as u64), splat64(a1 as u64), a2, v110, v129);
															v132 = ceq_r(v131, splat(1u32 as u32));
															v133 = v132;
															v134 = and_r(v125, v133);
															v135 = any(&v134);
															if v135 {
																v138 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v139 = ia23a027354ef7dac(cx, fp.wrapping_add(14848), v134, splat64(a0 as u64), a1, v138, a3);
																v141 = bsl_r(v134, ceq_r(v139, R([vdupq_n_u32(0); 2])), v132);
																v144 = v141;
																break 'b45;
															} else {
																v144 = v132;
																break 'b45;
															}
														}
														'b52: {
															v145 = v144;
															v146 = and_r(v125, v145);
															v147 = any(&v146);
															if v147 {
																v149 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v150 = iaf0879ac71690424(cx, fp.wrapping_add(14848), v146, a0, a1, v32, v149);
																v152 = bsl_r(v146, ceq_r(v150, R([vdupq_n_u32(0); 2])), v144);
																v155 = v152;
																break 'b52;
															} else {
																v155 = v144;
																break 'b52;
															}
														}
														v156 = v155;
														v157 = and_r(v125, v156);
														v158 = bsl_r(v157, splat(1u32 as u32), v111);
														v159 = bic_r(v125, v21);
														v160 = any(&v159);
														if v160 {
															v162 = v110.wrapping_add(1u32);
															(v109, v110, v111) = (v159, v162, v158);
															continue 'l29;
														} else {
															v114 = v158;
															break 'b38;
														}
													} else {
														v114 = v111;
														break 'b38;
													}
												} else {
													v114 = v111;
													break 'b38;
												}
											}
											v116 = cne_r(v114, splat(0u32 as u32));
											v117 = and_r(v99, v116);
											v118 = orr_r(v97, v117);
											v119 = bic_r(v99, v118);
											v120 = bic_r(v119, v21);
											v121 = any(&v120);
											if v121 {
												v165 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r))));
												v167 = cne_r(v165, splat(4294967295u32 as u32));
												v168 = and_r(v120, v167);
												v169 = bic_r(v120, v167);
												v170 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r))));
												v171 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r))));
												v172 = bsl_r(v169, v171, v170);
												v174 = ceq_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v120, v174);
												v176 = orr_r(v118, v175);
												v177 = bic_r(v120, v176);
												v178 = bic_r(v177, v21);
												v179 = any(&v178);
												if v179 {
													v182 = ic4171f320a4a8703(cx, fp.wrapping_add(14848), v178, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), a3, v40);
													v184 = ceq_r(v182, splat(0u32 as u32));
													v185 = and_r(v178, v184);
													v186 = orr_r(v176, v185);
													v187 = bic_r(v178, v186);
													v188 = bic_r(v187, v21);
													v189 = any(&v188);
													if v189 {
														v192 = fla((fp as u64).wrapping_add(12800), 4);
														v246 = (fp as u64).wrapping_add(12800);
														{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v188, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v194 = fla((fp as u64).wrapping_add(13056), 4);
														v247 = (fp as u64).wrapping_add(13056);
														{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v188, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v196 = fla((fp as u64).wrapping_add(13312), 8);
														stj_u64(v188, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13312)).wrapping_add(j as u64 * 8)) as *mut u8);
														v198 = id18c3d9d44727156(cx, fp.wrapping_add(14848), v188, a0, a1, v32);
														v199 = i4c90cef3ae5853dc(cx, fp.wrapping_add(14848), v188, v198, v182, v246);
														v200 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
														v201 = i0924a8ea167c2726(cx, fp.wrapping_add(14848), v188, splat64(a0 as u64), v172, v199, v200, v196);
														v202 = i663986bec540126e(cx, fp.wrapping_add(14848), v188, a0, v172, 0u64, 0u32);
														v203 = i1a997b4e0b27ae07(cx, fp.wrapping_add(14848), v188, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v172, v182, v202, v247);
														v205 = lt64(v203, v33);
														v206 = and_r(v188, v205);
														v207 = bsl_w(v206, v203, v33);
														v208 = add64(v34, v201);
														v210 = lt64(v208, v34);
														v211 = bic_r(v188, v210);
														v213 = bsl_w(v188, bsl_w(v211, v208, splat64(18446744073709551615u64 as u64)), v34);
														v214 = bsl_r(v188, splat(1u32 as u32), v35);
														(v103, v104, v105) = (v207, v213, v214);
														break 'b28;
													} else {
														(v103, v104, v105) = (v33, v34, v35);
														break 'b28;
													}
												} else {
													(v103, v104, v105) = (v33, v34, v35);
													break 'b28;
												}
											} else {
												(v103, v104, v105) = (v33, v34, v35);
												break 'b28;
											}
										}
									} else {
										(v103, v104, v105) = (v33, v34, v35);
										break 'b28;
									}
								} else {
									(v103, v104, v105) = (v33, v34, v35);
									break 'b28;
								}
							}
							if v23 {
								v217 = v32.wrapping_add(1u32);
								if v23 {
									if ((v217 < v17)) {
										(v32, v33, v34, v35) = (v217, v103, v104, v105);
										continue 'l9;
									} else {
										(v52, v53, v54) = (v105, v103, v104);
										break 'b8;
									}
								} else {
									(v52, v53, v54) = (v105, v103, v104);
									break 'b8;
								}
							} else {
								(v52, v53, v54) = (v105, v103, v104);
								break 'b8;
							}
						}
					} else {
						(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v226 = cne_r(v52, splat(0u32 as u32));
					v227 = and_r(v22, v226);
					v228 = bic_r(v22, v226);
					v229 = any(&v227);
					if v229 {
						v232 = ic5d104877e342f2e(cx, fp.wrapping_add(14848), v227, v54, 65536u64);
						v233 = add64(v53, v232);
						v235 = lt64(v233, v53);
						v236 = bic_r(v227, v235);
						v237 = bsl_w(v236, v233, splat64(18446744073709551615u64 as u64));
						v240 = v237;
						break 'b17;
					} else {
						v240 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v242 = bsl_w(v22, bsl_w(v228, splat64(18446744073709551615u64 as u64), v240), splat64(18446744073709551615u64 as u64));
				v30 = v242;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `k0_is_statement`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i01568249d2f194b6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v6 = cne_r(a1, splat(0u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = add64(a0, splat64(8u64 as u64));
			v12 = lda_u64(v11, v8);
			v13 = add64(a0, splat64(40u64 as u64));
			v14 = lda_u64(v11, v8);
			v15 = iecefb12bd5985edb(cx, fp.wrapping_add(1024), v8, v12, v13, v14, a1);
			v17 = bsl_r(v8, ceq_r(v15, splat(0u32 as u32)), v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	'b6: {
		v21 = v20;
		v22 = and_r(v0, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i1c7ba23c74688626(cx, fp.wrapping_add(1024), v22, a0, a1);
			v26 = bsl_r(v22, v25, v20);
			v29 = v26;
			break 'b6;
		} else {
			v29 = v20;
			break 'b6;
		}
	}
	return v29;
}

/// `po_line_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0163b4cc2fe0ab6f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: R<2>, a6: u64) {
	let mut v3: R<2>;
	let mut v32: u32;
	let mut v34: u32;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v51: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v79: R<2>;
	let mut v108: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	'b3: {
		v3 = k;
		v32 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a5), 1);
		v39 = sx64(v37);
		v40 = add_r(a5, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v40), 1);
		v45 = sx64(v43);
		if ((v32 == 4294967295u32)) {
			v51 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v49 = iaa281b323338bca3(cx, fp.wrapping_add(12800), v3, a0, v32, v39, v45);
			v51 = v49;
			break 'b3;
		}
	}
	'b6: {
		v53 = ceq_r(v51, splat(4294967295u32 as u32));
		v54 = bic_r(v3, v53);
		v55 = any(&v54);
		if v55 {
			v57 = icaf1a6144efb40ee(cx, fp.wrapping_add(12800), v54, a0, v32, v51, 2u32);
			v58 = bsl_w(v54, v57, splat64((0i64 as i64) as u64));
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	v62 = add_r(a5, splat(20u32 as u32));
	v65 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v62), 1);
	v67 = ceq_r(v65, splat(2u32 as u32));
	v68 = bic_r(v3, v67);
	v69 = bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32));
	v71 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v72 = i29bc629390c14d5e(cx, fp.wrapping_add(12800), v3, a0, v39, v45, true, (0i64 as i64), (0i64 as i64));
	(v74, v75, v76) = (v3, v72, splat(0u32 as u32));
	'l7: loop {
		'b12: {
			v77 = any(&v74);
			if v77 {
				v102 = cne_r(v75, splat(4294967295u32 as u32));
				v103 = and_r(v74, v102);
				v104 = any(&v103);
				if v104 {
					v108 = bsl_r(v103, add_r(v76, splat(1u32 as u32)), v76);
					if v104 {
						v111 = id8e586b7e60553dd(cx, fp.wrapping_add(20480), v103, a0, splat(v34 as u32), v75, splat(2u32 as u32));
						v112 = id8e586b7e60553dd(cx, fp.wrapping_add(20480), v103, a0, splat(v34 as u32), v75, splat(3u32 as u32));
						v113 = i28f18aceedadedcb(cx, fp.wrapping_add(12800), v103, a0, v39, v45, splat(if false { u32::MAX } else { 0 }), v111, v112);
						(v74, v75, v76) = (v103, v113, v108);
						continue 'l7;
					} else {
						v79 = v108;
						break 'b12;
					}
				} else {
					v79 = v76;
					break 'b12;
				}
			} else {
				v79 = v76;
				break 'b12;
			}
		}
		v80 = fla((fp as u64).wrapping_add(10752), 64);
		v81 = add64(splat64(a6 as u64), v80);
		stj_u64(v3, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a6 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a6 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a6 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, v39, |j| (((fp as u64).wrapping_add(10752).wrapping_add((a6 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, v45, |j| (((fp as u64).wrapping_add(10752).wrapping_add((a6 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, v61, |j| (((fp as u64).wrapping_add(10752).wrapping_add((a6 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u32(v3, v69, |j| (((fp as u64).wrapping_add(10752).wrapping_add((a6 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u32(v3, v79, |j| (((fp as u64).wrapping_add(10752).wrapping_add((a6 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u32(v3, v71, |j| (((fp as u64).wrapping_add(10752).wrapping_add((a6 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		return ;
	}
}

/// `phase_pstarts`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i016a221b24a19ad9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 2])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i9a821c5e75efd7a4(cx, fp.wrapping_add(9728), v17, a0, a1, a2);
			v22 = i9a821c5e75efd7a4(cx, fp.wrapping_add(9728), v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	stg_u32_o((0u64.wrapping_add((v8 as u64))) as *mut u8, v12, 1, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `house_adds`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i017cf789ff625861(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v102: bool;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v91: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v83: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v176: R<2>;
	let mut v144: i64;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v170: u32;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v210: bool;
	let mut v162: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v232: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v243: R<4>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v248: R<4>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v267: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v259: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), a5);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					'b12: {
						if v36 {
							(v41, v42, v43) = (v35, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b21: {
									v44 = v42;
									v45 = and_r(v41, v44);
									v46 = any(&v45);
									if v46 {
										v60 = 320u32.wrapping_add(40u32.wrapping_mul(v23));
										v61 = 8u32.wrapping_mul(v43);
										v65 = (((a1.wrapping_add(((v60.wrapping_add(v61) as u64))) as u64)) as *const u64).read_unaligned();
										v66 = (v65 as i64);
										v69 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v61 as u32));
										v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v69), 1);
										v75 = bsl_r(v45, eq64(splat64(v66 as u64), v72), v42);
										v78 = v75;
										break 'b21;
									} else {
										v78 = v42;
										break 'b21;
									}
								}
								v79 = bsl_r(v41, v78, v42);
								v80 = bic_r(v41, v24);
								v81 = any(&v80);
								if v81 {
									v83 = v43.wrapping_add(1u32);
									if v81 {
										if ((v83 < 4u32)) {
											(v41, v42, v43) = (v80, v79, v83);
											continue 'l11;
										} else {
											v48 = v79;
											break 'b12;
										}
									} else {
										v48 = v79;
										break 'b12;
									}
								} else {
									v48 = v79;
									break 'b12;
								}
							}
						} else {
							v48 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v49 = bic_r(v35, v24);
					v50 = v48;
					v51 = and_r(v49, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v25);
					v53 = orr_r(v24, v51);
					v54 = bic_r(v35, v53);
					v55 = any(&v54);
					if v55 {
						v91 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v54, v91, v53, v52);
						continue 'l1;
					} else {
						(v28, v29) = (v53, v52);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		'b14: {
			v30 = bic_r(v4, v28);
			v31 = any(&v30);
			if v31 {
				(v98, v99, v100, v101) = (v30, 0u32, v28, v29);
				'l13: loop {
					'b24: {
						v102 = any(&v98);
						if v102 {
							v110 = clt_r(splat(v99 as u32), a3);
							v111 = and_r(v98, v110);
							v112 = any(&v111);
							if v112 {
								'b34: {
									v116 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v122 = (((a2.wrapping_add(((v116.wrapping_add(((4u32.wrapping_mul(v99) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
									v123 = (v122 > (0i64 as i32));
									if v112 {
										(v126, v127, v128) = (v111, splat(if v123 { u32::MAX } else { 0 }), 0u32);
										'l33: loop {
											'b45: {
												v129 = v127;
												v130 = and_r(v126, v129);
												v131 = any(&v130);
												if v131 {
													v144 = i2b0e86c58884f0fd(cx, fp.wrapping_add(31744), v130, a2, v99, v128);
													v146 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v147 = 8u32.wrapping_mul(v128);
													v148 = add_r(v146, splat(v147 as u32));
													v151 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v148), 1);
													v154 = bsl_r(v130, eq64(splat64(v144 as u64), v151), v127);
													v157 = v154;
													break 'b45;
												} else {
													v157 = v127;
													break 'b45;
												}
											}
											v158 = bsl_r(v126, v157, v127);
											v159 = bic_r(v126, v100);
											v160 = any(&v159);
											if v160 {
												v162 = v128.wrapping_add(1u32);
												if v160 {
													if ((v162 < 4u32)) {
														(v126, v127, v128) = (v159, v158, v162);
														continue 'l33;
													} else {
														v133 = v158;
														break 'b34;
													}
												} else {
													v133 = v158;
													break 'b34;
												}
											} else {
												v133 = v158;
												break 'b34;
											}
										}
									} else {
										v133 = splat(if v123 { u32::MAX } else { 0 });
										break 'b34;
									}
								}
								v134 = bic_r(v111, v100);
								v135 = v133;
								v136 = and_r(v134, v135);
								v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v101);
								v138 = orr_r(v100, v136);
								v139 = bic_r(v111, v138);
								v140 = any(&v139);
								if v140 {
									v170 = v99.wrapping_add(1u32);
									(v98, v99, v100, v101) = (v139, v170, v138, v137);
									continue 'l13;
								} else {
									(v104, v105) = (v138, v137);
									break 'b24;
								}
							} else {
								(v104, v105) = (v100, v101);
								break 'b24;
							}
						} else {
							(v104, v105) = (v100, v101);
							break 'b24;
						}
					}
					v106 = bic_r(v30, v104);
					v107 = any(&v106);
					if v107 {
						if ((a4 == 4294967295u32)) {
							v176 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v105);
							v96 = v176;
							break 'b14;
						} else {
							if v107 {
								v179 = fla((fp as u64).wrapping_add(6912), 368);
								v181 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v182 = add_r(v181, splat(0u32 as u32));
								v185 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v106, v182), 1);
								v186 = v185;
								v187 = (fp as u64).wrapping_add(38144);
								v188 = (fp as u64).wrapping_add(91648);
								i2c2076e3ed4e1b37(cx, fp.wrapping_add(73728), v106, a0, a4, v187.wrapping_sub(v188));
								v191 = fla((fp as u64).wrapping_add(38448), 368);
								stj_u32(v106, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 368)) as *mut u8);
								v193 = fla((fp as u64).wrapping_add(38424), 368);
								stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 368)) as *mut u8);
								v195 = fla((fp as u64).wrapping_add(38408), 368);
								stj_u64(v106, v186, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 368)) as *mut u8);
								v197 = fla((fp as u64).wrapping_add(38144), 368);
								v198 = fla((fp as u64).wrapping_add(61952), 4);
								v200 = fla((fp as u64).wrapping_add(18688), 4);
								cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(38144), &v106, 368);
								v203 = ie24a2b3ea93ef48c(cx, fp.wrapping_add(31744), v106, v179);
								(v206, v207, v208, v209) = (v106, v203, v104, v105);
								'l46: loop {
									'b55: {
										v210 = any(&v206);
										if v210 {
											v218 = cne_r(v207, splat(4294967295u32 as u32));
											v219 = and_r(v206, v218);
											v220 = any(&v219);
											if v220 {
												'b61: {
													if v220 {
														(v225, v226, v227) = (v219, splat(if true { u32::MAX } else { 0 }), 1u32);
														'l60: loop {
															'b66: {
																v228 = v226;
																v229 = and_r(v225, v228);
																v230 = any(&v229);
																if v230 {
																	v243 = icaf1a6144efb40ee(cx, fp.wrapping_add(31744), v229, a0, a4, v207, v227);
																	v244 = 8u32.wrapping_mul(v227);
																	v245 = add_r(v181, splat(v244 as u32));
																	v248 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v229, v245), 1);
																	v251 = bsl_r(v229, eq64(v243, v248), v226);
																	v254 = v251;
																	break 'b66;
																} else {
																	v254 = v226;
																	break 'b66;
																}
															}
															v255 = bsl_r(v225, v254, v226);
															v256 = bic_r(v225, v208);
															v257 = any(&v256);
															if v257 {
																v259 = v227.wrapping_add(1u32);
																if v257 {
																	if ((v259 < 4u32)) {
																		(v225, v226, v227) = (v256, v255, v259);
																		continue 'l60;
																	} else {
																		v232 = v255;
																		break 'b61;
																	}
																} else {
																	v232 = v255;
																	break 'b61;
																}
															} else {
																v232 = v255;
																break 'b61;
															}
														}
													} else {
														v232 = splat(if true { u32::MAX } else { 0 });
														break 'b61;
													}
												}
												v233 = bic_r(v219, v208);
												v234 = v232;
												v235 = and_r(v233, v234);
												v236 = bsl_r(v235, splat(if false { u32::MAX } else { 0 }), v209);
												v237 = orr_r(v208, v235);
												v238 = bic_r(v219, v237);
												v239 = any(&v238);
												if v239 {
													v267 = ie24a2b3ea93ef48c(cx, fp.wrapping_add(31744), v238, v179);
													(v206, v207, v208, v209) = (v238, v267, v237, v236);
													continue 'l46;
												} else {
													(v212, v213) = (v237, v236);
													break 'b55;
												}
											} else {
												(v212, v213) = (v208, v209);
												break 'b55;
											}
										} else {
											(v212, v213) = (v208, v209);
											break 'b55;
										}
									}
									v214 = bic_r(v106, v212);
									v215 = bsl_r(v214, splat(if true { u32::MAX } else { 0 }), v213);
									v96 = v215;
									break 'b14;
								}
							} else {
								v96 = v105;
								break 'b14;
							}
						}
					} else {
						v96 = v105;
						break 'b14;
					}
				}
			} else {
				v96 = v29;
				break 'b14;
			}
		}
		return v96;
	}
}

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i01909dc6ae8046a0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = iff6490476242f178(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `text_ok`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i01979c345e94276e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((fp as u64).wrapping_add(768), 4);
	v12 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
	{ let v: R<2> = v12; for r in 0..2 { store_masked_u32((((fp as u64).wrapping_add(768)) as *mut u32).add(4 * r), v.0[r], v2.0[r]); } }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((fp as u64).wrapping_add(1024), 4);
				v25 = i7d89c344abd7ebf6(cx, fp.wrapping_add(2048), v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `probe_cmp`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i01cd6b04f9fe24c8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v22: u64;
	let mut v28: R<4>;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = i5d73826515be0522(cx, fp.wrapping_add(4608), v17, a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = ia48e139383c72acc(cx, fp.wrapping_add(4608), v17, a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `clif_t_ld`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i01f52b41d832f55b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = if65189b54b0a9627(cx, fp.wrapping_add(2048), v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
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

/// `xctx`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i01f755922edc791a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u64) {
	let mut v2: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	v2 = k;
	v23 = lda_u64(a0, v2);
	v25 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	v27 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	v29 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	v30 = sub_r(v29, splat(1u32 as u32));
	v32 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	v33 = lda_u32(a1, v2);
	v35 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v36 = add_r(v35, splat(112u32 as u32));
	v39 = cat_w(and_r(v36, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v42 = lda_u32_o(add64(a2, cat_w(v36, R([vdupq_n_u32(0); 2]))), v2);
	v46 = lo::<2, 4>(add64(v39, mul64(sx64(v42), splat64((8i64 as i64) as u64))));
	v47 = fla((fp as u64).wrapping_add(18944), 288);
	v48 = add64(v47, splat64(40u64 as u64));
	v49 = add64(a1, splat64(232u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add(40u64), iota(0), 288), l64(v49), &v2, 248);
	v51 = fla((fp as u64).wrapping_add(28160), 288);
	v52 = add64(splat64(a3 as u64), v51);
	cpy(at((fp as u64).wrapping_add(28160).wrapping_add((a3 as u64)).wrapping_add(40u64), iota(0), 288), l64(v49), &v2, 248);
	stj_u64(v2, v23, |j| (((fp as u64).wrapping_add(28160).wrapping_add((a3 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v2, a2, |j| (((fp as u64).wrapping_add(28160).wrapping_add((a3 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v25, |j| (((fp as u64).wrapping_add(28160).wrapping_add((a3 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v27, |j| (((fp as u64).wrapping_add(28160).wrapping_add((a3 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v30, |j| (((fp as u64).wrapping_add(28160).wrapping_add((a3 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v32, |j| (((fp as u64).wrapping_add(28160).wrapping_add((a3 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v33, |j| (((fp as u64).wrapping_add(28160).wrapping_add((a3 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v46, |j| (((fp as u64).wrapping_add(28160).wrapping_add((a3 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `merge_stats_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i171ac3e28176a7b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(72704);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v122 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(75776), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(75776), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v127 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v133 = fla((cx.fp as u64).wrapping_add(36864), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(58880), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(58880), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(55808), 64);
			cpyb((cx.fp as u64).wrapping_add(55808), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v7);
			v149 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i1a16796d905d1a2f(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, splat64(v143 as u64), v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(81920), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			v154 = fla((cx.fp as u64).wrapping_add(45824), 288);
			i4f7198cbb9c7c7ec(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v121, splat64(v139 as u64));
			v156 = fla((cx.fp as u64).wrapping_add(80896), 288);
			cpyb((cx.fp as u64).wrapping_add(45824), (cx.fp as u64).wrapping_add(80896), &v7, 288);
			ia45b6b8042d9432d(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, splat64(v139 as u64), v140, v154, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i171c374ccaf4cdcd(cx: Cx) {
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
	ie8bd9535c325efaf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `text_ascii`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1752214e5adc03bc(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v57: R<2>;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add_r(a1, splat(a3 as u32));
			v18 = clt_r(v16, a2);
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, a2, v16);
			(v26, v27, v28, v29) = (v0, a1, splat(v6 as u32), v5);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(v27, v20);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							v45 = lda_u8(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 2]))), v39);
							v48 = cge_r(v45, splat(128u32 as u32));
							v49 = and_r(v39, v48);
							v50 = bsl_r(v49, splat(4294967295u32 as u32), v28);
							v51 = orr_r(v29, v49);
							v52 = bic_r(v39, v51);
							v53 = any(&v52);
							if v53 {
								v57 = bsl_r(v52, add_r(v27, splat(1u32 as u32)), v27);
								(v26, v27, v28, v29) = (v52, v57, v50, v51);
								continue 'l3;
							} else {
								(v32, v33) = (v51, v50);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v0, v32);
				v35 = bsl_r(v34, v20, v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v22 = iaabe5c7e82244a09(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `po_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i17b6597b001fa28d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: i64;
	let mut v46: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v58: bool;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v108: bool;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v99: R<2>;
	let mut v134: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v146: bool;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v176: R<2>;
	let mut v154: R<4>;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v172: R<2>;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v19 = (l64(a0)[first(&v4) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = (l64(a1)[first(&v4) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v31 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
				v33 = cne_r(v31, splat(0u32 as u32));
				v34 = and_r(v4, v33);
				v35 = any(&v34);
				if v35 {
					v41 = add64(a1, splat64(24u64 as u64));
					v42 = lda_u64(v41, v34);
					v43 = add64(a1, splat64(32u64 as u64));
					v44 = lda_u64(v43, v34);
					v45 = ((-1i64 as i32) as i64);
					v46 = i9c0f73c37664dc86(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, v42, v44, splat64(v45 as u64), splat64(v45 as u64));
					(v54, v55, v56, v57) = (v34, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v58 = any(&v54);
						if v58 {
							v61 = clt_r(v55, v46);
							v62 = and_r(v54, v61);
							v63 = any(&v62);
							if v63 {
								'b19: {
									v66 = lda_u64(v41, v62);
									v67 = lda_u64(v43, v62);
									v69 = if380f7585c969546(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, a0, v66, v67, splat64(v45 as u64), splat64(v45 as u64), cat_w(v55, R([vdupq_n_u32(0); 2])));
									v70 = cne_r(v69, splat(4294967295u32 as u32));
									v71 = v70;
									v72 = and_r(v62, v71);
									v73 = any(&v72);
									if v73 {
										v76 = lda_u64(v41, v72);
										v77 = cat_w(v69, R([vdupq_n_u32(0); 2]));
										v78 = fla((cx.fp as u64).wrapping_add(10240), 8);
										v79 = i11632f8288114900(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v72, a0, v76, v77, v78);
										v81 = bsl_r(v72, ceq_r(v79, splat(1u32 as u32)), v70);
										v84 = v81;
										break 'b19;
									} else {
										v84 = v70;
										break 'b19;
									}
								}
								v85 = v84;
								v86 = and_r(v62, v85);
								v87 = fla((cx.fp as u64).wrapping_add(10240), 8);
								v88 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
								v91 = and_r(v84, eq64(v88, a2));
								v92 = and_r(v62, v91);
								v93 = bsl_r(v92, splat(if true { u32::MAX } else { 0 }), v56);
								v94 = orr_r(v57, v92);
								v95 = bic_r(v62, v94);
								v96 = any(&v95);
								if v96 {
									v99 = bsl_r(v95, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v95, v99, v93, v94);
									continue 'l6;
								} else {
									(v49, v50) = (v94, v93);
									break 'b7;
								}
							} else {
								(v49, v50) = (v57, v56);
								break 'b7;
							}
						} else {
							(v49, v50) = (v57, v56);
							break 'b7;
						}
					}
				} else {
					(v49, v50) = (v9, splat(if v17 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v51 = bic_r(v4, v49);
			v52 = any(&v51);
			if v52 {
				(v104, v105, v106, v107) = (v51, splat(0u32 as u32), v49, v50);
				'l14: loop {
					'b22: {
						v108 = any(&v104);
						if v108 {
							v116 = lda_u32(add64(a1, splat64(52u64 as u64)), v104);
							v118 = clt_r(v105, v116);
							v119 = and_r(v104, v118);
							v120 = any(&v119);
							if v120 {
								'b28: {
									v127 = eq64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v105, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
									v128 = and_r(v119, v127);
									v129 = bic_r(v119, v128);
									v130 = bic_r(v129, v106);
									v131 = any(&v130);
									if v131 {
										v134 = i8e9ea459c9c177ed(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v130, a0, a1, v105);
										(v142, v143, v144, v145) = (v130, splat(0u32 as u32), v107, v106);
										'l27: loop {
											v146 = any(&v142);
											if v146 {
												v149 = clt_r(v143, v134);
												v150 = and_r(v142, v149);
												v151 = any(&v150);
												if v151 {
													v154 = fla((cx.fp as u64).wrapping_add(10240), 8);
													v155 = (words2(v143)[first(&v150) & 7] as u32);
													v156 = i4b0f843a8a70106b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v150, a0, a1, v105, v155, v154);
													v157 = ceq_r(v156, splat(1u32 as u32));
													v158 = v157;
													v159 = and_r(v150, v158);
													v160 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
													v163 = and_r(v157, eq64(v160, a2));
													v164 = and_r(v150, v163);
													v165 = bsl_r(v164, splat(if true { u32::MAX } else { 0 }), v144);
													v166 = orr_r(v145, v164);
													v167 = bic_r(v150, v166);
													v168 = any(&v167);
													if v168 {
														v172 = bsl_r(v167, add_r(v143, splat(1u32 as u32)), v143);
														(v142, v143, v144, v145) = (v167, v172, v165, v166);
														continue 'l27;
													} else {
														(v137, v138) = (v166, v165);
														break 'b28;
													}
												} else {
													(v137, v138) = (v145, v144);
													break 'b28;
												}
											} else {
												(v137, v138) = (v145, v144);
												break 'b28;
											}
										}
									} else {
										(v137, v138) = (v106, v107);
										break 'b28;
									}
								}
								v139 = bic_r(v119, v137);
								v140 = any(&v139);
								if v140 {
									v176 = bsl_r(v139, add_r(v105, splat(1u32 as u32)), v105);
									(v104, v105, v106, v107) = (v139, v176, v137, v138);
									continue 'l14;
								} else {
									(v110, v111) = (v137, v138);
									break 'b22;
								}
							} else {
								(v110, v111) = (v106, v107);
								break 'b22;
							}
						} else {
							(v110, v111) = (v106, v107);
							break 'b22;
						}
					}
					v112 = bic_r(v51, v110);
					v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v111);
					v39 = v113;
					break 'b5;
				}
			} else {
				v39 = v50;
				break 'b5;
			}
		} else {
			v37 = i1e21088ee854f281(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v19, v23, a2, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i17c017d642e54086(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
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
								v142 = i28144e84807ed333(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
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

/// `probe_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i17c1611ffdb7ad6e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	'b4: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25) = (v3, a1, splat64(0u64 as u64));
			'l3: loop {
				v26 = any(&v23);
				if v26 {
					v29 = cne_r(v24, splat(4294967295u32 as u32));
					v30 = and_r(v23, v29);
					v31 = any(&v30);
					if v31 {
						'b11: {
							v34 = fla((cx.fp as u64).wrapping_add(6912), 80);
							v35 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v36 = (l64(a0)[first(&v30) & 7] as u64);
							v38 = eq64(a0, splat64(v36 as u64));
							v39 = bic_r(v30, v38);
							v40 = any(&v39);
							if v40 {
								idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v30, a0, v24);
								v44 = fla((cx.fp as u64).wrapping_add(22016), 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v30, 80);
								break 'b11;
							} else {
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v30, v36, v24);
								v48 = fla((cx.fp as u64).wrapping_add(22016), 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v30, 80);
								break 'b11;
							}
						}
						'b14: {
							cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v30, 80);
							v53 = and_r((lo::<2, 4>(a2)), splat(15u32 as u32));
							v54 = fla((cx.fp as u64).wrapping_add(6976), 80);
							v55 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
							v56 = v55;
							v57 = and_r(v30, v56);
							v58 = bic_r(v30, v56);
							v59 = cgt_r(a3, splat(0u32 as u32));
							v60 = v59;
							v61 = and_r(v57, v60);
							v62 = ld_u64(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 80);
							v67 = lda_u64(add64(v62, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v53)), R([vdupq_n_u32(0); 2]))), v61);
							v70 = and_r(and_r(v59, ne64(v67, splat64(0u64 as u64))), splat(1));
							v71 = any(&v58);
							if v71 {
								v73 = i74e5e1911926a7ca(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v58, v34, a2, a3);
								v75 = bsl_r(v58, and_r(v73, splat(1)), v70);
								v78 = v75;
								break 'b14;
							} else {
								v78 = v70;
								break 'b14;
							}
						}
						v80 = cne_r(v78, R([vdupq_n_u32(0); 2]));
						v81 = bic_r(v30, v80);
						v82 = fla((cx.fp as u64).wrapping_add(6960), 80);
						v83 = ld_u32(((cx.fp as u64).wrapping_add(6960)) as *const u8, iota(0), 80);
						v84 = fla((cx.fp as u64).wrapping_add(6956), 80);
						v85 = ld_u32(((cx.fp as u64).wrapping_add(6956)) as *const u8, iota(0), 80);
						v90 = bsl_w(v30, add64(v25, bsl_w(v81, cat_w(sub_r(v83, v85), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v25);
						v91 = fla((cx.fp as u64).wrapping_add(6964), 80);
						v92 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
						v93 = bsl_r(v30, v92, v24);
						(v23, v24, v25) = (v30, v93, v90);
						continue 'l3;
					} else {
						v21 = v25;
						break 'b4;
					}
				} else {
					v21 = v25;
					break 'b4;
				}
			}
		} else {
			v19 = icb3f951657556f08(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1807b69915a8c63f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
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
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i185960f8fc1070ab(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = if7c19b99cad9af7f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, v9.wrapping_add(((a2 as u64))), a3);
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
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `po_kind`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i189aafe210fd91cd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = ia5376e51a8917a85(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v9, v14);
	v16 = fla((cx.fp as u64).wrapping_add(16128), 80);
	i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v15);
	v18 = fla((cx.fp as u64).wrapping_add(28160), 80);
	cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v0, 80);
	v20 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, v16, v14, splat(4u32 as u32));
	return v20;
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i190c64ec52785511(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = ica0dad9f846120e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i194695410886654d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<4>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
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
			i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v61, v64, true);
			v109 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v94, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v94, 216);
			v112 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v118 = fla((cx.fp as u64).wrapping_add(35840), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v123);
			v125 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v127 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v128 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v127);
			v129 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v94, 64);
			v131 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v133 = lda_u32(add64(v131, splat64(4u64 as u64)), v94);
			v134 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i1a16796d905d1a2f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v128 as u64), v106, v133);
			v136 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v94, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v94, 104);
			v139 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i3dc0299e7b14a593(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v106, v112, splat64(v124 as u64), v125);
			v141 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v94, 360);
			if3fd86c7106770a3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v139, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_is_shape`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i19525a376fc70ac6(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: i64;
	let mut v24: bool;
	let mut v15: u32;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v26: i64;
	let mut v27: i64;
	let mut v28: bool;
	'b3: {
		v2 = k;
		v10 = a0.wrapping_add(224u64);
		v11 = (((v10 as u64)) as *const i64).read_unaligned();
		if ((v11 == (0i64 as i64))) {
			v24 = false;
			break 'b3;
		} else {
			v15 = i10f22890ddac03e1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1);
			if ((((v15 & 65535u32)) != 18u32)) {
				v24 = false;
				break 'b3;
			} else {
				v20 = i4ebf0cc9713ed89c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1, 2u32);
				v21 = (words2(v20)[first(&v2) & 7] as u32);
				v22 = (v21 != 4294967295u32);
				if v22 {
					v26 = i3eedd44f6884a992(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, v21);
					v27 = (((v10 as u64)) as *const i64).read_unaligned();
					v28 = (v26 == v27);
					v24 = v28;
					break 'b3;
				} else {
					v24 = v22;
					break 'b3;
				}
			}
		}
	}
	return v24;
}

/// `kept_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i19b415bbf40e1f11(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: R<2>, a6: u64, a7: R<2>, a8: u64, a9: R<2>, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v69: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v71: u32;
	let mut v81: R<2>;
	let mut v83: u64;
	let mut v84: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v97: u32;
	let mut v117: R<2>;
	let mut v124: R<2>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla((cx.fp as u64).wrapping_add(8192), 368);
	v25 = fla((cx.fp as u64).wrapping_add(19968), 368);
	i20ce2bc97d2523d2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v27 = fla((cx.fp as u64).wrapping_add(63488), 368);
	cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v2, 368);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v2, 368);
	v30 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v24);
	(v32, v33, v34) = (v2, v30, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v35 = any(&v32);
			if v35 {
				v40 = cne_r(v33, splat(4294967295u32 as u32));
				v41 = and_r(v32, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v45 = ib70d983309965724(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v41, a0, v23, v33);
						v46 = v45;
						v47 = and_r(v41, v46);
						v48 = any(&v47);
						if v48 {
							v51 = ib70d983309965724(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, a0, v22, v33);
							v52 = bsl_r(v47, v51, v45);
							v55 = v52;
							break 'b9;
						} else {
							v55 = v45;
							break 'b9;
						}
					}
					'b14: {
						v57 = ceq_r(v55, R([vdupq_n_u32(0); 2]));
						v58 = and_r(v41, v57);
						v59 = bic_r(v41, v58);
						v60 = any(&v59);
						if v60 {
							'b17: {
								if ((a6 != 0u64)) {
									'b22: {
										if v60 {
											if ((0u32 < a3)) {
												v71 = 0u32;
												'l25: loop {
													v72 = add_r(a7, v34);
													v73 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, a0, v22, v33);
													v74 = fla((cx.fp as u64).wrapping_add(39680), 80);
													i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, a0, v73);
													v76 = fla((cx.fp as u64).wrapping_add(51712), 80);
													cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v59, 80);
													v78 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, v74, v33, splat(v71 as u32));
													id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, a6, v72, v71, v78);
													if v60 {
														v97 = v71.wrapping_add(1u32);
														if v60 {
															if ((v97 < a3)) {
																v71 = v97;
																continue 'l25;
															} else {
																break 'b22;
															}
														} else {
															break 'b22;
														}
													} else {
														break 'b22;
													}
												}
											} else {
												break 'b22;
											}
										} else {
											break 'b22;
										}
									}
									v81 = add_r(a7, v34);
									v83 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v84 = mul_r(splat(4u32 as u32), v81);
									{ let i = words2(v84); stj_u32(v59, a5, |j| ((0u64.wrapping_add((v83 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i6afcbfd3bce565af(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v59, a6, v81, a5);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b26: {
								v69 = (a8 != 0u64);
								if v69 {
									v107 = bsl_r(v59, ceq_r(a5, splat(a10 as u32)), splat(if v69 { u32::MAX } else { 0 }));
									v110 = v107;
									break 'b26;
								} else {
									v110 = splat(if v69 { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							'b33: {
								v111 = v110;
								v112 = and_r(v59, v111);
								v113 = any(&v112);
								if v113 {
									v117 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v34)));
									{ let i = words2(v117); stj_u64(v112, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v124 = bsl_r(v59, add_r(v34, splat(1u32 as u32)), v34);
							v65 = v124;
							break 'b14;
						} else {
							v65 = v34;
							break 'b14;
						}
					}
					if v42 {
						v126 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v41, v24);
						v127 = bsl_r(v41, v126, v33);
						(v32, v33, v34) = (v41, v127, v65);
						continue 'l1;
					} else {
						v37 = v65;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `clif_f16_columns`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i19bb890e52f1a2da(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v12: u32;
	v0 = k;
	v12 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v12;
}

/// `po_admitted`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i19f54c63e8425738(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v18: i32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: i64;
	let mut v25: i64;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: u32;
	let mut v41: i64;
	let mut v43: u32;
	let mut v44: i64;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v54: R<2>;
	let mut v60: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v87: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v113: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	'b3: {
		v4 = k;
		v18 = 0i32;
		v20 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v25 = (((a1.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v26 = (v20 == 4294967295u32);
		if v26 {
			v32 = splat(if v26 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v29 = idd6a34ca544da07a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v4, a0, a1, a2);
			v30 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = v30;
			break 'b3;
		}
	}
	'b7: {
		v33 = v32;
		v34 = and_r(v4, v33);
		v35 = bic_r(v4, v34);
		v36 = any(&v35);
		if v36 {
			v38 = if0e8dfacfaf52ecd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, a1, a2);
			v40 = (((v21.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v41 = (v40 as i64);
			v43 = (((v21.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v44 = (v43 as i64);
			v45 = fla((cx.fp as u64).wrapping_add(10240), 368);
			v46 = (cx.fp as u64).wrapping_add(22016);
			ibb008a732c028f64(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, v20, 0u32, v23, 1u32, v25);
			v48 = (cx.fp as u64).wrapping_add(66560);
			core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(10240), iota(0), 368), [(v46 as u64); 8], &v35, 368);
			v51 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, v45);
			(v56, v57, v58, v59) = (v35, v51, v34, splat(if true { u32::MAX } else { 0 }));
			'l6: loop {
				'b12: {
					v60 = any(&v56);
					if v60 {
						v68 = cne_r(v57, splat(4294967295u32 as u32));
						v69 = and_r(v56, v68);
						v70 = any(&v69);
						if v70 {
							'b17: {
								v73 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v69, a0, v20, v57);
								v74 = fla((cx.fp as u64).wrapping_add(42240), 80);
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v69, a0, v73);
								v76 = fla((cx.fp as u64).wrapping_add(54272), 80);
								cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v69, 80);
								v78 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v69, v74, v57, splat(2u32 as u32));
								v80 = ne64(v78, v38);
								v81 = and_r(v69, v80);
								v82 = bic_r(v69, v81);
								v83 = bic_r(v82, v58);
								v84 = any(&v83);
								if v84 {
									'b18: {
										v87 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v20, v57);
										i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v87);
										cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v83, 80);
										v90 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, v74, v57, splat(3u32 as u32));
										v91 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v20, v57);
										i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v91);
										cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v83, 80);
										v94 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, v74, v57, splat(4u32 as u32));
										v95 = eq64(v90, splat64(v41 as u64));
										v96 = eq64(v90, splat64(v44 as u64));
										v97 = v96;
										v98 = and_r(v83, v97);
										v99 = bic_r(v83, v97);
										v100 = any(&v98);
										if v100 {
											v108 = i1e21088ee854f281(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v98, a0, a1, v94, a3);
											v109 = and_r(v108, splat(1));
											v112 = v109;
											break 'b18;
										} else {
											v112 = splat(v18 as u32);
											break 'b18;
										}
									}
									'b23: {
										v113 = any(&v99);
										if v113 {
											v115 = ia4fac4fa1330a0b5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v99, a0, a1, a2, a3, true, v95, v94);
											v117 = bsl_r(v99, and_r(v115, splat(1)), v112);
											v120 = v117;
											break 'b23;
										} else {
											v120 = v112;
											break 'b23;
										}
									}
									v121 = cne_r(v120, R([vdupq_n_u32(0); 2]));
									v122 = ia4fac4fa1330a0b5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v83, a0, a1, a2, a3, false, v95, v94);
									v124 = orr_r(v122, and_r(v96, v121));
									v127 = and_r(ceq_r(v121, R([vdupq_n_u32(0); 2])), v124);
									v128 = and_r(v83, v127);
									v129 = bsl_r(v128, splat(if false { u32::MAX } else { 0 }), v59);
									v130 = orr_r(v58, v128);
									(v103, v104) = (v130, v129);
									break 'b17;
								} else {
									(v103, v104) = (v58, v59);
									break 'b17;
								}
							}
							v105 = bic_r(v69, v103);
							v106 = any(&v105);
							if v106 {
								v132 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v105, v45);
								v133 = bsl_r(v105, v132, v57);
								(v56, v57, v58, v59) = (v105, v133, v103, v104);
								continue 'l6;
							} else {
								(v62, v63) = (v103, v104);
								break 'b12;
							}
						} else {
							(v62, v63) = (v58, v59);
							break 'b12;
						}
					} else {
						(v62, v63) = (v58, v59);
						break 'b12;
					}
				}
				v64 = bic_r(v35, v62);
				v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v63);
				v54 = v65;
				break 'b7;
			}
		} else {
			v54 = splat(if true { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v54;
}

/// `house_adds`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1a116970c7bc87b7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v43: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v99: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v45: R<2>;
	let mut v105: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v78: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v94: R<2>;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v132: bool;
	let mut v90: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v134: R<2>;
	let mut v183: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<4>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v177: R<2>;
	let mut v206: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v173: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v224: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v226: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v249: R<4>;
	let mut v251: R<4>;
	let mut v253: R<2>;
	let mut v256: R<4>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v268: R<2>;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	(v21, v22, v23, v24) = (v3, splat(0u32 as u32), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v25 = any(&v21);
			if v25 {
				v33 = clt_r(v22, a5);
				v34 = and_r(v21, v33);
				v35 = any(&v34);
				if v35 {
					(v40, v41, v42) = (v34, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b16: {
							v43 = any(&v40);
							if v43 {
								v55 = clt_r(v41, splat(4u32 as u32));
								v56 = and_r(v40, v55);
								v57 = any(&v56);
								if v57 {
									'b26: {
										v60 = v42;
										v61 = and_r(v56, v60);
										v62 = any(&v61);
										if v62 {
											v66 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v22));
											v67 = mul_r(splat(8u32 as u32), v41);
											v68 = add_r(v66, v67);
											v71 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v61, v68), 1);
											v72 = v71;
											v75 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v67);
											v78 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v61, v75), 1);
											v81 = bsl_r(v61, eq64(v72, v78), v42);
											v84 = v81;
											break 'b26;
										} else {
											v84 = v42;
											break 'b26;
										}
									}
									v85 = bsl_r(v56, v84, v42);
									v86 = bic_r(v56, v23);
									v87 = any(&v86);
									if v87 {
										v90 = bsl_r(v86, add_r(v41, splat(1u32 as u32)), v41);
										(v40, v41, v42) = (v86, v90, v85);
										continue 'l7;
									} else {
										v45 = v85;
										break 'b16;
									}
								} else {
									v45 = v42;
									break 'b16;
								}
							} else {
								v45 = v42;
								break 'b16;
							}
						}
						v46 = bic_r(v34, v23);
						v47 = v45;
						v48 = and_r(v46, v47);
						v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v24);
						v50 = orr_r(v23, v48);
						v51 = bic_r(v34, v50);
						v52 = any(&v51);
						if v52 {
							v94 = bsl_r(v51, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23, v24) = (v51, v94, v50, v49);
							continue 'l1;
						} else {
							(v27, v28) = (v50, v49);
							break 'b6;
						}
					}
				} else {
					(v27, v28) = (v23, v24);
					break 'b6;
				}
			} else {
				(v27, v28) = (v23, v24);
				break 'b6;
			}
		}
		'b13: {
			v29 = bic_r(v3, v27);
			v30 = any(&v29);
			if v30 {
				(v101, v102, v103, v104) = (v29, splat(0u32 as u32), v27, v28);
				'l12: loop {
					'b25: {
						v105 = any(&v101);
						if v105 {
							v113 = clt_r(v102, a3);
							v114 = and_r(v101, v113);
							v115 = any(&v114);
							if v115 {
								v119 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v120 = mul_r(splat(4u32 as u32), v102);
								v125 = ld_u32((0u64.wrapping_add((v119 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v114, v120), 1);
								v126 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v125.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								(v129, v130, v131) = (v114, splat(0u32 as u32), v126);
								'l27: loop {
									'b38: {
										v132 = any(&v129);
										if v132 {
											v144 = clt_r(v130, splat(4u32 as u32));
											v145 = and_r(v129, v144);
											v146 = any(&v145);
											if v146 {
												'b46: {
													v149 = v131;
													v150 = and_r(v145, v149);
													v151 = any(&v150);
													if v151 {
														v154 = id02abe6c05a9edee(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, a2, v102, v130);
														v156 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
														v158 = add_r(v156, mul_r(splat(8u32 as u32), v130));
														v161 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v150, v158), 1);
														v164 = bsl_r(v150, eq64(v154, v161), v131);
														v167 = v164;
														break 'b46;
													} else {
														v167 = v131;
														break 'b46;
													}
												}
												v168 = bsl_r(v145, v167, v131);
												v169 = bic_r(v145, v103);
												v170 = any(&v169);
												if v170 {
													v173 = bsl_r(v169, add_r(v130, splat(1u32 as u32)), v130);
													(v129, v130, v131) = (v169, v173, v168);
													continue 'l27;
												} else {
													v134 = v168;
													break 'b38;
												}
											} else {
												v134 = v131;
												break 'b38;
											}
										} else {
											v134 = v131;
											break 'b38;
										}
									}
									v135 = bic_r(v114, v103);
									v136 = v134;
									v137 = and_r(v135, v136);
									v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v104);
									v139 = orr_r(v103, v137);
									v140 = bic_r(v114, v139);
									v141 = any(&v140);
									if v141 {
										v177 = bsl_r(v140, add_r(v102, splat(1u32 as u32)), v102);
										(v101, v102, v103, v104) = (v140, v177, v139, v138);
										continue 'l12;
									} else {
										(v107, v108) = (v139, v138);
										break 'b25;
									}
								}
							} else {
								(v107, v108) = (v103, v104);
								break 'b25;
							}
						} else {
							(v107, v108) = (v103, v104);
							break 'b25;
						}
					}
					v109 = bic_r(v29, v107);
					v110 = any(&v109);
					if v110 {
						if ((a4 == 4294967295u32)) {
							v183 = bsl_r(v109, splat(if true { u32::MAX } else { 0 }), v108);
							v99 = v183;
							break 'b13;
						} else {
							if v110 {
								v186 = fla((cx.fp as u64).wrapping_add(6912), 368);
								v188 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v189 = add_r(v188, splat(0u32 as u32));
								v192 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v109, v189), 1);
								v193 = v192;
								v194 = fla((cx.fp as u64).wrapping_add(18688), 368);
								i549a699c894a13f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v109, a0, splat(a4 as u32), 0u32, v193);
								v196 = fla((cx.fp as u64).wrapping_add(61952), 368);
								cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(61952), &v109, 368);
								cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18688), &v109, 368);
								v199 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v109, v186);
								(v202, v203, v204, v205) = (v109, v199, v107, v108);
								'l45: loop {
									'b53: {
										v206 = any(&v202);
										if v206 {
											v214 = cne_r(v203, splat(4294967295u32 as u32));
											v215 = and_r(v202, v214);
											v216 = any(&v215);
											if v216 {
												(v221, v222, v223) = (v215, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
												'l54: loop {
													'b59: {
														v224 = any(&v221);
														if v224 {
															v236 = clt_r(v222, splat(4u32 as u32));
															v237 = and_r(v221, v236);
															v238 = any(&v237);
															if v238 {
																'b64: {
																	v241 = v223;
																	v242 = and_r(v237, v241);
																	v243 = any(&v242);
																	if v243 {
																		v246 = ife0a62c1d4be3cfc(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v242, a0, splat(a4 as u32), v203);
																		v247 = fla((cx.fp as u64).wrapping_add(38144), 80);
																		i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v242, a0, v246);
																		v249 = fla((cx.fp as u64).wrapping_add(50176), 80);
																		cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(50176), &v242, 80);
																		v251 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v242, v247, v203, v222);
																		v253 = add_r(v188, mul_r(splat(8u32 as u32), v222));
																		v256 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v242, v253), 1);
																		v259 = bsl_r(v242, eq64(v251, v256), v223);
																		v262 = v259;
																		break 'b64;
																	} else {
																		v262 = v223;
																		break 'b64;
																	}
																}
																v263 = bsl_r(v237, v262, v223);
																v264 = bic_r(v237, v204);
																v265 = any(&v264);
																if v265 {
																	v268 = bsl_r(v264, add_r(v222, splat(1u32 as u32)), v222);
																	(v221, v222, v223) = (v264, v268, v263);
																	continue 'l54;
																} else {
																	v226 = v263;
																	break 'b59;
																}
															} else {
																v226 = v223;
																break 'b59;
															}
														} else {
															v226 = v223;
															break 'b59;
														}
													}
													v227 = bic_r(v215, v204);
													v228 = v226;
													v229 = and_r(v227, v228);
													v230 = bsl_r(v229, splat(if false { u32::MAX } else { 0 }), v205);
													v231 = orr_r(v204, v229);
													v232 = bic_r(v215, v231);
													v233 = any(&v232);
													if v233 {
														v271 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v232, v186);
														v272 = bsl_r(v232, v271, v203);
														(v202, v203, v204, v205) = (v232, v272, v231, v230);
														continue 'l45;
													} else {
														(v208, v209) = (v231, v230);
														break 'b53;
													}
												}
											} else {
												(v208, v209) = (v204, v205);
												break 'b53;
											}
										} else {
											(v208, v209) = (v204, v205);
											break 'b53;
										}
									}
									v210 = bic_r(v109, v208);
									v211 = bsl_r(v210, splat(if true { u32::MAX } else { 0 }), v209);
									v99 = v211;
									break 'b13;
								}
							} else {
								v99 = v108;
								break 'b13;
							}
						}
					} else {
						v99 = v108;
						break 'b13;
					}
				}
			} else {
				v99 = v28;
				break 'b13;
			}
		}
		return v99;
	}
}

/// `sw_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1a16796d905d1a2f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v9: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v43: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	'b3: {
		v9 = k;
		v28 = fla((cx.fp as u64).wrapping_add(7424), 104);
		{ let i = words2(iota(0)); stj_u64(v9, a0, |j| (((cx.fp as u64).wrapping_add(7424)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(10752), 216);
		v31 = fla((cx.fp as u64).wrapping_add(17664), 216);
		v32 = (l64(a1)[first(&v9) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v9, v34);
		v36 = any(&v35);
		if v36 {
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v9, a1);
			v39 = fla((cx.fp as u64).wrapping_add(45568), 216);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(45568), &v9, 216);
			break 'b3;
		} else {
			i946a3d3226d15dc3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v9, v32);
			v43 = (cx.fp as u64).wrapping_add(45568);
			cpy(at((cx.fp as u64).wrapping_add(17664), iota(0), 216), [(v43 as u64); 8], &v9, 216);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(17664), &v9, 216);
	v48 = lda_u32(add64(a1, splat64(212u64 as u64)), v9);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(10752)) as *const u8, iota(0), 216);
	v50 = fla((cx.fp as u64).wrapping_add(10760), 216);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(10760)) as *const u8, iota(0), 216);
	v53 = mul_r(add_r(v49, v51), a2);
	v54 = (!63u32);
	v56 = ((383u32 & v54)).wrapping_add(4194304u32);
	v59 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v48, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v60 = fla((cx.fp as u64).wrapping_add(7432), 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64).wrapping_add(7432)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v65 = and_r(add_r(add_r(splat(v56 as u32), mul_r(splat(8u32 as u32), v48)), splat(63u32 as u32)), splat(v54 as u32));
	v66 = fla((cx.fp as u64).wrapping_add(7436), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v65, |j| (((cx.fp as u64).wrapping_add(7436)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = and_r(add_r(add_r(v65, mul_r(splat(8u32 as u32), add_r(v59, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v73 = fla((cx.fp as u64).wrapping_add(7440), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v72, |j| (((cx.fp as u64).wrapping_add(7440)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = and_r(add_r(add_r(v72, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v54 as u32));
	v82 = fla((cx.fp as u64).wrapping_add(7444), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v81, |j| (((cx.fp as u64).wrapping_add(7444)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v87 = and_r(add_r(add_r(v81, mul_r(splat(8u32 as u32), v53)), splat(63u32 as u32)), splat(v54 as u32));
	v88 = fla((cx.fp as u64).wrapping_add(7448), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v87, |j| (((cx.fp as u64).wrapping_add(7448)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v90 = mul_r(splat(4u32 as u32), v53);
	v93 = and_r(add_r(add_r(v87, v90), splat(63u32 as u32)), splat(v54 as u32));
	v94 = fla((cx.fp as u64).wrapping_add(7452), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v93, |j| (((cx.fp as u64).wrapping_add(7452)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v98 = and_r(add_r(add_r(v93, v90), splat(63u32 as u32)), splat(v54 as u32));
	v99 = fla((cx.fp as u64).wrapping_add(7488), 104);
	{ let i = words2(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64).wrapping_add(7488)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v101 = fla((cx.fp as u64).wrapping_add(7492), 104);
	v102 = add64(a1, splat64(184u64 as u64));
	v103 = lda_u64(v102, v9);
	v105 = lda_u32(add64(v103, splat64(0u64 as u64)), v9);
	{ let i = words2(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64).wrapping_add(7492)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla((cx.fp as u64).wrapping_add(7496), 104);
	v108 = lda_u64(v102, v9);
	v110 = lda_u32(add64(v108, splat64(12u64 as u64)), v9);
	{ let i = words2(iota(0)); stj_u32(v9, v110, |j| (((cx.fp as u64).wrapping_add(7496)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v112 = fla((cx.fp as u64).wrapping_add(7500), 104);
	v113 = fla((cx.fp as u64).wrapping_add(10764), 216);
	v114 = ld_u32(((cx.fp as u64).wrapping_add(10764)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v114, |j| (((cx.fp as u64).wrapping_add(7500)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v116 = fla((cx.fp as u64).wrapping_add(7504), 104);
	v117 = ld_u32(((cx.fp as u64).wrapping_add(10760)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v117, |j| (((cx.fp as u64).wrapping_add(7504)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v119 = fla((cx.fp as u64).wrapping_add(7508), 104);
	v120 = ld_u32(((cx.fp as u64).wrapping_add(10752)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v120, |j| (((cx.fp as u64).wrapping_add(7508)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v122 = fla((cx.fp as u64).wrapping_add(7512), 104);
	v123 = add_r(a2, splat(128u32 as u32));
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v123, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7512)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v127 = fla((cx.fp as u64).wrapping_add(7516), 104);
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7516)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v130 = fla((cx.fp as u64).wrapping_add(7520), 104);
	v131 = ld_u32(((cx.fp as u64).wrapping_add(7496)) as *const u8, iota(0), 104);
	v133 = ceq_r(v131, splat(2u32 as u32));
	v134 = bic_r(v9, v133);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v134, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64).wrapping_add(7520)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v140 = fla((cx.fp as u64).wrapping_add(7524), 104);
	v141 = ld_u32(((cx.fp as u64).wrapping_add(7496)) as *const u8, iota(0), 104);
	v143 = ceq_r(v141, splat(0u32 as u32));
	v144 = bic_r(v9, v143);
	v145 = ld_u32(((cx.fp as u64).wrapping_add(7492)) as *const u8, iota(0), 104);
	v146 = ld_u32(((cx.fp as u64).wrapping_add(7504)) as *const u8, iota(0), 104);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v144, add_r(v145, mul_r(splat(2u32 as u32), v146)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7524)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v151 = ld_u32(((cx.fp as u64).wrapping_add(7496)) as *const u8, iota(0), 104);
	v153 = ceq_r(v151, splat(2u32 as u32));
	v154 = and_r(v9, v153);
	v155 = bic_r(v9, v153);
	v156 = ld_u32(((cx.fp as u64).wrapping_add(7492)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(2u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64).wrapping_add(7520)) as *const u8, iota(0), 104);
	v159 = mul_r(v157, v158);
	v160 = ld_u32(((cx.fp as u64).wrapping_add(7492)) as *const u8, iota(0), 104);
	v161 = mul_r(splat(4u32 as u32), v160);
	v162 = ld_u32(((cx.fp as u64).wrapping_add(7500)) as *const u8, iota(0), 104);
	v165 = bsl_r(v155, add_r(v161, mul_r(splat(6u32 as u32), v162)), v159);
	v166 = fla((cx.fp as u64).wrapping_add(7460), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v98, |j| (((cx.fp as u64).wrapping_add(7460)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v168 = ld_u32(((cx.fp as u64).wrapping_add(7524)) as *const u8, iota(0), 104);
	v169 = mul_r(splat(384u32 as u32), v168);
	v170 = ld_u32(((cx.fp as u64).wrapping_add(7512)) as *const u8, iota(0), 104);
	v174 = and_r(add_r(add_r(v98, mul_r(v169, v170)), splat(63u32 as u32)), splat(v54 as u32));
	v175 = fla((cx.fp as u64).wrapping_add(7464), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v174, |j| (((cx.fp as u64).wrapping_add(7464)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v177 = ld_u32(((cx.fp as u64).wrapping_add(7524)) as *const u8, iota(0), 104);
	v178 = mul_r(splat(768u32 as u32), v177);
	v179 = ld_u32(((cx.fp as u64).wrapping_add(7520)) as *const u8, iota(0), 104);
	v183 = and_r(add_r(add_r(v174, mul_r(v178, v179)), splat(63u32 as u32)), splat(v54 as u32));
	v184 = fla((cx.fp as u64).wrapping_add(7468), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v183, |j| (((cx.fp as u64).wrapping_add(7468)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v186 = ld_u32(((cx.fp as u64).wrapping_add(7500)) as *const u8, iota(0), 104);
	v187 = mul_r(splat(128u32 as u32), v186);
	v188 = ld_u32(((cx.fp as u64).wrapping_add(7516)) as *const u8, iota(0), 104);
	v192 = and_r(add_r(add_r(v183, mul_r(v187, v188)), splat(63u32 as u32)), splat(v54 as u32));
	v193 = fla((cx.fp as u64).wrapping_add(7472), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v192, |j| (((cx.fp as u64).wrapping_add(7472)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v195 = ld_u32(((cx.fp as u64).wrapping_add(7500)) as *const u8, iota(0), 104);
	v199 = and_r(add_r(add_r(v192, mul_r(splat(256u32 as u32), v195)), splat(63u32 as u32)), splat(v54 as u32));
	v200 = fla((cx.fp as u64).wrapping_add(7476), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v199, |j| (((cx.fp as u64).wrapping_add(7476)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v202 = ld_u32(((cx.fp as u64).wrapping_add(7504)) as *const u8, iota(0), 104);
	v203 = mul_r(splat(4u32 as u32), v202);
	v208 = and_r(add_r(add_r(v199, mul_r(v203, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v209 = fla((cx.fp as u64).wrapping_add(7480), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v208, |j| (((cx.fp as u64).wrapping_add(7480)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v211 = ld_u32(((cx.fp as u64).wrapping_add(7504)) as *const u8, iota(0), 104);
	v216 = and_r(add_r(add_r(v208, mul_r(mul_r(splat(8u32 as u32), v211), a2)), splat(63u32 as u32)), splat(v54 as u32));
	v217 = fla((cx.fp as u64).wrapping_add(7484), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v216, |j| (((cx.fp as u64).wrapping_add(7484)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v219 = add_r(v216, splat(64u32 as u32));
	v223 = and_r(add_r(add_r(v219, mul_r(splat(32u32 as u32), v165)), splat(63u32 as u32)), splat(v54 as u32));
	v224 = fla((cx.fp as u64).wrapping_add(7456), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v223, |j| (((cx.fp as u64).wrapping_add(7456)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v226 = fla((cx.fp as u64).wrapping_add(26112), 104);
	cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(7424), &v9, 104);
	return ;
}

/// `ix_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1ad0cad496676f66(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v92: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v11 = mul_r(a4, splat(16u32 as u32));
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v11); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v11);
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v20 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), v11);
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, v11), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), a4);
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, a4), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v81 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 2]))), v71);
											v82 = ifdb1d1b1165030a3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v92 = bsl_r(v39, add_r(v31, a4), v31);
						(v30, v31, v32) = (v39, v92, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `wv_xbound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1b2384ebb0946eeb(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v74: bool;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v168: R<4>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v266: u64;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v274: R<4>;
	let mut v278: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: u64;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v198: R<4>;
	let mut v202: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v331: R<4>;
	let mut v332: u64;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v340: R<4>;
	let mut v344: R<4>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v357: bool;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v369: u64;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v359: R<2>;
	let mut v377: R<4>;
	let mut v381: R<4>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v24 = (l64(a0)[first(&v1) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(184u64 as u64));
			v31 = lda_u64(v30, v1);
			v32 = add64(a0, splat64(176u64 as u64));
			v33 = lda_u64(v32, v1);
			v37 = lda_u32(add64(v33, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v38 = i2222030952adbdad(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v31, v37);
			v39 = lda_u64(v32, v1);
			v41 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
			v43 = lda_u32(add64(v39, v41), v1);
			v45 = and_r(R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v47 = ceq_r(v38, splat(4294967295u32 as u32));
			v48 = and_r(v1, v47);
			v49 = bic_r(v1, v48);
			v50 = any(&v49);
			if v50 {
				'b10: {
					v57 = ceq_r(v45, splat(2u32 as u32));
					v58 = and_r(v49, v57);
					v59 = bic_r(v49, v57);
					v60 = any(&v58);
					if v60 {
						'b11: {
							v63 = lda_u64(v30, v58);
							v64 = add64(a0, splat64(208u64 as u64));
							v65 = ib9a7520307c2cc58(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v58, v63, v64, v38);
							v67 = cne_r(v65, splat(4294967295u32 as u32));
							v68 = and_r(v58, v67);
							v69 = any(&v68);
							if v69 {
								v76 = fla((cx.fp as u64).wrapping_add(35840), 56);
								cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v64), &v68, 56);
								v78 = fla((cx.fp as u64).wrapping_add(35848), 56);
								v79 = ld_u64(((cx.fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
								v84 = lda_u32(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v65)), R([vdupq_n_u32(0); 2]))), v68);
								v85 = i93f0d5fede1df078(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v68, v64, v65);
								v87 = clt_r(v84, v85);
								v88 = bic_r(v68, v87);
								v91 = bsl_r(v68, bsl_r(v88, splat(0u32 as u32), sub_r(v85, v84)), splat(0u32 as u32));
								v92 = orr_r(v48, v68);
								(v95, v96) = (v92, v91);
								break 'b11;
							} else {
								(v95, v96) = (v48, splat(0u32 as u32));
								break 'b11;
							}
						}
						v97 = bic_r(v58, v95);
						v98 = any(&v97);
						if v98 {
							v100 = fla((cx.fp as u64).wrapping_add(35840), 56);
							cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v64), &v97, 56);
							v102 = fla((cx.fp as u64).wrapping_add(35880), 56);
							v103 = ld_u32(((cx.fp as u64).wrapping_add(35880)) as *const u8, iota(0), 56);
							v104 = cle_r(v103, splat(1u32 as u32));
							v105 = v104;
							v106 = bic_r(v97, v105);
							v107 = fla((cx.fp as u64).wrapping_add(35884), 56);
							v108 = ld_u32(((cx.fp as u64).wrapping_add(35884)) as *const u8, iota(0), 56);
							v112 = ceq_r(orr_r(v104, ceq_r(v108, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
							v113 = and_r(v97, v112);
							v114 = bsl_r(v113, splat(0u32 as u32), v96);
							v115 = orr_r(v95, v113);
							(v72, v73) = (v114, v115);
							break 'b10;
						} else {
							(v72, v73) = (v96, v95);
							break 'b10;
						}
					} else {
						(v72, v73) = (splat(0u32 as u32), v48);
						break 'b10;
					}
				}
				'b18: {
					v74 = any(&v59);
					if v74 {
						'b19: {
							v118 = add64(a0, splat64(192u64 as u64));
							v119 = lda_u64(v118, v59);
							v120 = lda_u64(v118, v59);
							v122 = lda_u32(add64(a0, splat64(200u64 as u64)), v59);
							v124 = lda_u32(add64(v120, splat64(324u64 as u64)), v59);
							v131 = lda_u32(add64(v119, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v59);
							v133 = id7732db905363372(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, a0, v38, v45, v131);
							v134 = lda_u64(v30, v59);
							v136 = i25179db753a6860f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, v134, add64(a0, splat64(208u64 as u64)), v38);
							v138 = cne_r(v136, splat(4294967295u32 as u32));
							v139 = and_r(v59, v138);
							v140 = bic_r(v59, v138);
							v141 = any(&v139);
							if v141 {
								v149 = i62f831336d20cb50(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, a0, a1, v136);
								v152 = v149;
								break 'b19;
							} else {
								v152 = splat(v12 as u32);
								break 'b19;
							}
						}
						v153 = bsl_r(v140, splat(0u32 as u32), v152);
						v155 = ceq_r(v133, splat(4294967295u32 as u32));
						v156 = and_r(v59, v155);
						v157 = bsl_r(v156, v153, v72);
						v158 = orr_r(v73, v156);
						v159 = bic_r(v59, v158);
						v160 = any(&v159);
						if v160 {
							'b31: {
								v162 = ceq_r(v45, splat(4u32 as u32));
								v163 = v162;
								v164 = and_r(v159, v163);
								v165 = any(&v164);
								if v165 {
									v168 = lda_u64(v30, v164);
									v175 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v38), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v164);
									v177 = bsl_r(v164, ceq_r(v175, splat(4294967295u32 as u32)), v162);
									v180 = v177;
									break 'b31;
								} else {
									v180 = v162;
									break 'b31;
								}
							}
							v181 = v180;
							v182 = and_r(v159, v181);
							v183 = bsl_r(v182, splat(0u32 as u32), v157);
							v184 = orr_r(v158, v182);
							v185 = bic_r(v159, v184);
							v186 = any(&v185);
							if v186 {
								'b44: {
									v188 = fla((cx.fp as u64).wrapping_add(10752), 368);
									v189 = fla((cx.fp as u64).wrapping_add(22528), 368);
									v190 = (l64(a0)[first(&v185) & 7] as u64);
									v192 = eq64(a0, splat64(v190 as u64));
									v193 = bic_r(v185, v192);
									v194 = any(&v193);
									if v194 {
										ie79b6e6a68712d65(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, a1, v38, v133);
										v198 = fla((cx.fp as u64).wrapping_add(70656), 368);
										cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v185, 368);
										break 'b44;
									} else {
										i787244a58974328d(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v190, a1, v38, v133);
										v202 = fla((cx.fp as u64).wrapping_add(70656), 368);
										cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v185, 368);
										break 'b44;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22528), &v185, 368);
								ibab0f16d70d2ac32(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, v188, v38, v136);
								v207 = i14319add810f5e52(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v188);
								v209 = bsl_r(v185, add_r(v207, v153), v183);
								v210 = orr_r(v184, v185);
								(v144, v145) = (v210, v209);
								break 'b18;
							} else {
								(v144, v145) = (v184, v183);
								break 'b18;
							}
						} else {
							(v144, v145) = (v158, v157);
							break 'b18;
						}
					} else {
						(v144, v145) = (v73, v72);
						break 'b18;
					}
				}
				v146 = bic_r(v49, v144);
				v147 = any(&v146);
				if v147 {
					'b30: {
						v212 = lda_u64(v30, v146);
						v213 = mul_r(splat(8u32 as u32), v38);
						v219 = lda_u32(add64(v212, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v146);
						v220 = lda_u64(v30, v146);
						v226 = lda_u32(add64(v220, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v146);
						v227 = iee2ad1c9896da55b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0, v219);
						v228 = lda_u64(v32, v146);
						v230 = lda_u32(add64(v228, v41), v146);
						v234 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v230.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v235 = bic_r(v146, v234);
						v236 = bsl_r(v235, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
						v237 = i73287bf9b43655ef(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0);
						v238 = add64(a0, splat64(208u64 as u64));
						v239 = ic34800eff2ab82ea(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, v236, v237);
						v241 = ic34800eff2ab82ea(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, sub_r(R([vdupq_n_u32(0); 2]), v236), v237);
						v243 = ceq_r(v226, splat(4294967295u32 as u32));
						v244 = and_r(v146, v243);
						v245 = any(&v244);
						if v245 {
							v248 = ceq_r(v219, splat(4294967295u32 as u32));
							v251 = orr_r(v248, ceq_r(v241, R([vdupq_n_u32(0); 2])));
							v252 = and_r(v244, v251);
							v253 = bsl_r(v252, splat(0u32 as u32), v145);
							v254 = orr_r(v144, v252);
							v255 = bic_r(v244, v254);
							v256 = any(&v255);
							if v256 {
								'b38: {
									v264 = fla((cx.fp as u64).wrapping_add(11776), 368);
									v265 = fla((cx.fp as u64).wrapping_add(23552), 368);
									v266 = (l64(a0)[first(&v255) & 7] as u64);
									v268 = eq64(a0, splat64(v266 as u64));
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, a0, v219);
										v274 = fla((cx.fp as u64).wrapping_add(53760), 368);
										cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v255, 368);
										break 'b38;
									} else {
										i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v266, v219);
										v278 = fla((cx.fp as u64).wrapping_add(53760), 368);
										cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v255, 368);
										break 'b38;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v255, 368);
								v282 = i14319add810f5e52(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v264);
								v283 = bsl_r(v255, v282, v253);
								v284 = orr_r(v254, v255);
								(v259, v260) = (v284, v283);
								break 'b30;
							} else {
								(v259, v260) = (v254, v253);
								break 'b30;
							}
						} else {
							(v259, v260) = (v144, v145);
							break 'b30;
						}
					}
					v261 = bic_r(v146, v259);
					v262 = any(&v261);
					if v262 {
						'b43: {
							v286 = v239;
							v287 = and_r(v261, v286);
							v288 = bic_r(v261, v286);
							v289 = any(&v287);
							if v289 {
								v292 = iee2ad1c9896da55b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v287, a0, v226);
								v293 = sub_r(v292, v227);
								v296 = v293;
								break 'b43;
							} else {
								v296 = splat(v12 as u32);
								break 'b43;
							}
						}
						v297 = bsl_r(v288, splat(0u32 as u32), v296);
						v298 = ceq_r(v219, splat(4294967295u32 as u32));
						v301 = orr_r(v298, ceq_r(v241, R([vdupq_n_u32(0); 2])));
						v302 = and_r(v261, v301);
						v303 = bsl_r(v302, v297, v260);
						v304 = orr_r(v259, v302);
						v305 = bic_r(v261, v304);
						v306 = any(&v305);
						if v306 {
							(v310, v311) = (v305, v226);
							'l47: loop {
								'b52: {
									v312 = any(&v310);
									if v312 {
										v323 = cne_r(v311, splat(4294967295u32 as u32));
										v326 = and_r(v323, cne_r(v311, v219));
										v327 = and_r(v310, v326);
										v328 = any(&v327);
										if v328 {
											'b57: {
												v331 = fla((cx.fp as u64).wrapping_add(12288), 80);
												v332 = (l64(a0)[first(&v327) & 7] as u64);
												v334 = eq64(a0, splat64(v332 as u64));
												v335 = bic_r(v327, v334);
												v336 = any(&v335);
												if v336 {
													idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, a0, v311);
													v340 = fla((cx.fp as u64).wrapping_add(44544), 80);
													cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v327, 80);
													break 'b57;
												} else {
													i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, v332, v311);
													v344 = fla((cx.fp as u64).wrapping_add(44544), 80);
													cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v327, 80);
													break 'b57;
												}
											}
											v348 = ld_u32(((cx.fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
											v349 = bsl_r(v327, v348, v311);
											v350 = bic_r(v327, v304);
											(v310, v311) = (v350, v349);
											continue 'l47;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								}
								v315 = cne_r(v311, v219);
								v316 = and_r(v305, v315);
								v318 = bsl_r(v316, add_r(v297, v227), v303);
								v319 = orr_r(v304, v316);
								v320 = bic_r(v305, v319);
								v321 = any(&v320);
								if v321 {
									(v354, v355, v356) = (v320, v226, v297);
									'l58: loop {
										'b63: {
											v357 = any(&v354);
											if v357 {
												v362 = cne_r(v355, v219);
												v363 = and_r(v354, v362);
												v364 = any(&v363);
												if v364 {
													'b66: {
														v367 = fla((cx.fp as u64).wrapping_add(12288), 80);
														v368 = fla((cx.fp as u64).wrapping_add(14848), 80);
														v369 = (l64(a0)[first(&v363) & 7] as u64);
														v371 = eq64(a0, splat64(v369 as u64));
														v372 = bic_r(v363, v371);
														v373 = any(&v372);
														if v373 {
															idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, a0, v355);
															v377 = fla((cx.fp as u64).wrapping_add(44544), 80);
															cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v363, 80);
															break 'b66;
														} else {
															i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, v369, v355);
															v381 = fla((cx.fp as u64).wrapping_add(44544), 80);
															cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v363, 80);
															break 'b66;
														}
													}
													cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(14848), &v363, 80);
													v385 = ib5c2441d277f905c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, v367);
													v387 = bsl_r(v363, add_r(v356, v385), v356);
													v388 = fla((cx.fp as u64).wrapping_add(12340), 80);
													v389 = ld_u32(((cx.fp as u64).wrapping_add(12340)) as *const u8, iota(0), 80);
													v390 = bsl_r(v363, v389, v355);
													v391 = bic_r(v363, v319);
													(v354, v355, v356) = (v391, v390, v387);
													continue 'l58;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										v359 = bsl_r(v320, v356, v318);
										v54 = v359;
										break 'b5;
									}
								} else {
									v54 = v318;
									break 'b5;
								}
							}
						} else {
							v54 = v303;
							break 'b5;
						}
					} else {
						v54 = v260;
						break 'b5;
					}
				} else {
					v54 = v145;
					break 'b5;
				}
			} else {
				v54 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v52 = i646219c16cad61e4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `consolidate_sketch_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1b2e343d921b55ae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v3 = k;
		v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, true);
		v12 = fla((cx.fp as u64).wrapping_add(46080), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(46080), &v3, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
		v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v17);
		v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
		ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v18, v20);
		v23 = fla((cx.fp as u64).wrapping_add(29184), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(29184), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v26);
		v28 = fla((cx.fp as u64).wrapping_add(26112), 64);
		cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(21248), &v3, 64);
		v30 = ld_u64(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 64);
		v32 = lda_u32(add64(v30, splat64(8u64 as u64)), v3);
		v34 = cne_r(v32, splat(0u32 as u32));
		v35 = bic_r(v3, v34);
		v36 = any(&v35);
		if v36 {
			v38 = fla((cx.fp as u64).wrapping_add(26112), 216);
			cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(7424), &v35, 216);
			v40 = fla((cx.fp as u64).wrapping_add(26296), 216);
			v41 = ld_u64(((cx.fp as u64).wrapping_add(26296)) as *const u8, iota(0), 216);
			v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v35);
			v44 = bsl_r(v35, v43, splat(0u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v47;
}


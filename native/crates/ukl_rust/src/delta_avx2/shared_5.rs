//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b47908fade8ae2b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(52736);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v112 = (cx.fp as u64).wrapping_add(19968);
			v113 = (cx.fp as u64).wrapping_add(26624);
			i798404389f09bf9b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v100, v53, v70);
			v115 = (cx.fp as u64).wrapping_add(50176);
			core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 208);
			core::ptr::copy((v113 as u64) as *const u8, (v112 as u64) as *mut u8, 208);
			v119 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v100, v53, v119);
			v122 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v81));
			v125 = ld_u32((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v100, v122), 1);
			v126 = add_r(v122, splat(4u32 as u32));
			v129 = ld_u32((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v100, v126), 1);
			v131 = (((v120.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			(v134, v135, v136) = (v100, splat(0u32 as u32), v99);
			'l11: loop {
				v137 = any(&v134);
				if v137 {
					v140 = clt_r(v135, v129);
					v141 = and_r(v134, v140);
					v142 = any(&v141);
					if v142 {
						'b18: {
							v147 = add_r(splat(v131 as u32), mul_r(splat(4u32 as u32), add_r(v125, v135)));
							v150 = ld_u32((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v141, v147), 1);
							v151 = (words1(v135)[first(&v141) & 7] as u32);
							v152 = i3ebd1b89e3250191(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v141, splat64(v112 as u64), splat64(v120 as u64), v81, v151, v150);
							v154 = cne_r(v152, splat(0u32 as u32));
							v155 = and_r(v141, v154);
							v156 = any(&v155);
							if v156 {
								v159 = add_r(v122, splat(12u32 as u32));
								{ let i = words1(v159); stj_u32(v155, v152, |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v163 = orr_r(v136, v155);
								v166 = v163;
								break 'b18;
							} else {
								v166 = v136;
								break 'b18;
							}
						}
						v167 = bic_r(v141, v166);
						v168 = any(&v167);
						if v168 {
							v171 = bsl_r(v167, add_r(v135, splat(1u32 as u32)), v135);
							(v134, v135, v136) = (v167, v171, v166);
							continue 'l11;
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

/// `atoms_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b48c3cd6c4f2574(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v2);
			v16 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v17 = add_r(v16, splat(64u32 as u32));
			v20 = and_r(v17, splat(((!7u32)) as u32));
			v21 = lda_u64(a0, v2);
			v24 = lda_u32(add64(v21, cat_w(v17, R([vdupq_n_u32(0); 1]))), v2);
			v27 = add_r(v20, mul_r(v24, splat((8i64 as i32) as u32)));
			v32 = lda_u32(add64(v14, cat_w(add_r(v27, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v36 = v32;
			break 'b3;
		} else {
			v34 = iefec81c5030ed38a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b4a47aec4d47f54(cx: Cx) {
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
	i58e8a59ecc397b93(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_args`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b4b774719653630(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v48: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: i64;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	'b4: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v17 = (l64(a0)[first(&v0) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = (l64(a1)[first(&v0) & 7] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v0, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a5)[first(&v0) & 7] as u64);
		v28 = eq64(a5, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = add64(a0, splat64(8u64 as u64));
			v34 = lda_u64(v33, v0);
			v35 = add64(a0, splat64(32u64 as u64));
			v36 = lda_u64(v33, v0);
			v37 = i3ec4ff4da605ce8f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v34, v35, v36, a4);
			(v43, v44, v45, v46, v47) = (v0, v37, v7, splat((0i64 as i32) as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v48 = any(&v43);
					if v48 {
						v56 = cne_r(v44, splat(4294967295u32 as u32));
						v57 = and_r(v43, v56);
						v58 = any(&v57);
						if v58 {
							'b12: {
								v61 = i5eefe1268527d1d8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v57, a0, v44);
								v63 = ceq_r(v61, R([vdupq_n_u32(0); 1]));
								v64 = and_r(v57, v63);
								v65 = bic_r(v57, v64);
								v66 = bic_r(v65, v45);
								v67 = any(&v66);
								if v67 {
									v71 = lda_u64(add64(a0, splat64(168u64 as u64)), v66);
									v72 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v73 = sx64(a3);
									v74 = ((-1i64 as i32) as i64);
									v76 = bsl_r(v66, add_r(v46, splat((1i64 as i32) as u32)), v46);
									v77 = sx64(v46);
									i4d2143a46b97d1e5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a1, 2u32, v71, v72, v73, v74, v77, cat_w(v44, R([vdupq_n_u32(0); 1])));
									v80 = i9feb4b01e408738a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a0, a1, v44, a5);
									v82 = cne_r(v80, splat(4294967295u32 as u32));
									v83 = and_r(v66, v82);
									v84 = bsl_r(v83, v80, v47);
									v85 = orr_r(v45, v83);
									(v88, v89, v90) = (v85, v76, v84);
									break 'b12;
								} else {
									(v88, v89, v90) = (v45, v46, v47);
									break 'b12;
								}
							}
							v91 = bic_r(v57, v88);
							v92 = any(&v91);
							if v92 {
								v94 = i329adc3f9a760a2a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v91, a0, a4, v44);
								v95 = bsl_r(v91, v94, v44);
								(v43, v44, v45, v46, v47) = (v91, v95, v88, v89, v90);
								continue 'l3;
							} else {
								(v50, v51) = (v88, v90);
								break 'b9;
							}
						} else {
							(v50, v51) = (v45, v47);
							break 'b9;
						}
					} else {
						(v50, v51) = (v45, v47);
						break 'b9;
					}
				}
				v52 = bic_r(v0, v50);
				v53 = bsl_r(v52, splat(4294967295u32 as u32), v51);
				v41 = v53;
				break 'b4;
			}
		} else {
			v39 = i9f9b6532c8ab2133(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v17, v21, a2, a3, a4, v26);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b61c03d86004227(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b6ca8ca6c03f402(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v54: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v75: R<1>;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ld_u32(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
		v27 = orr_r(v18, cne_r(v24, splat(a3 as u32)));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			(v36, v37, v38, v39, v40) = (v29, splat(0u32 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v28);
			'l3: loop {
				'b9: {
					v41 = any(&v36);
					if v41 {
						v49 = clt_r(v37, splat(a3 as u32));
						v50 = and_r(v36, v49);
						v51 = any(&v50);
						if v51 {
							v54 = add64(v16, splat64(8u64 as u64));
							v58 = lda_u16(add64(v54, cat_w(mul_r(splat(2u32 as u32), v37), R([vdupq_n_u32(0); 1]))), v50);
							v60 = bsl_r(v50, v58, v38);
							v64 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v50, v37), 4);
							v66 = cne_r(v60, v64);
							v67 = and_r(v50, v66);
							v68 = bsl_r(v67, splat(if false { u32::MAX } else { 0 }), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v50, v69);
							v71 = any(&v70);
							if v71 {
								v75 = bsl_r(v70, add_r(v37, splat(1u32 as u32)), v37);
								(v36, v37, v38, v39, v40) = (v70, v75, v60, v68, v69);
								continue 'l3;
							} else {
								(v43, v44) = (v69, v68);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v29, v43);
				v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v44);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v34;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bc2f4c1a9b54129(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = i97146dbc3a816d5f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, a4);
			v31 = add_r(v30, splat(12u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v31), 1);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v16);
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
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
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

/// `cand_id`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c36a5d3af3fa2b8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
			v23 = v22;
			v24 = and_r(v0, v23);
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = add64(a1, splat64(12u64 as u64));
				v33 = lda_u32(v32, v25);
				v34 = add64(a1, splat64(8u64 as u64));
				v35 = lda_u32(v34, v25);
				v38 = clt_r(a2, sub_r(v33, v35));
				v39 = and_r(v25, v38);
				v40 = lda_u32(v34, v39);
				v42 = bsl_r(v39, add_r(v40, a2), a2);
				v43 = orr_r(v24, v39);
				v44 = bic_r(v25, v43);
				v45 = any(&v44);
				if v45 {
					v48 = lda_u32(v32, v44);
					v49 = lda_u32(v34, v44);
					v51 = sub_r(a2, sub_r(v48, v49));
					v53 = lda_u32(add64(a1, splat64(4u64 as u64)), v44);
					(v56, v57, v58, v59, v60, v61) = (v44, v53, v51, splat(v5 as u32), v42, v43);
					'l8: loop {
						'b13: {
							v62 = any(&v56);
							if v62 {
								v67 = lda_u32(a1, v56);
								v68 = cne_r(v57, v67);
								v71 = and_r(v68, cne_r(v57, splat(4294967295u32 as u32)));
								v72 = and_r(v56, v71);
								v73 = any(&v72);
								if v73 {
									'b16: {
										v76 = fla((cx.fp as u64).wrapping_add(6912), 80);
										v77 = fla((cx.fp as u64).wrapping_add(9472), 80);
										v78 = (l64(a0)[first(&v72) & 7] as u64);
										v80 = eq64(a0, splat64(v78 as u64));
										v81 = bic_r(v72, v80);
										v82 = any(&v81);
										if v82 {
											i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v72, a0, v57);
											v86 = fla((cx.fp as u64).wrapping_add(22016), 80);
											cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v72, 80);
											break 'b16;
										} else {
											i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v72, v78, v57);
											v90 = fla((cx.fp as u64).wrapping_add(22016), 80);
											cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v72, 80);
											break 'b16;
										}
									}
									'b19: {
										cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v72, 80);
										v94 = i48ef3712f3341d1e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v72, v76);
										v96 = clt_r(v58, v94);
										v97 = and_r(v72, v96);
										v98 = any(&v97);
										if v98 {
											v100 = i6e1fcb6336bf81d8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v97, a0, v76, v58);
											v101 = lda_u32(v34, v97);
											v103 = clt_r(v100, v101);
											v104 = and_r(v97, v103);
											v105 = bic_r(v97, v103);
											v107 = bsl_r(v105, splat(4294967295u32 as u32), bsl_r(v104, v100, v59));
											v108 = bsl_r(v97, v107, v60);
											v109 = orr_r(v61, v97);
											(v112, v113, v114) = (v109, v107, v108);
											break 'b19;
										} else {
											(v112, v113, v114) = (v61, v59, v60);
											break 'b19;
										}
									}
									v115 = bic_r(v72, v112);
									v117 = bsl_r(v115, sub_r(v58, v94), v58);
									v118 = fla((cx.fp as u64).wrapping_add(6964), 80);
									v119 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
									v120 = bsl_r(v115, v119, v57);
									(v56, v57, v58, v59, v60, v61) = (v115, v120, v117, v113, v114, v112);
									continue 'l8;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						v64 = bic_r(v44, v61);
						v65 = bsl_r(v64, splat(4294967295u32 as u32), v60);
						v30 = v65;
						break 'b5;
					}
				} else {
					v30 = v42;
					break 'b5;
				}
			} else {
				v30 = a2;
				break 'b5;
			}
		} else {
			v28 = i22d0359e3240c42c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `sk_atomic_register`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c65ac2b37d720bb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	v0 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = a0.wrapping_add(80u64);
	v12 = and_r(a1, splat(((!3u32)) as u32));
	v14 = add64(splat64(v10 as u64), cat_w(v12, R([vdupq_n_u32(0); 1])));
	v16 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v17 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v12), 1);
	(v19, v20, v21, v22) = (v0, v17, v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v26 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v27 = and_r(v19, v26);
			v28 = orr_r(v21, v27);
			v29 = bic_r(v19, v28);
			v30 = any(&v29);
			if v30 {
				v34 = and_r(v20, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))));
				v37 = { let a = at(0u64.wrapping_add((v10 as u64)), v12, 1); let xs = words1(v20); let ys = words1(orr_r(v34, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))))); let b = bits(&v29); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v38 = bsl_r(v29, v37, v22);
				v40 = ceq_r(v38, v20);
				v41 = and_r(v29, v40);
				v42 = orr_r(v28, v41);
				v43 = bic_r(v29, v42);
				v44 = bsl_r(v43, v38, v20);
				(v47, v48, v49) = (v42, v44, v38);
				break 'b4;
			} else {
				(v47, v48, v49) = (v28, v20, v22);
				break 'b4;
			}
		}
		v50 = bic_r(v19, v47);
		v51 = any(&v50);
		if v51 {
			(v19, v20, v21, v22) = (v50, v48, v47, v49);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d076b3d240d8f72(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = i8c6ce3088f4cca0c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d391b16aeecaf59(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v27: i32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v68: u32;
	let mut v75: u32;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v281: u64;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v299: R<2>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v328: R<1>;
	let mut v329: R<2>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v338: bool;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v153: u32;
	let mut v160: u32;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v363: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v180: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v474: bool;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v387: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v501: R<1>;
	let mut v543: bool;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v564: R<1>;
	let mut v566: R<1>;
	let mut v569: R<1>;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v574: R<1>;
	let mut v576: R<1>;
	let mut v579: R<1>;
	let mut v619: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: bool;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v644: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v601: R<1>;
	let mut v658: bool;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v673: R<2>;
	let mut v676: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v768: bool;
	let mut v684: bool;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: bool;
	let mut v689: R<1>;
	let mut v690: R<2>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v793: R<1>;
	let mut v709: R<2>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v713: R<1>;
	let mut v716: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: bool;
	let mut v798: R<1>;
	let mut v800: R<1>;
	let mut v803: R<1>;
	let mut v721: R<1>;
	let mut v723: R<1>;
	let mut v726: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v813: R<1>;
	let mut v731: R<1>;
	let mut v733: R<1>;
	let mut v736: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: bool;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v827: R<1>;
	let mut v828: bool;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v835: R<1>;
	let mut v758: R<1>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v39 = add_r(a1, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v2, v39), 1);
		v43 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v42);
		v45 = ceq_r(v43, splat(4294967295u32 as u32));
		v46 = and_r(v2, v45);
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b8: {
				v50 = add_r(a1, splat(12u32 as u32));
				v52 = add64(splat64(v34 as u64), cat_w(v50, R([vdupq_n_u32(0); 1])));
				v53 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v47, v50), 1);
				v57 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v58 = and_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					'b11: {
						v64 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v58, v50), 1);
						v66 = and_r(R(core::array::from_fn(|r| vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v67 = v36.wrapping_add(324u64);
						v68 = (((v67 as u64)) as *const u32).read_unaligned();
						v75 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v68.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v77 = i6e93483f893122b1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v58, a0, v43, v66, ((v75 as i32)));
						v78 = a0.wrapping_add(208u64);
						v79 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v58, v32, v78, v43);
						v81 = ceq_r(v77, splat(4294967295u32 as u32));
						v82 = and_r(v58, v81);
						v83 = any(&v82);
						if v83 {
							'b14: {
								v93 = cne_r(v79, splat(4294967295u32 as u32));
								v94 = and_r(v82, v93);
								v95 = bic_r(v82, v93);
								v96 = any(&v94);
								if v96 {
									v104 = i97da1009e168b2f1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, a0, a1, v79, a2, a3, a4, 0u32);
									v107 = v104;
									break 'b14;
								} else {
									v107 = splat(v11 as u32);
									break 'b14;
								}
							}
							v109 = bsl_r(v82, bsl_r(v95, splat(0u32 as u32), v107), splat(0u32 as u32));
							v110 = orr_r(v46, v82);
							(v99, v100) = (v110, v109);
							break 'b11;
						} else {
							(v99, v100) = (v46, splat(0u32 as u32));
							break 'b11;
						}
					}
					v101 = bic_r(v58, v99);
					v102 = any(&v101);
					if v102 {
						v112 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v101, v50), 1);
						v115 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v119 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
						v122 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v101, v119), 1);
						v125 = and_r(v115, ceq_r(v122, splat(4294967295u32 as u32)));
						v126 = and_r(v101, v125);
						v127 = bsl_r(v126, splat(0u32 as u32), v100);
						v128 = orr_r(v99, v126);
						v129 = bic_r(v101, v128);
						v130 = any(&v129);
						if v130 {
							'b29: {
								v133 = v115;
								v134 = and_r(v129, v133);
								v135 = bic_r(v129, v133);
								v136 = any(&v134);
								if v136 {
									v139 = i96c8f84c1060e180(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v134, a0, v122);
									v142 = v139;
									break 'b29;
								} else {
									v142 = splat(v11 as u32);
									break 'b29;
								}
							}
							'b41: {
								v143 = bsl_r(v135, splat(0u32 as u32), v142);
								v144 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, v32, v78, v43);
								v145 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v129, v50), 1);
								v148 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v149 = v148;
								v150 = and_r(v129, v149);
								v151 = any(&v150);
								if v151 {
									v153 = (((v67 as u64)) as *const u32).read_unaligned();
									v160 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v153.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v163 = bsl_r(v150, splat(if ((((v160 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v148);
									v166 = v163;
									break 'b41;
								} else {
									v166 = v148;
									break 'b41;
								}
							}
							v167 = fla((cx.fp as u64).wrapping_add(11520), 352);
							v168 = fla((cx.fp as u64).wrapping_add(22784), 352);
							iad18d519a762fa8a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, a0, a1, v43, v77);
							v170 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v129, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v129, 352);
							v173 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, v167);
							(v175, v176, v177, v178, v179) = (v129, v173, v128, splat(0u32 as u32), v127);
							'l47: loop {
								'b64: {
									v180 = any(&v175);
									if v180 {
										v189 = cne_r(v176, splat(4294967295u32 as u32));
										v190 = and_r(v175, v189);
										v191 = any(&v190);
										if v191 {
											'b78: {
												v194 = and_r(v190, v133);
												v195 = any(&v194);
												if v195 {
													'b84: {
														v198 = cge_r(v176, v143);
														v199 = v198;
														v200 = bic_r(v194, v199);
														v201 = any(&v200);
														if v201 {
															v211 = ieafb3c584f557be9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v200, a0, v122, v176);
															v213 = bsl_r(v200, ceq_r(v211, R([vdupq_n_u32(0); 1])), v198);
															v216 = v213;
															break 'b84;
														} else {
															v216 = v198;
															break 'b84;
														}
													}
													v217 = bsl_r(v194, v216, v115);
													v204 = v217;
													break 'b78;
												} else {
													v204 = v115;
													break 'b78;
												}
											}
											'b95: {
												v205 = v204;
												v206 = and_r(v190, v205);
												v207 = bic_r(v190, v206);
												v208 = bic_r(v207, v177);
												v209 = any(&v208);
												if v209 {
													v219 = ic953ae907e116deb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v208, a0, a1, v43, v77, v176);
													v221 = ceq_r(v219, R([vdupq_n_u32(0); 1]));
													v222 = and_r(v208, v221);
													v223 = orr_r(v206, v222);
													v224 = bic_r(v208, v223);
													v225 = bic_r(v224, v177);
													v226 = any(&v225);
													if v226 {
														'b112: {
															v235 = cne_r(v144, splat(4294967295u32 as u32));
															v236 = v235;
															v237 = and_r(v225, v236);
															v238 = any(&v237);
															if v238 {
																v241 = i813351800786544d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v237, a0, v32, v78, v43, v144, v77, v176, v166);
																v243 = bsl_r(v237, ceq_r(v241, R([vdupq_n_u32(0); 1])), v235);
																v246 = v243;
																break 'b112;
															} else {
																v246 = v235;
																break 'b112;
															}
														}
														v247 = v246;
														v248 = and_r(v225, v247);
														v249 = orr_r(v223, v248);
														v250 = bic_r(v225, v249);
														v251 = bic_r(v250, v177);
														v252 = any(&v251);
														if v252 {
															v254 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v251, splat64(a0 as u64), a1, v176, splat((1i64 as i32) as u32), splat64(a3 as u64), a4, v178);
															v255 = bsl_r(v251, v254, v178);
															if a2 {
																v258 = bsl_r(v251, v254, v179);
																v259 = orr_r(v177, v251);
																(v229, v230, v231) = (v259, v255, v258);
																break 'b95;
															} else {
																(v229, v230, v231) = (v177, v255, v179);
																break 'b95;
															}
														} else {
															(v229, v230, v231) = (v177, v178, v179);
															break 'b95;
														}
													} else {
														(v229, v230, v231) = (v177, v178, v179);
														break 'b95;
													}
												} else {
													(v229, v230, v231) = (v177, v178, v179);
													break 'b95;
												}
											}
											v232 = bic_r(v190, v229);
											v233 = any(&v232);
											if v233 {
												v262 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v232, v167);
												v263 = bsl_r(v232, v262, v176);
												(v175, v176, v177, v178, v179) = (v232, v263, v229, v230, v231);
												continue 'l47;
											} else {
												(v182, v183, v184) = (v229, v230, v231);
												break 'b64;
											}
										} else {
											(v182, v183, v184) = (v177, v178, v179);
											break 'b64;
										}
									} else {
										(v182, v183, v184) = (v177, v178, v179);
										break 'b64;
									}
								}
								v185 = bic_r(v129, v182);
								v186 = any(&v185);
								if v186 {
									'b87: {
										v267 = cne_r(v144, splat(4294967295u32 as u32));
										v268 = and_r(v185, v267);
										v269 = bic_r(v185, v267);
										v270 = any(&v268);
										if v270 {
											v273 = ie7208715b5de2830(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v268, a0, a1, v144, a2, a3, a4, v183);
											v276 = v273;
											break 'b87;
										} else {
											v276 = splat(v11 as u32);
											break 'b87;
										}
									}
									v278 = bsl_r(v185, bsl_r(v269, v183, v276), v184);
									v279 = orr_r(v182, v185);
									(v86, v87, v88) = (v279, v278, v183);
									break 'b8;
								} else {
									(v86, v87, v88) = (v182, v184, v183);
									break 'b8;
								}
							}
						} else {
							(v86, v87, v88) = (v128, v127, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v86, v87, v88) = (v99, v100, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v86, v87, v88) = (v46, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v89 = bic_r(v47, v86);
			v90 = any(&v89);
			if v90 {
				'b23: {
					v281 = a0.wrapping_add(208u64);
					v282 = i8c6ce3088f4cca0c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v89, v32, v281, v43);
					v284 = cne_r(v282, splat(4294967295u32 as u32));
					v285 = and_r(v89, v284);
					v286 = any(&v285);
					if v286 {
						v289 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v281 as u64); 8], &v285, 48);
						v291 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v292 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v294 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v282));
						v297 = lda_u32(add64(v292, cat_w(v294, R([vdupq_n_u32(0); 1]))), v285);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v281 as u64); 8], &v285, 48);
						v299 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v303 = lda_u32(add64(v299, cat_w(add_r(v294, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v285);
						v305 = cge_r(v297, v303);
						v306 = and_r(v285, v305);
						v307 = bsl_r(v306, splat(0u32 as u32), v87);
						v308 = orr_r(v86, v306);
						v309 = bic_r(v285, v308);
						v310 = any(&v309);
						if v310 {
							v319 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), [(v281 as u64); 8], &v309, 48);
							v321 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v322 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v323 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v328 = lda_u32(add64(v321, mul64(cat_w(add_r(v323, v282), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v309);
							v329 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v309, a0, v328);
							(v332, v333, v334, v335, v336, v337) = (v309, v297, v308, splat(v27 as u32), v88, v307);
							'l26: loop {
								'b38: {
									v338 = any(&v332);
									if v338 {
										v348 = clt_r(v333, v303);
										v349 = and_r(v332, v348);
										v350 = any(&v349);
										if v350 {
											'b50: {
												v353 = i2d02d2bc9f937874(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v349, splat64(a0 as u64), a1, v329, v333);
												v355 = ceq_r(v353, R([vdupq_n_u32(0); 1]));
												v356 = and_r(v349, v355);
												v357 = bic_r(v349, v356);
												v358 = bic_r(v357, v334);
												v359 = any(&v358);
												if v359 {
													v363 = lda_u64(add64(v329, splat64(600u64 as u64)), v358);
													v369 = lda_u32(add64(v329, add64(v363, cat_w(mul_r(splat(4u32 as u32), v333), R([vdupq_n_u32(0); 1])))), v358);
													v370 = bsl_r(v358, v369, v335);
													v371 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v358, splat64(a0 as u64), a1, v333, v370, splat64(a3 as u64), a4, v336);
													v372 = bsl_r(v358, v371, v336);
													if a2 {
														v382 = bsl_r(v358, v371, v337);
														v383 = orr_r(v334, v358);
														(v375, v376, v377, v378) = (v383, v370, v372, v382);
														break 'b50;
													} else {
														(v375, v376, v377, v378) = (v334, v370, v372, v337);
														break 'b50;
													}
												} else {
													(v375, v376, v377, v378) = (v334, v335, v336, v337);
													break 'b50;
												}
											}
											v379 = bic_r(v349, v375);
											v380 = any(&v379);
											if v380 {
												v387 = bsl_r(v379, add_r(v333, splat(1u32 as u32)), v333);
												(v332, v333, v334, v335, v336, v337) = (v379, v387, v375, v376, v377, v378);
												continue 'l26;
											} else {
												(v340, v341, v342) = (v375, v377, v378);
												break 'b38;
											}
										} else {
											(v340, v341, v342) = (v334, v336, v337);
											break 'b38;
										}
									} else {
										(v340, v341, v342) = (v334, v336, v337);
										break 'b38;
									}
								}
								v343 = bic_r(v309, v340);
								v344 = bsl_r(v343, v341, v342);
								v345 = orr_r(v340, v343);
								(v313, v314, v315) = (v345, v344, v341);
								break 'b23;
							}
						} else {
							(v313, v314, v315) = (v308, v307, v88);
							break 'b23;
						}
					} else {
						(v313, v314, v315) = (v86, v87, v88);
						break 'b23;
					}
				}
				v316 = bic_r(v89, v313);
				v317 = any(&v316);
				if v317 {
					v390 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v281 as u64); 8], &v316, 48);
					v392 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v393 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v394 = cle_r(v393, splat(1u32 as u32));
					v395 = v394;
					v396 = bic_r(v316, v395);
					v397 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v398 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v402 = ceq_r(orr_r(v394, ceq_r(v398, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v403 = and_r(v316, v402);
					v404 = bsl_r(v403, splat(0u32 as u32), v314);
					v405 = orr_r(v313, v403);
					v406 = bic_r(v316, v405);
					v407 = any(&v406);
					if v407 {
						'b46: {
							v410 = mul_r(splat(8u32 as u32), v43);
							v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
							v416 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v413), 1);
							v419 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(3u32 as u32))));
							v422 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v419), 1);
							v423 = i96c8f84c1060e180(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, a0, v416);
							v424 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v406, v50), 1);
							v428 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v424.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v429 = bic_r(v406, v428);
							v431 = bsl_r(v429, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v432 = i2b76643f49129d2e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, a0);
							v433 = v431;
							v434 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, v281, v433, splat(if v432 { u32::MAX } else { 0 }));
							v435 = sub_r(R([vdupq_n_u32(0); 1]), v433);
							v436 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, v281, v435, splat(if v432 { u32::MAX } else { 0 }));
							v438 = ceq_r(v422, splat(4294967295u32 as u32));
							v439 = and_r(v406, v438);
							v440 = any(&v439);
							if v440 {
								v443 = ceq_r(v416, splat(4294967295u32 as u32));
								v446 = orr_r(v443, ceq_r(v436, R([vdupq_n_u32(0); 1])));
								v447 = and_r(v439, v446);
								v448 = bsl_r(v447, splat(0u32 as u32), v404);
								v449 = orr_r(v405, v447);
								v450 = bic_r(v439, v449);
								v451 = any(&v450);
								if v451 {
									v460 = fla((cx.fp as u64).wrapping_add(11776), 352);
									v461 = fla((cx.fp as u64).wrapping_add(23040), 352);
									i205733c755cb4a20(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v450, a0, v416);
									v463 = fla((cx.fp as u64).wrapping_add(52736), 352);
									cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v450, 352);
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v450, 352);
									v466 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v450, v460);
									(v469, v470, v471, v472, v473) = (v450, v466, v449, v315, v448);
									'l51: loop {
										'b67: {
											v474 = any(&v469);
											if v474 {
												v484 = cne_r(v470, splat(4294967295u32 as u32));
												v485 = and_r(v469, v484);
												v486 = any(&v485);
												if v486 {
													'b81: {
														v489 = ic953ae907e116deb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v485, a0, a1, v43, v416, v470);
														v490 = ceq_r(v489, R([vdupq_n_u32(0); 1]));
														v491 = v490;
														v492 = bic_r(v485, v491);
														v493 = any(&v492);
														if v493 {
															v496 = ib3f2ff2398df28a6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v492, a0, a1, v43, v470, (-1i64 as i32));
															v498 = bsl_r(v492, ceq_r(v496, R([vdupq_n_u32(0); 1])), v490);
															v501 = v498;
															break 'b81;
														} else {
															v501 = v490;
															break 'b81;
														}
													}
													'b98: {
														v502 = v501;
														v503 = and_r(v485, v502);
														v504 = bic_r(v485, v503);
														v505 = bic_r(v504, v471);
														v506 = any(&v505);
														if v506 {
															v508 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v505, splat64(a0 as u64), a1, v470, v435, splat64(a3 as u64), a4, v472);
															v509 = bsl_r(v505, v508, v472);
															if a2 {
																v518 = bsl_r(v505, v508, v473);
																v519 = orr_r(v471, v505);
																(v512, v513, v514) = (v519, v509, v518);
																break 'b98;
															} else {
																(v512, v513, v514) = (v471, v509, v473);
																break 'b98;
															}
														} else {
															(v512, v513, v514) = (v471, v472, v473);
															break 'b98;
														}
													}
													v515 = bic_r(v485, v512);
													v516 = any(&v515);
													if v516 {
														v522 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v515, v460);
														v523 = bsl_r(v515, v522, v470);
														(v469, v470, v471, v472, v473) = (v515, v523, v512, v513, v514);
														continue 'l51;
													} else {
														(v476, v477, v478) = (v512, v513, v514);
														break 'b67;
													}
												} else {
													(v476, v477, v478) = (v471, v472, v473);
													break 'b67;
												}
											} else {
												(v476, v477, v478) = (v471, v472, v473);
												break 'b67;
											}
										}
										v479 = bic_r(v450, v476);
										v480 = bsl_r(v479, v477, v478);
										v481 = orr_r(v476, v479);
										(v454, v455, v456) = (v481, v477, v480);
										break 'b46;
									}
								} else {
									(v454, v455, v456) = (v449, v315, v448);
									break 'b46;
								}
							} else {
								(v454, v455, v456) = (v405, v315, v404);
								break 'b46;
							}
						}
						v457 = bic_r(v406, v454);
						v458 = any(&v457);
						if v458 {
							'b68: {
								v526 = v434;
								v527 = and_r(v457, v526);
								v528 = bic_r(v457, v526);
								v529 = any(&v527);
								if v529 {
									v532 = i96c8f84c1060e180(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v527, a0, v422);
									v535 = v532;
									break 'b68;
								} else {
									v535 = splat(v11 as u32);
									break 'b68;
								}
							}
							v536 = bsl_r(v528, v423, v535);
							(v538, v539, v540, v541, v542) = (v457, v423, v454, v455, v456);
							'l75: loop {
								'b92: {
									v543 = any(&v538);
									if v543 {
										v552 = clt_r(v539, v536);
										v553 = and_r(v538, v552);
										v554 = any(&v553);
										if v554 {
											'b109: {
												v557 = ieafb3c584f557be9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v553, a0, v422, v539);
												v558 = ceq_r(v557, R([vdupq_n_u32(0); 1]));
												v559 = v558;
												v560 = bic_r(v553, v559);
												v561 = any(&v560);
												if v561 {
													v564 = ic953ae907e116deb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v560, a0, a1, v43, v422, v539);
													v566 = bsl_r(v560, ceq_r(v564, R([vdupq_n_u32(0); 1])), v558);
													v569 = v566;
													break 'b109;
												} else {
													v569 = v558;
													break 'b109;
												}
											}
											'b118: {
												v570 = v569;
												v571 = bic_r(v553, v570);
												v572 = any(&v571);
												if v572 {
													v574 = ib3f2ff2398df28a6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v571, a0, a1, v43, v539, (1i64 as i32));
													v576 = bsl_r(v571, ceq_r(v574, R([vdupq_n_u32(0); 1])), v569);
													v579 = v576;
													break 'b118;
												} else {
													v579 = v569;
													break 'b118;
												}
											}
											'b130: {
												v580 = v579;
												v581 = and_r(v553, v580);
												v582 = bic_r(v553, v581);
												v583 = bic_r(v582, v540);
												v584 = any(&v583);
												if v584 {
													v586 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v583, splat64(a0 as u64), a1, v539, v433, splat64(a3 as u64), a4, v541);
													v587 = bsl_r(v583, v586, v541);
													if a2 {
														v596 = bsl_r(v583, v586, v542);
														v597 = orr_r(v540, v583);
														(v590, v591, v592) = (v597, v587, v596);
														break 'b130;
													} else {
														(v590, v591, v592) = (v540, v587, v542);
														break 'b130;
													}
												} else {
													(v590, v591, v592) = (v540, v541, v542);
													break 'b130;
												}
											}
											v593 = bic_r(v553, v590);
											v594 = any(&v593);
											if v594 {
												v601 = bsl_r(v593, add_r(v539, splat(1u32 as u32)), v539);
												(v538, v539, v540, v541, v542) = (v593, v601, v590, v591, v592);
												continue 'l75;
											} else {
												(v545, v546, v547) = (v590, v591, v592);
												break 'b92;
											}
										} else {
											(v545, v546, v547) = (v540, v541, v542);
											break 'b92;
										}
									} else {
										(v545, v546, v547) = (v540, v541, v542);
										break 'b92;
									}
								}
								v548 = bic_r(v457, v545);
								v549 = any(&v548);
								if v549 {
									v604 = ceq_r(v416, splat(4294967295u32 as u32));
									v607 = orr_r(v604, ceq_r(v436, R([vdupq_n_u32(0); 1])));
									v608 = and_r(v548, v607);
									v609 = bsl_r(v608, v546, v547);
									v610 = orr_r(v545, v608);
									v611 = bic_r(v548, v610);
									v612 = any(&v611);
									if v612 {
										(v617, v618) = (v611, v422);
										'l115: loop {
											'b127: {
												v619 = any(&v617);
												if v619 {
													v626 = cne_r(v618, splat(4294967295u32 as u32));
													v629 = and_r(v626, cne_r(v618, v416));
													v630 = and_r(v617, v629);
													v631 = any(&v630);
													if v631 {
														v634 = fla((cx.fp as u64).wrapping_add(12032), 80);
														i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v630, a0, v618);
														v636 = fla((cx.fp as u64).wrapping_add(44032), 80);
														cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v630, 80);
														v639 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v640 = bsl_r(v630, v639, v618);
														v641 = bic_r(v630, v610);
														(v617, v618) = (v641, v640);
														continue 'l115;
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											}
											'b136: {
												v622 = ceq_r(v618, v416);
												v623 = and_r(v611, v622);
												v624 = any(&v623);
												if v624 {
													v644 = bsl_r(v623, v422, v618);
													(v653, v654, v655, v656, v657) = (v623, v644, v610, v546, v609);
													'l135: loop {
														'b143: {
															v658 = any(&v653);
															if v658 {
																v665 = cne_r(v654, v416);
																v666 = and_r(v653, v665);
																v667 = any(&v666);
																if v667 {
																	v670 = fla((cx.fp as u64).wrapping_add(12032), 80);
																	v671 = fla((cx.fp as u64).wrapping_add(14592), 80);
																	i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v666, a0, v654);
																	v673 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v666, 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v666, 80);
																	v676 = i48ef3712f3341d1e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v666, v670);
																	(v679, v680, v681, v682, v683) = (v666, splat(0u32 as u32), v655, v656, v657);
																	'l145: loop {
																		'b155: {
																			v684 = any(&v679);
																			if v684 {
																				v695 = clt_r(v680, v676);
																				v696 = and_r(v679, v695);
																				v697 = any(&v696);
																				if v697 {
																					'b161: {
																						v700 = i6e1fcb6336bf81d8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v696, splat64(a0 as u64), v670, v680);
																						v701 = ceq_r(v700, splat(4294967295u32 as u32));
																						v703 = orr_r(v701, cge_r(v700, v423));
																						v704 = v703;
																						v705 = bic_r(v696, v704);
																						v706 = any(&v705);
																						if v706 {
																							v709 = fla((cx.fp as u64).wrapping_add(12084), 80);
																							v710 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																							v711 = ieafb3c584f557be9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v705, a0, v710, v700);
																							v713 = bsl_r(v705, ceq_r(v711, R([vdupq_n_u32(0); 1])), v703);
																							v716 = v713;
																							break 'b161;
																						} else {
																							v716 = v703;
																							break 'b161;
																						}
																					}
																					'b167: {
																						v717 = v716;
																						v718 = bic_r(v696, v717);
																						v719 = any(&v718);
																						if v719 {
																							v721 = ic953ae907e116deb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v718, a0, a1, v43, v416, v700);
																							v723 = bsl_r(v718, ceq_r(v721, R([vdupq_n_u32(0); 1])), v716);
																							v726 = v723;
																							break 'b167;
																						} else {
																							v726 = v716;
																							break 'b167;
																						}
																					}
																					'b173: {
																						v727 = v726;
																						v728 = bic_r(v696, v727);
																						v729 = any(&v728);
																						if v729 {
																							v731 = ib3f2ff2398df28a6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v728, a0, a1, v43, v700, (-1i64 as i32));
																							v733 = bsl_r(v728, ceq_r(v731, R([vdupq_n_u32(0); 1])), v726);
																							v736 = v733;
																							break 'b173;
																						} else {
																							v736 = v726;
																							break 'b173;
																						}
																					}
																					'b183: {
																						v737 = v736;
																						v738 = and_r(v696, v737);
																						v739 = bic_r(v696, v738);
																						v740 = bic_r(v739, v681);
																						v741 = any(&v740);
																						if v741 {
																							v743 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v740, splat64(a0 as u64), a1, v700, v435, splat64(a3 as u64), a4, v682);
																							v744 = bsl_r(v740, v743, v682);
																							if a2 {
																								v753 = bsl_r(v740, v743, v683);
																								v754 = orr_r(v681, v740);
																								(v747, v748, v749) = (v754, v744, v753);
																								break 'b183;
																							} else {
																								(v747, v748, v749) = (v681, v744, v683);
																								break 'b183;
																							}
																						} else {
																							(v747, v748, v749) = (v681, v682, v683);
																							break 'b183;
																						}
																					}
																					v750 = bic_r(v696, v747);
																					v751 = any(&v750);
																					if v751 {
																						v758 = bsl_r(v750, add_r(v680, splat(1u32 as u32)), v680);
																						(v679, v680, v681, v682, v683) = (v750, v758, v747, v748, v749);
																						continue 'l145;
																					} else {
																						(v686, v687, v688) = (v747, v748, v749);
																						break 'b155;
																					}
																				} else {
																					(v686, v687, v688) = (v681, v682, v683);
																					break 'b155;
																				}
																			} else {
																				(v686, v687, v688) = (v681, v682, v683);
																				break 'b155;
																			}
																		}
																		v689 = bic_r(v666, v686);
																		v690 = fla((cx.fp as u64).wrapping_add(12084), 80);
																		v691 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																		v692 = bsl_r(v689, v691, v654);
																		(v653, v654, v655, v656, v657) = (v689, v692, v686, v687, v688);
																		continue 'l135;
																	}
																} else {
																	break 'b143;
																}
															} else {
																break 'b143;
															}
														}
														v660 = bic_r(v623, v655);
														v661 = bsl_r(v660, v656, v657);
														v662 = orr_r(v655, v660);
														(v647, v648, v649) = (v662, v656, v661);
														break 'b136;
													}
												} else {
													(v647, v648, v649) = (v610, v546, v609);
													break 'b136;
												}
											}
											v650 = bic_r(v611, v647);
											v651 = any(&v650);
											if v651 {
												(v763, v764, v765, v766, v767) = (v650, splat(0u32 as u32), v647, v648, v649);
												'l144: loop {
													'b152: {
														v768 = any(&v763);
														if v768 {
															v777 = clt_r(v764, v423);
															v778 = and_r(v763, v777);
															v779 = any(&v778);
															if v779 {
																'b160: {
																	v782 = ieafb3c584f557be9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v778, a0, v416, v764);
																	v783 = ceq_r(v782, R([vdupq_n_u32(0); 1]));
																	v784 = v783;
																	v785 = bic_r(v778, v784);
																	v786 = any(&v785);
																	if v786 {
																		v789 = ieafb3c584f557be9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v785, a0, v422, v764);
																		v790 = bsl_r(v785, v789, v783);
																		v793 = v790;
																		break 'b160;
																	} else {
																		v793 = v783;
																		break 'b160;
																	}
																}
																'b166: {
																	v794 = v793;
																	v795 = bic_r(v778, v794);
																	v796 = any(&v795);
																	if v796 {
																		v798 = ic953ae907e116deb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v795, a0, a1, v43, v416, v764);
																		v800 = bsl_r(v795, ceq_r(v798, R([vdupq_n_u32(0); 1])), v793);
																		v803 = v800;
																		break 'b166;
																	} else {
																		v803 = v793;
																		break 'b166;
																	}
																}
																'b172: {
																	v804 = v803;
																	v805 = bic_r(v778, v804);
																	v806 = any(&v805);
																	if v806 {
																		v808 = ib3f2ff2398df28a6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v805, a0, a1, v43, v764, (-1i64 as i32));
																		v810 = bsl_r(v805, ceq_r(v808, R([vdupq_n_u32(0); 1])), v803);
																		v813 = v810;
																		break 'b172;
																	} else {
																		v813 = v803;
																		break 'b172;
																	}
																}
																'b180: {
																	v814 = v813;
																	v815 = and_r(v778, v814);
																	v816 = bic_r(v778, v815);
																	v817 = bic_r(v816, v765);
																	v818 = any(&v817);
																	if v818 {
																		v820 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v817, splat64(a0 as u64), a1, v764, v435, splat64(a3 as u64), a4, v766);
																		v821 = bsl_r(v817, v820, v766);
																		if a2 {
																			v830 = bsl_r(v817, v820, v767);
																			v831 = orr_r(v765, v817);
																			(v824, v825, v826) = (v831, v821, v830);
																			break 'b180;
																		} else {
																			(v824, v825, v826) = (v765, v821, v767);
																			break 'b180;
																		}
																	} else {
																		(v824, v825, v826) = (v765, v766, v767);
																		break 'b180;
																	}
																}
																v827 = bic_r(v778, v824);
																v828 = any(&v827);
																if v828 {
																	v835 = bsl_r(v827, add_r(v764, splat(1u32 as u32)), v764);
																	(v763, v764, v765, v766, v767) = (v827, v835, v824, v825, v826);
																	continue 'l144;
																} else {
																	(v770, v771, v772) = (v824, v825, v826);
																	break 'b152;
																}
															} else {
																(v770, v771, v772) = (v765, v766, v767);
																break 'b152;
															}
														} else {
															(v770, v771, v772) = (v765, v766, v767);
															break 'b152;
														}
													}
													v773 = bic_r(v650, v770);
													v774 = bsl_r(v773, v771, v772);
													v62 = v774;
													break 'b5;
												}
											} else {
												v62 = v649;
												break 'b5;
											}
										}
									} else {
										v62 = v609;
										break 'b5;
									}
								} else {
									v62 = v547;
									break 'b5;
								}
							}
						} else {
							v62 = v456;
							break 'b5;
						}
					} else {
						v62 = v404;
						break 'b5;
					}
				} else {
					v62 = v314;
					break 'b5;
				}
			} else {
				v62 = v87;
				break 'b5;
			}
		} else {
			v62 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v62;
}

/// `sk_group_add_own_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d495c0f9afefebe(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	v8 = (l64(a1)[first(&v1) & 7] as u64);
	v10 = eq64(a1, splat64(v8 as u64));
	v11 = bic_r(v1, v10);
	v12 = any(&v11);
	if v12 {
		if ((a3 < a4)) {
			v18 = a3;
			'l5: loop {
				v19 = i419b5756fd4f76da(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, splat(v18 as u32), splat(a2 as u32));
				i8549dbf8ea77b6bc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v19, 1u64);
				v21 = any(&v1);
				if v21 {
					v25 = v18.wrapping_add(1u32);
					if v21 {
						if ((v25 < a4)) {
							v18 = v25;
							continue 'l5;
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
		i640803d98bcb7720(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v8, a2, a3, a4);
		return ;
	}
}

/// `wave_gate_pick_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d91deb64c5526a3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: bool;
	let mut v28: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v36: u32;
	let mut v37: bool;
	let mut v42: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b3: {
		v4 = k;
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v14);
		v17 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v15.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v20 = (v19 != 0u32);
		if v20 {
			v23 = (((v15.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v24 = (v23 == 0u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v20;
			break 'b3;
		}
	}
	'b6: {
		v28 = (v17 == 3u32);
		if v28 {
			v33 = v28;
			break 'b6;
		} else {
			v31 = (v17 == 4u32);
			if v31 {
				v36 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v37 = (v36 != 0u32);
				v33 = v37;
				break 'b6;
			} else {
				v33 = v31;
				break 'b6;
			}
		}
	}
	'b11: {
		if v27 {
			v42 = v33;
			break 'b11;
		} else {
			v42 = v27;
			break 'b11;
		}
	}
	'b14: {
		if v42 {
			v45 = (((v15.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v48 = v45;
			break 'b14;
		} else {
			v48 = 0u32;
			break 'b14;
		}
	}
	return v48;
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e1b388c354b73ae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i8fc22134e6f4a94a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, splat(v142 as u32), v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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

/// `sk_label_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ebfbb3124f0a91a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v71: u64;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v97: i64;
	let mut v98: R<2>;
	let mut v101: R<1>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = i96d60e46d3ad1276(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v26, a0, a1);
					v42 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v43 = eq64(v42, splat64((-1i64 as i64) as u64));
					v46 = v43;
					break 'b6;
				} else {
					v46 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v26, v47);
			v49 = orr_r(v25, v48);
			v50 = bic_r(v26, v49);
			v51 = any(&v50);
			if v51 {
				'b11: {
					ia867c0a3bcca229a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v50, a0);
					v54 = i96d60e46d3ad1276(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v50, a0, a1);
					v55 = a0.wrapping_add(18768u64);
					v58 = add64(splat64(v55 as u64), mul64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
					v59 = add64(v58, splat64(0u64 as u64));
					v60 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v50, v54), 16);
					v62 = eq64(v60, splat64((-1i64 as i64) as u64));
					v63 = and_r(v50, v62);
					v64 = bic_r(v50, v62);
					v65 = any(&v63);
					if v65 {
						{ let i = words1(v54); stj_u64(v63, a1, |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words1(v54); stj_u64(v63, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v71 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v71.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v76 = any(&v64);
					if v76 {
						v79 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v64, v54), 16);
						v81 = eq64(v79, splat64((0i64 as i64) as u64));
						v82 = and_r(v64, v81);
						v83 = any(&v82);
						if v83 {
							v103 = a0.wrapping_add(72u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							(((v103 as u64)) as *mut u64).write_unaligned(v104.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v86 = add64(v58, splat64(8u64 as u64));
				v87 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				v88 = v87;
				v89 = a0.wrapping_add(64u64);
				v91 = mul64(mul64(splat64(2u64 as u64), v88), splat64(a2 as u64));
				v93 = add64(v91, splat64(a2.wrapping_mul(a2) as u64));
				v94 = (((v89 as u64)) as *const u64).read_unaligned();
				(((v89 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v94 as u64), v93))[last(&v50)] as u64));
				v97 = (a2 as i64);
				v98 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				{ let i = words1(v54); stj_u64(v50, add64(v98, splat64(v97 as u64)), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v101 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v101;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ed17aff988e012c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v36: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = false;
		v16 = (l64(a0)[first(&v6) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v6, a1, splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v11 as u32), v9, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v36 = any(&v27);
					if v36 {
						v42 = cne_r(v28, splat(4294967295u32 as u32));
						v43 = and_r(v27, v42);
						v44 = any(&v43);
						if v44 {
							'b12: {
								v47 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a0, v28);
								v49 = lda_u32(add64(v47, splat64(328u64 as u64)), v43);
								v51 = bsl_r(v43, ceq_r(v49, splat(810440018u32 as u32)), v29);
								v53 = ceq_r(v51, R([vdupq_n_u32(0); 1]));
								v54 = and_r(v43, v53);
								v55 = any(&v54);
								if v55 {
									v58 = i5ac5ada1e3c7014d(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v54, v47);
									v60 = bsl_r(v54, add_r(v30, v58), v31);
									v61 = orr_r(v32, v54);
									(v64, v65) = (v61, v60);
									break 'b12;
								} else {
									(v64, v65) = (v32, v31);
									break 'b12;
								}
							}
							v66 = bic_r(v43, v64);
							v67 = any(&v66);
							if v67 {
								v70 = lda_u32(add64(v47, splat64(336u64 as u64)), v66);
								v72 = lda_u32(add64(v47, splat64(332u64 as u64)), v66);
								v74 = clt_r(v70, v72);
								v75 = and_r(v66, v74);
								v76 = bic_r(v66, v74);
								v78 = bsl_r(v76, v72, bsl_r(v75, v70, v33));
								v79 = bsl_r(v66, v78, v34);
								v81 = bsl_r(v66, add_r(v30, v79), v30);
								v83 = lda_u32(add64(v47, splat64(64u64 as u64)), v66);
								v84 = ceq_r(v83, splat(809911634u32 as u32));
								v85 = v84;
								v86 = and_r(v66, v85);
								v88 = lda_u32(add64(v47, splat64(68u64 as u64)), v86);
								v91 = and_r(v84, cgt_r(v88, splat(0u32 as u32)));
								v92 = and_r(v66, v91);
								v93 = bic_r(v66, v91);
								v95 = lda_u32(add64(v47, splat64(72u64 as u64)), v92);
								v97 = bsl_r(v93, splat(4294967295u32 as u32), bsl_r(v92, v95, v35));
								v98 = bsl_r(v66, v97, v28);
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v98, v51, v81, v65, v64, v78, v79, v97);
								continue 'l3;
							} else {
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v28, v51, v30, v65, v64, v33, v34, v35);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v38 = bic_r(v6, v32);
				v39 = bsl_r(v38, v30, v31);
				v25 = v39;
				break 'b4;
			}
		} else {
			v23 = i21f1e8eb2cea0b23(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v16, a1);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0eea7ad6f17efa5f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = add64(a0, splat64(176u64 as u64));
				v12 = lda_u32(v11, v0);
				v13 = ceq_r(v12, splat(4294967295u32 as u32));
				v14 = v13;
				v15 = bic_r(v0, v14);
				v16 = any(&v15);
				if v16 {
					v22 = lda_u32(v11, v15);
					v23 = ic0d0a2592644b5fa(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v22);
					v25 = bsl_r(v15, cge_r(a1, v23), v13);
					v28 = v25;
					break 'b6;
				} else {
					v28 = v13;
					break 'b6;
				}
			}
			'b9: {
				v29 = v28;
				v30 = bic_r(v0, v29);
				v31 = any(&v30);
				if v31 {
					v33 = lda_u32(v11, v30);
					v34 = i87fe0f367f2887fd(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, v33, a1);
					v36 = bsl_r(v30, ceq_r(v34, R([vdupq_n_u32(0); 1])), v28);
					v39 = v36;
					break 'b9;
				} else {
					v39 = v28;
					break 'b9;
				}
			}
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, a1, splat(4294967295u32 as u32));
			v20 = v43;
			break 'b5;
		} else {
			v18 = id56c0e4a5904293c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1);
			v20 = v18;
			break 'b5;
		}
	}
	return v20;
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ef08973f976084a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v46: bool;
	let mut v56: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b5: {
		v3 = k;
		v12 = add_r(a1, splat(4u32 as u32));
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v12), 1);
		v16 = add_r(a1, splat(20u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v16), 1);
		v21 = and_r(clt_r(a2, v15), splat(1));
		v28 = cne_r(and_r(and_r(v21, and_r(clt_r(splat(a3 as u32), v19), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v28);
		v31 = any(&v29);
		if v31 {
			'b6: {
				v33 = ib4f229a510a30cc4(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a2, a3);
				v34 = bsl_r(v29, v33, splat(0u32 as u32));
				v35 = i93e654400e83ef09(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a3);
				v39 = cne_r(and_r(ceq_r(v35, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v40 = and_r(v29, v39);
				v41 = bic_r(v29, v39);
				v42 = any(&v40);
				if v42 {
					v48 = lo::<1, 2>(a4);
					v49 = cat_w(v34, R([vdupq_n_u32(0); 1]));
					ie0fe530915cb73a6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v40, a0, v49, cat_w(v48, R([vdupq_n_u32(0); 1])));
					v52 = bsl_r(v40, splat(1u32 as u32), splat(0u32 as u32));
					v55 = v52;
					break 'b6;
				} else {
					v55 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b12: {
				v56 = any(&v41);
				if v56 {
					ia60904daa27aeb85(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v41, a0, cat_w(v34, R([vdupq_n_u32(0); 1])), a4);
					v60 = bsl_r(v41, splat(1u32 as u32), v55);
					v63 = v60;
					break 'b12;
				} else {
					v63 = v55;
					break 'b12;
				}
			}
			v64 = bsl_r(v29, v63, splat(0u32 as u32));
			v45 = v64;
			break 'b5;
		} else {
			v45 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b11: {
		v46 = any(&v30);
		if v46 {
			v68 = i5bbf7ee7d3712829(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v30, a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), 1u32);
			v69 = bsl_r(v30, splat(0u32 as u32), v45);
			v72 = v69;
			break 'b11;
		} else {
			v72 = v45;
			break 'b11;
		}
	}
	return v72;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f3e21331fd00ffd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = ib8b2e31e85896301(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
				v32 = ceq_r(v31, splat(4294967295u32 as u32));
				v33 = v32;
				v34 = bic_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v42 = lda_u32(add64(a2, splat64(324u64 as u64)), v34);
					v49 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v42, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v34);
					v50 = i036a6c2f0593755c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v49, splat(a4 as u32));
					v54 = lda_u32(add64(a0, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
					v58 = bsl_r(v34, ceq_r(cne_r(and_r(v54, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v32);
					v61 = v58;
					break 'b6;
				} else {
					v61 = v32;
					break 'b6;
				}
			}
			v62 = v61;
			v63 = and_r(v1, v62);
			v64 = bic_r(v1, v63);
			v65 = any(&v64);
			if v65 {
				v73 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v31), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v64);
				v74 = bsl_r(v64, v73, splat(4294967295u32 as u32));
				v39 = v74;
				break 'b5;
			} else {
				v39 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v37 = i0bc2f4c1a9b54129(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fa6110631b5caef(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v19 = fla((cx.fp as u64).wrapping_add(19200), 352);
			idaf8d52a5a81b6da(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v24 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v14, v29);
							v42 = fla((cx.fp as u64).wrapping_add(37632), 80);
							i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v41);
							v44 = fla((cx.fp as u64).wrapping_add(49664), 80);
							cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v37, 80);
							v46 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, splat64(a3 as u64));
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v14, v29);
								i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v54);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v57 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, splat64(a4 as u64)), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v37, v18);
							v71 = bsl_r(v37, v70, v29);
							(v28, v29, v30, v31, v32) = (v37, v71, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}


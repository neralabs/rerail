//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if99bbad6d82e66d7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64) {
	let mut v2: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v49: R<2>;
	let mut v51: u32;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v111: bool;
	let mut v76: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v113: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v78: R<1>;
	let mut v105: u32;
	let mut v121: R<2>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v91: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v135: u32;
	let mut v141: bool;
	let mut v102: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v143: R<1>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v180: R<2>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v197: u32;
	v2 = k;
	v19 = add64(a0, splat64(184u64 as u64));
	v20 = lda_u64(v19, v2);
	v22 = lda_u32_o(add64(v20, splat64(0u64 as u64)), v2);
	v23 = lda_u64(v19, v2);
	v25 = lda_u32_o(add64(v23, splat64(24u64 as u64)), v2);
	(v27, v28, v29, v30) = (v2, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v27);
			if v31 {
				v44 = clt_r(splat(v28 as u32), v25);
				v45 = and_r(v27, v44);
				v46 = any(&v45);
				if v46 {
					'b11: {
						v49 = lda_u64(v19, v45);
						v51 = 64u32.wrapping_add(v28.wrapping_mul(16u32));
						v54 = lda_u32(add64(v49, splat64(((v51 as u64)) as u64)), v45);
						v56 = cne_r(v54, splat(8u32 as u32));
						v57 = and_r(v45, v56);
						v58 = bic_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							v62 = lda_u64(v19, v58);
							v66 = lda_u32(add64(v62, splat64(((v51.wrapping_add(4u32) as u64)) as u64)), v58);
							v67 = ceq_r(v66, v22);
							(v73, v74, v75) = (v58, 0u32, v67);
							'l10: loop {
								'b23: {
									v76 = any(&v73);
									if v76 {
										v86 = and_r(clt_r(splat(v74 as u32), v66), v75);
										v87 = and_r(v73, v86);
										v88 = any(&v87);
										if v88 {
											v91 = lda_u64(v19, v87);
											v96 = lda_u8(add64(v91, splat64(((v51.wrapping_add(8u32).wrapping_add(v74) as u64)) as u64)), v87);
											v99 = bsl_r(v87, ceq_r(v96, splat(v74 as u32)), v75);
											if v88 {
												v102 = v74.wrapping_add(1u32);
												(v73, v74, v75) = (v87, v102, v99);
												continue 'l10;
											} else {
												v78 = v99;
												break 'b23;
											}
										} else {
											v78 = v75;
											break 'b23;
										}
									} else {
										v78 = v75;
										break 'b23;
									}
								}
								v80 = bsl_r(v58, orr_r(v29, v78), v29);
								v82 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
								(v70, v71) = (v80, v82);
								break 'b11;
							}
						} else {
							(v70, v71) = (v29, v30);
							break 'b11;
						}
					}
					if v46 {
						v105 = v28.wrapping_add(1u32);
						(v27, v28, v29, v30) = (v45, v105, v70, v71);
						continue 'l1;
					} else {
						(v33, v34) = (v71, v70);
						break 'b6;
					}
				} else {
					(v33, v34) = (v30, v29);
					break 'b6;
				}
			} else {
				(v33, v34) = (v30, v29);
				break 'b6;
			}
		}
		v35 = cle_r(v22, splat(8u32 as u32));
		v38 = and_r(v35, ceq_r(v34, R([vdupq_n_u32(0); 1])));
		v39 = and_r(v2, v38);
		v41 = bsl_r(v39, add_r(v33, splat(1u32 as u32)), v33);
		(v108, v109, v110) = (v2, 0u32, v41);
		'l9: loop {
			'b20: {
				v111 = any(&v108);
				if v111 {
					v116 = clt_r(splat(v109 as u32), v25);
					v117 = and_r(v108, v116);
					v118 = any(&v117);
					if v118 {
						v121 = lda_u64(v19, v117);
						v126 = lda_u32(add64(v121, splat64(((64u32.wrapping_add(v109.wrapping_mul(16u32)) as u64)) as u64)), v117);
						v129 = cne_r(and_r(v126, splat(1u32 as u32)), splat(0u32 as u32));
						v130 = and_r(v117, v129);
						v132 = bsl_r(v130, add_r(v110, splat(1u32 as u32)), v110);
						if v118 {
							v135 = v109.wrapping_add(1u32);
							(v108, v109, v110) = (v117, v135, v132);
							continue 'l9;
						} else {
							v113 = v132;
							break 'b20;
						}
					} else {
						v113 = v110;
						break 'b20;
					}
				} else {
					v113 = v110;
					break 'b20;
				}
			}
			(v138, v139, v140) = (v2, 0u32, splat(0u32 as u32));
			'l26: loop {
				'b33: {
					v141 = any(&v138);
					if v141 {
						v166 = clt_r(splat(v139 as u32), v25);
						v167 = and_r(v138, v166);
						v168 = any(&v167);
						if v168 {
							'b36: {
								v171 = lda_u64(v19, v167);
								v173 = lda_u32(add64(v171, splat64(12u64 as u64)), v167);
								v174 = cne_r(v173, splat(0u32 as u32));
								v175 = v174;
								v176 = and_r(v167, v175);
								v177 = any(&v176);
								if v177 {
									v180 = lda_u64(v19, v176);
									v185 = lda_u32(add64(v180, splat64(((64u32.wrapping_add(v139.wrapping_mul(16u32)) as u64)) as u64)), v176);
									v187 = bsl_r(v176, ceq_r(v185, splat(32u32 as u32)), v174);
									v190 = v187;
									break 'b36;
								} else {
									v190 = v174;
									break 'b36;
								}
							}
							v191 = v190;
							v192 = bic_r(v167, v191);
							v195 = bsl_r(v167, add_r(v140, bsl_r(v192, splat(0u32 as u32), splat(1u32 as u32))), v140);
							if v168 {
								v197 = v139.wrapping_add(1u32);
								(v138, v139, v140) = (v167, v197, v195);
								continue 'l26;
							} else {
								v143 = v195;
								break 'b33;
							}
						} else {
							v143 = v140;
							break 'b33;
						}
					} else {
						v143 = v140;
						break 'b33;
					}
				}
				v144 = lda_u64(v19, v2);
				v146 = lda_u32_o(add64(v144, splat64(12u64 as u64)), v2);
				v148 = ceq_r(v146, splat(3u32 as u32));
				v149 = bic_r(v2, v148);
				v151 = add_r(v143, bsl_r(v149, splat(0u32 as u32), v22));
				v152 = fla((fp as u64).wrapping_add(9728), 20);
				v153 = add64(splat64(a1 as u64), v152);
				stj_u32(v2, v113, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v41, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v151, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v143, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v33, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				return ;
			}
		}
	}
}

/// `order_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9d641e127ff8253(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v4: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: u32;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(47104);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(30208), v4, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v4) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(30208), v4, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(30208), v4, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v4, v96);
			v98 = bic_r(v4, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 144);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(44544);
				id94f34cb3c64bd07(cx, fp.wrapping_add(30208), v98, v48, v63, v66, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(108u64)) as *const u8, iota(0), 144);
				v109 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v111 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v112 = i3da52405010071fc(cx, fp.wrapping_add(30208), v98, v48, v111);
				v113 = id8aef058566fb315(cx, fp.wrapping_add(30208), v98, v101);
				v114 = id58629eed57782b9(cx, fp.wrapping_add(30208), v98, v101);
				v115 = (((fp as u64).wrapping_add(19968).wrapping_add(128u64).wrapping_add(first(&v98) as u64 * 144)) as *const u32).read_unaligned();
				v116 = (words1(v113)[first(&v98) & 7] as u32);
				v117 = (words1(v114)[first(&v98) & 7] as u32);
				v118 = (((fp as u64).wrapping_add(19968).wrapping_add(108u64).wrapping_add(first(&v98) as u64 * 144)) as *const u32).read_unaligned();
				i6a68adebd09fe993(cx, fp.wrapping_add(30208), v98, v101, v112, v115, v112, v116, v117, v118, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9e48d189e19fa0e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `chains_measure_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa4112e8b740a4ec(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i495e60af9228f7ff(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_sort_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa5f42bade8d8928(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(55808);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(38912), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = i1589d6829c219f01(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i31c96e1c255d59d3(cx, fp.wrapping_add(38912), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = (fp as u64).wrapping_add(19968);
				v105 = (fp as u64).wrapping_add(58880);
				ied5c6e6c618b82ff(cx, fp.wrapping_add(38912), v100, v50, v65, v68, false, v104.wrapping_sub(v105));
				v109 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v110 = v65.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i3da52405010071fc(cx, fp.wrapping_add(38912), v100, v50, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				v114 = (fp as u64).wrapping_add(35840);
				v115 = (fp as u64).wrapping_add(41984);
				i4cdf4086ec01e68d(cx, fp.wrapping_add(38912), v100, v112, v109, v114.wrapping_sub(v115));
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v122 = (((v110 as u64)) as *const u32).read_unaligned();
				v123 = i3da52405010071fc(cx, fp.wrapping_add(38912), v100, v50, v122);
				v124 = i05fd19f35c72a153(cx, fp.wrapping_add(38912), v100, v103, v109, v91);
				sta_u32_o(add64(v119, cat_w(add_r(v121, mul_r(splat(4u32 as u32), v124)), R([vdupq_n_u32(0); 1]))), v100, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `phase_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa88343e40b6ae0f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v3: R<1>;
	let mut v18: i32;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v173: bool;
	let mut v206: u32;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: u32;
	let mut v186: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v203: u32;
	v3 = k;
	v18 = 0i32;
	v30 = lda_u64(a1, v3);
	v32 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v33 = 4u32.wrapping_mul(a3);
	v37 = lda_u32_o(add64(v30, cat_w(add_r(v32, splat(v33 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v38 = lda_u64(a1, v3);
	v40 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v44 = lda_u32_o(add64(v38, cat_w(add_r(v40, splat(v33 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	(v46, v47, v48) = (0u32, v37, v44);
	'l1: loop {
		'b4: {
			v51 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v46) as u32), a4);
			v53 = clt_r(add_r(splat(v46 as u32), a4), splat(64u32 as u32));
			v54 = v53;
			v55 = and_r(v3, v54);
			v57 = lda_u32(add64(a0, splat64(212u64 as u64)), v55);
			v60 = and_r(v53, clt_r(v51, v57));
			v61 = and_r(v3, v60);
			v62 = bic_r(v3, v60);
			v63 = any(&v61);
			if v63 {
				v65 = lda_u64(a1, v61);
				v67 = lda_u32(add64(a1, splat64(24u64 as u64)), v61);
				v72 = lda_u32(add64(v65, cat_w(add_r(v67, mul_r(splat(4u32 as u32), v51)), R([vdupq_n_u32(0); 1]))), v61);
				v75 = v72;
				break 'b4;
			} else {
				v75 = splat(v18 as u32);
				break 'b4;
			}
		}
		'b9: {
			v76 = bsl_r(v62, splat((0i64 as i32) as u32), v75);
			v78 = cne_r(v76, splat((0i64 as i32) as u32));
			v79 = bic_r(v3, v78);
			v80 = bsl_r(v79, splat(0u32 as u32), splat(1u32 as u32));
			v81 = (fp as u64).wrapping_add(11520);
			v82 = (fp as u64).wrapping_add(17408);
			icabe9f72f5ce9c33(cx, fp.wrapping_add(14336), v3, v80, a4, a5, a6, v81.wrapping_sub(v82));
			v85 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
			v86 = v85;
			v87 = bic_r(v3, v86);
			v88 = bsl_r(v87, splat(0u32 as u32), splat(1u32 as u32));
			v89 = (fp as u64).wrapping_add(12032);
			icabe9f72f5ce9c33(cx, fp.wrapping_add(14336), v3, v88, a4, a5, a6, v89.wrapping_sub(v82));
			v92 = and_r(v3, v78);
			v93 = any(&v92);
			if v93 {
				'b10: {
					v95 = fla((fp as u64).wrapping_add(11520), 8);
					v96 = ld_u32(((fp as u64).wrapping_add(11520)) as *const u8, iota(0), 8);
					v97 = add_r(v47, v96);
					v98 = fla((fp as u64).wrapping_add(12032), 8);
					v99 = ld_u32(((fp as u64).wrapping_add(12032)) as *const u8, iota(0), 8);
					v100 = add_r(v48, v99);
					v101 = lda_u64(a1, v92);
					v102 = lda_u64(a1, v92);
					v104 = lda_u32(add64(a1, splat64(16u64 as u64)), v92);
					v106 = lda_u32(add64(a1, splat64(20u64 as u64)), v92);
					v108 = lda_u32(add64(v102, splat64(16u64 as u64)), v92);
					v110 = cne_r(v108, splat(0u32 as u32));
					v111 = bic_r(v92, v110);
					v112 = bsl_r(v111, v104, v106);
					v117 = lda_u32(add64(v101, cat_w(add_r(v112, mul_r(splat(4u32 as u32), v51)), R([vdupq_n_u32(0); 1]))), v92);
					v118 = lda_u64(a1, v92);
					v120 = lda_u32(add64(a1, splat64(36u64 as u64)), v92);
					v121 = mul_r(splat(4u32 as u32), v97);
					sta_u32(add64(v118, cat_w(add_r(v120, v121), R([vdupq_n_u32(0); 1]))), v92, v117);
					v126 = lda_u64(a1, v92);
					v128 = lda_u32(add64(a1, splat64(40u64 as u64)), v92);
					v131 = add64(v126, cat_w(add_r(v128, v121), R([vdupq_n_u32(0); 1])));
					v132 = bic_r(v92, v86);
					sta_u32(v131, v92, bsl_r(v132, splat(4294967295u32 as u32), splat(1u32 as u32)));
					v135 = lda_u64(a1, v92);
					v137 = lda_u32(add64(a1, splat64(48u64 as u64)), v92);
					sta_u32(add64(v135, cat_w(add_r(v137, v121), R([vdupq_n_u32(0); 1]))), v92, v100);
					v142 = and_r(v92, v86);
					v143 = add64(a0, splat64(184u64 as u64));
					v144 = lda_u64(v143, v142);
					v146 = lda_u32(add64(v144, splat64(12u64 as u64)), v142);
					v149 = and_r(v85, cne_r(v146, splat(0u32 as u32)));
					v150 = and_r(v92, v149);
					v151 = bic_r(v92, v149);
					v152 = any(&v150);
					if v152 {
						v163 = lda_u64(a1, v150);
						v165 = lda_u32(add64(a1, splat64(60u64 as u64)), v150);
						sta_u32(add64(v163, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v100)), R([vdupq_n_u32(0); 1]))), v150, v117);
						break 'b10;
					} else {
						break 'b10;
					}
				}
				v173 = any(&v151);
				if v173 {
					v175 = and_r(v151, v86);
					v176 = any(&v175);
					if v176 {
						v179 = lda_u64(v143, v175);
						v181 = lda_u32(add64(v179, splat64(0u64 as u64)), v175);
						(v184, v185) = (v175, 0u32);
						'l21: loop {
							v186 = any(&v184);
							if v186 {
								v189 = clt_r(splat(v185 as u32), v181);
								v190 = and_r(v184, v189);
								v191 = any(&v190);
								if v191 {
									v195 = lda_u64(add64(a2, splat64(336u64 as u64)), v190);
									v196 = lo::<1, 2>(v195);
									v197 = ifca807dd15447cd6(cx, fp.wrapping_add(14336), v190, a0, v117, splat(v185 as u32));
									v198 = add_r(v196, splat(40u32 as u32));
									v200 = i518cbfeb7a5c6e70(cx, fp.wrapping_add(16384), v190, a2, v198, v100, v185, v197);
									if v191 {
										v203 = v185.wrapping_add(1u32);
										(v184, v185) = (v190, v203);
										continue 'l21;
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
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v155 = fla((fp as u64).wrapping_add(11524), 8);
		v156 = ld_u32(((fp as u64).wrapping_add(11524)) as *const u8, iota(0), 8);
		v157 = add_r(v47, v156);
		v158 = fla((fp as u64).wrapping_add(12036), 8);
		v159 = ld_u32(((fp as u64).wrapping_add(12036)) as *const u8, iota(0), 8);
		v160 = add_r(v48, v159);
		v161 = any(&v3);
		if v161 {
			v206 = v46.wrapping_add(a5);
			if v161 {
				if ((v206 < 64u32)) {
					(v46, v47, v48) = (v206, v157, v160);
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

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaa3b18baf562f64(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v104: u64;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<2>;
	let mut v114: u64;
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
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: R<1>;
	let mut v162: u32;
	let mut v166: R<1>;
	let mut v168: R<2>;
	v11 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(41984);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(25088), v11, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7936), 176);
	v62 = (l64(v61)[first(&v11) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v11, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v11, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v96 = v72.wrapping_add(24u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = i3da52405010071fc(cx, fp.wrapping_add(25088), v11, v57, v97);
			v100 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v101 = i3da52405010071fc(cx, fp.wrapping_add(25088), v11, v57, v100);
			v103 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v104 = v75.wrapping_add(8u64);
			v105 = (((v104 as u64)) as *const u32).read_unaligned();
			v107 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v108 = i3da52405010071fc(cx, fp.wrapping_add(25088), v11, v57, v107);
			v109 = (fp as u64).wrapping_add(19712);
			v110 = (fp as u64).wrapping_add(28672);
			i457f0031d8d30ec0(cx, fp.wrapping_add(25088), v11, v72, v98, v101, 8u32, v103, v105, v108, v109.wrapping_sub(v110));
			v113 = fla((fp as u64).wrapping_add(19712), 56);
			v114 = (l64(v113)[first(&v11) & 7] as u64);
			core::ptr::copy((v114 as u64) as *const u8, (v109 as u64) as *mut u8, 56);
			v118 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v123 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v11, v125);
			v127 = bic_r(v11, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i3da52405010071fc(cx, fp.wrapping_add(25088), v127, v57, v131);
				v134 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = i3da52405010071fc(cx, fp.wrapping_add(25088), v127, v57, v134);
				v136 = v72.wrapping_add(20u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i3da52405010071fc(cx, fp.wrapping_add(25088), v127, v57, v137);
				v139 = (((v75 as u64)) as *const u32).read_unaligned();
				v140 = (((v104 as u64)) as *const u32).read_unaligned();
				v141 = i4b902f51de5eab81(cx, fp.wrapping_add(25088), v127, v132, v138, v135, v118, v139, 3u32, v140);
				v143 = ceq_r(v141, splat(4294967295u32 as u32));
				v144 = and_r(v127, v143);
				v145 = orr_r(v126, v144);
				v146 = bic_r(v127, v145);
				v147 = any(&v146);
				if v147 {
					v151 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v152 = i3da52405010071fc(cx, fp.wrapping_add(25088), v146, v57, v151);
					v154 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v155 = i3da52405010071fc(cx, fp.wrapping_add(25088), v146, v57, v154);
					v156 = (((v136 as u64)) as *const u32).read_unaligned();
					v157 = i3da52405010071fc(cx, fp.wrapping_add(25088), v146, v57, v156);
					v158 = (((v96 as u64)) as *const u32).read_unaligned();
					v159 = i3da52405010071fc(cx, fp.wrapping_add(25088), v146, v57, v158);
					v160 = i141dc73ba73d7d22(cx, fp.wrapping_add(25088), v146, v57, v132, v152, v155, v157, v159, v109, v135, v118, v141, 3u32);
					v162 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v118), splat(3u32 as u32))));
					v168 = add64(splat64(v135 as u64), cat_w(v166, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((v135 as u64))) as *mut u8, v166, 1, v146, orr_r(splat(805306368u32 as u32), v160));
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

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaa9e9f9191dce5e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v17: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v39: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	'b3: {
		v0 = k;
		v14 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 17u32)) {
			v17 = i9e20226809ecdee6(cx, fp.wrapping_add(3072), v0, a0, a1, a2, a3);
			v22 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v24 = clt_r(v17, splat(v22 as u32));
			v25 = bic_r(v0, v24);
			v26 = bsl_r(v25, splat(v22 as u32), v17);
			v39 = v26;
			break 'b3;
		} else {
			v28 = i5adf1c4b97a4d534(cx, fp.wrapping_add(3072), v0, a0, a1, a2, a3);
			v33 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v35 = clt_r(v28, splat(v33 as u32));
			v36 = bic_r(v0, v35);
			v37 = bsl_r(v36, splat(v33 as u32), v28);
			v39 = v37;
			break 'b3;
		}
	}
	return v39;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaf3a5e162e7612c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<1>;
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
	v25 = i30d46f862dc6f224(cx, fp.wrapping_add(3072), v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `seq_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb160033af33db42(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: i64;
	let mut v15: bool;
	let mut v17: bool;
	let mut v20: i64;
	let mut v24: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	'b5: {
		v1 = k;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = i16d002d14d2a57ca(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v15 = (v9 == 0u32);
		if v15 {
			'b6: {
				v17 = (v11 >= 3u32);
				if v17 {
					v24 = v15;
					break 'b6;
				} else {
					v24 = v17;
					break 'b6;
				}
			}
			'b9: {
				if v24 {
					v27 = id133230c8579c9da(cx, fp.wrapping_add(27648), v1, a0, v13.wrapping_add(a2), 0u32);
					v30 = v27;
					break 'b9;
				} else {
					v30 = (0i64 as i64);
					break 'b9;
				}
			}
			v31 = i42306959feecf751(cx, fp.wrapping_add(13824), v1, v11, v14, v30);
			v20 = v31;
			break 'b5;
		} else {
			v20 = v14;
			break 'b5;
		}
	}
	return v20;
}

/// `wv_gscan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb25dc57210bd63c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v6: R<1>;
	let mut v70: u32;
	let mut v24: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: i64;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v67: i64;
	let mut v77: u32;
	let mut v82: u32;
	let mut v83: u32;
	'b3: {
		v6 = k;
		if ((a3 == 4294967295u32)) {
			v70 = 0u32;
			break 'b3;
		} else {
			v24 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v31 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v24.wrapping_mul(a2).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v31 != 1610612737u32)) {
				v70 = 0u32;
				break 'b3;
			} else {
				v36 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v38 = 384u32.wrapping_add(16u32.wrapping_mul(v36));
				v40 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v43 = v38.wrapping_add(8u32.wrapping_mul(v40).wrapping_mul(a3));
				v48 = (((a0.wrapping_add(((v43.wrapping_add(8u32.wrapping_mul(a4)) as u64))) as u64)) as *const i64).read_unaligned();
				v49 = 4u32.wrapping_mul(a3);
				v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v49.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v56 = (v55 as u64);
				v62 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v49.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v67 = v48.wrapping_add(((((v56 | (((v62 as u64)).wrapping_shl(32u64 as u32)))) as i64)));
				if ((v48 == v67)) {
					v70 = 0u32;
					break 'b3;
				} else {
					'b10: {
						if ((v48 != (0i64 as i64))) {
							v77 = 1u32;
							break 'b10;
						} else {
							v77 = 0u32;
							break 'b10;
						}
					}
					'b13: {
						if ((v67 != (0i64 as i64))) {
							v82 = 1u32;
							break 'b13;
						} else {
							v82 = 0u32;
							break 'b13;
						}
					}
					v83 = v77.wrapping_add(v82);
					v70 = v83;
					break 'b3;
				}
			}
		}
	}
	return v70;
}

/// `wv_xtrace`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb7310daf3a871e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v98: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v217: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v262: R<2>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v275: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v302: R<2>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v17 = 0i64;
		v32 = (l64(a0)[first(&v3) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = and_r(a2, splat(255u32 as u32));
				v40 = and_r(R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
				v42 = and_r(R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
				v44 = ceq_r(v42, splat(253u32 as u32));
				v45 = and_r(v3, v44);
				v46 = any(&v45);
				if v46 {
					v53 = lda_u64(add64(a0, splat64(224u64 as u64)), v45);
					v54 = add64(a0, splat64(192u64 as u64));
					v55 = lda_u64(v54, v45);
					v56 = lda_u64(v54, v45);
					v57 = add_r(splat(4u32 as u32), v38);
					v59 = lda_u32_o(add64(v56, splat64(324u64 as u64)), v45);
					v66 = lda_u32_o(add64(v55, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v59, a1), v57))), R([vdupq_n_u32(0); 1]))), v45);
					v71 = lda_u64_o(add64(v53, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v66)), R([vdupq_n_u32(0); 1]))), v45);
					v72 = v71;
					(v75, v76) = (v45, v72);
					break 'b6;
				} else {
					(v75, v76) = (v7, splat64(v17 as u64));
					break 'b6;
				}
			}
			v77 = bic_r(v3, v75);
			v78 = any(&v77);
			if v78 {
				'b11: {
					v81 = ceq_r(v42, splat(252u32 as u32));
					v82 = and_r(v77, v81);
					v83 = any(&v82);
					if v83 {
						v86 = add64(a0, splat64(192u64 as u64));
						v87 = lda_u64(v86, v82);
						v88 = lda_u64(v86, v82);
						v89 = add_r(splat(4u32 as u32), v38);
						v91 = lda_u32_o(add64(v88, splat64(324u64 as u64)), v82);
						v98 = lda_u32_o(add64(v87, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v91, a1), v89))), R([vdupq_n_u32(0); 1]))), v82);
						v100 = bsl_w(v82, cat_w(v98, R([vdupq_n_u32(0); 1])), v76);
						v101 = orr_r(v75, v82);
						(v104, v105) = (v101, v100);
						break 'b11;
					} else {
						(v104, v105) = (v75, v76);
						break 'b11;
					}
				}
				v106 = bic_r(v77, v104);
				v107 = any(&v106);
				if v107 {
					'b16: {
						v109 = add64(a0, splat64(176u64 as u64));
						v110 = lda_u64(v109, v106);
						v111 = add64(a0, splat64(192u64 as u64));
						v112 = lda_u64(v111, v106);
						v113 = lda_u64(v111, v106);
						v115 = lda_u32_o(add64(v113, splat64(324u64 as u64)), v106);
						v122 = lda_u32_o(add64(v112, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v115, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v106);
						v123 = ie3126c270062d0e5(cx, fp.wrapping_add(12800), v106, v110, v122, v38);
						v124 = add64(a0, splat64(184u64 as u64));
						v125 = lda_u64(v124, v106);
						v126 = lda_u64(v109, v106);
						v130 = lda_u32_o(add64(v126, cat_w(add_r(v123, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v106);
						v131 = idebbd5fad8a1e61e(cx, fp.wrapping_add(12800), v106, v125, v130);
						v132 = lda_u64(v109, v106);
						v134 = cat_w(add_r(v123, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
						v136 = lda_u32_o(add64(v132, v134), v106);
						v140 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v136.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
						v141 = and_r(v106, v140);
						v142 = bic_r(v106, v140);
						v143 = any(&v141);
						if v143 {
							v146 = lda_u64(v124, v141);
							v148 = i06eb4fff08c6e271(cx, fp.wrapping_add(12800), v141, v146, add64(a0, splat64(200u64 as u64)), v131);
							v151 = v148;
							break 'b16;
						} else {
							v151 = splat(v16 as u32);
							break 'b16;
						}
					}
					'b19: {
						v152 = bsl_r(v142, splat(4294967295u32 as u32), v151);
						v154 = cne_r(v152, splat(4294967295u32 as u32));
						v155 = and_r(v106, v154);
						v156 = any(&v155);
						if v156 {
							v158 = add64(a0, splat64(200u64 as u64));
							v159 = fla((fp as u64).wrapping_add(18432), 56);
							cpy(at((fp as u64).wrapping_add(18432), iota(0), 56), l64(v158), &v155, 56);
							v161 = ld_u64(((fp as u64).wrapping_add(18432)) as *const u8, iota(0), 56);
							v162 = fla((fp as u64).wrapping_add(18464), 56);
							v163 = ld_u32(((fp as u64).wrapping_add(18464)) as *const u8, iota(0), 56);
							v168 = lda_u32_o(add64(v161, mul64(cat_w(add_r(v163, v152), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v155);
							v169 = i1a9b9e697edaab4d(cx, fp.wrapping_add(20992), v155, a0, v168);
							v170 = lda_u64(v111, v155);
							v171 = lda_u64(v111, v155);
							v172 = add_r(splat(4u32 as u32), v38);
							v174 = lda_u32_o(add64(v171, splat64(324u64 as u64)), v155);
							v181 = lda_u32_o(add64(v170, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v174, a1), v172))), R([vdupq_n_u32(0); 1]))), v155);
							v182 = ie0d6af2f688b4a7e(cx, fp.wrapping_add(12800), v155, v169, v181, v40);
							v183 = bsl_w(v155, v182, v105);
							v184 = orr_r(v104, v155);
							(v187, v188) = (v184, v183);
							break 'b19;
						} else {
							(v187, v188) = (v104, v105);
							break 'b19;
						}
					}
					v189 = bic_r(v106, v187);
					v190 = any(&v189);
					if v190 {
						'b24: {
							v192 = lda_u64(v111, v189);
							v193 = lda_u64(v111, v189);
							v195 = lda_u32_o(add64(v193, splat64(324u64 as u64)), v189);
							v202 = lda_u32_o(add64(v192, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v195, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v189);
							v203 = v202;
							v204 = lda_u64(v109, v189);
							v206 = lda_u32_o(add64(v204, v134), v189);
							v209 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v206.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
							v210 = v209;
							v211 = and_r(v189, v210);
							v212 = any(&v211);
							if v212 {
								v215 = lda_u64(v109, v211);
								v217 = lda_u32_o(add64(v215, v134), v211);
								v221 = bsl_r(v211, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v217.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), v209);
								v224 = v221;
								break 'b24;
							} else {
								v224 = v209;
								break 'b24;
							}
						}
						'b27: {
							v225 = v224;
							v226 = and_r(v189, v225);
							v228 = bsl_r(v226, sub_r(R([vdupq_n_u32(0); 1]), v203), v203);
							v229 = lda_u64(v111, v189);
							v230 = lda_u64(v111, v189);
							v231 = add_r(splat(4u32 as u32), v38);
							v233 = lda_u32_o(add64(v230, splat64(324u64 as u64)), v189);
							v240 = lda_u32_o(add64(v229, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v233, a1), v231))), R([vdupq_n_u32(0); 1]))), v189);
							v241 = lda_u64(v124, v189);
							v242 = add64(a0, splat64(200u64 as u64));
							v243 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(12800), v189, v241, v242, v131);
							v245 = cne_r(and_r(v240, splat(2147483648u32 as u32)), splat(0u32 as u32));
							v248 = and_r(v245, cne_r(v243, splat(4294967295u32 as u32)));
							v249 = and_r(v189, v248);
							v250 = any(&v249);
							if v250 {
								v252 = ic60c4dae52776258(cx, fp.wrapping_add(12800), v249, a0, v242, v243, v240, v40);
								v253 = bsl_w(v249, v252, v188);
								v254 = orr_r(v187, v249);
								(v257, v258) = (v254, v253);
								break 'b27;
							} else {
								(v257, v258) = (v187, v188);
								break 'b27;
							}
						}
						v259 = bic_r(v189, v257);
						v260 = any(&v259);
						if v260 {
							'b32: {
								v262 = lda_u64(v109, v259);
								v264 = lda_u32_o(add64(v262, v134), v259);
								v266 = cne_r(and_r(v264, splat(536870912u32 as u32)), splat(0u32 as u32));
								v270 = and_r(v266, cne_r(and_r(v240, splat(1073741824u32 as u32)), splat(0u32 as u32)));
								v271 = and_r(v259, v270);
								v272 = any(&v271);
								if v272 {
									v275 = lda_u64(v109, v271);
									v279 = lda_u32_o(add64(v275, cat_w(add_r(v123, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v271);
									v281 = ceq_r(v40, sub_r(v279, splat(1u32 as u32)));
									v284 = orr_r(v281, ceq_r(v240, splat(2147483647u32 as u32)));
									v285 = and_r(v271, v284);
									v286 = bsl_w(v285, splat64((0i64 as i64) as u64), v258);
									v287 = orr_r(v257, v285);
									v288 = bic_r(v271, v287);
									v290 = bsl_r(v288, sub_r(R([vdupq_n_u32(0); 1]), v228), v228);
									v292 = bsl_r(v288, and_r(v240, splat(1073741823u32 as u32)), v240);
									(v295, v296, v297, v298) = (v287, v290, v292, v286);
									break 'b32;
								} else {
									(v295, v296, v297, v298) = (v257, v228, v240, v258);
									break 'b32;
								}
							}
							v299 = bic_r(v259, v295);
							v300 = any(&v299);
							if v300 {
								v302 = lda_u64(v109, v299);
								v304 = lda_u32_o(add64(v302, v134), v299);
								v307 = i963c4cc828d1f90a(cx, fp.wrapping_add(12800), v299, a0, a1, v131, and_r(R([{ let r = 0usize; vshlq_u32(v304.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), v296);
								v308 = lda_u64(v124, v299);
								v309 = ie899a2b9ed4755a0(cx, fp.wrapping_add(12800), v299, a0, v308, v131, v307, v297, v40);
								v310 = bsl_w(v299, v309, v298);
								v50 = v310;
								break 'b5;
							} else {
								v50 = v298;
								break 'b5;
							}
						} else {
							v50 = v258;
							break 'b5;
						}
					} else {
						v50 = v188;
						break 'b5;
					}
				} else {
					v50 = v105;
					break 'b5;
				}
			} else {
				v50 = v76;
				break 'b5;
			}
		} else {
			v48 = i816cc702174eedc5(cx, fp.wrapping_add(0), v3, v32, a1, a2);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `merge_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb97a10460171406(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	id28291d87949bed3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_stmts_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb9aa13ab34f3140(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i43eaa6f8a25fefaf(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `house_probe_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbae942d9131d72e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v9: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: R<2>;
	let mut v67: u64;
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
	let mut v129: R<1>;
	let mut v156: u32;
	let mut v158: u32;
	let mut v160: u32;
	let mut v165: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v172: R<1>;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v173: u32;
	let mut v191: R<1>;
	let mut v194: u64;
	let mut v195: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: u64;
	let mut v225: u64;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v242: u32;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v249: R<2>;
	let mut v291: R<1>;
	let mut v293: R<2>;
	let mut v294: R<1>;
	let mut v256: u32;
	let mut v264: u32;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v265: u32;
	let mut v266: R<2>;
	let mut v270: u64;
	let mut v304: u32;
	let mut v281: u32;
	v9 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(8704);
	v63 = (fp as u64).wrapping_add(47104);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(30208), v9, v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(8704), 176);
	v67 = (l64(v66)[first(&v9) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = i1589d6829c219f01(cx, fp.wrapping_add(30208), v9, a29);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i31c96e1c255d59d3(cx, fp.wrapping_add(30208), v9, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v60) as u64)));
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
					v100 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
			'b16: {
				v132 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v80 as u64) as *const u8, (v132 as u64) as *mut u8, 144);
				v134 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v62 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
				v137 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v138 = i3da52405010071fc(cx, fp.wrapping_add(36864), v9, v134, v137);
				v139 = (((v80 as u64)) as *const u64).read_unaligned();
				v141 = v138.wrapping_add(((v139 as u64)));
				v143 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = i3da52405010071fc(cx, fp.wrapping_add(30208), v9, v62, v143);
				v146 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = i3da52405010071fc(cx, fp.wrapping_add(30208), v9, v62, v146);
				v149 = (((v141.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v151 = (((v141.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v149 < v151)) {
					v156 = v149;
					break 'b16;
				} else {
					v156 = v151;
					break 'b16;
				}
			}
			'b19: {
				v158 = (((v147.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v160 = (((v147.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v158 < v160)) {
					v165 = v158;
					break 'b19;
				} else {
					v165 = v160;
					break 'b19;
				}
			}
			(v167, v168, v169) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v170 = any(&v167);
					if v170 {
						v176 = clt_r(v168, splat(v156 as u32));
						v177 = and_r(v167, v176);
						v178 = any(&v177);
						if v178 {
							v181 = (fp as u64).wrapping_add(21000);
							v182 = (((v181 as u64)) as *const u32).read_unaligned();
							v183 = i3a3fe4628f0399af(cx, fp.wrapping_add(30208), v177, v62, v144, v147, splat(v165 as u32), v182, v168);
							v184 = v183;
							v185 = bic_r(v177, v184);
							v188 = bsl_r(v177, add_r(v169, bsl_r(v185, splat(0u32 as u32), splat(1u32 as u32))), v169);
							if v178 {
								v191 = add_r(v168, splat(a31 as u32));
								(v167, v168, v169) = (v177, v191, v188);
								continue 'l20;
							} else {
								v172 = v188;
								break 'b25;
							}
						} else {
							v172 = v169;
							break 'b25;
						}
					} else {
						v172 = v169;
						break 'b25;
					}
				}
				'b30: {
					v173 = i8e40625a592b06d0(cx, fp.wrapping_add(30208), v9, v172, a30, a31, a27);
					if v93 {
						v194 = a28.wrapping_add(0u64);
						v195 = i09417a667a5ff2c7(cx, fp.wrapping_add(30208), v92, v147, v173);
						(((v194 as u64)) as *mut u32).write_unaligned(v195);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v201 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v156)) {
					(v204, v205) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v206 = add_r(splat(v204 as u32), a30);
							v207 = clt_r(v206, splat(v156 as u32));
							v208 = v207;
							v209 = and_r(v9, v208);
							v210 = any(&v209);
							if v210 {
								v214 = (fp as u64).wrapping_add(21000);
								v215 = (((v214 as u64)) as *const u32).read_unaligned();
								v216 = i63504f1e1793507a(cx, fp.wrapping_add(30208), v209, v62, v144, v147, v165, v215, v206);
								v217 = bsl_r(v209, v216, v207);
								v220 = v217;
								break 'b36;
							} else {
								v220 = v207;
								break 'b36;
							}
						}
						'b41: {
							v221 = v220;
							v222 = bic_r(v9, v221);
							v223 = bsl_r(v222, splat(0u32 as u32), splat(1u32 as u32));
							v224 = (fp as u64).wrapping_add(28416);
							v225 = (fp as u64).wrapping_add(33280);
							icabe9f72f5ce9c33(cx, fp.wrapping_add(30208), v9, v223, a30, a31, a27, v224.wrapping_sub(v225));
							v228 = cne_r(v223, splat(0u32 as u32));
							v231 = and_r(v228, splat(if ((v201 != 4294967295u32)) { u32::MAX } else { 0 }));
							v232 = and_r(v9, v231);
							v233 = any(&v232);
							if v233 {
								'b43: {
									v235 = add_r(splat(v201 as u32), v205);
									v236 = fla((fp as u64).wrapping_add(28416), 8);
									v237 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v238 = add_r(v235, v237);
									if v233 {
										v242 = 0u32;
										'l42: loop {
											v244 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v206));
											v245 = 8u32.wrapping_mul(v242);
											v246 = add_r(v244, splat(v245 as u32));
											v249 = ld_u64((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v232, v246), 1);
											ifd683aac22982285(cx, fp.wrapping_add(30208), v232, v147, v238, splat(v242 as u32), v249);
											if v233 {
												v256 = v242.wrapping_add(1u32);
												if v233 {
													if ((v256 < 4u32)) {
														v242 = v256;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v233 {
										v264 = 0u32;
										'l53: loop {
											v265 = 4u32.wrapping_add(v264);
											v266 = i15b604dd42a5bc1a(cx, fp.wrapping_add(30208), v232, v141, v206, v264);
											ifd683aac22982285(cx, fp.wrapping_add(30208), v232, v147, v238, splat(v265 as u32), v266);
											if v233 {
												v281 = v264.wrapping_add(1u32);
												if v233 {
													if ((v281 < 3u32)) {
														v264 = v281;
														continue 'l53;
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
									} else {
										break 'b54;
									}
								}
								v270 = (((v147.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(v147 as u64), add64(splat64(v270 as u64), mul64(splat64(4u64 as u64), cat_w(v238, R([vdupq_n_u32(0); 1]))))), v232, splat((1i64 as i32) as u32));
								i3ced287e42d18436(cx, fp.wrapping_add(31744), v232, v147, v238, splat((1i64 as i32) as u32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v210 {
								v291 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v206)), splat(32u32 as u32));
								v293 = add64(splat64(v144 as u64), cat_w(v291, R([vdupq_n_u32(0); 1])));
								v294 = bic_r(v209, v231);
								{ let i = words1(v291); stj_u32(v209, bsl_r(v294, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v144 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v299 = fla((fp as u64).wrapping_add(28420), 8);
						v300 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v301 = add_r(v205, v300);
						v302 = any(&v9);
						if v302 {
							v304 = v204.wrapping_add(a31);
							if v302 {
								if ((v304 < v156)) {
									(v204, v205) = (v304, v301);
									continue 'l33;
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
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbb447d7fe4e35e0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: i64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = ia3704515e25cf298(cx, fp.wrapping_add(7680), v15, a0, a1, a2, v16);
				v20 = i55d2704a3a1bac32(cx, fp.wrapping_add(7680), v15, a3, a4, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < a5)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v2, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `wv_lost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbe744922a39a464(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: bool;
	let mut v28: bool;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i02af931f98c06bb8(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
			v25 = (v24 == 4294967295u32);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v22;
			break 'b3;
		}
	}
	return v28;
}

/// `wave_map_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbfa6479157d13d1(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `delta_sort_again`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc0e475e21441e4d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v19: bool;
	let mut v15: u64;
	let mut v16: u64;
	let mut v24: u32;
	let mut v22: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v32: bool;
	'b3: {
		v2 = k;
		v9 = a0.wrapping_add(((a1 as u64)));
		v10 = (((v9 as u64)) as *const u32).read_unaligned();
		if ((v10 >= a2)) {
			v19 = false;
			break 'b3;
		} else {
			'b6: {
				v15 = 16u64.wrapping_mul(((v10 as u64)));
				v16 = (a2 as u64);
				if ((v15 >= v16)) {
					v24 = a2;
					break 'b6;
				} else {
					v22 = (v15 as u32);
					v24 = v22;
					break 'b6;
				}
			}
			(((v9 as u64)) as *mut u32).write_unaligned(v24);
			v28 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
			v29 = (((v28 as u64)) as *const u32).read_unaligned();
			(((v28 as u64)) as *mut u32).write_unaligned(((v29 ^ 1u32)));
			v32 = (v15 < v16);
			v19 = v32;
			break 'b3;
		}
	}
	return v19;
}

/// `probe_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc12c0f5f8be6385(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v7: R<1>;
	let mut v10: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v110: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v191: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v139: bool;
	let mut v198: bool;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v200: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v134: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v203: R<2>;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v340: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v227: u32;
	let mut v234: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v186: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v236: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v365: bool;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v281: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v268: R<1>;
	let mut v289: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v297: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v307: R<1>;
	let mut v312: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<1>;
	v7 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v27 = (l64(a0)[first(&v7) & 7] as u64);
	v29 = eq64(a0, splat64(v27 as u64));
	v30 = bic_r(v7, v29);
	v31 = (l64(a1)[first(&v7) & 7] as u64);
	v33 = eq64(a1, splat64(v31 as u64));
	v34 = bic_r(v7, v33);
	v35 = orr_r(v30, v34);
	v36 = any(&v35);
	if v36 {
		'b6: {
			v39 = lda_u64(add64(a0, splat64(184u64 as u64)), v7);
			v40 = a1;
			v42 = sub64(v40, v39);
			v44 = lo::<1, 2>(({ let w0 = l64(v42); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
			v45 = add_r(v44, splat(40u32 as u32));
			v49 = lda_u32_o(add64(v39, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
			v50 = add_r(v44, splat(56u32 as u32));
			v54 = lda_u32_o(add64(v39, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
			v55 = add64(a0, splat64(340u64 as u64));
			v58 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v61 = lda_u32_o(add64(v39, cat_w(v45, R([vdupq_n_u32(0); 1]))), v7);
			sta_u32(v55, v7, (lo::<1, 2>(add64(v58, mul64(sx64(v61), splat64((4i64 as i64) as u64))))));
			v68 = cne_r(v54, splat(0u32 as u32));
			v69 = and_r(v7, v68);
			v70 = any(&v69);
			if v70 {
				v76 = cat_w(and_r(v50, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v79 = lda_u32_o(add64(v39, cat_w(v50, R([vdupq_n_u32(0); 1]))), v69);
				v83 = lo::<1, 2>(add64(v76, mul64(sx64(v79), splat64((8i64 as i64) as u64))));
				(v108, v109) = (v69, splat(0u32 as u32));
				'l5: loop {
					'b13: {
						v110 = any(&v108);
						if v110 {
							'b16: {
								v112 = clt_r(v109, v54);
								v113 = v112;
								v114 = and_r(v108, v113);
								v115 = any(&v114);
								if v115 {
									v122 = lda_u64(add64(v39, cat_w(add_r(v83, mul_r(splat(8u32 as u32), v109)), R([vdupq_n_u32(0); 1]))), v114);
									v123 = i86f112cfa8ee7676(cx, fp.wrapping_add(4608), v114, a0, 0u32);
									v125 = bsl_r(v114, lt64s(v122, v123), v112);
									v128 = v125;
									break 'b16;
								} else {
									v128 = v112;
									break 'b16;
								}
							}
							v129 = v128;
							v130 = and_r(v108, v129);
							v131 = any(&v130);
							if v131 {
								v134 = bsl_r(v130, add_r(v109, splat(1u32 as u32)), v109);
								(v108, v109) = (v130, v134);
								continue 'l5;
							} else {
								(v137, v138) = (v69, v109);
								break 'b13;
							}
						} else {
							(v137, v138) = (v69, v109);
							break 'b13;
						}
					}
					'l13: loop {
						'b27: {
							v139 = any(&v137);
							if v139 {
								'b32: {
									v164 = clt_r(v138, v54);
									v165 = v164;
									v166 = and_r(v137, v165);
									v167 = any(&v166);
									if v167 {
										v174 = lda_u64(add64(v39, cat_w(add_r(v83, mul_r(splat(8u32 as u32), v138)), R([vdupq_n_u32(0); 1]))), v166);
										v175 = i86f112cfa8ee7676(cx, fp.wrapping_add(4608), v166, a0, 0u32);
										v177 = bsl_r(v166, eq64(v174, v175), v164);
										v180 = v177;
										break 'b32;
									} else {
										v180 = v164;
										break 'b32;
									}
								}
								v181 = v180;
								v182 = and_r(v137, v181);
								v183 = any(&v182);
								if v183 {
									v186 = bsl_r(v182, add_r(v138, splat(1u32 as u32)), v138);
									(v137, v138) = (v182, v186);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v142 = cgt_r(v109, splat(0u32 as u32));
						v143 = bic_r(v69, v142);
						v147 = mul64(cat_w(bsl_r(v143, splat(0u32 as u32), sub_r(v109, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
						v149 = mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
						v150 = cat_w(v49, R([vdupq_n_u32(0); 1]));
						v152 = lt64(v147, v150);
						v153 = bic_r(v69, v152);
						v156 = bsl_r(v69, bsl_r(v153, v49, (lo::<1, 2>(v147))), splat(0u32 as u32));
						v158 = lt64(v149, v150);
						v159 = bic_r(v69, v158);
						v162 = bsl_r(v69, bsl_r(v159, v49, (lo::<1, 2>(v149))), v49);
						(v86, v87) = (v162, v156);
						break 'b6;
					}
				}
			} else {
				(v86, v87) = (v49, splat(0u32 as u32));
				break 'b6;
			}
		}
		'b15: {
			v89 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v7);
			v90 = add_r(v44, splat(72u32 as u32));
			v94 = lda_u32_o(add64(v39, cat_w(add_r(v90, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
			v95 = cne_r(v94, splat(0u32 as u32));
			v97 = and_r(v95, cle_r(v86, v94));
			v98 = v97;
			v99 = and_r(v7, v98);
			v100 = add64(a0, splat64(304u64 as u64));
			v101 = lda_u32(v100, v99);
			v104 = and_r(v97, cge_r(v101, v89));
			v105 = and_r(v7, v104);
			v106 = any(&v105);
			if v106 {
				(v195, v196, v197) = (v105, 0u32, splat64(2685821657736338717u64 as u64));
				'l14: loop {
					'b30: {
						v198 = any(&v195);
						if v198 {
							v215 = clt_r(splat(v196 as u32), v89);
							v216 = and_r(v195, v215);
							v217 = any(&v216);
							if v217 {
								v220 = i86f112cfa8ee7676(cx, fp.wrapping_add(4608), v216, a0, v196);
								v224 = bsl_w(v216, mul64(eor_r(v197, v220), splat64(15485907386658061715u64 as u64)), v197);
								if v217 {
									v227 = v196.wrapping_add(1u32);
									(v195, v196, v197) = (v216, v227, v224);
									continue 'l14;
								} else {
									v200 = v224;
									break 'b30;
								}
							} else {
								v200 = v197;
								break 'b30;
							}
						} else {
							v200 = v197;
							break 'b30;
						}
					}
					v203 = cat_w(and_r(v90, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v206 = lda_u32_o(add64(v39, cat_w(v90, R([vdupq_n_u32(0); 1]))), v105);
					v210 = lo::<1, 2>(add64(v203, mul64(sx64(v206), splat64((1i64 as i64) as u64))));
					v212 = lo::<1, 2>(shr64(v200, (56u64 as u32) % 64));
					(v230, v231, v232, v233) = (v105, v87, v86, v10);
					'l35: loop {
						'b47: {
							v234 = any(&v230);
							if v234 {
								v239 = clt_r(v231, v86);
								v240 = and_r(v230, v239);
								v241 = any(&v240);
								if v241 {
									'b57: {
										v247 = lda_u8(add64(v39, cat_w(add_r(v210, v231), R([vdupq_n_u32(0); 1]))), v240);
										v249 = ceq_r(v247, v212);
										v250 = v249;
										v251 = and_r(v240, v250);
										v252 = any(&v251);
										if v252 {
											v255 = i876c9d51d26c717e(cx, fp.wrapping_add(4608), v251, a0, v231, v89);
											v257 = bsl_r(v251, ceq_r(v255, splat((0i64 as i32) as u32)), v249);
											v260 = v257;
											break 'b57;
										} else {
											v260 = v249;
											break 'b57;
										}
									}
									v261 = v260;
									v262 = and_r(v240, v261);
									v263 = bsl_r(v262, v231, v232);
									v264 = orr_r(v233, v262);
									v265 = bic_r(v240, v264);
									v266 = any(&v265);
									if v266 {
										v268 = add_r(v231, splat(1u32 as u32));
										(v230, v231, v232, v233) = (v265, v268, v263, v264);
										continue 'l35;
									} else {
										v236 = v263;
										break 'b47;
									}
								} else {
									v236 = v232;
									break 'b47;
								}
							} else {
								v236 = v232;
								break 'b47;
							}
						}
						if v106 {
							'b64: {
								v272 = clt_r(v236, v86);
								v273 = and_r(v105, v272);
								v274 = any(&v273);
								if v274 {
									v277 = add_r(v236, splat(1u32 as u32));
									v278 = bsl_r(v273, v277, v236);
									(v287, v288) = (v273, v278);
									'l63: loop {
										'b71: {
											v289 = any(&v287);
											if v289 {
												v291 = clt_r(v288, v86);
												v292 = v291;
												v293 = and_r(v287, v292);
												v297 = lda_u8(add64(v39, cat_w(add_r(v210, v288), R([vdupq_n_u32(0); 1]))), v293);
												v301 = and_r(v291, ceq_r(v297, v212));
												v302 = and_r(v287, v301);
												v303 = any(&v302);
												if v303 {
													v307 = bsl_r(v302, add_r(v288, splat(1u32 as u32)), v288);
													(v287, v288) = (v302, v307);
													continue 'l63;
												} else {
													(v310, v311) = (v273, v288);
													break 'b71;
												}
											} else {
												(v310, v311) = (v273, v288);
												break 'b71;
											}
										}
										'l71: loop {
											v312 = any(&v310);
											if v312 {
												'b76: {
													v314 = cgt_r(v311, v277);
													v315 = v314;
													v316 = and_r(v310, v315);
													v317 = any(&v316);
													if v317 {
														v321 = i876c9d51d26c717e(cx, fp.wrapping_add(4608), v316, a0, sub_r(v311, splat(1u32 as u32)), v89);
														v323 = bsl_r(v316, cne_r(v321, splat((0i64 as i32) as u32)), v314);
														v326 = v323;
														break 'b76;
													} else {
														v326 = v314;
														break 'b76;
													}
												}
												v327 = v326;
												v328 = and_r(v310, v327);
												v329 = any(&v328);
												if v329 {
													v332 = bsl_r(v328, sub_r(v311, splat(1u32 as u32)), v311);
													(v310, v311) = (v328, v332);
													continue 'l71;
												} else {
													v281 = v311;
													break 'b64;
												}
											} else {
												v281 = v311;
												break 'b64;
											}
										}
									}
								} else {
									v281 = v236;
									break 'b64;
								}
							}
							sta_u32(add64(a0, splat64(328u64 as u64)), v105, v236);
							sta_u32(add64(a0, splat64(332u64 as u64)), v105, v281);
							v191 = v105;
							break 'b15;
						} else {
							v191 = v10;
							break 'b15;
						}
					}
				}
			} else {
				v191 = v10;
				break 'b15;
			}
		}
		v192 = bic_r(v7, v191);
		v193 = any(&v192);
		if v193 {
			(v337, v338, v339) = (v192, v87, v86);
			'l31: loop {
				'b44: {
					v340 = any(&v337);
					if v340 {
						v343 = clt_r(v338, v339);
						v344 = and_r(v337, v343);
						v345 = any(&v344);
						if v345 {
							v350 = add_r(v338, R([{ let r = 0usize; vshlq_u32(sub_r(v339, v338).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
							v351 = lda_u32(v100, v344);
							v352 = i876c9d51d26c717e(cx, fp.wrapping_add(4608), v344, a0, v350, v351);
							v354 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v352.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
							v355 = and_r(v344, v354);
							v356 = bic_r(v344, v354);
							v358 = bsl_r(v355, add_r(v350, splat(1u32 as u32)), v338);
							v359 = bsl_r(v356, v350, v339);
							v360 = bic_r(v344, v191);
							(v337, v338, v339) = (v360, v358, v359);
							continue 'l31;
						} else {
							(v363, v364) = (v192, v338);
							break 'b44;
						}
					} else {
						(v363, v364) = (v192, v338);
						break 'b44;
					}
				}
				'l44: loop {
					'b56: {
						v365 = any(&v363);
						if v365 {
							'b60: {
								v372 = clt_r(v364, v49);
								v373 = v372;
								v374 = and_r(v363, v373);
								v375 = any(&v374);
								if v375 {
									v378 = lda_u32(v100, v374);
									v379 = i876c9d51d26c717e(cx, fp.wrapping_add(4608), v374, a0, v364, v378);
									v381 = bsl_r(v374, ceq_r(v379, splat((0i64 as i32) as u32)), v372);
									v384 = v381;
									break 'b60;
								} else {
									v384 = v372;
									break 'b60;
								}
							}
							v385 = v384;
							v386 = and_r(v363, v385);
							v387 = any(&v386);
							if v387 {
								v390 = bsl_r(v386, add_r(v364, splat(1u32 as u32)), v364);
								v391 = bic_r(v386, v191);
								(v363, v364) = (v391, v390);
								continue 'l44;
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					sta_u32(add64(a0, splat64(328u64 as u64)), v192, v338);
					sta_u32(add64(a0, splat64(332u64 as u64)), v192, v364);
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		ib79cdea04cfd49e4(cx, fp.wrapping_add(0), v7, v27, v31);
		return ;
	}
}

/// `chains_measure_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc387a30a9a92e5c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<2>;
	let mut v105: u64;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7936);
	v48 = (fp as u64).wrapping_add(44544);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27648), v5, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7936), 176);
	v52 = (l64(v51)[first(&v5) & 7] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = i1589d6829c219f01(cx, fp.wrapping_add(27648), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i31c96e1c255d59d3(cx, fp.wrapping_add(27648), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v45) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = (fp as u64).wrapping_add(19968);
				v101 = (fp as u64).wrapping_add(42496);
				i0c73697db03e7cb2(cx, fp.wrapping_add(27648), v97, v47, v65, v100.wrapping_sub(v101));
				v104 = fla((fp as u64).wrapping_add(19968), 216);
				v105 = (l64(v104)[first(&v97) & 7] as u64);
				core::ptr::copy((v105 as u64) as *const u8, (v100 as u64) as *mut u8, 216);
				v108 = (((v62.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v109 = i3da52405010071fc(cx, fp.wrapping_add(27648), v97, v47, v108);
				i6e5eff24ecff1f69(cx, fp.wrapping_add(27648), v97, v100, v109, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `key_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc4be802e8090360(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v23: u64;
	let mut v15: u8;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: bool;
	let mut v27: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a1)) {
			(v10, v11) = (0u32, 0u64);
			'l3: loop {
				v15 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
				v16 = (v15 as u64);
				v20 = (v11 | v16.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32));
				v21 = any(&v1);
				if v21 {
					v27 = v10.wrapping_add(1u32);
					if v21 {
						if ((v27 < a1)) {
							(v10, v11) = (v27, v20);
							continue 'l3;
						} else {
							v23 = v20;
							break 'b4;
						}
					} else {
						v23 = v20;
						break 'b4;
					}
				} else {
					v23 = v20;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return v23;
}


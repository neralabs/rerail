//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd678efe1f38efe3(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v23: i64;
	let mut v24: u64;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v66: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: u64;
	let mut v95: i64;
	let mut v96: R<2>;
	let mut v97: i64;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v92: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v117: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v144: bool;
	let mut v151: R<2>;
	let mut v154: u32;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v186: u64;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v218: R<1>;
	v7 = k;
	v14 = 0u32;
	v23 = 0i64;
	v24 = 0u64;
	v25 = i4f569fe8415ca00c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, a1);
	(v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37) = (v7, splat(0u32 as u32), splat64(v23 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat64(v24 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32));
	'l1: loop {
		v38 = any(&v27);
		if v38 {
			v41 = clt_r(v28, v25);
			v42 = and_r(v27, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v46 = add_r(v28, a3);
					v48 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v49 = (v48 as u32);
					v51 = clt_r(v46, v25);
					v52 = and_r(v42, v51);
					v53 = bic_r(v42, v51);
					v54 = any(&v52);
					if v54 {
						v57 = i7479799bf37b262e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v52, a1, v46, splat(a2 as u32));
						v58 = bsl_w(v52, v57, v29);
						v61 = v58;
						break 'b8;
					} else {
						v61 = v29;
						break 'b8;
					}
				}
				'b11: {
					v62 = bsl_w(v53, splat64((0i64 as i64) as u64), v61);
					v63 = (v49 == 3u32);
					if v63 {
						(v68, v69, v70) = (splat(if v63 { u32::MAX } else { 0 }), v30, v31);
						break 'b11;
					} else {
						'b18: {
							v66 = (v49 == 1u32);
							if v66 {
								'b20: {
									v83 = cge_r(v46, v25);
									v84 = v83;
									v85 = bic_r(v42, v84);
									v86 = any(&v85);
									if v86 {
										v94 = a0.wrapping_add(24u64);
										v95 = (((v94 as u64)) as *const i64).read_unaligned();
										v96 = sub64(v62, splat64(v95 as u64));
										v97 = (((v94 as u64)) as *const i64).read_unaligned();
										v98 = ge64s(v62, splat64(v97 as u64));
										v100 = and_r(v98, ge64s(v96, splat64((0i64 as i64) as u64)));
										v103 = and_r(v100, lt64s(v96, splat64((4096i64 as i64) as u64)));
										v104 = and_r(v85, v103);
										v105 = bic_r(v85, v103);
										v108 = bsl_r(v105, splat(4294967295u32 as u32), bsl_r(v104, (lo::<1, 2>(v96)), v30));
										v109 = bsl_r(v85, v108, v31);
										v111 = bsl_r(v85, cne_r(v109, splat(4294967295u32 as u32)), v83);
										(v114, v115, v116) = (v111, v108, v109);
										break 'b20;
									} else {
										(v114, v115, v116) = (v83, v30, v31);
										break 'b20;
									}
								}
								v117 = bsl_r(v42, v114, splat(if v66 { u32::MAX } else { 0 }));
								(v89, v90, v91) = (v117, v115, v116);
								break 'b18;
							} else {
								(v89, v90, v91) = (splat(if v66 { u32::MAX } else { 0 }), v30, v31);
								break 'b18;
							}
						}
						v92 = bsl_r(v42, v89, splat(if v63 { u32::MAX } else { 0 }));
						(v68, v69, v70) = (v92, v90, v91);
						break 'b11;
					}
				}
				'b19: {
					v71 = v68;
					v72 = and_r(v42, v71);
					v73 = bic_r(v42, v71);
					v75 = bsl_r(v73, splat(0u32 as u32), bsl_r(v72, splat(1u32 as u32), v32));
					v76 = iffef56060c20f5e2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v42, v75, a3, a4, a5);
					v77 = (a5 as i64);
					v79 = ceq_r(a3, splat(0u32 as u32));
					v80 = and_r(v42, v79);
					v81 = any(&v80);
					if v81 {
						((((((v77 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v76);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b25: {
					v127 = ((((((v77 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
					v129 = bsl_r(v42, splat(v127 as u32), v33);
					v131 = cne_r(v129, splat(0u32 as u32));
					v132 = and_r(v42, v131);
					v133 = bic_r(v42, v131);
					v134 = any(&v132);
					if v134 {
						'b26: {
							v136 = and_r(v132, v51);
							v137 = bic_r(v132, v51);
							v138 = any(&v136);
							if v138 {
								v146 = i6a4fa1c6fd5ae66b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v136, a0, v62);
								v147 = bsl_w(v136, v146, v34);
								v150 = v147;
								break 'b26;
							} else {
								v150 = v34;
								break 'b26;
							}
						}
						v151 = bsl_w(v137, splat64(0u64 as u64), v150);
						v154 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v132, (lo::<1, 2>(and_r(v151, splat64(65535u64 as u64)))), a3, a4, a5);
						v157 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v132, (lo::<1, 2>(shr64(v151, (16u64 as u32) % 64))), a3, a4, a5);
						v159 = eq64(v151, splat64(1u64 as u64));
						v160 = and_r(v132, v159);
						v161 = bic_r(v132, v159);
						v163 = bsl_r(v161, splat(0u32 as u32), bsl_r(v160, splat(1u32 as u32), v35));
						v164 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v132, v163, a3, a4, a5);
						v165 = and_r(v132, v79);
						v166 = any(&v165);
						if v166 {
							v168 = sub_r(v25, v28);
							v170 = clt_r(v168, splat(a4 as u32));
							v171 = and_r(v165, v170);
							v172 = bic_r(v165, v170);
							v174 = bsl_r(v172, splat(a4 as u32), bsl_r(v171, v168, v36));
							v175 = cat_w(v174, R([vdupq_n_u32(0); 1]));
							v176 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v176 as u64), v175))[last(&v165)] as u64));
							if ((v49 == 1u32)) {
								v182 = a0.wrapping_add(40u64);
								v183 = (v154 as u64);
								v186 = v183.wrapping_add((((v157 as u64)).wrapping_shl(16u64 as u32)));
								v187 = (((v182 as u64)) as *const u64).read_unaligned();
								(((v182 as u64)) as *mut u64).write_unaligned(v187.wrapping_add(v186));
								v190 = a0.wrapping_add(32u64);
								v191 = (v164 as u64);
								v192 = (((v190 as u64)) as *const u64).read_unaligned();
								(((v190 as u64)) as *mut u64).write_unaligned(v192.wrapping_add(v191));
								(v141, v142, v143) = (v151, v163, v174);
								break 'b25;
							} else {
								(v141, v142, v143) = (v151, v163, v174);
								break 'b25;
							}
						} else {
							(v141, v142, v143) = (v151, v163, v36);
							break 'b25;
						}
					} else {
						(v141, v142, v143) = (v34, v35, v36);
						break 'b25;
					}
				}
				'b33: {
					v144 = any(&v133);
					if v144 {
						v197 = and_r(v133, v79);
						v198 = any(&v197);
						if v198 {
							v206 = clt_r(sub_r(v25, v28), splat(a4 as u32));
							v207 = and_r(v197, v206);
							v208 = bic_r(v197, v206);
							v209 = bsl_r(v207, v25, v37);
							v211 = bsl_r(v208, add_r(v28, splat(a4 as u32)), v209);
							v212 = (words1(v28)[first(&v197) & 7] as u32);
							v213 = (words1(v211)[first(&v197) & 7] as u32);
							i93d5ffdd0753d6a0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v197, a0, a1, a2, v212, v213);
							v201 = v211;
							break 'b33;
						} else {
							v201 = v37;
							break 'b33;
						}
					} else {
						v201 = v37;
						break 'b33;
					}
				}
				if v43 {
					v218 = bsl_r(v42, add_r(v28, splat(a4 as u32)), v28);
					(v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37) = (v42, v218, v62, v69, v70, v75, v129, v141, v142, v143, v201);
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

/// `wave_filter_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd74b63ddc51e852(cx: Cx) {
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
	icc5386070e531182(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_atom`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd899ae78a8f45ef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: i64;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v0 = k;
		v13 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v14 = ibb5d431e5fae2bdd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v13, splat64(a6 as u64));
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
				v23 = cat_w(a2, R([vdupq_n_u32(0); 1]));
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				i4a12878c0a73f44c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = i799c3d3b78c7f4b5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i8b4625554aa87e1b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `intern_hash_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd9442a78e50a76b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v9: u32;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	v1 = k;
	v6 = (cx.fp as u64).wrapping_add(7424);
	core::ptr::copy((a2 as u64) as *const u8, (v6 as u64) as *mut u8, 32);
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, v9);
	v11 = (cx.fp as u64).wrapping_add(7440);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v16 = (((v10.wrapping_add(((v12 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v16;
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdee437233e93eee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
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
								v142 = if6b9d06247bf2689(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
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

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife1f43cf1784de7f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `sk_label_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife6ac61744a9c5a2(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			ia867c0a3bcca229a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = if48e2bf030296a06(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `sk_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife6c623e706fd671(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	v4 = k;
	v14 = lo::<1, 2>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
	v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v4, v14), 4);
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words1(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife7cbb2f1728c2d7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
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
								v142 = ifa4d877277c5fd87(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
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

/// `k0_free_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifec69eacf7d8a035(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	let mut v53: u32;
	let mut v54: bool;
	let mut v57: bool;
	'b3: {
		v1 = k;
		v9 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v10 = (v9 as u32);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (0u32 < a1);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b6: {
		if v23 {
			v28 = (((a0.wrapping_add(((v10.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 == 8u32);
			v32 = v29;
			break 'b6;
		} else {
			v32 = v23;
			break 'b6;
		}
	}
	'b10: {
		if v32 {
			(v13, v14) = (0u32, v10);
			'l9: loop {
				v15 = v13.wrapping_add(1u32);
				v16 = any(&v1);
				if v16 {
					v39 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v16 {
						'b17: {
							v42 = (v39 != 0u32);
							if v42 {
								v45 = (v15 < a1);
								v48 = v45;
								break 'b17;
							} else {
								v48 = v42;
								break 'b17;
							}
						}
						'b20: {
							if v48 {
								v53 = (((a0.wrapping_add(((v39.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v54 = (v53 == 8u32);
								v57 = v54;
								break 'b20;
							} else {
								v57 = v48;
								break 'b20;
							}
						}
						if v57 {
							(v13, v14) = (v15, v39);
							continue 'l9;
						} else {
							v18 = v15;
							break 'b10;
						}
					} else {
						v18 = v15;
						break 'b10;
					}
				} else {
					v18 = v15;
					break 'b10;
				}
			}
		} else {
			v18 = 0u32;
			break 'b10;
		}
	}
	return v18;
}

/// `delta_set_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff045e865c06f23c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff0fb2686738cc2f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	'b3: {
		v2 = k;
		v9 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v10 = fla((cx.fp as u64).wrapping_add(14080), 208);
		ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = fla((cx.fp as u64).wrapping_add(51712), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(51712), &v2, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
		v15 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v20 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v21 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
		v23 = fla((cx.fp as u64).wrapping_add(35328), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(35328), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
		v28 = fla((cx.fp as u64).wrapping_add(25088), 104);
		v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
		v32 = fla((cx.fp as u64).wrapping_add(32256), 64);
		cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
		v34 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
		v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
		v37 = fla((cx.fp as u64).wrapping_add(28416), 104);
		i1a00e0ec928fc01a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v31 as u64), v9, v36);
		v39 = fla((cx.fp as u64).wrapping_add(57856), 104);
		cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(57856), &v2, 104);
		cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(28416), &v2, 104);
		cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
		v43 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = bic_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			v51 = fla((cx.fp as u64).wrapping_add(25168), 104);
			v52 = ld_u32(((cx.fp as u64).wrapping_add(25168)) as *const u8, iota(0), 104);
			v53 = fla((cx.fp as u64).wrapping_add(25176), 104);
			v54 = ld_u32(((cx.fp as u64).wrapping_add(25176)) as *const u8, iota(0), 104);
			v56 = cgt_r(v54, splat(1u32 as u32));
			v57 = and_r(v48, v56);
			v58 = bic_r(v48, v56);
			v59 = ld_u32(((cx.fp as u64).wrapping_add(25176)) as *const u8, iota(0), 104);
			v62 = bsl_r(v48, mul_r(v52, bsl_r(v58, splat(1u32 as u32), v59)), splat(0u32 as u32));
			v65 = v62;
			break 'b3;
		} else {
			v65 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v65;
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff21fdf4b70732af(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v124: u64;
	let mut v126: u32;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: R<1>;
	let mut v183: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(53760);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 168);
				v112 = fla((cx.fp as u64).wrapping_add(25344), 168);
				ibe7f38fe86c92602(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v52, v66, v69);
				v114 = fla((cx.fp as u64).wrapping_add(49664), 168);
				cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(49664), &v99, 168);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(25344), &v99, 168);
				v117 = (cx.fp as u64).wrapping_add(30720);
				v119 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v52, v119);
				v121 = (cx.fp as u64).wrapping_add(37120);
				core::ptr::write_bytes((v121 as u64) as *mut u8, 0, 16);
				(((v121 as u64)) as *mut u64).write_unaligned(v120);
				v124 = (cx.fp as u64).wrapping_add(37128);
				v126 = (((v120.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v124 as u64)) as *mut u32).write_unaligned(v126);
				v128 = (cx.fp as u64).wrapping_add(37888);
				core::ptr::copy((v121 as u64) as *const u8, (v128 as u64) as *mut u8, 16);
				v130 = (cx.fp as u64).wrapping_add(31232);
				core::ptr::copy((v128 as u64) as *const u8, (v130 as u64) as *mut u8, 16);
				core::ptr::copy((v130 as u64) as *const u8, (v117 as u64) as *mut u8, 16);
				v133 = fla((cx.fp as u64).wrapping_add(31744), 56);
				v134 = fla((cx.fp as u64).wrapping_add(33536), 56);
				i3bb82755d2e8a267(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v111, v80);
				v136 = fla((cx.fp as u64).wrapping_add(40448), 56);
				cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(40448), &v99, 56);
				cpyb((cx.fp as u64).wrapping_add(31744), (cx.fp as u64).wrapping_add(33536), &v99, 56);
				v139 = fla((cx.fp as u64).wrapping_add(31792), 56);
				v140 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(31792)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v141 = v140;
				v142 = and_r(v99, v141);
				v143 = any(&v142);
				if v143 {
					v146 = ie40d6187318abc93(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v142, v133);
					v147 = i263e2ffdb41d1e5c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v142, splat64(v117 as u64), v133, v146);
					v148 = bsl_r(v142, v147, splat(0u32 as u32));
					v150 = ceq_r(v148, splat(4294967295u32 as u32));
					v151 = and_r(v142, v150);
					v152 = fla((cx.fp as u64).wrapping_add(31793), 56);
					v153 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(31793)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v154 = v153;
					v155 = bic_r(v151, v154);
					v157 = bsl_r(v151, bsl_r(v155, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v148);
					v160 = v157;
					break 'b13;
				} else {
					v160 = splat(0u32 as u32);
					break 'b13;
				}
			}
			'b16: {
				v161 = fla((cx.fp as u64).wrapping_add(31794), 56);
				v162 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(31794)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v163 = v162;
				v164 = and_r(v99, v163);
				v165 = any(&v164);
				if v165 {
					v167 = add64(v133, splat64(24u64 as u64));
					v168 = ie40d6187318abc93(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v164, v167);
					v169 = i263e2ffdb41d1e5c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v164, splat64(v117 as u64), v167, v168);
					v170 = bsl_r(v164, v169, splat(0u32 as u32));
					v172 = ceq_r(v170, splat(4294967295u32 as u32));
					v173 = and_r(v164, v172);
					v174 = bsl_r(v173, splat(4294967295u32 as u32), v170);
					v177 = v174;
					break 'b16;
				} else {
					v177 = splat(0u32 as u32);
					break 'b16;
				}
			}
			v179 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v52, v179);
			v182 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v80));
			v183 = cat_w(v182, R([vdupq_n_u32(0); 1]));
			{ let i = words1(v182); stj_u32(v99, v160, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			{ let i = words1(v182); stj_u32(v99, v177, |j| ((0u64.wrapping_add(4u64).wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `ch_rules`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffd0a7d5ad5fa38a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0) & 7] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v0);
			v19 = eq64(v17, splat64(18446744073709551615u64 as u64));
			v20 = bic_r(v0, v19);
			v24 = ceq_r(bsl_r(v20, (lo::<1, 2>(v17)), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = lda_u64(a1, v25);
				v34 = eq64(v32, splat64(18446744073709551615u64 as u64));
				v35 = bic_r(v25, v34);
				v38 = ic0d0a2592644b5fa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v25, a0, bsl_r(v35, (lo::<1, 2>(v32)), splat(4294967295u32 as u32)));
				v39 = bsl_r(v25, v38, splat(0u32 as u32));
				v30 = v39;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i3cebabc7793b8f0f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `consolidate_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffe8cda41f8d1661(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	v2 = k;
	v8 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v9 = fla((cx.fp as u64).wrapping_add(14080), 208);
	ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
	v11 = fla((cx.fp as u64).wrapping_add(45056), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v14 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v15 = a1.wrapping_add(4u64);
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
	v18 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v19 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v20 = fla((cx.fp as u64).wrapping_add(22784), 64);
	i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
	v22 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v25 = (((v15 as u64)) as *const u32).read_unaligned();
	v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
	v27 = fla((cx.fp as u64).wrapping_add(25600), 64);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v29 = ld_u64(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 64);
	v31 = lda_u32(add64(v29, splat64(8u64 as u64)), v2);
	v33 = cne_r(v31, splat(0u32 as u32));
	v34 = bic_r(v2, v33);
	v35 = fla((cx.fp as u64).wrapping_add(20748), 64);
	v36 = ld_u32(((cx.fp as u64).wrapping_add(20748)) as *const u8, iota(0), 64);
	return bsl_r(v34, v36, splat(0u32 as u32));
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffef56060c20f5e2(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v24: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v40: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v41: u32;
	let mut v65: R<1>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v11 = and_r(a1, splat(7));
		v12 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v13 = a2.checked_div(8u32).unwrap_or(0);
		if ((v13 <= 1u32)) {
			v16 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v24 = v16;
			break 'b3;
		} else {
			'b6: {
				v18 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v20 = ceq_r(v11, splat(0u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					{ let i = words1(v12); stj_u32(v21, splat(v18 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v34, v35, v36, v37) = (v0, v11, splat(4294967295u32 as u32), splat(v6 as u32));
			'l7: loop {
				'b12: {
					v38 = any(&v34);
					if v38 {
						v45 = clt_r(v35, splat(v13 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							v52 = add64(splat64(a3 as u64), mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v53 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v46, v35), 4);
							v55 = clt_r(v53, v36);
							v56 = and_r(v46, v55);
							v57 = bic_r(v46, v55);
							v58 = ld_u32(base_on(&v56, 0u64.wrapping_add((a3 as u64))), ix_on(v56, v35), 4);
							v60 = bsl_r(v57, v36, bsl_r(v56, v58, v37));
							v61 = bsl_r(v46, v60, v36);
							if v47 {
								v65 = bsl_r(v46, add_r(v35, splat(8u32 as u32)), v35);
								(v34, v35, v36, v37) = (v46, v65, v61, v60);
								continue 'l7;
							} else {
								v40 = v61;
								break 'b12;
							}
						} else {
							v40 = v36;
							break 'b12;
						}
					} else {
						v40 = v36;
						break 'b12;
					}
				}
				v41 = { let v = words1(v40); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v24 = v41;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifffc136f5f4ca9dc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<1>;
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
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v54 as u32)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v22.wrapping_add(((v28 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v36.wrapping_add(((v42 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v56 as u64), |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i52f1e1b1defc0b4c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, splat64(v48 as u64), add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}


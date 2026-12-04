//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_filter_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7736f47408bc7f1(cx: Cx) {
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
	i53f7851eeeb85a0f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia780776e990c4696(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v17: i32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v43: u32;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v81: R<1>;
	let mut v113: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	'b4: {
		v4 = k;
		v10 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = 0i32;
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v19)) {
			(v23, v24) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v25 = i86c156b577987fd8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v24);
				v27 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v23, v25);
				v28 = any(&v4);
				if v28 {
					v43 = v24.wrapping_add(1u32);
					if v28 {
						if ((v43 < v19)) {
							(v23, v24) = (v27, v43);
							continue 'l3;
						} else {
							v30 = v27;
							break 'b4;
						}
					} else {
						v30 = v27;
						break 'b4;
					}
				} else {
					v30 = v27;
					break 'b4;
				}
			}
		} else {
			v30 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v31 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v30, 24301u64);
	v33 = (((v20.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v35 = v20.wrapping_add(((v33 as u64)));
	v37 = (((v20.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v39 = and_r((lo::<1, 2>(v31)), splat(v37 as u32));
	(v51, v52, v53, v54, v55) = (v4, v39, splat(v10 as u32), splat(v17 as u32), v11);
	'l7: loop {
		'b15: {
			v59 = { let a = at(0u64.wrapping_add((v35 as u64)), v52, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v51); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v60 = bsl_r(v51, v59, v53);
			v62 = ceq_r(v60, splat(0u32 as u32));
			v63 = and_r(v51, v62);
			v64 = bsl_r(v63, splat((0i64 as i32) as u32), v54);
			v65 = orr_r(v55, v63);
			v66 = bic_r(v51, v65);
			v67 = any(&v66);
			if v67 {
				(v76, v77, v78) = (v66, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v79 = any(&v76);
						if v79 {
							v88 = and_r(clt_r(v77, splat(v19 as u32)), v78);
							v89 = and_r(v76, v88);
							v90 = any(&v89);
							if v90 {
								v94 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v89, v20, sub_r(v60, splat(1u32 as u32)), v77);
								v95 = i41b58f88f7c1bbc8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v89, a1, a2, v77);
								v97 = bsl_r(v89, eq64(v94, v95), v78);
								v98 = bic_r(v89, v65);
								v99 = any(&v98);
								if v99 {
									v103 = bsl_r(v98, add_r(v77, splat(1u32 as u32)), v77);
									(v76, v77, v78) = (v98, v103, v97);
									continue 'l14;
								} else {
									v81 = v97;
									break 'b22;
								}
							} else {
								v81 = v78;
								break 'b22;
							}
						} else {
							v81 = v78;
							break 'b22;
						}
					}
					v82 = v81;
					v83 = and_r(v66, v82);
					v84 = any(&v83);
					if v84 {
						v106 = i3fc5354a578e16a8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, v20, v52);
						v107 = bsl_r(v83, v106, v64);
						v108 = orr_r(v65, v83);
						(v71, v72) = (v108, v107);
						break 'b15;
					} else {
						(v71, v72) = (v65, v64);
						break 'b15;
					}
				}
			} else {
				(v71, v72) = (v65, v64);
				break 'b15;
			}
		}
		v73 = bic_r(v51, v71);
		v74 = any(&v73);
		if v74 {
			v113 = bsl_r(v73, and_r(add_r(v52, splat(1u32 as u32)), splat(v37 as u32)), v52);
			if v74 {
				(v51, v52, v53, v54, v55) = (v73, v113, v60, v72, v71);
				continue 'l7;
			} else {
				return v72;
			}
		} else {
			return v72;
		}
	}
}

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7b02607a62121a1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v34: R<1>;
	let mut v31: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v39: i64;
	let mut v41: i32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v51: u32;
	let mut v58: bool;
	let mut v85: u16;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v94: bool;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v167: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v156: u64;
	let mut v160: u16;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v81: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v118: bool;
	let mut v173: u32;
	let mut v185: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v214: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	'b3: {
		v8 = k;
		v15 = 0u32;
		v16 = R([vdupq_n_u32(0); 1]);
		v23 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((v23 == v25)) {
			v34 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v31 = (((v26.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			if ((v31 == 0u32)) {
				(v54, v55, v56, v57) = (v8, splat(v25 as u32), splat(v15 as u32), v16);
				'l6: loop {
					'b16: {
						v58 = any(&v54);
						if v58 {
							v66 = clt_r(v55, splat(v23 as u32));
							v67 = and_r(v54, v66);
							v68 = any(&v67);
							if v68 {
								v71 = ibf79e7cec734dec5(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, a0, a1, v55, a2);
								v72 = v71;
								v73 = and_r(v67, v72);
								v74 = bsl_r(v73, v55, v56);
								v75 = orr_r(v57, v73);
								v76 = bic_r(v67, v75);
								v77 = any(&v76);
								if v77 {
									v81 = bsl_r(v76, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v76, v81, v74, v75);
									continue 'l6;
								} else {
									(v60, v61) = (v75, v74);
									break 'b16;
								}
							} else {
								(v60, v61) = (v57, v56);
								break 'b16;
							}
						} else {
							(v60, v61) = (v57, v56);
							break 'b16;
						}
					}
					v62 = bic_r(v8, v60);
					v63 = bsl_r(v62, splat(4294967295u32 as u32), v61);
					v34 = v63;
					break 'b3;
				}
			} else {
				v39 = (((112u32 & ((!7u32)))) as i64);
				v41 = (((v26.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
				v47 = v26.wrapping_add(((((v39.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
				v49 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v51 = (((v47.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v51 != 0u32)) {
					v85 = (((v47.wrapping_add(8u64) as u64)) as *const u16).read_unaligned();
					v86 = (v85 as u32);
					v87 = ib6ad2ba9461ffc3a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, a0, a2, v86);
					(v91, v92, v93) = (v8, splat(v25 as u32), splat(v23 as u32));
					'l11: loop {
						'b25: {
							v94 = any(&v91);
							if v94 {
								v97 = clt_r(v92, v93);
								v98 = and_r(v91, v97);
								v99 = any(&v98);
								if v99 {
									v103 = R(core::array::from_fn(|r| vshlq_u32(add_r(v92, v93).0[r], vdupq_n_s32(-1))));
									v104 = i86c156b577987fd8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v98, a1, v103, v86);
									v106 = lt64s(v104, v87);
									v107 = and_r(v98, v106);
									v108 = bic_r(v98, v106);
									v110 = bsl_r(v107, add_r(v103, splat(1u32 as u32)), v92);
									v111 = bsl_r(v108, v103, v93);
									(v91, v92, v93) = (v98, v110, v111);
									continue 'l11;
								} else {
									(v114, v115, v116, v117) = (v8, v92, splat(v15 as u32), v16);
									break 'b25;
								}
							} else {
								(v114, v115, v116, v117) = (v8, v92, splat(v15 as u32), v16);
								break 'b25;
							}
						}
						'l25: loop {
							'b37: {
								v118 = any(&v114);
								if v118 {
									'b43: {
										v125 = clt_r(v115, splat(v23 as u32));
										v126 = v125;
										v127 = and_r(v114, v126);
										v128 = any(&v127);
										if v128 {
											v131 = i86c156b577987fd8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, a1, v115, v86);
											v133 = bsl_r(v127, eq64(v131, v87), v125);
											v136 = v133;
											break 'b43;
										} else {
											v136 = v125;
											break 'b43;
										}
									}
									v137 = v136;
									v138 = and_r(v114, v137);
									v139 = any(&v138);
									if v139 {
										v141 = ibf79e7cec734dec5(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v138, a0, a1, v115, a2);
										v142 = v141;
										v143 = and_r(v138, v142);
										v144 = bsl_r(v143, v115, v116);
										v145 = orr_r(v117, v143);
										v146 = bic_r(v138, v145);
										v147 = any(&v146);
										if v147 {
											v151 = bsl_r(v146, add_r(v115, splat(1u32 as u32)), v115);
											(v114, v115, v116, v117) = (v146, v151, v144, v145);
											continue 'l25;
										} else {
											(v120, v121) = (v145, v144);
											break 'b37;
										}
									} else {
										(v120, v121) = (v117, v116);
										break 'b37;
									}
								} else {
									(v120, v121) = (v117, v116);
									break 'b37;
								}
							}
							v122 = bic_r(v8, v120);
							v123 = bsl_r(v122, splat(4294967295u32 as u32), v121);
							v34 = v123;
							break 'b3;
						}
					}
				} else {
					'b20: {
						if ((0u32 < v49)) {
							(v154, v155) = (splat64(2611923443488327891u64 as u64), 0u32);
							'l19: loop {
								v156 = v47.wrapping_add(8u64);
								v160 = (((v156.wrapping_add(((2u32.wrapping_mul(v155) as u64))) as u64)) as *const u16).read_unaligned();
								v162 = ib6ad2ba9461ffc3a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, a0, a2, ((v160 as u32)));
								v164 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, v26, 0u32, v154, v162);
								v165 = any(&v8);
								if v165 {
									v173 = v155.wrapping_add(1u32);
									if v165 {
										if ((v173 < v49)) {
											(v154, v155) = (v164, v173);
											continue 'l19;
										} else {
											v167 = v164;
											break 'b20;
										}
									} else {
										v167 = v164;
										break 'b20;
									}
								} else {
									v167 = v164;
									break 'b20;
								}
							}
						} else {
							v167 = splat64(2611923443488327891u64 as u64);
							break 'b20;
						}
					}
					v168 = i2c82f6b30e64313d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, v26, 0u32, 0u32, v167);
					v169 = v168;
					(v181, v182, v183, v184) = (v8, splat(0u32 as u32), splat(v15 as u32), v16);
					'l28: loop {
						'b42: {
							v185 = any(&v181);
							if v185 {
								v192 = v169;
								v195 = clt_r(v182, (lo::<1, 2>(v192)));
								v196 = and_r(v181, v195);
								v197 = any(&v196);
								if v197 {
									v203 = i010226af67a2b257(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v196, v26, 0u32, 0u32, add_r((lo::<1, 2>(shr64(v192, (32u64 as u32) % 64))), v182));
									v204 = ibf79e7cec734dec5(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v196, a0, a1, v203, a2);
									v205 = v204;
									v206 = and_r(v196, v205);
									v207 = bsl_r(v206, v203, v183);
									v208 = orr_r(v184, v206);
									v209 = bic_r(v196, v208);
									v210 = any(&v209);
									if v210 {
										v214 = bsl_r(v209, add_r(v182, splat(1u32 as u32)), v182);
										(v181, v182, v183, v184) = (v209, v214, v207, v208);
										continue 'l28;
									} else {
										(v187, v188) = (v208, v207);
										break 'b42;
									}
								} else {
									(v187, v188) = (v184, v183);
									break 'b42;
								}
							} else {
								(v187, v188) = (v184, v183);
								break 'b42;
							}
						}
						v189 = bic_r(v8, v187);
						v190 = bsl_r(v189, splat(4294967295u32 as u32), v188);
						v34 = v190;
						break 'b3;
					}
				}
			}
		}
	}
	return v34;
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7bcc698afa66a39(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21, v22) = (v0, a1, splat(v5 as u32), splat(v5 as u32), v4);
			'l3: loop {
				'b9: {
					v23 = any(&v18);
					if v23 {
						v29 = cne_r(v19, splat(4294967295u32 as u32));
						v30 = and_r(v18, v29);
						v31 = any(&v30);
						if v31 {
							'b12: {
								v34 = fla(cx.fp as u64 + 6400, 80);
								v35 = fla(cx.fp as u64 + 8960, 80);
								v36 = (l64(a0)[first(&v30)] as u64);
								v38 = eq64(a0, splat64(v36 as u64));
								v39 = bic_r(v30, v38);
								v40 = any(&v39);
								if v40 {
									ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v30, a0, v19);
									v44 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v30, 80);
									break 'b12;
								} else {
									i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v30, v36, v19);
									v48 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v30, 80);
									break 'b12;
								}
							}
							cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v30, 80);
							v52 = fla(cx.fp as u64 + 6444, 80);
							v53 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
							v55 = cge_r(a2, v53);
							v56 = and_r(v30, v55);
							v57 = fla(cx.fp as u64 + 6448, 80);
							v58 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
							v60 = clt_r(a2, v58);
							v61 = and_r(v56, v60);
							v62 = bic_r(v56, v60);
							v64 = bsl_r(v62, splat(4294967295u32 as u32), bsl_r(v61, v19, v20));
							v65 = bsl_r(v56, v64, v21);
							v66 = orr_r(v22, v56);
							v67 = bic_r(v30, v66);
							v68 = fla(cx.fp as u64 + 6452, 80);
							v69 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
							v70 = bsl_r(v67, v69, v19);
							(v18, v19, v20, v21, v22) = (v67, v70, v64, v65, v66);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v25 = bic_r(v0, v22);
				v26 = bsl_r(v25, splat(4294967295u32 as u32), v21);
				v16 = v26;
				break 'b4;
			}
		} else {
			v14 = i63603a72d6505629(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `kill_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7bee0a7db141c85(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v110: R<1>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v85: R<1>;
	'b4: {
		v0 = k;
		v8 = 0u32;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = (l64(a1)[first(&v0)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = mul_r(a4, splat(16u32 as u32));
			v25 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v23); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v23);
			v27 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
			v32 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
			v34 = add_r(v25, sub_r(a5, v27));
			v37 = clt_r(sub_r(a3, v25), v23);
			v38 = bic_r(v0, v37);
			v40 = bsl_r(v38, add_r(v25, v23), a3);
			(v46, v47, v48, v49) = (v0, v25, splat(v8 as u32), v34);
			'l3: loop {
				v50 = any(&v46);
				if v50 {
					v53 = clt_r(v47, v40);
					v54 = and_r(v46, v53);
					v55 = any(&v54);
					if v55 {
						'b12: {
							v59 = ceq_r(v47, v27);
							v60 = and_r(v54, v59);
							v61 = bic_r(v54, v60);
							v62 = any(&v61);
							if v62 {
								v67 = clt_r(sub_r(v40, v47), a4);
								v68 = and_r(v61, v67);
								v69 = bic_r(v61, v67);
								v70 = bsl_r(v68, v40, v48);
								v72 = bsl_r(v69, add_r(v47, a4), v70);
								(v78, v79, v80) = (v61, v47, v72);
								'l11: loop {
									'b19: {
										v81 = any(&v78);
										if v81 {
											v88 = clt_r(v79, v80);
											v89 = and_r(v78, v88);
											v90 = any(&v89);
											if v90 {
												v94 = R(core::array::from_fn(|r| vshlq_u32(add_r(v79, v80).0[r], vdupq_n_s32(-1))));
												v99 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v94)), R([vdupq_n_u32(0); 1]))), v89);
												v100 = i1c1c9051aef0f53a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v89, a0, v99, v32);
												v101 = v100;
												v102 = and_r(v89, v101);
												v103 = bic_r(v89, v101);
												v105 = bsl_r(v102, add_r(v94, splat(1u32 as u32)), v79);
												v106 = bsl_r(v103, v94, v80);
												(v78, v79, v80) = (v89, v105, v106);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v85 = bsl_r(v61, add_r(v49, sub_r(v79, v47)), v49);
									(v75, v76) = (v72, v85);
									break 'b12;
								}
							} else {
								(v75, v76) = (v48, v49);
								break 'b12;
							}
						}
						if v55 {
							v110 = bsl_r(v54, add_r(v47, a4), v47);
							(v46, v47, v48, v49) = (v54, v110, v75, v76);
							continue 'l3;
						} else {
							v44 = v76;
							break 'b4;
						}
					} else {
						v44 = v49;
						break 'b4;
					}
				} else {
					v44 = v49;
					break 'b4;
				}
			}
		} else {
			v42 = i018e66f81b59740a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, v16, a2, a3, a4, a5);
			v44 = v42;
			break 'b4;
		}
	}
	return v44;
}

/// `wave_head_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7c1d09de7ac30e2(cx: Cx) {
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
	icc39a1fa2d350c27(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7ebeb88013c9550(cx: Cx) {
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
	i33e0adb74d5d3cec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8129d3dcf1e557d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = icf5a769297031014(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `sk_label_grow`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia867c0a3bcca229a(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v38: bool;
	let mut v40: u32;
	let mut v48: u32;
	let mut v93: u32;
	let mut v49: u64;
	let mut v52: u64;
	let mut v56: i64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u64;
	let mut v70: u64;
	let mut v94: u64;
	let mut v97: u64;
	let mut v102: bool;
	let mut v77: u32;
	let mut v85: u32;
	let mut v108: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v128: u32;
	let mut v132: i64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v143: u32;
	let mut v148: u64;
	let mut v156: bool;
	let mut v153: bool;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v168: u64;
	let mut v174: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						'b14: {
							v38 = any(&v4);
							if v38 {
								v48 = 0u32;
								'l13: loop {
									v49 = a0.wrapping_add(18768u64);
									v52 = v49.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
									v56 = (((v52.wrapping_add((((v48 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
									v57 = (v56 as u64);
									v58 = a0.wrapping_add(51536u64);
									v59 = 4u32.wrapping_mul(v37);
									v61 = v59.wrapping_add(2u32.wrapping_mul(v48));
									v64 = v58.wrapping_add((((v61 as u64)).wrapping_mul(4u64)));
									(((v64 as u64)) as *mut u32).write_unaligned(((v57 as u32)));
									v70 = v58.wrapping_add((((v61.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v70 as u64)) as *mut u32).write_unaligned(((v57.wrapping_shr(32u64 as u32) as u32)));
									if v38 {
										v77 = v48.wrapping_add(1u32);
										if v38 {
											if ((v77 < 2u32)) {
												v48 = v77;
												continue 'l13;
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
							} else {
								break 'b14;
							}
						}
						if v38 {
							v85 = v37.wrapping_add(1u32);
							if v38 {
								if ((v85 < v23)) {
									v37 = v85;
									continue 'l7;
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
			}
			'b16: {
				v40 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v40 as u64)));
				if ((0u32 < v40)) {
					v93 = 0u32;
					'l15: loop {
						v94 = a0.wrapping_add(18768u64);
						v97 = v94.wrapping_add((((v93 as u64)).wrapping_mul(16u64)));
						(((v97.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v97.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v102 = any(&v4);
						if v102 {
							v108 = v93.wrapping_add(1u32);
							if v102 {
								if ((v108 < v40)) {
									v93 = v108;
									continue 'l15;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
				} else {
					break 'b16;
				}
			}
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v116 = 0u32;
				'l31: loop {
					'b40: {
						v117 = a0.wrapping_add(51536u64);
						v118 = 4u32.wrapping_mul(v116);
						v122 = (((v117.wrapping_add((((v118 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v123 = (v122 as u64);
						v128 = (((v117.wrapping_add((((v118.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v132 = (((v123 | (((v128 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v137 = (((v117.wrapping_add((((v118.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v138 = (v137 as u64);
						v143 = (((v117.wrapping_add((((v118.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v148 = (((((v138 | (((v143 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v132 == (-1i64 as i64))) {
							break 'b40;
						} else {
							v156 = any(&v4);
							if v156 {
								v158 = if48e2bf030296a06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, v132);
								v159 = a0.wrapping_add(18768u64);
								v162 = v159.wrapping_add((((v158 as u64)).wrapping_mul(16u64)));
								(((v162.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v132);
								v165 = v162.wrapping_add(8u64);
								(((v165 as u64)) as *mut i64).write_unaligned(((v148 as i64)));
								v168 = (((v24 as u64)) as *const u64).read_unaligned();
								(((v24 as u64)) as *mut u64).write_unaligned(v168.wrapping_add(1u64));
								break 'b40;
							} else {
								break 'b40;
							}
						}
					}
					v153 = any(&v4);
					if v153 {
						v174 = if any(&v4) { v116.wrapping_add(1u32) } else { v116 };
						if v153 {
							if ((v174 < v23)) {
								v116 = v174;
								continue 'l31;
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

/// `enc_cost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia89b205fa986b57c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `wave_head_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8b62751fc3ace07(cx: Cx) {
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
	ibc952703293a7e92(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8bf704212735f72(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i48ffec78fb75f7da(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `text_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8dceb3d464e1404(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v9: i32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: i32;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v66: R<1>;
	'b5: {
		v0 = k;
		v2 = R([vdupq_n_u32(0); 1]);
		v9 = 0i32;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(36u64 as u64));
				v22 = lda_u32(v21, v0);
				v23 = add64(a0, splat64(32u64 as u64));
				v24 = lda_u32(v23, v0);
				v26 = ceq_r(v22, v24);
				v27 = and_r(v0, v26);
				v28 = any(&v27);
				if v28 {
					v34 = add64(a0, splat64(24u64 as u64));
					v36 = i3acbde4079f80eac(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v27, a0, v34, add64(a0, splat64(28u64 as u64)));
					sta_u32(v23, v27, v36);
					sta_u32(v21, v27, splat(0u32 as u32));
					v39 = lda_u32(v23, v27);
					v41 = ceq_r(v39, splat(0u32 as u32));
					v42 = and_r(v27, v41);
					v43 = bic_r(v27, v42);
					v44 = lda_u32(v23, v43);
					v46 = ceq_r(v44, splat(4294967295u32 as u32));
					v47 = and_r(v43, v46);
					v48 = bsl_r(v47, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v49 = orr_r(v42, v47);
					(v52, v53) = (v49, v48);
					break 'b6;
				} else {
					(v52, v53) = (v2, splat(v9 as u32));
					break 'b6;
				}
			}
			v54 = bic_r(v0, v52);
			v55 = any(&v54);
			if v55 {
				v58 = lda_u32(add64(a0, splat64(28u64 as u64)), v54);
				v59 = lda_u32(v21, v54);
				sta_u32(v21, v54, add_r(v59, splat(1u32 as u32)));
				v66 = bsl_r(v54, and_r(R(core::array::from_fn(|r| vshlq_u32(v58.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v59).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), v53);
				v32 = v66;
				break 'b5;
			} else {
				v32 = v53;
				break 'b5;
			}
		} else {
			v30 = ieeb350b00630e423(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15);
			v32 = splat(v30 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8ec64c0e5ff0367(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v12), 4);
	v17 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `delta_batch_out`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia91e9e7bfe5b3831(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ie09c2592bc0c9afd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `merge_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia974d9b0fd4941c9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = iace2926b171eb513(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `wv_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9898c186307c6bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v25: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v42: bool;
	let mut v40: bool;
	let mut v49: u32;
	let mut v46: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v78: bool;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v110: u32;
	let mut v121: u32;
	let mut v135: u32;
	let mut v133: u32;
	let mut v147: u32;
	let mut v138: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32, a4);
		v35 = a0.wrapping_add(((v33 as u64)));
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v37 = (v36 == 6u32);
		if v37 {
			v42 = v37;
			break 'b3;
		} else {
			v40 = (v36 == 8u32);
			v42 = v40;
			break 'b3;
		}
	}
	'b6: {
		if ((!v42)) {
			v49 = 4294967295u32;
			break 'b6;
		} else {
			v46 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v46 == 8u32)) {
				v49 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v52 = i35d5aa60148313fb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32);
					if ((v52 == 0u32)) {
						v56 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v61 = (((a0.wrapping_add(((v56.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
						v65 = (((a0.wrapping_add(((v61.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v74, v75, v76, v77) = (v2, v65, v13, 4294967295u32);
						break 'b11;
					} else {
						v70 = (((a0.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = i9fd2d26ffd32fd7d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v70);
						if ((v71 == 4294967295u32)) {
							(v74, v75, v76, v77) = (v10, v13, 4294967293u32, v71);
							break 'b11;
						} else {
							v86 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v71).wrapping_add(4u32))) as u64)));
							v87 = (((v86 as u64)) as *const u32).read_unaligned();
							if ((v87 == 4294967295u32)) {
								(v74, v75, v76, v77) = (v10, v13, 4294967293u32, v71);
								break 'b11;
							} else {
								v91 = (((v86 as u64)) as *const u32).read_unaligned();
								(v74, v75, v76, v77) = (v2, v91, v13, v71);
								break 'b11;
							}
						}
					}
				}
				v78 = any(&v74);
				if v78 {
					'b20: {
						if ((v75 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v75.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v78 {
									'b29: {
										if ((v77 != 4294967295u32)) {
											v110 = (((a0.wrapping_add(((v33.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v110 & 16777216u32)) != 0u32)) {
												'b34: {
													v121 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v77).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v121 == 4294967295u32)) {
														v135 = 4294967295u32;
														break 'b34;
													} else {
														v133 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v121).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v135 = v133;
														break 'b34;
													}
												}
												'b37: {
													if ((v135 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v135.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v138 = if any(&v74) { 4294967292u32 } else { v76 };
												v49 = v138;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v78 {
										v147 = if any(&v74) { v75.checked_rem(8u32).unwrap_or(0) } else { v76 };
										v49 = v147;
										break 'b6;
									} else {
										v49 = v76;
										break 'b6;
									}
								} else {
									v49 = v76;
									break 'b6;
								}
							}
						}
					}
					v96 = if any(&v74) { 4294967295u32 } else { v76 };
					v49 = v96;
					break 'b6;
				} else {
					v49 = v76;
					break 'b6;
				}
			}
		}
	}
	return v49;
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9aab43b2745578d(cx: Cx) {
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
	iec4756d892d8a9e2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `seq_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9d19a23a79c49b9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) {
	let mut v0: R<1>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v54: u32;
	let mut v57: u64;
	let mut v65: u64;
	let mut v67: u64;
	'b3: {
		v0 = k;
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		v28 = (cx.fp as u64 + 3840);
		if ((a2 == 0u32)) {
			v33 = 3u32;
			break 'b3;
		} else {
			v33 = 4u32;
			break 'b3;
		}
	}
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v35 = (cx.fp as u64 + 3844);
	(((v35 as u64)) as *mut u32).write_unaligned(a1);
	v37 = (cx.fp as u64 + 3848);
	(((v37 as u64)) as *mut u32).write_unaligned(a2);
	v39 = (cx.fp as u64 + 3852);
	(((v39 as u64)) as *mut u32).write_unaligned(a1);
	v41 = (cx.fp as u64 + 3856);
	(((v41 as u64)) as *mut u32).write_unaligned(0u32);
	v43 = (cx.fp as u64 + 3860);
	v54 = (((v17.wrapping_add(((v21.wrapping_add(v19.wrapping_add(a1).wrapping_mul(v23).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v43 as u64)) as *mut u32).write_unaligned(v54.wrapping_add(a2));
	v57 = (cx.fp as u64 + 3864);
	(((v57 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(2u32.wrapping_mul(a1).wrapping_add(a2).wrapping_mul(v27).wrapping_add(0u32).wrapping_mul(64u32)));
	v65 = (cx.fp as u64 + 3868);
	(((v65 as u64)) as *mut u32).write_unaligned(64u32);
	v67 = (cx.fp as u64 + 5120);
	{ let f = [(v28 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v67 as u64) as *mut u8, 32); }
	return ;
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9db3f06b2d2bf81(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<1>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	if7fbcb8daec84afc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v61);
	return;
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9e798021aaa5fc1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v42: u32;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v92: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<1>;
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
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v211: R<1>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v253: R<2>;
	let mut v254: u64;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v315: u32;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v338: R<1>;
	let mut v340: R<2>;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v351: bool;
	let mut v370: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v359: R<1>;
	let mut v361: R<2>;
	let mut v366: R<1>;
	v12 = k;
	v42 = 0u32;
	v57 = (l64(a3)[first(&v12)] as u64);
	v59 = eq64(a3, splat64(v57 as u64));
	v60 = bic_r(v12, v59);
	v61 = any(&v60);
	if v61 {
		v63 = (cx.fp as u64 + 7936);
		v64 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v66 = (cx.fp as u64 + 41984);
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v64 as u64) as *mut u8, 176); }
		{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v63 as u64) as *mut u8, 176); }
		v69 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
		v71 = ceq_r(v69, splat(4294967295u32 as u32));
		v72 = and_r(v12, v71);
		v73 = bic_r(v12, v72);
		v74 = any(&v73);
		if v74 {
			'b7: {
				v78 = (words1(v69)[first(&v73)] as u32);
				v79 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v73, a5, a3, v78);
				v81 = lda_u32(add64(a3, splat64(12u64 as u64)), v73);
				v86 = bsl_w(v73, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v69, v81), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v88 = lda_u32(add64(a3, splat64(16u64 as u64)), v73);
				v92 = bsl_w(v73, add64(splat64(a2 as u64), cat_w(mul_r(v69, v88), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v98 = mul64(cat_w(mul_r(v69, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v100 = bsl_w(v73, add64(splat64(a4 as u64), v98), splat64(a4 as u64));
				v102 = bsl_w(v73, add64(splat64(a5 as u64), v98), splat64(a5 as u64));
				v105 = add_r(mul_r(sub_r(splat(a27 as u32), v79), splat(8u32 as u32)), a28);
				v106 = lda_u32(a3, v73);
				v111 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(0u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v73);
				v112 = cge_r(v105, v111);
				v113 = v112;
				v114 = bic_r(v73, v113);
				v115 = any(&v114);
				if v115 {
					v119 = lda_u32(add64(v102, splat64(360u64 as u64)), v114);
					v120 = cne_r(v119, splat(0u32 as u32));
					v121 = v120;
					v122 = bic_r(v114, v121);
					v124 = lda_u32(add64(v102, splat64(364u64 as u64)), v122);
					v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v112);
					v130 = v127;
					break 'b7;
				} else {
					v130 = v112;
					break 'b7;
				}
			}
			v131 = v130;
			v132 = and_r(v73, v131);
			v133 = orr_r(v72, v132);
			v134 = bic_r(v73, v133);
			v135 = any(&v134);
			if v135 {
				v138 = lda_u32(add64(v86, splat64(0u64 as u64)), v134);
				v139 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v138);
				v141 = lda_u32(add64(v86, splat64(4u64 as u64)), v134);
				v142 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v141);
				v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v134);
				v146 = lda_u32(add64(v139, splat64(496u64 as u64)), v134);
				v147 = add_r(splat(4u32 as u32), v146);
				v148 = lda_u32(v92, v134);
				(v151, v152, v153, v154, v155, v156, v157) = (v134, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v158 = any(&v151);
						if v158 {
							v165 = clt_r(v152, v144);
							v166 = and_r(v151, v165);
							v167 = any(&v166);
							if v167 {
								'b20: {
									v171 = lda_u32(add64(v142, splat64(324u64 as u64)), v166);
									v172 = bsl_r(v166, v171, v153);
									v177 = bsl_r(v166, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v172, v152), splat(3u32 as u32)))), v154);
									v180 = lda_u32(add64(v142, cat_w(v177, R([vdupq_n_u32(0); 1]))), v166);
									v183 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v180.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
									v184 = and_r(v166, v183);
									v185 = bic_r(v166, v184);
									v186 = bic_r(v185, v133);
									v187 = any(&v186);
									if v187 {
										v190 = (words1(v148)[first(&v186)] as u32);
										v191 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v186, v139, v142, v152, v190);
										v192 = v191;
										v193 = and_r(v186, v192);
										v194 = bic_r(v186, v192);
										v195 = and_r(v180, splat(268435455u32 as u32));
										v197 = bsl_r(v193, add_r(v155, v195), v155);
										v199 = bsl_r(v194, add_r(v156, v195), v156);
										v201 = bsl_r(v194, add_r(v157, splat(1u32 as u32)), v157);
										(v204, v205, v206) = (v197, v199, v201);
										break 'b20;
									} else {
										(v204, v205, v206) = (v155, v156, v157);
										break 'b20;
									}
								}
								v207 = bic_r(v166, v133);
								v208 = any(&v207);
								if v208 {
									v211 = bsl_r(v207, add_r(v152, splat(1u32 as u32)), v152);
									(v151, v152, v153, v154, v155, v156, v157) = (v207, v211, v172, v177, v204, v205, v206);
									continue 'l10;
								} else {
									(v160, v161, v162) = (v205, v204, v206);
									break 'b15;
								}
							} else {
								(v160, v161, v162) = (v156, v155, v157);
								break 'b15;
							}
						} else {
							(v160, v161, v162) = (v156, v155, v157);
							break 'b15;
						}
					}
					if v135 {
						'b25: {
							v215 = lda_u32(add64(v92, splat64(4u64 as u64)), v134);
							v217 = cne_r(v215, splat(0u32 as u32));
							v218 = bic_r(v134, v217);
							v219 = any(&v218);
							if v219 {
								v223 = lda_u32(add64(v86, splat64(16u64 as u64)), v218);
								v224 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v218, v63, v223);
								v226 = lda_u32(add64(v224, splat64(320u64 as u64)), v218);
								v227 = bsl_r(v218, v226, splat(0u32 as u32));
								v230 = v227;
								break 'b25;
							} else {
								v230 = splat(0u32 as u32);
								break 'b25;
							}
						}
						v231 = add64(v86, splat64(28u64 as u64));
						v232 = lda_u32(v231, v134);
						v233 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v232);
						v235 = lda_u32(add64(v233, splat64(320u64 as u64)), v134);
						v236 = mul_r(splat(4u32 as u32), v147);
						v240 = cat_w(add_r(splat(384u32 as u32), mul_r(v236, add_r(v230, v160))), R([vdupq_n_u32(0); 1]));
						v241 = (l64(v102)[first(&v134)] as u64);
						v242 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v241, 4u32, v240);
						v244 = ceq_r(v242, R([vdupq_n_u32(0); 1]));
						v245 = and_r(v134, v244);
						v246 = orr_r(v133, v245);
						v247 = bic_r(v134, v246);
						v248 = any(&v247);
						if v248 {
							v253 = cat_w(add_r(splat(384u32 as u32), mul_r(v236, add_r(v235, v161))), R([vdupq_n_u32(0); 1]));
							v254 = (l64(v102)[first(&v247)] as u64);
							v255 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v254, 7u32, v253);
							v257 = ceq_r(v255, R([vdupq_n_u32(0); 1]));
							v258 = and_r(v247, v257);
							v259 = orr_r(v246, v258);
							v260 = bic_r(v247, v259);
							v261 = any(&v260);
							if v261 {
								v265 = lda_u32(add64(v86, splat64(16u64 as u64)), v260);
								v266 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v265);
								v267 = lda_u32(v231, v260);
								v268 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v267);
								v270 = lda_u32(add64(v86, splat64(24u64 as u64)), v260);
								v271 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v270);
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283) = (v260, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), v235, splat(v42 as u32), splat(v42 as u32), v230);
								'l30: loop {
									'b35: {
										v284 = any(&v274);
										if v284 {
											v290 = clt_r(v275, v144);
											v291 = and_r(v274, v290);
											v292 = any(&v291);
											if v292 {
												'b42: {
													v295 = add64(v142, splat64(324u64 as u64));
													v296 = lda_u32(v295, v291);
													v297 = bsl_r(v291, v296, v276);
													v302 = bsl_r(v291, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v297, v275), splat(3u32 as u32)))), v277);
													v305 = lda_u32(add64(v142, cat_w(v302, R([vdupq_n_u32(0); 1]))), v291);
													v308 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v305.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
													v309 = and_r(v291, v308);
													v310 = bic_r(v291, v309);
													v311 = bic_r(v310, v259);
													v312 = any(&v311);
													if v312 {
														'b43: {
															v315 = (words1(v148)[first(&v311)] as u32);
															v316 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v311, v139, v142, v275, v315);
															v317 = v316;
															v318 = and_r(v311, v317);
															v319 = bic_r(v311, v317);
															v320 = any(&v318);
															if v320 {
																v332 = lda_u32(v295, v318);
																v333 = bsl_r(v318, v332, v278);
																v338 = bsl_r(v318, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v333, v275), splat(3u32 as u32)))), v279);
																v340 = add64(v142, cat_w(v338, R([vdupq_n_u32(0); 1])));
																sta_u32(v340, v318, orr_r(splat(805306368u32 as u32), v280));
																v345 = bsl_r(v318, add_r(v280, and_r(v305, splat(268435455u32 as u32))), v280);
																(v348, v349, v350) = (v333, v338, v345);
																break 'b43;
															} else {
																(v348, v349, v350) = (v278, v279, v280);
																break 'b43;
															}
														}
														v351 = any(&v319);
														if v351 {
															v353 = lda_u32(v295, v319);
															v354 = bsl_r(v319, v353, v281);
															v359 = bsl_r(v319, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v354, v275), splat(3u32 as u32)))), v282);
															v361 = add64(v142, cat_w(v359, R([vdupq_n_u32(0); 1])));
															sta_u32(v361, v319, orr_r(splat(805306368u32 as u32), v283));
															v366 = bsl_r(v319, add_r(v283, and_r(v305, splat(268435455u32 as u32))), v283);
															(v323, v324, v325, v326, v327, v328) = (v348, v349, v350, v354, v359, v366);
															break 'b42;
														} else {
															(v323, v324, v325, v326, v327, v328) = (v348, v349, v350, v281, v282, v283);
															break 'b42;
														}
													} else {
														(v323, v324, v325, v326, v327, v328) = (v278, v279, v280, v281, v282, v283);
														break 'b42;
													}
												}
												v329 = bic_r(v291, v259);
												v330 = any(&v329);
												if v330 {
													v370 = bsl_r(v329, add_r(v275, splat(1u32 as u32)), v275);
													(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283) = (v329, v370, v297, v302, v323, v324, v325, v326, v327, v328);
													continue 'l30;
												} else {
													(v286, v287) = (v328, v325);
													break 'b35;
												}
											} else {
												(v286, v287) = (v283, v280);
												break 'b35;
											}
										} else {
											(v286, v287) = (v283, v280);
											break 'b35;
										}
									}
									if v261 {
										sta_u32(add64(v266, splat64(320u64 as u64)), v260, v286);
										sta_u32(add64(v266, splat64(324u64 as u64)), v260, v147);
										sta_u32(add64(v268, splat64(320u64 as u64)), v260, v287);
										sta_u32(add64(v268, splat64(324u64 as u64)), v260, v147);
										v381 = add64(v271, splat64(336u64 as u64));
										v382 = cat_w(v162, R([vdupq_n_u32(0); 1]));
										v383 = lda_u64(v381, v260);
										sta_u64(v381, v260, add64(v383, v382));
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
		i0dcd67b12d82b1f7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, a0, a1, a2, v57, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_value`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa05333ab5c3fbaa(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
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
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v1)] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = and_r(a5, splat(255u32 as u32));
			v33 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v35 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v37 = ceq_r(v33, splat(255u32 as u32));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v46 = ceq_r(v33, splat(6u32 as u32));
					v49 = orr_r(v46, ceq_r(v31, splat(255u32 as u32)));
					v50 = bic_r(v39, v49);
					v51 = any(&v50);
					if v51 {
						v54 = add_r(splat(4u32 as u32), v31);
						v56 = lda_u32(add64(a3, splat64(324u64 as u64)), v50);
						v63 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v56, a4), v54))), R([vdupq_n_u32(0); 1]))), v50);
						v64 = bsl_r(v50, v63, splat(0u32 as u32));
						v67 = v64;
						break 'b8;
					} else {
						v67 = splat(0u32 as u32);
						break 'b8;
					}
				}
				v68 = i885e986701d96cf8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a1, a2, v33, v67, v35);
				v69 = bsl_w(v39, v68, a2);
				v44 = v69;
				break 'b5;
			} else {
				v44 = a2;
				break 'b5;
			}
		} else {
			v42 = i851f4fa028a08779(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, a2, v24, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `k0_relation`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa4056e918714fde(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = i501e8cab84a03f87(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v8, v6);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `sw_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa5b5fe0fa022755(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v9: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	'b3: {
		v9 = k;
		v28 = fla(cx.fp as u64 + 7168, 104);
		{ let i = words1(iota(0)); stj_u64(v9, a0, |j| (((cx.fp as u64 + 7168)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
		v30 = fla(cx.fp as u64 + 10496, 216);
		v31 = fla(cx.fp as u64 + 17408, 216);
		v32 = (l64(a1)[first(&v9)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v9, v34);
		v36 = any(&v35);
		if v36 {
			i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, a1);
			v39 = fla(cx.fp as u64 + 44544, 216);
			cpy(at((cx.fp as u64 + 17408), iota(0), 216), at((cx.fp as u64 + 44544), iota(0), 216), &v9, 216);
			break 'b3;
		} else {
			i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, v32);
			v43 = fla(cx.fp as u64 + 44544, 216);
			cpy(at((cx.fp as u64 + 17408), iota(0), 216), at((cx.fp as u64 + 44544), iota(0), 216), &v9, 216);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 10496), iota(0), 216), at((cx.fp as u64 + 17408), iota(0), 216), &v9, 216);
	v48 = lda_u32(add64(a1, splat64(204u64 as u64)), v9);
	v49 = ld_u32(((cx.fp as u64 + 10496)) as *const u8, iota(0), 216);
	v50 = fla(cx.fp as u64 + 10504, 216);
	v51 = ld_u32(((cx.fp as u64 + 10504)) as *const u8, iota(0), 216);
	v53 = mul_r(add_r(v49, v51), a2);
	v54 = (!63u32);
	v56 = ((383u32 & v54)).wrapping_add(4194304u32);
	v59 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v48, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v60 = fla(cx.fp as u64 + 7176, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v65 = and_r(add_r(add_r(splat(v56 as u32), mul_r(splat(8u32 as u32), v48)), splat(63u32 as u32)), splat(v54 as u32));
	v66 = fla(cx.fp as u64 + 7180, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v65, |j| (((cx.fp as u64 + 7180)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = and_r(add_r(add_r(v65, mul_r(splat(8u32 as u32), add_r(v59, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v73 = fla(cx.fp as u64 + 7184, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v72, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = and_r(add_r(add_r(v72, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v54 as u32));
	v82 = fla(cx.fp as u64 + 7188, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v81, |j| (((cx.fp as u64 + 7188)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v87 = and_r(add_r(add_r(v81, mul_r(splat(8u32 as u32), v53)), splat(63u32 as u32)), splat(v54 as u32));
	v88 = fla(cx.fp as u64 + 7192, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v87, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v90 = mul_r(splat(4u32 as u32), v53);
	v93 = and_r(add_r(add_r(v87, v90), splat(63u32 as u32)), splat(v54 as u32));
	v94 = fla(cx.fp as u64 + 7196, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v93, |j| (((cx.fp as u64 + 7196)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v98 = and_r(add_r(add_r(v93, v90), splat(63u32 as u32)), splat(v54 as u32));
	v99 = fla(cx.fp as u64 + 7232, 104);
	{ let i = words1(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64 + 7232)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v101 = fla(cx.fp as u64 + 7236, 104);
	v102 = add64(a1, splat64(184u64 as u64));
	v103 = lda_u64(v102, v9);
	v105 = lda_u32(add64(v103, splat64(0u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64 + 7236)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla(cx.fp as u64 + 7240, 104);
	v108 = lda_u64(v102, v9);
	v110 = lda_u32(add64(v108, splat64(12u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v110, |j| (((cx.fp as u64 + 7240)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v112 = fla(cx.fp as u64 + 7244, 104);
	v113 = fla(cx.fp as u64 + 10508, 216);
	v114 = ld_u32(((cx.fp as u64 + 10508)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v114, |j| (((cx.fp as u64 + 7244)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v116 = fla(cx.fp as u64 + 7248, 104);
	v117 = ld_u32(((cx.fp as u64 + 10504)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v117, |j| (((cx.fp as u64 + 7248)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v119 = fla(cx.fp as u64 + 7252, 104);
	v120 = ld_u32(((cx.fp as u64 + 10496)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v120, |j| (((cx.fp as u64 + 7252)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v122 = fla(cx.fp as u64 + 7256, 104);
	v123 = add_r(a2, splat(128u32 as u32));
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v123, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7256)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v127 = fla(cx.fp as u64 + 7260, 104);
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7260)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v130 = fla(cx.fp as u64 + 7264, 104);
	v131 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v133 = ceq_r(v131, splat(2u32 as u32));
	v134 = bic_r(v9, v133);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v134, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 7264)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v140 = fla(cx.fp as u64 + 7268, 104);
	v141 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v143 = ceq_r(v141, splat(0u32 as u32));
	v144 = bic_r(v9, v143);
	v145 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v146 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v144, add_r(v145, mul_r(splat(2u32 as u32), v146)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 7268)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v151 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v153 = ceq_r(v151, splat(2u32 as u32));
	v154 = and_r(v9, v153);
	v155 = bic_r(v9, v153);
	v156 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(2u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v159 = mul_r(v157, v158);
	v160 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v161 = mul_r(splat(4u32 as u32), v160);
	v162 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v165 = bsl_r(v155, add_r(v161, mul_r(splat(6u32 as u32), v162)), v159);
	v166 = fla(cx.fp as u64 + 7204, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v98, |j| (((cx.fp as u64 + 7204)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v168 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v169 = mul_r(splat(384u32 as u32), v168);
	v170 = ld_u32(((cx.fp as u64 + 7256)) as *const u8, iota(0), 104);
	v174 = and_r(add_r(add_r(v98, mul_r(v169, v170)), splat(63u32 as u32)), splat(v54 as u32));
	v175 = fla(cx.fp as u64 + 7208, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v174, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v177 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v178 = mul_r(splat(768u32 as u32), v177);
	v179 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v183 = and_r(add_r(add_r(v174, mul_r(v178, v179)), splat(63u32 as u32)), splat(v54 as u32));
	v184 = fla(cx.fp as u64 + 7212, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v183, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v186 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v187 = mul_r(splat(128u32 as u32), v186);
	v188 = ld_u32(((cx.fp as u64 + 7260)) as *const u8, iota(0), 104);
	v192 = and_r(add_r(add_r(v183, mul_r(v187, v188)), splat(63u32 as u32)), splat(v54 as u32));
	v193 = fla(cx.fp as u64 + 7216, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v192, |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v195 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v199 = and_r(add_r(add_r(v192, mul_r(splat(256u32 as u32), v195)), splat(63u32 as u32)), splat(v54 as u32));
	v200 = fla(cx.fp as u64 + 7220, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v199, |j| (((cx.fp as u64 + 7220)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v202 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v203 = mul_r(splat(4u32 as u32), v202);
	v208 = and_r(add_r(add_r(v199, mul_r(v203, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v209 = fla(cx.fp as u64 + 7224, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v208, |j| (((cx.fp as u64 + 7224)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v211 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v216 = and_r(add_r(add_r(v208, mul_r(mul_r(splat(8u32 as u32), v211), a2)), splat(63u32 as u32)), splat(v54 as u32));
	v217 = fla(cx.fp as u64 + 7228, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v216, |j| (((cx.fp as u64 + 7228)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v219 = add_r(v216, splat(64u32 as u32));
	v223 = and_r(add_r(add_r(v219, mul_r(splat(32u32 as u32), v165)), splat(63u32 as u32)), splat(v54 as u32));
	v224 = fla(cx.fp as u64 + 7200, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v223, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v226 = fla(cx.fp as u64 + 25600, 104);
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 7168), iota(0), 104), &v9, 104);
	return ;
}

/// `wv_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa7340b2f19bd526(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	'b5: {
		v2 = k;
		v19 = cle_r(a1, splat(1u32 as u32));
		v20 = and_r(v2, v19);
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v25 = ceq_r(a1, splat(2u32 as u32));
				v26 = and_r(v21, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v32 = ia53a539db4d0c20a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v26, a0, a2);
						v36 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v32, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
						v37 = v36;
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v47 = ie49a829aefd06bca(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v38, a0, a2);
							v49 = bsl_r(v38, cne_r(v47, splat(4294967295u32 as u32)), v36);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v36;
							break 'b9;
						}
					}
					v53 = bsl_r(v26, v52, splat(if true { u32::MAX } else { 0 }));
					v54 = orr_r(v20, v26);
					(v42, v43) = (v54, v53);
					break 'b8;
				} else {
					(v42, v43) = (v20, splat(if true { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v44 = bic_r(v21, v42);
			v45 = any(&v44);
			if v45 {
				'b16: {
					v57 = ceq_r(a1, splat(3u32 as u32));
					v58 = and_r(v44, v57);
					v59 = any(&v58);
					if v59 {
						'b17: {
							v62 = i05f5508fec541e97(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v58, a0, a2);
							v63 = v62;
							v64 = and_r(v58, v63);
							v65 = any(&v64);
							if v65 {
								v73 = ie49a829aefd06bca(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v64, a0, a2);
								v75 = bsl_r(v64, cne_r(v73, splat(4294967295u32 as u32)), v62);
								v78 = v75;
								break 'b17;
							} else {
								v78 = v62;
								break 'b17;
							}
						}
						v79 = bsl_r(v58, v78, v43);
						v80 = orr_r(v42, v58);
						(v68, v69) = (v80, v79);
						break 'b16;
					} else {
						(v68, v69) = (v42, v43);
						break 'b16;
					}
				}
				v70 = bic_r(v44, v68);
				v71 = any(&v70);
				if v71 {
					'b22: {
						v83 = ceq_r(a1, splat(4u32 as u32));
						v84 = and_r(v70, v83);
						v85 = any(&v84);
						if v85 {
							v89 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v91 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
							v94 = ld_u32((0u64.wrapping_add((v89 as u64))) as *const u8, ix_on(v84, v91), 1);
							v96 = bsl_r(v84, cne_r(v94, splat(0u32 as u32)), v69);
							v97 = orr_r(v68, v84);
							(v100, v101) = (v97, v96);
							break 'b22;
						} else {
							(v100, v101) = (v68, v69);
							break 'b22;
						}
					}
					v102 = bic_r(v70, v100);
					v103 = any(&v102);
					if v103 {
						'b29: {
							v106 = ceq_r(a1, splat(5u32 as u32));
							v107 = and_r(v102, v106);
							v108 = any(&v107);
							if v108 {
								'b30: {
									v111 = fla(cx.fp as u64 + 768, 8);
									{ let i = words1(iota(0)); stj_u64(v107, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v113 = i3e73d303d687d2a3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v107, splat64(a0 as u64), a2, v111);
									v114 = v113;
									v115 = bic_r(v107, v114);
									v116 = any(&v115);
									if v116 {
										v125 = fla(cx.fp as u64 + 1024, 24);
										v126 = if3a815ffd60d91b6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, splat64(a0 as u64), a2, v125);
										v127 = bsl_r(v115, v126, v113);
										v130 = v127;
										break 'b30;
									} else {
										v130 = v113;
										break 'b30;
									}
								}
								v131 = bsl_r(v107, v130, v101);
								v132 = orr_r(v100, v107);
								(v119, v120) = (v132, v131);
								break 'b29;
							} else {
								(v119, v120) = (v100, v101);
								break 'b29;
							}
						}
						v121 = bic_r(v102, v119);
						v123 = bsl_r(v121, ceq_r(a2, splat(0u32 as u32)), v120);
						v30 = v123;
						break 'b5;
					} else {
						v30 = v101;
						break 'b5;
					}
				} else {
					v30 = v69;
					break 'b5;
				}
			} else {
				v30 = v43;
				break 'b5;
			}
		} else {
			v30 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v30;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa788a8ee2b7a60f(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v3: u32;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v3 = 0u32;
	v6 = (l64(a0)[first(&v0)] as u64);
	v8 = eq64(a0, splat64(v6 as u64));
	v9 = bic_r(v0, v8);
	v10 = any(&v9);
	if v10 {
		v12 = lda_u32(a0, v0);
		(v16, v17, v18, v19) = (v0, v12, splat(v3 as u32), v2);
		'l3: loop {
			v20 = any(&v16);
			if v20 {
				v23 = cne_r(v17, splat(0u32 as u32));
				v24 = and_r(v16, v23);
				v25 = any(&v24);
				if v25 {
					v29 = { let a = l64(a0); let xs = words1(v17); let ys = words1(sub_r(v17, splat(1u32 as u32))); let b = bits(&v24); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v30 = bsl_r(v24, v29, v18);
					v32 = ceq_r(v30, v17);
					v33 = and_r(v24, v32);
					v34 = orr_r(v19, v33);
					v35 = bic_r(v24, v34);
					v36 = bsl_r(v35, v30, v17);
					(v16, v17, v18, v19) = (v35, v36, v30, v34);
					continue 'l3;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		if344573cb2a06d5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6);
		return ;
	}
}


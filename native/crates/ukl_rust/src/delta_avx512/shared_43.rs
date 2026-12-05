//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i852f5785bf4fc3b7(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v25: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v18 = fla((cx.fp as u64).wrapping_add(19968), 368);
			iaf571f9640d162a4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v0, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v0, 368);
			v23 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, a0, v13, v28);
							v39 = fla((cx.fp as u64).wrapping_add(39168), 80);
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, a0, v38);
							v41 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v34, 80);
							v43 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, v39, v28, splat(2u32 as u32));
							v44 = eq64(v43, a3);
							v45 = v44;
							v46 = and_r(v34, v45);
							v47 = any(&v46);
							if v47 {
								v50 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, a0, v13, v28);
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, a0, v50);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v46, 80);
								v53 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, v39, v28, splat(3u32 as u32));
								v55 = bsl_r(v46, eq64(v53, a4), v44);
								v58 = v55;
								break 'b11;
							} else {
								v58 = v44;
								break 'b11;
							}
						}
						v59 = v58;
						v60 = and_r(v34, v59);
						v62 = bsl_r(v60, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v64 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, v17);
							v65 = bsl_r(v34, v64, v28);
							(v27, v28, v29) = (v34, v65, v62);
							continue 'l4;
						} else {
							v25 = v62;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `part_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85342ddb96f2a7ee(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = (l64(a1)[first(&v2) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v24 = lda_u32(add64(v22, splat64(4u64 as u64)), v2);
			v26 = ceq_r(v24, splat(4294967295u32 as u32));
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				v34 = lda_u64(a1, v27);
				v36 = lda_u32(add64(a1, splat64(36u64 as u64)), v27);
				v41 = lda_u32(add64(v34, cat_w(add_r(v36, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v27);
				v42 = ie45d37acdc738cf3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v27, a0, v41, v24);
				v43 = bsl_w(v27, v42, splat64((0i64 as i64) as u64));
				v32 = v43;
				break 'b5;
			} else {
				v32 = splat64((0i64 as i64) as u64);
				break 'b5;
			}
		} else {
			v30 = i577f83d0e7d5b9a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, v14, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `consolidate_stats_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i854346a263e7f02e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	'b3: {
		v2 = k;
		v8 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v9 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, a1, a2, true);
		v11 = fla((cx.fp as u64).wrapping_add(55296), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(55296), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v14 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v16);
		v18 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v19 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v20 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v17, v19);
		v22 = fla((cx.fp as u64).wrapping_add(38400), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(38400), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v25);
		v27 = fla((cx.fp as u64).wrapping_add(35328), 64);
		cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v29 = ld_u64(((cx.fp as u64).wrapping_add(35328)) as *const u8, iota(0), 64);
		v31 = lda_u32(add64(v29, splat64(8u64 as u64)), v2);
		v33 = cne_r(v31, splat(0u32 as u32));
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = fla((cx.fp as u64).wrapping_add(25600), 288);
			iabfe03f727e1c264(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v34, v8, splat64(v26 as u64));
			v39 = fla((cx.fp as u64).wrapping_add(60416), 288);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(60416), &v34, 288);
			v41 = fla((cx.fp as u64).wrapping_add(35328), 288);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(25600), &v34, 288);
			v43 = fla((cx.fp as u64).wrapping_add(35340), 288);
			v44 = ld_u32(((cx.fp as u64).wrapping_add(35340)) as *const u8, iota(0), 288);
			v45 = fla((cx.fp as u64).wrapping_add(35352), 288);
			v46 = ld_u32(((cx.fp as u64).wrapping_add(35352)) as *const u8, iota(0), 288);
			v47 = mul_r(v44, v46);
			v48 = fla((cx.fp as u64).wrapping_add(35344), 288);
			v49 = ld_u32(((cx.fp as u64).wrapping_add(35344)) as *const u8, iota(0), 288);
			v50 = fla((cx.fp as u64).wrapping_add(35356), 288);
			v51 = ld_u32(((cx.fp as u64).wrapping_add(35356)) as *const u8, iota(0), 288);
			v53 = add_r(v47, mul_r(v49, v51));
			v54 = fla((cx.fp as u64).wrapping_add(35348), 288);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(35348)) as *const u8, iota(0), 288);
			v56 = fla((cx.fp as u64).wrapping_add(35360), 288);
			v57 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 288);
			v60 = bsl_r(v34, add_r(v53, mul_r(v55, v57)), splat(0u32 as u32));
			v63 = v60;
			break 'b3;
		} else {
			v63 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v63;
}

/// `wv_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85660f6b86189a37(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = cle_r(a1, splat(1u32 as u32));
			v26 = and_r(v2, v25);
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				'b10: {
					v35 = ceq_r(a1, splat(2u32 as u32));
					v36 = and_r(v27, v35);
					v37 = any(&v36);
					if v37 {
						'b11: {
							v40 = i1f13fa9688dbd3c9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v36, a0, a2);
							v44 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v40, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
							v45 = v44;
							v46 = and_r(v36, v45);
							v47 = any(&v46);
							if v47 {
								v55 = i7aa66382024be127(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v46, a0, a2);
								v57 = bsl_r(v46, cne_r(v55, splat(4294967295u32 as u32)), v44);
								v60 = v57;
								break 'b11;
							} else {
								v60 = v44;
								break 'b11;
							}
						}
						v61 = bsl_r(v36, v60, splat(if true { u32::MAX } else { 0 }));
						v62 = orr_r(v26, v36);
						(v50, v51) = (v62, v61);
						break 'b10;
					} else {
						(v50, v51) = (v26, splat(if true { u32::MAX } else { 0 }));
						break 'b10;
					}
				}
				v52 = bic_r(v27, v50);
				v53 = any(&v52);
				if v53 {
					'b18: {
						v65 = ceq_r(a1, splat(3u32 as u32));
						v66 = and_r(v52, v65);
						v67 = any(&v66);
						if v67 {
							'b19: {
								v70 = i8b1489a4c1e0d71c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a2);
								v71 = v70;
								v72 = and_r(v66, v71);
								v73 = any(&v72);
								if v73 {
									v81 = i7aa66382024be127(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v72, a0, a2);
									v83 = bsl_r(v72, cne_r(v81, splat(4294967295u32 as u32)), v70);
									v86 = v83;
									break 'b19;
								} else {
									v86 = v70;
									break 'b19;
								}
							}
							v87 = bsl_r(v66, v86, v51);
							v88 = orr_r(v50, v66);
							(v76, v77) = (v88, v87);
							break 'b18;
						} else {
							(v76, v77) = (v50, v51);
							break 'b18;
						}
					}
					v78 = bic_r(v52, v76);
					v79 = any(&v78);
					if v79 {
						'b24: {
							v91 = ceq_r(a1, splat(4u32 as u32));
							v92 = and_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = lda_u64(add64(a0, splat64(16u64 as u64)), v92);
								v102 = lda_u32(add64(v97, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v92);
								v104 = bsl_r(v92, cne_r(v102, splat(0u32 as u32)), v77);
								v105 = orr_r(v76, v92);
								(v108, v109) = (v105, v104);
								break 'b24;
							} else {
								(v108, v109) = (v76, v77);
								break 'b24;
							}
						}
						v110 = bic_r(v78, v108);
						v111 = any(&v110);
						if v111 {
							'b31: {
								v114 = ceq_r(a1, splat(5u32 as u32));
								v115 = and_r(v110, v114);
								v116 = any(&v115);
								if v116 {
									'b32: {
										v119 = fla((cx.fp as u64).wrapping_add(768), 8);
										{ let i = words1(iota(0)); stj_u64(v115, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v121 = iaeb9584ebb0fa593(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, a0, a2, v119);
										v122 = v121;
										v123 = bic_r(v115, v122);
										v124 = any(&v123);
										if v124 {
											v133 = fla((cx.fp as u64).wrapping_add(1024), 24);
											v134 = i41180fdfd81abc84(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, a0, a2, v133);
											v135 = bsl_r(v123, v134, v121);
											v138 = v135;
											break 'b32;
										} else {
											v138 = v121;
											break 'b32;
										}
									}
									v139 = bsl_r(v115, v138, v109);
									v140 = orr_r(v108, v115);
									(v127, v128) = (v140, v139);
									break 'b31;
								} else {
									(v127, v128) = (v108, v109);
									break 'b31;
								}
							}
							v129 = bic_r(v110, v127);
							v131 = bsl_r(v129, ceq_r(a2, splat(0u32 as u32)), v128);
							v32 = v131;
							break 'b5;
						} else {
							v32 = v109;
							break 'b5;
						}
					} else {
						v32 = v77;
						break 'b5;
					}
				} else {
					v32 = v51;
					break 'b5;
				}
			} else {
				v32 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = ifd66972007ca6fa7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `merge_sort_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85707d33bd7bb986(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v127 = fla((cx.fp as u64).wrapping_add(33808), 64);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v130 = i6773d8cc05c1a4d5(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v129, v76);
			sta_u32(add64(v126, cat_w(add_r(v128, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 1]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `cache_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i859a99323afa6342(cx: Cx, k: R<1>, a0: R<1>, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v39: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4) & 15] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 1]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<1, 2>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `ukl_tg_reduce64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85a3186625a11214(cx: Cx, k: R<1>, a0: u32, a1: R<2>, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v41: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v66: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v85: u32;
	let mut v87: u64;
	let mut v89: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v111: u64;
	let mut v96: u32;
	let mut v101: u32;
	let mut v103: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v116: u64;
	let mut v123: u64;
	let mut v118: i64;
	let mut v120: bool;
	let mut v131: u32;
	v3 = k;
	v14 = and_r(a2, splat(15));
	v15 = R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-4))));
	v16 = a3.checked_div(16u32).unwrap_or(0);
	(v18, v19) = (a1, 1u32);
	'l1: loop {
		'b4: {
			v20 = lo::<1, 2>(v18);
			v21 = (v19 & 15u32);
			v22 = { let v = words1(v20); let l = words1(splat(v21 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
			v25 = { let v = words1((lo::<1, 2>(shr64(v18, (32u64 as u32) % 64)))); let l = words1(splat(v21 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
			v27 = shl64(cat_w(v25, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v29 = orr_r(v27, cat_w(v22, R([vdupq_n_u32(0); 1])));
			v30 = (a0 == 0u32);
			if v30 {
				v34 = add64(v18, v29);
				v41 = v34;
				break 'b4;
			} else {
				v36 = v18;
				v38 = lt64s(v36, v29);
				if ((a0 == 1u32)) {
					v44 = v38;
					v45 = bic_r(v3, v44);
					v46 = bsl_w(v45, v29, v18);
					v41 = v46;
					break 'b4;
				} else {
					v48 = v38;
					v49 = bic_r(v3, v48);
					v50 = bsl_w(v49, v18, v29);
					v41 = v50;
					break 'b4;
				}
			}
		}
		'b11: {
			v42 = any(&v3);
			if v42 {
				v52 = v19.wrapping_shl(1u32 as u32);
				if v42 {
					if ((v52 < 16u32)) {
						(v18, v19) = (v41, v52);
						continue 'l1;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			} else {
				break 'b11;
			}
		}
		'b16: {
			if ((v16 <= 1u32)) {
				v66 = v41;
				break 'b16;
			} else {
				'b19: {
					v62 = ceq_r(v14, splat(0u32 as u32));
					v63 = and_r(v3, v62);
					v64 = any(&v63);
					if v64 {
						v68 = mul_r(splat(2u32 as u32), v15);
						v71 = add64(splat64(a4 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let i = words1(v68); stj_u32(v63, (lo::<1, 2>(v41)), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v74 = add_r(v68, splat(1u32 as u32));
						v77 = add64(splat64(a4 as u64), mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let i = words1(v74); stj_u32(v63, (lo::<1, 2>(shr64(v41, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b23: {
					v85 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v87 = ((v85 as u64)).wrapping_shl(32u64 as u32);
					v89 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v91 = (v87 | ((v89 as u64)));
					if ((1u32 < v16)) {
						(v94, v95) = (v91, 1u32);
						'l22: loop {
							'b26: {
								v96 = 2u32.wrapping_mul(v95);
								v101 = (((a4.wrapping_add((((v96.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v103 = ((v101 as u64)).wrapping_shl(32u64 as u32);
								v107 = (((a4.wrapping_add((((v96 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v109 = (v103 | ((v107 as u64)));
								if v30 {
									v116 = v94.wrapping_add(v109);
									v123 = v116;
									break 'b26;
								} else {
									v118 = (v94 as i64);
									v120 = (v118 < ((v109 as i64)));
									if ((a0 == 1u32)) {
										if v120 {
											v123 = v94;
											break 'b26;
										} else {
											v123 = v109;
											break 'b26;
										}
									} else {
										if v120 {
											v123 = v109;
											break 'b26;
										} else {
											v123 = v94;
											break 'b26;
										}
									}
								}
							}
							if v42 {
								v131 = v95.wrapping_add(1u32);
								if v42 {
									if ((v131 < v16)) {
										(v94, v95) = (v123, v131);
										continue 'l22;
									} else {
										v111 = v123;
										break 'b23;
									}
								} else {
									v111 = v123;
									break 'b23;
								}
							} else {
								v111 = v123;
								break 'b23;
							}
						}
					} else {
						v111 = v91;
						break 'b23;
					}
				}
				v66 = splat64(v111 as u64);
				break 'b16;
			}
		}
		return v66;
	}
}

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85c381c6f06a679c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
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
			v107 = cne_r(v75, splat(0u32 as u32));
			v108 = and_r(v94, v107);
			v109 = orr_r(v93, v108);
			v110 = bic_r(v94, v109);
			v111 = any(&v110);
			if v111 {
				v114 = (cx.fp as u64).wrapping_add(19968);
				v115 = (cx.fp as u64).wrapping_add(26880);
				i9313bbfd2b2e72d8(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v61, v64, true);
				v117 = (cx.fp as u64).wrapping_add(76800);
				core::ptr::copy((v117 as u64) as *const u8, (v115 as u64) as *mut u8, 216);
				core::ptr::copy((v115 as u64) as *const u8, (v114 as u64) as *mut u8, 216);
				v120 = (cx.fp as u64).wrapping_add(33792);
				v121 = v61.wrapping_add(4u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v122);
				v124 = (cx.fp as u64).wrapping_add(20180);
				v125 = (((v124 as u64)) as *const u32).read_unaligned();
				v126 = (cx.fp as u64).wrapping_add(35840);
				i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v123, v125);
				v128 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v128 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
				core::ptr::copy((v126 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
				v131 = (((v121 as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v131);
				v133 = (cx.fp as u64).wrapping_add(38144);
				v135 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v135);
				v137 = (cx.fp as u64).wrapping_add(56832);
				core::ptr::copy((v120 as u64) as *const u8, (v137 as u64) as *mut u8, 64);
				v139 = (((v137 as u64)) as *const u64).read_unaligned();
				v141 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = (cx.fp as u64).wrapping_add(41472);
				i3bd932060bbf28fe(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v136, v114, v141);
				v144 = (cx.fp as u64).wrapping_add(82944);
				core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 104);
				core::ptr::copy((v142 as u64) as *const u8, (v133 as u64) as *mut u8, 104);
				v147 = (cx.fp as u64).wrapping_add(44800);
				i05784c3cc2c7c810(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v114, v120, v132, v133);
				v149 = (cx.fp as u64).wrapping_add(89088);
				core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 360);
				i2964c44302afab77(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v147, v132, v72);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `state_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8624534a621e4577(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v13 = ceq_r(a1, splat(4294967295u32 as u32));
			v14 = bic_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((cx.fp as u64).wrapping_add(5888), 80);
					v22 = (l64(a0)[first(&v14) & 15] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v14, a0, a1);
						v30 = fla((cx.fp as u64).wrapping_add(17920), 80);
						cpyb((cx.fp as u64).wrapping_add(5888), (cx.fp as u64).wrapping_add(17920), &v14, 80);
						break 'b8;
					} else {
						ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v14, v22, a1);
						v34 = fla((cx.fp as u64).wrapping_add(17920), 80);
						cpyb((cx.fp as u64).wrapping_add(5888), (cx.fp as u64).wrapping_add(17920), &v14, 80);
						break 'b8;
					}
				}
				v38 = ld_u32(((cx.fp as u64).wrapping_add(5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v39 = bsl_r(v14, v38, splat(0u32 as u32));
				v19 = v39;
				break 'b5;
			} else {
				v19 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v17 = ie455c75107f9554f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8635431c5b3130e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ib454d36f2058a9a1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `xctx`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86775b1721c6df19(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	v2 = k;
	v15 = fla((cx.fp as u64).wrapping_add(18944), 288);
	v16 = lda_u64(a0, v2);
	{ let i = words1(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64).wrapping_add(18944)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(18952), 288);
	{ let i = words1(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(18952)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(18960), 288);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64).wrapping_add(18960)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(18964), 288);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(18964)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(18968), 288);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(18968)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(18972), 288);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64).wrapping_add(18972)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(18976), 288);
	v38 = lda_u32(a1, v2);
	{ let i = words1(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64).wrapping_add(18976)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(18980), 288);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v49 = lda_u32(add64(a2, cat_w(v43, R([vdupq_n_u32(0); 1]))), v2);
	{ let i = words1(iota(0)); stj_u32(v2, (lo::<1, 2>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64).wrapping_add(18980)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18944).wrapping_add(40u64), iota(0), 288), l64(add64(a1, splat64(232u64 as u64))), &v2, 248);
	v58 = fla((cx.fp as u64).wrapping_add(28160), 288);
	cpyb((cx.fp as u64).wrapping_add(28160), (cx.fp as u64).wrapping_add(18944), &v2, 288);
	return ;
}

/// `anti_rows_anti_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i869177ba1182aa1a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 15] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v123);
			v125 = (cx.fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v130);
			ic41f6bb1e293d9d0(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `k0_regex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i872ff9940fed3d1a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v17: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v67: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: i64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: i64;
	let mut v54: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: i64;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: i64;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v147: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v188: bool;
	let mut v239: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v190: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v228: i64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: i64;
	let mut v233: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v29 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v2, a0, a4, 30u32);
		v31 = cne_r(v29, splat(4294967295u32 as u32));
		v32 = and_r(v2, v31);
		v33 = any(&v32);
		if v33 {
			v35 = a0.wrapping_add(8u64);
			v36 = (((v35 as u64)) as *const u64).read_unaligned();
			v37 = a0.wrapping_add(40u64);
			v38 = (((v35 as u64)) as *const u64).read_unaligned();
			v39 = i5f337073de601b2c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v32, v36, v37, v38, v29);
			(v63, v64, v65, v66) = (v32, v39, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				v67 = any(&v63);
				if v67 {
					v70 = cne_r(v64, splat(4294967295u32 as u32));
					v71 = and_r(v63, v70);
					v72 = any(&v71);
					if v72 {
						v75 = i034954b7063952bb(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v71, a0, v64);
						v76 = v75;
						v77 = and_r(v71, v76);
						v79 = ceq_r(v65, splat(0u32 as u32));
						v80 = and_r(v77, v79);
						v81 = bsl_r(v80, v64, v66);
						v83 = bsl_r(v77, add_r(v65, splat(1u32 as u32)), v65);
						if v72 {
							v86 = ia26685167d72c7ef(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v71, a0, v29, v64);
							v87 = bsl_r(v71, v86, v64);
							(v63, v64, v65, v66) = (v71, v87, v83, v81);
							continue 'l3;
						} else {
							(v42, v43) = (v83, v81);
							break 'b4;
						}
					} else {
						(v42, v43) = (v65, v66);
						break 'b4;
					}
				} else {
					(v42, v43) = (v65, v66);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (splat(0u32 as u32), splat(4294967295u32 as u32));
			break 'b4;
		}
	}
	'b11: {
		v44 = ne64(a5, splat64((0i64 as i64) as u64));
		v45 = v44;
		v46 = and_r(v2, v45);
		v48 = (((base_on(&v46, (a0.wrapping_add(264u64) as u64)) as u64)) as *const i64).read_unaligned();
		v49 = eq64(a5, splat64(v48 as u64));
		v50 = v49;
		v51 = bic_r(v46, v50);
		v52 = a0.wrapping_add(256u64);
		v53 = (((base_on(&v51, (v52 as u64)) as u64)) as *const i64).read_unaligned();
		v54 = eq64(a5, splat64(v53 as u64));
		v59 = and_r(v44, orr_r(v49, and_r(v54, ceq_r(v42, splat(3u32 as u32)))));
		v60 = and_r(v2, v59);
		v61 = any(&v60);
		if v61 {
			(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v60)] as u32));
			(v93, v94) = (v60, 19u32);
			break 'b11;
		} else {
			(v93, v94) = (v14, v17);
			break 'b11;
		}
	}
	'b18: {
		v95 = bic_r(v2, v93);
		v96 = any(&v95);
		if v96 {
			'b19: {
				v98 = ceq_r(v43, splat(4294967295u32 as u32));
				v99 = v98;
				v100 = bic_r(v95, v99);
				v101 = any(&v100);
				if v101 {
					v106 = fla((cx.fp as u64).wrapping_add(3072), 24);
					v107 = i41180fdfd81abc84(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v100, splat64(a0 as u64), v43, v106);
					v109 = bsl_r(v100, ceq_r(v107, R([vdupq_n_u32(0); 1])), v98);
					v112 = v109;
					break 'b19;
				} else {
					v112 = v98;
					break 'b19;
				}
			}
			v114 = orr_r(v112, ceq_r(a6, R([vdupq_n_u32(0); 1])));
			v116 = orr_r(v114, eq64(a5, splat64((0i64 as i64) as u64)));
			v117 = v116;
			v118 = bic_r(v95, v117);
			v120 = (((base_on(&v118, (a0.wrapping_add(248u64) as u64)) as u64)) as *const i64).read_unaligned();
			v121 = ne64(a5, splat64(v120 as u64));
			v122 = v121;
			v123 = and_r(v118, v122);
			v124 = (((base_on(&v123, (v52 as u64)) as u64)) as *const i64).read_unaligned();
			v128 = orr_r(v116, and_r(v121, ne64(a5, splat64(v124 as u64))));
			v129 = and_r(v95, v128);
			v130 = bsl_r(v129, splat(4294967295u32 as u32), splat(v94 as u32));
			v131 = orr_r(v93, v129);
			v132 = bic_r(v95, v131);
			v133 = any(&v132);
			if v133 {
				v135 = a0.wrapping_add(8u64);
				v136 = (((v135 as u64)) as *const u64).read_unaligned();
				v137 = a0.wrapping_add(40u64);
				v138 = (((v135 as u64)) as *const u64).read_unaligned();
				v139 = ie558fc8ab1a0ec42(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v132, v136, v137, v138, a2);
				v140 = add_r(a2, splat(1u32 as u32));
				(v143, v144) = (v132, v140);
				'l22: loop {
					'b27: {
						v145 = any(&v143);
						if v145 {
							v150 = clt_r(v144, v139);
							v151 = and_r(v143, v150);
							v152 = any(&v151);
							if v152 {
								'b32: {
									v155 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v151, a0, v144);
									v158 = cne_r(and_r(v155, splat(65535u32 as u32)), splat(42u32 as u32));
									v159 = and_r(v151, v158);
									v160 = bic_r(v151, v159);
									v161 = bic_r(v160, v131);
									v162 = any(&v161);
									if v162 {
										v165 = fla((cx.fp as u64).wrapping_add(3072), 24);
										v166 = fla((cx.fp as u64).wrapping_add(4608), 24);
										i92d18bcf79116696(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v161, a0, v144);
										v168 = fla((cx.fp as u64).wrapping_add(8192), 24);
										cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(8192), &v161, 24);
										v170 = i43a2e6f323a8aa08(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v161, v165, v166);
										v172 = ceq_r(v170, splat(4294967295u32 as u32));
										v173 = and_r(v161, v172);
										v174 = orr_r(v159, v173);
										v175 = bic_r(v161, v174);
										v176 = bic_r(v175, v131);
										v177 = any(&v176);
										if v177 {
											(v185, v186, v187) = (v176, v140, splat(if false { u32::MAX } else { 0 }));
											'l33: loop {
												'b40: {
													v188 = any(&v185);
													if v188 {
														v196 = clt_r(v186, v144);
														v199 = and_r(v196, ceq_r(v187, R([vdupq_n_u32(0); 1])));
														v200 = and_r(v185, v199);
														v201 = any(&v200);
														if v201 {
															'b45: {
																v204 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v200, a0, v186);
																v206 = ceq_r(and_r(v204, splat(65535u32 as u32)), splat(42u32 as u32));
																v207 = v206;
																v208 = and_r(v200, v207);
																v209 = any(&v208);
																if v209 {
																	v212 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v208, a0, v186);
																	v213 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v208, a0, v144);
																	v215 = bsl_r(v208, eq64(v212, v213), v206);
																	v218 = v215;
																	break 'b45;
																} else {
																	v218 = v206;
																	break 'b45;
																}
															}
															v219 = bsl_r(v200, v218, v187);
															v220 = bic_r(v200, v131);
															v221 = any(&v220);
															if v221 {
																v224 = bsl_r(v220, add_r(v186, splat(1u32 as u32)), v186);
																(v185, v186, v187) = (v220, v224, v219);
																continue 'l33;
															} else {
																v190 = v219;
																break 'b40;
															}
														} else {
															v190 = v187;
															break 'b40;
														}
													} else {
														v190 = v187;
														break 'b40;
													}
												}
												v192 = ceq_r(v190, R([vdupq_n_u32(0); 1]));
												v193 = and_r(v176, v192);
												v194 = any(&v193);
												if v194 {
													v228 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
													v229 = cat_w(a2, R([vdupq_n_u32(0); 1]));
													v230 = sx64(a3);
													v231 = ((-1i64 as i32) as i64);
													v233 = cat_w(add_r(v42, v170), R([vdupq_n_u32(0); 1]));
													i4a8c823c6dbb892b(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v193, a1, 2u32, v228, v229, v230, v231, v233, cat_w(v144, R([vdupq_n_u32(0); 1])));
													break 'b32;
												} else {
													break 'b32;
												}
											}
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
								v180 = bic_r(v151, v131);
								v181 = any(&v180);
								if v181 {
									v239 = bsl_r(v180, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144) = (v180, v239);
									continue 'l22;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v147 = bsl_r(v132, splat(4294967295u32 as u32), v130);
					v104 = v147;
					break 'b18;
				}
			} else {
				v104 = v130;
				break 'b18;
			}
		} else {
			v104 = splat(v94 as u32);
			break 'b18;
		}
	}
	return v104;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i873f3ea4b0bae80a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: u64) {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	v1 = k;
	v16 = fla((cx.fp as u64).wrapping_add(6656), 176);
	v17 = mul_r(splat(8u32 as u32), a2);
	v20 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32))));
	v23 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v20), 1);
	v25 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v23)));
	v28 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(4u32 as u32))));
	v31 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v28), 1);
	v34 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(2u32 as u32))));
	v37 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v34), 1);
	v39 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v37)));
	v42 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(6u32 as u32))));
	v45 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v42), 1);
	v48 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(7u32 as u32))));
	v51 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v48), 1);
	v54 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(3u32 as u32))));
	v57 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v54), 1);
	v59 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v57)));
	v60 = fla((cx.fp as u64).wrapping_add(25344), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v25, v31), |j| (((cx.fp as u64).wrapping_add(25344)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(25352), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v39, v45), |j| (((cx.fp as u64).wrapping_add(25352)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(25360), 176);
	{ let i = words1(iota(0)); stj_u64(v1, v59, |j| (((cx.fp as u64).wrapping_add(25360)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(25368), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(25368)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = fla((cx.fp as u64).wrapping_add(25376), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(25376)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v74 = ld_u64(((cx.fp as u64).wrapping_add(25352)) as *const u8, iota(0), 176);
	i7d96f2c012fbbf37(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v1, v74, v51, add64(v60, splat64(40u64 as u64)));
	v77 = fla((cx.fp as u64).wrapping_add(31232), 176);
	cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(25344), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v1, 176);
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(12288), &v1, 176);
	v82 = fla((cx.fp as u64).wrapping_add(6688), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(6688)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v84 = fla((cx.fp as u64).wrapping_add(17920), 176);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(6656), &v1, 176);
	return ;
}

/// `merge_places_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8759309c3a3021bf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v233: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(144896);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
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
				v111 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v112 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v66, v69, false);
				v114 = fla((cx.fp as u64).wrapping_add(147968), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(147968), &v99, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v99, 216);
				v117 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v123 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(131072), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(131072), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v132 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v132);
				v134 = fla((cx.fp as u64).wrapping_add(128000), 64);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v136 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v138 = lda_u32(add64(v136, splat64(4u64 as u64)), v99);
				v139 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, splat64(v133 as u64), v111, v138);
				v141 = fla((cx.fp as u64).wrapping_add(154112), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(154112), &v99, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v99, 104);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v145 = fla((cx.fp as u64).wrapping_add(38168), 104);
				v146 = ld_u32(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 104);
				v147 = fla((cx.fp as u64).wrapping_add(38172), 104);
				v148 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 104);
				v150 = lda_u32(add64(v144, splat64(36u64 as u64)), v99);
				v152 = cne_r(v150, splat(0u32 as u32));
				v153 = bic_r(v99, v152);
				v154 = bsl_r(v153, v146, v148);
				v155 = fla((cx.fp as u64).wrapping_add(20152), 216);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(20152)) as *const u8, iota(0), 216);
				v157 = i9fb1d658080966a8(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v156);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v159 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v161 = lda_u32(add64(v159, splat64(4u64 as u64)), v99);
				v164 = clt_r(v80, mul_r(v157, v161));
				v165 = and_r(v99, v164);
				v166 = any(&v165);
				if v166 {
					v169 = fla((cx.fp as u64).wrapping_add(45056), 480);
					ib0851de5895bdd81(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v165, v111, splat64(v129 as u64));
					v171 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(165376), &v165, 480);
					i390a487f955f9f6e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v165, v111, splat64(v129 as u64), v169, v80);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v177 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v179 = lda_u32(add64(v177, splat64(0u64 as u64)), v99);
				v181 = clt_r(v80, v179);
				v182 = and_r(v99, v181);
				v183 = any(&v182);
				if v183 {
					i05d267c84874eba2(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v182, v111, v117, splat64(v129 as u64), v80);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v188 = fla((cx.fp as u64).wrapping_add(60416), 216);
				ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
				v190 = fla((cx.fp as u64).wrapping_add(143872), 216);
				cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(143872), &v99, 216);
				v192 = ld_u32(((cx.fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
				v193 = fla((cx.fp as u64).wrapping_add(67328), 216);
				ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
				cpyb((cx.fp as u64).wrapping_add(67328), (cx.fp as u64).wrapping_add(143872), &v99, 216);
				v197 = ld_u32(((cx.fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v198 = add_r(v192, v197);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v200 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v202 = lda_u32(add64(v200, splat64(4u64 as u64)), v99);
				v205 = clt_r(v80, mul_r(v198, v202));
				v206 = and_r(v99, v205);
				v207 = any(&v206);
				if v207 {
					v209 = fla((cx.fp as u64).wrapping_add(74240), 480);
					ib0851de5895bdd81(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v206, v111, splat64(v129 as u64));
					v211 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(74240), (cx.fp as u64).wrapping_add(165376), &v206, 480);
					i9c98ad2d25b9bb63(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v206, splat64(v129 as u64), v130, v209, v154, v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v216 = fla((cx.fp as u64).wrapping_add(89600), 216);
			ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
			cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(143872), &v99, 216);
			v219 = ld_u32(((cx.fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
			v220 = fla((cx.fp as u64).wrapping_add(96512), 480);
			ib0851de5895bdd81(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111, splat64(v129 as u64));
			v222 = fla((cx.fp as u64).wrapping_add(165376), 480);
			cpyb((cx.fp as u64).wrapping_add(96512), (cx.fp as u64).wrapping_add(165376), &v99, 480);
			v225 = ld_u32(((cx.fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v229 = clt_r(v80, mul_r(v219, add_r(v225, splat(1u32 as u32))));
			v230 = and_r(v99, v229);
			v231 = any(&v230);
			if v231 {
				v233 = fla((cx.fp as u64).wrapping_add(111872), 480);
				ib0851de5895bdd81(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v230, v111, splat64(v129 as u64));
				cpyb((cx.fp as u64).wrapping_add(111872), (cx.fp as u64).wrapping_add(165376), &v230, 480);
				i771e78d0fd587128(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v230, splat64(v129 as u64), v130, v233, v154, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87c5f3e7e83dba95(cx: Cx) {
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
	ifc6f71b9b5942587(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `order_fences_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87d27d4434f68d1f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v105: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	v4 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v4, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v4, v94);
		v96 = bic_r(v4, v95);
		v97 = any(&v96);
		if v97 {
			v108 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v109 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i03e267de8ec0e72b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v63, v66);
			v111 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v96, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v96, 144);
			v115 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20092), 144);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20092)) as *const u8, iota(0), 144);
			v120 = add_r(v118, mul_r(splat(8u32 as u32), v77));
			v122 = add64(splat64(v116 as u64), cat_w(v120, R([vdupq_n_u32(0); 1])));
			v123 = fla((cx.fp as u64).wrapping_add(20088), 144);
			v124 = ld_u32(((cx.fp as u64).wrapping_add(20088)) as *const u8, iota(0), 144);
			v127 = add_r(v124, mul_r(mul_r(splat(4u32 as u32), v77), splat(64u32 as u32)));
			v130 = ld_u32((0u64.wrapping_add((v116 as u64))) as *const u8, ix_on(v96, v127), 1);
			v131 = fla((cx.fp as u64).wrapping_add(20048), 144);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(20048)) as *const u8, iota(0), 144);
			v133 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v108, v130, v132);
			{ let i = words1(v120); stj_u64(v96, v133, |j| ((0u64.wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87d69ce36379d94f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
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
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v139: R<1>;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v162: u32;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v218: bool;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v182: u32;
	let mut v183: R<1>;
	let mut v185: u32;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v192: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v196: u32;
	let mut v197: u64;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v205: R<1>;
	let mut v241: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v220: R<1>;
	let mut v224: R<1>;
	let mut v228: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	v14 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v14, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v14, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v14, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v14, v108);
		v110 = bic_r(v14, v109);
		v111 = any(&v110);
		if v111 {
			'b13: {
				v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v110, v63, v123);
				v126 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v127 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v110, v63, v126);
				v129 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v110, v63, v129);
				v132 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = v130.wrapping_add(324u64);
				v134 = (((v133 as u64)) as *const u32).read_unaligned();
				v135 = (((v133 as u64)) as *const u32).read_unaligned();
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v135 as u32), v91), splat(0u32 as u32))));
				if ((v132 == 0u32)) {
					v144 = (((v124.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
					v145 = bsl_r(v110, { let w0 = words1(v91); let w1 = words1(splat(v144 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v147 = (((v124.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
					v149 = add_r(splat(v147 as u32), mul_r(splat(4u32 as u32), v145));
					v152 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v110, v149), 1);
					v153 = bsl_r(v110, { let w0 = words1(v91); let w1 = words1(splat(v144 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					(v157, v158, v159) = (v152, v153, splat(0u32 as u32));
					break 'b13;
				} else {
					if ((v132 == 1u32)) {
						v162 = (((v124.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v164 = add_r(splat(v162 as u32), mul_r(splat(4u32 as u32), v91));
						v167 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v110, v164), 1);
						(v157, v158, v159) = (v167, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					} else {
						if ((v132 == 2u32)) {
							v171 = i25273b1ec2de01c0(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v110, v124, v127);
							v172 = add_r(splat(v171 as u32), v91);
							v174 = (((v124.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
							v176 = add_r(splat(v174 as u32), mul_r(splat(4u32 as u32), v172));
							v179 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v110, v176), 1);
							(v157, v158, v159) = (v179, splat(0u32 as u32), splat(0u32 as u32));
							break 'b13;
						} else {
							'b26: {
								v182 = (((v124.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
								v183 = bsl_r(v110, { let w0 = words1(v91); let w1 = words1(splat(v182 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
								v185 = (((v124.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
								v187 = add_r(splat(v185 as u32), mul_r(splat(4u32 as u32), v183));
								v190 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v110, v187), 1);
								v192 = (((v127.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v192 != 0u32)) {
									v196 = (((v77.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v110, v63, v196);
									v200 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v110, { let w0 = words1(v91); let w1 = words1(splat(v182 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
									v203 = ld_u32((0u64.wrapping_add((v197 as u64))) as *const u8, ix_on(v110, v200), 1);
									v207 = v203;
									break 'b26;
								} else {
									v205 = bsl_r(v110, { let w0 = words1(v91); let w1 = words1(splat(v182 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v207 = v205;
									break 'b26;
								}
							}
							v211 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v207), splat(1u32 as u32))));
							v214 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v110, v211), 1);
							(v157, v158, v159) = (v190, v207, v214);
							break 'b13;
						}
					}
				}
			}
			(v216, v217) = (v110, splat(0u32 as u32));
			'l16: loop {
				'b25: {
					v218 = any(&v216);
					if v218 {
						v235 = clt_r(v217, splat(v134 as u32));
						v236 = and_r(v216, v235);
						v237 = any(&v236);
						if v237 {
							v241 = add_r(v139, mul_r(splat(4u32 as u32), v217));
							{ let i = words1(v241); stj_u32(v236, splat(0u32 as u32), |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v245 = bic_r(v236, v109);
							v246 = any(&v245);
							if v246 {
								v250 = bsl_r(v245, add_r(v217, splat(1u32 as u32)), v217);
								(v216, v217) = (v245, v250);
								continue 'l16;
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
				v220 = add_r(v139, splat(0u32 as u32));
				{ let i = words1(v220); stj_u32(v110, v157, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v224 = add_r(v139, splat(4u32 as u32));
				{ let i = words1(v224); stj_u32(v110, v158, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v228 = add_r(v139, splat(8u32 as u32));
				{ let i = words1(v228); stj_u32(v110, splat(1u32 as u32), |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				if ((v134 > 4u32)) {
					v253 = add_r(v139, splat(16u32 as u32));
					{ let i = words1(v253); stj_u32(v110, v159, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `wv_adder`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87dc68f5578cebdc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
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
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v32: R<1>;
	let mut v56: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	(v24, v25, v26, v27) = (v1, splat(0u32 as u32), splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(v25, splat(v22 as u32));
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = ic9e103a2b07008dc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v56 = bsl_r(v51, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27) = (v51, v56, v49, v50);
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

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87fcf2af6cff0788(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i3b6d8cb8aa8ef176(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_key_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8820676e91c1f599(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v18: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	v3 = k;
	v11 = ic2133430be5a3726(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v13, v14, v15) = (v3, splat(0u32 as u32), v11);
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v20 = clt_r(v14, a3);
				v23 = and_r(v20, cne_r(v15, splat(4294967295u32 as u32)));
				v24 = and_r(v13, v23);
				v25 = any(&v24);
				if v25 {
					v28 = ia0960f229318f5b4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, v15);
					v29 = i055e93681bcf1934(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, v15);
					v30 = if3df5c9844b3ceb6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, a1, a2, false, v28, v29);
					v31 = bsl_r(v24, v30, v15);
					if v25 {
						v35 = bsl_r(v24, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15) = (v24, v35, v31);
						continue 'l1;
					} else {
						v18 = v31;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		return v18;
	}
}

/// `wv_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i883df7fcfe24e1bd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v45: R<2>;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	v1 = k;
	v16 = fla((cx.fp as u64).wrapping_add(6656), 176);
	v17 = mul_r(splat(8u32 as u32), a2);
	v23 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v25 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v23)));
	v31 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v37 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v39 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v37)));
	v45 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v51 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v57 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v59 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v57)));
	v60 = fla((cx.fp as u64).wrapping_add(25344), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v25, v31), |j| (((cx.fp as u64).wrapping_add(25344)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(25352), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v39, v45), |j| (((cx.fp as u64).wrapping_add(25352)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(25360), 176);
	{ let i = words1(iota(0)); stj_u64(v1, v59, |j| (((cx.fp as u64).wrapping_add(25360)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(25368), 176);
	{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(25368)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = fla((cx.fp as u64).wrapping_add(25376), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(25376)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v74 = ld_u64(((cx.fp as u64).wrapping_add(25352)) as *const u8, iota(0), 176);
	i7d96f2c012fbbf37(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v1, v74, v51, add64(v60, splat64(40u64 as u64)));
	v77 = fla((cx.fp as u64).wrapping_add(31232), 176);
	cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(25344), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v1, 176);
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(12288), &v1, 176);
	v82 = fla((cx.fp as u64).wrapping_add(6688), 176);
	{ let i = words1(iota(0)); stj_u64(v1, a4, |j| (((cx.fp as u64).wrapping_add(6688)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v84 = fla((cx.fp as u64).wrapping_add(17920), 176);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(6656), &v1, 176);
	return ;
}

/// `delta_key_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i886369fa5442218f(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v9: R<1>;
	let mut v13: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v55: bool;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v60: u8;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v65: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: bool;
	let mut v82: bool;
	let mut v85: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v55 = true;
						break 'b8;
					} else {
						v55 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v55 {
						(v36, v37, v38, v39) = (v9, 0u32, v17, v13);
						'l11: loop {
							'b17: {
								v40 = v18.wrapping_add(64u64);
								v43 = v40.wrapping_add(((v37.wrapping_mul(16u32) as u64)));
								v45 = (((base_on(&v36, (v43.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v45 > 0u32)) {
									v60 = (((base_on(&v36, (v43.wrapping_add(8u64) as u64)) as u64)) as *const u8).read_unaligned();
									if ((((v60 as u32)) == a1)) {
										v65 = if any(&v36) { true } else { v38 };
										v66 = orr_r(v39, v36);
										(v69, v70) = (v66, v65);
										break 'b17;
									} else {
										(v69, v70) = (v39, v38);
										break 'b17;
									}
								} else {
									(v69, v70) = (v39, v38);
									break 'b17;
								}
							}
							v71 = bic_r(v36, v69);
							v72 = any(&v71);
							if v72 {
								v75 = if any(&v71) { v37.wrapping_add(1u32) } else { v37 };
								if v72 {
									'b24: {
										v78 = (v75 < v33);
										if v78 {
											v82 = if any(&v71) { ((v75 < 4u32)) } else { v78 };
											v85 = v82;
											break 'b24;
										} else {
											v85 = v78;
											break 'b24;
										}
									}
									if v85 {
										(v36, v37, v38, v39) = (v71, v75, v70, v69);
										continue 'l11;
									} else {
										(v48, v49) = (v69, v70);
										break 'b12;
									}
								} else {
									(v48, v49) = (v69, v70);
									break 'b12;
								}
							} else {
								(v48, v49) = (v69, v70);
								break 'b12;
							}
						}
					} else {
						(v48, v49) = (v13, v17);
						break 'b12;
					}
				}
				v50 = bic_r(v9, v48);
				v51 = if any(&v50) { false } else { v49 };
				v29 = v51;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `wave_retract_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88ccbfdeb5c1e5c5(cx: Cx) {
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
	ie8ec5aa74f9064a3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89298b486663546e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = i980aa7247856ac64(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = i7e04307194b12901(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `square_map_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83989212db752563(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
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
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v155: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u64(add64(v143, splat64(328u64 as u64)), v110);
								v147 = bsl_r(v110, (lo::<1, 2>(v145)), v79);
								v150 = v147;
								break 'b25;
							} else {
								v150 = v79;
								break 'b25;
							}
						}
						v151 = bsl_r(v133, splat(0u32 as u32), v150);
						v152 = (words1(v151)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v152);
						if v59 {
							v155 = v77.wrapping_add(1u32);
							if v59 {
								if ((v155 < v46)) {
									(v77, v78, v79) = (v155, v108, v151);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i839bbb3deefff09d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: u64;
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
	v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(splat(a1 as u32), v57);
	return add_r(v58, mul_r(v51, splat(v18 as u32)));
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83d29c0f9b7c21cc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v24: u8;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20, v21) = (v0, a1, v6, v5);
			'l6: loop {
				'b10: {
					v24 = (((base_on(&v18, (a0.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) >= 128u32)) {
						v35 = if any(&v18) { 4294967295u32 } else { v20 };
						v36 = orr_r(v21, v18);
						(v39, v40) = (v36, v35);
						break 'b10;
					} else {
						(v39, v40) = (v21, v20);
						break 'b10;
					}
				}
				v41 = bic_r(v18, v39);
				v42 = any(&v41);
				if v42 {
					v45 = if any(&v41) { v19.wrapping_add(1u32) } else { v19 };
					if v42 {
						if ((v45 < v15)) {
							(v18, v19, v20, v21) = (v41, v45, v40, v39);
							continue 'l6;
						} else {
							(v28, v29) = (v39, v40);
							break 'b7;
						}
					} else {
						(v28, v29) = (v39, v40);
						break 'b7;
					}
				} else {
					(v28, v29) = (v39, v40);
					break 'b7;
				}
			}
		} else {
			(v28, v29) = (v5, v6);
			break 'b7;
		}
	}
	v30 = bic_r(v0, v28);
	return (if any(&v30) { v15 } else { v29 });
}

/// `cands_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83d2e55e886dacd5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<2>;
	v0 = k;
	v4 = 0u32;
	v7 = fla(cx.fp as u64 + 5888, 24);
	v8 = lda_u32(a1, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v8, |j| (((cx.fp as u64 + 5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla(cx.fp as u64 + 5892, 24);
	v11 = add64(a1, splat64(4u64 as u64));
	v12 = lda_u32(v11, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v12, |j| (((cx.fp as u64 + 5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 5896, 24);
	v15 = lda_u32(a1, v0);
	v16 = if777e31731de1395(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v15);
	{ let i = words1(iota(0)); stj_u32(v0, v16, |j| (((cx.fp as u64 + 5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 5900, 24);
	v19 = lda_u32(v11, v0);
	v20 = if777e31731de1395(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, v20, |j| (((cx.fp as u64 + 5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = lda_u32(v11, v0);
	(v24, v25, v26) = (v0, v22, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v45 = cne_r(v25, splat(4294967295u32 as u32));
				v46 = v45;
				v47 = and_r(v24, v46);
				v48 = lda_u32(a1, v47);
				v51 = and_r(v45, cne_r(v25, v48));
				v52 = and_r(v24, v51);
				v53 = any(&v52);
				if v53 {
					'b11: {
						v56 = fla(cx.fp as u64 + 7168, 80);
						v57 = fla(cx.fp as u64 + 9728, 80);
						v58 = (l64(a0)[first(&v52)] as u64);
						v60 = eq64(a0, splat64(v58 as u64));
						v61 = bic_r(v52, v60);
						v62 = any(&v61);
						if v62 {
							ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, a0, v25);
							v66 = fla(cx.fp as u64 + 22016, 80);
							cpyb((cx.fp as u64 + 9728), (cx.fp as u64 + 22016), &v52, 80);
							break 'b11;
						} else {
							ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v58, v25);
							v70 = fla(cx.fp as u64 + 22016, 80);
							cpyb((cx.fp as u64 + 9728), (cx.fp as u64 + 22016), &v52, 80);
							break 'b11;
						}
					}
					cpyb((cx.fp as u64 + 7168), (cx.fp as u64 + 9728), &v52, 80);
					v74 = id92c7b386e27ac47(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v56);
					v76 = bsl_r(v52, add_r(v26, v74), v26);
					v77 = fla(cx.fp as u64 + 7220, 80);
					v78 = ld_u32(((cx.fp as u64 + 7220)) as *const u8, iota(0), 80);
					v79 = bsl_r(v52, v78, v25);
					(v24, v25, v26) = (v52, v79, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v29 = fla(cx.fp as u64 + 5908, 24);
			v30 = lda_u32(a1, v0);
			v31 = ceq_r(v30, splat(4294967295u32 as u32));
			v32 = v31;
			v33 = bic_r(v0, v32);
			v34 = lda_u32(a1, v33);
			{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v31, cne_r(v25, v34)), splat(1)), |j| (((cx.fp as u64 + 5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v38 = fla(cx.fp as u64 + 5904, 24);
			v39 = cne_r(ld_u8(((cx.fp as u64 + 5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v40);
			v43 = any(&v41);
			if v43 {
				v81 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v82 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v84 = cgt_r(v81, v82);
				v85 = and_r(v41, v84);
				v86 = bic_r(v41, v84);
				v87 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v88 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v89 = bsl_r(v86, v88, v87);
				v92 = v89;
				break 'b12;
			} else {
				v92 = splat(v4 as u32);
				break 'b12;
			}
		}
		v93 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
		v94 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v42, add_r(sub_r(v93, v94), v26), v92), |j| (((cx.fp as u64 + 5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 12288, 24);
		cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 5888), &v0, 24);
		return ;
	}
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83df6fb857aaba2b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v45: u32;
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
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: u64;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v173: R<1>;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66, v67, v68) = (v60, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
		'l3: loop {
			'b8: {
				v69 = any(&v65);
				if v69 {
					v73 = clt_r(v66, splat(v45 as u32));
					v74 = and_r(v65, v73);
					v75 = any(&v74);
					if v75 {
						'b13: {
							v81 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v83 = mul64(cat_w(v81, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v84 = add64(splat64(a4 as u64), v83);
							v85 = add64(splat64(a5 as u64), v83);
							v88 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v89 = add64(v84, splat64(v88 as u64));
							v90 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))) as *const u8, ix_on(v74, v81), 4);
							v91 = ceq_r(v90, splat(0u32 as u32));
							v92 = v91;
							v93 = bic_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v81), 4);
								v99 = cne_r(v98, splat(0u32 as u32));
								v100 = v99;
								v101 = bic_r(v93, v100);
								v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v81), 4);
								v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
								v109 = v106;
								break 'b13;
							} else {
								v109 = v91;
								break 'b13;
							}
						}
						'b16: {
							v110 = v109;
							v111 = and_r(v74, v110);
							v112 = any(&v111);
							if v112 {
								v114 = (l64(v84)[first(&v111)] as u64);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v114, a3, 0u32);
								v118 = v111;
								break 'b16;
							} else {
								v118 = v35;
								break 'b16;
							}
						}
						'b21: {
							v119 = bic_r(v74, v118);
							v120 = bic_r(v119, v59);
							v121 = any(&v120);
							if v121 {
								'b22: {
									v126 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v129 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v130 = (l64(v126)[first(&v120)] as u64);
									v131 = (l64(v129)[first(&v120)] as u64);
									v132 = (l64(v84)[first(&v120)] as u64);
									v133 = (l64(v85)[first(&v120)] as u64);
									v134 = i3e6a02938aa4c632(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
									v135 = v134;
									v136 = and_r(v120, v135);
									v137 = bic_r(v120, v135);
									v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v67));
									{ let i = words1(v81); stj_u32(v120, v139, |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v141 = any(&v136);
									if v141 {
										v151 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v152 = add64(v84, splat64(v151 as u64));
										v153 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))) as *const u8, ix_on(v136, v81), 4);
										{ let i = words1(v81); stj_u32(v136, add_r(v153, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v141 {
										v159 = (l64(v126)[first(&v136)] as u64);
										v160 = (l64(v129)[first(&v136)] as u64);
										v161 = (l64(v84)[first(&v136)] as u64);
										v162 = (l64(v85)[first(&v136)] as u64);
										v163 = i87d7a0445280c354(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
										v164 = bsl_r(v136, v163, v68);
										v167 = v164;
										break 'b27;
									} else {
										v167 = v68;
										break 'b27;
									}
								}
								v168 = bsl_r(v137, splat(0u32 as u32), v167);
								v169 = (words1(v168)[first(&v120)] as u32);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v132, a3, v169);
								(v144, v145) = (v139, v168);
								break 'b21;
							} else {
								(v144, v145) = (v67, v68);
								break 'b21;
							}
						}
						v146 = bic_r(v74, v59);
						v147 = any(&v146);
						if v147 {
							v173 = bsl_r(v146, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66, v67, v68) = (v146, v173, v144, v145);
							continue 'l3;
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
			if v61 {
				i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i840cbc0c1c2a4eda(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				iaab65df15c80f8f9(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `merge_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i844b86162d0326de(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i848edba5063ddeec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	'b3: {
		v0 = k;
		v13 = mul_r(splat(8u32 as u32), a3);
		v16 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(1u32 as u32))));
		v19 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v16), 1);
		v21 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v19)));
		v24 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(4u32 as u32))));
		v27 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v24), 1);
		v30 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(2u32 as u32))));
		v33 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v30), 1);
		v35 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v33)));
		v38 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(6u32 as u32))));
		v41 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v38), 1);
		v44 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(7u32 as u32))));
		v47 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v44), 1);
		v50 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(3u32 as u32))));
		v53 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v50), 1);
		v55 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v53)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v57 = (l64(v21)[first(&v0)] as u64);
		v59 = eq64(v21, splat64(v57 as u64));
		v60 = bic_r(v0, v59);
		v61 = (l64(v35)[first(&v0)] as u64);
		v63 = eq64(v35, splat64(v61 as u64));
		v64 = bic_r(v0, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(v55)[first(&v0)] as u64);
		v68 = eq64(v55, splat64(v66 as u64));
		v69 = bic_r(v0, v68);
		v70 = orr_r(v65, v69);
		v71 = any(&v70);
		if v71 {
			i4325a9add52c86d8(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, splat64(a2 as u64));
			v74 = fla(cx.fp as u64 + 24576, 168);
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 24576), &v0, 168);
			break 'b3;
		} else {
			ia6a59f7f56815108(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v57, v27, v61, v41, v47, v66, a2);
			v78 = fla(cx.fp as u64 + 24576, 168);
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 24576), &v0, 168);
			break 'b3;
		}
	}
	v81 = fla(cx.fp as u64 + 11776, 168);
	cpyb((cx.fp as u64 + 11776), (cx.fp as u64 + 6400), &v0, 168);
	return ;
}

/// `phase_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i848f8e43d51f47f2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64) {
	let mut v14: R<1>;
	let mut v23: u32;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v76: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u64;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: u32;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v196: R<1>;
	let mut v198: R<2>;
	let mut v201: R<1>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v209: R<2>;
	let mut v213: u64;
	let mut v216: R<1>;
	let mut v217: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v246: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: u32;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v286: u64;
	let mut v289: u64;
	let mut v292: u64;
	let mut v297: u32;
	let mut v305: u32;
	let mut v313: u32;
	let mut v316: u64;
	let mut v317: R<2>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v329: u32;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v347: R<1>;
	let mut v351: u64;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v357: R<1>;
	let mut v359: R<1>;
	v14 = k;
	v23 = 0u32;
	v41 = (l64(a0)[first(&v14)] as u64);
	v43 = eq64(a0, splat64(v41 as u64));
	v44 = bic_r(v14, v43);
	v45 = (l64(a1)[first(&v14)] as u64);
	v47 = eq64(a1, splat64(v45 as u64));
	v48 = bic_r(v14, v47);
	v49 = orr_r(v44, v48);
	v50 = (l64(a3)[first(&v14)] as u64);
	v52 = eq64(a3, splat64(v50 as u64));
	v53 = bic_r(v14, v52);
	v54 = orr_r(v49, v53);
	v55 = any(&v54);
	if v55 {
		v57 = add64(a0, splat64(184u64 as u64));
		v58 = lda_u64(v57, v14);
		v60 = lda_u32(add64(v58, splat64(0u64 as u64)), v14);
		v61 = lda_u64(a1, v14);
		v63 = lda_u32(add64(v61, splat64(0u64 as u64)), v14);
		v64 = lda_u64(a1, v14);
		v66 = lda_u32(add64(v64, splat64(4u64 as u64)), v14);
		v67 = sub_r(v63, v66);
		(v71, v72, v73) = (v14, splat(0u32 as u32), splat(v23 as u32));
		'l3: loop {
			'b8: {
				v74 = any(&v71);
				if v74 {
					v118 = clt_r(v72, v60);
					v119 = and_r(v71, v118);
					v120 = any(&v119);
					if v120 {
						v123 = fla(cx.fp as u64 + 13824, 64);
						v126 = add64(v123, mul64(cat_w(v72, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v127 = lda_u64(v57, v119);
						v131 = lda_u8(add64(v127, cat_w(add_r(splat(32u32 as u32), v72), R([vdupq_n_u32(0); 1]))), v119);
						v134 = ceq_r(v131, splat(1u32 as u32));
						v135 = and_r(v119, v134);
						v136 = bic_r(v119, v134);
						v138 = bsl_r(v136, splat(65540u32 as u32), bsl_r(v135, splat(8u32 as u32), v73));
						sta_u32(v126, v119, v138);
						if v120 {
							v143 = bsl_r(v119, add_r(v72, splat(1u32 as u32)), v72);
							(v71, v72, v73) = (v119, v143, v138);
							continue 'l3;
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
			v76 = (cx.fp as u64 + 15872);
			core::ptr::write_bytes((v76 as u64) as *mut u8, 0, 24);
			(((v76 as u64)) as *mut u32).write_unaligned(65540u32);
			v79 = (cx.fp as u64 + 15876);
			(((v79 as u64)) as *mut u32).write_unaligned(8u32);
			v81 = (cx.fp as u64 + 15880);
			(((v81 as u64)) as *mut u32).write_unaligned(4u32);
			v83 = (cx.fp as u64 + 15884);
			(((v83 as u64)) as *mut u32).write_unaligned(4u32);
			v85 = (cx.fp as u64 + 15888);
			(((v85 as u64)) as *mut u32).write_unaligned(4u32);
			v87 = (cx.fp as u64 + 15892);
			(((v87 as u64)) as *mut u32).write_unaligned(4u32);
			v89 = (cx.fp as u64 + 16640);
			core::ptr::write_bytes((v89 as u64) as *mut u8, 0, 8);
			(((v89 as u64)) as *mut u32).write_unaligned(65540u32);
			v92 = (cx.fp as u64 + 16644);
			(((v92 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = fla(cx.fp as u64 + 13824, 64);
			v95 = lda_u64(v57, v14);
			v97 = lda_u8(add64(v95, splat64(48u64 as u64)), v14);
			v98 = v97;
			v99 = (words1(v60)[first(&v14)] as u32);
			v100 = (words1(v98)[first(&v14)] as u32);
			v101 = (words1(v66)[first(&v14)] as u32);
			v102 = i6a42af67d5394dd5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v94, v99, v100, v101);
			v103 = (words1(v63)[first(&v14)] as u32);
			v104 = ibe9e59d305d95bfe(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v76, 6u32, 0u32, v103);
			v105 = (words1(v67)[first(&v14)] as u32);
			v106 = ibe9e59d305d95bfe(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v89, 2u32, 0u32, v105);
			v107 = ceq_r(v102, splat(4294967295u32 as u32));
			v109 = orr_r(v107, ceq_r(v104, splat(4294967295u32 as u32)));
			v112 = orr_r(v109, ceq_r(v106, splat(4294967295u32 as u32)));
			v113 = and_r(v14, v112);
			v114 = bic_r(v14, v113);
			v115 = any(&v114);
			if v115 {
				'b17: {
					v146 = add64(a0, splat64(200u64 as u64));
					v147 = lda_u32(v146, v114);
					v149 = cne_r(v147, splat(4294967295u32 as u32));
					v150 = and_r(v114, v149);
					v151 = any(&v150);
					if v151 {
						'b18: {
							v154 = fla(cx.fp as u64 + 17664, 80);
							v155 = lda_u32(v146, v150);
							v156 = fla(cx.fp as u64 + 20224, 80);
							v157 = (l64(a0)[first(&v150)] as u64);
							v159 = eq64(a0, splat64(v157 as u64));
							v160 = bic_r(v150, v159);
							v161 = any(&v160);
							if v161 {
								ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v150, a0, v155);
								v172 = fla(cx.fp as u64 + 34304, 80);
								cpyb((cx.fp as u64 + 20224), (cx.fp as u64 + 34304), &v150, 80);
								break 'b18;
							} else {
								ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v150, v157, v155);
								v176 = fla(cx.fp as u64 + 34304, 80);
								cpyb((cx.fp as u64 + 20224), (cx.fp as u64 + 34304), &v150, 80);
								break 'b18;
							}
						}
						cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 20224), &v150, 80);
						v180 = lda_u32(v146, v150);
						v181 = lda_u32(v146, v150);
						v182 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v150, a0, v181);
						v184 = lda_u64(add64(v182, splat64(336u64 as u64)), v150);
						v185 = lo::<1, 2>(v184);
						v186 = fla(cx.fp as u64 + 17712, 80);
						v187 = ld_u32(((cx.fp as u64 + 17712)) as *const u8, iota(0), 80);
						v188 = add_r(v102, splat(8u32 as u32));
						{ let i = words1(v188); stj_u32(v150, v187, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v192 = add_r(v102, splat(208u32 as u32));
						{ let i = words1(v192); stj_u32(v150, v180, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v196 = add_r(v102, splat(144u32 as u32));
						v198 = add64(splat64(a2 as u64), cat_w(v196, R([vdupq_n_u32(0); 1])));
						{ let i = words1(v196); stj_u64(v150, cat_w(v185, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v201 = add_r(v102, splat(4u32 as u32));
						v203 = add64(splat64(a2 as u64), cat_w(v201, R([vdupq_n_u32(0); 1])));
						v204 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v150, v201), 1);
						{ let i = words1(v201); stj_u32(v150, orr_r(v204, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b21: {
					v164 = fla(cx.fp as u64 + 17664, 216);
					v165 = (l64(a0)[first(&v114)] as u64);
					v167 = eq64(a0, splat64(v165 as u64));
					v168 = bic_r(v114, v167);
					v169 = any(&v168);
					if v169 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v114, a0);
						v209 = fla(cx.fp as u64 + 40960, 216);
						cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 40960), &v114, 216);
						break 'b21;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v114, v165);
						v213 = (cx.fp as u64 + 40960);
						cpy(at((cx.fp as u64 + 17664), iota(0), 216), [(v213 as u64); 8], &v114, 216);
						break 'b21;
					}
				}
				'b24: {
					v216 = ld_u32(((cx.fp as u64 + 17664)) as *const u8, iota(0), 216);
					v217 = (((cx.fp as u64 + 17664).wrapping_add(first(&v114) as u64 * 216)) as *const u32).read_unaligned();
					v218 = ib48b9aef8a6e4c15(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v114, a2, a5, 1u32, v102, v217, true);
					v219 = ceq_r(v218, R([vdupq_n_u32(0); 1]));
					v220 = v219;
					v221 = bic_r(v114, v220);
					v222 = any(&v221);
					if v222 {
						v224 = ib48b9aef8a6e4c15(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v221, a2, a5, 1u32, v104, 0u32, false);
						v226 = bsl_r(v221, ceq_r(v224, R([vdupq_n_u32(0); 1])), v219);
						v229 = v226;
						break 'b24;
					} else {
						v229 = v219;
						break 'b24;
					}
				}
				'b27: {
					v230 = v229;
					v231 = bic_r(v114, v230);
					v232 = any(&v231);
					if v232 {
						v234 = ib48b9aef8a6e4c15(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v231, a2, a5, 1u32, v106, 0u32, false);
						v236 = bsl_r(v231, ceq_r(v234, R([vdupq_n_u32(0); 1])), v229);
						v239 = v236;
						break 'b27;
					} else {
						v239 = v229;
						break 'b27;
					}
				}
				v240 = v239;
				v241 = and_r(v114, v240);
				v242 = orr_r(v113, v241);
				v243 = bic_r(v114, v242);
				v244 = any(&v243);
				if v244 {
					'b32: {
						v246 = lda_u64(v57, v243);
						v248 = lda_u32(add64(v246, splat64(12u64 as u64)), v243);
						v249 = cne_r(v248, splat(0u32 as u32));
						v250 = ceq_r(v249, R([vdupq_n_u32(0); 1]));
						v251 = v250;
						v252 = and_r(v243, v251);
						v253 = any(&v252);
						if v253 {
							v256 = (words1(v66)[first(&v252)] as u32);
							v257 = i227da738488c83bd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v252, a2, a5, 1u32, v102, v256);
							v259 = bsl_r(v252, ceq_r(v257, R([vdupq_n_u32(0); 1])), v250);
							v262 = v259;
							break 'b32;
						} else {
							v262 = v250;
							break 'b32;
						}
					}
					'b35: {
						v263 = v262;
						v264 = bic_r(v243, v263);
						v265 = any(&v264);
						if v265 {
							v267 = (words1(v67)[first(&v264)] as u32);
							v268 = i227da738488c83bd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v264, a2, a5, 1u32, v106, v267);
							v270 = bsl_r(v264, ceq_r(v268, R([vdupq_n_u32(0); 1])), v262);
							v273 = v270;
							break 'b35;
						} else {
							v273 = v262;
							break 'b35;
						}
					}
					v274 = v273;
					v275 = and_r(v243, v274);
					v276 = orr_r(v242, v275);
					v277 = bic_r(v243, v276);
					v278 = any(&v277);
					if v278 {
						'b41: {
							(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
							(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
							(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
							v286 = a2.wrapping_add(336u64);
							(((v286 as u64)) as *mut u64).write_unaligned((l64(cat_w(v102, R([vdupq_n_u32(0); 1])))[last(&v277)] as u64));
							v289 = a2.wrapping_add(344u64);
							(((v289 as u64)) as *mut u64).write_unaligned((l64(cat_w(v104, R([vdupq_n_u32(0); 1])))[last(&v277)] as u64));
							v292 = a2.wrapping_add(352u64);
							(((v292 as u64)) as *mut u64).write_unaligned((l64(cat_w(v106, R([vdupq_n_u32(0); 1])))[last(&v277)] as u64));
							if v278 {
								v297 = 360u32;
								'l40: loop {
									(((a2.wrapping_add(((v297 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v278 {
										v305 = v297.wrapping_add(4u32);
										if v278 {
											if ((v305 < 432u32)) {
												v297 = v305;
												continue 'l40;
											} else {
												break 'b41;
											}
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								}
							} else {
								break 'b41;
							}
						}
						'b49: {
							if v278 {
								v313 = 0u32;
								'l48: loop {
									v316 = a2.wrapping_add(((432u32.wrapping_add(v313) as u64)));
									v317 = lda_u64(v57, v277);
									v320 = lda_u32(add64(v317, splat64(((v313 as u64)) as u64)), v277);
									(((v316 as u64)) as *mut u32).write_unaligned((words1(v320)[last(&v277)] as u32));
									if v278 {
										v329 = v313.wrapping_add(4u32);
										if v278 {
											if ((v329 < 128u32)) {
												v313 = v329;
												continue 'l48;
											} else {
												break 'b49;
											}
										} else {
											break 'b49;
										}
									} else {
										break 'b49;
									}
								}
							} else {
								break 'b49;
							}
						}
						'b60: {
							v323 = v249;
							v324 = and_r(v277, v323);
							v325 = any(&v324);
							if v325 {
								v337 = (words1(v66)[first(&v324)] as u32);
								v338 = i63ff1c671072d2ad(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v324, a0, a2, v337, a5);
								v340 = ceq_r(v338, splat(4294967295u32 as u32));
								v341 = and_r(v324, v340);
								v342 = orr_r(v276, v341);
								v343 = bic_r(v324, v342);
								v344 = any(&v343);
								if v344 {
									v351 = a2.wrapping_add(392u64);
									(((v351 as u64)) as *mut u64).write_unaligned((l64(cat_w(v338, R([vdupq_n_u32(0); 1])))[last(&v343)] as u64));
									v347 = v342;
									break 'b60;
								} else {
									v347 = v342;
									break 'b60;
								}
							} else {
								v347 = v276;
								break 'b60;
							}
						}
						v348 = bic_r(v277, v347);
						v349 = any(&v348);
						if v349 {
							v357 = lda_u32(add64(a3, splat64(32u64 as u64)), v348);
							v359 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v348, a5, a4, cat_w(v357, R([vdupq_n_u32(0); 1])));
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
		}
	} else {
		ie3f76e7c24da03f6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v14, v41, v45, a2, v50, a4, a5);
		return ;
	}
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84a06cebc8f44c9e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v12: R<1>;
	let mut v22: u8;
	let mut v24: bool;
	let mut v29: i64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v68: u8;
	let mut v60: u64;
	let mut v61: u32;
	let mut v66: u8;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u32;
	let mut v77: u32;
	let mut v81: bool;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u8;
	let mut v102: u32;
	let mut v103: u8;
	let mut v104: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v116: u8;
	let mut v119: u8;
	let mut v140: u32;
	let mut v141: i64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: u8;
	let mut v129: u8;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: i64;
	let mut v155: i64;
	let mut v159: u64;
	let mut v160: bool;
	let mut v132: u32;
	let mut v165: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v197: i64;
	let mut v191: bool;
	let mut v198: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v250: u64;
	let mut v251: u64;
	let mut v253: u64;
	let mut v255: i64;
	let mut v264: bool;
	let mut v265: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v207: u64;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v216: i64;
	let mut v221: i64;
	let mut v223: u64;
	let mut v224: u64;
	let mut v227: u64;
	let mut v228: u32;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v276: R<1>;
	let mut v277: u32;
	let mut v270: R<1>;
	let mut v266: bool;
	let mut v545: u32;
	let mut v547: bool;
	let mut v550: bool;
	let mut v235: u32;
	let mut v278: bool;
	let mut v271: u64;
	let mut v272: u64;
	let mut v301: R<1>;
	let mut v302: u64;
	let mut v303: u64;
	let mut v304: bool;
	let mut v305: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v551: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v306: bool;
	let mut v369: u64;
	let mut v377: R<1>;
	let mut v378: u64;
	let mut v379: bool;
	let mut v380: bool;
	let mut v381: R<1>;
	let mut v373: bool;
	let mut v374: R<1>;
	let mut v288: u64;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v280: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v382: bool;
	let mut v375: bool;
	let mut v298: u32;
	let mut v319: u64;
	let mut v321: u64;
	let mut v322: bool;
	let mut v324: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v335: u64;
	let mut v336: u64;
	let mut v339: u64;
	let mut v342: u64;
	let mut v345: u64;
	let mut v346: u64;
	let mut v395: u64;
	let mut v396: i64;
	let mut v397: u64;
	let mut v399: i64;
	let mut v400: bool;
	let mut v404: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v467: bool;
	let mut v468: R<1>;
	let mut v415: u64;
	let mut v418: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v491: R<1>;
	let mut v492: u64;
	let mut v493: u64;
	let mut v494: bool;
	let mut v495: R<1>;
	let mut v469: bool;
	let mut v470: R<1>;
	let mut v353: u64;
	let mut v435: R<1>;
	let mut v436: u64;
	let mut v474: u32;
	let mut v496: bool;
	let mut v437: bool;
	let mut v475: u64;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v483: u32;
	let mut v509: u64;
	let mut v511: u64;
	let mut v512: bool;
	let mut v514: bool;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v445: u64;
	let mut v446: i64;
	let mut v447: u64;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v525: u64;
	let mut v528: u64;
	let mut v529: u64;
	let mut v454: u64;
	let mut v536: u64;
	'b3: {
		v12 = k;
		v22 = 0u8;
		v24 = false;
		v29 = 0i64;
		v42 = (cx.fp as u64 + 1280);
		core::ptr::write_bytes((v42 as u64) as *mut u8, 0, 24);
		(((v42 as u64)) as *mut u64).write_unaligned(a1);
		v45 = (cx.fp as u64 + 1288);
		(((v45 as u64)) as *mut u32).write_unaligned(a2);
		v47 = (cx.fp as u64 + 1292);
		(((v47 as u64)) as *mut u32).write_unaligned(a3);
		v49 = (cx.fp as u64 + 1296);
		(((v49 as u64)) as *mut u8).write_unaligned((true as u8));
		v51 = v42.wrapping_add(8u64);
		v52 = (((v51 as u64)) as *const u32).read_unaligned();
		v53 = v42.wrapping_add(12u64);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		if ((v52 >= v54)) {
			(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v68 = 0u8;
			break 'b3;
		} else {
			v60 = (((v42 as u64)) as *const u64).read_unaligned();
			v61 = (((v51 as u64)) as *const u32).read_unaligned();
			(((v51 as u64)) as *mut u32).write_unaligned(v61.wrapping_add(1u32));
			v66 = (((v60.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
			v68 = v66;
			break 'b3;
		}
	}
	'b8: {
		v71 = splat(if ((((v68 as u32)) != 1u32)) { u32::MAX } else { 0 });
		v72 = and_r(v12, v71);
		v73 = bic_r(v12, v72);
		v74 = any(&v73);
		if v74 {
			'b9: {
				v76 = (((v51 as u64)) as *const u32).read_unaligned();
				v77 = (((v53 as u64)) as *const u32).read_unaligned();
				if ((v76 >= v77)) {
					(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
					v87 = 0u8;
					break 'b9;
				} else {
					if v74 {
						v93 = (((v42 as u64)) as *const u64).read_unaligned();
						v94 = (((v51 as u64)) as *const u32).read_unaligned();
						(((v51 as u64)) as *mut u32).write_unaligned(v94.wrapping_add(1u32));
						v99 = (((v93.wrapping_add(((v94 as u64))) as u64)) as *const u8).read_unaligned();
						v87 = v99;
						break 'b9;
					} else {
						v87 = v22;
						break 'b9;
					}
				}
			}
			'b15: {
				v88 = (v87 as u32);
				icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, a0);
				v90 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
				(((a0 as u64)) as *mut u64).write_unaligned(v90);
				if v74 {
					(v102, v103) = (0u32, v22);
					'l14: loop {
						'b20: {
							v104 = a0.wrapping_add(80u64);
							v106 = v104.wrapping_add(((v102 as u64)));
							v107 = (((v51 as u64)) as *const u32).read_unaligned();
							v108 = (((v53 as u64)) as *const u32).read_unaligned();
							if ((v107 >= v108)) {
								(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
								v116 = if any(&v73) { 0u8 } else { v103 };
								v119 = v116;
								break 'b20;
							} else {
								if v74 {
									v122 = (((v42 as u64)) as *const u64).read_unaligned();
									v123 = (((v51 as u64)) as *const u32).read_unaligned();
									(((v51 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
									v128 = (((v122.wrapping_add(((v123 as u64))) as u64)) as *const u8).read_unaligned();
									v129 = if any(&v73) { v128 } else { v103 };
									v119 = v129;
									break 'b20;
								} else {
									v119 = v103;
									break 'b20;
								}
							}
						}
						(((v106 as u64)) as *mut u8).write_unaligned(v119);
						if v74 {
							v132 = v102.wrapping_add(1u32);
							if v74 {
								if ((v132 < 256u32)) {
									(v102, v103) = (v132, v119);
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
			'b24: {
				if v74 {
					(v140, v141) = (0u32, v29);
					'l23: loop {
						v142 = a0.wrapping_add(336u64);
						v145 = v142.wrapping_add((((v140 as u64)).wrapping_mul(4u64)));
						v146 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
						v148 = (((v146 as u64)) as u64);
						v150 = (v148.wrapping_shr(1u64 as u32) as i64);
						v155 = if any(&v73) { ((v150 ^ (((((v148 & 1u64)) as i64)).wrapping_neg()))) } else { v141 };
						(((v145 as u64)) as *mut i32).write_unaligned(((v155 as i32)));
						if v74 {
							v165 = v140.wrapping_add(1u32);
							if v74 {
								if ((v165 < 256u32)) {
									(v140, v141) = (v165, v155);
									continue 'l23;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
				} else {
					break 'b24;
				}
			}
			v159 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
			v160 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
			if ((!v160)) {
				v81 = false;
				break 'b8;
			} else {
				if v74 {
					'b45: {
						v176 = splat(if ((v88 == 0u32)) { u32::MAX } else { 0 });
						v177 = and_r(v73, v176);
						v178 = bic_r(v73, v176);
						v179 = any(&v177);
						if v179 {
							v183 = splat(if ((v159 > 64u64)) { u32::MAX } else { 0 });
							v184 = and_r(v177, v183);
							v185 = orr_r(v72, v184);
							v186 = bic_r(v177, v185);
							v187 = any(&v186);
							if v187 {
								(v195, v196, v197) = (v186, 0u32, v29);
								'l46: loop {
									v198 = any(&v195);
									if v198 {
										v202 = splat(if ((((v196 as u64)) < v159)) { u32::MAX } else { 0 });
										v203 = and_r(v195, v202);
										v204 = any(&v203);
										if v204 {
											v207 = a0.wrapping_add(1360u64);
											v210 = v207.wrapping_add((((v196 as u64)).wrapping_mul(16u64)));
											v211 = v210.wrapping_add(0u64);
											v212 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v203, v42);
											v214 = (((v212 as u64)) as u64);
											v216 = (v214.wrapping_shr(1u64 as u32) as i64);
											v221 = if any(&v203) { ((v216 ^ (((((v214 & 1u64)) as i64)).wrapping_neg()))) } else { v197 };
											(((v211 as u64)) as *mut i64).write_unaligned(v221);
											v223 = v210.wrapping_add(8u64);
											v224 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v203, v42);
											(((v223 as u64)) as *mut i64).write_unaligned(((v224 as i64)));
											v227 = a0.wrapping_add(16u64);
											v228 = v196.wrapping_add(1u32);
											(((v227 as u64)) as *mut u64).write_unaligned(((v228 as u64)));
											v231 = bic_r(v203, v185);
											v232 = any(&v231);
											if v232 {
												v235 = if any(&v231) { v228 } else { v196 };
												(v195, v196, v197) = (v231, v235, v221);
												continue 'l46;
											} else {
												v190 = v185;
												break 'b45;
											}
										} else {
											v190 = v185;
											break 'b45;
										}
									} else {
										v190 = v185;
										break 'b45;
									}
								}
							} else {
								v190 = v185;
								break 'b45;
							}
						} else {
							v190 = v72;
							break 'b45;
						}
					}
					'b53: {
						v191 = any(&v178);
						if v191 {
							'b58: {
								v239 = splat(if ((v88 == 1u32)) { u32::MAX } else { 0 });
								v240 = and_r(v178, v239);
								v241 = bic_r(v178, v239);
								v242 = any(&v240);
								if v242 {
									'b64: {
										v250 = a0.wrapping_add(24u64);
										v251 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, v42);
										v253 = (((v251 as u64)) as u64);
										v255 = (v253.wrapping_shr(1u64 as u32) as i64);
										(((v250 as u64)) as *mut i64).write_unaligned(((v255 ^ (((((v253 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											(v276, v277) = (v240, 0u32);
											'l63: loop {
												'b75: {
													v278 = any(&v276);
													if v278 {
														v283 = splat(if ((v277 < 4096u32)) { u32::MAX } else { 0 });
														v284 = and_r(v276, v283);
														v285 = any(&v284);
														if v285 {
															v288 = a0.wrapping_add(2384u64);
															(((v288.wrapping_add((((v277 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
															v293 = bic_r(v284, v190);
															v294 = any(&v293);
															if v294 {
																v298 = if any(&v293) { v277.wrapping_add(1u32) } else { v277 };
																(v276, v277) = (v293, v298);
																continue 'l63;
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													} else {
														break 'b75;
													}
												}
												v280 = bic_r(v240, v190);
												v270 = v280;
												break 'b64;
											}
										} else {
											v270 = v240;
											break 'b64;
										}
									}
									v271 = a0.wrapping_add(32u64);
									v272 = a0.wrapping_add(40u64);
									if any(&v270) { (((v272 as u64)) as *mut u64).write_unaligned(0u64); }
									if any(&v270) { (((v271 as u64)) as *mut u64).write_unaligned(0u64); }
									(v301, v302, v303, v304, v305) = (v270, 0u64, 0u64, false, v190);
									'l70: loop {
										'b84: {
											v306 = any(&v301);
											if v306 {
												v314 = splat(if ((v302 < v159)) { u32::MAX } else { 0 });
												v315 = and_r(v301, v314);
												v316 = any(&v315);
												if v316 {
													'b98: {
														v319 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v315, v42);
														v321 = if any(&v315) { v303.wrapping_add(v319) } else { v303 };
														v322 = (v302 > 0u64);
														v324 = (v322 & ((v319 == 0u64)));
														v327 = splat(if ((v324 | ((v321 >= 4096u64)))) { u32::MAX } else { 0 });
														v328 = and_r(v315, v327);
														v329 = if any(&v328) { false } else { v304 };
														v330 = orr_r(v305, v328);
														v331 = bic_r(v315, v330);
														v332 = any(&v331);
														if v332 {
															v335 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v331, v42);
															v336 = a0.wrapping_add(2384u64);
															v339 = v336.wrapping_add((((v321 as u64)).wrapping_mul(4u64)));
															(((v339 as u64)) as *mut u32).write_unaligned(((v335 as u32)));
															v342 = (((v271 as u64)) as *const u64).read_unaligned();
															(((v271 as u64)) as *mut u64).write_unaligned(v342.wrapping_add(1u64));
															v345 = v335.wrapping_mul(v335);
															v346 = (((v272 as u64)) as *const u64).read_unaligned();
															(((v272 as u64)) as *mut u64).write_unaligned(v346.wrapping_add(v345));
															break 'b98;
														} else {
															break 'b98;
														}
													}
													if v332 {
														v353 = if any(&v331) { v302.wrapping_add(1u64) } else { v302 };
														(v301, v302, v303, v304, v305) = (v331, v353, v321, v329, v330);
														continue 'l70;
													} else {
														(v308, v309) = (v330, v329);
														break 'b84;
													}
												} else {
													(v308, v309) = (v305, v304);
													break 'b84;
												}
											} else {
												(v308, v309) = (v305, v304);
												break 'b84;
											}
										}
										v310 = bic_r(v270, v308);
										v311 = any(&v310);
										if v311 {
											(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
											(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
											(v264, v265) = (v309, v308);
											break 'b58;
										} else {
											(v264, v265) = (v309, v308);
											break 'b58;
										}
									}
								} else {
									(v264, v265) = (false, v190);
									break 'b58;
								}
							}
							v266 = any(&v241);
							if v266 {
								'b79: {
									v363 = splat(if ((v88 == 2u32)) { u32::MAX } else { 0 });
									v364 = and_r(v241, v363);
									v365 = bic_r(v241, v363);
									v366 = any(&v364);
									if v366 {
										v369 = (cx.fp as u64 + 2560);
										{ let f = [(v42 as u64); 8]; core::ptr::copy(f[first(&v364)] as *const u8, (v369 as u64) as *mut u8, 24); }
										(v377, v378, v379, v380, v381) = (v364, 0u64, v24, v264, v265);
										'l78: loop {
											'b95: {
												v382 = any(&v377);
												if v382 {
													v390 = splat(if ((v378 < v159)) { u32::MAX } else { 0 });
													v391 = and_r(v377, v390);
													v392 = any(&v391);
													if v392 {
														v395 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v391, v42);
														v396 = (v395 as i64);
														v397 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v391, v42);
														v399 = (((v396 as u64)) as i64);
														v400 = (v399 >= (0i64 as i64));
														v404 = if any(&v391) { ((v400 & ((((v399 as u64)) < 4294967296u64)))) } else { v379 };
														v406 = splat(if ((!v404)) { u32::MAX } else { 0 });
														v407 = and_r(v391, v406);
														v408 = if any(&v407) { false } else { v380 };
														v409 = orr_r(v381, v407);
														v410 = bic_r(v391, v409);
														v411 = any(&v410);
														if v411 {
															v415 = if any(&v410) { v378.wrapping_add(1u64) } else { v378 };
															(v377, v378, v379, v380, v381) = (v410, v415, v404, v408, v409);
															continue 'l78;
														} else {
															(v384, v385) = (v409, v408);
															break 'b95;
														}
													} else {
														(v384, v385) = (v381, v380);
														break 'b95;
													}
												} else {
													(v384, v385) = (v381, v380);
													break 'b95;
												}
											}
											v386 = bic_r(v364, v384);
											v387 = any(&v386);
											if v387 {
												v418 = (v159 > 1024u64);
												v419 = splat(if v418 { u32::MAX } else { 0 });
												v420 = bic_r(v386, v419);
												v421 = ((((base_on(&v420, (v49 as u64)) as u64)) as *const u8).read_unaligned() != 0);
												v424 = splat(if ((v418 | ((!v421)))) { u32::MAX } else { 0 });
												v425 = and_r(v386, v424);
												v426 = if any(&v425) { false } else { v385 };
												v427 = orr_r(v384, v425);
												v428 = bic_r(v386, v427);
												v429 = any(&v428);
												if v429 {
													i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v428, a0);
													(v435, v436) = (v428, 0u64);
													'l113: loop {
														v437 = any(&v435);
														if v437 {
															v440 = splat(if ((v436 < v159)) { u32::MAX } else { 0 });
															v441 = and_r(v435, v440);
															v442 = any(&v441);
															if v442 {
																v445 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v441, v369);
																v446 = (v445 as i64);
																v447 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v441, v369);
																ife6ac61744a9c5a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v441, a0, v446, v447);
																v449 = bic_r(v441, v427);
																v450 = any(&v449);
																if v450 {
																	v454 = if any(&v449) { v436.wrapping_add(1u64) } else { v436 };
																	(v435, v436) = (v449, v454);
																	continue 'l113;
																} else {
																	(v373, v374) = (v426, v427);
																	break 'b79;
																}
															} else {
																(v373, v374) = (v426, v427);
																break 'b79;
															}
														} else {
															(v373, v374) = (v426, v427);
															break 'b79;
														}
													}
												} else {
													(v373, v374) = (v426, v427);
													break 'b79;
												}
											} else {
												(v373, v374) = (v385, v384);
												break 'b79;
											}
										}
									} else {
										(v373, v374) = (v264, v265);
										break 'b79;
									}
								}
								v375 = any(&v365);
								if v375 {
									'b105: {
										v458 = splat(if ((v88 == 3u32)) { u32::MAX } else { 0 });
										v459 = and_r(v365, v458);
										v460 = bic_r(v365, v458);
										v461 = any(&v459);
										if v461 {
											'b112: {
												if ((!a4)) {
													if v461 {
														v474 = 0u32;
														'l114: loop {
															v475 = a0.wrapping_add(51536u64);
															(((v475.wrapping_add((((v474 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
															if v461 {
																v483 = v474.wrapping_add(1u32);
																if v461 {
																	if ((v483 < 8192u32)) {
																		v474 = v483;
																		continue 'l114;
																	} else {
																		(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
																		break 'b112;
																	}
																} else {
																	(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
																	break 'b112;
																}
															} else {
																(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
																break 'b112;
															}
														}
													} else {
														(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
														break 'b112;
													}
												} else {
													(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
													break 'b112;
												}
											}
											'l112: loop {
												'b123: {
													v496 = any(&v491);
													if v496 {
														v504 = splat(if ((v492 < v159)) { u32::MAX } else { 0 });
														v505 = and_r(v491, v504);
														v506 = any(&v505);
														if v506 {
															'b136: {
																v509 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v505, v42);
																v511 = if any(&v505) { v493.wrapping_add(v509) } else { v493 };
																v512 = (v492 > 0u64);
																v514 = (v512 & ((v509 == 0u64)));
																v517 = splat(if ((v514 | ((v511 >= 8192u64)))) { u32::MAX } else { 0 });
																v518 = and_r(v505, v517);
																v519 = if any(&v518) { false } else { v494 };
																v520 = orr_r(v495, v518);
																v521 = bic_r(v505, v520);
																v522 = any(&v521);
																if v522 {
																	v525 = a0.wrapping_add(51536u64);
																	v528 = v525.wrapping_add((((v511 as u64)).wrapping_mul(4u64)));
																	v529 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v521, v42);
																	(((v528 as u64)) as *mut u32).write_unaligned(((v529 as u32)));
																	break 'b136;
																} else {
																	break 'b136;
																}
															}
															if v522 {
																v536 = if any(&v521) { v492.wrapping_add(1u64) } else { v492 };
																(v491, v492, v493, v494, v495) = (v521, v536, v511, v519, v520);
																continue 'l112;
															} else {
																(v498, v499) = (v520, v519);
																break 'b123;
															}
														} else {
															(v498, v499) = (v495, v494);
															break 'b123;
														}
													} else {
														(v498, v499) = (v495, v494);
														break 'b123;
													}
												}
												v500 = bic_r(v459, v498);
												v501 = any(&v500);
												if v501 {
													(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
													(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
													(v467, v468) = (v499, v498);
													break 'b105;
												} else {
													(v467, v468) = (v499, v498);
													break 'b105;
												}
											}
										} else {
											(v467, v468) = (v373, v374);
											break 'b105;
										}
									}
									v469 = if any(&v460) { false } else { v467 };
									v470 = orr_r(v468, v460);
									(v245, v246) = (v470, v469);
									break 'b53;
								} else {
									(v245, v246) = (v374, v373);
									break 'b53;
								}
							} else {
								(v245, v246) = (v265, v264);
								break 'b53;
							}
						} else {
							(v245, v246) = (v190, false);
							break 'b53;
						}
					}
					'b67: {
						v247 = bic_r(v73, v245);
						v248 = ((((base_on(&v247, (v49 as u64)) as u64)) as *const u8).read_unaligned() != 0);
						if v248 {
							v545 = (((base_on(&v247, (v45 as u64)) as u64)) as *const u32).read_unaligned();
							v547 = if any(&v247) { ((v545 == a3)) } else { v248 };
							v550 = v547;
							break 'b67;
						} else {
							v550 = v248;
							break 'b67;
						}
					}
					v551 = if any(&v247) { v550 } else { v246 };
					v81 = v551;
					break 'b8;
				} else {
					v81 = false;
					break 'b8;
				}
			}
		} else {
			v81 = false;
			break 'b8;
		}
	}
	return v81;
}

/// `src_written`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84b53317617d931f(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v35: R<1>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v68: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v81: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v106: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	'b4: {
		v6 = k;
		v9 = 0u32;
		v18 = (l64(a0)[first(&v6)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v6, splat(0u32 as u32), splat(v9 as u32), splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = add64(a0, splat64(184u64 as u64));
						v42 = lda_u64(v41, v29);
						v44 = lda_u32(add64(v42, splat64(24u64 as u64)), v29);
						v46 = clt_r(v30, v44);
						v47 = and_r(v29, v46);
						v48 = any(&v47);
						if v48 {
							v51 = lda_u64(v41, v47);
							v56 = lda_u32(add64(v51, cat_w(add_r(splat(64u32 as u32), mul_r(v30, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v47);
							v57 = bsl_r(v47, v56, v31);
							v58 = ceq_r(v57, splat(8u32 as u32));
							v60 = orr_r(v58, ceq_r(v57, splat(16u32 as u32)));
							v62 = orr_r(v60, ceq_r(v57, splat(32u32 as u32)));
							v68 = bsl_r(v47, and_r(v32, orr_r(v62, ceq_r(and_r(v57, splat(((!6u32)) as u32)), splat(1u32 as u32)))), v32);
							if v48 {
								v72 = bsl_r(v47, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v47, v72, v57, v68);
								continue 'l3;
							} else {
								v35 = v68;
								break 'b9;
							}
						} else {
							v35 = v32;
							break 'b9;
						}
					} else {
						v35 = v32;
						break 'b9;
					}
				}
				v36 = add64(a0, splat64(184u64 as u64));
				v37 = lda_u64(v36, v6);
				v39 = lda_u32(add64(v37, splat64(12u64 as u64)), v6);
				(v75, v76, v77, v78) = (v6, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(v9 as u32));
				'l12: loop {
					'b17: {
						v79 = any(&v75);
						if v79 {
							v92 = lda_u64(v36, v75);
							v94 = lda_u32(add64(v92, splat64(24u64 as u64)), v75);
							v96 = clt_r(v76, v94);
							v97 = and_r(v75, v96);
							v98 = any(&v97);
							if v98 {
								'b22: {
									v101 = v77;
									v102 = bic_r(v97, v101);
									v103 = any(&v102);
									if v103 {
										v106 = lda_u64(v36, v102);
										v111 = lda_u32(add64(v106, cat_w(add_r(splat(64u32 as u32), mul_r(v76, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v102);
										v112 = bsl_r(v102, v111, v78);
										v114 = bsl_r(v102, ceq_r(v112, splat(32u32 as u32)), v77);
										(v117, v118) = (v114, v112);
										break 'b22;
									} else {
										(v117, v118) = (v77, v78);
										break 'b22;
									}
								}
								v119 = bsl_r(v97, v117, v77);
								if v98 {
									v122 = bsl_r(v97, add_r(v76, splat(1u32 as u32)), v76);
									(v75, v76, v77, v78) = (v97, v122, v119, v118);
									continue 'l12;
								} else {
									v81 = v119;
									break 'b17;
								}
							} else {
								v81 = v77;
								break 'b17;
							}
						} else {
							v81 = v77;
							break 'b17;
						}
					}
					v83 = and_r(v35, cle_r(v39, splat(3u32 as u32)));
					v87 = and_r(v83, ceq_r(and_r(ceq_r(v39, splat(2u32 as u32)), v81), R([vdupq_n_u32(0); 1])));
					v88 = v87;
					v89 = and_r(v6, v88);
					v90 = any(&v89);
					if v90 {
						v125 = lda_u64(v36, v89);
						v127 = lda_u32(add64(v125, splat64(0u64 as u64)), v89);
						v129 = bsl_r(v89, cle_r(v127, splat(16u32 as u32)), v87);
						v27 = v129;
						break 'b4;
					} else {
						v27 = v87;
						break 'b4;
					}
				}
			}
		} else {
			v25 = i116016eac934e015(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18);
			v27 = splat(if v25 { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v27;
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84d2cedf211282e1(cx: Cx) {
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
	i994afb9e2a42ac0d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8521471d8f9d5012(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ib5a60f2c3e7a8eb6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i52fb688ab0f84e24(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i2c73a6d621189c38(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}


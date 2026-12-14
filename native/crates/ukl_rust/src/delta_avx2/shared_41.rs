//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_sketch`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73be8b1858833cae(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i0bd6a36e48db3ec8(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ch_negates_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73c2fe7b3a51e646(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v107: R<1>;
	let mut v109: u32;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v24 = v18.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(a1)) as u64)));
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v30 = (((v18.wrapping_add(((v20.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((v18.wrapping_add(((v30.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((v24 as u64)) as *const u32).read_unaligned();
		v40 = (((v18.wrapping_add(((v20.wrapping_add(4u32.wrapping_mul(v35)) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = v40.wrapping_add(48u32);
		v45 = (((v18.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v45)) {
			(v48, v49, v50, v51, v52) = (v3, splat(v41 as u32), splat(if v17 { u32::MAX } else { 0 }), v7, 0u32);
			'l3: loop {
				'b9: {
					v53 = add_r(v49, splat(4u32 as u32));
					v56 = ld_u32(base_on(&v48, 0u64.wrapping_add((v18 as u64))), ix_on(v48, v53), 1);
					v57 = add_r(v49, splat(12u32 as u32));
					v60 = ld_u32(base_on(&v48, 0u64.wrapping_add((v18 as u64))), ix_on(v48, v57), 1);
					v63 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v60.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
					v66 = and_r(v63, ceq_r(and_r(v60, splat(255u32 as u32)), splat(255u32 as u32)));
					v67 = v66;
					v68 = and_r(v48, v67);
					v69 = any(&v68);
					if v69 {
						'b10: {
							v78 = ceq_r(v56, splat(v34 as u32));
							v79 = v78;
							v80 = bic_r(v68, v79);
							v81 = any(&v80);
							if v81 {
								v101 = (words1(v56)[first(&v80) & 7] as u32);
								v102 = i7b798359dfffa64e(cx, fp.wrapping_add(3584), v80, a0, v101, v34, true);
								v103 = bsl_r(v80, v102, v78);
								v106 = v103;
								break 'b10;
							} else {
								v106 = v78;
								break 'b10;
							}
						}
						v107 = bsl_r(v68, v106, v66);
						v84 = v107;
						break 'b9;
					} else {
						v84 = v66;
						break 'b9;
					}
				}
				v85 = v84;
				v86 = and_r(v48, v85);
				v87 = bsl_r(v86, splat(if true { u32::MAX } else { 0 }), v50);
				v88 = orr_r(v51, v86);
				v89 = bic_r(v48, v88);
				v90 = add_r(v49, splat(8u32 as u32));
				v93 = ld_u32(base_on(&v89, 0u64.wrapping_add((v18 as u64))), ix_on(v89, v90), 1);
				v98 = bsl_r(v89, add_r(v49, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v93)))), v49);
				v99 = any(&v89);
				if v99 {
					v109 = v52.wrapping_add(1u32);
					if v99 {
						if ((v109 < v45)) {
							(v48, v49, v50, v51, v52) = (v89, v98, v87, v88, v109);
							continue 'l3;
						} else {
							(v71, v72) = (v88, v87);
							break 'b4;
						}
					} else {
						(v71, v72) = (v88, v87);
						break 'b4;
					}
				} else {
					(v71, v72) = (v88, v87);
					break 'b4;
				}
			}
		} else {
			(v71, v72) = (v7, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v73 = bic_r(v3, v71);
	return bsl_r(v73, splat(if false { u32::MAX } else { 0 }), v72);
}

/// `ch_rules`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73cdd100faab693b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: bool;
	let mut v13: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v21: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = (v7 == 18446744073709551615u64);
		if v8 {
			v13 = 4294967295u32;
			break 'b3;
		} else {
			v11 = (v7 as u32);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		if ((v13 == 4294967295u32)) {
			v18 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v8 {
					v23 = 4294967295u32;
					break 'b9;
				} else {
					v21 = (v7 as u32);
					v23 = v21;
					break 'b9;
				}
			}
			if ((v23 == 4294967295u32)) {
				v18 = 0u32;
				break 'b6;
			} else {
				v27 = (fp as u64).wrapping_add(14592);
				v28 = (fp as u64).wrapping_add(26624);
				i04041f17cadaadc6(cx, fp.wrapping_add(17920), v0, a0, v23, v27.wrapping_sub(v28));
				v32 = (((v27.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v18 = v32;
				break 'b6;
			}
		}
	}
	return v18;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73e4cf5adc7a590f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u32, a2: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<1, 2>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73fc007295305bc5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a5)[first(&v1) & 7] as u64);
		v20 = eq64(a5, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a5, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v36 = add_r(a6, a7);
					v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v42 = lda_u32_o(add64(v38, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v27);
					ie6df6516aec065d4(cx, fp.wrapping_add(11776), v27, v35, a1, a5, v36, a4, v42, a3);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v46 = add_r(a7, splat(1u32 as u32));
			v32 = v46;
			break 'b5;
		} else {
			v30 = ib2af3a54f6073a00(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3, a4, v18, a6, a7);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `st_grouped`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73febd2a303ef46e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v9 = add_r(a1, splat(12u32 as u32));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v9), 1);
	v14 = R([{ let r = 0usize; vshlq_u32(and_r(v12, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))) }]);
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
	v18 = ceq_r(v17, splat(6u32 as u32));
	v19 = ceq_r(v14, splat(1u32 as u32));
	return and_r(v18, orr_r(v19, ceq_r(v14, splat(2u32 as u32))));
}

/// `ch_list_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i740194416c03d641(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v27: u32;
	let mut v60: u32;
	'b3: {
		v0 = k;
		v21 = (((a0.wrapping_add(((a1.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v21 == 0u32)) {
			v27 = 0u32;
			break 'b3;
		} else {
			if ((v21 == 2u32)) {
				v27 = 3u32;
				break 'b3;
			} else {
				if ((v21 == 3u32)) {
					v27 = 4u32;
					break 'b3;
				} else {
					if ((v21 == 4u32)) {
						v27 = 5u32;
						break 'b3;
					} else {
						if ((v21 == 8u32)) {
							v27 = 5u32;
							break 'b3;
						} else {
							if ((v21 == 9u32)) {
								v27 = 5u32;
								break 'b3;
							} else {
								if ((v21 == 5u32)) {
									v27 = 6u32;
									break 'b3;
								} else {
									if ((v21 == 6u32)) {
										v27 = 7u32;
										break 'b3;
									} else {
										if ((v21 == 10u32)) {
											v27 = 7u32;
											break 'b3;
										} else {
											if ((v21 == 11u32)) {
												v27 = 7u32;
												break 'b3;
											} else {
												if ((v21 == 7u32)) {
													v27 = 8u32;
													break 'b3;
												} else {
													v60 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v60 == 4294967295u32)) {
														v27 = 1u32;
														break 'b3;
													} else {
														v27 = 2u32;
														break 'b3;
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v27;
}

/// `member_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i741900340468457b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: i32;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	'b5: {
		v0 = k;
		v7 = 0i32;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = cne_r(lda_u8_o(add64(a0, splat64(64u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
				v21 = v20;
				v22 = and_r(v0, v21);
				v23 = bic_r(v0, v21);
				v24 = any(&v22);
				if v24 {
					v30 = i7fba1ecdc183208d(cx, fp.wrapping_add(6144), v22, a0, a1, a3);
					v32 = and_r(R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(1));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat(v7 as u32);
					break 'b6;
				}
			}
			'b9: {
				v36 = any(&v23);
				if v36 {
					v38 = i62dde098227b95b4(cx, fp.wrapping_add(6144), v23, a0, a2, a3);
					v40 = bsl_r(v23, and_r(v38, splat(1)), v35);
					v43 = v40;
					break 'b9;
				} else {
					v43 = v35;
					break 'b9;
				}
			}
			v44 = cne_r(v43, R([vdupq_n_u32(0); 1]));
			v28 = v44;
			break 'b5;
		} else {
			v26 = ic9358e52f98b6b6e(cx, fp.wrapping_add(0), v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `layer_serves`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74375bb5b31826c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v39: R<1>;
	let mut v55: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v71: u32;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v158: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v160: R<1>;
	let mut v176: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v193: u32;
	let mut v196: u32;
	'b4: {
		v7 = k;
		v22 = ceq_r(a2, splat(0u32 as u32));
		v23 = and_r(v7, v22);
		v24 = bic_r(v7, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u32(add64(a0, splat64(56u64 as u64)), v24);
			v29 = cle_r(a2, v28);
			(v34, v35, v36) = (v24, 0u32, v29);
			'l3: loop {
				'b9: {
					v37 = any(&v34);
					if v37 {
						v49 = and_r(clt_r(splat(v35 as u32), a2), v36);
						v50 = and_r(v34, v49);
						v51 = any(&v50);
						if v51 {
							v55 = lda_u64(add64(a0, splat64(24u64 as u64)), v50);
							v58 = lda_u8(add64(v55, splat64(((v35 as u64)) as u64)), v50);
							v59 = v58;
							v61 = (4u32.wrapping_mul(v35) as u64);
							v66 = bsl_r(v50, ceq_r(v59, and_r((lo::<1, 2>(shr64(a1, (v61 as u32) % 64))), splat(15u32 as u32))), v36);
							v67 = bic_r(v50, v23);
							v68 = any(&v67);
							if v68 {
								v71 = v35.wrapping_add(1u32);
								(v34, v35, v36) = (v67, v71, v66);
								continue 'l3;
							} else {
								v39 = v66;
								break 'b9;
							}
						} else {
							v39 = v36;
							break 'b9;
						}
					} else {
						v39 = v36;
						break 'b9;
					}
				}
				v40 = v39;
				v41 = and_r(v24, v40);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v43 = orr_r(v23, v41);
				v44 = bic_r(v24, v43);
				v45 = any(&v44);
				if v45 {
					'b16: {
						v74 = ceq_r(a2, splat(1u32 as u32));
						v75 = v74;
						v76 = and_r(v44, v75);
						v77 = add64(a0, splat64(32u64 as u64));
						v78 = lda_u64(v77, v76);
						v80 = and_r(v74, ne64(v78, splat64(0u64 as u64)));
						v81 = v80;
						v82 = and_r(v44, v81);
						v84 = lda_u32(add64(a0, splat64(40u64 as u64)), v82);
						v86 = and_r(v80, cne_r(v84, splat(2u32 as u32)));
						v87 = v86;
						v88 = and_r(v44, v87);
						v89 = any(&v88);
						if v89 {
							v92 = lda_u64(v77, v88);
							v95 = i5a70367540d01442(cx, fp.wrapping_add(5632), v88, v92, and_r((lo::<1, 2>(a1)), splat(15u32 as u32)));
							v97 = bsl_r(v88, ne64(v95, splat64(0u64 as u64)), v86);
							v100 = v97;
							break 'b16;
						} else {
							v100 = v86;
							break 'b16;
						}
					}
					v101 = v100;
					v102 = and_r(v44, v101);
					v103 = bsl_r(v102, splat(if true { u32::MAX } else { 0 }), v42);
					v104 = orr_r(v43, v102);
					v105 = bic_r(v44, v104);
					v106 = any(&v105);
					if v106 {
						v109 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v105), R([vdupq_n_u32(0); 1]));
						v110 = v109;
						v111 = bic_r(v105, v110);
						v112 = lda_u64(a0, v111);
						v114 = lda_u32_o(add64(v112, splat64(36u64 as u64)), v111);
						v115 = bsl_r(v111, v114, splat(0u32 as u32));
						(v118, v119, v120, v121) = (v105, 0u32, v104, v103);
						'l19: loop {
							'b24: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v115);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										v135 = i649d2490b33c610e(cx, fp.wrapping_add(5632), v131, a0, v119);
										v137 = lda_u32(add64(v135, splat64(0u64 as u64)), v131);
										v139 = lda_u32(add64(v135, splat64(4u64 as u64)), v131);
										v140 = ceq_r(v139, splat(2u32 as u32));
										v143 = orr_r(v140, ceq_r(v139, splat(3u32 as u32)));
										v144 = bic_r(v131, v143);
										v146 = and_r(cge_r(v137, a2), splat(1));
										v147 = ceq_r(v139, splat(0u32 as u32));
										v152 = cne_r(bsl_r(v144, and_r(and_r(v147, ceq_r(v137, a2)), splat(1)), v146), R([vdupq_n_u32(0); 1]));
										(v155, v156, v157) = (v131, 0u32, v152);
										'l25: loop {
											'b30: {
												v158 = any(&v155);
												if v158 {
													v171 = and_r(clt_r(splat(v156 as u32), a2), v157);
													v172 = and_r(v155, v171);
													v173 = any(&v172);
													if v173 {
														v176 = add64(v135, splat64(8u64 as u64));
														v180 = lda_u16(add64(v176, splat64(((2u32.wrapping_mul(v156) as u64)) as u64)), v172);
														v181 = v180;
														v183 = (4u32.wrapping_mul(v156) as u64);
														v188 = bsl_r(v172, ceq_r(v181, and_r((lo::<1, 2>(shr64(a1, (v183 as u32) % 64))), splat(15u32 as u32))), v157);
														v189 = bic_r(v172, v120);
														v190 = any(&v189);
														if v190 {
															v193 = v156.wrapping_add(1u32);
															(v155, v156, v157) = (v189, v193, v188);
															continue 'l25;
														} else {
															v160 = v188;
															break 'b30;
														}
													} else {
														v160 = v157;
														break 'b30;
													}
												} else {
													v160 = v157;
													break 'b30;
												}
											}
											v161 = bic_r(v131, v120);
											v162 = v160;
											v163 = and_r(v161, v162);
											v164 = bsl_r(v163, splat(if true { u32::MAX } else { 0 }), v121);
											v165 = orr_r(v120, v163);
											v166 = bic_r(v131, v165);
											v167 = any(&v166);
											if v167 {
												v196 = v119.wrapping_add(1u32);
												(v118, v119, v120, v121) = (v166, v196, v165, v164);
												continue 'l19;
											} else {
												(v124, v125) = (v165, v164);
												break 'b24;
											}
										}
									} else {
										(v124, v125) = (v120, v121);
										break 'b24;
									}
								} else {
									(v124, v125) = (v120, v121);
									break 'b24;
								}
							}
							v126 = bic_r(v105, v124);
							v127 = bsl_r(v126, splat(if false { u32::MAX } else { 0 }), v125);
							v32 = v127;
							break 'b4;
						}
					} else {
						v32 = v103;
						break 'b4;
					}
				} else {
					v32 = v42;
					break 'b4;
				}
			}
		} else {
			v32 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v32;
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i743e075e3447cc28(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64) {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	'b3: {
		v2 = k;
		v10 = 0u32;
		v30 = add64(a0, splat64(68u64 as u64));
		v31 = lda_u32(v30, v2);
		v33 = clt_r(a1, v31);
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = lda_u32(v30, v34);
			v39 = lda_u32(add64(a0, splat64(80u64 as u64)), v34);
			v42 = clt_r(a1, add_r(v37, v39));
			v43 = bic_r(v34, v42);
			v45 = bsl_r(v34, bsl_r(v43, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v48 = v45;
			break 'b3;
		} else {
			v48 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v49 = lda_u32(v30, v2);
		v51 = clt_r(a1, v49);
		v52 = bic_r(v2, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u32(v30, v52);
			v56 = add64(a0, splat64(80u64 as u64));
			v57 = lda_u32(v56, v52);
			v60 = clt_r(a1, add_r(v55, v57));
			v61 = and_r(v52, v60);
			v62 = bic_r(v52, v60);
			v63 = lda_u32(v30, v61);
			v64 = sub_r(a1, v63);
			v65 = lda_u32(v30, v62);
			v66 = sub_r(a1, v65);
			v67 = lda_u32(v56, v62);
			v70 = bsl_r(v52, bsl_r(v62, sub_r(v66, v67), v64), splat(0u32 as u32));
			v73 = v70;
			break 'b6;
		} else {
			v73 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v74 = add64(a0, splat64(72u64 as u64));
		v75 = lda_u32(v74, v2);
		v77 = ceq_r(v75, splat(2u32 as u32));
		v78 = bic_r(v2, v77);
		v80 = bsl_r(v78, splat(0u32 as u32), R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))) }]));
		v81 = lda_u32(v74, v2);
		v83 = ceq_r(v81, splat(2u32 as u32));
		v84 = and_r(v2, v83);
		v85 = bic_r(v2, v83);
		v86 = any(&v84);
		if v86 {
			v89 = lda_u32(add64(a0, splat64(64u64 as u64)), v84);
			v90 = sub_r(v89, v80);
			v92 = clt_r(splat(4096u32 as u32), v90);
			v93 = bic_r(v84, v92);
			v94 = bsl_r(v93, v90, splat(4096u32 as u32));
			v97 = v94;
			break 'b9;
		} else {
			v97 = splat(v10 as u32);
			break 'b9;
		}
	}
	v99 = lda_u32(add64(a0, splat64(64u64 as u64)), v85);
	v100 = bsl_r(v85, v99, v97);
	v101 = R([{ let r = 0usize; vshlq_u32(v80.0[r], vdupq_n_s32(-7)) }]);
	v103 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v105 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	v111 = add_r(v103, mul_r(add_r(mul_r(add_r(mul_r(a1, v105), v101), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v112 = fla((fp as u64).wrapping_add(5120), 32);
	v113 = add64(splat64(a4 as u64), v112);
	stj_u32(v2, v48, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v73, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v80, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v100, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v111, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `wv_run_bucket`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i748570b9d6e2eabe(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v189: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v46: R<1>;
	let mut v51: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v53: R<1>;
	let mut v69: R<1>;
	let mut v70: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v111: bool;
	let mut v100: u32;
	let mut v143: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v113: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v123: R<1>;
	let mut v130: R<1>;
	let mut v136: R<1>;
	let mut v141: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v171: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v183: u32;
	'b4: {
		v2 = k;
		v186 = fla((fp as u64).wrapping_add(0), 4);
		v187 = (fp as u64).wrapping_add(0);
		v188 = a4.wrapping_sub(v187);
		v189 = add64(v186, splat64(v188 as u64));
		v25 = lda_u64(add64(a0, splat64(208u64 as u64)), v2);
		v27 = lda_u32_o(add64(v25, splat64(360u64 as u64)), v2);
		v29 = ceq_r(v27, splat(0u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v30);
		v32 = any(&v31);
		if v32 {
			v35 = lda_u64(add64(a0, splat64(216u64 as u64)), v31);
			v36 = add64(a0, splat64(176u64 as u64));
			v37 = lda_u64(v36, v31);
			v38 = i238ea9be3fafadc3(cx, fp.wrapping_add(12800), v31, v37, a2);
			v40 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v27));
			v43 = lda_u32_o(add64(v35, cat_w(v40, R([vdupq_n_u32(0); 1]))), v31);
			(v48, v49, v50) = (v31, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v51 = any(&v48);
					if v51 {
						v61 = clt_r(splat(v49 as u32), v43);
						v64 = and_r(v61, ceq_r(v50, splat(4294967295u32 as u32)));
						v65 = and_r(v48, v64);
						v66 = any(&v65);
						if v66 {
							'b14: {
								v69 = add_r(v40, splat(4u32 as u32));
								v70 = 5u32.wrapping_mul(v49);
								v76 = lda_u32(add64(v35, cat_w(add_r(v69, splat(4u32.wrapping_mul(v70.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 1]))), v65);
								v77 = ceq_r(v76, a3);
								v78 = v77;
								v79 = and_r(v65, v78);
								v80 = any(&v79);
								if v80 {
									v88 = lda_u32(add64(v35, cat_w(add_r(v69, splat(4u32.wrapping_mul(v70.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v79);
									v90 = bsl_r(v79, ceq_r(v88, v38), v77);
									v93 = v90;
									break 'b14;
								} else {
									v93 = v77;
									break 'b14;
								}
							}
							v94 = v93;
							v95 = and_r(v65, v94);
							v96 = bsl_r(v95, splat(v49 as u32), v50);
							v97 = bic_r(v65, v30);
							v98 = any(&v97);
							if v98 {
								v100 = v49.wrapping_add(1u32);
								(v48, v49, v50) = (v97, v100, v96);
								continue 'l3;
							} else {
								v53 = v96;
								break 'b9;
							}
						} else {
							v53 = v50;
							break 'b9;
						}
					} else {
						v53 = v50;
						break 'b9;
					}
				}
				v55 = ceq_r(v53, splat(4294967295u32 as u32));
				v56 = and_r(v31, v55);
				v57 = orr_r(v30, v56);
				v58 = bic_r(v31, v57);
				v59 = any(&v58);
				if v59 {
					v105 = eor_r(splat(2654435769u32 as u32), orr_r(a3, R([{ let r = 0usize; vshlq_u32(v38.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }])));
					(v108, v109, v110) = (v58, 0u32, v105);
					'l15: loop {
						'b22: {
							v111 = any(&v108);
							if v111 {
								v143 = lda_u64(v36, v108);
								v147 = lda_u32(add64(v143, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
								v149 = clt_r(splat(v109 as u32), v147);
								v150 = and_r(v108, v149);
								v151 = any(&v150);
								if v151 {
									'b25: {
										v157 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v38.0[r], vdupq_n_s32(-(((v109 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
										v158 = and_r(v150, v157);
										v159 = any(&v158);
										if v159 {
											v166 = i6086090d394f9930(cx, fp.wrapping_add(12800), v158, a0, a1, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v109))) as u32)));
											v167 = v166;
											v171 = bsl_r(v158, mul_r(eor_r(v110, (lo::<1, 2>(v167))), splat(2246822519u32 as u32)), v110);
											v176 = bsl_r(v158, mul_r(eor_r(v171, (lo::<1, 2>(shr64(v167, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v110);
											v179 = v176;
											break 'b25;
										} else {
											v179 = v110;
											break 'b25;
										}
									}
									v180 = bic_r(v150, v57);
									v181 = any(&v180);
									if v181 {
										v183 = v109.wrapping_add(1u32);
										(v108, v109, v110) = (v180, v183, v179);
										continue 'l15;
									} else {
										v113 = v179;
										break 'b22;
									}
								} else {
									v113 = v110;
									break 'b22;
								}
							} else {
								v113 = v110;
								break 'b22;
							}
						}
						v115 = eor_r(v113, R([{ let r = 0usize; vshlq_u32(v113.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
						v116 = add_r(v40, splat(4u32 as u32));
						v117 = mul_r(splat(5u32 as u32), v53);
						v123 = lda_u32_o(add64(v35, cat_w(add_r(v116, mul_r(splat(4u32 as u32), add_r(v117, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
						{ let v = v123; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v58, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v130 = lda_u32_o(add64(v35, cat_w(add_r(v116, mul_r(splat(4u32 as u32), add_r(v117, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
						v136 = lda_u32_o(add64(v35, cat_w(add_r(v116, mul_r(splat(4u32 as u32), add_r(v117, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
						v141 = bsl_r(v58, add_r(v130, mul_r(splat(4u32 as u32), and_r(v115, sub_r(v136, splat(1u32 as u32))))), splat(4294967295u32 as u32));
						v46 = v141;
						break 'b4;
					}
				} else {
					v46 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v46 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v46;
}

/// `k0_relation`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i748d0b4be29be942(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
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
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = ic2d516bc55b3fbc5(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned(a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i03d050f25f351ef7(cx, fp.wrapping_add(2048), v21, a0, v10);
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

/// `wv_xbound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i749708992565974f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = i2306dc4fec0fa0fe(cx, fp.wrapping_add(10752), v0, a0, a1, a2);
		v15 = add_r(a2, splat(12u32 as u32));
		v17 = add64(splat64(v13 as u64), cat_w(v15, R([vdupq_n_u32(0); 1])));
		v18 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = ceq_r(and_r(v18, splat(536870912u32 as u32)), splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v23, v15), 1);
			v30 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v26.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
			v31 = bic_r(v23, v30);
			v32 = mul_r(splat(2u32 as u32), v14);
			v35 = bsl_r(v23, bsl_r(v31, add_r(v14, splat(1u32 as u32)), v32), v14);
			v38 = v35;
			break 'b3;
		} else {
			v38 = v14;
			break 'b3;
		}
	}
	return v38;
}

/// `enc_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74ac03d694ff1889(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v97: R<1>;
	let mut v125: R<1>;
	v1 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v15 = 0u32;
	v16 = 0i64;
	v18 = lda_u64_o(add64(a0, splat64(248u64 as u64)), v1);
	v19 = add64(a1, splat64(20u64 as u64));
	v20 = lda_u32(v19, v1);
	v23 = R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v20, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7)) }]);
	(v25, v26, v27) = (v1, v23, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v55 = cgt_r(sub_r(v26, v27), splat(1u32 as u32));
				v56 = and_r(v25, v55);
				v57 = any(&v56);
				if v57 {
					v61 = R([{ let r = 0usize; vshlq_u32(add_r(v27, v26).0[r], vdupq_n_s32(-1)) }]);
					v63 = lda_u32(add64(a1, splat64(24u64 as u64)), v56);
					v65 = lda_u32(add64(a1, splat64(28u64 as u64)), v56);
					v71 = lda_u32(add64(v18, cat_w(add_r(add_r(v63, mul_r(v61, v65)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v56);
					v73 = cle_r(v71, a2);
					v74 = and_r(v56, v73);
					v75 = bic_r(v56, v73);
					v76 = bsl_r(v74, v61, v27);
					v77 = bsl_r(v75, v61, v26);
					(v25, v26, v27) = (v56, v77, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v30 = mul_r(v27, splat(128u32 as u32));
			v31 = lda_u32(v19, v1);
			v32 = add_r(v30, splat(128u32 as u32));
			v34 = clt_r(v31, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v31);
			v38 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
			v40 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
			v46 = lda_u32_o(add64(v18, cat_w(add_r(add_r(v38, mul_r(v27, v40)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v48 = cgt_r(v30, splat(0u32 as u32));
			v49 = and_r(v1, v48);
			v50 = bic_r(v1, v48);
			v51 = any(&v49);
			if v51 {
				v81 = ide7fc4a55394761f(cx, fp.wrapping_add(15872), v49, a0, a1, sub_r(v30, splat(1u32 as u32)));
				v84 = v81;
				break 'b9;
			} else {
				v84 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v85 = bsl_w(v50, splat64((0i64 as i64) as u64), v84);
		(v87, v88, v89, v90, v91, v92) = (v1, v30, v85, v46, splat(v15 as u32), v10);
		'l10: loop {
			'b15: {
				v93 = any(&v87);
				if v93 {
					v101 = clt_r(v88, v36);
					v102 = and_r(v87, v101);
					v103 = any(&v102);
					if v103 {
						v106 = ide7fc4a55394761f(cx, fp.wrapping_add(15872), v102, a0, a1, v88);
						v107 = ceq_r(v88, splat(0u32 as u32));
						v110 = orr_r(v107, ne64(v106, v89));
						v111 = and_r(v102, v110);
						v113 = ceq_r(v90, a2);
						v114 = and_r(v111, v113);
						v115 = bsl_r(v114, v88, v91);
						v116 = orr_r(v92, v114);
						v117 = bic_r(v111, v116);
						v119 = bsl_r(v117, add_r(v90, splat(1u32 as u32)), v90);
						v120 = bic_r(v102, v116);
						v121 = bsl_w(v120, v106, v89);
						v122 = any(&v120);
						if v122 {
							v125 = add_r(v88, splat(1u32 as u32));
							(v87, v88, v89, v90, v91, v92) = (v120, v125, v121, v119, v115, v116);
							continue 'l10;
						} else {
							(v95, v96) = (v116, v115);
							break 'b15;
						}
					} else {
						(v95, v96) = (v92, v91);
						break 'b15;
					}
				} else {
					(v95, v96) = (v92, v91);
					break 'b15;
				}
			}
			v97 = bic_r(v1, v95);
			return bsl_r(v97, v36, v96);
		}
	}
}

/// `chains_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i755789b53ca7056e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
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
	let mut v98: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<2>;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v228: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v239: u32;
	v8 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(55808);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(38912), v8, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7936), 176);
	v62 = (l64(v61)[first(&v8) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = i1589d6829c219f01(cx, fp.wrapping_add(38912), v8, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i31c96e1c255d59d3(cx, fp.wrapping_add(38912), v8, v64);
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
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v8, v105);
			v107 = bic_r(v8, v106);
			v108 = any(&v107);
			if v108 {
				'b12: {
					v110 = (fp as u64).wrapping_add(19968);
					v111 = (fp as u64).wrapping_add(53760);
					i0c73697db03e7cb2(cx, fp.wrapping_add(38912), v107, v57, v75, v110.wrapping_sub(v111));
					v114 = fla((fp as u64).wrapping_add(19968), 216);
					v115 = (l64(v114)[first(&v107) & 7] as u64);
					core::ptr::copy((v115 as u64) as *const u8, (v110 as u64) as *mut u8, 216);
					v118 = (((v72.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v119 = i3da52405010071fc(cx, fp.wrapping_add(38912), v107, v57, v118);
					v121 = add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v98));
					v124 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v107, v121), 1);
					v125 = add_r(v121, splat(4u32 as u32));
					v128 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v107, v125), 1);
					v130 = (((v119.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v131 = cgt_r(v128, splat(0u32 as u32));
					v132 = v131;
					v133 = and_r(v107, v132);
					v134 = any(&v133);
					if v134 {
						v137 = id70cd83986d25e6a(cx, fp.wrapping_add(38912), v133, v110, v98);
						v139 = bsl_r(v133, cne_r(v137, splat(4294967295u32 as u32)), v131);
						v142 = v139;
						break 'b12;
					} else {
						v142 = v131;
						break 'b12;
					}
				}
				'b15: {
					v143 = v142;
					v144 = and_r(v107, v143);
					v145 = any(&v144);
					if v145 {
						v148 = (((v119.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
						v149 = v148.wrapping_add(7u32);
						v151 = (v149 & ((!7u32)));
						v154 = bsl_r(v144, add_r(splat(v151 as u32), mul_r(splat(2776u32 as u32), v98)), splat(4294967295u32 as u32));
						v157 = v154;
						break 'b15;
					} else {
						v157 = splat(4294967295u32 as u32);
						break 'b15;
					}
				}
				(v159, v160, v161, v162, v163, v164) = (v107, 0u32, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(4294967295u32 as u32), v106);
				'l16: loop {
					v165 = any(&v159);
					if v165 {
						v168 = clt_r(splat(v160 as u32), v128);
						v169 = and_r(v159, v168);
						v170 = any(&v169);
						if v170 {
							'b25: {
								v174 = cne_r(v157, splat(4294967295u32 as u32));
								v175 = and_r(v169, v174);
								v176 = any(&v175);
								if v176 {
									v179 = fla((fp as u64).wrapping_add(36352), 56);
									v180 = i5fc0b3b86b98274f(cx, fp.wrapping_add(38912), v175, splat64(v110 as u64), splat64(v119 as u64), v98, splat(v160 as u32), v179);
									v181 = v180;
									v182 = and_r(v175, v181);
									v183 = fla((fp as u64).wrapping_add(36380), 56);
									v184 = ld_u32(((fp as u64).wrapping_add(36380)) as *const u8, iota(0), 56);
									v185 = cne_r(v184, v161);
									v186 = v185;
									v187 = bic_r(v182, v186);
									v188 = fla((fp as u64).wrapping_add(36384), 56);
									v189 = ld_u32(((fp as u64).wrapping_add(36384)) as *const u8, iota(0), 56);
									v191 = orr_r(v185, cne_r(v189, v162));
									v192 = v191;
									v193 = bic_r(v182, v192);
									v194 = fla((fp as u64).wrapping_add(36404), 56);
									v195 = ld_u32(((fp as u64).wrapping_add(36404)) as *const u8, iota(0), 56);
									v199 = and_r(v180, orr_r(v191, cne_r(v195, v163)));
									v200 = and_r(v175, v199);
									v201 = any(&v200);
									if v201 {
										v219 = i72effab1faedafa4(cx, fp.wrapping_add(38912), v200, splat64(v110 as u64), splat64(v119 as u64), v179, splat64(v119 as u64), v157);
										v220 = ld_u32(((fp as u64).wrapping_add(36380)) as *const u8, iota(0), 56);
										v221 = bsl_r(v200, v220, v161);
										v222 = ld_u32(((fp as u64).wrapping_add(36384)) as *const u8, iota(0), 56);
										v223 = bsl_r(v200, v222, v162);
										v224 = ld_u32(((fp as u64).wrapping_add(36404)) as *const u8, iota(0), 56);
										v225 = bsl_r(v200, v224, v163);
										(v204, v205, v206) = (v221, v223, v225);
										break 'b25;
									} else {
										(v204, v205, v206) = (v161, v162, v163);
										break 'b25;
									}
								} else {
									(v204, v205, v206) = (v161, v162, v163);
									break 'b25;
								}
							}
							'b28: {
								v209 = add_r(splat(v130 as u32), mul_r(splat(4u32 as u32), add_r(v124, splat(v160 as u32))));
								v212 = ld_u32((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v169, v209), 1);
								v213 = ib1a18cf064dfa604(cx, fp.wrapping_add(38912), v169, v110, v119, v98, v160, v212, v119, 0u32, v157, false);
								v215 = cne_r(v213, splat(0u32 as u32));
								v216 = and_r(v169, v215);
								v217 = any(&v216);
								if v217 {
									v228 = add_r(v121, splat(12u32 as u32));
									{ let i = words1(v228); stj_u32(v216, v213, |j| ((0u64.wrapping_add((v119 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v232 = orr_r(v164, v216);
									v235 = v232;
									break 'b28;
								} else {
									v235 = v164;
									break 'b28;
								}
							}
							v236 = bic_r(v169, v235);
							v237 = any(&v236);
							if v237 {
								v239 = v160.wrapping_add(1u32);
								(v159, v160, v161, v162, v163, v164) = (v236, v239, v204, v205, v206, v235);
								continue 'l16;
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

/// `ch_fn_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75ce41c148197ac2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v0, 0u32, splat(v10 as u32), v4);
			'l3: loop {
				'b7: {
					v31 = 1232u32.wrapping_add(16u32.wrapping_mul(v27));
					v35 = lda_u32(add64(a0, splat64(((v31.wrapping_add(0u32) as u64)) as u64)), v26);
					v36 = cne_r(v35, splat(0u32 as u32));
					v39 = and_r(v36, eq64(cat_w(v35, R([vdupq_n_u32(0); 1])), a1));
					v40 = v39;
					v41 = and_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, splat64(((v31.wrapping_add(4u32) as u64)) as u64)), v41);
						v54 = bsl_r(v41, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), a2), v39);
						v57 = v54;
						break 'b7;
					} else {
						v57 = v39;
						break 'b7;
					}
				}
				'b12: {
					v58 = v57;
					v59 = and_r(v26, v58);
					v60 = bsl_r(v59, splat(v27 as u32), v28);
					v61 = orr_r(v29, v59);
					v62 = bic_r(v26, v61);
					v63 = any(&v62);
					if v63 {
						v65 = v27.wrapping_add(1u32);
						if v63 {
							if ((v65 < 83u32)) {
								(v26, v27, v28, v29) = (v62, v65, v60, v61);
								continue 'l3;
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
				v44 = bic_r(v0, v61);
				v45 = bsl_r(v44, splat(4294967295u32 as u32), v60);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = i8b5b9266925b3ae7(cx, fp.wrapping_add(0), v0, v15, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `wv_hole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i761f321b1fe3059d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v38: R<2>;
	let mut v44: u32;
	let mut v47: u32;
	v1 = k;
	v9 = (l64(a0)[first(&v1) & 7] as u64);
	v11 = eq64(a0, splat64(v9 as u64));
	v12 = bic_r(v1, v11);
	v13 = any(&v12);
	if v13 {
		v15 = add64(a0, splat64(324u64 as u64));
		v16 = lda_u32(v15, v1);
		v17 = lda_u32(v15, v1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a1), splat(0u32 as u32))));
		(v25, v26) = (v1, 0u32);
		'l3: loop {
			v27 = any(&v25);
			if v27 {
				v30 = clt_r(splat(v26 as u32), v16);
				v31 = and_r(v25, v30);
				v32 = any(&v31);
				if v32 {
					'b10: {
						v38 = add64(a0, cat_w(add_r(v21, splat(4u32.wrapping_mul(v26) as u32)), R([vdupq_n_u32(0); 1])));
						if ((v26 == 0u32)) {
							v44 = 4294967295u32;
							break 'b10;
						} else {
							v44 = 0u32;
							break 'b10;
						}
					}
					sta_u32(v38, v31, splat(v44 as u32));
					if v32 {
						v47 = v26.wrapping_add(1u32);
						(v25, v26) = (v31, v47);
						continue 'l3;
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
		if3f4c8be218f02e1(cx, fp.wrapping_add(0), v1, v9, a1);
		return ;
	}
}

/// `clif_f16_columns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7623bcb39646094d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v30 = lda_u32_o(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i9414fed5bfea8d98(cx, fp.wrapping_add(0), v0, v8, v12, v17, a3);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `runs_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i763886d210024863(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v19: u32;
	let mut v23: u32;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((v13.wrapping_add(4u64.wrapping_mul(((a1 as u64)))) as u64))) as u64)) as *const u32).read_unaligned();
	v23 = (if true { AtomicU32::from_ptr((v11.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v23 == a1.wrapping_add(1u32)));
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i764f20d126b64a57(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			if ((a2 == 8u32)) {
				v26 = lda_u64_o(add64(a0, a1), v1);
				v22 = v26;
				break 'b5;
			} else {
				if ((a2 == 4u32)) {
					v32 = lda_u32_o(add64(a0, a1), v1);
					v33 = cat_w(v32, R([vdupq_n_u32(0); 1]));
					v22 = v33;
					break 'b5;
				} else {
					if ((a2 == 2u32)) {
						v39 = lda_u16_o(add64(a0, a1), v1);
						v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
						v22 = v40;
						break 'b5;
					} else {
						if ((a2 == 1u32)) {
							v46 = lda_u8_o(add64(a0, a1), v1);
							v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
							v22 = v47;
							break 'b5;
						} else {
							v50 = add64(a0, a1);
							v54 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
							v56 = sub64(v50, cat_w(v54, R([vdupq_n_u32(0); 1])));
							v57 = mul_r(v54, splat(8u32 as u32));
							v58 = lda_u64(v56, v1);
							v60 = shrv64(v58, and_r(lo::<1, 2>(cat_w(v57, R([vdupq_n_u32(0); 1]))), splat(63)));
							v61 = cne_r(v57, splat(0u32 as u32));
							v66 = and_r(v61, cgt_r(add_r(v57, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
							v67 = and_r(v1, v66);
							v68 = bic_r(v1, v66);
							v70 = lda_u64(add64(v56, splat64(8u64 as u64)), v67);
							v75 = bsl_w(v68, v60, orr_r(v60, shlv64(v70, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v57), R([vdupq_n_u32(0); 1]))), splat(63)))));
							v22 = v75;
							break 'b5;
						}
					}
				}
			}
		} else {
			v20 = ib67a88eb05344cc2(cx, fp.wrapping_add(0), v1, v12, a1, a2);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `wave_source_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i765e790c74e65183(cx: Cx) {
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
	ia7228a4ba03e75be(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `delta_begin_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i768f3e9b3b350051(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v25: R<1>;
	let mut v40: u32;
	let mut v42: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v59: u64;
	let mut v60: bool;
	let mut v81: u64;
	let mut v87: u8;
	let mut v92: u64;
	let mut v97: u32;
	let mut v93: bool;
	let mut v98: u64;
	let mut v104: u64;
	let mut v106: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: bool;
	let mut v148: bool;
	let mut v151: bool;
	let mut v155: u64;
	let mut v159: u64;
	let mut v169: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v143: u64;
	let mut v182: u32;
	let mut v184: u32;
	let mut v215: u32;
	let mut v211: u64;
	v25 = k;
	v40 = i02022e96ee656df0(cx, fp.wrapping_add(2560), v25, a0, a1);
	v42 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v40);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v52 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v54, v55) = (0u32, v52);
	'l1: loop {
		'b4: {
			v59 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v54)) as u64)));
			v60 = (v54 < v42);
			if v60 {
				v81 = v55;
				break 'b4;
			} else {
				v81 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v59 as u64)) as *mut u64).write_unaligned(v81);
			if v60 {
				'b10: {
					v87 = (((a0.wrapping_add(((376u32.wrapping_add(v54) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v87 as u32)) == 1u32)) {
						v97 = 8u32;
						break 'b10;
					} else {
						v97 = 4u32;
						break 'b10;
					}
				}
				v98 = (v97 as u64);
				v104 = v55.wrapping_add(v98.wrapping_mul(((v40 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v92 = v104;
				break 'b9;
			} else {
				v92 = v55;
				break 'b9;
			}
		}
		'b15: {
			v93 = any(&v25);
			if v93 {
				v106 = v54.wrapping_add(1u32);
				if v93 {
					if ((v106 < 16u32)) {
						(v54, v55) = (v106, v92);
						continue 'l1;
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
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v92);
			v64 = (v40 as u64);
			v65 = 4u64.wrapping_mul(v64);
			v69 = v92.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v69);
			v75 = v69.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v76 = 2u64.wrapping_mul(v64);
			if ((16u64 < v76)) {
				v114 = 16u64;
				'l20: loop {
					v115 = v114.wrapping_mul(2u64);
					if v93 {
						if ((v115 < v76)) {
							v114 = v115;
							continue 'l20;
						} else {
							v117 = v115;
							break 'b21;
						}
					} else {
						v117 = v115;
						break 'b21;
					}
				}
			} else {
				v117 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v75);
		v120 = 4u64.wrapping_mul(v117);
		v124 = v75.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v124);
		v130 = v124.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v139, v140) = (0u32, v130);
		'l24: loop {
			'b29: {
				v141 = (v139 < v42);
				if v141 {
					v148 = i1ddd7e17f316535b(cx, fp.wrapping_add(2560), v25, a0, v139);
					v151 = v148;
					break 'b29;
				} else {
					v151 = v141;
					break 'b29;
				}
			}
			'b32: {
				v155 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v139)) as u64)));
				if v151 {
					v159 = v140;
					break 'b32;
				} else {
					v159 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v155 as u64)) as *mut u64).write_unaligned(v159);
				if v151 {
					v169 = v140.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v172 = v169;
					break 'b35;
				} else {
					v172 = v140;
					break 'b35;
				}
			}
			'b40: {
				if v93 {
					v174 = v139.wrapping_add(1u32);
					if v93 {
						if ((v174 < 16u32)) {
							(v139, v140) = (v174, v172);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v143 = a0.wrapping_add(632u64);
			(((v143 as u64)) as *mut u32).write_unaligned(((v117.wrapping_sub(1u64) as u32)));
			v182 = 0u32;
			'l43: loop {
				'b48: {
					v184 = 776u32.wrapping_add(16u32.wrapping_mul(v182));
					(((a0.wrapping_add(((v184 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v184.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v93 {
						v215 = v182.wrapping_add(1u32);
						if v93 {
							if ((v215 < 16u32)) {
								v182 = v215;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1032u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1036u64) as u64)) as *mut u32).write_unaligned(0u32);
				v211 = a0.wrapping_add(320u64);
				(((v211 as u64)) as *mut u64).write_unaligned(v172.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76902636c8daa33f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v80: R<2>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v16 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v22 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v24 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v25 = fla((fp as u64).wrapping_add(2816), 8);
		zrob((fp as u64).wrapping_add(2816), &v1, 8);
		stj_u32(v1, splat(v16 as u32), |j| (((fp as u64).wrapping_add(2816)).wrapping_add(j as u64 * 8)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(2820), 8);
		stj_u32(v1, splat(v18 as u32), |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
		if ((v20 == 4294967295u32)) {
			break 'b3;
		} else {
			if v22 {
				break 'b3;
			} else {
				'b8: {
					v39 = ieffb2881003a196f(cx, fp.wrapping_add(4608), v1, a0, a1);
					v41 = ceq_r(v39, splat(4294967295u32 as u32));
					v42 = and_r(v1, v41);
					v43 = any(&v42);
					if v43 {
						v45 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
						stj_u32(v42, v45, |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
						v47 = fla((fp as u64).wrapping_add(4096), 8);
						cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v42, 8);
						v52 = v42;
						break 'b8;
					} else {
						v52 = v10;
						break 'b8;
					}
				}
				v53 = bic_r(v1, v52);
				v54 = any(&v53);
				if v54 {
					v56 = (v16 as u64);
					v57 = i4779da3d6f952a06(cx, fp.wrapping_add(6144), v53, v24, 0u32, v39, 4u32, 0u64);
					v61 = add64(splat64(v56 as u64), cat_w((lo::<1, 2>(v57)), R([vdupq_n_u32(0); 1])));
					v62 = i4779da3d6f952a06(cx, fp.wrapping_add(6144), v53, v24, 0u32, v39, 2u32, 0u64);
					v66 = add64(v61, cat_w((lo::<1, 2>(v62)), R([vdupq_n_u32(0); 1])));
					v67 = (v18 as u64);
					v69 = lt64(splat64(v67 as u64), v61);
					v70 = and_r(v53, v69);
					v71 = bsl_w(v70, splat64(v67 as u64), v61);
					v73 = lt64(splat64(v67 as u64), v66);
					v74 = and_r(v53, v73);
					v75 = bsl_w(v74, splat64(v67 as u64), v66);
					stj_u32(v53, (lo::<1, 2>(v71)), |j| (((fp as u64).wrapping_add(2816)).wrapping_add(j as u64 * 8)) as *mut u8);
					stj_u32(v53, (lo::<1, 2>(v75)), |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
					v80 = fla((fp as u64).wrapping_add(4096), 8);
					cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v53, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v32 = fla((fp as u64).wrapping_add(4096), 8);
	cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

/// `rr_view`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7692c9ded6f29afa(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v25: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: u32;
	let mut v70: bool;
	let mut v86: u32;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v202: R<1>;
	let mut v199: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v230: u32;
	let mut v231: R<1>;
	let mut v245: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v251: R<2>;
	let mut v253: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v270: bool;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v274: u32;
	let mut v282: u32;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v286: R<2>;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v304: u32;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	v25 = k;
	v51 = (l64(a0)[first(&v25) & 7] as u64);
	v53 = eq64(a0, splat64(v51 as u64));
	v54 = bic_r(v25, v53);
	v55 = (l64(a2)[first(&v25) & 7] as u64);
	v57 = eq64(a2, splat64(v55 as u64));
	v58 = bic_r(v25, v57);
	v59 = orr_r(v54, v58);
	v60 = any(&v59);
	if v60 {
		v65 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v65 as u64)).wrapping_mul(4u64)) as u64)), v25, splat(0u32 as u32));
				v70 = any(&v25);
				if v70 {
					v86 = v65.wrapping_add(1u32);
					if v70 {
						if ((v86 < 35u32)) {
							v65 = v86;
							continue 'l3;
						} else {
							v72 = v86;
							break 'b8;
						}
					} else {
						v72 = v86;
						break 'b8;
					}
				} else {
					v72 = v65;
					break 'b8;
				}
			}
			v73 = add64(a2, splat64(136u64 as u64));
			v75 = lt64(splat64(4294967295u64 as u64), a1);
			v76 = bic_r(v25, v75);
			sta_u32(v73, v25, (lo::<1, 2>(bsl_w(v76, a1, splat64(4294967295u64 as u64)))));
			v81 = lt64(a1, splat64(128u64 as u64));
			v82 = and_r(v25, v81);
			v83 = bic_r(v25, v82);
			v84 = any(&v83);
			if v84 {
				'b15: {
					v94 = add64(a2, splat64(4u64 as u64));
					v96 = lda_u32(add64(a0, splat64(24u64 as u64)), v83);
					sta_u32(v94, v83, v96);
					sta_u32(add64(a2, splat64(76u64 as u64)), v83, splat(255u32 as u32));
					sta_u32(add64(a2, splat64(80u64 as u64)), v83, splat(14641u32 as u32));
					v102 = add64(a2, splat64(92u64 as u64));
					v104 = lda_u32(add64(a0, splat64(16u64 as u64)), v83);
					sta_u32(v102, v83, v104);
					v106 = add64(a2, splat64(100u64 as u64));
					v108 = lda_u32(add64(a0, splat64(12u64 as u64)), v83);
					sta_u32(v106, v83, add_r(v108, splat(1u32 as u32)));
					v112 = lda_u32(add64(a0, splat64(0u64 as u64)), v83);
					v113 = ceq_r(v112, splat(1414548820u32 as u32));
					v114 = v113;
					v115 = and_r(v83, v114);
					v116 = any(&v115);
					if v116 {
						v120 = lda_u32(add64(a0, splat64(4u64 as u64)), v115);
						v122 = bsl_r(v115, ceq_r(v120, splat(927092801u32 as u32)), v113);
						v125 = v122;
						break 'b15;
					} else {
						v125 = v113;
						break 'b15;
					}
				}
				'b20: {
					v126 = v125;
					v127 = and_r(v83, v126);
					v128 = bic_r(v83, v126);
					v129 = any(&v127);
					if v129 {
						v132 = lda_u32(add64(a0, splat64(60u64 as u64)), v127);
						v133 = ceq_r(v132, splat(1u32 as u32));
						v134 = and_r(v133, splat(1));
						sta_u32(add64(a2, splat64(12u64 as u64)), v127, splat(17u32 as u32));
						v137 = add64(a2, splat64(20u64 as u64));
						v139 = lda_u32(add64(a0, splat64(32u64 as u64)), v127);
						sta_u32(v137, v127, v139);
						v141 = add64(a2, splat64(24u64 as u64));
						v143 = lda_u32(add64(a0, splat64(36u64 as u64)), v127);
						sta_u32(v141, v127, v143);
						v145 = add64(a2, splat64(28u64 as u64));
						v147 = lda_u32(add64(a0, splat64(56u64 as u64)), v127);
						sta_u32(v145, v127, v147);
						sta_u32(add64(a2, splat64(32u64 as u64)), v127, v134);
						v151 = add64(a2, splat64(36u64 as u64));
						v153 = lda_u32(add64(a0, splat64(64u64 as u64)), v127);
						sta_u32(v151, v127, v153);
						v155 = add64(a2, splat64(40u64 as u64));
						v156 = v133;
						v157 = bic_r(v127, v156);
						sta_u32(v155, v127, bsl_r(v157, splat(15u32 as u32), splat(12u32 as u32)));
						v160 = add64(a2, splat64(44u64 as u64));
						sta_u32(v160, v127, bsl_r(v157, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
						v163 = add64(a2, splat64(96u64 as u64));
						v165 = lda_u32(add64(a0, splat64(40u64 as u64)), v127);
						sta_u32(v163, v127, v165);
						v168 = lda_u32(add64(a0, splat64(48u64 as u64)), v127);
						v169 = bsl_r(v127, v168, splat(v72 as u32));
						v170 = lda_u32(v137, v127);
						v171 = cgt_r(v170, v169);
						v172 = v171;
						v173 = bic_r(v127, v172);
						v174 = lda_u32(v141, v173);
						v176 = orr_r(v171, cgt_r(v174, v169));
						v177 = v176;
						v178 = bic_r(v127, v177);
						v179 = lda_u32(v145, v178);
						v181 = orr_r(v176, cgt_r(v179, v169));
						v182 = v181;
						v183 = bic_r(v127, v182);
						v184 = lda_u32(v151, v183);
						v186 = orr_r(v181, cgt_r(v184, v169));
						v187 = v186;
						v188 = bic_r(v127, v187);
						v189 = lda_u32(v163, v188);
						v192 = orr_r(v186, cgt_r(v189, v169));
						v193 = and_r(v127, v192);
						v194 = any(&v193);
						if v194 {
							sta_u32(v94, v193, splat(0u32 as u32));
							v202 = orr_r(v82, v193);
							(v197, v198) = (v202, v169);
							break 'b20;
						} else {
							(v197, v198) = (v82, v169);
							break 'b20;
						}
					} else {
						(v197, v198) = (v82, splat(v72 as u32));
						break 'b20;
					}
				}
				'b25: {
					v199 = any(&v128);
					if v199 {
						'b27: {
							v206 = lda_u8(add64(a0, splat64(36u64 as u64)), v128);
							v207 = v206;
							v209 = lda_u8(add64(a0, splat64(37u64 as u64)), v128);
							v210 = v209;
							v212 = lda_u8(add64(a0, splat64(38u64 as u64)), v128);
							v213 = v212;
							v215 = orr_r(v207, R([{ let r = 0usize; vshlq_u32(v210.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]));
							v217 = orr_r(v215, R([{ let r = 0usize; vshlq_u32(v213.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
							v219 = lda_u8(add64(a0, splat64(10u64 as u64)), v128);
							v222 = orr_r(v217, R([{ let r = 0usize; vshlq_u32(v219.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))) }]));
							if v199 {
								(v229, v230, v231) = (v128, 0u32, v222);
								'l26: loop {
									v235 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v230) as u64)) as u64)), v229);
									v236 = v235;
									v238 = 16u32.wrapping_add(4u32.wrapping_mul(v230));
									v241 = bsl_r(v229, orr_r(v231, R([{ let r = 0usize; vshlq_u32(v236.0[r], vdupq_n_s32((((v238 as u32) % 32) as i32))) }])), v231);
									v242 = bic_r(v229, v197);
									v243 = any(&v242);
									if v243 {
										v274 = v230.wrapping_add(1u32);
										if v243 {
											if ((v274 < 4u32)) {
												(v229, v230, v231) = (v242, v274, v241);
												continue 'l26;
											} else {
												v245 = v241;
												break 'b27;
											}
										} else {
											v245 = v241;
											break 'b27;
										}
									} else {
										v245 = v241;
										break 'b27;
									}
								}
							} else {
								v245 = v222;
								break 'b27;
							}
						}
						'b39: {
							v246 = bic_r(v128, v197);
							sta_u32(add64(a2, splat64(12u64 as u64)), v246, splat(16u32 as u32));
							sta_u32(add64(a2, splat64(16u64 as u64)), v246, v245);
							v251 = add64(a2, splat64(20u64 as u64));
							v253 = lda_u32(add64(a0, splat64(44u64 as u64)), v246);
							sta_u32(v251, v246, v253);
							sta_u32(add64(a2, splat64(24u64 as u64)), v246, splat(1u32 as u32));
							v257 = add64(a2, splat64(28u64 as u64));
							v258 = add_r(splat(1u32 as u32), v207);
							sta_u32(v257, v246, v258);
							v260 = add64(a2, splat64(32u64 as u64));
							v261 = add_r(v258, v210);
							sta_u32(v260, v246, v261);
							v263 = add64(a2, splat64(36u64 as u64));
							sta_u32(v263, v246, add_r(v261, v213));
							v266 = add64(a2, splat64(40u64 as u64));
							v268 = lda_u32(add64(a0, splat64(40u64 as u64)), v246);
							sta_u32(v266, v246, v268);
							v270 = any(&v246);
							if v270 {
								v282 = 0u32;
								'l38: loop {
									v286 = add64(a2, splat64((((11u32.wrapping_add(v282) as u64)).wrapping_mul(4u64)) as u64));
									v291 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v282)) as u64)) as u64)), v246);
									sta_u32(v286, v246, v291);
									if v270 {
										v304 = v282.wrapping_add(1u32);
										if v270 {
											if ((v304 < 8u32)) {
												v282 = v304;
												continue 'l38;
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								}
							} else {
								break 'b39;
							}
						}
						v294 = add64(a2, splat64(96u64 as u64));
						v296 = lda_u32(add64(a0, splat64(80u64 as u64)), v246);
						sta_u32(v294, v246, v296);
						v299 = lda_u32(add64(a0, splat64(84u64 as u64)), v246);
						v300 = bsl_r(v246, v299, v198);
						v225 = v300;
						break 'b25;
					} else {
						v225 = v198;
						break 'b25;
					}
				}
				v226 = bic_r(v83, v197);
				v227 = any(&v226);
				if v227 {
					'b40: {
						v312 = cat_w(v225, R([vdupq_n_u32(0); 1]));
						v314 = lt64(a1, v312);
						v315 = and_r(v226, v314);
						v316 = any(&v315);
						if v316 {
							sta_u32(v94, v315, splat(0u32 as u32));
							v320 = orr_r(v197, v315);
							v323 = v320;
							break 'b40;
						} else {
							v323 = v197;
							break 'b40;
						}
					}
					v324 = bic_r(v226, v323);
					v325 = any(&v324);
					if v325 {
						v327 = add64(v312, splat64(7u64 as u64));
						v329 = and_r(v327, splat64(((!7u64)) as u64));
						v330 = add64(a2, splat64(120u64 as u64));
						v331 = lt64(v312, a1);
						v334 = and_r(v331, ge64(splat64(4294967295u64 as u64), v329));
						v335 = bic_r(v324, v334);
						sta_u32(v330, v324, bsl_r(v335, splat(0u32 as u32), (lo::<1, 2>(v329))));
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
		i6ea4697d53f1ba37(cx, fp.wrapping_add(0), v25, v51, a1, v55);
		return ;
	}
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76c27468a97a944c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v63: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v72: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(47616);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(27648), v2, a0, a1, a2, false, v16.wrapping_sub(v17));
		v21 = (((v16.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v16.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(27648), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(21248);
		v28 = (fp as u64).wrapping_add(30720);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(27648), v2, v26, v23, v27.wrapping_sub(v28));
		v31 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = i3da52405010071fc(cx, fp.wrapping_add(27648), v2, a0, v31);
		v33 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v45 = (fp as u64).wrapping_add(25600);
				v46 = (fp as u64).wrapping_add(37376);
				i12390aa907de7a8b(cx, fp.wrapping_add(27648), v2, v16, v45.wrapping_sub(v46));
				v49 = (((v45 as u64)) as *const u32).read_unaligned();
				v50 = (fp as u64).wrapping_add(26368);
				i12390aa907de7a8b(cx, fp.wrapping_add(27648), v2, v16, v50.wrapping_sub(v46));
				v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v55 = v49.wrapping_add(v54);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v57 = (((v33 as u64)) as *const u64).read_unaligned();
				v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v60 = v55.wrapping_mul(v59);
				if ((v44 > v60)) {
					v67 = v44;
					break 'b6;
				} else {
					v67 = v60;
					break 'b6;
				}
			}
			'b10: {
				v68 = i82a11ea577231726(cx, fp.wrapping_add(27648), v2, v21);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v70 = (((v33 as u64)) as *const u64).read_unaligned();
				v72 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v75 = v72.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v75)) {
					v78 = 1u32;
					'l9: loop {
						v79 = v78.wrapping_mul(2u32);
						v80 = any(&v2);
						if v80 {
							if ((v79 < v75)) {
								v78 = v79;
								continue 'l9;
							} else {
								v82 = v79;
								break 'b10;
							}
						} else {
							v82 = v79;
							break 'b10;
						}
					}
				} else {
					v82 = 1u32;
					break 'b10;
				}
			}
			v83 = v68.wrapping_mul(v82);
			if ((v67 > v83)) {
				v63 = v67;
				break 'b3;
			} else {
				v63 = v83;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76f6d1c1def5a6c8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v46: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			'b8: {
				v13 = add64(a0, splat64(176u64 as u64));
				v14 = lda_u32(v13, v0);
				v15 = ceq_r(v14, splat(4294967295u32 as u32));
				v16 = v15;
				v17 = bic_r(v0, v16);
				v18 = any(&v17);
				if v18 {
					'b11: {
						v24 = lda_u32(v13, v17);
						v26 = ceq_r(v24, splat(4294967295u32 as u32));
						v27 = bic_r(v17, v26);
						v28 = any(&v27);
						if v28 {
							'b14: {
								v36 = fla((fp as u64).wrapping_add(13568), 80);
								v37 = (l64(a0)[first(&v27) & 7] as u64);
								v39 = eq64(a0, splat64(v37 as u64));
								v40 = bic_r(v27, v39);
								v41 = any(&v40);
								if v41 {
									v48 = (fp as u64).wrapping_add(13568);
									v49 = (fp as u64).wrapping_add(25600);
									i84ce7911960dc407(cx, fp.wrapping_add(16896), v27, a0, v24, v48.wrapping_sub(v49));
									break 'b14;
								} else {
									v53 = (fp as u64).wrapping_add(13568);
									v54 = (fp as u64).wrapping_add(25600);
									ib98c7d81f1ec0611(cx, fp.wrapping_add(16896), v27, v37, v24, v53.wrapping_sub(v54));
									break 'b14;
								}
							}
							v59 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v60 = bsl_r(v27, v59, splat(0u32 as u32));
							v44 = v60;
							break 'b11;
						} else {
							v44 = splat(0u32 as u32);
							break 'b11;
						}
					}
					v46 = bsl_r(v17, cge_r(a1, v44), v15);
					v31 = v46;
					break 'b8;
				} else {
					v31 = v15;
					break 'b8;
				}
			}
			'b15: {
				v32 = v31;
				v33 = bic_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v62 = lda_u32(v13, v33);
					v63 = ia69503b155712b21(cx, fp.wrapping_add(7680), v33, a0, v62, a1);
					v65 = bsl_r(v33, ceq_r(v63, R([vdupq_n_u32(0); 1])), v31);
					v68 = v65;
					break 'b15;
				} else {
					v68 = v31;
					break 'b15;
				}
			}
			v69 = v68;
			v70 = and_r(v0, v69);
			v71 = bic_r(v0, v70);
			v72 = bsl_r(v71, a1, splat(4294967295u32 as u32));
			v22 = v72;
			break 'b5;
		} else {
			v20 = id70cd83986d25e6a(cx, fp.wrapping_add(0), v0, v7, a1);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `ch_step_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i771149c48bbe91de(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	'b3: {
		v1 = k;
		v11 = i2cf3c45afcc53ada(cx, fp.wrapping_add(9216), v1, a0, a1, a2, a3, a4, a5);
		sta_u64_o(a6, v1, splat64((0i64 as i64) as u64));
		v14 = ceq_r(v11, splat(4294967295u32 as u32));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = i0e7e241ac6803d02(cx, fp.wrapping_add(9216), v15, a0, a2, cat_w(v11, R([vdupq_n_u32(0); 1])), a6);
			v20 = bsl_r(v15, v19, splat(0u32 as u32));
			v23 = v20;
			break 'b3;
		} else {
			v23 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v23;
}

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i773aa8f89d611738(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i41762918042a18b9(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ch_pv_head_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7750afee4f0efbdb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<2> {
	let mut v0: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v101: R<2>;
	'b5: {
		v0 = k;
		v15 = add64(a1, splat64(28u64 as u64));
		v16 = lda_u32(v15, v0);
		v18 = ceq_r(v16, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v21 = lda_u64(add64(a1, splat64(16u64 as u64)), v19);
		v22 = bic_r(v0, v19);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = add64(a1, splat64(32u64 as u64));
				v26 = lda_u32(v25, v22);
				v30 = lda_u32_o(add64(a0, cat_w(add_r(v26, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v22);
				v31 = lda_u32(v25, v22);
				v35 = lda_u32_o(add64(a0, cat_w(add_r(v31, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v22);
				v36 = lda_u32(v15, v22);
				v38 = ceq_r(v36, splat(1u32 as u32));
				v39 = and_r(v22, v38);
				v40 = any(&v39);
				if v40 {
					v46 = lda_u32(add64(a1, splat64(24u64 as u64)), v39);
					v48 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v46.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
					v53 = bsl_w(v39, cat_w(orr_r(v48, add_r(mul_r(splat(4u32 as u32), v30), splat(2u32 as u32))), R([vdupq_n_u32(0); 1])), v21);
					v54 = orr_r(v19, v39);
					(v57, v58) = (v54, v53);
					break 'b6;
				} else {
					(v57, v58) = (v19, v21);
					break 'b6;
				}
			}
			v59 = bic_r(v22, v57);
			v60 = any(&v59);
			if v60 {
				'b11: {
					v63 = lda_u32(add64(a1, splat64(52u64 as u64)), v59);
					v65 = ceq_r(v63, splat(1u32 as u32));
					v66 = and_r(v59, v65);
					v67 = any(&v66);
					if v67 {
						v71 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
						v73 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v71.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
						v78 = bsl_w(v66, cat_w(orr_r(v73, add_r(mul_r(splat(4u32 as u32), v30), splat(3u32 as u32))), R([vdupq_n_u32(0); 1])), v58);
						v79 = orr_r(v57, v66);
						(v82, v83) = (v79, v78);
						break 'b11;
					} else {
						(v82, v83) = (v57, v58);
						break 'b11;
					}
				}
				v84 = bic_r(v59, v82);
				v85 = any(&v84);
				if v85 {
					v88 = lda_u32(add64(a1, splat64(24u64 as u64)), v84);
					v89 = ceq_r(v35, splat(3u32 as u32));
					v92 = orr_r(v89, ceq_r(v35, splat(4u32 as u32)));
					v93 = bic_r(v84, v92);
					v94 = bsl_r(v93, splat(0u32 as u32), splat(1u32 as u32));
					v96 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v88.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
					v101 = bsl_w(v84, cat_w(orr_r(v96, add_r(mul_r(splat(4u32 as u32), v30), v94)), R([vdupq_n_u32(0); 1])), v83);
					v43 = v101;
					break 'b5;
				} else {
					v43 = v83;
					break 'b5;
				}
			} else {
				v43 = v58;
				break 'b5;
			}
		} else {
			v43 = v21;
			break 'b5;
		}
	}
	return v43;
}

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77993988416102d1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v106: u64;
	let mut v111: u32;
	let mut v114: u32;
	let mut v116: bool;
	let mut v118: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u64;
	v2 = k;
	v20 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v20 as u64) as *mut u8, 16);
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = i3da52405010071fc(cx, fp.wrapping_add(18944), v2, a0, v23);
	v25 = (fp as u64).wrapping_add(6912);
	v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v28 = (fp as u64).wrapping_add(11520);
	v29 = (fp as u64).wrapping_add(27648);
	i04041f17cadaadc6(cx, fp.wrapping_add(18944), v2, a0, v27, v28.wrapping_sub(v29));
	core::ptr::copy((v28 as u64) as *const u8, (v25 as u64) as *mut u8, 80);
	v33 = (fp as u64).wrapping_add(7008);
	v34 = (fp as u64).wrapping_add(6152);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(v35);
	v38 = 0u32;
	'l1: loop {
		'b4: {
			v39 = v25.wrapping_add(80u64);
			v42 = v39.wrapping_add((((v38 as u64)).wrapping_mul(4u64)));
			v43 = (((v34 as u64)) as *const u32).read_unaligned();
			if ((v38 < v43)) {
				v106 = (((v20 as u64)) as *const u64).read_unaligned();
				v111 = (((v106.wrapping_shr(((16u32.wrapping_mul(v38) as u64)) as u32) as u32)) & 65535u32);
				v114 = v111;
				break 'b4;
			} else {
				v114 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			(((v42 as u64)) as *mut u32).write_unaligned(v114);
			v116 = any(&v2);
			if v116 {
				v118 = v38.wrapping_add(1u32);
				if v116 {
					if ((v118 < 4u32)) {
						v38 = v118;
						continue 'l1;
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
		v46 = (fp as u64).wrapping_add(7016);
		v47 = (fp as u64).wrapping_add(6156);
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		(((v46 as u64)) as *mut u32).write_unaligned(v48);
		v50 = (fp as u64).wrapping_add(7048);
		v51 = (((v47 as u64)) as *const u32).read_unaligned();
		v52 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v25 as u64) as *const u8, (v52 as u64) as *mut u8, 104);
		v54 = (fp as u64).wrapping_add(19552);
		v55 = (((v54 as u64)) as *const u32).read_unaligned();
		v57 = if28baff0eea144e0(cx, fp.wrapping_add(23552), v2, v24, v51, v55, v52.wrapping_add(80u64));
		(((v50 as u64)) as *mut u8).write_unaligned((((v57 != 4294967295u32)) as u8));
		v60 = (fp as u64).wrapping_add(7020);
		v61 = (fp as u64).wrapping_add(6960);
		v62 = (((v61 as u64)) as *const u32).read_unaligned();
		v63 = (fp as u64).wrapping_add(6956);
		v64 = (((v63 as u64)) as *const u32).read_unaligned();
		(((v60 as u64)) as *mut u32).write_unaligned(v62.wrapping_sub(v64));
		v67 = (fp as u64).wrapping_add(7024);
		v68 = (((v60 as u64)) as *const u32).read_unaligned();
		(((v67 as u64)) as *mut u32).write_unaligned(v68.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
		v73 = (fp as u64).wrapping_add(7028);
		v75 = (((v24.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		(((v73 as u64)) as *mut u32).write_unaligned(384u32.wrapping_add(((v75 as u32))));
		v79 = (fp as u64).wrapping_add(7032);
		v80 = (((v73 as u64)) as *const u32).read_unaligned();
		(((v79 as u64)) as *mut u32).write_unaligned(v80.wrapping_add(32u32));
		v83 = (fp as u64).wrapping_add(7036);
		v84 = (((v79 as u64)) as *const u32).read_unaligned();
		v85 = (((v60 as u64)) as *const u32).read_unaligned();
		v87 = 4u32.wrapping_mul(v85).wrapping_add(7u32);
		(((v83 as u64)) as *mut u32).write_unaligned(v84.wrapping_add(((v87 & ((!7u32))))));
		v92 = (fp as u64).wrapping_add(7040);
		v93 = (((v83 as u64)) as *const u32).read_unaligned();
		v94 = (((v67 as u64)) as *const u32).read_unaligned();
		(((v92 as u64)) as *mut u32).write_unaligned(v93.wrapping_add(8u32.wrapping_mul(v94)));
		v98 = (fp as u64).wrapping_add(7044);
		v99 = (((v92 as u64)) as *const u32).read_unaligned();
		(((v98 as u64)) as *mut u32).write_unaligned(v99.wrapping_add(16u32));
		v102 = (fp as u64).wrapping_add(14336);
		v103 = a3.wrapping_add(v102);
		core::ptr::copy((v25 as u64) as *const u8, (v103 as u64) as *mut u8, 144);
		return ;
	}
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77e91830787b9784(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v102: u32;
	let mut v103: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v5, v55);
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
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = i3da52405010071fc(cx, fp.wrapping_add(20480), v98, v48, v102);
				i83043dc7b5b1af72(cx, fp.wrapping_add(20480), v98, v103, v66.wrapping_add(0u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}


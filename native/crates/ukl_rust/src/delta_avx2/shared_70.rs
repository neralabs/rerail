//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8e2135beb765dc2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	'b3: {
		v7 = k;
		v16 = fla(cx.fp as u64 + 7424, 216);
		v17 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, a1, a2, true);
		v19 = fla(cx.fp as u64 + 60416, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 60416), iota(0), 216), &v7, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v7, 216);
		v22 = fla(cx.fp as u64 + 21248, 64);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, v24);
		v26 = fla(cx.fp as u64 + 7636, 216);
		v27 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v28 = fla(cx.fp as u64 + 23296, 64);
		v30 = splat(if ((v25 == v25)) { u32::MAX } else { 0 });
		v31 = bic_r(v7, v30);
		v32 = any(&v31);
		if v32 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, splat64(v25 as u64), v27);
			v35 = fla(cx.fp as u64 + 43520, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v7, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, v25, v27);
			v39 = fla(cx.fp as u64 + 43520, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v7, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v7, 64);
		v43 = (((v23 as u64)) as *const u32).read_unaligned();
		v44 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, v43);
		v45 = fla(cx.fp as u64 + 40448, 64);
		cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v7, 64);
		v47 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
		v49 = lda_u32(add64(v47, splat64(8u64 as u64)), v7);
		v51 = cne_r(v49, splat(0u32 as u32));
		v52 = and_r(v7, v51);
		v53 = bic_r(v7, v52);
		v54 = any(&v53);
		if v54 {
			'b9: {
				v56 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v53, 64);
				v58 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
				v60 = lda_u32(add64(v58, splat64(0u64 as u64)), v53);
				v61 = add64(v56, splat64(24u64 as u64));
				v62 = lda_u32(v61, v53);
				v64 = cge_r(v62, v60);
				v65 = and_r(v53, v64);
				v66 = bic_r(v53, v65);
				v67 = any(&v66);
				if v67 {
					v72 = mul_r(splat(16u32 as u32), v62);
					sta_u32(v61, v66, v72);
					v74 = add64(v56, splat64(28u64 as u64));
					v75 = lda_u32(v74, v66);
					sta_u32(v74, v66, eor_r(v75, splat(1u32 as u32)));
					v79 = bsl_r(v66, clt_r(v72, v60), splat(if false { u32::MAX } else { 0 }));
					v82 = v79;
					break 'b9;
				} else {
					v82 = splat(if false { u32::MAX } else { 0 });
					break 'b9;
				}
			}
			'b12: {
				v83 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v84 = fla(cx.fp as u64 + 26112, 216);
				v85 = (l64(v16)[first(&v53)] as u64);
				v87 = eq64(v16, splat64(v85 as u64));
				v88 = bic_r(v53, v87);
				v89 = any(&v88);
				if v89 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v16);
					v92 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b12;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v85);
					v96 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b12;
				}
			}
			'b15: {
				v99 = ld_u32(((cx.fp as u64 + 26112)) as *const u8, iota(0), 216);
				v100 = fla(cx.fp as u64 + 33024, 216);
				if v89 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v16);
					v103 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b15;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v85);
					v107 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b15;
				}
			}
			'b18: {
				v111 = ld_u32(((cx.fp as u64 + 33024).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v112 = add_r(v99, v111);
				cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v53, 64);
				v114 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
				v116 = lda_u32(add64(v114, splat64(4u64 as u64)), v53);
				v117 = mul_r(v112, v116);
				v118 = add64(v83, splat64(32u64 as u64));
				v119 = lda_u32(v118, v53);
				v121 = cge_r(v119, v117);
				v122 = and_r(v53, v121);
				v123 = bic_r(v53, v122);
				v124 = any(&v123);
				if v124 {
					v126 = mul_r(splat(16u32 as u32), v119);
					sta_u32(v118, v123, v126);
					v128 = add64(v83, splat64(36u64 as u64));
					v129 = lda_u32(v128, v123);
					sta_u32(v128, v123, eor_r(v129, splat(1u32 as u32)));
					v133 = bsl_r(v123, clt_r(v126, v117), splat(if false { u32::MAX } else { 0 }));
					v136 = v133;
					break 'b18;
				} else {
					v136 = splat(if false { u32::MAX } else { 0 });
					break 'b18;
				}
			}
			v138 = bsl_r(v53, orr_r(v82, v136), splat(if false { u32::MAX } else { 0 }));
			v70 = v138;
			break 'b8;
		} else {
			v70 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v70;
}

/// `state_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic90e962bf523a495(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v27: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = fla(cx.fp as u64 + 6400, 368);
				v12 = fla(cx.fp as u64 + 18176, 368);
				if v9 {
					if97bc7d175cd950d(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, splat(a1 as u32), a2, a3);
					v19 = fla(cx.fp as u64 + 60928, 368);
					cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 60928), iota(0), 368), &v0, 368);
					break 'b6;
				} else {
					i21044f4f82631d4c(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v5, a1, a2, a3);
					v23 = fla(cx.fp as u64 + 60928, 368);
					cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 60928), iota(0), 368), &v0, 368);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
			v27 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v11);
			v16 = v27;
			break 'b5;
		} else {
			v14 = i77d0e707e362643d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic91cb562959180e3(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v31: u32;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23, v24) = (v1, 0u32, v10, v6);
					'l6: loop {
						'b10: {
							v31 = (((base_on(&v21, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((v31 == a1)) {
								v41 = if any(&v21) { v22 } else { v23 };
								v42 = orr_r(v24, v21);
								(v45, v46) = (v42, v41);
								break 'b10;
							} else {
								(v45, v46) = (v24, v23);
								break 'b10;
							}
						}
						v47 = bic_r(v21, v45);
						v48 = any(&v47);
						if v48 {
							v51 = if any(&v47) { v22.wrapping_add(1u32) } else { v22 };
							if v48 {
								v54 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v51 < v54)) {
									(v21, v22, v23, v24) = (v47, v51, v46, v45);
									continue 'l6;
								} else {
									(v34, v35) = (v45, v46);
									break 'b7;
								}
							} else {
								(v34, v35) = (v45, v46);
								break 'b7;
							}
						} else {
							(v34, v35) = (v45, v46);
							break 'b7;
						}
					}
				} else {
					(v34, v35) = (v6, v10);
					break 'b7;
				}
			}
			v36 = bic_r(v1, v34);
			v37 = if any(&v36) { 4294967295u32 } else { v35 };
			v19 = v37;
			break 'b3;
		}
	}
	return v19;
}

/// `drop_parts_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9504b65a033d306(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_region`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic957bdc685004f76(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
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

/// `plan_order_patterns`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic95d1bd32a7a7f6a(cx: Cx) {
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
	i483cd83aaf000f85(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic95f4a92d04dfbd1(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `part_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic98096a45308656e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	v0 = k;
	v7 = (((a0 as u64)) as *const u64).read_unaligned();
	v9 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v12 = fla(cx.fp as u64 + 2304, 24);
	v14 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v14), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v17, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 2308, 24);
	v22 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v25 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v22), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64 + 2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 2312, 24);
	v28 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v30 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v28));
	v33 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v30), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 2316, 24);
	v36 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v38 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v36));
	v41 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v38), 1);
	v42 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v41, v42), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 2320, 24);
	v46 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v47 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v48 = sub_r(v46, v47);
	v49 = ld_u32(((cx.fp as u64 + 2316)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v48, v49), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 2324, 24);
	v53 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v54 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64 + 2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 3072, 24);
	cpy(at((cx.fp as u64 + 3072), iota(0), 24), at((cx.fp as u64 + 2304), iota(0), 24), &v0, 24);
	return ;
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9a5d7de0fe9366e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 82432, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 82432), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 65536, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v20, v22);
			v34 = fla(cx.fp as u64 + 65536, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v38);
		v40 = fla(cx.fp as u64 + 62464, 64);
		cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v42 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v51 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
				v54 = fla(cx.fp as u64 + 25600, 216);
				v55 = (l64(v11)[first(&v47)] as u64);
				v57 = eq64(v11, splat64(v55 as u64));
				v58 = bic_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v65 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v69 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v72 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v73 = fla(cx.fp as u64 + 32512, 216);
				if v59 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v76 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v80 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			'b15: {
				v84 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v85 = add_r(v72, v84);
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v87 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v89 = lda_u32(add64(v87, splat64(4u64 as u64)), v47);
				v90 = mul_r(v85, v89);
				v92 = cgt_r(v53, v90);
				v93 = bic_r(v47, v92);
				v94 = bsl_r(v93, v90, v53);
				v95 = fla(cx.fp as u64 + 39424, 216);
				if v59 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v98 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b15;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v102 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b15;
				}
			}
			'b18: {
				v105 = ld_u32(((cx.fp as u64 + 39424)) as *const u8, iota(0), 216);
				v106 = fla(cx.fp as u64 + 46336, 480);
				v108 = splat(if ((v39 == v39)) { u32::MAX } else { 0 });
				v109 = bic_r(v47, v108);
				v110 = orr_r(v58, v109);
				v111 = any(&v110);
				if v111 {
					ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11, splat64(v39 as u64));
					v114 = fla(cx.fp as u64 + 99840, 480);
					cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v47, 480);
					break 'b18;
				} else {
					ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55, v39);
					v118 = fla(cx.fp as u64 + 99840, 480);
					cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v47, 480);
					break 'b18;
				}
			}
			v122 = ld_u32(((cx.fp as u64 + 46336).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v124 = mul_r(v105, add_r(v122, splat(1u32 as u32)));
			v126 = cgt_r(v94, v124);
			v127 = bic_r(v47, v126);
			v128 = bsl_r(v127, v124, v94);
			v129 = fla(cx.fp as u64 + 7608, 216);
			v130 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 216);
			v131 = ia6639d595628d838(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v130);
			cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v133 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v47);
			v136 = mul_r(v131, v135);
			v138 = cgt_r(v128, v136);
			v139 = bic_r(v47, v138);
			v141 = bsl_r(v47, bsl_r(v139, v136, v128), splat(0u32 as u32));
			v62 = v141;
			break 'b8;
		} else {
			v62 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v62;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9f536eb3c9d392e(cx: Cx) {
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
	i67153ca33e6cd9ab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica2b86409c485471(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v13: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v170: u32;
	let mut v171: bool;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v141: R<2>;
	let mut v150: R<2>;
	let mut v151: i64;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: u32;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: u64;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v256: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v258: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v296: R<2>;
	let mut v298: u64;
	let mut v302: R<2>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: u64;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v361: R<1>;
	let mut v530: bool;
	let mut v333: u64;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v342: R<1>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v368: bool;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v512: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v418: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v409: R<1>;
	let mut v426: R<2>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: u64;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v446: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v453: R<1>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v508: R<1>;
	let mut v492: u32;
	let mut v476: R<2>;
	let mut v469: R<2>;
	let mut v470: u32;
	let mut v477: R<2>;
	let mut v478: u32;
	let mut v479: R<2>;
	let mut v486: u32;
	let mut v490: R<1>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v498: u32;
	let mut v501: u32;
	'b3: {
		v13 = k;
		v43 = fla(cx.fp as u64 + 512, 80);
		v44 = fla(cx.fp as u64 + 3072, 80);
		if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
		v46 = fla(cx.fp as u64 + 17408, 80);
		cpy(at((cx.fp as u64 + 3072), iota(0), 80), at((cx.fp as u64 + 17408), iota(0), 80), &v13, 80);
		cpy(at((cx.fp as u64 + 512), iota(0), 80), at((cx.fp as u64 + 3072), iota(0), 80), &v13, 80);
		v49 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64 + 512), iota(0), 80); core::ptr::copy(f[first(&v13)] as *const u8, (v49 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
		v53 = a0.wrapping_add(316u64);
		v54 = fla(cx.fp as u64 + 564, 80);
		v55 = ld_u32(((cx.fp as u64 + 564)) as *const u8, iota(0), 80);
		(((v53 as u64)) as *mut u32).write_unaligned((words1(v55)[last(&v13)] as u32));
		v57 = a0.wrapping_add(328u64);
		v58 = fla(cx.fp as u64 + 556, 80);
		v59 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v13)] as u32));
		v61 = a0.wrapping_add(332u64);
		v62 = fla(cx.fp as u64 + 560, 80);
		v63 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		(((v61 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v13)] as u32));
		v65 = a0.wrapping_add(320u64);
		(((v65 as u64)) as *mut u32).write_unaligned(2u32);
		v67 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		v68 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		v69 = ceq_r(v67, v68);
		v70 = v69;
		v71 = bic_r(v13, v70);
		v72 = a0.wrapping_add(304u64);
		v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
		v74 = (v73 == 0u32);
		if v74 {
			v77 = (((base_on(&v71, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v79 = bsl_r(v71, splat(if ((v77 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v74 { u32::MAX } else { 0 }));
			v82 = v79;
			break 'b3;
		} else {
			v82 = splat(if v74 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v84 = orr_r(v69, v82);
	v85 = and_r(v13, v84);
	v86 = bic_r(v13, v85);
	v87 = any(&v86);
	if v87 {
		'b10: {
			v89 = fla(cx.fp as u64 + 576, 80);
			v90 = cne_r(ld_u8(((cx.fp as u64 + 576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v91 = v90;
			v92 = and_r(v86, v91);
			v93 = any(&v92);
			if v93 {
				v96 = (((v72 as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					v104 = orr_r(v85, v92);
					v100 = v104;
					break 'b10;
				} else {
					if v93 {
						'b19: {
							v107 = a0.wrapping_add(280u64);
							v108 = (((v107 as u64)) as *const u64).read_unaligned();
							if ((((((v108.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v115 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
								v116 = (((v107 as u64)) as *const u64).read_unaligned();
								v124 = lda_u64(add64(v115, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v116.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v92);
								v127 = v124;
								break 'b19;
							} else {
								v127 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v129 = eq64(v127, splat64(0u64 as u64));
						v130 = and_r(v92, v129);
						v131 = orr_r(v85, v130);
						v132 = bic_r(v92, v131);
						v133 = any(&v132);
						if v133 {
							v135 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v137 = lda_u32(add64(v135, splat64(632u64 as u64)), v132);
							(((v65 as u64)) as *mut u32).write_unaligned(3u32);
							v139 = a0.wrapping_add(344u64);
							v141 = v127;
							(((v139 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v141, mul64(splat64(4u64 as u64), add64(cat_w(v137, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v132)] as u64));
							v150 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v151 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v132, a0, 0u32);
							v164 = lda_u32(add64(v150, add64(v127, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v151 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v137)), R([vdupq_n_u32(0); 1])))), v132);
							(((v57 as u64)) as *mut u32).write_unaligned((words1(v164)[last(&v132)] as u32));
							(((v61 as u64)) as *mut u32).write_unaligned(0u32);
							v167 = orr_r(v131, v132);
							v100 = v167;
							break 'b10;
						} else {
							v100 = v131;
							break 'b10;
						}
					} else {
						v100 = v85;
						break 'b10;
					}
				}
			} else {
				v100 = v85;
				break 'b10;
			}
		}
		v101 = bic_r(v86, v100);
		v102 = any(&v101);
		if v102 {
			'b20: {
				v170 = (((v72 as u64)) as *const u32).read_unaligned();
				v171 = (v170 != 0u32);
				if v171 {
					v174 = i1e5dccb24422d855(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v101, a0, a1);
					v176 = bsl_r(v101, ceq_r(v174, R([vdupq_n_u32(0); 1])), splat(if v171 { u32::MAX } else { 0 }));
					v179 = v176;
					break 'b20;
				} else {
					v179 = splat(if v171 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v180 = v179;
				v181 = and_r(v101, v180);
				v182 = any(&v181);
				if v182 {
					v184 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v184);
					v186 = orr_r(v100, v181);
					v189 = v186;
					break 'b25;
				} else {
					v189 = v100;
					break 'b25;
				}
			}
			v190 = bic_r(v101, v189);
			v191 = any(&v190);
			if v191 {
				v193 = ib845692c5d041b00(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v190, splat64(a0 as u64), v43);
				v194 = v193;
				v195 = and_r(v190, v194);
				v196 = orr_r(v189, v195);
				v197 = bic_r(v190, v196);
				v198 = any(&v197);
				if v198 {
					v201 = (((v72 as u64)) as *const u32).read_unaligned();
					if ((v201 == 0u32)) {
						return ;
					} else {
						if v198 {
							(v209, v210) = (v197, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v211 = any(&v209);
									if v211 {
										'b40: {
											v213 = (((v72 as u64)) as *const u32).read_unaligned();
											v214 = clt_r(v210, splat(v213 as u32));
											v215 = v214;
											v216 = and_r(v209, v215);
											v217 = fla(cx.fp as u64 + 568, 80);
											v218 = ld_u32(((cx.fp as u64 + 568)) as *const u8, iota(0), 80);
											v220 = and_r(v214, clt_r(v210, v218));
											v221 = v220;
											v222 = and_r(v209, v221);
											v223 = any(&v222);
											if v223 {
												v226 = fla(cx.fp as u64 + 536, 80);
												v227 = ld_u64(((cx.fp as u64 + 536)) as *const u8, iota(0), 80);
												v230 = lda_u8(add64(v227, cat_w(v210, R([vdupq_n_u32(0); 1]))), v222);
												v231 = v230;
												v233 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v240 = bsl_r(v222, ceq_r(v231, and_r((lo::<1, 2>(shrv64(splat64(v233 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v210), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v220);
												v243 = v240;
												break 'b40;
											} else {
												v243 = v220;
												break 'b40;
											}
										}
										v244 = v243;
										v245 = and_r(v209, v244);
										v246 = any(&v245);
										if v246 {
											v249 = bsl_r(v245, add_r(v210, splat(1u32 as u32)), v210);
											v250 = bic_r(v245, v196);
											(v209, v210) = (v250, v249);
											continue 'l34;
										} else {
											(v253, v254, v255) = (v197, splat(0u32 as u32), v196);
											break 'b39;
										}
									} else {
										(v253, v254, v255) = (v197, splat(0u32 as u32), v196);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v256 = any(&v253);
										if v256 {
											v262 = clt_r(v254, splat(2u32 as u32));
											v263 = v262;
											v264 = and_r(v253, v263);
											v265 = (((base_on(&v264, (v72 as u64)) as u64)) as *const u32).read_unaligned();
											v268 = and_r(v262, clt_r(v210, splat(v265 as u32)));
											v269 = and_r(v253, v268);
											v270 = any(&v269);
											if v270 {
												'b54: {
													v273 = ceq_r(v254, splat(1u32 as u32));
													v274 = v273;
													v275 = and_r(v269, v274);
													v276 = (((base_on(&v275, (v72 as u64)) as u64)) as *const u32).read_unaligned();
													v278 = and_r(v273, splat(if ((v276 == 1u32)) { u32::MAX } else { 0 }));
													v279 = v278;
													v280 = and_r(v269, v279);
													v281 = fla(cx.fp as u64 + 544, 80);
													v282 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
													v284 = and_r(v278, ne64(v282, splat64(0u64 as u64)));
													v285 = v284;
													v286 = and_r(v269, v285);
													v287 = fla(cx.fp as u64 + 552, 80);
													v288 = ld_u32(((cx.fp as u64 + 552)) as *const u8, iota(0), 80);
													v291 = and_r(v284, cne_r(v288, splat(2u32 as u32)));
													v292 = and_r(v269, v291);
													v293 = any(&v292);
													if v293 {
														v296 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
														v298 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v302 = iba8ab1eae14dbad9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v292, v296, splat(((((v298.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v304 = ne64(v302, splat64(0u64 as u64));
														v305 = and_r(v292, v304);
														v306 = any(&v305);
														if v306 {
															'b62: {
																v313 = fla(cx.fp as u64 + 6400, 8);
																v314 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v305, splat64(a0 as u64), 0u32);
																v315 = fla(cx.fp as u64 + 6656, 8);
																v316 = (l64(v302)[first(&v305)] as u64);
																v318 = eq64(v302, splat64(v316 as u64));
																v319 = bic_r(v305, v318);
																v320 = any(&v319);
																if v320 {
																	if60bc7b92c40ba46(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v305, v302, v314);
																	v324 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v305, 8);
																	break 'b62;
																} else {
																	i1e872a418f1f20b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v305, v316, v314);
																	v328 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v305, 8);
																	break 'b62;
																}
															}
															cpy(at((cx.fp as u64 + 6400), iota(0), 8), at((cx.fp as u64 + 6656), iota(0), 8), &v305, 8);
															(((v65 as u64)) as *mut u32).write_unaligned(5u32);
															v333 = a0.wrapping_add(340u64);
															v335 = add64(v302, splat64(136u64 as u64));
															v336 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
															v338 = sub64(v335, v336);
															(((v333 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v338); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v305)] as u32));
															v342 = ld_u32(((cx.fp as u64 + 6400)) as *const u8, iota(0), 8);
															(((v57 as u64)) as *mut u32).write_unaligned((words1(v342)[last(&v305)] as u32));
															v344 = fla(cx.fp as u64 + 6404, 8);
															v345 = ld_u32(((cx.fp as u64 + 6404)) as *const u8, iota(0), 8);
															(((v61 as u64)) as *mut u32).write_unaligned((words1(v345)[last(&v305)] as u32));
															v347 = orr_r(v255, v305);
															v309 = v347;
															break 'b54;
														} else {
															v309 = v255;
															break 'b54;
														}
													} else {
														v309 = v255;
														break 'b54;
													}
												}
												'b64: {
													v310 = bic_r(v269, v309);
													v311 = any(&v310);
													if v311 {
														v349 = fla(cx.fp as u64 + 8704, 80);
														cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 512), iota(0), 80), &v310, 80);
														v351 = fla(cx.fp as u64 + 8768, 80);
														v352 = cne_r(ld_u8(((cx.fp as u64 + 8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v353 = v352;
														v354 = bic_r(v310, v353);
														v355 = ld_u64(((cx.fp as u64 + 8704)) as *const u8, iota(0), 80);
														v357 = lda_u32(add64(v355, splat64(36u64 as u64)), v354);
														v358 = bsl_r(v354, v357, splat(0u32 as u32));
														(v365, v366, v367) = (v310, splat(0u32 as u32), v309);
														'l63: loop {
															v368 = any(&v365);
															if v368 {
																v371 = clt_r(v366, v358);
																v372 = and_r(v365, v371);
																v373 = any(&v372);
																if v373 {
																	v376 = (words1(v366)[first(&v372)] as u32);
																	v377 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v372, v43, v376);
																	v379 = lda_u32(add64(v377, splat64(0u64 as u64)), v372);
																	v381 = lda_u32(add64(v377, splat64(4u64 as u64)), v372);
																	v383 = ceq_r(v254, splat(0u32 as u32));
																	v384 = and_r(v372, v383);
																	v385 = bic_r(v372, v383);
																	v386 = ceq_r(v381, splat(2u32 as u32));
																	v387 = v386;
																	v388 = and_r(v384, v387);
																	v389 = (((base_on(&v388, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v392 = and_r(and_r(v386, cge_r(v379, splat(v389 as u32))), splat(1));
																	v393 = ceq_r(v381, splat(0u32 as u32));
																	v394 = v393;
																	v395 = and_r(v385, v394);
																	v396 = (((base_on(&v395, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v401 = cne_r(bsl_r(v385, and_r(and_r(v393, ceq_r(v379, splat(v396 as u32))), splat(1)), v392), R([vdupq_n_u32(0); 1]));
																	(v404, v405, v406) = (v372, splat(0u32 as u32), v401);
																	'l76: loop {
																		'b81: {
																			v407 = any(&v404);
																			if v407 {
																				v418 = (((v72 as u64)) as *const u32).read_unaligned();
																				v421 = and_r(clt_r(v405, splat(v418 as u32)), v406);
																				v422 = and_r(v404, v421);
																				v423 = any(&v422);
																				if v423 {
																					v426 = add64(v377, splat64(8u64 as u64));
																					v430 = lda_u16(add64(v426, cat_w(mul_r(splat(2u32 as u32), v405), R([vdupq_n_u32(0); 1]))), v422);
																					v431 = v430;
																					v433 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v440 = bsl_r(v422, ceq_r(v431, and_r((lo::<1, 2>(shrv64(splat64(v433 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v405), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v406);
																					v441 = bic_r(v422, v367);
																					v442 = any(&v441);
																					if v442 {
																						v446 = bsl_r(v441, add_r(v405, splat(1u32 as u32)), v405);
																						(v404, v405, v406) = (v441, v446, v440);
																						continue 'l76;
																					} else {
																						v409 = v440;
																						break 'b81;
																					}
																				} else {
																					v409 = v406;
																					break 'b81;
																				}
																			} else {
																				v409 = v406;
																				break 'b81;
																			}
																		}
																		'b88: {
																			v410 = bic_r(v372, v367);
																			v412 = ceq_r(v409, R([vdupq_n_u32(0); 1]));
																			v413 = and_r(v410, v412);
																			v414 = bic_r(v410, v413);
																			v415 = bic_r(v414, v367);
																			v416 = any(&v415);
																			if v416 {
																				'b89: {
																					v449 = and_r(v415, v383);
																					v450 = any(&v449);
																					if v450 {
																						(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																						i8349e816c9237148(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v449, splat64(a0 as u64), v377);
																						v459 = orr_r(v367, v449);
																						v462 = v459;
																						break 'b89;
																					} else {
																						v462 = v367;
																						break 'b89;
																					}
																				}
																				v463 = bic_r(v415, v413);
																				v464 = bic_r(v463, v462);
																				v465 = any(&v464);
																				if v465 {
																					'b98: {
																						if v465 {
																							v492 = (((v72 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v492)) {
																								(v469, v470) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l99: loop {
																									v471 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																									v472 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v464, splat64(a0 as u64), v470);
																									v474 = ifc0f34beb769797a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v464, v471, 0u32, v469, v472);
																									if v465 {
																										v498 = v470.wrapping_add(1u32);
																										if v465 {
																											v501 = (((v72 as u64)) as *const u32).read_unaligned();
																											if ((v498 < v501)) {
																												(v469, v470) = (v474, v498);
																												continue 'l99;
																											} else {
																												v476 = v474;
																												break 'b98;
																											}
																										} else {
																											v476 = v474;
																											break 'b98;
																										}
																									} else {
																										v476 = v474;
																										break 'b98;
																									}
																								}
																							} else {
																								v476 = splat64(2611923443488327891u64 as u64);
																								break 'b98;
																							}
																						} else {
																							v476 = splat64(2611923443488327891u64 as u64);
																							break 'b98;
																						}
																					}
																					v477 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																					v478 = (words1(v366)[first(&v464)] as u32);
																					v479 = i543f776e5a9c0bec(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v464, v477, 0u32, v478, v476);
																					(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v366)[last(&v464)] as u32));
																					(((v57 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v479, (32u64 as u32) % 64))))[last(&v464)] as u32));
																					v486 = (((v57 as u64)) as *const u32).read_unaligned();
																					(((v61 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v486 as u32), (lo::<1, 2>(v479))))[last(&v464)] as u32));
																					v490 = orr_r(v462, v464);
																					v453 = v490;
																					break 'b88;
																				} else {
																					v453 = v462;
																					break 'b88;
																				}
																			} else {
																				v453 = v367;
																				break 'b88;
																			}
																		}
																		v454 = bic_r(v372, v453);
																		v455 = any(&v454);
																		if v455 {
																			v508 = bsl_r(v454, add_r(v366, splat(1u32 as u32)), v366);
																			(v365, v366, v367) = (v454, v508, v453);
																			continue 'l63;
																		} else {
																			v361 = v453;
																			break 'b64;
																		}
																	}
																} else {
																	v361 = v367;
																	break 'b64;
																}
															} else {
																v361 = v367;
																break 'b64;
															}
														}
													} else {
														v361 = v309;
														break 'b64;
													}
												}
												v362 = bic_r(v269, v361);
												v363 = any(&v362);
												if v363 {
													v512 = bsl_r(v362, add_r(v254, splat(1u32 as u32)), v254);
													(v253, v254, v255) = (v362, v512, v361);
													continue 'l39;
												} else {
													v258 = v361;
													break 'b47;
												}
											} else {
												v258 = v255;
												break 'b47;
											}
										} else {
											v258 = v255;
											break 'b47;
										}
									}
									v259 = bic_r(v197, v258);
									v260 = any(&v259);
									if v260 {
										v516 = ceq_r(v210, splat(0u32 as u32));
										v517 = and_r(v259, v516);
										v518 = orr_r(v258, v517);
										v519 = bic_r(v259, v518);
										v520 = any(&v519);
										if v520 {
											v523 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
											v524 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
											(v527, v528, v529) = (v519, v523, v524);
											'l61: loop {
												'b73: {
													v530 = any(&v527);
													if v530 {
														v538 = clt_r(v528, v529);
														v539 = and_r(v527, v538);
														v540 = any(&v539);
														if v540 {
															v544 = R(core::array::from_fn(|r| vshlq_u32(add_r(v528, v529).0[r], vdupq_n_s32(-1))));
															v545 = i84532b1e2ddfb6b2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v539, splat64(a0 as u64), v43, v544, v210);
															v547 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v545.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v548 = and_r(v539, v547);
															v549 = bic_r(v539, v547);
															v551 = bsl_r(v548, add_r(v544, splat(1u32 as u32)), v528);
															v552 = bsl_r(v549, v544, v529);
															v553 = bic_r(v539, v518);
															(v527, v528, v529) = (v553, v551, v552);
															continue 'l61;
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												(((v65 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v210)[last(&v519)] as u32));
												(((v57 as u64)) as *mut u32).write_unaligned((words1(v528)[last(&v519)] as u32));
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
	} else {
		return ;
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica5e9f028ba781f4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	v3 = k;
	v9 = fla(cx.fp as u64 + 5888, 368);
	cpy(at((cx.fp as u64 + 5888), iota(0), 368), l64(a0), &v3, 176);
	v11 = fla(cx.fp as u64 + 6196, 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 6200, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 6204, 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6192, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6208, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 6212, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 6216, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6220, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 6224, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 6228, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 6232, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6240, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 6248, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 6064, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 6184, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 6188, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6152, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 6160, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 6168, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 6176, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla(cx.fp as u64 + 17920, 368);
	cpy(at((cx.fp as u64 + 17920), iota(0), 368), at((cx.fp as u64 + 5888), iota(0), 368), &v3, 368);
	return ;
}

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica69ee66a7f473ce(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `clif_f16_end_stated`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica99621b6c1e5852(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<2>;
	v0 = k;
	v6 = i6f804c0355479e98(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v7 = i22c400829488634b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
	return add_r(v6, (lo::<1, 2>(v7)));
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icaa4ae9016f2c53c(cx: Cx) {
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
	i42a3f5004e9af3d4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icaac50e2fa1f0764(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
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
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v149: u32;
	let mut v150: R<2>;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v61, v114);
							if v116 {
								v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
								v146 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
								v149 = (((v142.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v150 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v149 as u32));
								v152 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v153 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v152 as u32));
								v155 = (((v142.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v156 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v155 as u32));
								v158 = (((v142.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v159 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v158 as u32));
								v161 = (((v145.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v162 = (l64(v150)[first(&v115)] as u64);
								v163 = (l64(v153)[first(&v115)] as u64);
								v164 = (l64(v156)[first(&v115)] as u64);
								v165 = (l64(v159)[first(&v115)] as u64);
								v166 = i56b29e63f2600dab(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v162, v163, v164, v165, v161);
								v169 = v166;
								break 'b25;
							} else {
								v169 = v44;
								break 'b25;
							}
						}
						v171 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v169 as u32)))[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v171);
						if v62 {
							v174 = v85.wrapping_add(1u32);
							if v62 {
								if ((v174 < v47)) {
									v85 = v174;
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

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icaad5011058a5048(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i6438c6c25dfd1125(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `order_fences_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icabd2efc72c4bfa6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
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
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 47104);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v4, v83);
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
		v94 = and_r(v4, v93);
		v95 = bic_r(v4, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla(cx.fp as u64 + 19968, 144);
			v108 = fla(cx.fp as u64 + 24576, 144);
			ic3bf94733f23b89a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v62, v65);
			v110 = fla(cx.fp as u64 + 44544, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v95, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v95, 144);
			v114 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v114);
			v116 = fla(cx.fp as u64 + 20092, 144);
			v117 = ld_u32(((cx.fp as u64 + 20092)) as *const u8, iota(0), 144);
			v119 = add_r(v117, mul_r(splat(8u32 as u32), v76));
			v121 = add64(splat64(v115 as u64), cat_w(v119, R([vdupq_n_u32(0); 1])));
			v122 = fla(cx.fp as u64 + 20088, 144);
			v123 = ld_u32(((cx.fp as u64 + 20088)) as *const u8, iota(0), 144);
			v126 = add_r(v123, mul_r(mul_r(splat(4u32 as u32), v76), splat(64u32 as u32)));
			v129 = ld_u32((0u64.wrapping_add((v115 as u64))) as *const u8, ix_on(v95, v126), 1);
			v130 = fla(cx.fp as u64 + 20048, 144);
			v131 = ld_u32(((cx.fp as u64 + 20048)) as *const u8, iota(0), 144);
			v132 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v107, v129, v131);
			{ let i = words1(v119); stj_u64(v95, v132, |j| ((0u64.wrapping_add((v115 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb302fd8bdde0218(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 37888);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v8, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v8, v95);
		v97 = bic_r(v8, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v111 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v97, v50, v110);
			v112 = v111.wrapping_add(328u64);
			v113 = (((v67 as u64)) as *const u64).read_unaligned();
			(((v112 as u64)) as *mut u64).write_unaligned(v113);
			(((v111.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
			return ;
		} else {
			return ;
		}
	}
}

/// `plan_lines_list`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb3da4045af54221(cx: Cx) {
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
	i348070b2884b218d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb4e47e16743d207(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v42: i32;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v42 = v37.wrapping_add(v40.wrapping_mul((8i64 as i32)));
	v43 = (v42 as u32);
	v45 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v47 = and_r((lo::<1, 2>(a2)), splat(v33 as u32));
	(v49, v50, v51, v52) = (v3, v47, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v54 = add_r(splat(v43 as u32), mul_r(splat(8u32 as u32), v50));
			v57 = ld_u32(base_on(&v49, 0u64.wrapping_add((v18 as u64))), ix_on(v49, v54), 1);
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v49, v59);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v51);
			v62 = orr_r(v52, v60);
			v63 = bic_r(v49, v62);
			v64 = any(&v63);
			if v64 {
				'b7: {
					v66 = sub_r(v57, splat(1u32 as u32));
					v67 = add_r(v54, splat(4u32 as u32));
					v70 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v63, v67), 1);
					v71 = ceq_r(v70, v45);
					v73 = and_r(v71, cge_r(v66, splat(v24 as u32)));
					v75 = and_r(v73, clt_r(v66, splat(v29 as u32)));
					v76 = v75;
					v77 = and_r(v63, v76);
					v78 = any(&v77);
					if v78 {
						v87 = ifef616106ef6a500(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v77, a0, sub_r(v66, splat(v24 as u32)), a1);
						v88 = bsl_r(v77, v87, v75);
						v91 = v88;
						break 'b7;
					} else {
						v91 = v75;
						break 'b7;
					}
				}
				v92 = v91;
				v93 = and_r(v63, v92);
				v94 = bsl_r(v93, v66, v61);
				v95 = orr_r(v62, v93);
				(v81, v82) = (v95, v94);
				break 'b6;
			} else {
				(v81, v82) = (v62, v61);
				break 'b6;
			}
		}
		v83 = bic_r(v49, v81);
		v84 = any(&v83);
		if v84 {
			v99 = bsl_r(v83, and_r(add_r(v50, splat(1u32 as u32)), splat(v33 as u32)), v50);
			if v84 {
				(v49, v50, v51, v52) = (v83, v99, v82, v81);
				continue 'l1;
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb6a57f9db6664ac(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ifd7123af8df5f86b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ie54c27925932ac98(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i2150159becf7a3e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `drop_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb6aa3dd283b1837(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v72: bool;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v74: R<1>;
	let mut v56: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v198: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v204: R<1>;
	let mut v206: u64;
	let mut v207: R<1>;
	let mut v231: R<1>;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		if ((0u32 < a1)) {
			v22 = 0u32;
			'l3: loop {
				'b8: {
					v23 = fla(cx.fp as u64 + 18944, 8);
					v24 = (v22 as u64);
					v26 = a0.wrapping_add(v24.wrapping_mul(80u64));
					v27 = fla(cx.fp as u64 + 19200, 8);
					v29 = splat(if ((v26 == v26)) { u32::MAX } else { 0 });
					v30 = bic_r(v3, v29);
					v31 = any(&v30);
					if v31 {
						if92891b972ae0660(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, splat64(v26 as u64), a2);
						v36 = fla(cx.fp as u64 + 23552, 8);
						cpy(at((cx.fp as u64 + 19200), iota(0), 8), at((cx.fp as u64 + 23552), iota(0), 8), &v3, 8);
						break 'b8;
					} else {
						idd991a8009fd6ed8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v26, a2);
						v40 = fla(cx.fp as u64 + 23552, 8);
						cpy(at((cx.fp as u64 + 19200), iota(0), 8), at((cx.fp as u64 + 23552), iota(0), 8), &v3, 8);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 18944), iota(0), 8), at((cx.fp as u64 + 19200), iota(0), 8), &v3, 8);
				v44 = fla(cx.fp as u64 + 1536, 260);
				v45 = v24.wrapping_mul(4u64);
				v46 = add64(v44, splat64(v45 as u64));
				v47 = ld_u32(((cx.fp as u64 + 18944)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v47, |j| (((cx.fp as u64 + 1536).wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v49 = fla(cx.fp as u64 + 9984, 260);
				v50 = add64(v49, splat64(v45 as u64));
				v51 = fla(cx.fp as u64 + 18948, 8);
				v52 = ld_u32(((cx.fp as u64 + 18948)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v52, |j| (((cx.fp as u64 + 9984).wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v54 = any(&v3);
				if v54 {
					v56 = v22.wrapping_add(1u32);
					if v54 {
						if ((v56 < a1)) {
							v22 = v56;
							continue 'l3;
						} else {
							(v64, v65, v66, v67) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
							break 'b4;
						}
					} else {
						(v64, v65, v66, v67) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
						break 'b4;
					}
				} else {
					(v64, v65, v66, v67) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
					break 'b4;
				}
			}
		} else {
			(v64, v65, v66, v67) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
			break 'b4;
		}
	}
	'l4: loop {
		(v69, v70, v71) = (v64, splat(0u32 as u32), splat(4294967295u32 as u32));
		'l7: loop {
			'b15: {
				v72 = any(&v69);
				if v72 {
					v85 = clt_r(v70, splat(a1 as u32));
					v86 = and_r(v69, v85);
					v87 = any(&v86);
					if v87 {
						'b26: {
							v90 = fla(cx.fp as u64 + 1536, 260);
							v91 = cat_w(v70, R([vdupq_n_u32(0); 1]));
							v92 = mul64(v91, splat64(4u64 as u64));
							v93 = add64(v90, v92);
							v94 = lda_u32(v93, v86);
							v95 = fla(cx.fp as u64 + 9984, 260);
							v97 = lda_u32(add64(v95, v92), v86);
							v98 = clt_r(v94, v97);
							v99 = v98;
							v100 = and_r(v86, v99);
							v101 = any(&v100);
							if v101 {
								'b30: {
									v104 = ceq_r(v71, splat(4294967295u32 as u32));
									v105 = v104;
									v106 = bic_r(v100, v105);
									v107 = any(&v106);
									if v107 {
										v118 = add64(splat64(a0 as u64), mul64(v91, splat64(80u64 as u64)));
										v119 = lda_u32(v93, v106);
										v120 = cat_w(v71, R([vdupq_n_u32(0); 1]));
										v122 = add64(splat64(a0 as u64), mul64(v120, splat64(80u64 as u64)));
										v125 = lda_u32(add64(v90, mul64(v120, splat64(4u64 as u64))), v106);
										v126 = i853532a8046c457c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v106, v118, v119, v122, v125);
										v127 = bsl_r(v106, v126, v104);
										v130 = v127;
										break 'b30;
									} else {
										v130 = v104;
										break 'b30;
									}
								}
								v131 = bsl_r(v100, v130, v98);
								v110 = v131;
								break 'b26;
							} else {
								v110 = v98;
								break 'b26;
							}
						}
						v111 = v110;
						v112 = and_r(v86, v111);
						v113 = bsl_r(v112, v70, v71);
						v114 = bic_r(v86, v65);
						v115 = any(&v114);
						if v115 {
							v134 = bsl_r(v114, add_r(v70, splat(1u32 as u32)), v70);
							(v69, v70, v71) = (v114, v134, v113);
							continue 'l7;
						} else {
							v74 = v113;
							break 'b15;
						}
					} else {
						v74 = v71;
						break 'b15;
					}
				} else {
					v74 = v71;
					break 'b15;
				}
			}
			'b29: {
				v75 = bic_r(v64, v65);
				v77 = ceq_r(v74, splat(4294967295u32 as u32));
				v78 = and_r(v75, v77);
				v79 = bsl_r(v78, v66, v67);
				v80 = orr_r(v65, v78);
				v81 = bic_r(v75, v80);
				v82 = any(&v81);
				if v82 {
					'b35: {
						v137 = fla(cx.fp as u64 + 1536, 260);
						v138 = cat_w(v74, R([vdupq_n_u32(0); 1]));
						v140 = add64(v137, mul64(v138, splat64(4u64 as u64)));
						v141 = lda_u32(v140, v81);
						sta_u32(v140, v81, add_r(v141, splat(1u32 as u32)));
						v145 = add64(splat64(a0 as u64), mul64(v138, splat64(80u64 as u64)));
						v147 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v81, v74), 80), R([vdupq_n_u32(0); 1]));
						v148 = v147;
						v149 = and_r(v81, v148);
						v150 = any(&v149);
						if v150 {
							'b38: {
								v157 = fla(cx.fp as u64 + 19968, 80);
								cpy(at((cx.fp as u64 + 19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v74, 80), &v149, 80);
								v159 = fla(cx.fp as u64 + 20028, 80);
								v160 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v149, v162);
								v164 = any(&v163);
								if v164 {
									v174 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
									v175 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v163, v157, v141, v174);
									v176 = bsl_w(v163, v175, splat64((0i64 as i64) as u64));
									v179 = v176;
									break 'b38;
								} else {
									v179 = splat64((0i64 as i64) as u64);
									break 'b38;
								}
							}
							v181 = bsl_r(v149, ne64(v179, a2), v147);
							v167 = v181;
							break 'b35;
						} else {
							v167 = v147;
							break 'b35;
						}
					}
					v168 = v167;
					v169 = and_r(v81, v168);
					v170 = bic_r(v81, v169);
					v171 = bic_r(v170, v80);
					v172 = any(&v171);
					if v172 {
						v183 = i32dc113c4cee5772(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v171, splat64(a0 as u64), v74, a2, v141);
						v184 = v183;
						v185 = and_r(v171, v184);
						v186 = orr_r(v169, v185);
						v187 = bic_r(v171, v186);
						v188 = bic_r(v187, v80);
						v189 = any(&v188);
						if v189 {
							'b46: {
								if ((a3 != 0u64)) {
									(v200, v201) = (v188, splat(0u32 as u32));
									'l45: loop {
										'b51: {
											v202 = any(&v200);
											if v202 {
												v216 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v200, v74), 80);
												v218 = clt_r(v201, v216);
												v219 = and_r(v200, v218);
												v220 = any(&v219);
												if v220 {
													v223 = add_r(a4, v66);
													v224 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v219, v145, v141, v201);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v219, splat64(a3 as u64), v223, v201, v224);
													v226 = bic_r(v219, v80);
													v227 = any(&v226);
													if v227 {
														v231 = bsl_r(v226, add_r(v201, splat(1u32 as u32)), v201);
														(v200, v201) = (v226, v231);
														continue 'l45;
													} else {
														break 'b51;
													}
												} else {
													break 'b51;
												}
											} else {
												break 'b51;
											}
										}
										v204 = add_r(a4, v66);
										v206 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v207 = mul_r(splat(4u32 as u32), v204);
										{ let i = words1(v207); stj_u32(v188, splat(a5 as u32), |j| ((0u64.wrapping_add((v206 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i6f53a26b360f1502(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v188, splat64(a3 as u64), v204, splat(a5 as u32));
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v198 = bsl_r(v188, add_r(v66, splat(1u32 as u32)), v66);
							v153 = v198;
							break 'b29;
						} else {
							v153 = v66;
							break 'b29;
						}
					} else {
						v153 = v66;
						break 'b29;
					}
				} else {
					v153 = v66;
					break 'b29;
				}
			}
			v154 = bic_r(v64, v80);
			v155 = any(&v154);
			if v155 {
				(v64, v65, v66, v67) = (v154, v80, v153, v79);
				continue 'l4;
			} else {
				return v79;
			}
		}
	}
}

/// `text_unicode`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb6fd4e0be66dbad(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v53: u8;
	let mut v55: bool;
	let mut v58: bool;
	let mut v84: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v46: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v92: u32;
	let mut v115: bool;
	let mut v65: bool;
	let mut v98: u8;
	let mut v137: bool;
	let mut v135: bool;
	let mut v70: u8;
	let mut v72: bool;
	let mut v75: bool;
	let mut v105: u8;
	let mut v139: bool;
	let mut v110: u32;
	let mut v111: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v129: u32;
	let mut v131: u32;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v53 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v55 = (((v53 as i32)) != (125i64 as i32));
								v58 = v55;
								break 'b10;
							} else {
								v58 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v58 {
								v45 = v34;
								'l17: loop {
									v46 = any(&v1);
									if v46 {
										v62 = v45.wrapping_add(1u32);
										if v46 {
											'b41: {
												v65 = (v62 < v19);
												if v65 {
													v70 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
													v72 = (((v70 as i32)) != (125i64 as i32));
													v75 = v72;
													break 'b41;
												} else {
													v75 = v65;
													break 'b41;
												}
											}
											if v75 {
												v45 = v62;
												continue 'l17;
											} else {
												v48 = v62;
												break 'b18;
											}
										} else {
											v48 = v62;
											break 'b18;
										}
									} else {
										v48 = v45;
										break 'b18;
									}
								}
							} else {
								v48 = v34;
								break 'b18;
							}
						}
						if ((v48 < v19)) {
							v79 = v48.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v48, v79);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v48, v48);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = idc5200ff66cc093e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v84 = 4294967295u32;
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = i6e332c36cace8969(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v38, v39);
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		if ((v41 == 4294967295u32)) {
			v84 = 4294967295u32;
			break 'b11;
		} else {
			'b27: {
				if ((v41 >= 55296u32)) {
					if ((v41 < 56320u32)) {
						v92 = v40.wrapping_add(1u32);
						if ((v92 < v19)) {
							v98 = (((v20.wrapping_add(((v40 as u64))) as u64)) as *const u8).read_unaligned();
							if ((((v98 as i32)) == (92i64 as i32))) {
								v105 = (((v20.wrapping_add(((v92 as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v105 as i32)) == (117i64 as i32))) {
									'b50: {
										v110 = v40.wrapping_add(2u32);
										v111 = idc5200ff66cc093e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v19, 4u32);
										if ((v111 == 4294967295u32)) {
											v120 = 4294967295u32;
											break 'b50;
										} else {
											v118 = i6e332c36cace8969(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v111);
											v120 = v118;
											break 'b50;
										}
									}
									if ((v120 >= 56320u32)) {
										if ((v120 < 57344u32)) {
											(((a1 as u64)) as *mut u32).write_unaligned(v111);
											v129 = 65536u32.wrapping_add(v41.wrapping_sub(55296u32).wrapping_shl(10u32 as u32));
											v131 = v129.wrapping_add(v120.wrapping_sub(56320u32));
											v84 = v131;
											break 'b11;
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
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
			'b38: {
				v115 = (v41 < 55296u32);
				if v115 {
					v137 = v115;
					break 'b38;
				} else {
					v135 = (v41 >= 57344u32);
					if v135 {
						v139 = (v41 <= 1114111u32);
						v137 = v139;
						break 'b38;
					} else {
						v137 = v135;
						break 'b38;
					}
				}
			}
			if v137 {
				v84 = v41;
				break 'b11;
			} else {
				v84 = 4294967295u32;
				break 'b11;
			}
		}
	}
	return v84;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icba9286e0de76285(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = i03291fb6b2d4d64e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = ica99621b6c1e5852(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}


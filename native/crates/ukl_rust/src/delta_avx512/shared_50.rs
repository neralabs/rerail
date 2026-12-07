//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3a361d177b019e6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: u32;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: R<1>;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v39: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v40: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, v4, v9);
			'l3: loop {
				'b9: {
					v15 = (fp as u64).wrapping_add(8960);
					i884e77aa3c4c70b9(cx, fp.wrapping_add(12288), v0, a0, v12);
					v17 = (fp as u64).wrapping_add(20992);
					core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
					v20 = (((v15.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v22 = (((v15.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v24 = (((v15.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v20)) {
						'b10: {
							if ((a2 < v22)) {
								v39 = v12;
								break 'b10;
							} else {
								v39 = 4294967295u32;
								break 'b10;
							}
						}
						v40 = orr_r(v13, v0);
						(v42, v43, v44) = (v40, v12, v39);
						break 'b9;
					} else {
						(v42, v43, v44) = (v13, v24, v14);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v42);
				v46 = any(&v45);
				if v46 {
					if ((v43 != 4294967295u32)) {
						(v12, v13, v14) = (v43, v42, v44);
						continue 'l3;
					} else {
						(v27, v28) = (v42, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v42, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v4, v9);
			break 'b4;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { 4294967295u32 } else { v28 });
}

/// `rr_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3d75bb3f86c188d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = ie6f311e712be3aad(cx, fp.wrapping_add(1024), v0, v11, v12, v13, a1);
	v19 = (((v9.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
	return v19;
}

/// `atoms_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3dc044770877072(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v19: i32;
	let mut v20: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v19 = v14.wrapping_add(v17.wrapping_mul((8i64 as i32)));
	v20 = (v19 as u32);
	v22 = add_r(splat(v20 as u32), mul_r(splat(8u32 as u32), a1));
	v25 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v22), 1);
	return v25;
}

/// `merge_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia41f9d12c7c063fd(cx: Cx) {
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
	i52970ce6db1d617e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_end_few`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia424b9a319ba3c6f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v8: R<1>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: i64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<1>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<1>;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v214: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<1>;
	let mut v154: R<2>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v215: u64;
	let mut v167: u32;
	let mut v224: u32;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u64;
	let mut v238: i64;
	let mut v240: i64;
	let mut v258: u32;
	let mut v250: u32;
	let mut v259: u64;
	let mut v261: u64;
	let mut v262: u8;
	let mut v271: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<1, 2>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(((v155 as u32)) as u32), v151, v65); for r in 0..1 { scatter_u32((0u64.wrapping_add((v147 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = ie762d33eda9264b1(cx, fp.wrapping_add(2560), v65, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					i6067a7b45c07a0ce(cx, fp.wrapping_add(2560), v176, a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								i1ad5a1a5ac41204b(cx, fp.wrapping_add(2560), v176, a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = ibc8e0dae56f7e64f(cx, fp.wrapping_add(2560), v176, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				if v184 {
					v214 = 0u32;
					'l56: loop {
						v215 = a0.wrapping_add(51536u64);
						(((v215.wrapping_add((((v214 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v224 = v214.wrapping_add(1u32);
							if v184 {
								if ((v224 < 8192u32)) {
									v214 = v224;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v232 = 0u32;
						'l79: loop {
							v233 = a0.wrapping_add(1360u64);
							v236 = v233.wrapping_add((((v232 as u64)).wrapping_mul(16u64)));
							v238 = (((v236.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v240 = (((v236.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							i308fbb408933634d(cx, fp.wrapping_add(2560), v177, a0, v238, ((v240 as u64)));
							if v184 {
								v250 = v232.wrapping_add(1u32);
								if v184 {
									if ((v250 < v32)) {
										v232 = v250;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i233de985ca919ea7(cx, fp.wrapping_add(2560), v177, a0, a1, a2);
				if v184 {
					v258 = 0u32;
					'l84: loop {
						v259 = a0.wrapping_add(80u64);
						v261 = v259.wrapping_add(((v258 as u64)));
						v262 = ic0e7666d7902d7b9(cx, fp.wrapping_add(3584), v177, a0, v258);
						(((v261 as u64)) as *mut u8).write_unaligned(v262);
						if v184 {
							v271 = v258.wrapping_add(1u32);
							if v184 {
								if ((v271 < 256u32)) {
									v258 = v271;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `merge_digests_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia49329eefdd38def(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v7: R<1>;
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
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(46592), v7);
	v56 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = iaa5f307f01ec3341(cx, fp.wrapping_add(46592), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = id1ba8af78dbc54b1(cx, fp.wrapping_add(46592), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 15] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			ic6a5475b0c9c1c51(cx, fp.wrapping_add(46592), v7, v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = if157af20bb01d583(cx, fp.wrapping_add(46592), v7, v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 64);
			i1219f4e163914fc0(cx, fp.wrapping_add(46592), v7, v133, v129);
			v136 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = if157af20bb01d583(cx, fp.wrapping_add(46592), v7, v53, v139);
			v141 = fla((fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = if157af20bb01d583(cx, fp.wrapping_add(46592), v7, v53, v143);
			v145 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32_o(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((fp as u64).wrapping_add(42496), 104);
			iea6c90fe3d9a016d(cx, fp.wrapping_add(46592), v7, splat64(v144 as u64), v122, v149);
			v152 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v7, 104);
			i96d7294be0b20731(cx, fp.wrapping_add(46592), v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4b095d9bff678dc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v15: u32;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v57: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: u64;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: u64;
	let mut v175: i64;
	let mut v176: i64;
	let mut v177: i64;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v227: u64;
	let mut v228: u64;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v275: i64;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v286: bool;
	let mut v662: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v313: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v373: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v346: i64;
	let mut v347: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v393: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v406: R<2>;
	let mut v408: i64;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v596: i64;
	let mut v597: R<2>;
	let mut v598: i64;
	let mut v600: i64;
	let mut v601: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v605: R<1>;
	let mut v606: u32;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v459: bool;
	let mut v615: u32;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v472: i64;
	let mut v473: R<2>;
	let mut v474: i64;
	let mut v476: i64;
	let mut v477: R<2>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v579: i64;
	let mut v580: R<2>;
	let mut v581: i64;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v518: i64;
	let mut v519: R<2>;
	let mut v520: i64;
	let mut v522: i64;
	let mut v523: R<2>;
	let mut v632: i64;
	let mut v633: i64;
	let mut v636: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v527: R<1>;
	let mut v528: u32;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v649: u32;
	let mut v537: u32;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v554: i64;
	let mut v555: i64;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v571: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v53 = ic37514b26afe1aef(cx, fp.wrapping_add(6144), v1, a0, a2);
		if v53 {
			v55 = i1de71fe0243259de(cx, fp.wrapping_add(6144), v1, a0, a1, a2, a3);
			v61 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = ia3d75bb3f86c188d(cx, fp.wrapping_add(7168), v1, a0, a2);
				if ((((v57 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v66, v67, v68) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v66, v67, v68) = (v1, v6, v15);
					break 'b6;
				}
			}
			v69 = any(&v66);
			if v69 {
				v71 = a0.wrapping_add(8u64);
				v72 = (((v71 as u64)) as *const u64).read_unaligned();
				v73 = a0.wrapping_add(40u64);
				v74 = (((v71 as u64)) as *const u64).read_unaligned();
				v75 = i321ba1149bd2aac8(cx, fp.wrapping_add(7168), v66, v72, v73, v74, splat(a2 as u32));
				(v78, v79, v80, v81) = (v66, v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v82 = any(&v78);
						if v82 {
							v93 = cne_r(v79, splat(4294967295u32 as u32));
							v94 = and_r(v78, v93);
							v95 = any(&v94);
							if v95 {
								v98 = i6960f3051328fa9a(cx, fp.wrapping_add(7168), v94, a0, v79);
								v103 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v98, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(26u32 as u32));
								v104 = and_r(v94, v103);
								v106 = ceq_r(v80, splat(0u32 as u32));
								v107 = bic_r(v104, v106);
								v109 = bsl_r(v104, bsl_r(v107, v81, v79), v81);
								v111 = bsl_r(v104, add_r(v80, splat(1u32 as u32)), v80);
								v112 = bic_r(v94, v67);
								v113 = any(&v112);
								if v113 {
									v116 = i2847c6bb0997ffe1(cx, fp.wrapping_add(6144), v112, a0, a2, v79);
									(v78, v79, v80, v81) = (v112, v116, v111, v109);
									continue 'l9;
								} else {
									(v84, v85) = (v111, v109);
									break 'b14;
								}
							} else {
								(v84, v85) = (v80, v81);
								break 'b14;
							}
						} else {
							(v84, v85) = (v80, v81);
							break 'b14;
						}
					}
					'b19: {
						v86 = bic_r(v66, v67);
						v88 = cne_r(v84, splat(1u32 as u32));
						v89 = and_r(v86, v88);
						v90 = any(&v89);
						if v90 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v120 = bsl_r(v89, splat(5u32 as u32), splat(v68 as u32));
							v121 = orr_r(v67, v89);
							(v124, v125) = (v121, v120);
							break 'b19;
						} else {
							(v124, v125) = (v67, splat(v68 as u32));
							break 'b19;
						}
					}
					v126 = bic_r(v86, v124);
					v127 = any(&v126);
					if v127 {
						'b24: {
							v129 = ib80a330e4b8648a5(cx, fp.wrapping_add(6144), v126, a0, v85, 29u32);
							v131 = cne_r(v129, splat(4294967295u32 as u32));
							v132 = and_r(v126, v131);
							v133 = any(&v132);
							if v133 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v85)[last(&v132)] as u32));
								v137 = bsl_r(v132, splat(6u32 as u32), v125);
								v138 = orr_r(v124, v132);
								(v141, v142) = (v138, v137);
								break 'b24;
							} else {
								(v141, v142) = (v124, v125);
								break 'b24;
							}
						}
						v143 = bic_r(v126, v141);
						v144 = any(&v143);
						if v144 {
							'b29: {
								v146 = icc4f495a8afa631a(cx, fp.wrapping_add(6144), v143, a0, a2, 28u32);
								v148 = cne_r(v146, splat(4294967295u32 as u32));
								v149 = and_r(v143, v148);
								v150 = any(&v149);
								if v150 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v154 = bsl_r(v149, splat(7u32 as u32), v142);
									v155 = orr_r(v141, v149);
									(v158, v159) = (v155, v154);
									break 'b29;
								} else {
									(v158, v159) = (v141, v142);
									break 'b29;
								}
							}
							v160 = bic_r(v143, v158);
							v161 = any(&v160);
							if v161 {
								v163 = (fp as u64).wrapping_add(1792);
								v164 = i2bbc847cd859503c(cx, fp.wrapping_add(6144), v160, a0, v85, v163, a3);
								v166 = cne_r(v164, splat(4294967295u32 as u32));
								v167 = and_r(v160, v166);
								v168 = bsl_r(v167, v164, v159);
								v169 = orr_r(v158, v167);
								v170 = bic_r(v160, v169);
								v171 = any(&v170);
								if v171 {
									'b36: {
										v174 = a0.wrapping_add(176u64);
										v175 = (((v174 as u64)) as *const i64).read_unaligned();
										v176 = (a2 as i64);
										v177 = (((v163 as u64)) as *const i64).read_unaligned();
										i8e7c9dbf288f4365(cx, fp.wrapping_add(6144), v170, a1, 0u32, splat64(v175 as u64), splat64(v176 as u64), splat64(v177 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v179 = ib80a330e4b8648a5(cx, fp.wrapping_add(6144), v170, a0, v85, 30u32);
										v181 = cne_r(v179, splat(4294967295u32 as u32));
										v182 = and_r(v170, v181);
										v183 = any(&v182);
										if v183 {
											v186 = ieb69a59117947366(cx, fp.wrapping_add(6144), v182, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v179, a3);
											v188 = cne_r(v186, splat(4294967295u32 as u32));
											v189 = and_r(v182, v188);
											v190 = bsl_r(v189, v186, v168);
											v191 = orr_r(v169, v189);
											(v194, v195) = (v191, v190);
											break 'b36;
										} else {
											(v194, v195) = (v169, v168);
											break 'b36;
										}
									}
									v196 = bic_r(v170, v194);
									v197 = any(&v196);
									if v197 {
										v199 = icc4f495a8afa631a(cx, fp.wrapping_add(6144), v196, a0, a2, 27u32);
										v201 = ceq_r(v199, splat(4294967295u32 as u32));
										v202 = and_r(v196, v201);
										v203 = bsl_r(v202, splat(4294967295u32 as u32), v195);
										v204 = orr_r(v194, v202);
										v205 = bic_r(v196, v204);
										v206 = any(&v205);
										if v206 {
											'b43: {
												v209 = i6960f3051328fa9a(cx, fp.wrapping_add(7168), v205, a0, v199);
												v212 = cne_r(and_r(v209, splat(65535u32 as u32)), splat(23u32 as u32));
												v213 = and_r(v205, v212);
												v214 = any(&v213);
												if v214 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v199)[last(&v213)] as u32));
													v218 = bsl_r(v213, splat(8u32 as u32), v203);
													v219 = orr_r(v204, v213);
													(v222, v223) = (v219, v218);
													break 'b43;
												} else {
													(v222, v223) = (v204, v203);
													break 'b43;
												}
											}
											v224 = bic_r(v205, v222);
											v225 = any(&v224);
											if v225 {
												v227 = (((v71 as u64)) as *const u64).read_unaligned();
												v228 = (((v71 as u64)) as *const u64).read_unaligned();
												v229 = i321ba1149bd2aac8(cx, fp.wrapping_add(7168), v224, v227, v73, v228, v199);
												(v232, v233, v234, v235, v236) = (v224, v229, v222, splat((0i64 as i32) as u32), v223);
												'l46: loop {
													'b51: {
														v237 = any(&v232);
														if v237 {
															v245 = cne_r(v233, splat(4294967295u32 as u32));
															v246 = and_r(v232, v245);
															v247 = any(&v246);
															if v247 {
																'b56: {
																	v250 = ibac11ae615a2cab6(cx, fp.wrapping_add(6144), v246, a0, v233);
																	v252 = ceq_r(v250, R([vdupq_n_u32(0); 1]));
																	v253 = and_r(v246, v252);
																	v254 = bic_r(v246, v253);
																	v255 = bic_r(v254, v234);
																	v256 = any(&v255);
																	if v256 {
																		'b57: {
																			v259 = i6960f3051328fa9a(cx, fp.wrapping_add(7168), v255, a0, v233);
																			v260 = and_r(v259, splat(65535u32 as u32));
																			v262 = ceq_r(v260, splat(25u32 as u32));
																			v263 = and_r(v255, v262);
																			v264 = bic_r(v255, v262);
																			v265 = any(&v263);
																			if v265 {
																				v275 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v276 = i2d28490168173a5d(cx, fp.wrapping_add(6144), v263, a0, a1, a2, v235, v275, v233, a3);
																				v278 = cne_r(v276, splat(4294967295u32 as u32));
																				v279 = and_r(v263, v278);
																				v280 = bsl_r(v279, v276, v236);
																				v281 = orr_r(v234, v279);
																				(v284, v285) = (v280, v281);
																				break 'b57;
																			} else {
																				(v284, v285) = (v236, v234);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v286 = any(&v264);
																			if v286 {
																				'b67: {
																					v289 = ceq_r(v260, splat(26u32 as u32));
																					v290 = and_r(v264, v289);
																					v291 = bic_r(v264, v289);
																					v292 = any(&v290);
																					if v292 {
																						'b68: {
																							v304 = ib80a330e4b8648a5(cx, fp.wrapping_add(6144), v290, a0, v233, 33u32);
																							v306 = ceq_r(v304, splat(4294967295u32 as u32));
																							v307 = and_r(v290, v306);
																							v308 = any(&v307);
																							if v308 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v307)] as u32));
																								v316 = bsl_r(v307, splat(9u32 as u32), v284);
																								v317 = orr_r(v285, v307);
																								(v320, v321) = (v317, v316);
																								break 'b68;
																							} else {
																								(v320, v321) = (v285, v284);
																								break 'b68;
																							}
																						}
																						v322 = bic_r(v290, v253);
																						v323 = bic_r(v322, v320);
																						v324 = any(&v323);
																						if v324 {
																							'b80: {
																								v326 = i6960f3051328fa9a(cx, fp.wrapping_add(7168), v323, a0, v304);
																								v329 = cne_r(and_r(v326, splat(65535u32 as u32)), splat(25u32 as u32));
																								v330 = and_r(v323, v329);
																								v331 = any(&v330);
																								if v331 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v304)[last(&v330)] as u32));
																									v335 = bsl_r(v330, splat(10u32 as u32), v321);
																									v336 = orr_r(v320, v330);
																									(v339, v340) = (v336, v335);
																									break 'b80;
																								} else {
																									(v339, v340) = (v320, v321);
																									break 'b80;
																								}
																							}
																							v341 = bic_r(v323, v253);
																							v342 = bic_r(v341, v339);
																							v343 = any(&v342);
																							if v343 {
																								v346 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v347 = i2d28490168173a5d(cx, fp.wrapping_add(6144), v342, a0, a1, a2, v235, v346, v304, a3);
																								v349 = cne_r(v347, splat(4294967295u32 as u32));
																								v350 = and_r(v342, v349);
																								v351 = bsl_r(v350, v347, v340);
																								v352 = orr_r(v339, v350);
																								(v311, v312) = (v351, v352);
																								break 'b67;
																							} else {
																								(v311, v312) = (v340, v339);
																								break 'b67;
																							}
																						} else {
																							(v311, v312) = (v321, v320);
																							break 'b67;
																						}
																					} else {
																						(v311, v312) = (v284, v285);
																						break 'b67;
																					}
																				}
																				v313 = any(&v291);
																				if v313 {
																					'b79: {
																						v356 = ceq_r(v260, splat(27u32 as u32));
																						v357 = and_r(v291, v356);
																						v358 = bic_r(v291, v356);
																						v359 = any(&v357);
																						if v359 {
																							'b81: {
																								v362 = ib80a330e4b8648a5(cx, fp.wrapping_add(6144), v357, a0, v233, 35u32);
																								v364 = ceq_r(v362, splat(4294967295u32 as u32));
																								v365 = and_r(v357, v364);
																								v366 = any(&v365);
																								if v366 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v365)] as u32));
																									v376 = bsl_r(v365, splat(11u32 as u32), v311);
																									v377 = orr_r(v312, v365);
																									(v380, v381) = (v377, v376);
																									break 'b81;
																								} else {
																									(v380, v381) = (v312, v311);
																									break 'b81;
																								}
																							}
																							v382 = bic_r(v357, v253);
																							v383 = bic_r(v382, v380);
																							v384 = any(&v383);
																							if v384 {
																								'b90: {
																									v386 = ib80a330e4b8648a5(cx, fp.wrapping_add(6144), v383, a0, v233, 36u32);
																									v388 = ceq_r(v386, splat(4294967295u32 as u32));
																									v389 = bic_r(v383, v388);
																									v390 = any(&v389);
																									if v390 {
																										v393 = i6960f3051328fa9a(cx, fp.wrapping_add(7168), v389, a0, v386);
																										v395 = bsl_r(v389, and_r(v393, splat(65535u32 as u32)), splat(0u32 as u32));
																										v398 = v395;
																										break 'b90;
																									} else {
																										v398 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v399 = ceq_r(v398, splat(31u32 as u32));
																									v401 = orr_r(v399, ceq_r(v398, splat(32u32 as u32)));
																									v402 = v401;
																									v403 = and_r(v383, v402);
																									v404 = any(&v403);
																									if v404 {
																										v406 = i18a24dac955b3652(cx, fp.wrapping_add(6144), v403, a0, v362);
																										v408 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v410 = bsl_r(v403, eq64(v406, splat64(v408 as u64)), v401);
																										v413 = v410;
																										break 'b93;
																									} else {
																										v413 = v401;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v414 = v413;
																									v415 = and_r(v383, v414);
																									v416 = any(&v415);
																									if v416 {
																										'b99: {
																											v418 = ib80a330e4b8648a5(cx, fp.wrapping_add(6144), v415, a0, v233, 34u32);
																											v420 = ceq_r(v418, splat(4294967295u32 as u32));
																											v421 = and_r(v415, v420);
																											v422 = any(&v421);
																											if v422 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v421)] as u32));
																												v434 = bsl_r(v421, splat(12u32 as u32), v381);
																												v435 = orr_r(v380, v421);
																												(v438, v439) = (v435, v434);
																												break 'b99;
																											} else {
																												(v438, v439) = (v380, v381);
																												break 'b99;
																											}
																										}
																										v440 = bic_r(v415, v253);
																										v441 = bic_r(v440, v438);
																										v442 = any(&v441);
																										if v442 {
																											'b111: {
																												v444 = v399;
																												v445 = and_r(v441, v444);
																												v446 = bic_r(v441, v444);
																												v447 = any(&v445);
																												if v447 {
																													'b114: {
																														v450 = ib80a330e4b8648a5(cx, fp.wrapping_add(6144), v445, a0, v386, 39u32);
																														v452 = ceq_r(v450, splat(4294967295u32 as u32));
																														v453 = and_r(v445, v452);
																														v454 = any(&v453);
																														if v454 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v453)] as u32));
																															v462 = bsl_r(v453, splat(16u32 as u32), v439);
																															v463 = orr_r(v438, v453);
																															(v466, v467) = (v463, v462);
																															break 'b114;
																														} else {
																															(v466, v467) = (v438, v439);
																															break 'b114;
																														}
																													}
																													v468 = bic_r(v445, v253);
																													v469 = bic_r(v468, v466);
																													v470 = any(&v469);
																													if v470 {
																														v472 = (((v174 as u64)) as *const i64).read_unaligned();
																														v473 = sx64(v235);
																														v474 = ((-1i64 as i32) as i64);
																														v476 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v477 = i18a24dac955b3652(cx, fp.wrapping_add(6144), v469, a0, v450);
																														i8e7c9dbf288f4365(cx, fp.wrapping_add(6144), v469, a1, 1u32, splat64(v472 as u64), splat64(v176 as u64), v473, splat64(v474 as u64), splat64(v476 as u64), v477);
																														v479 = ib80a330e4b8648a5(cx, fp.wrapping_add(6144), v469, a0, v386, 30u32);
																														v481 = cne_r(v479, splat(4294967295u32 as u32));
																														v482 = and_r(v469, v481);
																														v483 = any(&v482);
																														if v483 {
																															v486 = ieb69a59117947366(cx, fp.wrapping_add(6144), v482, a0, a1, splat(a2 as u32), v235, v479, a3);
																															v488 = cne_r(v486, splat(4294967295u32 as u32));
																															v489 = and_r(v482, v488);
																															v490 = bsl_r(v489, v486, v467);
																															v491 = orr_r(v466, v489);
																															(v457, v458) = (v490, v491);
																															break 'b111;
																														} else {
																															(v457, v458) = (v467, v466);
																															break 'b111;
																														}
																													} else {
																														(v457, v458) = (v467, v466);
																														break 'b111;
																													}
																												} else {
																													(v457, v458) = (v439, v438);
																													break 'b111;
																												}
																											}
																											'b122: {
																												v459 = any(&v446);
																												if v459 {
																													'b127: {
																														v494 = ib80a330e4b8648a5(cx, fp.wrapping_add(6144), v446, a0, v386, 35u32);
																														v496 = ceq_r(v494, splat(4294967295u32 as u32));
																														v497 = and_r(v446, v496);
																														v498 = any(&v497);
																														if v498 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v497)] as u32));
																															v508 = bsl_r(v497, splat(17u32 as u32), v457);
																															v509 = orr_r(v458, v497);
																															(v512, v513) = (v509, v508);
																															break 'b127;
																														} else {
																															(v512, v513) = (v458, v457);
																															break 'b127;
																														}
																													}
																													v514 = bic_r(v446, v253);
																													v515 = bic_r(v514, v512);
																													v516 = any(&v515);
																													if v516 {
																														v518 = (((v174 as u64)) as *const i64).read_unaligned();
																														v519 = sx64(v235);
																														v520 = ((-1i64 as i32) as i64);
																														v522 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v523 = i18a24dac955b3652(cx, fp.wrapping_add(6144), v515, a0, v494);
																														i8e7c9dbf288f4365(cx, fp.wrapping_add(6144), v515, a1, 1u32, splat64(v518 as u64), splat64(v176 as u64), v519, splat64(v520 as u64), splat64(v522 as u64), v523);
																														if v516 {
																															(v527, v528, v529, v530) = (v515, 0u32, v513, v512);
																															'l138: loop {
																																'b145: {
																																	if ((v528 == 0u32)) {
																																		v537 = 34u32;
																																		break 'b145;
																																	} else {
																																		v537 = 36u32;
																																		break 'b145;
																																	}
																																}
																																'b150: {
																																	v538 = ib80a330e4b8648a5(cx, fp.wrapping_add(6144), v527, a0, v386, v537);
																																	v540 = ceq_r(v538, splat(4294967295u32 as u32));
																																	v541 = and_r(v527, v540);
																																	v542 = any(&v541);
																																	if v542 {
																																		(((a3 as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v541)] as u32));
																																		v545 = bsl_r(v541, splat(18u32 as u32), v529);
																																		v546 = orr_r(v530, v541);
																																		(v549, v550) = (v546, v545);
																																		break 'b150;
																																	} else {
																																		(v549, v550) = (v530, v529);
																																		break 'b150;
																																	}
																																}
																																'b153: {
																																	v551 = bic_r(v527, v549);
																																	v552 = any(&v551);
																																	if v552 {
																																		v554 = (((v174 as u64)) as *const i64).read_unaligned();
																																		v555 = (v528 as i64);
																																		i8e7c9dbf288f4365(cx, fp.wrapping_add(6144), v551, a1, 2u32, splat64(v554 as u64), splat64(v176 as u64), v519, splat64(v520 as u64), splat64(v555 as u64), cat_w(v538, R([vdupq_n_u32(0); 1])));
																																		v558 = i259c99a0b2eabbde(cx, fp.wrapping_add(6144), v551, a0, a1, v538, a3);
																																		v560 = cne_r(v558, splat(4294967295u32 as u32));
																																		v561 = and_r(v551, v560);
																																		v562 = bsl_r(v561, v558, v550);
																																		v563 = orr_r(v549, v561);
																																		(v566, v567) = (v563, v562);
																																		break 'b153;
																																	} else {
																																		(v566, v567) = (v549, v550);
																																		break 'b153;
																																	}
																																}
																																v568 = bic_r(v527, v566);
																																v569 = any(&v568);
																																if v569 {
																																	v571 = v528.wrapping_add(1u32);
																																	if v569 {
																																		if ((v571 < 2u32)) {
																																			(v527, v528, v529, v530) = (v568, v571, v567, v566);
																																			continue 'l138;
																																		} else {
																																			(v501, v502) = (v566, v567);
																																			break 'b122;
																																		}
																																	} else {
																																		(v501, v502) = (v566, v567);
																																		break 'b122;
																																	}
																																} else {
																																	(v501, v502) = (v566, v567);
																																	break 'b122;
																																}
																															}
																														} else {
																															(v501, v502) = (v512, v513);
																															break 'b122;
																														}
																													} else {
																														(v501, v502) = (v512, v513);
																														break 'b122;
																													}
																												} else {
																													(v501, v502) = (v458, v457);
																													break 'b122;
																												}
																											}
																											v503 = bic_r(v441, v253);
																											v504 = bic_r(v503, v501);
																											v505 = any(&v504);
																											if v505 {
																												v579 = (((v174 as u64)) as *const i64).read_unaligned();
																												v580 = sx64(v235);
																												v581 = ((-1i64 as i32) as i64);
																												i8e7c9dbf288f4365(cx, fp.wrapping_add(6144), v504, a1, 2u32, splat64(v579 as u64), splat64(v176 as u64), v580, splat64(v581 as u64), splat64(v581 as u64), cat_w(v418, R([vdupq_n_u32(0); 1])));
																												v584 = i259c99a0b2eabbde(cx, fp.wrapping_add(6144), v504, a0, a1, v418, a3);
																												v586 = cne_r(v584, splat(4294967295u32 as u32));
																												v587 = and_r(v504, v586);
																												v588 = bsl_r(v587, v584, v502);
																												v589 = orr_r(v501, v587);
																												v590 = bic_r(v504, v589);
																												v592 = bsl_r(v590, add_r(v235, splat((1i64 as i32) as u32)), v235);
																												v593 = orr_r(v253, v590);
																												(v425, v426, v427, v428) = (v593, v589, v592, v588);
																												break 'b98;
																											} else {
																												(v425, v426, v427, v428) = (v253, v501, v235, v502);
																												break 'b98;
																											}
																										} else {
																											(v425, v426, v427, v428) = (v253, v438, v235, v439);
																											break 'b98;
																										}
																									} else {
																										(v425, v426, v427, v428) = (v253, v380, v235, v381);
																										break 'b98;
																									}
																								}
																								v429 = bic_r(v383, v425);
																								v430 = bic_r(v429, v426);
																								v431 = any(&v430);
																								if v431 {
																									v596 = (((v174 as u64)) as *const i64).read_unaligned();
																									v597 = sx64(v427);
																									v598 = ((-1i64 as i32) as i64);
																									v600 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v601 = i18a24dac955b3652(cx, fp.wrapping_add(6144), v430, a0, v362);
																									i8e7c9dbf288f4365(cx, fp.wrapping_add(6144), v430, a1, 1u32, splat64(v596 as u64), splat64(v176 as u64), v597, splat64(v598 as u64), splat64(v600 as u64), v601);
																									if v431 {
																										(v605, v606, v607, v608) = (v430, 0u32, v428, v426);
																										'l108: loop {
																											'b117: {
																												if ((v606 == 0u32)) {
																													v615 = 34u32;
																													break 'b117;
																												} else {
																													v615 = 36u32;
																													break 'b117;
																												}
																											}
																											'b130: {
																												v616 = ib80a330e4b8648a5(cx, fp.wrapping_add(6144), v605, a0, v233, v615);
																												v618 = ceq_r(v616, splat(4294967295u32 as u32));
																												v619 = and_r(v605, v618);
																												v620 = any(&v619);
																												if v620 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v619)] as u32));
																													v623 = bsl_r(v619, splat(12u32 as u32), v607);
																													v624 = orr_r(v608, v619);
																													(v627, v628) = (v624, v623);
																													break 'b130;
																												} else {
																													(v627, v628) = (v608, v607);
																													break 'b130;
																												}
																											}
																											'b137: {
																												v629 = bic_r(v605, v627);
																												v630 = any(&v629);
																												if v630 {
																													v632 = (((v174 as u64)) as *const i64).read_unaligned();
																													v633 = (v606 as i64);
																													i8e7c9dbf288f4365(cx, fp.wrapping_add(6144), v629, a1, 2u32, splat64(v632 as u64), splat64(v176 as u64), v597, splat64(v598 as u64), splat64(v633 as u64), cat_w(v616, R([vdupq_n_u32(0); 1])));
																													v636 = i259c99a0b2eabbde(cx, fp.wrapping_add(6144), v629, a0, a1, v616, a3);
																													v638 = cne_r(v636, splat(4294967295u32 as u32));
																													v639 = and_r(v629, v638);
																													v640 = bsl_r(v639, v636, v628);
																													v641 = orr_r(v627, v639);
																													(v644, v645) = (v641, v640);
																													break 'b137;
																												} else {
																													(v644, v645) = (v627, v628);
																													break 'b137;
																												}
																											}
																											v646 = bic_r(v605, v644);
																											v647 = any(&v646);
																											if v647 {
																												v649 = v606.wrapping_add(1u32);
																												if v647 {
																													if ((v649 < 2u32)) {
																														(v605, v606, v607, v608) = (v646, v649, v645, v644);
																														continue 'l108;
																													} else {
																														(v369, v370, v371, v372) = (v425, v645, v644, v427);
																														break 'b79;
																													}
																												} else {
																													(v369, v370, v371, v372) = (v425, v645, v644, v427);
																													break 'b79;
																												}
																											} else {
																												(v369, v370, v371, v372) = (v425, v645, v644, v427);
																												break 'b79;
																											}
																										}
																									} else {
																										(v369, v370, v371, v372) = (v425, v428, v426, v427);
																										break 'b79;
																									}
																								} else {
																									(v369, v370, v371, v372) = (v425, v428, v426, v427);
																									break 'b79;
																								}
																							} else {
																								(v369, v370, v371, v372) = (v253, v381, v380, v235);
																								break 'b79;
																							}
																						} else {
																							(v369, v370, v371, v372) = (v253, v311, v312, v235);
																							break 'b79;
																						}
																					}
																					v373 = any(&v358);
																					if v373 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v358)] as u32));
																						v658 = bsl_r(v358, splat(13u32 as u32), v370);
																						v659 = orr_r(v371, v358);
																						(v295, v296, v297, v298) = (v369, v659, v372, v658);
																						break 'b64;
																					} else {
																						(v295, v296, v297, v298) = (v369, v371, v372, v370);
																						break 'b64;
																					}
																				} else {
																					(v295, v296, v297, v298) = (v253, v312, v235, v311);
																					break 'b64;
																				}
																			} else {
																				(v295, v296, v297, v298) = (v253, v285, v235, v284);
																				break 'b64;
																			}
																		}
																		v299 = bic_r(v255, v295);
																		v300 = bic_r(v299, v296);
																		v302 = bsl_r(v300, add_r(v297, splat((1i64 as i32) as u32)), v297);
																		(v268, v269, v270) = (v296, v302, v298);
																		break 'b56;
																	} else {
																		(v268, v269, v270) = (v234, v235, v236);
																		break 'b56;
																	}
																}
																v271 = bic_r(v246, v268);
																v272 = any(&v271);
																if v272 {
																	v662 = i9b4b3f9e34d9e902(cx, fp.wrapping_add(6144), v271, a0, v199, v233);
																	(v232, v233, v234, v235, v236) = (v271, v662, v268, v269, v270);
																	continue 'l46;
																} else {
																	(v239, v240) = (v268, v270);
																	break 'b51;
																}
															} else {
																(v239, v240) = (v234, v236);
																break 'b51;
															}
														} else {
															(v239, v240) = (v234, v236);
															break 'b51;
														}
													}
													v241 = bic_r(v224, v239);
													v242 = bsl_r(v241, splat(4294967295u32 as u32), v240);
													v61 = v242;
													break 'b3;
												}
											} else {
												v61 = v223;
												break 'b3;
											}
										} else {
											v61 = v203;
											break 'b3;
										}
									} else {
										v61 = v195;
										break 'b3;
									}
								} else {
									v61 = v168;
									break 'b3;
								}
							} else {
								v61 = v159;
								break 'b3;
							}
						} else {
							v61 = v142;
							break 'b3;
						}
					} else {
						v61 = v125;
						break 'b3;
					}
				}
			} else {
				v61 = splat(v68 as u32);
				break 'b3;
			}
		}
	}
	return v61;
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4d31f0595e2de1e(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i4cbf9e5a828a700a(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if157af20bb01d583(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia52996a63c6bf5dc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia541e9e5b9f3b1e2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia56349ad4f0a53bd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<1, 2>(v17);
			v20 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
			v21 = R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
			v23 = orr_r(v21, R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v24 = R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
			v26 = orr_r(v24, R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R([{ let r = 0usize; vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
			v36 = eor_r(v32, R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))) }]));
			v38 = eor_r(v34, R([{ let r = 0usize; vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v40 = eor_r(v36, R([{ let r = 0usize; vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 1]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = iba3b2a210bf2c6f2(cx, fp.wrapping_add(0), v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia56e927ee7bfb8dc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v27: u32;
	let mut v39: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v71: u32;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: u32;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v124: R<1>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v152: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v153: R<1>;
	let mut v204: bool;
	let mut v170: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v206: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v253: R<1>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v27 = 0u32;
		v39 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v42 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, a9), 1);
		v43 = ceq_r(v42, splat(6u32 as u32));
		v46 = orr_r(v43, ceq_r(v42, splat(8u32 as u32)));
		v47 = and_r(v6, v46);
		v48 = any(&v47);
		if v48 {
			if ((a11 != 0u64)) {
				i068a918874e85f03(cx, fp.wrapping_add(33280), v47, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v53, v54) = (v47, 1u32);
				break 'b5;
			} else {
				(v53, v54) = (v47, 1u32);
				break 'b5;
			}
		} else {
			(v53, v54) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v55 = bic_r(v6, v53);
		v56 = any(&v55);
		if v56 {
			'b11: {
				v61 = a7.wrapping_add(324u64);
				v62 = (((v61 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v62 as u32), a8), splat(0u32 as u32))));
				v69 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v55, v66), 1);
				v71 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v73 = add_r(splat(v71 as u32), mul_r(splat(4u32 as u32), v69));
				v76 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v73), 1);
				v77 = add_r(v76, splat(20u32 as u32));
				v80 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v77), 1);
				v82 = cne_r(v80, splat(0u32 as u32));
				v83 = and_r(v55, v82);
				v84 = any(&v83);
				if v84 {
					v89 = fla((fp as u64).wrapping_add(41728), 288);
					i103071f0ad0d7f80(cx, fp.wrapping_add(60416), v83, a0, a1, a4, a7, a8, a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
					v91 = fla((fp as u64).wrapping_add(79872), 288);
					cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(79872), &v83, 288);
					v93 = fla((fp as u64).wrapping_add(51200), 288);
					cpyb((fp as u64).wrapping_add(51200), (fp as u64).wrapping_add(41728), &v83, 288);
					v95 = fla((fp as u64).wrapping_add(10240), 288);
					cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(51200), &v83, 288);
					v97 = i7ceddcc5d65d18d7(cx, fp.wrapping_add(33280), v83, v95, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v98 = bsl_r(v83, v97, splat(v54 as u32));
					v99 = orr_r(v53, v83);
					(v102, v103) = (v99, v98);
					break 'b11;
				} else {
					(v102, v103) = (v53, splat(v54 as u32));
					break 'b11;
				}
			}
			v104 = bic_r(v55, v102);
			v105 = any(&v104);
			if v105 {
				'b16: {
					v107 = (((v61 as u64)) as *const u32).read_unaligned();
					v111 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v107 as u32), a8), splat(1u32 as u32))));
					v114 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v104, v111), 1);
					v115 = fla((fp as u64).wrapping_add(19712), 176);
					v116 = fla((fp as u64).wrapping_add(25344), 176);
					ibcb67134b83684f0(cx, fp.wrapping_add(33280), v104, splat64(a0 as u64), splat64(a2 as u64), v114, a3, v39);
					v118 = fla((fp as u64).wrapping_add(51200), 176);
					cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(51200), &v104, 176);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(25344), &v104, 176);
					v124 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v114), splat(0u32 as u32))));
					v127 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v104, v124), 1);
					v128 = v127;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v105 {
								'b30: {
									if ((a10 == 3u32)) {
										v187 = ic427810a01b590cc(cx, fp.wrapping_add(33280), v104, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9);
										v188 = lo::<1, 2>(v187);
										v190 = lo::<1, 2>(shr64(v187, (32u64 as u32) % 64));
										v191 = i16dbd64ad819c8ae(cx, fp.wrapping_add(33280), v104, v115, v190, v188);
										(v200, v201, v202, v203) = (v104, v191, splat(if false { u32::MAX } else { 0 }), v20);
										'l29: loop {
											'b42: {
												v204 = any(&v200);
												if v204 {
													v209 = cne_r(v201, splat(4294967295u32 as u32));
													v210 = and_r(v200, v209);
													v211 = any(&v210);
													if v211 {
														v214 = i4f28786ecaac24dd(cx, fp.wrapping_add(33280), v210, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9, v201);
														v215 = v214;
														v216 = and_r(v210, v215);
														v217 = bsl_r(v216, splat(if true { u32::MAX } else { 0 }), v202);
														v218 = orr_r(v203, v216);
														v219 = bic_r(v210, v218);
														v220 = bic_r(v219, v102);
														v221 = any(&v220);
														if v221 {
															v224 = i6b261b13c461f391(cx, fp.wrapping_add(33280), v220, v115, v190, v188, v201);
															(v200, v201, v202, v203) = (v220, v224, v217, v218);
															continue 'l29;
														} else {
															v206 = v217;
															break 'b42;
														}
													} else {
														v206 = v202;
														break 'b42;
													}
												} else {
													v206 = v202;
													break 'b42;
												}
											}
											if v105 {
												v227 = and_r(v206, splat(1));
												v228 = add_r(a9, splat(12u32 as u32));
												v231 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v104, v228), 1);
												v237 = cne_r(v227, and_r(cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v231.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v238 = bic_r(v104, v237);
												v239 = bsl_r(v238, splat(0u32 as u32), splat(1u32 as u32));
												v198 = v239;
												break 'b30;
											} else {
												v198 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v193 = i811dc553794f524c(cx, fp.wrapping_add(33280), v104, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9);
										v194 = v193;
										v195 = bic_r(v104, v194);
										v196 = bsl_r(v195, splat(0u32 as u32), splat(1u32 as u32));
										v198 = v196;
										break 'b30;
									}
								}
								if v105 {
									'b52: {
										v242 = ceq_r(v198, splat(1u32 as u32));
										v245 = and_r(v242, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v246 = and_r(v104, v245);
										v247 = any(&v246);
										if v247 {
											i068a918874e85f03(cx, fp.wrapping_add(33280), v246, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v253 = bsl_r(v104, v198, v103);
									v87 = v253;
									break 'b10;
								} else {
									v87 = v103;
									break 'b10;
								}
							} else {
								v87 = v103;
								break 'b10;
							}
						}
					}
				}
				v132 = add_r(a9, splat(24u32 as u32));
				v135 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v104, v132), 1);
				v136 = ic427810a01b590cc(cx, fp.wrapping_add(33280), v104, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9);
				v137 = lo::<1, 2>(v136);
				v139 = lo::<1, 2>(shr64(v136, (32u64 as u32) % 64));
				v140 = i16dbd64ad819c8ae(cx, fp.wrapping_add(33280), v104, v115, v139, v137);
				(v147, v148, v149) = (v104, v140, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v150 = any(&v147);
						if v150 {
							v156 = cne_r(v148, splat(4294967295u32 as u32));
							v157 = and_r(v147, v156);
							v158 = any(&v157);
							if v158 {
								'b39: {
									v161 = i4f28786ecaac24dd(cx, fp.wrapping_add(33280), v157, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9, v148);
									v162 = v161;
									v163 = and_r(v157, v162);
									v164 = any(&v163);
									if v164 {
										'b45: {
											if ((a11 != 0u64)) {
												ie673b77202252c12(cx, fp.wrapping_add(33280), v163, a7, a8, a11, add_r(a12, v149), splat((1i64 as i32) as u32), v135, v148);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v179 = bsl_r(v163, add_r(v149, splat(1u32 as u32)), v149);
										v170 = v179;
										break 'b39;
									} else {
										v170 = v149;
										break 'b39;
									}
								}
								v171 = bic_r(v157, v102);
								v172 = any(&v171);
								if v172 {
									v181 = i6b261b13c461f391(cx, fp.wrapping_add(33280), v171, v115, v139, v137, v148);
									(v147, v148, v149) = (v171, v181, v170);
									continue 'l19;
								} else {
									v152 = v170;
									break 'b28;
								}
							} else {
								v152 = v149;
								break 'b28;
							}
						} else {
							v152 = v149;
							break 'b28;
						}
					}
					v153 = bsl_r(v104, v152, v103);
					v87 = v153;
					break 'b10;
				}
			} else {
				v87 = v103;
				break 'b10;
			}
		} else {
			v87 = splat(v54 as u32);
			break 'b10;
		}
	}
	return v87;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia58f6fdbf0e24f54(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: i32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v34: R<2>;
	let mut v36: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v24: R<1>;
	let mut v55: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, 0u32, splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(splat(v17 as u32), a3);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = lda_u64(add64(a0, splat64(280u64 as u64)), v29);
					v36 = (4u32.wrapping_mul(v17) as u64);
					v40 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(4608), v29, a1, a2, and_r((lo::<1, 2>(shr64(v34, (v36 as u32) % 64))), splat(15u32 as u32)));
					v41 = i50ed3b6435c93bde(cx, fp.wrapping_add(4608), v29, a0, v17);
					v43 = ne64(v40, v41);
					v44 = and_r(v29, v43);
					v46 = lt64s(v40, v41);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v50 = orr_r(v19, v44);
					v51 = bic_r(v29, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v22, v23) = (v50, v49);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `change_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia649328074b04309(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v3 = k;
		v13 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v20 = if157af20bb01d583(cx, fp.wrapping_add(8704), v3, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia65060547c07fb3b(cx: Cx) {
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
	i416776b8570ce1cb(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6ad7df0900e2033(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v10: i64;
	let mut v12: i64;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	v0 = k;
	v10 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v12 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v15 = i8e872fa712d9ef4e(cx, fp.wrapping_add(10240), v0, a0, v10, v12, a2);
	v16 = i640592dc22b9c892(cx, fp.wrapping_add(27648), v0, a0, v14, v15);
	v17 = fla((fp as u64).wrapping_add(24320), 80);
	i2396c7b44d56350e(cx, fp.wrapping_add(27648), v0, a0, v16);
	v19 = fla((fp as u64).wrapping_add(36352), 80);
	cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(36352), &v0, 80);
	v21 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(27648), v0, v17, v15, splat(2u32 as u32));
	v22 = i640592dc22b9c892(cx, fp.wrapping_add(27648), v0, a0, v14, v15);
	i2396c7b44d56350e(cx, fp.wrapping_add(27648), v0, a0, v22);
	cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(36352), &v0, 80);
	v25 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(27648), v0, v17, v15, splat(3u32 as u32));
	v26 = i9432d77a1a5ee2bb(cx, fp.wrapping_add(10240), v0, a0, v10, v12, v21, v25);
	return v26;
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6c1a89d87b6c6da(cx: Cx) {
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
	ifeb21108445b913b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_passes_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7072e3be5ee9960(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(38912), v5);
	v54 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = iaa5f307f01ec3341(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = id1ba8af78dbc54b1(cx, fp.wrapping_add(38912), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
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
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = fla((fp as u64).wrapping_add(26880), 216);
				ic6a5475b0c9c1c51(cx, fp.wrapping_add(38912), v100, v51, v65, v68, true);
				v106 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v100, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v100, 216);
				v110 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v65.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = if157af20bb01d583(cx, fp.wrapping_add(38912), v100, v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				i1219f4e163914fc0(cx, fp.wrapping_add(38912), v100, v113, v110);
				v116 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v100, 64);
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v123 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v124 = (((v111 as u64)) as *const u32).read_unaligned();
				v125 = if157af20bb01d583(cx, fp.wrapping_add(38912), v100, v51, v124);
				v126 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v100) as u64 * 64)) as *const u32).read_unaligned();
				ifbaf1485b77194a1(cx, fp.wrapping_add(38912), v100, v103, v119, 12u32, v119, v126, v123, v110, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_ixmarks`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if139a24d5fc38005(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v123: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: R<1>;
	let mut v160: R<1>;
	let mut v162: R<2>;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v179: R<1>;
	let mut v181: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v22 = fla((fp as u64).wrapping_add(3584), 480);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v3, 480);
	v24 = fla((fp as u64).wrapping_add(3804), 480);
	v25 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v26 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v25); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
	v27 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v28 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v27); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
	v29 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
	v31 = cge_r(v26, v29);
	v32 = and_r(v3, v31);
	v33 = bic_r(v3, v32);
	v34 = any(&v33);
	if v34 {
		v36 = i0d4daac7b98816d6(cx, fp.wrapping_add(22528), v33, a0, v22, v26);
		v37 = fla((fp as u64).wrapping_add(22784), 480);
		cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(3584), &v33, 480);
		v39 = i0d4daac7b98816d6(cx, fp.wrapping_add(38912), v33, a0, v37, v26);
		v43 = lda_u32_o(add64(a0, cat_w(add_r(v39, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v33);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = and_r(v33, v45);
		v47 = orr_r(v32, v46);
		v48 = bic_r(v33, v47);
		v49 = any(&v48);
		if v49 {
			v52 = lda_u64(a1, v48);
			v57 = lda_u32_o(add64(v52, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v48);
			v58 = lda_u64(a1, v48);
			v59 = add64(a1, splat64(20u64 as u64));
			v60 = lda_u32(v59, v48);
			v65 = lda_u64_o(add64(v58, cat_w(add_r(v60, mul_r(splat(8u32 as u32), v57)), R([vdupq_n_u32(0); 1]))), v48);
			v66 = add_r(v36, splat(32u32 as u32));
			v67 = (!3u32);
			v69 = cat_w(and_r(v66, splat(v67 as u32)), R([vdupq_n_u32(0); 1]));
			v72 = lda_u32_o(add64(a0, cat_w(v66, R([vdupq_n_u32(0); 1]))), v48);
			v76 = lo::<1, 2>(add64(v69, mul64(sx64(v72), splat64((4i64 as i64) as u64))));
			v77 = lo::<1, 2>(v65);
			v78 = fla((fp as u64).wrapping_add(3812), 480);
			v79 = ld_u32(((fp as u64).wrapping_add(3812)) as *const u8, iota(0), 480);
			v86 = lda_u32_o(add64(a0, cat_w(add_r(v76, mul_r(splat(4u32 as u32), and_r(v77, sub_r(v79, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v48);
			v88 = lo::<1, 2>(shr64(v65, (32u64 as u32) % 64));
			v89 = (!1u32);
			v90 = and_r(v88, splat(v89 as u32));
			(v93, v94, v95) = (v48, v28, v9);
			'l5: loop {
				v96 = any(&v93);
				if v96 {
					v98 = cgt_r(v94, v86);
					v102 = and_r(v98, cgt_r(add_r(v94, splat(8u32 as u32)), v28));
					v103 = and_r(v93, v102);
					v104 = any(&v103);
					if v104 {
						'b14: {
							v107 = lda_u64(a1, v103);
							v108 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
							v116 = lda_u32(add64(v107, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v26, v108), v94), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v103);
							v117 = lda_u64(a1, v103);
							v118 = lda_u32(v59, v103);
							v123 = lda_u64(add64(v117, cat_w(add_r(v118, mul_r(splat(8u32 as u32), v116)), R([vdupq_n_u32(0); 1]))), v103);
							v128 = cne_r(and_r((lo::<1, 2>(shr64(v123, (32u64 as u32) % 64))), splat(v89 as u32)), v90);
							v129 = and_r(v103, v128);
							v130 = bic_r(v103, v95);
							v131 = bic_r(v130, v129);
							v132 = bic_r(v131, v47);
							v133 = any(&v132);
							if v133 {
								'b15: {
									v136 = add64(v22, splat64(232u64 as u64));
									v137 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
									v138 = bsl_r(v132, { let w0 = words1(v116); let w1 = words1(v137); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
									v139 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
									v140 = bsl_r(v132, { let w0 = words1(v57); let w1 = words1(v139); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
									v141 = add64(v22, splat64(56u64 as u64));
									v142 = cat_w(v26, R([vdupq_n_u32(0); 1]));
									v144 = add64(v141, mul64(v142, splat64(32u64 as u64)));
									v145 = add64(v22, splat64(16u64 as u64));
									v148 = lda_u32(add64(v145, mul64(v142, splat64(4u64 as u64))), v132);
									v149 = i57968207d2c54acb(cx, fp.wrapping_add(22528), v132, v136, v138, v140, v144, v148);
									v150 = v149;
									v151 = and_r(v132, v150);
									v152 = any(&v151);
									if v152 {
										v160 = add_r(v36, splat(48u32 as u32));
										v162 = cat_w(and_r(v160, splat(v67 as u32)), R([vdupq_n_u32(0); 1]));
										v165 = lda_u32(add64(a0, cat_w(v160, R([vdupq_n_u32(0); 1]))), v151);
										v169 = lo::<1, 2>(add64(v162, mul64(sx64(v165), splat64((4i64 as i64) as u64))));
										v173 = add64(a0, cat_w(add_r(v169, mul_r(splat(4u32 as u32), v28)), R([vdupq_n_u32(0); 1])));
										v174 = lda_u32(v173, v151);
										sta_u32(v173, v151, orr_r(v174, splat(1u32 as u32)));
										break 'b15;
									} else {
										break 'b15;
									}
								}
								v179 = orr_r(v95, v132);
								v155 = v179;
								break 'b14;
							} else {
								v155 = v95;
								break 'b14;
							}
						}
						v156 = bic_r(v103, v155);
						v157 = bic_r(v156, v47);
						v158 = any(&v157);
						if v158 {
							v181 = sub_r(v94, splat(1u32 as u32));
							(v93, v94, v95) = (v157, v181, v155);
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
		return ;
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if17f52695448d926(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v5 = i5cc911fb0fd165f3(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			iee9670ae01b24017(cx, fp.wrapping_add(9728), v0, a0, v5);
			v10 = (fp as u64).wrapping_add(18432);
			core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v12 = i5764769224efacdf(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v15;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1870fda7050dd44(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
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
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1) & 15] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i1054f4bc82c6f17c(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i8f0d94406bac80b9(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 0u32, 1u32, a3);
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = if748fb97547ba4e9(cx, fp.wrapping_add(0), v1, v8, v12, v17, a3);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1b70f508e427cdb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: i64, a3: u32, a4: u32, a5: u32) -> i64 {
	let mut v2: R<1>;
	let mut v35: i64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: i64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v61: i64;
	let mut v64: bool;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: i64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: i64;
	let mut v89: bool;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v109: u32;
	let mut v119: u32;
	let mut v128: u32;
	let mut v129: i64;
	let mut v112: i64;
	let mut v114: i64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v149: u32;
	let mut v160: u64;
	let mut v165: u32;
	let mut v166: i64;
	let mut v152: i64;
	let mut v154: i64;
	let mut v174: u64;
	let mut v176: bool;
	let mut v179: i64;
	let mut v181: i64;
	let mut v184: u64;
	let mut v191: u32;
	let mut v192: i64;
	'b3: {
		v2 = k;
		if ((a5 == 0u32)) {
			v35 = a2;
			break 'b3;
		} else {
			if ((a3 == 6u32)) {
				'b10: {
					v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					if ((a5 == 1u32)) {
						v45 = 320u32;
						break 'b10;
					} else {
						v45 = 324u32;
						break 'b10;
					}
				}
				v48 = (((v38.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
				v49 = (v48 as i64);
				v35 = v49;
				break 'b3;
			} else {
				'b13: {
					if ((a3 <= 1u32)) {
						if ((a5 == 2u32)) {
							v54 = ic18bd323046b85db(cx, fp.wrapping_add(3584), v2, a1, a4);
							v60 = (((a0.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(((v54 & 65535u32)))) as u64))) as u64)) as *const u32).read_unaligned();
							v61 = (v60 as i64);
							v35 = v61;
							break 'b3;
						} else {
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b18: {
					v64 = (a3 == 0u32);
					if v64 {
						if ((a5 == 3u32)) {
							v69 = a1.wrapping_add(8u64);
							v70 = (((v69 as u64)) as *const u64).read_unaligned();
							v71 = a1.wrapping_add(40u64);
							v72 = (((v69 as u64)) as *const u64).read_unaligned();
							v73 = i189b53c6ac9671b6(cx, fp.wrapping_add(2560), v2, v70, v71, v72, a4);
							v74 = (v73 as i64);
							v35 = v74;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				'b23: {
					if v64 {
						if ((a5 == 4u32)) {
							v81 = a1.wrapping_add(8u64);
							v82 = (((v81 as u64)) as *const u64).read_unaligned();
							v83 = a1.wrapping_add(40u64);
							v84 = (((v81 as u64)) as *const u64).read_unaligned();
							v85 = ieaa55d70d0b8a6d6(cx, fp.wrapping_add(2560), v2, v82, v83, v84, a4);
							v86 = (v85 as i64);
							v35 = v86;
							break 'b3;
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				'b31: {
					'b26: {
						v89 = (a3 == 2u32);
						if v89 {
							break 'b26;
						} else {
							if ((a3 == 3u32)) {
								break 'b26;
							} else {
								break 'b31;
							}
						}
					}
					if ((a5 == 1u32)) {
						'b36: {
							v98 = a1.wrapping_add(8u64);
							v99 = (((v98 as u64)) as *const u64).read_unaligned();
							v100 = a1.wrapping_add(40u64);
							v101 = (((v98 as u64)) as *const u64).read_unaligned();
							v102 = i6bfb253857db3dec(cx, fp.wrapping_add(4096), v2, v99, v100, v101, a4);
							if ((v102 == 4294967295u32)) {
								v109 = 4294967295u32;
								break 'b36;
							} else {
								v109 = v102;
								break 'b36;
							}
						}
						if ((v109 == 4294967295u32)) {
							v112 = ((-1i64 as i32) as i64);
							v35 = v112;
							break 'b3;
						} else {
							v114 = (v109 as i64);
							v35 = v114;
							break 'b3;
						}
					} else {
						break 'b31;
					}
				}
				'b39: {
					if v89 {
						if ((a5 == 2u32)) {
							v119 = ic18bd323046b85db(cx, fp.wrapping_add(3584), v2, a1, a4);
							v128 = (((a0.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(111u32.wrapping_add((((v119 & ((!2147483648u32)))).wrapping_shr(16u32 as u32))))) as u64))) as u64)) as *const u32).read_unaligned();
							v129 = (v128 as i64);
							v35 = v129;
							break 'b3;
						} else {
							break 'b39;
						}
					} else {
						break 'b39;
					}
				}
				'b46: {
					if ((a3 == 3u32)) {
						if ((a5 == 3u32)) {
							'b51: {
								v137 = a1.wrapping_add(8u64);
								v138 = (((v137 as u64)) as *const u64).read_unaligned();
								v139 = a1.wrapping_add(40u64);
								v140 = (((v137 as u64)) as *const u64).read_unaligned();
								v141 = i6bfb253857db3dec(cx, fp.wrapping_add(4096), v2, v138, v139, v140, a4);
								if ((v141 == 4294967295u32)) {
									v149 = 4294967295u32;
									break 'b51;
								} else {
									v149 = v141;
									break 'b51;
								}
							}
							if ((v149 == 4294967295u32)) {
								v152 = ((-1i64 as i32) as i64);
								v35 = v152;
								break 'b3;
							} else {
								v154 = ibb1731f6c283b13c(cx, fp.wrapping_add(2560), v2, a1, v149, a4);
								v35 = v154;
								break 'b3;
							}
						} else {
							break 'b46;
						}
					} else {
						break 'b46;
					}
				}
				'b54: {
					if ((a3 == 4u32)) {
						if ((a5 == 2u32)) {
							v160 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v165 = (((v160.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as i64);
							v35 = v166;
							break 'b3;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b61: {
					if ((a3 == 5u32)) {
						if ((a5 == 2u32)) {
							v174 = (fp as u64).wrapping_add(1536);
							(((v174 as u64)) as *mut i64).write_unaligned((0i64 as i64));
							v176 = i9937e6f1a26f3267(cx, fp.wrapping_add(2560), v2, a1, a4, v174);
							if v176 {
								v181 = (((v174 as u64)) as *const i64).read_unaligned();
								v35 = v181;
								break 'b3;
							} else {
								v184 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
								v191 = (((v184.wrapping_add((((((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64)).wrapping_add(4u64)) as u64))) as u64)) as *const u32).read_unaligned();
								v192 = (v191 as i64);
								v35 = v192;
								break 'b3;
							}
						} else {
							break 'b61;
						}
					} else {
						break 'b61;
					}
				}
				v179 = (a4 as i64);
				v35 = v179;
				break 'b3;
			}
		}
	}
	return v35;
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1bc136c9314b470(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v182: R<2>;
	let mut v225: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(84480), v5);
	v58 = (fp as u64).wrapping_add(101376);
	core::ptr::copy((v58 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = if762121b01fc084b(cx, fp.wrapping_add(84480), v5, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = id2ad57e00e046617(cx, fp.wrapping_add(84480), v5, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(16u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				'b12: {
					v107 = fla((fp as u64).wrapping_add(19968), 216);
					v108 = fla((fp as u64).wrapping_add(26880), 216);
					i8ea22954b35a6ebf(cx, fp.wrapping_add(84480), v104, v55, v69, v72, false);
					v110 = fla((fp as u64).wrapping_add(104448), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(104448), &v104, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(104448), &v104, 216);
					v114 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = fla((fp as u64).wrapping_add(33792), 64);
					v116 = v69.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = icf4e1a1928d3c175(cx, fp.wrapping_add(84480), v104, v55, v117);
					v119 = fla((fp as u64).wrapping_add(35840), 64);
					id097e43695e3481e(cx, fp.wrapping_add(84480), v104, v118, v114);
					v121 = fla((fp as u64).wrapping_add(87552), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87552), &v104, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(87552), &v104, 64);
					v125 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v127 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v129 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v130 = (((v116 as u64)) as *const u32).read_unaligned();
					v131 = icf4e1a1928d3c175(cx, fp.wrapping_add(84480), v104, v55, v130);
					v132 = fla((fp as u64).wrapping_add(38144), 104);
					v134 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v135 = icf4e1a1928d3c175(cx, fp.wrapping_add(84480), v104, v55, v134);
					v136 = fla((fp as u64).wrapping_add(84480), 64);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v138 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v140 = lda_u32_o(add64(v138, splat64(4u64 as u64)), v104);
					v141 = fla((fp as u64).wrapping_add(41472), 104);
					i6f989ba3f065bd7d(cx, fp.wrapping_add(84480), v104, splat64(v135 as u64), v107, v140);
					v143 = fla((fp as u64).wrapping_add(110592), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110592), &v104, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(110592), &v104, 104);
					v147 = ld_u64(((fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v151 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v155 = lda_u32_o(add64(v153, splat64(0u64 as u64)), v104);
					v157 = lda_u32_o(add64(v125, splat64(24u64 as u64)), v104);
					v159 = clt_r(v157, v155);
					v160 = bic_r(v104, v159);
					v161 = bsl_r(v160, splat(0u32 as u32), v155);
					v163 = clt_r(v95, v161);
					v164 = and_r(v104, v163);
					v165 = bic_r(v104, v163);
					v166 = any(&v164);
					if v166 {
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v170 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(84504), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(84524), 64);
						v174 = ld_u32(((fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
						v175 = fla((fp as u64).wrapping_add(87040), 4);
						{ let v: R<2> = v170; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v164, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v164, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						{ let v = v172; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						{ let v = v174; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v182 = fla((fp as u64).wrapping_add(45056), 4);
						v225 = (fp as u64).wrapping_add(45056);
						cpyw((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(87040), &v164, 16);
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v185 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v187 = lda_u32_o(add64(v185, splat64(0u64 as u64)), v164);
						v188 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v164) as u64 * 64)) as *const u32).read_unaligned();
						i6579325a48a283f2(cx, fp.wrapping_add(84480), v164, v225, v125, 24u32, v125, v188, v129, v187, v95);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v192 = any(&v165);
				if v192 {
					v194 = fla((fp as u64).wrapping_add(54784), 480);
					if4994b587c2d5de5(cx, fp.wrapping_add(84480), v165, v107, splat64(v131 as u64));
					v196 = fla((fp as u64).wrapping_add(121856), 480);
					cpyb((fp as u64).wrapping_add(54784), (fp as u64).wrapping_add(121856), &v165, 480);
					v198 = fla((fp as u64).wrapping_add(45568), 288);
					i6645e5431b205ef1(cx, fp.wrapping_add(84480), v165, v132, v194, splat64(v131 as u64));
					v200 = fla((fp as u64).wrapping_add(112640), 288);
					cpyb((fp as u64).wrapping_add(45568), (fp as u64).wrapping_add(112640), &v165, 288);
					v202 = fla((fp as u64).wrapping_add(70144), 216);
					i736addff963a34b2(cx, fp.wrapping_add(84480), v165, v107);
					v204 = fla((fp as u64).wrapping_add(100352), 216);
					cpyb((fp as u64).wrapping_add(70144), (fp as u64).wrapping_add(100352), &v165, 216);
					v206 = ld_u32(((fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
					v207 = fla((fp as u64).wrapping_add(77056), 216);
					i736addff963a34b2(cx, fp.wrapping_add(84480), v165, v107);
					cpyb((fp as u64).wrapping_add(77056), (fp as u64).wrapping_add(100352), &v165, 216);
					v211 = ld_u32(((fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v212 = add_r(v206, v211);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v165, 64);
					v214 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v216 = lda_u32_o(add64(v214, splat64(4u64 as u64)), v165);
					v217 = mul_r(v212, v216);
					if8acb6870d3e905b(cx, fp.wrapping_add(84480), v165, v198, v125, 32u32, v147, v149, v151, v217, sub_r(v95, v161));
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

/// `sk_group_emit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if21402c23de574fb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v9: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u64;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v121: u64;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v107: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v139: R<1>;
	let mut v150: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v168: R<1>;
	let mut v159: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v163: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: u32;
	let mut v193: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v331: bool;
	let mut v202: u32;
	let mut v205: bool;
	let mut v336: bool;
	let mut v518: u64;
	let mut v522: u64;
	let mut v520: u64;
	let mut v209: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v231: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v338: R<1>;
	let mut v219: u64;
	let mut v222: u64;
	let mut v224: i64;
	let mut v225: i64;
	let mut v228: u64;
	let mut v347: u64;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v339: u32;
	let mut v526: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v237: u32;
	let mut v241: i64;
	let mut v242: u64;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v531: bool;
	let mut v247: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v259: u32;
	let mut v290: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v533: R<1>;
	let mut v257: u32;
	let mut v261: u32;
	let mut v293: R<1>;
	let mut v325: R<1>;
	let mut v383: u64;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v534: u32;
	let mut v265: u64;
	let mut v273: u32;
	let mut v295: R<1>;
	let mut v296: u32;
	let mut v386: u32;
	let mut v387: u64;
	let mut v390: u32;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v560: R<1>;
	let mut v297: u64;
	let mut v300: u64;
	let mut v302: i64;
	let mut v303: i64;
	let mut v307: R<1>;
	let mut v309: i64;
	let mut v311: R<1>;
	let mut v388: u32;
	let mut v391: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v317: u32;
	let mut v396: u64;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: u64;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v574: i64;
	let mut v575: i64;
	let mut v579: R<1>;
	let mut v570: u64;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v436: R<1>;
	let mut v582: u32;
	let mut v583: u64;
	let mut v586: u32;
	let mut v446: bool;
	let mut v437: R<1>;
	let mut v438: R<2>;
	let mut v584: u32;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v448: R<1>;
	let mut v490: R<1>;
	let mut v590: u64;
	let mut v599: i64;
	let mut v600: i64;
	let mut v603: u64;
	let mut v607: u32;
	let mut v459: R<1>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v613: u32;
	let mut v614: u64;
	let mut v610: u32;
	let mut v611: R<1>;
	let mut v463: R<2>;
	let mut v469: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v500: R<1>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v615: u32;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v471: R<1>;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v619: u64;
	let mut v481: R<1>;
	let mut v472: R<1>;
	let mut v510: u32;
	let mut v485: R<2>;
	'b4: {
		v9 = k;
		v24 = 0u64;
		v25 = 0u32;
		v36 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (v36 as u32);
		v38 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((v38 >= 128u64)) {
			(v41, v42) = (1u32, v38);
			'l3: loop {
				v43 = v41.wrapping_add(1u32);
				v44 = any(&v9);
				if v44 {
					v52 = v42.wrapping_shr(7u64 as u32);
					if v44 {
						if ((v52 >= 128u64)) {
							(v41, v42) = (v43, v52);
							continue 'l3;
						} else {
							v46 = v43;
							break 'b4;
						}
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v47 = 2u32.wrapping_add(v46);
		v48 = (a1 != 0u64);
		if v48 {
			v60 = ceq_r(a3, splat(0u32 as u32));
			v63 = v60;
			break 'b11;
		} else {
			v63 = splat(if v48 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	'b16: {
		v64 = v63;
		v65 = and_r(v9, v64);
		v66 = any(&v65);
		if v66 {
			(((a1.wrapping_add(((a2 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
			v73 = a1.wrapping_add(((a2.wrapping_add(1u32) as u64)));
			(((v73 as u64)) as *mut u8).write_unaligned(((v37 as u8)));
			v76 = a2.wrapping_add(2u32);
			v77 = (((a0 as u64)) as *const u64).read_unaligned();
			v78 = id2d90a55d5f63874(cx, fp.wrapping_add(5120), v65, a1, v76, v77);
			break 'b16;
		} else {
			break 'b16;
		}
	}
	'b20: {
		if v48 {
			(v86, v87) = (v9, a3);
			'l19: loop {
				v88 = any(&v86);
				if v88 {
					v91 = clt_r(v87, splat(256u32 as u32));
					v92 = and_r(v86, v91);
					v93 = any(&v92);
					if v93 {
						v96 = a2.wrapping_add(v47);
						v97 = add_r(splat(v96 as u32), v87);
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 1])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words1(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v93 {
							v107 = add_r(v87, splat(a4 as u32));
							(v86, v87) = (v92, v107);
							continue 'l19;
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
		} else {
			break 'b20;
		}
	}
	v84 = v47.wrapping_add(256u32);
	(v110, v111) = (0u32, splat(v84 as u32));
	'l23: loop {
		'b30: {
			v112 = add_r(splat(v110 as u32), a3);
			v113 = clt_r(v112, splat(256u32 as u32));
			v114 = v113;
			v115 = and_r(v9, v114);
			v116 = bic_r(v9, v114);
			v117 = any(&v115);
			if v117 {
				v121 = a0.wrapping_add(336u64);
				v125 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v121 as u64))) as *const u32, v112.0[r], v115.0[r]) }]);
				v126 = sx64(v125);
				v127 = shl64(v126, ((1i64 as i64) as u32) % 64);
				v130 = eor_r(v127, sar64(v126, ((63i64 as i64) as u32) % 64));
				v133 = v130;
				break 'b30;
			} else {
				v133 = splat64(v24 as u64);
				break 'b30;
			}
		}
		'b34: {
			v134 = bsl_w(v116, splat64(0u64 as u64), v133);
			v135 = fla((fp as u64).wrapping_add(2816), 8);
			if v117 {
				(v147, v148, v149) = (v115, v134, splat(1u32 as u32));
				'l33: loop {
					v150 = any(&v147);
					if v150 {
						v153 = ge64(v148, splat64(128u64 as u64));
						v154 = and_r(v147, v153);
						v155 = any(&v154);
						if v155 {
							v159 = bsl_r(v154, add_r(v149, splat(1u32 as u32)), v149);
							if v155 {
								v163 = bsl_w(v154, shr64(v148, (7u64 as u32) % 64), v148);
								(v147, v148, v149) = (v154, v163, v159);
								continue 'l33;
							} else {
								v139 = v159;
								break 'b34;
							}
						} else {
							v139 = v149;
							break 'b34;
						}
					} else {
						v139 = v149;
						break 'b34;
					}
				}
			} else {
				v139 = splat(v25 as u32);
				break 'b34;
			}
		}
		'b41: {
			v140 = bsl_r(v116, splat(0u32 as u32), v139);
			v141 = fla((fp as u64).wrapping_add(3072), 4);
			i94594d00166cdb52(cx, fp.wrapping_add(5120), v9, v140, a3, a4, a5);
			v143 = fla((fp as u64).wrapping_add(8192), 8);
			cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(8192), &v9, 8);
			if v48 {
				v168 = v113;
				break 'b41;
			} else {
				v168 = splat(if v48 { u32::MAX } else { 0 });
				break 'b41;
			}
		}
		'b46: {
			v169 = v168;
			v170 = and_r(v9, v169);
			v171 = any(&v170);
			if v171 {
				v173 = add_r(splat(a2 as u32), v111);
				v174 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v176 = i760d4031cfbaa257(cx, fp.wrapping_add(5120), v170, a1, add_r(v173, v174), v134);
				break 'b46;
			} else {
				break 'b46;
			}
		}
		'b51: {
			v179 = fla((fp as u64).wrapping_add(2820), 8);
			v180 = ld_u32(((fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v181 = add_r(v111, v180);
			v182 = any(&v9);
			if v182 {
				v184 = v110.wrapping_add(a4);
				if v182 {
					if ((v184 < 256u32)) {
						(v110, v111) = (v184, v181);
						continue 'l23;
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
		'b126: {
			if ((v37 == 0u32)) {
				'b61: {
					v193 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v194 = (v193 as u32);
					v195 = (v194 as u64);
					if ((v195 >= 128u64)) {
						(v200, v201) = (1u32, v195);
						'l60: loop {
							v202 = v200.wrapping_add(1u32);
							if v182 {
								v209 = v201.wrapping_shr(7u64 as u32);
								if v182 {
									if ((v209 >= 128u64)) {
										(v200, v201) = (v202, v209);
										continue 'l60;
									} else {
										v204 = v202;
										break 'b61;
									}
								} else {
									v204 = v202;
									break 'b61;
								}
							} else {
								v204 = v202;
								break 'b61;
							}
						}
					} else {
						v204 = 1u32;
						break 'b61;
					}
				}
				'b75: {
					v205 = (0u32 < v194);
					if v205 {
						(v217, v218) = (0u32, v204);
						'l74: loop {
							'b93: {
								v219 = a0.wrapping_add(1360u64);
								v222 = v219.wrapping_add((((v217 as u64)).wrapping_mul(16u64)));
								v224 = (((v222.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v225 = v224.wrapping_shl((1i64 as i64) as u32);
								v228 = (((v225 ^ v224.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v228 >= 128u64)) {
									(v235, v236) = (1u32, v228);
									'l92: loop {
										v237 = v235.wrapping_add(1u32);
										if v182 {
											v247 = v236.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v247 >= 128u64)) {
													(v235, v236) = (v237, v247);
													continue 'l92;
												} else {
													v239 = v237;
													break 'b93;
												}
											} else {
												v239 = v237;
												break 'b93;
											}
										} else {
											v239 = v237;
											break 'b93;
										}
									}
								} else {
									v239 = 1u32;
									break 'b93;
								}
							}
							'b110: {
								v241 = (((v222.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v242 = (v241 as u64);
								if ((v242 >= 128u64)) {
									(v255, v256) = (1u32, v242);
									'l109: loop {
										v257 = v255.wrapping_add(1u32);
										if v182 {
											v265 = v256.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v265 >= 128u64)) {
													(v255, v256) = (v257, v265);
													continue 'l109;
												} else {
													v259 = v257;
													break 'b110;
												}
											} else {
												v259 = v257;
												break 'b110;
											}
										} else {
											v259 = v257;
											break 'b110;
										}
									}
								} else {
									v259 = 1u32;
									break 'b110;
								}
							}
							v261 = v218.wrapping_add(v239.wrapping_add(v259));
							if v182 {
								v273 = v217.wrapping_add(1u32);
								if v182 {
									if ((v273 < v194)) {
										(v217, v218) = (v273, v261);
										continue 'l74;
									} else {
										v231 = v261;
										break 'b75;
									}
								} else {
									v231 = v261;
									break 'b75;
								}
							} else {
								v231 = v261;
								break 'b75;
							}
						}
					} else {
						v231 = v204;
						break 'b75;
					}
				}
				'b94: {
					if v48 {
						v281 = ceq_r(a3, splat(0u32 as u32));
						v284 = v281;
						break 'b94;
					} else {
						v284 = splat(if v48 { u32::MAX } else { 0 });
						break 'b94;
					}
				}
				'b113: {
					v285 = v284;
					v286 = and_r(v9, v285);
					v287 = any(&v286);
					if v287 {
						v290 = ibadb1400aeb6612e(cx, fp.wrapping_add(5120), v286, a1, add_r(splat(a2 as u32), v181), v195);
						if v287 {
							if v205 {
								(v295, v296) = (v290, 0u32);
								'l137: loop {
									v297 = a0.wrapping_add(1360u64);
									v300 = v297.wrapping_add((((v296 as u64)).wrapping_mul(16u64)));
									v302 = (((v300.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v303 = v302.wrapping_shl((1i64 as i64) as u32);
									v307 = i760d4031cfbaa257(cx, fp.wrapping_add(5120), v286, a1, v295, splat64(((((v303 ^ v302.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64));
									v309 = (((v300.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v311 = i760d4031cfbaa257(cx, fp.wrapping_add(5120), v286, a1, v307, splat64(((v309 as u64)) as u64));
									if v287 {
										v317 = v296.wrapping_add(1u32);
										if v287 {
											if ((v317 < v194)) {
												(v295, v296) = (v311, v317);
												continue 'l137;
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									} else {
										break 'b113;
									}
								}
							} else {
								break 'b113;
							}
						} else {
							break 'b113;
						}
					} else {
						break 'b113;
					}
				}
				v293 = add_r(v181, splat(v231 as u32));
				v325 = v293;
				break 'b126;
			} else {
				if ((v37 == 2u32)) {
					v328 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v329 = (v328 as u32);
					(v333, v334, v335) = (v9, a3, splat(0u32 as u32));
					'l62: loop {
						'b78: {
							v336 = any(&v333);
							if v336 {
								v342 = clt_r(v334, splat(v329 as u32));
								v343 = and_r(v333, v342);
								v344 = any(&v343);
								if v344 {
									v347 = a0.wrapping_add(18768u64);
									v350 = add64(splat64(v347 as u64), mul64(cat_w(v334, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v352 = ld_u64((0u64.wrapping_add((v347 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v343, v334), 16);
									v353 = ne64(v352, splat64((-1i64 as i64) as u64));
									v354 = v353;
									v355 = and_r(v343, v354);
									v357 = ld_u64(base_on(&v355, 0u64.wrapping_add((v347 as u64)).wrapping_add(8u64)), ix_on(v355, v334), 16);
									v360 = and_r(v353, lt64s(splat64((0i64 as i64) as u64), v357));
									v361 = bic_r(v343, v360);
									v364 = bsl_r(v343, add_r(v335, bsl_r(v361, splat(0u32 as u32), splat(1u32 as u32))), v335);
									if v344 {
										v367 = add_r(v334, splat(a4 as u32));
										(v333, v334, v335) = (v343, v367, v364);
										continue 'l62;
									} else {
										v338 = v364;
										break 'b78;
									}
								} else {
									v338 = v335;
									break 'b78;
								}
							} else {
								v338 = v335;
								break 'b78;
							}
						}
						'b95: {
							v339 = i761eaf2154378788(cx, fp.wrapping_add(5120), v9, v338, a3, a4, a5);
							if v48 {
								v370 = ceq_r(a3, splat(0u32 as u32));
								v373 = v370;
								break 'b95;
							} else {
								v373 = splat(if v48 { u32::MAX } else { 0 });
								break 'b95;
							}
						}
						'b114: {
							v374 = v373;
							v375 = and_r(v9, v374);
							v376 = any(&v375);
							if v376 {
								v378 = add_r(splat(a2 as u32), v181);
								v380 = ibadb1400aeb6612e(cx, fp.wrapping_add(5120), v375, a1, v378, ((v339 as u64)));
								break 'b114;
							} else {
								break 'b114;
							}
						}
						'b139: {
							v383 = (v339 as u64);
							if ((v383 >= 128u64)) {
								(v386, v387) = (1u32, v383);
								'l138: loop {
									v388 = v386.wrapping_add(1u32);
									if v182 {
										v396 = v387.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v396 >= 128u64)) {
												(v386, v387) = (v388, v396);
												continue 'l138;
											} else {
												v390 = v388;
												break 'b139;
											}
										} else {
											v390 = v388;
											break 'b139;
										}
									} else {
										v390 = v388;
										break 'b139;
									}
								}
							} else {
								v390 = 1u32;
								break 'b139;
							}
						}
						v391 = add_r(v181, splat(v390 as u32));
						if ((0u32 < v329)) {
							(v404, v405) = (0u32, v391);
							'l157: loop {
								'b170: {
									v406 = add_r(splat(v404 as u32), a3);
									v407 = clt_r(v406, splat(v329 as u32));
									v408 = v407;
									v409 = and_r(v9, v408);
									v410 = a0.wrapping_add(18768u64);
									v413 = add64(splat64(v410 as u64), mul64(cat_w(v406, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v414 = add64(v413, splat64(0u64 as u64));
									v415 = ld_u64(base_on(&v409, 0u64.wrapping_add((v410 as u64)).wrapping_add(0u64)), ix_on(v409, v406), 16);
									v417 = and_r(v407, ne64(v415, splat64((-1i64 as i64) as u64)));
									v418 = v417;
									v419 = and_r(v9, v418);
									v420 = add64(v413, splat64(8u64 as u64));
									v421 = ld_u64(base_on(&v419, 0u64.wrapping_add((v410 as u64)).wrapping_add(8u64)), ix_on(v419, v406), 16);
									v423 = and_r(v417, lt64s(splat64((0i64 as i64) as u64), v421));
									v424 = fla((fp as u64).wrapping_add(3840), 8);
									v425 = v423;
									v426 = and_r(v9, v425);
									v427 = bic_r(v9, v425);
									v428 = any(&v426);
									if v428 {
										v432 = ld_u64((0u64.wrapping_add((v410 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v426, v406), 16);
										v433 = v432;
										(v443, v444, v445) = (v426, v433, splat(1u32 as u32));
										'l169: loop {
											'b183: {
												v446 = any(&v443);
												if v446 {
													v453 = ge64(v444, splat64(128u64 as u64));
													v454 = and_r(v443, v453);
													v455 = any(&v454);
													if v455 {
														v459 = bsl_r(v454, add_r(v445, splat(1u32 as u32)), v445);
														if v455 {
															v463 = bsl_w(v454, shr64(v444, (7u64 as u32) % 64), v444);
															(v443, v444, v445) = (v454, v463, v459);
															continue 'l169;
														} else {
															v448 = v459;
															break 'b183;
														}
													} else {
														v448 = v445;
														break 'b183;
													}
												} else {
													v448 = v445;
													break 'b183;
												}
											}
											v449 = ld_u64((0u64.wrapping_add((v410 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v426, v406), 16);
											v450 = v449;
											(v466, v467, v468) = (v426, v450, splat(1u32 as u32));
											'l192: loop {
												'b205: {
													v469 = any(&v466);
													if v469 {
														v475 = ge64(v467, splat64(128u64 as u64));
														v476 = and_r(v466, v475);
														v477 = any(&v476);
														if v477 {
															v481 = bsl_r(v476, add_r(v468, splat(1u32 as u32)), v468);
															if v477 {
																v485 = bsl_w(v476, shr64(v467, (7u64 as u32) % 64), v467);
																(v466, v467, v468) = (v476, v485, v481);
																continue 'l192;
															} else {
																v471 = v481;
																break 'b205;
															}
														} else {
															v471 = v468;
															break 'b205;
														}
													} else {
														v471 = v468;
														break 'b205;
													}
												}
												v472 = add_r(v448, v471);
												v436 = v472;
												break 'b170;
											}
										}
									} else {
										v436 = splat(v25 as u32);
										break 'b170;
									}
								}
								'b184: {
									v437 = bsl_r(v427, splat(0u32 as u32), v436);
									v438 = fla((fp as u64).wrapping_add(4096), 4);
									i94594d00166cdb52(cx, fp.wrapping_add(5120), v9, v437, a3, a4, a5);
									cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(8192), &v9, 8);
									if v48 {
										v490 = v423;
										break 'b184;
									} else {
										v490 = splat(if v48 { u32::MAX } else { 0 });
										break 'b184;
									}
								}
								'b200: {
									v491 = v490;
									v492 = and_r(v9, v491);
									v493 = any(&v492);
									if v493 {
										v495 = add_r(splat(a2 as u32), v405);
										v496 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
										v497 = add_r(v495, v496);
										v498 = ld_u64((0u64.wrapping_add((v410 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v492, v406), 16);
										v500 = i760d4031cfbaa257(cx, fp.wrapping_add(5120), v492, a1, v497, v498);
										v501 = ld_u64((0u64.wrapping_add((v410 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v492, v406), 16);
										v503 = i760d4031cfbaa257(cx, fp.wrapping_add(5120), v492, a1, v500, v501);
										break 'b200;
									} else {
										break 'b200;
									}
								}
								v506 = fla((fp as u64).wrapping_add(3844), 8);
								v507 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
								v508 = add_r(v405, v507);
								if v182 {
									v510 = v404.wrapping_add(a4);
									if v182 {
										if ((v510 < v329)) {
											(v404, v405) = (v510, v508);
											continue 'l157;
										} else {
											v325 = v508;
											break 'b126;
										}
									} else {
										v325 = v508;
										break 'b126;
									}
								} else {
									v325 = v508;
									break 'b126;
								}
							}
						} else {
							v325 = v391;
							break 'b126;
						}
					}
				} else {
					'b71: {
						v331 = (v37 == 1u32);
						if v331 {
							v518 = a0.wrapping_add(2384u64);
							v522 = v518;
							break 'b71;
						} else {
							v520 = a0.wrapping_add(51536u64);
							v522 = v520;
							break 'b71;
						}
					}
					'b91: {
						if v331 {
							v526 = 4096u32;
							break 'b91;
						} else {
							v526 = 8192u32;
							break 'b91;
						}
					}
					(v528, v529, v530) = (v9, a3, splat(0u32 as u32));
					'l96: loop {
						'b117: {
							v531 = any(&v528);
							if v531 {
								v537 = clt_r(v529, splat(v526 as u32));
								v538 = and_r(v528, v537);
								v539 = any(&v538);
								if v539 {
									v545 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v522 as u64))) as *const u32, v529.0[r], v538.0[r]) }]);
									v547 = cne_r(v545, splat(0u32 as u32));
									v548 = bic_r(v538, v547);
									v551 = bsl_r(v538, add_r(v530, bsl_r(v548, splat(0u32 as u32), splat(1u32 as u32))), v530);
									if v539 {
										v554 = add_r(v529, splat(a4 as u32));
										(v528, v529, v530) = (v538, v554, v551);
										continue 'l96;
									} else {
										v533 = v551;
										break 'b117;
									}
								} else {
									v533 = v530;
									break 'b117;
								}
							} else {
								v533 = v530;
								break 'b117;
							}
						}
						'b140: {
							v534 = i761eaf2154378788(cx, fp.wrapping_add(5120), v9, v533, a3, a4, a5);
							if v48 {
								v557 = ceq_r(a3, splat(0u32 as u32));
								v560 = v557;
								break 'b140;
							} else {
								v560 = splat(if v48 { u32::MAX } else { 0 });
								break 'b140;
							}
						}
						'b160: {
							v561 = v560;
							v562 = and_r(v9, v561);
							v563 = any(&v562);
							if v563 {
								v565 = add_r(splat(a2 as u32), v181);
								v567 = ibadb1400aeb6612e(cx, fp.wrapping_add(5120), v562, a1, v565, ((v534 as u64)));
								if v331 {
									v574 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v575 = v574.wrapping_shl((1i64 as i64) as u32);
									v579 = ibadb1400aeb6612e(cx, fp.wrapping_add(5120), v562, a1, v567, ((((v575 ^ v574.wrapping_shr((63i64 as i64) as u32))) as u64)));
									break 'b160;
								} else {
									break 'b160;
								}
							} else {
								break 'b160;
							}
						}
						'b172: {
							v570 = (v534 as u64);
							if ((v570 >= 128u64)) {
								(v582, v583) = (1u32, v570);
								'l171: loop {
									v584 = v582.wrapping_add(1u32);
									if v182 {
										v590 = v583.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v590 >= 128u64)) {
												(v582, v583) = (v584, v590);
												continue 'l171;
											} else {
												v586 = v584;
												break 'b172;
											}
										} else {
											v586 = v584;
											break 'b172;
										}
									} else {
										v586 = v584;
										break 'b172;
									}
								}
							} else {
								v586 = 1u32;
								break 'b172;
							}
						}
						'b189: {
							if v331 {
								v599 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v600 = v599.wrapping_shl((1i64 as i64) as u32);
								v603 = (((v600 ^ v599.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v603 >= 128u64)) {
									(v613, v614) = (1u32, v603);
									'l197: loop {
										v615 = v613.wrapping_add(1u32);
										if v182 {
											v619 = v614.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v619 >= 128u64)) {
													(v613, v614) = (v615, v619);
													continue 'l197;
												} else {
													v607 = v615;
													break 'b189;
												}
											} else {
												v607 = v615;
												break 'b189;
											}
										} else {
											v607 = v615;
											break 'b189;
										}
									}
								} else {
									v607 = 1u32;
									break 'b189;
								}
							} else {
								v607 = 0u32;
								break 'b189;
							}
						}
						v610 = (words1(add_r(v181, splat(v586.wrapping_add(v607) as u32)))[first(&v9) & 15] as u32);
						v611 = ia00e233d35535f17(cx, fp.wrapping_add(5120), v9, v522, v526, a1, a2, v610, a3, a4, a5);
						v325 = v611;
						break 'b126;
					}
				}
			}
		}
		return v325;
	}
}

/// `order_rank_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if215c3aa30b4d71f(cx: Cx) {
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
	ib33f3b76f51f0838(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if23a1387c1fffb55(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 376);
			v19 = fla((fp as u64).wrapping_add(40192), 376);
			v20 = (fp as u64).wrapping_add(52224);
			i81813b3c17175077(cx, fp.wrapping_add(76800), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(94720);
			cpy(at((fp as u64).wrapping_add(40192), iota(0), 376), [(v22 as u64); 16], &v1, 376);
			v25 = fla((fp as u64).wrapping_add(40496), 376);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(40472), 376);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(40456), 376);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(40464), 376);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(40464)).wrapping_add(j as u64 * 376)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(64512), 4);
			v35 = fla((fp as u64).wrapping_add(20224), 4);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(40192), &v1, 376);
			v38 = ic28d88d251fa432d(cx, fp.wrapping_add(33280), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = i3ca7b91c874004f0(cx, fp.wrapping_add(33280), v49, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v54 = eq64(v53, a3);
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = i3ca7b91c874004f0(cx, fp.wrapping_add(33280), v56, a0, splat(v14 as u32), v43, splat(3u32 as u32));
								v62 = bsl_r(v56, eq64(v60, a4), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = ic28d88d251fa432d(cx, fp.wrapping_add(33280), v49, v18);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `wv_run_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if23d345f6f9c3682(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: bool;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v45: R<1>;
	let mut v36: R<2>;
	let mut v95: u64;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v68: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v69: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v14 = a0.wrapping_add(208u64);
		v15 = (fp as u64).wrapping_add(11776);
		core::ptr::copy((v14 as u64) as *const u8, (v15 as u64) as *mut u8, 56);
		v17 = (fp as u64).wrapping_add(11828);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = (v18 == 2u32);
		if v19 {
			v21 = (fp as u64).wrapping_add(11820);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			v23 = (v22 == 1u32);
			v26 = v23;
			break 'b3;
		} else {
			v26 = v19;
			break 'b3;
		}
	}
	'b6: {
		if v26 {
			v28 = (fp as u64).wrapping_add(11816);
			v29 = (((v28 as u64)) as *const u32).read_unaligned();
			v30 = (v29 != 0u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v26;
			break 'b6;
		}
	}
	'b9: {
		if v33 {
			v45 = splat(0u32 as u32);
			break 'b9;
		} else {
			v36 = fla((fp as u64).wrapping_add(9728), 4);
			v95 = (fp as u64).wrapping_add(9728);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v38 = i3dcc9dbc74bc6ab6(cx, fp.wrapping_add(11776), v0, splat64(a0 as u64), a1, a2, v95);
			v40 = ceq_r(v38, splat(4294967295u32 as u32));
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v41);
			v43 = any(&v42);
			if v43 {
				v47 = (fp as u64).wrapping_add(17408);
				core::ptr::copy((v14 as u64) as *const u8, (v47 as u64) as *mut u8, 56);
				v49 = (((v47 as u64)) as *const u64).read_unaligned();
				v50 = (fp as u64).wrapping_add(17440);
				v51 = (((v50 as u64)) as *const u32).read_unaligned();
				v52 = add_r(splat(v51 as u32), a2);
				v56 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v49 as u64))) as *const u32, v52.0[r], v42.0[r]) }]);
				v57 = i67af165203c5a94a(cx, fp.wrapping_add(19968), v42, a0, v56);
				v60 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v42, v38), 1);
				(v63, v64, v65) = (v42, v60, splat(0u32 as u32));
				'l12: loop {
					'b17: {
						v66 = any(&v63);
						if v66 {
							v72 = cne_r(v64, splat(0u32 as u32));
							v73 = and_r(v63, v72);
							v74 = any(&v73);
							if v74 {
								v77 = sub_r(v64, splat(1u32 as u32));
								v78 = i5911fa784310193a(cx, fp.wrapping_add(11776), v73, splat64(a0 as u64), a1, v57, v77);
								v79 = v78;
								v80 = and_r(v73, v79);
								v82 = bsl_r(v80, add_r(v65, splat(1u32 as u32)), v65);
								v83 = bic_r(v73, v41);
								v84 = any(&v83);
								if v84 {
									v87 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v89 = add_r(v87, mul_r(splat(4u32 as u32), v77));
									v92 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v83, v89), 1);
									(v63, v64, v65) = (v83, v92, v82);
									continue 'l12;
								} else {
									v68 = v82;
									break 'b17;
								}
							} else {
								v68 = v65;
								break 'b17;
							}
						} else {
							v68 = v65;
							break 'b17;
						}
					}
					v69 = bsl_r(v42, v68, splat(0u32 as u32));
					v45 = v69;
					break 'b9;
				}
			} else {
				v45 = splat(0u32 as u32);
				break 'b9;
			}
		}
	}
	return v45;
}

/// `ch_reads_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if24a622e0ef0d173(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	'b5: {
		v2 = k;
		v5 = (l64(a0)[first(&v2) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v2, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u32(add64(a0, splat64(424u64 as u64)), v2);
			v14 = eq64(a1, cat_w(v12, R([vdupq_n_u32(0); 1])));
			v15 = v14;
			v16 = bic_r(v2, v15);
			v17 = any(&v16);
			if v17 {
				v24 = lda_u32(add64(a0, splat64(428u64 as u64)), v16);
				v27 = bsl_r(v16, eq64(a1, cat_w(v24, R([vdupq_n_u32(0); 1]))), v14);
				v21 = v27;
				break 'b5;
			} else {
				v21 = v14;
				break 'b5;
			}
		} else {
			v19 = i3e2acf600683c08c(cx, fp.wrapping_add(0), v2, v5, a1);
			v21 = v19;
			break 'b5;
		}
	}
	return v21;
}


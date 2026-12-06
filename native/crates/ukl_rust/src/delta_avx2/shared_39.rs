//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_encruns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e2a9a92534e2f95(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v189: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v89: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v171: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v186: R<1>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v20 = add64(a0, splat64(336u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = cgt_r(v21, splat(1u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v23);
		v26 = lda_u32(v20, v24);
		v27 = bsl_r(v25, splat(1u32 as u32), v26);
		v28 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v29 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v30 = fla((fp as u64).wrapping_add(12544), 4);
		v189 = (fp as u64).wrapping_add(12544);
		v31 = add64(a0, splat64(248u64 as u64));
		v32 = add64(a0, splat64(316u64 as u64));
		v33 = lda_u32(v32, v1);
		v34 = add_r(v33, v28);
		v35 = fla((fp as u64).wrapping_add(13568), 4);
		v36 = (l64(v31)[first(&v1) & 7] as u64);
		v38 = eq64(v31, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			ibb8238bd4c797cc5(cx, fp.wrapping_add(17408), v1, v31, v34, splat(0u32 as u32), splat(0u32 as u32));
			v43 = fla((fp as u64).wrapping_add(22528), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		} else {
			i910110ed1ddd14db(cx, fp.wrapping_add(17408), v1, v36, v34, 0u32, 0u32);
			v47 = fla((fp as u64).wrapping_add(22528), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		}
	}
	'b6: {
		cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(13568), &v1, 32);
		v52 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
		v53 = mul_r(splat(4u32 as u32), v28);
		v54 = add64(a0, splat64(312u64 as u64));
		v55 = lda_u32(v54, v1);
		v58 = add_r(v52, mul_r(v53, add_r(v55, splat(1u32 as u32))));
		v60 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
		v61 = mul_r(splat(8u32 as u32), v28);
		v62 = lda_u32(v54, v1);
		v64 = add_r(v60, mul_r(v61, v62));
		v66 = ceq_r(v29, splat(0u32 as u32));
		v67 = and_r(v1, v66);
		v68 = any(&v67);
		if v68 {
			v70 = lda_u64(v31, v67);
			v71 = lda_u64(v31, v67);
			v72 = lda_u32(v32, v67);
			v73 = add_r(v72, v28);
			v74 = fla((fp as u64).wrapping_add(17408), 104);
			cpy(at((fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v67, 104);
			v76 = fla((fp as u64).wrapping_add(17448), 104);
			v77 = ld_u32(((fp as u64).wrapping_add(17448)) as *const u8, iota(0), 104);
			v78 = fla((fp as u64).wrapping_add(17504), 104);
			v79 = ld_u32(((fp as u64).wrapping_add(17504)) as *const u8, iota(0), 104);
			v89 = lda_u32_o(add64(v71, cat_w(add_r(add_r(v77, mul_r(add_r(mul_r(add_r(mul_r(v73, v79), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v67);
			v93 = add64(v70, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v89)), R([vdupq_n_u32(0); 1])));
			v94 = lda_u32(v54, v67);
			sta_u32_o(v93, v67, v94);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v98 = mul_r(v29, splat(128u32 as u32));
	v99 = lda_u32(v54, v1);
	v100 = add_r(v98, splat(128u32 as u32));
	v102 = clt_r(v99, v100);
	v103 = bic_r(v1, v102);
	v104 = bsl_r(v103, v100, v99);
	v106 = cge_r(v98, v104);
	v107 = and_r(v1, v106);
	v108 = bic_r(v1, v107);
	v109 = any(&v108);
	if v109 {
		'b11: {
			v111 = lda_u64(v31, v108);
			v112 = lda_u32(v32, v108);
			v113 = add_r(v112, v28);
			v114 = fla((fp as u64).wrapping_add(17408), 104);
			cpy(at((fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v108, 104);
			v116 = fla((fp as u64).wrapping_add(17444), 104);
			v117 = ld_u32(((fp as u64).wrapping_add(17444)) as *const u8, iota(0), 104);
			v118 = fla((fp as u64).wrapping_add(17496), 104);
			v119 = ld_u32(((fp as u64).wrapping_add(17496)) as *const u8, iota(0), 104);
			v129 = lda_u32_o(add64(v111, cat_w(add_r(add_r(v117, mul_r(add_r(mul_r(add_r(mul_r(v113, v119), v29), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
			v131 = cgt_r(v98, splat(0u32 as u32));
			v132 = and_r(v108, v131);
			v133 = bic_r(v108, v131);
			v134 = any(&v132);
			if v134 {
				v138 = i8887a8f6324a5a68(cx, fp.wrapping_add(17408), v132, a0, v189, sub_r(v98, splat(1u32 as u32)));
				v141 = v138;
				break 'b11;
			} else {
				v141 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v142 = bsl_w(v133, splat64((0i64 as i64) as u64), v141);
		(v144, v145, v146, v147) = (v108, v98, v142, v129);
		'l12: loop {
			v148 = any(&v144);
			if v148 {
				v151 = clt_r(v145, v104);
				v152 = and_r(v144, v151);
				v153 = any(&v152);
				if v153 {
					'b19: {
						v156 = i8887a8f6324a5a68(cx, fp.wrapping_add(17408), v152, a0, v189, v145);
						v157 = ceq_r(v145, splat(0u32 as u32));
						v160 = orr_r(v157, ne64(v156, v146));
						v161 = and_r(v152, v160);
						v162 = any(&v161);
						if v162 {
							v165 = lda_u64(v31, v161);
							sta_u32(add64(v165, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 1]))), v161, v145);
							v171 = lda_u64(v31, v161);
							sta_u64(add64(v171, cat_w(add_r(v64, mul_r(splat(8u32 as u32), v147)), R([vdupq_n_u32(0); 1]))), v161, v156);
							v178 = bsl_r(v161, add_r(v147, splat(1u32 as u32)), v147);
							v181 = v178;
							break 'b19;
						} else {
							v181 = v147;
							break 'b19;
						}
					}
					v182 = bsl_w(v152, v156, v146);
					v183 = bic_r(v152, v107);
					v184 = any(&v183);
					if v184 {
						v186 = add_r(v145, splat(1u32 as u32));
						(v144, v145, v146, v147) = (v183, v186, v182, v181);
						continue 'l12;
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

/// `clif_t_hop`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e42c064712dd78e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v7 = add_r(splat(a3 as u32), a4);
	v8 = a3.wrapping_add(1u32);
	v10 = clt_r(v7, splat(v8 as u32));
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, splat(v8 as u32));
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, splat(v8 as u32));
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, splat(v8 as u32));
}

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e5ad417f4e5a3a3(cx: Cx) {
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
	i7350590eae2ebb8d(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9e92dc239079c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (fp as u64).wrapping_add(10752);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (fp as u64).wrapping_add(10792);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (fp as u64).wrapping_add(10796);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = i6a3bd9a662e3e6b9(cx, fp.wrapping_add(10752), v40, v17, a1, a2, a3);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ec3434578127ebd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64) -> u64 {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v67: u64;
	let mut v69: u64;
	'b3: {
		v3 = k;
		v18 = (a3 as u32);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = 0u64;
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = (v18 & v44);
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = v55.wrapping_add(v45.wrapping_shl(2u32 as u32));
			v60 = (((a0.wrapping_add(((v57 as u64))) as u64)) as *const u32).read_unaligned();
			v64 = (((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v65 = v64.wrapping_sub(v60);
			v67 = ((v60 as u64)).wrapping_shl(32u64 as u32);
			v69 = (v67 | ((v65 as u64)));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ef52c4c4498efe4(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v81: bool;
	let mut v78: u32;
	let mut v79: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(21504), v10);
	v52 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(21504), v10, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(21504), v10, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v74 = (v73 != 0u32);
			if v74 {
				v81 = v74;
				break 'b5;
			} else {
				v78 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 0u32);
				v81 = v79;
				break 'b5;
			}
		}
		if v81 {
			return ;
		} else {
			v85 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v86 = add_r(splat(v85 as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v10, v93);
			v95 = bic_r(v10, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v100 = i66e97e4abdc83e73(cx, fp.wrapping_add(21504), v95, v49, v99);
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = i66e97e4abdc83e73(cx, fp.wrapping_add(21504), v95, v49, v102);
				v105 = (((v100.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v106 = v103.wrapping_add(320u64);
				(((v106 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v105)));
				(((v103.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v105);
				v112 = v100.wrapping_add(336u64);
				v114 = mul64(cat_w(v86, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
				v116 = ld_u64((0u64.wrapping_add((v112 as u64))) as *const u8, ix_on(v95, v86), 8);
				v117 = v103.wrapping_add(336u64);
				v118 = add64(splat64(v117 as u64), v114);
				{ let i = words1(v86); stj_u64(v95, mul64(mul64(v116, v116), v116), |j| ((0u64.wrapping_add((v117 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f194811dedf43b7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `intern_made_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f69dc607473af67(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u32;
	let mut v73: bool;
	let mut v80: bool;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v104: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v111: u64;
	let mut v113: u64;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v143: R<2>;
	v9 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(23040), v9);
	v51 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i1589d6829c219f01(cx, fp.wrapping_add(23040), v9, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i31c96e1c255d59d3(cx, fp.wrapping_add(23040), v9, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v72 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v73 = (v72 != 0u32);
			if v73 {
				v80 = v73;
				break 'b5;
			} else {
				v77 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 0u32);
				v80 = v78;
				break 'b5;
			}
		}
		if v80 {
			return ;
		} else {
			v85 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v90 = (((v69.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v85, splat(v90 as u32));
			v93 = and_r(v9, v92);
			v94 = bic_r(v9, v93);
			v95 = any(&v94);
			if v95 {
				v98 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v99 = i66e97e4abdc83e73(cx, fp.wrapping_add(23040), v94, v48, v98);
				v100 = (fp as u64).wrapping_add(20224);
				v102 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v103 = i66e97e4abdc83e73(cx, fp.wrapping_add(23040), v94, v48, v102);
				v104 = (fp as u64).wrapping_add(23296);
				core::ptr::write_bytes((v104 as u64) as *mut u8, 0, 16);
				(((v104 as u64)) as *mut u64).write_unaligned(v103);
				v107 = (fp as u64).wrapping_add(23304);
				v109 = (((v103.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v107 as u64)) as *mut u32).write_unaligned(v109);
				v111 = (fp as u64).wrapping_add(24064);
				core::ptr::copy((v104 as u64) as *const u8, (v111 as u64) as *mut u8, 16);
				v113 = (fp as u64).wrapping_add(20736);
				core::ptr::copy((v111 as u64) as *const u8, (v113 as u64) as *mut u8, 16);
				core::ptr::copy((v113 as u64) as *const u8, (v100 as u64) as *mut u8, 16);
				v117 = (((v99.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v118 = add_r(splat(v117 as u32), v85);
				v120 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v121 = i66e97e4abdc83e73(cx, fp.wrapping_add(23040), v94, v48, v120);
				v122 = fla((fp as u64).wrapping_add(21504), 24);
				v123 = i7887c4f25513ad3d(cx, fp.wrapping_add(23040), v94, v99, v121, v118, v122);
				v125 = ceq_r(v123, R([vdupq_n_u32(0); 1]));
				v126 = and_r(v94, v125);
				v127 = orr_r(v93, v126);
				v128 = bic_r(v94, v127);
				v129 = any(&v128);
				if v129 {
					v132 = if8040438743ae2dc(cx, fp.wrapping_add(23040), v128, v122);
					v133 = i78cb60998c25e6ae(cx, fp.wrapping_add(23040), v128, splat64(v100 as u64), v122, v132);
					v135 = cne_r(v133, splat(4294967295u32 as u32));
					v136 = and_r(v128, v135);
					v137 = any(&v136);
					if v137 {
						v141 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v118));
						v143 = add64(splat64(v99 as u64), cat_w(v141, R([vdupq_n_u32(0); 1])));
						stg_u64_o((0u64.wrapping_add((v99 as u64))) as *mut u8, v141, 1, v136, cat_w(v133, R([vdupq_n_u32(0); 1])));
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
	}
}

/// `consolidate_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fa072494220fbcd(cx: Cx) {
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
	icbe6d491b81ee407(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fb4b1c9286cea8d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = id8df326d953993b2(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i578e00b0ed851b1c(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_stats_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fcc80ac3b9a9047(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v118: R<1>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(55808), v6);
	v55 = (fp as u64).wrapping_add(72704);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i1589d6829c219f01(cx, fp.wrapping_add(55808), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i31c96e1c255d59d3(cx, fp.wrapping_add(55808), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = fla((fp as u64).wrapping_add(27904), 216);
			id4b305565a7af89f(cx, fp.wrapping_add(55808), v6, v52, v66, v69, true);
			v124 = fla((fp as u64).wrapping_add(75776), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(75776), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v128 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i66e97e4abdc83e73(cx, fp.wrapping_add(55808), v6, v52, v131);
			v133 = fla((fp as u64).wrapping_add(36864), 64);
			ifc7f160d516d602e(cx, fp.wrapping_add(55808), v6, v132, v128);
			v135 = fla((fp as u64).wrapping_add(58880), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(58880), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = i66e97e4abdc83e73(cx, fp.wrapping_add(55808), v6, v52, v138);
			v140 = fla((fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i66e97e4abdc83e73(cx, fp.wrapping_add(55808), v6, v52, v142);
			v144 = fla((fp as u64).wrapping_add(55808), 64);
			cpyb((fp as u64).wrapping_add(55808), (fp as u64).wrapping_add(34816), &v6, 64);
			v146 = ld_u64(((fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v148 = lda_u32_o(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((fp as u64).wrapping_add(42496), 104);
			i609097d932781f3a(cx, fp.wrapping_add(55808), v6, splat64(v143 as u64), v121, v148);
			v151 = fla((fp as u64).wrapping_add(81920), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(81920), &v6, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v6, 104);
			v154 = fla((fp as u64).wrapping_add(45824), 288);
			icc6ed4de7b29b4df(cx, fp.wrapping_add(55808), v6, v121, splat64(v139 as u64));
			v156 = fla((fp as u64).wrapping_add(80896), 288);
			cpyb((fp as u64).wrapping_add(45824), (fp as u64).wrapping_add(80896), &v6, 288);
			i53c7b69c067d71ee(cx, fp.wrapping_add(55808), v6, splat64(v139 as u64), v140, v154, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fed760ccd6e7ad1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8019cd54c83a42ca(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = id8df326d953993b2(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802b09bbd2bc9ded(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = if9e48d189e19fa0e(cx, fp.wrapping_add(2560), v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i37499def57940efe(cx, fp.wrapping_add(2560), v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = if9e48d189e19fa0e(cx, fp.wrapping_add(2560), v5, a0, 0u32);
			v18 = i37499def57940efe(cx, fp.wrapping_add(2560), v5, v17, a1);
			v20 = ib29da1b9ed10561c(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = ib29da1b9ed10561c(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `ch_negates_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802d95419415ae6a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v49: bool;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v64: R<1>;
	let mut v86: u32;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v79: bool;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v69: R<1>;
	let mut v98: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v22 = a0.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49) = (v39, v8, 0u32, v18);
			'l3: loop {
				'b12: {
					'b9: {
						v53 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v57 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v57.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v57 & 255u32)) == 255u32)) {
								'b13: {
									if ((v53 == v32)) {
										break 'b13;
									} else {
										v79 = i8cad702fbca140eb(cx, fp.wrapping_add(3584), v3, a0, a1, a2, v53, v32);
										if v79 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v69 = orr_r(v47, v3);
								(v92, v93, v94) = (v69, v46, true);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v86 = (((a0.wrapping_add(((v46.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v90 = v46.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v86))));
					(v92, v93, v94) = (v47, v90, v49);
					break 'b12;
				}
				v95 = bic_r(v3, v92);
				v96 = any(&v95);
				if v96 {
					v98 = v48.wrapping_add(1u32);
					if v96 {
						if ((v98 < v43)) {
							(v46, v47, v48, v49) = (v93, v92, v98, v94);
							continue 'l3;
						} else {
							(v62, v63) = (v92, v94);
							break 'b4;
						}
					} else {
						(v62, v63) = (v92, v94);
						break 'b4;
					}
				} else {
					(v62, v63) = (v92, v94);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v8, v18);
			break 'b4;
		}
	}
	v64 = bic_r(v3, v62);
	return (if any(&v64) { false } else { v63 });
}

/// `po_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80645818d4686a4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v47: u32;
	let mut v45: u32;
	let mut v53: u32;
	let mut v51: u32;
	let mut v59: u32;
	let mut v57: u32;
	let mut v65: u32;
	let mut v63: u32;
	let mut v71: u32;
	let mut v69: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v83: u32;
	let mut v81: u32;
	let mut v89: u32;
	let mut v87: u32;
	let mut v95: u32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	'b3: {
		v0 = k;
		v23 = (((a1 as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v40 = (fp as u64).wrapping_add(8448);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 176);
		if ((v23 == 18446744073709551615u64)) {
			v47 = 4294967295u32;
			break 'b3;
		} else {
			v45 = (v23 as u32);
			v47 = v45;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 18446744073709551615u64)) {
			v53 = 4294967295u32;
			break 'b6;
		} else {
			v51 = (v25 as u32);
			v53 = v51;
			break 'b6;
		}
	}
	'b9: {
		if ((v27 == 18446744073709551615u64)) {
			v59 = 4294967295u32;
			break 'b9;
		} else {
			v57 = (v27 as u32);
			v59 = v57;
			break 'b9;
		}
	}
	'b12: {
		if ((v29 == 18446744073709551615u64)) {
			v65 = 4294967295u32;
			break 'b12;
		} else {
			v63 = (v29 as u32);
			v65 = v63;
			break 'b12;
		}
	}
	'b15: {
		if ((v31 == 18446744073709551615u64)) {
			v71 = 4294967295u32;
			break 'b15;
		} else {
			v69 = (v31 as u32);
			v71 = v69;
			break 'b15;
		}
	}
	'b18: {
		if ((v33 == 18446744073709551615u64)) {
			v77 = 4294967295u32;
			break 'b18;
		} else {
			v75 = (v33 as u32);
			v77 = v75;
			break 'b18;
		}
	}
	'b21: {
		if ((v35 == 18446744073709551615u64)) {
			v83 = 4294967295u32;
			break 'b21;
		} else {
			v81 = (v35 as u32);
			v83 = v81;
			break 'b21;
		}
	}
	'b24: {
		if ((v37 == 18446744073709551615u64)) {
			v89 = 4294967295u32;
			break 'b24;
		} else {
			v87 = (v37 as u32);
			v89 = v87;
			break 'b24;
		}
	}
	'b27: {
		if ((v39 == 18446744073709551615u64)) {
			v95 = 4294967295u32;
			break 'b27;
		} else {
			v93 = (v39 as u32);
			v95 = v93;
			break 'b27;
		}
	}
	v96 = (fp as u64).wrapping_add(15360);
	v97 = v96.wrapping_add(0u64);
	v98 = v40.wrapping_add(0u64);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	(((v96.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v47);
	(((v96.wrapping_add(180u64) as u64)) as *mut u32).write_unaligned(v53);
	(((v96.wrapping_add(184u64) as u64)) as *mut u32).write_unaligned(v59);
	(((v96.wrapping_add(188u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v96.wrapping_add(192u64) as u64)) as *mut u32).write_unaligned(v71);
	(((v96.wrapping_add(196u64) as u64)) as *mut u32).write_unaligned(v77);
	(((v96.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v83);
	(((v96.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v89);
	(((v96.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v95);
	return ;
}

/// `drop_parts_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i808401f102f190c3(cx: Cx) {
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
	ieb747e3b6c1941d1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80cdbf3d231725a1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = id8c1ae45ceea0652(cx, fp.wrapping_add(8192), v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = id802ef39316727ca(cx, fp.wrapping_add(17920), v23, a0, v19, v20);
			v27 = fla((fp as u64).wrapping_add(14592), 80);
			id0c556777846919c(cx, fp.wrapping_add(17920), v23, a0, v26);
			v29 = fla((fp as u64).wrapping_add(26624), 80);
			cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v23, 80);
			v31 = i8c31abe23b302fd0(cx, fp.wrapping_add(17920), v23, v27, v20, a4);
			v32 = bsl_w(v23, v31, splat64((0i64 as i64) as u64));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v35;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d60ece612cdf63(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = a4.wrapping_mul(v16);
		v18 = i9414fed5bfea8d98(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
		v19 = v17.wrapping_add(v18);
		if ((a3 == 0u32)) {
			v32 = v19;
			break 'b3;
		} else {
			'b6: {
				v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v29 = v27.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v29 < 1024u32)) {
					v36 = v29;
					break 'b6;
				} else {
					v36 = 1024u32;
					break 'b6;
				}
			}
			v37 = i9414fed5bfea8d98(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
			v39 = v19.wrapping_add(v36.wrapping_mul(v37));
			v32 = v39;
			break 'b3;
		}
	}
	return v32;
}


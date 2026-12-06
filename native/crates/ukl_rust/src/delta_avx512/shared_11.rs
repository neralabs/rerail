//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e64c4f6c2de29ce(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f3199c4022a2945(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = i8cbe686790887801(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `ch_measure`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f4ad5fda4e77b9b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v16: i64;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v161: i64;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v158: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	v4 = k;
	v16 = 0i64;
	v26 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v30 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v32 = add64(splat64(a1 as u64), cat_w(v30, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v30); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v34 = add_r(v30, splat(4u32 as u32));
	v36 = add64(splat64(a1 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v34); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v38 = add_r(v30, splat(8u32 as u32));
	v40 = add64(splat64(a1 as u64), cat_w(v38, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v38); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v42 = add_r(v30, splat(12u32 as u32));
	v44 = add64(splat64(a1 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v42); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v46 = id854f76fb35a83f1(cx, fp.wrapping_add(11776), v4, a0, a2);
	v48 = ceq_r(v46, splat(4294967295u32 as u32));
	v49 = and_r(v4, v48);
	v50 = bic_r(v4, v49);
	v51 = any(&v50);
	if v51 {
		v53 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(21504), v50, splat64(a0 as u64), splat(v26 as u32), a2);
		v54 = fla((fp as u64).wrapping_add(18176), 80);
		i13449615d9048c8f(cx, fp.wrapping_add(21504), v50, splat64(a0 as u64), v53);
		v56 = fla((fp as u64).wrapping_add(30208), 80);
		cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(30208), &v50, 80);
		v58 = i2d34457fe18b1ecb(cx, fp.wrapping_add(21504), v50, v54, a2, splat(0u32 as u32));
		v59 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(21504), v50, splat64(a0 as u64), splat(v26 as u32), a2);
		i13449615d9048c8f(cx, fp.wrapping_add(21504), v50, splat64(a0 as u64), v59);
		cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(30208), &v50, 80);
		v62 = i2d34457fe18b1ecb(cx, fp.wrapping_add(21504), v50, v54, a2, splat(1u32 as u32));
		v63 = i22e34c28f839eba7(cx, fp.wrapping_add(11776), v50, a0, a1, v58, v62);
		v64 = i204152ce309d6229(cx, fp.wrapping_add(11776), v50, a0, v58, v62, true, (0i64 as i64), (0i64 as i64));
		(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v50, v64, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat64(v16 as u64), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v80 = any(&v67);
				if v80 {
					v89 = cne_r(v68, splat(4294967295u32 as u32));
					v90 = and_r(v67, v89);
					v91 = any(&v90);
					if v91 {
						'b13: {
							v94 = ia9c5b16cb7ded2e8(cx, fp.wrapping_add(11776), v90, a0, v68);
							v95 = bsl_w(v90, v94, v69);
							v96 = i9bba53092fe4e704(cx, fp.wrapping_add(11776), v90, a0, v68);
							v97 = bsl_w(v90, v96, v70);
							v98 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v71);
							v99 = ie1c8b8722112daf8(cx, fp.wrapping_add(11776), v90, a0, v58, v62, v95, v97);
							v101 = bsl_r(v90, add_r(v72, splat(1u32 as u32)), v72);
							v103 = bsl_r(v90, add_r(v73, v99), v73);
							v104 = cgt_r(v99, splat(16u32 as u32));
							v107 = and_r(v104, ceq_r(v74, splat(0u32 as u32)));
							v108 = and_r(v90, v107);
							v109 = bsl_r(v108, splat(2u32 as u32), v74);
							v110 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(21504), v90, splat64(a0 as u64), splat(v28 as u32), v68);
							i13449615d9048c8f(cx, fp.wrapping_add(21504), v90, splat64(a0 as u64), v110);
							cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(30208), &v90, 80);
							v113 = i2d34457fe18b1ecb(cx, fp.wrapping_add(21504), v90, v54, v68, splat(4u32 as u32));
							v114 = bsl_w(v90, v113, v75);
							v116 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
							v118 = bsl_w(v90, splat64(((v116 as i64)) as u64), v76);
							v120 = eq64(v114, v118);
							v121 = and_r(v90, v120);
							v122 = bic_r(v90, v121);
							v123 = bic_r(v122, v49);
							v124 = any(&v123);
							if v124 {
								v128 = bsl_r(v123, add_r(v77, splat(1u32 as u32)), v77);
								v129 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(21504), v123, splat64(a0 as u64), splat(v28 as u32), v68);
								i13449615d9048c8f(cx, fp.wrapping_add(21504), v123, splat64(a0 as u64), v129);
								cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(30208), &v123, 80);
								v132 = i2d34457fe18b1ecb(cx, fp.wrapping_add(21504), v123, v54, v68, splat(5u32 as u32));
								v133 = bsl_w(v123, v132, v78);
								v134 = i368a4857a56b683a(cx, fp.wrapping_add(11776), v123, a1, v133, v99);
								v136 = ceq_r(v134, splat(4294967295u32 as u32));
								v137 = and_r(v123, v136);
								v138 = bic_r(v123, v136);
								v140 = bsl_r(v137, add_r(v79, splat(1u32 as u32)), v79);
								v141 = ceq_r(v63, R([vdupq_n_u32(0); 1]));
								v143 = and_r(v141, cne_r(v134, splat(6u32 as u32)));
								v146 = and_r(v143, ceq_r(v109, splat(0u32 as u32)));
								v147 = and_r(v138, v146);
								v148 = bsl_r(v147, splat(3u32 as u32), v109);
								(v151, v152, v153, v154) = (v148, v128, v133, v140);
								break 'b13;
							} else {
								(v151, v152, v153, v154) = (v109, v77, v78, v79);
								break 'b13;
							}
						}
						v155 = bic_r(v90, v49);
						v156 = any(&v155);
						if v156 {
							v158 = ie26ae847f60e40ee(cx, fp.wrapping_add(11776), v155, a0, v58, v62, v98, v95, v97);
							(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v155, v158, v95, v97, v98, v101, v103, v151, v114, v118, v152, v153, v154);
							continue 'l3;
						} else {
							(v82, v83, v84, v85, v86) = (v101, v151, v103, v152, v154);
							break 'b8;
						}
					} else {
						(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
						break 'b8;
					}
				} else {
					(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
					break 'b8;
				}
			}
			if v51 {
				'b18: {
					v161 = ((-1i64 as i32) as i64);
					v162 = iffca8d49e85449d8(cx, fp.wrapping_add(11776), v50, a0, v58, v62, v161, v161);
					v164 = cgt_r(v82, splat(64u32 as u32));
					v165 = and_r(v50, v164);
					v166 = bic_r(v50, v164);
					v167 = bsl_r(v165, splat(1u32 as u32), v83);
					v168 = cgt_r(v162, splat(16u32 as u32));
					v171 = and_r(v168, ceq_r(v167, splat(0u32 as u32)));
					v172 = and_r(v166, v171);
					v173 = bsl_r(v172, splat(2u32 as u32), v167);
					v175 = cne_r(v173, splat(0u32 as u32));
					v176 = and_r(v50, v175);
					v177 = any(&v176);
					if v177 {
						{ let i = words1(v42); stj_u32(v176, v173, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v181 = orr_r(v49, v176);
						v184 = v181;
						break 'b18;
					} else {
						v184 = v49;
						break 'b18;
					}
				}
				v185 = bic_r(v50, v184);
				v186 = any(&v185);
				if v186 {
					v188 = v63;
					v189 = bic_r(v185, v188);
					v191 = add_r(v82, bsl_r(v189, splat(1u32 as u32), splat(0u32 as u32)));
					v194 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v191, splat(1u32 as u32))));
					{ let i = words1(v30); stj_u32(v185, add_r(v194, mul_r(splat(4u32 as u32), add_r(v84, v162))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v34); stj_u32(v185, bsl_r(v189, add_r(splat(2u32 as u32), v85), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v38); stj_u32(v185, orr_r(v191, R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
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

/// `ukl_stc_u32`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i304333b6275e974d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32_o(v20, v15, (lo::<1, 2>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		i2ce2546fbc5beeb3(cx, fp.wrapping_add(1536), v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

/// `ix_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30db179e40aee824(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	v2 = k;
	v10 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(112u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((a0.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	return add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32)));
}

/// `phase_dscan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30dbaeea8156a93b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: u64) {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v52: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: u32;
	'b4: {
		v2 = k;
		v11 = 0u64;
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = (((a1 as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v21 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v24 = v21.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		if ((0u32 < v24)) {
			(v27, v28, v29) = (0u32, splat64(v11 as u64), splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v30 = add_r(splat(v27 as u32), a2);
					v32 = clt_r(v30, splat(v24 as u32));
					v33 = and_r(v2, v32);
					v34 = bic_r(v2, v32);
					v36 = add_r(splat(v19 as u32), mul_r(splat(8u32 as u32), v30));
					v38 = add64(splat64(v17 as u64), cat_w(v36, R([vdupq_n_u32(0); 1])));
					v39 = ld_u64(base_on(&v33, 0u64.wrapping_add((v17 as u64))), ix_on(v33, v36), 1);
					v41 = bsl_w(v34, splat64(0u64 as u64), bsl_w(v33, v39, v28));
					v42 = fla((fp as u64).wrapping_add(7936), 4);
					i74b76a4ba6e38737(cx, fp.wrapping_add(9216), v2, v41, a2, a3, a4);
					v44 = fla((fp as u64).wrapping_add(12288), 4);
					cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(12288), &v2, 16);
					v47 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
					v49 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
					v50 = any(&v33);
					if v50 {
						{ let i = words1(v36); stj_u64(v33, add64(v29, v47), |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b9;
					} else {
						break 'b9;
					}
				}
				v65 = add64(v29, v49);
				v66 = any(&v2);
				if v66 {
					v68 = v27.wrapping_add(a3);
					if v66 {
						if ((v68 < v24)) {
							(v27, v28, v29) = (v68, v41, v65);
							continue 'l3;
						} else {
							v52 = v65;
							break 'b4;
						}
					} else {
						v52 = v65;
						break 'b4;
					}
				} else {
					v52 = v65;
					break 'b4;
				}
			}
		} else {
			v52 = splat64(0u64 as u64);
			break 'b4;
		}
	}
	v54 = cne_r(a2, splat(0u32 as u32));
	v55 = and_r(v2, v54);
	v56 = bic_r(v2, v55);
	v57 = any(&v56);
	if v57 {
		(((v17.wrapping_add(((v19.wrapping_add(8u32.wrapping_mul(v24)) as u64))) as u64)) as *mut u64).write_unaligned((l64(v52)[last(&v56)] as u64));
		(((v16.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned((l64(v52)[last(&v56)] as u64));
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_gate_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30f5cc02084f3e0e(cx: Cx) {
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
	ifdb868ac9909be8a(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_is_statement`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30fad87b2acca8af(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v6 = cne_r(a1, splat(0u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = add64(a0, splat64(8u64 as u64));
			v12 = lda_u64(v11, v8);
			v13 = add64(a0, splat64(32u64 as u64));
			v14 = lda_u64(v11, v8);
			v15 = iba1175af9821860c(cx, fp.wrapping_add(1024), v8, v12, v13, v14, a1);
			v17 = bsl_r(v8, ceq_r(v15, splat(0u32 as u32)), v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	'b6: {
		v21 = v20;
		v22 = and_r(v0, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i27b958c3230ba50f(cx, fp.wrapping_add(1024), v22, a0, a1);
			v26 = bsl_r(v22, v25, v20);
			v29 = v26;
			break 'b6;
		} else {
			v29 = v20;
			break 'b6;
		}
	}
	return v29;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31d5abd4edb3cb1f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: bool, a5: u64, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u32;
	let mut v36: i32;
	let mut v37: bool;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v70: R<1>;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: u32;
	let mut v68: u32;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v88: bool;
	let mut v81: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v149: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v151: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v136: u32;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v214: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v237: bool;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v227: u32;
	let mut v251: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v269: u64;
	let mut v271: u64;
	let mut v272: u32;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v283: u64;
	let mut v284: u32;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v295: R<2>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	'b3: {
		v4 = k;
		v14 = 0u32;
		v36 = 0i32;
		v37 = false;
		v39 = (((a0.wrapping_add(208u64) as u64)) as *const u64).read_unaligned();
		v41 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v43 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v45 = (((a0.wrapping_add(240u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v39.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 0u32)) {
			v70 = a7;
			break 'b3;
		} else {
			v51 = a0.wrapping_add(200u64);
			v52 = (fp as u64).wrapping_add(18944);
			core::ptr::copy((v51 as u64) as *const u8, (v52 as u64) as *mut u8, 48);
			v54 = (((v52 as u64)) as *const u64).read_unaligned();
			v55 = (fp as u64).wrapping_add(18968);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			v57 = add_r(splat(v56 as u32), a3);
			v61 = ldg_u32_o((0u64.wrapping_add((v54 as u64))) as *const u8, ix_on(v4, v57), 4);
			v62 = ib79f82d60b64de57(cx, fp.wrapping_add(21504), v4, a0, v61);
			v63 = i42fee2e4bb62ee17(cx, fp.wrapping_add(13312), v4, v43, a2);
			v65 = 328u32.wrapping_add(4u32.wrapping_mul(v47));
			v68 = (((v41.wrapping_add(((v65 as u64))) as u64)) as *const u32).read_unaligned();
			(v72, v73, v74, v75, v76, v77, v78) = (v4, 0u32, splat(4294967295u32 as u32), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32));
			'l4: loop {
				'b9: {
					v79 = any(&v72);
					if v79 {
						'b10: {
							v88 = (v73 < v68);
							if v88 {
								v92 = bsl_r(v72, ceq_r(v74, splat(4294967295u32 as u32)), splat(if v88 { u32::MAX } else { 0 }));
								v95 = v92;
								break 'b10;
							} else {
								v95 = splat(if v88 { u32::MAX } else { 0 });
								break 'b10;
							}
						}
						v96 = v95;
						v97 = and_r(v72, v96);
						v98 = any(&v97);
						if v98 {
							'b20: {
								v100 = bsl_r(v97, splat(v65 as u32), v75);
								v101 = add_r(v100, splat(4u32 as u32));
								v102 = 5u32.wrapping_mul(v73);
								v104 = 4u32.wrapping_mul(v102.wrapping_add(0u32));
								v105 = add_r(v101, splat(v104 as u32));
								v108 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v97, v105), 1);
								v109 = bsl_r(v97, v108, v76);
								v110 = ceq_r(v109, a3);
								v111 = v110;
								v112 = and_r(v97, v111);
								v113 = any(&v112);
								if v113 {
									v116 = bsl_r(v112, splat(v65 as u32), v77);
									v117 = add_r(v116, splat(4u32 as u32));
									v119 = 4u32.wrapping_mul(v102.wrapping_add(1u32));
									v120 = add_r(v117, splat(v119 as u32));
									v123 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v112, v120), 1);
									v124 = bsl_r(v112, v123, v78);
									v126 = bsl_r(v112, ceq_r(v124, v63), v110);
									(v129, v130, v131) = (v126, v116, v124);
									break 'b20;
								} else {
									(v129, v130, v131) = (v110, v77, v78);
									break 'b20;
								}
							}
							v132 = v129;
							v133 = and_r(v97, v132);
							v134 = bsl_r(v133, splat(v73 as u32), v74);
							if v98 {
								v136 = v73.wrapping_add(1u32);
								(v72, v73, v74, v75, v76, v77, v78) = (v97, v136, v134, v100, v109, v130, v131);
								continue 'l4;
							} else {
								v81 = v134;
								break 'b9;
							}
						} else {
							v81 = v74;
							break 'b9;
						}
					} else {
						v81 = v74;
						break 'b9;
					}
				}
				v83 = ceq_r(v81, splat(4294967295u32 as u32));
				v84 = and_r(v4, v83);
				v85 = bic_r(v4, v84);
				v86 = any(&v85);
				if v86 {
					v141 = eor_r(splat(2654435769u32 as u32), orr_r(a3, R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v144, v145, v146, v147, v148) = (v85, 0u32, splat(v14 as u32), v141, splat(v14 as u32));
					'l15: loop {
						'b23: {
							v149 = any(&v144);
							if v149 {
								v185 = add_r(a2, splat(8u32 as u32));
								v188 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v144, v185), 1);
								v189 = bsl_r(v144, v188, v146);
								v191 = clt_r(splat(v145 as u32), v189);
								v192 = and_r(v144, v191);
								v193 = any(&v192);
								if v193 {
									'b29: {
										v199 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((v145 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v200 = and_r(v192, v199);
										v201 = any(&v200);
										if v201 {
											v208 = bsl_r(v200, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v145))) as u32)), v148);
											v209 = ic91f35712599d800(cx, fp.wrapping_add(13312), v200, a0, a1, v208);
											v210 = v209;
											v214 = bsl_r(v200, mul_r(eor_r(v147, (lo::<1, 2>(v210))), splat(2246822519u32 as u32)), v147);
											v219 = bsl_r(v200, mul_r(eor_r(v214, (lo::<1, 2>(shr64(v210, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v147);
											(v222, v223) = (v219, v208);
											break 'b29;
										} else {
											(v222, v223) = (v147, v148);
											break 'b29;
										}
									}
									v224 = bic_r(v192, v84);
									v225 = any(&v224);
									if v225 {
										v227 = v145.wrapping_add(1u32);
										(v144, v145, v146, v147, v148) = (v224, v227, v189, v222, v223);
										continue 'l15;
									} else {
										v151 = v222;
										break 'b23;
									}
								} else {
									v151 = v147;
									break 'b23;
								}
							} else {
								v151 = v147;
								break 'b23;
							}
						}
						v153 = eor_r(v151, R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v155 = lda_u32(add64(v62, splat64(344u64 as u64)), v85);
						v156 = sub_r(v155, splat(1u32 as u32));
						v157 = v65.wrapping_add(4u32);
						v158 = mul_r(splat(5u32 as u32), v81);
						v161 = add_r(splat(v157 as u32), mul_r(splat(4u32 as u32), add_r(v158, splat(4u32 as u32))));
						v164 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v161), 1);
						v167 = add_r(splat(v157 as u32), mul_r(splat(4u32 as u32), add_r(v158, splat(3u32 as u32))));
						v170 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v167), 1);
						v173 = add_r(splat(v157 as u32), mul_r(splat(4u32 as u32), add_r(v158, splat(2u32 as u32))));
						v176 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v173), 1);
						v180 = add_r(v170, mul_r(splat(4u32 as u32), and_r(v153, sub_r(v176, splat(1u32 as u32)))));
						v183 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v180), 1);
						(v230, v231, v232, v233, v234, v235, v236) = (v85, v183, splat(v36 as u32), v84, splat(if v37 { u32::MAX } else { 0 }), a7, a7);
						'l28: loop {
							'b36: {
								v237 = any(&v230);
								if v237 {
									v246 = cne_r(v231, splat(0u32 as u32));
									v247 = and_r(v230, v246);
									v248 = any(&v247);
									if v248 {
										'b41: {
											v251 = sub_r(v231, splat(1u32 as u32));
											v253 = lda_u64(add64(v62, splat64(600u64 as u64)), v247);
											v254 = mul_r(splat(4u32 as u32), v251);
											v259 = lda_u32(add64(v62, add64(v253, cat_w(v254, R([vdupq_n_u32(0); 1])))), v247);
											v260 = bsl_r(v247, v259, v232);
											v262 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v260.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v263 = and_r(v247, v262);
											v264 = bic_r(v247, v263);
											v265 = bic_r(v264, v233);
											v266 = any(&v265);
											if v266 {
												'b42: {
													v269 = (fp as u64).wrapping_add(13312);
													core::ptr::copy((v51 as u64) as *const u8, (v269 as u64) as *mut u8, 48);
													v271 = (fp as u64).wrapping_add(13356);
													v272 = (((v271 as u64)) as *const u32).read_unaligned();
													v273 = (v272 == 4u32);
													if v273 {
														v283 = (fp as u64).wrapping_add(13348);
														v284 = (((v283 as u64)) as *const u32).read_unaligned();
														v286 = bsl_r(v265, splat(if ((v284 == 1u32)) { u32::MAX } else { 0 }), splat(if v273 { u32::MAX } else { 0 }));
														v289 = v286;
														break 'b42;
													} else {
														v289 = splat(if v273 { u32::MAX } else { 0 });
														break 'b42;
													}
												}
												'b47: {
													v290 = bsl_r(v265, v289, v234);
													v291 = v290;
													v292 = and_r(v265, v291);
													v293 = any(&v292);
													if v293 {
														v295 = ibf86343aaae0c354(cx, fp.wrapping_add(13312), v292, v62, v251, v156);
														v298 = bsl_r(v292, ge64s(v295, splat64(((v45 as i64)) as u64)), v290);
														v301 = v298;
														break 'b47;
													} else {
														v301 = v290;
														break 'b47;
													}
												}
												v302 = v301;
												v303 = and_r(v265, v302);
												v304 = orr_r(v263, v303);
												v305 = bic_r(v265, v304);
												v306 = bic_r(v305, v233);
												v307 = any(&v306);
												if v307 {
													v309 = ic427f825efd67c44(cx, fp.wrapping_add(13312), v306, splat64(a0 as u64), a1, a2, v62, v251);
													v311 = ceq_r(v309, R([vdupq_n_u32(0); 1]));
													v312 = and_r(v306, v311);
													v313 = orr_r(v304, v312);
													v314 = bic_r(v306, v313);
													v315 = bic_r(v314, v233);
													v316 = any(&v315);
													if v316 {
														v320 = ibee8199f2515bb1f(cx, fp.wrapping_add(13312), v315, a0, a1, a2, orr_r(v251, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a5, a6, v235);
														v321 = bsl_r(v315, v320, v235);
														if a4 {
															v324 = bsl_r(v315, v320, v236);
															v325 = orr_r(v233, v315);
															(v276, v277, v278, v279) = (v325, v290, v321, v324);
															break 'b41;
														} else {
															(v276, v277, v278, v279) = (v233, v290, v321, v236);
															break 'b41;
														}
													} else {
														(v276, v277, v278, v279) = (v233, v290, v235, v236);
														break 'b41;
													}
												} else {
													(v276, v277, v278, v279) = (v233, v290, v235, v236);
													break 'b41;
												}
											} else {
												(v276, v277, v278, v279) = (v233, v234, v235, v236);
												break 'b41;
											}
										}
										v280 = bic_r(v247, v276);
										v281 = any(&v280);
										if v281 {
											v328 = add_r(v164, v254);
											v331 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v280, v328), 1);
											(v230, v231, v232, v233, v234, v235, v236) = (v280, v331, v260, v276, v277, v278, v279);
											continue 'l28;
										} else {
											(v239, v240, v241) = (v276, v278, v279);
											break 'b36;
										}
									} else {
										(v239, v240, v241) = (v233, v235, v236);
										break 'b36;
									}
								} else {
									(v239, v240, v241) = (v233, v235, v236);
									break 'b36;
								}
							}
							v242 = bic_r(v85, v239);
							v243 = bsl_r(v242, v240, v241);
							v70 = v243;
							break 'b3;
						}
					}
				} else {
					v70 = a7;
					break 'b3;
				}
			}
		}
	}
	return v70;
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31da2a4dcc6f1f78(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `delta_work`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i328004bd387bf448(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v24: R<1>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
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
				}
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `layer_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i332d1f0c8b34639f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i76f3d0051a73f807(cx, fp.wrapping_add(3584), v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = ia7350fe3951f8fe6(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i5689cc1ee0fa1840(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = icec3eeb8010604d8(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i334c423d2335be54(cx: Cx) {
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
	i7dc8432e3487cadd(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `text_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3361d1f776f2f7b4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v41: u32;
	let mut v32: u32;
	let mut v37: u8;
	let mut v38: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v108: u8;
	let mut v57: bool;
	let mut v135: u32;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v123: R<1>;
	let mut v124: u32;
	let mut v119: R<1>;
	let mut v120: u32;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: bool;
	let mut v113: bool;
	let mut v117: bool;
	let mut v125: bool;
	let mut v121: bool;
	let mut v129: bool;
	let mut v133: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v159: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v64: u32;
	let mut v166: u32;
	let mut v164: u32;
	let mut v65: u32;
	let mut v70: u8;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v77: bool;
	let mut v167: u32;
	let mut v87: u32;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: bool;
	'b3: {
		v5 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = ((((a0.wrapping_add(16u64) as u64)) as *const u8).read_unaligned() != 0);
		v28 = (((a1 as u64)) as *const u32).read_unaligned();
		if ((v28 >= v24)) {
			v41 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v32 = (((a1 as u64)) as *const u32).read_unaligned();
				(((a1 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v25.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v38 = (v37 as u32);
				if ((!v27)) {
					break 'b6;
				} else {
					if ((v38 != 92u32)) {
						break 'b6;
					} else {
						v49 = (((a1 as u64)) as *const u32).read_unaligned();
						if ((v49 >= v24)) {
							v101 = i3599846889776303(cx, fp.wrapping_add(2560), v5, 92u32, a2);
							v41 = v101;
							break 'b3;
						} else {
							'b32: {
								'b31: {
									'b29: {
										'b30: {
											'b28: {
												'b27: {
													v103 = (((a1 as u64)) as *const u32).read_unaligned();
													(((a1 as u64)) as *mut u32).write_unaligned(v103.wrapping_add(1u32));
													v108 = (((v25.wrapping_add(((v103 as u64))) as u64)) as *const u8).read_unaligned();
													match ((v108 as u32)) {
														34u32 => {
															v135 = i3599846889776303(cx, fp.wrapping_add(2560), v5, 34u32, a2);
															(v111, v112) = (v12, v135);
															break 'b27;
														}
														92u32 => {
															(v111, v112) = (v5, v11);
															break 'b27;
														}
														110u32 => {
															(v115, v116) = (v5, v11);
															break 'b28;
														}
														114u32 => {
															(v123, v124) = (v5, v11);
															break 'b29;
														}
														116u32 => {
															(v119, v120) = (v5, v11);
															break 'b30;
														}
														117u32 => {
															(v127, v128) = (v5, v11);
															break 'b31;
														}
														_ => {
															(v131, v132) = (v5, v11);
															break 'b32;
														}
													}
												}
												v113 = any(&v111);
												if v113 {
													v143 = i3599846889776303(cx, fp.wrapping_add(2560), v111, 92u32, a2);
													v144 = if any(&v111) { v143 } else { v112 };
													(v115, v116) = (v12, v144);
													break 'b28;
												} else {
													v41 = v112;
													break 'b3;
												}
											}
											v117 = any(&v115);
											if v117 {
												v147 = i3599846889776303(cx, fp.wrapping_add(2560), v115, 10u32, a2);
												v148 = if any(&v115) { v147 } else { v116 };
												(v119, v120) = (v12, v148);
												break 'b30;
											} else {
												v41 = v116;
												break 'b3;
											}
										}
										v121 = any(&v119);
										if v121 {
											v151 = i3599846889776303(cx, fp.wrapping_add(2560), v119, 9u32, a2);
											v152 = if any(&v119) { v151 } else { v120 };
											(v123, v124) = (v12, v152);
											break 'b29;
										} else {
											v41 = v120;
											break 'b3;
										}
									}
									v125 = any(&v123);
									if v125 {
										v155 = i3599846889776303(cx, fp.wrapping_add(2560), v123, 13u32, a2);
										v156 = if any(&v123) { v155 } else { v124 };
										(v127, v128) = (v12, v156);
										break 'b31;
									} else {
										v41 = v124;
										break 'b3;
									}
								}
								v129 = any(&v127);
								if v129 {
									'b51: {
										v159 = i42bb575a508f44c2(cx, fp.wrapping_add(2560), v127, a0, a1);
										if ((v159 == 4294967295u32)) {
											v166 = 4294967295u32;
											break 'b51;
										} else {
											v164 = i3599846889776303(cx, fp.wrapping_add(2560), v127, v159, a2);
											v166 = v164;
											break 'b51;
										}
									}
									v167 = if any(&v127) { v166 } else { v128 };
									(v131, v132) = (v12, v167);
									break 'b32;
								} else {
									v41 = v128;
									break 'b3;
								}
							}
							v133 = any(&v131);
							if v133 {
								v169 = (((a1 as u64)) as *const u32).read_unaligned();
								(((a1 as u64)) as *mut u32).write_unaligned(v169.wrapping_sub(1u32));
								v172 = i3599846889776303(cx, fp.wrapping_add(2560), v131, 92u32, a2);
								v173 = if any(&v131) { v172 } else { v132 };
								v41 = v173;
								break 'b3;
							} else {
								v41 = v132;
								break 'b3;
							}
						}
					}
				}
			}
			'b13: {
				if ((v38 < 128u32)) {
					v55 = 1u32;
					break 'b13;
				} else {
					if ((v38 < 224u32)) {
						v55 = 2u32;
						break 'b13;
					} else {
						if ((v38 < 240u32)) {
							v55 = 3u32;
							break 'b13;
						} else {
							v55 = 4u32;
							break 'b13;
						}
					}
				}
			}
			'b33: {
				(((a2 as u64)) as *mut u32).write_unaligned(v38);
				v57 = (1u32 < v55);
				if v57 {
					v79 = (((a1 as u64)) as *const u32).read_unaligned();
					v80 = (v79 < v24);
					v83 = v80;
					break 'b33;
				} else {
					v83 = v57;
					break 'b33;
				}
			}
			if v83 {
				v64 = 1u32;
				'l50: loop {
					v65 = (((a1 as u64)) as *const u32).read_unaligned();
					(((a1 as u64)) as *mut u32).write_unaligned(v65.wrapping_add(1u32));
					v70 = (((v25.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v71 = (v70 as u32);
					v73 = v71.wrapping_shl(8u32.wrapping_mul(v64) as u32);
					v74 = (((a2 as u64)) as *const u32).read_unaligned();
					(((a2 as u64)) as *mut u32).write_unaligned(((v74 | v73)));
					v77 = any(&v5);
					if v77 {
						v87 = v64.wrapping_add(1u32);
						if v77 {
							'b58: {
								v90 = (v87 < v55);
								if v90 {
									v93 = (((a1 as u64)) as *const u32).read_unaligned();
									v94 = (v93 < v24);
									v97 = v94;
									break 'b58;
								} else {
									v97 = v90;
									break 'b58;
								}
							}
							if v97 {
								v64 = v87;
								continue 'l50;
							} else {
								v41 = v55;
								break 'b3;
							}
						} else {
							v41 = v55;
							break 'b3;
						}
					} else {
						v41 = v55;
						break 'b3;
					}
				}
			} else {
				v41 = v55;
				break 'b3;
			}
		}
	}
	return v41;
}

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i338af70395aec05c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v41: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v149: u32;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	let mut v196: u32;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v174: bool;
	let mut v207: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v176: bool;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u32;
	let mut v218: u64;
	let mut v219: bool;
	let mut v187: u32;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v228: u64;
	let mut v229: bool;
	let mut v236: u32;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v245: R<1>;
	let mut v246: u32;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v258: u32;
	let mut v262: u32;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v267: u32;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v291: bool;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v293: bool;
	let mut v330: u32;
	let mut v296: u32;
	let mut v297: R<1>;
	let mut v298: u32;
	let mut v302: u32;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v306: u64;
	let mut v311: R<1>;
	let mut v313: u32;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v319: u32;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v323: u64;
	let mut v328: R<1>;
	v11 = k;
	v41 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(25088), v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ibe6d247a837ab50d(cx, fp.wrapping_add(25088), v11, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = iac6657bd4d719089(cx, fp.wrapping_add(25088), v11, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v11, v109);
			v111 = bic_r(v11, v110);
			v112 = any(&v111);
			if v112 {
				v115 = cne_r(v102, splat(0u32 as u32));
				v116 = and_r(v111, v115);
				v117 = orr_r(v110, v116);
				v118 = bic_r(v111, v117);
				v119 = any(&v118);
				if v119 {
					'b16: {
						v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v124 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v118, v62, v123);
						v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v127 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v118, v62, v126);
						v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
						v132 = 4u32.wrapping_add(v131);
						v133 = (((v79 as u64)) as *const u32).read_unaligned();
						if v119 {
							if ((0u32 < v129)) {
								(v136, v137, v138, v139, v140, v141) = (v118, 0u32, splat(v41 as u32), splat(v41 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l17: loop {
									'b24: {
										v143 = (((base_on(&v136, (v127.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
										v144 = bsl_r(v136, splat(v143 as u32), v138);
										v145 = v143;
										v149 = 384u32.wrapping_add(4u32.wrapping_mul(v145.wrapping_mul(v137).wrapping_add(3u32)));
										v150 = bsl_r(v136, splat(v149 as u32), v139);
										v151 = v149;
										v154 = (((base_on(&v136, (v127.wrapping_add(((v151 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v154.wrapping_shr(28u32 as u32) != 5u32)) {
											(v168, v169) = (v140, v141);
											break 'b24;
										} else {
											v174 = any(&v136);
											if v174 {
												v176 = i4cb16c497be59a5a(cx, fp.wrapping_add(25088), v136, v124, v127, v137, v133);
												if v176 {
													v181 = bsl_r(v136, add_r(v140, splat(((v154 & 268435455u32)) as u32)), v140);
													(v168, v169) = (v181, v141);
													break 'b24;
												} else {
													v185 = bsl_r(v136, add_r(v141, splat(((v154 & 268435455u32)) as u32)), v141);
													(v168, v169) = (v140, v185);
													break 'b24;
												}
											} else {
												(v168, v169) = (v140, v141);
												break 'b24;
											}
										}
									}
									v170 = bic_r(v136, v117);
									v171 = any(&v170);
									if v171 {
										v187 = v137.wrapping_add(1u32);
										if v171 {
											if ((v187 < v129)) {
												(v136, v137, v138, v139, v140, v141) = (v170, v187, v144, v150, v168, v169);
												continue 'l17;
											} else {
												(v158, v159) = (v169, v168);
												break 'b16;
											}
										} else {
											(v158, v159) = (v169, v168);
											break 'b16;
										}
									} else {
										(v158, v159) = (v169, v168);
										break 'b16;
									}
								}
							} else {
								(v158, v159) = (splat(0u32 as u32), splat(0u32 as u32));
								break 'b16;
							}
						} else {
							(v158, v159) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b16;
						}
					}
					v160 = bic_r(v118, v117);
					v161 = any(&v160);
					if v161 {
						'b27: {
							v196 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v196 != 0u32)) {
								v207 = 0u32;
								break 'b27;
							} else {
								v202 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v203 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v160, v62, v202);
								v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v207 = v205;
								break 'b27;
							}
						}
						v208 = v76.wrapping_add(28u64);
						v209 = (((v208 as u64)) as *const u32).read_unaligned();
						v210 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v160, v62, v209);
						v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v213 = 4u32.wrapping_mul(v132);
						v218 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v207 as u32), v158))), R([vdupq_n_u32(0); 1])))[first(&v160) & 15] as u64);
						v219 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25088), v160, v87, 4u32, v218);
						if ((!v219)) {
							return ;
						} else {
							if v161 {
								v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v212 as u32), v159))), R([vdupq_n_u32(0); 1])))[first(&v160) & 15] as u64);
								v229 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25088), v160, v87, 7u32, v228);
								if ((!v229)) {
									return ;
								} else {
									if v161 {
										'b48: {
											v236 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v237 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v160, v62, v236);
											v238 = (((v208 as u64)) as *const u32).read_unaligned();
											v239 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v160, v62, v238);
											v241 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v242 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v160, v62, v241);
											if v161 {
												if ((0u32 < v129)) {
													(v245, v246, v247, v248, v249, v250, v251, v252, v253, v254) = (v160, 0u32, splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v212 as u32), splat(v41 as u32), splat(v41 as u32), splat(v207 as u32));
													'l49: loop {
														'b54: {
															v255 = v127.wrapping_add(324u64);
															v256 = (((base_on(&v245, (v255 as u64)) as u64)) as *const u32).read_unaligned();
															v257 = bsl_r(v245, splat(v256 as u32), v247);
															v258 = v256;
															v262 = 384u32.wrapping_add(4u32.wrapping_mul(v258.wrapping_mul(v246).wrapping_add(3u32)));
															v263 = bsl_r(v245, splat(v262 as u32), v248);
															v264 = v262;
															v267 = (((base_on(&v245, (v127.wrapping_add(((v264 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((v267.wrapping_shr(28u32 as u32) != 5u32)) {
																(v281, v282, v283, v284, v285, v286) = (v249, v250, v251, v252, v253, v254);
																break 'b54;
															} else {
																v291 = any(&v245);
																if v291 {
																	v293 = i4cb16c497be59a5a(cx, fp.wrapping_add(25088), v245, v124, v127, v246, v133);
																	if v293 {
																		v296 = (((v255 as u64)) as *const u32).read_unaligned();
																		v297 = bsl_r(v245, splat(v296 as u32), v249);
																		v298 = v296;
																		v302 = 384u32.wrapping_add(4u32.wrapping_mul(v298.wrapping_mul(v246).wrapping_add(3u32)));
																		v303 = bsl_r(v245, splat(v302 as u32), v250);
																		v304 = v302;
																		v306 = v127.wrapping_add(((v304 as u64)));
																		(((v306 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v251))[last(&v245)] as u32));
																		v311 = bsl_r(v245, add_r(v251, splat(((v267 & 268435455u32)) as u32)), v251);
																		(v281, v282, v283, v284, v285, v286) = (v297, v303, v311, v252, v253, v254);
																		break 'b54;
																	} else {
																		v313 = (((v255 as u64)) as *const u32).read_unaligned();
																		v314 = bsl_r(v245, splat(v313 as u32), v252);
																		v315 = v313;
																		v319 = 384u32.wrapping_add(4u32.wrapping_mul(v315.wrapping_mul(v246).wrapping_add(3u32)));
																		v320 = bsl_r(v245, splat(v319 as u32), v253);
																		v321 = v319;
																		v323 = v127.wrapping_add(((v321 as u64)));
																		(((v323 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v254))[last(&v245)] as u32));
																		v328 = bsl_r(v245, add_r(v254, splat(((v267 & 268435455u32)) as u32)), v254);
																		(v281, v282, v283, v284, v285, v286) = (v249, v250, v251, v314, v320, v328);
																		break 'b54;
																	}
																} else {
																	(v281, v282, v283, v284, v285, v286) = (v249, v250, v251, v252, v253, v254);
																	break 'b54;
																}
															}
														}
														v287 = bic_r(v245, v117);
														v288 = any(&v287);
														if v288 {
															v330 = v246.wrapping_add(1u32);
															if v288 {
																if ((v330 < v129)) {
																	(v245, v246, v247, v248, v249, v250, v251, v252, v253, v254) = (v287, v330, v257, v263, v281, v282, v283, v284, v285, v286);
																	continue 'l49;
																} else {
																	(v271, v272) = (v286, v283);
																	break 'b48;
																}
															} else {
																(v271, v272) = (v286, v283);
																break 'b48;
															}
														} else {
															(v271, v272) = (v286, v283);
															break 'b48;
														}
													}
												} else {
													(v271, v272) = (splat(v207 as u32), splat(v212 as u32));
													break 'b48;
												}
											} else {
												(v271, v272) = (splat(v207 as u32), splat(v212 as u32));
												break 'b48;
											}
										}
										v273 = bic_r(v160, v117);
										v274 = any(&v273);
										if v274 {
											(((v237.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v273)] as u32));
											(((v237.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
											(((v239.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v272)[last(&v273)] as u32));
											(((v239.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
											return ;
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

/// `scan_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33950d3bca7e72ff(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v26 = clt_r(a4, a3);
		v27 = and_r(v4, v26);
		v28 = any(&v27);
		if v28 {
			v30 = fla((fp as u64).wrapping_add(1280), 32);
			v32 = lda_u64_o(add64(a0, splat64(24u64 as u64)), v27);
			v33 = fla((fp as u64).wrapping_add(2304), 24);
			v34 = (l64(v32)[first(&v27) & 15] as u64);
			i60bf8bba5c24aafc(cx, fp.wrapping_add(8704), v27, v34, a4);
			v36 = fla((fp as u64).wrapping_add(11264), 24);
			cpyb((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(11264), &v27, 24);
			cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(2304), iota(0), 24), &v27, 24);
			v39 = fla((fp as u64).wrapping_add(7680), 32);
			v40 = add64(v39, splat64(0u64 as u64));
			cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v27, 24);
			stj_u8(v27, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u8(v27, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u32(v27, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			v51 = v27;
			break 'b3;
		} else {
			v51 = v11;
			break 'b3;
		}
	}
	v52 = bic_r(v4, v51);
	v53 = any(&v52);
	if v53 {
		'b8: {
			v55 = sub_r(a4, a3);
			v57 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v61 = ceq_r(v55, splat(0u32 as u32));
			v62 = and_r(v52, v61);
			v63 = any(&v62);
			if v63 {
				v66 = fla((fp as u64).wrapping_add(1280), 32);
				v67 = 328u32.wrapping_add(v57);
				v68 = fla((fp as u64).wrapping_add(9472), 24);
				zrob((fp as u64).wrapping_add(9472), &v62, 24);
				stj_u64(v62, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
				v71 = fla((fp as u64).wrapping_add(9480), 24);
				stj_u32(v62, splat(328u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
				v73 = fla((fp as u64).wrapping_add(9484), 24);
				stj_u32(v62, splat(v67 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
				v75 = fla((fp as u64).wrapping_add(9488), 24);
				stj_u8(v62, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
				v77 = fla((fp as u64).wrapping_add(10240), 24);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v62, 24);
				v79 = fla((fp as u64).wrapping_add(2816), 24);
				cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(10240), &v62, 24);
				cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(2816), iota(0), 24), &v62, 24);
				v82 = bsl_r(v62, splat(320u32 as u32), splat(4294967295u32 as u32));
				v83 = fla((fp as u64).wrapping_add(7680), 32);
				v84 = add64(v83, splat64(0u64 as u64));
				cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v62, 24);
				stj_u8(v62, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u8(v62, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u32(v62, v82, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				v93 = orr_r(v51, v62);
				(v96, v97) = (v93, v82);
				break 'b8;
			} else {
				(v96, v97) = (v51, splat(4294967295u32 as u32));
				break 'b8;
			}
		}
		v98 = bic_r(v52, v96);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v102 = ceq_r(v55, splat(1u32 as u32));
				v103 = and_r(v98, v102);
				v104 = any(&v103);
				if v104 {
					v107 = fla((fp as u64).wrapping_add(1280), 32);
					v108 = 328u32.wrapping_add(v57);
					v109 = v108.wrapping_add(v59);
					v110 = fla((fp as u64).wrapping_add(9472), 24);
					zrob((fp as u64).wrapping_add(9472), &v103, 24);
					stj_u64(v103, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
					v113 = fla((fp as u64).wrapping_add(9480), 24);
					stj_u32(v103, splat(v108 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
					v115 = fla((fp as u64).wrapping_add(9484), 24);
					stj_u32(v103, splat(v109 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
					v117 = fla((fp as u64).wrapping_add(9488), 24);
					stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
					v119 = fla((fp as u64).wrapping_add(10240), 24);
					cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v103, 24);
					v121 = fla((fp as u64).wrapping_add(2816), 24);
					cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(10240), &v103, 24);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(2816), iota(0), 24), &v103, 24);
					v124 = bsl_r(v103, splat(324u32 as u32), v97);
					v125 = fla((fp as u64).wrapping_add(7680), 32);
					v126 = add64(v125, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v103, 24);
					stj_u8(v103, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v103, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v103, v124, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					v135 = orr_r(v96, v103);
					v138 = v135;
					break 'b13;
				} else {
					v138 = v96;
					break 'b13;
				}
			}
			v139 = bic_r(v98, v138);
			v140 = any(&v139);
			if v140 {
				'b18: {
					v142 = sub_r(v55, splat(2u32 as u32));
					v143 = R(core::array::from_fn(|r| vshlq_u32(v142.0[r], vdupq_n_s32(-1))));
					v145 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v143));
					v146 = and_r(v142, splat(1));
					v148 = add_r(v145, mul_r(splat(4u32 as u32), v146));
					v151 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v139, v148), 1);
					v152 = ceq_r(v146, splat(1u32 as u32));
					v153 = v152;
					v154 = bic_r(v139, v153);
					v156 = add_r(v145, bsl_r(v154, splat(0u32 as u32), splat(4u32 as u32)));
					v157 = ceq_r(v151, splat(4294967295u32 as u32));
					v158 = and_r(v157, splat(1));
					v163 = cne_r(bsl_r(v154, and_r(orr_r(v157, ceq_r(v151, splat(4294967294u32 as u32))), splat(1)), v158), R([vdupq_n_u32(0); 1]));
					v165 = ceq_r(v163, R([vdupq_n_u32(0); 1]));
					v166 = and_r(v139, v165);
					v167 = any(&v166);
					if v167 {
						v170 = fla((fp as u64).wrapping_add(1280), 32);
						v171 = fla((fp as u64).wrapping_add(9472), 24);
						zrob((fp as u64).wrapping_add(9472), &v166, 24);
						stj_u64(v166, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
						v174 = fla((fp as u64).wrapping_add(9480), 24);
						stj_u32(v166, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
						v176 = fla((fp as u64).wrapping_add(9484), 24);
						stj_u32(v166, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
						v178 = fla((fp as u64).wrapping_add(9488), 24);
						stj_u8(v166, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
						v180 = fla((fp as u64).wrapping_add(10240), 24);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v166, 24);
						v182 = fla((fp as u64).wrapping_add(3840), 24);
						cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(10240), &v166, 24);
						cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(3840), iota(0), 24), &v166, 24);
						v185 = fla((fp as u64).wrapping_add(7680), 32);
						v186 = add64(v185, splat64(0u64 as u64));
						cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v166, 24);
						stj_u8(v166, and_r(v163, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u8(v166, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u32(v166, v156, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						v195 = orr_r(v138, v166);
						v198 = v195;
						break 'b18;
					} else {
						v198 = v138;
						break 'b18;
					}
				}
				v199 = bic_r(v139, v198);
				v200 = any(&v199);
				if v200 {
					'b23: {
						v202 = fla((fp as u64).wrapping_add(3840), 56);
						v203 = fla((fp as u64).wrapping_add(5632), 56);
						v204 = (l64(a0)[first(&v199) & 15] as u64);
						v206 = eq64(a0, splat64(v204 as u64));
						v207 = bic_r(v199, v206);
						v208 = any(&v207);
						if v208 {
							if1c01a1476cf2533(cx, fp.wrapping_add(8704), v199, a0, v143);
							v212 = fla((fp as u64).wrapping_add(12288), 56);
							cpyb((fp as u64).wrapping_add(5632), (fp as u64).wrapping_add(12288), &v199, 56);
							break 'b23;
						} else {
							i07036dcda86e24c2(cx, fp.wrapping_add(8704), v199, v204, v143);
							v216 = fla((fp as u64).wrapping_add(12288), 56);
							cpyb((fp as u64).wrapping_add(5632), (fp as u64).wrapping_add(12288), &v199, 56);
							break 'b23;
						}
					}
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(5632), &v199, 56);
					v220 = and_r(v199, v153);
					v221 = bic_r(v199, v153);
					v222 = fla((fp as u64).wrapping_add(3890), 56);
					v223 = cne_r(ld_u8(((fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v224 = and_r(v223, splat(1));
					v225 = fla((fp as u64).wrapping_add(3888), 56);
					v226 = cne_r(ld_u8(((fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v229 = cne_r(bsl_r(v221, and_r(v226, splat(1)), v224), R([vdupq_n_u32(0); 1]));
					v230 = orr_r(v152, v157);
					v231 = fla((fp as u64).wrapping_add(1280), 32);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v221, v202, add64(v202, splat64(24u64 as u64)))), &v199, 24);
					v235 = fla((fp as u64).wrapping_add(7680), 32);
					v236 = add64(v235, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v199, 24);
					stj_u8(v199, and_r(v229, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v199, and_r(v230, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v199, v156, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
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

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33a0decf19f7b65f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}


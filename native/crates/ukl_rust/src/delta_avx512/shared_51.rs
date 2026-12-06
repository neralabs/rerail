//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `enc_sizes`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie45d05a45f107587(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v9: R<1>;
	let mut v18: u64;
	let mut v42: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: i64;
	let mut v51: u32;
	let mut v53: i64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: bool;
	let mut v63: bool;
	let mut v61: bool;
	let mut v64: u64;
	let mut v68: i64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v83: u32;
	let mut v94: i64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: i64;
	let mut v121: i64;
	let mut v123: bool;
	let mut v124: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: i64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v137: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u64;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: bool;
	let mut v160: u64;
	let mut v168: u64;
	let mut v166: u64;
	let mut v170: u64;
	let mut v179: u64;
	let mut v172: u64;
	let mut v177: u64;
	let mut v182: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v191: u32;
	let mut v193: u64;
	let mut v194: u64;
	let mut v199: u64;
	let mut v205: u64;
	let mut v206: u64;
	let mut v211: u64;
	let mut v216: u64;
	let mut v217: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: u64;
	let mut v225: u64;
	let mut v227: u64;
	'b3: {
		v9 = k;
		v18 = 0u64;
		v42 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a0 as u64)) as *const i64).read_unaligned();
		v45 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v46 = a0.wrapping_add(40u64);
		v47 = (((v46 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v51 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v55 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v56 = (fp as u64).wrapping_add(3072);
		core::ptr::copy((a0 as u64) as *const u8, (v56 as u64) as *mut u8, 88);
		v58 = (v42 == 0u32);
		if v58 {
			v63 = v58;
			break 'b3;
		} else {
			v61 = (v43 == v45);
			v63 = v61;
			break 'b3;
		}
	}
	'b6: {
		v64 = v56.wrapping_add(96u64);
		if v58 {
			v68 = (0i64 as i64);
			break 'b6;
		} else {
			v68 = v43;
			break 'b6;
		}
	}
	v69 = (fp as u64).wrapping_add(11008);
	i72fb375f5b94c571(cx, fp.wrapping_add(23552), v9, v42, v68);
	v71 = (fp as u64).wrapping_add(26112);
	core::ptr::copy((v71 as u64) as *const u8, (v69 as u64) as *mut u8, 64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 64);
	if v63 {
		v75 = (fp as u64).wrapping_add(15360);
		v76 = v75.wrapping_add(0u64);
		v77 = v56.wrapping_add(0u64);
		core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 88);
		v79 = v75.wrapping_add(96u64);
		core::ptr::copy((v64 as u64) as *const u8, (v79 as u64) as *mut u8, 64);
		(((v75.wrapping_add(88u64) as u64)) as *mut u8).write_unaligned((v63 as u8));
		v83 = (v18 as u32);
		(((v75.wrapping_add(160u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(164u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(168u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(172u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v83);
		v94 = (v18 as i64);
		(((v75.wrapping_add(184u64) as u64)) as *mut i64).write_unaligned(v94);
		(((v75.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(200u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(208u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(216u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(232u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(240u64) as u64)) as *mut u64).write_unaligned(v18);
		return ;
	} else {
		'b13: {
			v112 = a0.wrapping_add(56u64);
			v113 = (fp as u64).wrapping_add(13824);
			ifed3c9b59e7c37e7(cx, fp.wrapping_add(23552), v9, v112, v46);
			v115 = (fp as u64).wrapping_add(25088);
			core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 16);
			v118 = (((v113.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v120 = (((v113.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
			v121 = (v47 as i64);
			v123 = (v121.wrapping_shr((63i64 as i64) as u32) == v49);
			v124 = (!0u64);
			if ((v120 == (0i64 as i64))) {
				if v123 {
					v129 = (v118.leading_zeros() as u64);
					v131 = 64u32.wrapping_sub(((v129 as u32)));
					v132 = (v42 as u64);
					v137 = v132.wrapping_mul(((v131 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
					(v140, v141, v142) = (v137, v131, v121);
					break 'b13;
				} else {
					(v140, v141, v142) = (v124, 64u32, (0i64 as i64));
					break 'b13;
				}
			} else {
				(v140, v141, v142) = (v124, 64u32, (0i64 as i64));
				break 'b13;
			}
		}
		'b16: {
			v143 = (v45 as u64);
			v144 = (v43 as u64);
			v146 = (v143.wrapping_sub(v144).leading_zeros() as u64);
			v148 = 64u32.wrapping_sub(((v146 as u32)));
			v149 = (v42 as u64);
			v150 = (v148 as u64);
			v154 = v149.wrapping_mul(v150).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v155 = (v149.leading_zeros() as u64);
			v157 = 64u32.wrapping_sub(((v155 as u32)));
			v158 = (v51 > a1);
			if v158 {
				v160 = v124.checked_div(4u64).unwrap_or(0);
				v168 = v160;
				break 'b16;
			} else {
				v166 = (((((v51 as u64)).wrapping_mul(v150)).wrapping_add(63u64)).checked_div(64u64).unwrap_or(0)).wrapping_add(1u64);
				v168 = v166;
				break 'b16;
			}
		}
		'b19: {
			if v158 {
				v170 = v124.checked_div(4u64).unwrap_or(0);
				v179 = v170;
				break 'b19;
			} else {
				v172 = (v51 as u64);
				v177 = v172.wrapping_mul(((v157 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v179 = v177;
				break 'b19;
			}
		}
		'b22: {
			v182 = v42.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v185 = ((((v53 as u64)).wrapping_sub(v144)).leading_zeros() as u64);
			v187 = 64u32.wrapping_sub(((v185 as u32)));
			v188 = (v55.leading_zeros() as u64);
			v191 = 7u32.wrapping_add(64u32.wrapping_sub(((v188 as u32))));
			v193 = v55.checked_div(64u64).unwrap_or(0).wrapping_add(2u64);
			v194 = (v182 as u64);
			v199 = v194.wrapping_mul(((v187 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v205 = v199.wrapping_add(v194.wrapping_mul(((v191 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v206 = v168.wrapping_add(v179);
			if ((v206 < v154)) {
				v211 = v206;
				break 'b22;
			} else {
				v211 = v154;
				break 'b22;
			}
		}
		'b25: {
			if ((v140 < v211)) {
				v216 = v140;
				break 'b25;
			} else {
				v216 = v211;
				break 'b25;
			}
		}
		'b28: {
			v217 = v193.wrapping_add(v205);
			if ((v217 < v216)) {
				v222 = v217;
				break 'b28;
			} else {
				v222 = v216;
				break 'b28;
			}
		}
		v223 = (fp as u64).wrapping_add(15360);
		v224 = v223.wrapping_add(0u64);
		v225 = v56.wrapping_add(0u64);
		core::ptr::copy((v225 as u64) as *const u8, (v224 as u64) as *mut u8, 88);
		v227 = v223.wrapping_add(96u64);
		core::ptr::copy((v64 as u64) as *const u8, (v227 as u64) as *mut u8, 64);
		(((v223.wrapping_add(88u64) as u64)) as *mut u8).write_unaligned((v63 as u8));
		(((v223.wrapping_add(160u64) as u64)) as *mut u32).write_unaligned(v148);
		(((v223.wrapping_add(164u64) as u64)) as *mut u32).write_unaligned(v157);
		(((v223.wrapping_add(168u64) as u64)) as *mut u32).write_unaligned(v187);
		(((v223.wrapping_add(172u64) as u64)) as *mut u32).write_unaligned(v191);
		(((v223.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v141);
		(((v223.wrapping_add(184u64) as u64)) as *mut i64).write_unaligned(v142);
		(((v223.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v154);
		(((v223.wrapping_add(200u64) as u64)) as *mut u64).write_unaligned(v168);
		(((v223.wrapping_add(208u64) as u64)) as *mut u64).write_unaligned(v179);
		(((v223.wrapping_add(216u64) as u64)) as *mut u64).write_unaligned(v193);
		(((v223.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v205);
		(((v223.wrapping_add(232u64) as u64)) as *mut u64).write_unaligned(v140);
		(((v223.wrapping_add(240u64) as u64)) as *mut u64).write_unaligned(v222);
		return ;
	}
}

/// `delta_group_scan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie47d6df83062879a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v35: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	'b4: {
		v0 = k;
		v8 = 0u32;
		if ((0u32 < a2)) {
			(v12, v13, v14) = (0u32, splat(v8 as u32), splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v15 = add_r(splat(v12 as u32), a3);
					v17 = clt_r(v15, splat(a2 as u32));
					v18 = and_r(v0, v17);
					v19 = bic_r(v0, v17);
					v21 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v15));
					v23 = add64(splat64(a0 as u64), cat_w(v21, R([vdupq_n_u32(0); 1])));
					v24 = ld_u32(base_on(&v18, 0u64.wrapping_add((a0 as u64))), ix_on(v18, v21), 1);
					v26 = bsl_r(v19, splat(0u32 as u32), bsl_r(v18, v24, v13));
					v27 = fla((fp as u64).wrapping_add(2560), 8);
					v28 = fla((fp as u64).wrapping_add(2816), 8);
					ib5fd447b4e1423c6(cx, fp.wrapping_add(3584), v0, v26, a3, a4, a5);
					v30 = fla((fp as u64).wrapping_add(6656), 8);
					cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(6656), &v0, 8);
					cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(2816), &v0, 8);
					v33 = any(&v18);
					if v33 {
						v39 = ld_u32(((fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words1(v21); stj_u32(v18, add_r(v14, v39), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v44 = fla((fp as u64).wrapping_add(2564), 8);
				v45 = ld_u32(((fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v46 = add_r(v14, v45);
				v47 = any(&v0);
				if v47 {
					v49 = v12.wrapping_add(a4);
					if v47 {
						if ((v49 < a2)) {
							(v12, v13, v14) = (v49, v26, v46);
							continue 'l3;
						} else {
							v35 = v46;
							break 'b4;
						}
					} else {
						v35 = v46;
						break 'b4;
					}
				} else {
					v35 = v46;
					break 'b4;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v35;
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4af664b7e1d2ddb(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i05f9cfd0e8c0e548(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4b5c9ec633560d8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v64: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v55: u32;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14080);
		iebc0905816ff92cb(cx, fp.wrapping_add(61440), v2, a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(80896);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 208);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		v20 = (((v14.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (((v14.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v23 = (fp as u64).wrapping_add(20736);
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = ifb8ac3a607b61b54(cx, fp.wrapping_add(61440), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(22784);
		ib6f89b729b1e0310(cx, fp.wrapping_add(61440), v2, v26, v22);
		v29 = (fp as u64).wrapping_add(64512);
		core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		core::ptr::copy((v27 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		v32 = (((v24 as u64)) as *const u32).read_unaligned();
		v33 = ifb8ac3a607b61b54(cx, fp.wrapping_add(61440), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(61440);
		core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v38 != 0u32)) {
			v64 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v43 = (((v34 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (fp as u64).wrapping_add(25088);
				i4ecfb7c77b3c6652(cx, fp.wrapping_add(61440), v2, v13);
				v48 = (fp as u64).wrapping_add(76800);
				core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 216);
				v50 = (((v46 as u64)) as *const u32).read_unaligned();
				v51 = (fp as u64).wrapping_add(32000);
				i4ecfb7c77b3c6652(cx, fp.wrapping_add(61440), v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v51 as u64) as *mut u8, 216);
				v55 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v56 = v50.wrapping_add(v55);
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v58 = (((v34 as u64)) as *const u64).read_unaligned();
				v60 = (((v58.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v61 = v56.wrapping_mul(v60);
				if ((v45 > v61)) {
					v68 = v45;
					break 'b6;
				} else {
					v68 = v61;
					break 'b6;
				}
			}
			'b9: {
				v69 = (fp as u64).wrapping_add(38912);
				i4ecfb7c77b3c6652(cx, fp.wrapping_add(61440), v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v72 = (((v69 as u64)) as *const u32).read_unaligned();
				v73 = (fp as u64).wrapping_add(45824);
				i6635f6501c7c0c50(cx, fp.wrapping_add(61440), v2, v13, v33);
				v75 = (fp as u64).wrapping_add(98304);
				core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 472);
				v78 = (((v73.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v80 = v72.wrapping_mul(v78.wrapping_add(1u32));
				if ((v68 > v80)) {
					v85 = v68;
					break 'b9;
				} else {
					v85 = v80;
					break 'b9;
				}
			}
			v86 = i224c20f21a38bc26(cx, fp.wrapping_add(61440), v2, v20);
			core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
			v88 = (((v34 as u64)) as *const u64).read_unaligned();
			v90 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v91 = v86.wrapping_mul(v90);
			if ((v85 > v91)) {
				v64 = v85;
				break 'b3;
			} else {
				v64 = v91;
				break 'b3;
			}
		}
	}
	return v64;
}

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4c39813bd728292(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v13: R<1>;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v49: bool;
	let mut v56: u32;
	let mut v57: u64;
	let mut v62: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v71: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v78: u32;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v95: u32;
	v2 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v17 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
	v20 = (fp as u64).wrapping_add(7424);
	v21 = (fp as u64).wrapping_add(9984);
	i96625400bcb5a3c6(cx, fp.wrapping_add(18432), v2, a0, v17);
	v23 = (fp as u64).wrapping_add(27136);
	core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 80);
	core::ptr::copy((v21 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
	v27 = (((v21.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v29 = (((v21.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v31 = (((v21.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v33 = (((v21.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v35, v36, v37, v38, v39, v40, v41) = (v31, v29, a1, 0u32, v27, v13, v33);
	'l1: loop {
		'b9: {
			'b4: {
				v42 = v35.wrapping_sub(v36);
				v43 = ibdf787f1c8a321eb(cx, fp.wrapping_add(18432), v2, v20);
				v44 = v42.wrapping_add(v43);
				if ((v37 < v44)) {
					break 'b4;
				} else {
					if ((v38.wrapping_add(1u32) == v19)) {
						break 'b4;
					} else {
						v56 = v37.wrapping_sub(v44);
						v57 = (fp as u64).wrapping_add(13312);
						i96625400bcb5a3c6(cx, fp.wrapping_add(18432), v2, a0, v41);
						core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 80);
						core::ptr::copy((v57 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
						v62 = (((v57.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
						v64 = (((v57.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v66 = (((v57.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v57.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						(v86, v87, v88, v89, v90, v91) = (v40, v66, v64, v56, v62, v68);
						break 'b9;
					}
				}
			}
			'b10: {
				(((a3 as u64)) as *mut u8).write_unaligned((((v37 >= v42)) as u8));
				v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
				if v49 {
					v71 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v74 = ie541f54b4e4366d6(cx, fp.wrapping_add(19968), v2, v39, 0u32, v71.wrapping_add(v37).wrapping_sub(v42), 1u32, 0u64);
					v76 = (((v74 as i64)) as u32);
					v80 = v76;
					break 'b10;
				} else {
					v78 = v36.wrapping_add(v37);
					v80 = v78;
					break 'b10;
				}
			}
			(((a2 as u64)) as *mut u32).write_unaligned(v80);
			v82 = (fp as u64).wrapping_add(15872);
			core::ptr::copy((v20 as u64) as *const u8, (v82 as u64) as *mut u8, 80);
			v84 = orr_r(v40, v2);
			(v86, v87, v88, v89, v90, v91) = (v84, v35, v36, v37, v39, v41);
			break 'b9;
		}
		v92 = bic_r(v2, v86);
		v93 = any(&v92);
		if v93 {
			v95 = v38.wrapping_add(1u32);
			if v93 {
				(v35, v36, v37, v38, v39, v40, v41) = (v87, v88, v89, v95, v90, v86, v91);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4cbf963ca044361(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v129: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v139: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v203: u32;
	let mut v184: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u32;
	let mut v189: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v196: u32;
	let mut v198: u32;
	let mut v200: bool;
	let mut v171: u32;
	let mut v182: u32;
	let mut v173: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v229: u32;
	let mut v298: u32;
	let mut v250: u32;
	let mut v251: u32;
	let mut v274: u32;
	let mut v238: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v266: u32;
	let mut v304: u32;
	let mut v258: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(25600), v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ibe6d247a837ab50d(cx, fp.wrapping_add(25600), v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = iac6657bd4d719089(cx, fp.wrapping_add(25600), v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v13, v110);
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				v116 = cne_r(v103, splat(0u32 as u32));
				v117 = and_r(v112, v116);
				v118 = orr_r(v111, v117);
				v119 = bic_r(v112, v118);
				v120 = any(&v119);
				if v120 {
					'b16: {
						v124 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v125 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25600), v119, v63, v124);
						v126 = ib39a0ed0eafff8b3(cx, fp.wrapping_add(25600), v119, v63, v80);
						if v120 {
							if ((0u32 < v126)) {
								(v129, v130, v131, v132, v133) = (0u32, 0u32, 0u32, 0u32, 0u32);
								'l17: loop {
									'b27: {
										v135 = 1200u32.wrapping_add(16u32.wrapping_mul(v129));
										v139 = (((v125.wrapping_add(((v135.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v143 = (((v125.wrapping_add(((v135.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v144 = v130.wrapping_add(v139);
										v147 = (((v125.wrapping_add(((v135 as u64))) as u64)) as *const u32).read_unaligned();
										v149 = v131.wrapping_add(v139.wrapping_mul(v147));
										if ((v139 > 0u32)) {
											v162 = (v143 & 65535u32);
											if ((v162 > v132)) {
												v168 = v162;
												break 'b27;
											} else {
												v168 = v132;
												break 'b27;
											}
										} else {
											v168 = v132;
											break 'b27;
										}
									}
									v171 = v133.wrapping_add(v139.wrapping_mul(v143.wrapping_shr(16u32 as u32)));
									if v120 {
										v173 = v129.wrapping_add(1u32);
										if v120 {
											if ((v173 < v126)) {
												(v129, v130, v131, v132, v133) = (v173, v144, v149, v168, v171);
												continue 'l17;
											} else {
												(v152, v153, v154, v155) = (v171, v144, v149, v168);
												break 'b16;
											}
										} else {
											(v152, v153, v154, v155) = (v171, v144, v149, v168);
											break 'b16;
										}
									} else {
										(v152, v153, v154, v155) = (v171, v144, v149, v168);
										break 'b16;
									}
								}
							} else {
								(v152, v153, v154, v155) = (0u32, 0u32, 0u32, 0u32);
								break 'b16;
							}
						} else {
							(v152, v153, v154, v155) = (0u32, 0u32, 0u32, 0u32);
							break 'b16;
						}
					}
					'b24: {
						if v120 {
							v203 = 2u32.wrapping_mul(v152);
							if ((16u32 < v203)) {
								v181 = 16u32;
								'l28: loop {
									v182 = v181.wrapping_mul(2u32);
									if v120 {
										if ((v182 < v203)) {
											v181 = v182;
											continue 'l28;
										} else {
											v184 = v182;
											break 'b24;
										}
									} else {
										v184 = v182;
										break 'b24;
									}
								}
							} else {
								v184 = 16u32;
								break 'b24;
							}
						} else {
							v184 = 16u32;
							break 'b24;
						}
					}
					v187 = 1200u32.wrapping_add(16u32.wrapping_mul(v126)).wrapping_add(7u32);
					v188 = (!7u32);
					v189 = (v187 & v188);
					v191 = v189.wrapping_add(8u32.wrapping_mul(v184));
					v192 = 4u32.wrapping_mul(v153);
					v193 = v191.wrapping_add(v192);
					v196 = (v193.wrapping_add(v192).wrapping_add(7u32) & v188);
					v198 = v196.wrapping_add(4u32.wrapping_mul(v154));
					v200 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25600), v119, v88, 10u32, ((v198 as u64)));
					if ((!v200)) {
						return ;
					} else {
						if v120 {
							'b47: {
								if v120 {
									if ((0u32 < v126)) {
										(v218, v219, v220) = (0u32, 0u32, v196);
										'l48: loop {
											'b58: {
												v222 = 1200u32.wrapping_add(16u32.wrapping_mul(v218));
												v224 = v125.wrapping_add(((v222 as u64)));
												v225 = (((v224 as u64)) as *const u32).read_unaligned();
												v229 = (((v125.wrapping_add(((v222.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												(((v224 as u64)) as *mut u32).write_unaligned(v219);
												if v120 {
													if ((0u32 < v229)) {
														(v238, v239, v240) = (v219, v220, 0u32);
														'l60: loop {
															(((v125.wrapping_add(((v191.wrapping_add(4u32.wrapping_mul(v238)) as u64))) as u64)) as *mut u32).write_unaligned(v239);
															v246 = v238.wrapping_add(1u32);
															v248 = v239.wrapping_add(4u32.wrapping_mul(v225));
															if v120 {
																v258 = v240.wrapping_add(1u32);
																if v120 {
																	if ((v258 < v229)) {
																		(v238, v239, v240) = (v246, v248, v258);
																		continue 'l60;
																	} else {
																		(v250, v251) = (v246, v248);
																		break 'b58;
																	}
																} else {
																	(v250, v251) = (v246, v248);
																	break 'b58;
																}
															} else {
																(v250, v251) = (v246, v248);
																break 'b58;
															}
														}
													} else {
														(v250, v251) = (v219, v220);
														break 'b58;
													}
												} else {
													(v250, v251) = (v219, v220);
													break 'b58;
												}
											}
											if v120 {
												v266 = v218.wrapping_add(1u32);
												if v120 {
													if ((v266 < v126)) {
														(v218, v219, v220) = (v266, v250, v251);
														continue 'l48;
													} else {
														break 'b47;
													}
												} else {
													break 'b47;
												}
											} else {
												break 'b47;
											}
										}
									} else {
										break 'b47;
									}
								} else {
									break 'b47;
								}
							}
							'b55: {
								if v120 {
									v298 = 2u32.wrapping_mul(v184);
									if ((0u32 < v298)) {
										v274 = 0u32;
										'l59: loop {
											(((v125.wrapping_add(((v189.wrapping_add(4u32.wrapping_mul(v274)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
											if v120 {
												v304 = v274.wrapping_add(1u32);
												if v120 {
													if ((v304 < v298)) {
														v274 = v304;
														continue 'l59;
													} else {
														break 'b55;
													}
												} else {
													break 'b55;
												}
											} else {
												break 'b55;
											}
										}
									} else {
										break 'b55;
									}
								} else {
									break 'b55;
								}
							}
							(((v125.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v126);
							(((v125.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(v153);
							(((v125.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(v155);
							(((v125.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(v184);
							(((v125.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v189);
							(((v125.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned(v191);
							(((v125.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned(v193);
							(((v125.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned(v198);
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
		}
	}
}

/// `replace_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4d2efd253b113c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u32, a6: u64, a7: u64) {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v38: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v39: bool;
	let mut v45: bool;
	let mut v47: bool;
	let mut v50: bool;
	let mut v52: u32;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v81: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v99: R<1>;
	let mut v102: u64;
	let mut v103: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v122: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v157: u32;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v207: u32;
	'b3: {
		v3 = k;
		v12 = 0u32;
		v19 = (((a1 as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v28 = (v19 as u32);
		v29 = (v21 != 0u32);
		if v29 {
			v38 = 0u32;
			break 'b3;
		} else {
			v33 = (((a2.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v35 = (((a2.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v33 < v35)) {
				v38 = v33;
				break 'b3;
			} else {
				v38 = v35;
				break 'b3;
			}
		}
	}
	'b8: {
		v39 = (v23 != 0u32);
		if v39 {
			v45 = v39;
			break 'b8;
		} else {
			v45 = v29;
			break 'b8;
		}
	}
	'b11: {
		if v45 {
			v47 = (v28 != 4294967295u32);
			v50 = v47;
			break 'b11;
		} else {
			v50 = v45;
			break 'b11;
		}
	}
	'b14: {
		if v50 {
			v52 = i9571face6fa5f726(cx, fp.wrapping_add(11776), v3, a0, v28);
			v55 = v52;
			break 'b14;
		} else {
			v55 = 0u32;
			break 'b14;
		}
	}
	(v57, v58, v59) = (v3, a4, splat(0u32 as u32));
	'l15: loop {
		'b20: {
			v60 = any(&v57);
			if v60 {
				v63 = clt_r(v58, splat(v55 as u32));
				v64 = and_r(v57, v63);
				v65 = any(&v64);
				if v65 {
					v68 = ie1e162d1ee0acdc0(cx, fp.wrapping_add(11776), v64, a0, v28, v58, a2, v25, v21, 0u64, splat(0u32 as u32));
					v70 = bsl_r(v64, add_r(v59, v68), v59);
					if v65 {
						v73 = add_r(v58, splat(a5 as u32));
						(v57, v58, v59) = (v64, v73, v70);
						continue 'l15;
					} else {
						(v76, v77, v78) = (v3, a4, v70);
						break 'b20;
					}
				} else {
					(v76, v77, v78) = (v3, a4, v59);
					break 'b20;
				}
			} else {
				(v76, v77, v78) = (v3, a4, v59);
				break 'b20;
			}
		}
		'l20: loop {
			'b27: {
				v79 = any(&v76);
				if v79 {
					v89 = clt_r(v77, splat(v38 as u32));
					v90 = and_r(v76, v89);
					v91 = any(&v90);
					if v91 {
						v94 = i8740c0f290901136(cx, fp.wrapping_add(11776), v90, a0, v28, a2, v77, v25, v27, 0u64, splat(0u32 as u32));
						v96 = bsl_r(v90, add_r(v78, v94), v78);
						if v91 {
							v99 = add_r(v77, splat(a5 as u32));
							(v76, v77, v78) = (v90, v99, v96);
							continue 'l20;
						} else {
							v81 = v96;
							break 'b27;
						}
					} else {
						v81 = v78;
						break 'b27;
					}
				} else {
					v81 = v78;
					break 'b27;
				}
			}
			'b32: {
				v82 = i7bfe87804f6dac94(cx, fp.wrapping_add(11776), v3, v81, a4, a5, a6);
				v84 = ceq_r(a4, splat(0u32 as u32));
				v85 = and_r(v3, v84);
				v86 = any(&v85);
				if v86 {
					v102 = a7.wrapping_add(0u64);
					v103 = ib575f023f39a1ef9(cx, fp.wrapping_add(11776), v85, a3, v82);
					(((v102 as u64)) as *mut u32).write_unaligned(v103);
					break 'b32;
				} else {
					break 'b32;
				}
			}
			'b36: {
				v109 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v55)) {
					(v112, v113, v114) = (0u32, splat(v12 as u32), splat(0u32 as u32));
					'l35: loop {
						'b41: {
							v115 = add_r(splat(v112 as u32), a4);
							v117 = clt_r(v115, splat(v55 as u32));
							v118 = and_r(v3, v117);
							v119 = bic_r(v3, v117);
							v120 = any(&v118);
							if v120 {
								v127 = i3f29e8e1c35b7ef6(cx, fp.wrapping_add(11776), v118, a0, v28, v115, a2, v25, v21, 0u64, 0u32);
								v128 = bsl_r(v118, v127, v113);
								v131 = v128;
								break 'b41;
							} else {
								v131 = v113;
								break 'b41;
							}
						}
						'b47: {
							v132 = bsl_r(v119, splat(0u32 as u32), v131);
							v133 = fla((fp as u64).wrapping_add(10496), 8);
							v134 = fla((fp as u64).wrapping_add(10752), 8);
							ib5fd447b4e1423c6(cx, fp.wrapping_add(11776), v3, v132, a4, a5, a6);
							v136 = fla((fp as u64).wrapping_add(14848), 8);
							cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(14848), &v3, 8);
							cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(10752), &v3, 8);
							v139 = cne_r(v132, splat(0u32 as u32));
							v142 = and_r(v139, splat(if ((v109 != 4294967295u32)) { u32::MAX } else { 0 }));
							v143 = and_r(v3, v142);
							v144 = any(&v143);
							if v144 {
								v146 = add_r(splat(v109 as u32), v114);
								v147 = ld_u32(((fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
								v149 = ie1e162d1ee0acdc0(cx, fp.wrapping_add(11776), v143, a0, v28, v115, a2, v25, v21, a3, add_r(v146, v147));
								break 'b47;
							} else {
								break 'b47;
							}
						}
						v152 = fla((fp as u64).wrapping_add(10500), 8);
						v153 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
						v154 = add_r(v114, v153);
						v155 = any(&v3);
						if v155 {
							v157 = v112.wrapping_add(a5);
							if v155 {
								if ((v157 < v55)) {
									(v112, v113, v114) = (v157, v132, v154);
									continue 'l35;
								} else {
									v122 = v154;
									break 'b36;
								}
							} else {
								v122 = v154;
								break 'b36;
							}
						} else {
							v122 = v154;
							break 'b36;
						}
					}
				} else {
					v122 = splat(0u32 as u32);
					break 'b36;
				}
			}
			if ((0u32 < v38)) {
				(v165, v166, v167) = (0u32, splat(v12 as u32), v122);
				'l42: loop {
					'b48: {
						v168 = add_r(splat(v165 as u32), a4);
						v170 = clt_r(v168, splat(v38 as u32));
						v171 = and_r(v3, v170);
						v172 = bic_r(v3, v170);
						v173 = any(&v171);
						if v173 {
							v177 = if575ad464aa4f7a9(cx, fp.wrapping_add(11776), v171, a0, v28, a2, v168, v25, v27, 0u64, 0u32);
							v178 = bsl_r(v171, v177, v166);
							v181 = v178;
							break 'b48;
						} else {
							v181 = v166;
							break 'b48;
						}
					}
					'b55: {
						v182 = bsl_r(v172, splat(0u32 as u32), v181);
						v183 = fla((fp as u64).wrapping_add(10496), 8);
						v184 = fla((fp as u64).wrapping_add(10752), 8);
						ib5fd447b4e1423c6(cx, fp.wrapping_add(11776), v3, v182, a4, a5, a6);
						v186 = fla((fp as u64).wrapping_add(14848), 8);
						cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(14848), &v3, 8);
						cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(10752), &v3, 8);
						v189 = cne_r(v182, splat(0u32 as u32));
						v192 = and_r(v189, splat(if ((v109 != 4294967295u32)) { u32::MAX } else { 0 }));
						v193 = and_r(v3, v192);
						v194 = any(&v193);
						if v194 {
							v196 = add_r(splat(v109 as u32), v167);
							v197 = ld_u32(((fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
							v199 = i8740c0f290901136(cx, fp.wrapping_add(11776), v193, a0, v28, a2, v168, v25, v27, a3, add_r(v196, v197));
							break 'b55;
						} else {
							break 'b55;
						}
					}
					v202 = fla((fp as u64).wrapping_add(10500), 8);
					v203 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
					v204 = add_r(v167, v203);
					v205 = any(&v3);
					if v205 {
						v207 = v165.wrapping_add(a5);
						if v205 {
							if ((v207 < v38)) {
								(v165, v166, v167) = (v207, v182, v204);
								continue 'l42;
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

/// `wave_source_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie52b5fb7ca9d8b21(cx: Cx) {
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
	ia74434f4653cbbdc(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie541f54b4e4366d6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> u64 {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: u64;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i1133eb7e5d7c1c0f(cx, fp.wrapping_add(8704), v3, a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = 0u64;
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i1133eb7e5d7c1c0f(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5476085756f5b80(cx: Cx) {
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
	i10c343d83167ff8c(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5e23a3582fff5cb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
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
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = if9e647d021cb9534(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie60047aa7c4ebe3a(cx: Cx) {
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
	ic4f904e33ba95cc4(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6a2d2bae01233a8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: R<1>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 15] as u32);
			v38 = (words1(v13)[first(&v36) & 15] as u32);
			v39 = (words1(a2)[first(&v36) & 15] as u32);
			v40 = i7bc32eeab165f8c6(cx, fp.wrapping_add(3072), v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `semi_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6b5ed1f54fc8b1d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	'b3: {
		v2 = k;
		v26 = fla((fp as u64).wrapping_add(0), 4);
		v27 = (fp as u64).wrapping_add(0);
		v29 = add64(v26, splat64(a4.wrapping_sub(v27) as u64));
		v11 = i03cfb6331baedeca(cx, fp.wrapping_add(7168), v2, a0, a1, a2, true, a3, a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i03cfb6331baedeca(cx, fp.wrapping_add(7168), v14, a0, a1, a2, false, a3, a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6eebd05aa8ca113(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u32;
	let mut v35: u32;
	let mut v37: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v69: u32;
	let mut v51: bool;
	let mut v65: u64;
	let mut v66: u32;
	'b4: {
		v1 = k;
		v16 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = v16.wrapping_add(8u32.wrapping_mul(a3));
		v19 = i6f4b73abca4242f9(cx, fp.wrapping_add(4096), v1, a0, v18, 0u32, 4u32);
		v20 = (v19 as u32);
		v21 = i6f4b73abca4242f9(cx, fp.wrapping_add(4096), v1, a0, v18, 4u32, 4u32);
		v22 = (v21 as u32);
		v24 = 4u32.wrapping_mul(a4.checked_div(1024u32).unwrap_or(0));
		v25 = i6f4b73abca4242f9(cx, fp.wrapping_add(4096), v1, a0, v20, v24, 4u32);
		v26 = (v25 as u32);
		v28 = i6f4b73abca4242f9(cx, fp.wrapping_add(4096), v1, a0, v20, v24.wrapping_add(4u32), 4u32);
		v29 = (v28 as u32);
		if ((v26 < v29)) {
			(v32, v33) = (v26, v29);
			'l3: loop {
				'b9: {
					v35 = v32.wrapping_add(v33).wrapping_shr(1u32 as u32);
					v37 = i6f4b73abca4242f9(cx, fp.wrapping_add(4096), v1, a0, v22, 8u32.wrapping_mul(v35), 4u32);
					if ((((v37 as u32)) < a4)) {
						v46 = v35.wrapping_add(1u32);
						(v49, v50) = (v46, v33);
						break 'b9;
					} else {
						(v49, v50) = (v32, v35);
						break 'b9;
					}
				}
				v51 = any(&v1);
				if v51 {
					if ((v49 < v50)) {
						(v32, v33) = (v49, v50);
						continue 'l3;
					} else {
						v41 = v49;
						break 'b4;
					}
				} else {
					v41 = v49;
					break 'b4;
				}
			}
		} else {
			v41 = v26;
			break 'b4;
		}
	}
	'b12: {
		if ((v41 < v29)) {
			v58 = 8u32.wrapping_mul(v41);
			v59 = i6f4b73abca4242f9(cx, fp.wrapping_add(4096), v1, a0, v22, v58, 4u32);
			if ((((v59 as u32)) == a4)) {
				v65 = i6f4b73abca4242f9(cx, fp.wrapping_add(4096), v1, a0, v22, v58.wrapping_add(4u32), 4u32);
				v66 = (v65 as u32);
				v69 = v66;
				break 'b12;
			} else {
				v69 = 0u32;
				break 'b12;
			}
		} else {
			v69 = 0u32;
			break 'b12;
		}
	}
	return v69;
}

/// `wv_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6f652c52938f131(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v16: u32;
	let mut v18: u64;
	let mut v24: i64;
	let mut v37: bool;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: u32;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v78: u64;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v111: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v408: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: u32;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v265: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v354: R<1>;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v372: bool;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v378: u32;
	let mut v379: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v18 = 0u64;
	v24 = 0i64;
	v37 = false;
	v38 = (((a3 as u64)) as *const u64).read_unaligned();
	v40 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v41 = a4.wrapping_add(324u64);
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	v46 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v42 as u32), a5), splat(0u32 as u32))));
	v49 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v46), 1);
	v51 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v53 = add_r(splat(v51 as u32), mul_r(splat(4u32 as u32), v49));
	v56 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v53), 1);
	v57 = add_r(v56, splat(24u32 as u32));
	v60 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v57), 1);
	v61 = (fp as u64).wrapping_add(8704);
	v62 = (fp as u64).wrapping_add(35072);
	core::ptr::copy((a0 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v64 = v62.wrapping_add(200u64);
	core::ptr::copy((a3 as u64) as *const u8, (v64 as u64) as *mut u8, 48);
	v66 = (fp as u64).wrapping_add(43008);
	v67 = v66.wrapping_add(0u64);
	v68 = v62.wrapping_add(0u64);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v70 = v66.wrapping_add(200u64);
	core::ptr::copy((v64 as u64) as *const u8, (v70 as u64) as *mut u8, 48);
	(((v66.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v66.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v66.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(a4);
	v78 = (fp as u64).wrapping_add(16640);
	core::ptr::copy((v66 as u64) as *const u8, (v78 as u64) as *mut u8, 248);
	core::ptr::copy((v78 as u64) as *const u8, (v61 as u64) as *mut u8, 248);
	(v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108) = (v5, 0u32, splat(v16 as u32), splat(if v37 { u32::MAX } else { 0 }), v13, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v37 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v18 as u64), splat(v16 as u32), splat64(v24 as u64), splat64(v18 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v109 = any(&v82);
			if v109 {
				v115 = clt_r(splat(v83 as u32), v60);
				v116 = and_r(v82, v115);
				v117 = any(&v116);
				if v117 {
					'b11: {
						v120 = i87f6cc60ea8e3fa5(cx, fp.wrapping_add(27136), v116, a1, v49, v83);
						v122 = add64(splat64(a1 as u64), cat_w(v120, R([vdupq_n_u32(0); 1])));
						v123 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v116, v120), 1);
						v124 = bsl_r(v116, v123, v84);
						v125 = ceq_r(v124, splat(6u32 as u32));
						v128 = bsl_r(v116, orr_r(v125, ceq_r(v124, splat(8u32 as u32))), v85);
						v129 = v128;
						v130 = and_r(v116, v129);
						v131 = orr_r(v86, v130);
						v132 = bic_r(v116, v131);
						v133 = any(&v132);
						if v133 {
							'b12: {
								v136 = add_r(v120, splat(24u32 as u32));
								v138 = add64(splat64(a1 as u64), cat_w(v136, R([vdupq_n_u32(0); 1])));
								v139 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v132, v136), 1);
								v140 = bsl_r(v132, v139, v87);
								v141 = ceq_r(v140, splat(4294967295u32 as u32));
								v142 = v141;
								v143 = bic_r(v132, v142);
								v144 = any(&v143);
								if v144 {
									v170 = add_r(v120, splat(12u32 as u32));
									v173 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v143, v170), 1);
									v175 = bsl_r(v143, and_r(v173, splat(255u32 as u32)), v88);
									v177 = bsl_r(v143, cne_r(v175, splat(255u32 as u32)), v141);
									(v180, v181) = (v177, v175);
									break 'b12;
								} else {
									(v180, v181) = (v141, v88);
									break 'b12;
								}
							}
							'b17: {
								v182 = v180;
								v183 = bic_r(v132, v182);
								v184 = any(&v183);
								if v184 {
									v186 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v183, v120), 1);
									v187 = bsl_r(v183, v186, v89);
									v189 = bsl_r(v183, ceq_r(v187, splat(7u32 as u32)), v180);
									(v192, v193) = (v189, v187);
									break 'b17;
								} else {
									(v192, v193) = (v180, v89);
									break 'b17;
								}
							}
							v194 = v192;
							v195 = and_r(v132, v194);
							v196 = bic_r(v132, v195);
							v197 = any(&v196);
							if v197 {
								'b22: {
									v199 = add_r(v120, splat(4u32 as u32));
									v202 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v196, v199), 1);
									v203 = bsl_r(v196, v202, v90);
									v204 = i6405bd7a2efff219(cx, fp.wrapping_add(27136), v196, a2, v203);
									v205 = ceq_r(v204, splat(4294967295u32 as u32));
									v206 = v205;
									v207 = bic_r(v196, v206);
									v208 = any(&v207);
									if v208 {
										v214 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v204), splat(4u32 as u32))));
										v217 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v207, v214), 1);
										v218 = bsl_r(v207, v217, v91);
										v220 = bsl_r(v207, ceq_r(v218, splat(4294967295u32 as u32)), v205);
										(v223, v224) = (v220, v218);
										break 'b22;
									} else {
										(v223, v224) = (v205, v91);
										break 'b22;
									}
								}
								'b25: {
									v225 = v223;
									v226 = bic_r(v196, v225);
									v227 = any(&v226);
									if v227 {
										v232 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v204), splat(4u32 as u32))));
										v235 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v226, v232), 1);
										v236 = bsl_r(v226, v235, v92);
										v238 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v241 = add_r(add_r(splat(v238 as u32), mul_r(splat(128u32 as u32), v236)), splat(8u32 as u32));
										v244 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v226, v241), 1);
										v246 = bsl_r(v226, cne_r(v244, splat(0u32 as u32)), v93);
										v248 = bsl_r(v226, ceq_r(v246, R([vdupq_n_u32(0); 1])), v223);
										(v251, v252, v253) = (v248, v236, v246);
										break 'b25;
									} else {
										(v251, v252, v253) = (v223, v92, v93);
										break 'b25;
									}
								}
								v254 = v251;
								v255 = and_r(v196, v254);
								v256 = orr_r(v195, v255);
								v257 = bic_r(v196, v131);
								v258 = bic_r(v257, v256);
								v259 = any(&v258);
								if v259 {
									'b30: {
										v261 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v258, v136), 1);
										v262 = bsl_r(v258, v261, v94);
										v263 = add_r(splat(4u32 as u32), v262);
										v264 = (((v41 as u64)) as *const u32).read_unaligned();
										v265 = bsl_r(v258, splat(v264 as u32), v95);
										v270 = bsl_r(v258, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v265, a5), v263))), v96);
										v273 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v258, v270), 1);
										v274 = add_r(v120, splat(12u32 as u32));
										v276 = add64(splat64(a1 as u64), cat_w(v274, R([vdupq_n_u32(0); 1])));
										v277 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v258, v274), 1);
										v280 = bsl_r(v258, and_r(R(core::array::from_fn(|r| vshlq_u32(v277.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v97);
										v282 = ceq_r(v280, splat(2u32 as u32));
										v283 = and_r(v258, v282);
										v284 = bic_r(v258, v282);
										v285 = any(&v283);
										if v285 {
											v288 = i8a8052c027275942(cx, fp.wrapping_add(27136), v283, a2, a3, v204);
											v289 = bsl_r(v283, v288, v98);
											v292 = v289;
											break 'b30;
										} else {
											v292 = v98;
											break 'b30;
										}
									}
									'b33: {
										v293 = bsl_r(v284, splat(4294967295u32 as u32), v292);
										v294 = ceq_r(v293, splat(4294967295u32 as u32));
										v297 = and_r(v294, cne_r(and_r(v273, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v298 = v297;
										v299 = and_r(v258, v298);
										v300 = any(&v299);
										if v300 {
											v302 = icf13d2d5054a47b9(cx, fp.wrapping_add(27136), v299, a2, a3, v204);
											v304 = bsl_r(v299, cne_r(v302, splat(4294967295u32 as u32)), v297);
											v307 = v304;
											break 'b33;
										} else {
											v307 = v297;
											break 'b33;
										}
									}
									'b36: {
										v308 = v307;
										v309 = and_r(v258, v308);
										v310 = bic_r(v258, v308);
										v311 = any(&v309);
										if v311 {
											v313 = icf13d2d5054a47b9(cx, fp.wrapping_add(27136), v309, a2, a3, v204);
											v314 = icf13d2d5054a47b9(cx, fp.wrapping_add(27136), v309, a2, a3, v204);
											v315 = add_r(splat(v40 as u32), v314);
											v319 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v309, v315), 4);
											v320 = ib79f82d60b64de57(cx, fp.wrapping_add(35328), v309, a0, v319);
											v321 = bsl_w(v309, v320, v99);
											v323 = lda_u32(add64(v321, splat64(344u64 as u64)), v309);
											v324 = bsl_r(v309, v323, v100);
											v326 = if05fbbc1c4ae4214(cx, fp.wrapping_add(27136), v309, a0, a3, v313, v273, sub_r(v324, splat(1u32 as u32)));
											v327 = bsl_w(v309, v326, v101);
											(v330, v331, v332) = (v327, v321, v324);
											break 'b36;
										} else {
											(v330, v331, v332) = (v101, v99, v100);
											break 'b36;
										}
									}
									'b41: {
										v333 = any(&v310);
										if v333 {
											'b42: {
												v336 = cne_r(v293, splat(4294967295u32 as u32));
												v337 = and_r(v310, v336);
												v338 = bic_r(v310, v336);
												v339 = any(&v337);
												if v339 {
													v354 = add_r(splat(v40 as u32), v293);
													v358 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v337, v354), 4);
													v359 = ib79f82d60b64de57(cx, fp.wrapping_add(35328), v337, a0, v358);
													v360 = bsl_w(v337, v359, v102);
													v362 = lda_u32(add64(v360, splat64(344u64 as u64)), v337);
													v363 = bsl_r(v337, v362, v103);
													v365 = ibf86343aaae0c354(cx, fp.wrapping_add(27136), v337, v360, v273, sub_r(v363, splat(1u32 as u32)));
													v366 = bsl_w(v337, v365, v330);
													(v369, v370, v371) = (v366, v360, v363);
													break 'b42;
												} else {
													(v369, v370, v371) = (v330, v102, v103);
													break 'b42;
												}
											}
											v372 = any(&v338);
											if v372 {
												v374 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v338, v274), 1);
												v377 = bsl_r(v338, and_r(R(core::array::from_fn(|r| vshlq_u32(v374.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v104);
												v378 = (((v41 as u64)) as *const u32).read_unaligned();
												v379 = bsl_r(v338, splat(v378 as u32), v105);
												v384 = bsl_r(v338, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v379, a5), splat(2u32 as u32)))), v106);
												v387 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v338, v384), 1);
												v389 = iffe804554919a6ca(cx, fp.wrapping_add(27136), v338, v61, a5, v204, v377, v387);
												v393 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v204), splat(1u32 as u32))));
												v396 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v338, v393), 1);
												v397 = bsl_r(v338, v396, v107);
												v398 = sub_r(v397, splat(1u32 as u32));
												v399 = iba872d9382e8d1f0(cx, fp.wrapping_add(36864), v338, a0, v389, v273);
												v400 = fla((fp as u64).wrapping_add(33536), 80);
												i0fb6a01d49108bcc(cx, fp.wrapping_add(36864), v338, a0, v399);
												v402 = fla((fp as u64).wrapping_add(45568), 80);
												cpyb((fp as u64).wrapping_add(33536), (fp as u64).wrapping_add(45568), &v338, 80);
												v404 = i2d34457fe18b1ecb(cx, fp.wrapping_add(36864), v338, v400, v273, v398);
												v405 = bsl_w(v338, v404, v369);
												(v342, v343, v344, v345, v346, v347, v348) = (v405, v370, v371, v377, v379, v384, v397);
												break 'b41;
											} else {
												(v342, v343, v344, v345, v346, v347, v348) = (v369, v370, v371, v104, v105, v106, v107);
												break 'b41;
											}
										} else {
											(v342, v343, v344, v345, v346, v347, v348) = (v330, v102, v103, v104, v105, v106, v107);
											break 'b41;
										}
									}
									v350 = lt64s(v108, v342);
									v351 = and_r(v258, v350);
									v352 = bsl_w(v351, v342, v108);
									(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v140, v181, v193, v203, v224, v252, v253, v262, v265, v270, v280, v293, v331, v332, v342, v343, v344, v345, v346, v347, v348, v352);
									break 'b11;
								} else {
									(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v140, v181, v193, v203, v224, v252, v253, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108);
									break 'b11;
								}
							} else {
								(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v140, v181, v193, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108);
								break 'b11;
							}
						} else {
							(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108);
							break 'b11;
						}
					}
					if v133 {
						v408 = v83.wrapping_add(1u32);
						(v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108) = (v132, v408, v124, v128, v131, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168);
						continue 'l1;
					} else {
						v111 = v168;
						break 'b6;
					}
				} else {
					v111 = v108;
					break 'b6;
				}
			} else {
				v111 = v108;
				break 'b6;
			}
		}
		return add64(v111, splat64((1i64 as i64) as u64));
	}
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie73af9389a430fc5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v23: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v48: u32;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v38: R<1>;
	let mut v77: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v105: u64;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v116: u32;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v134: R<2>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v148: bool;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v174: u32;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v150: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v171: u32;
	v8 = k;
	v12 = 0u32;
	v13 = R([vdupq_n_u32(0); 1]);
	v23 = false;
	v24 = i7d4546119fbb177d(cx, fp.wrapping_add(4096), v8, a0, a1);
	v25 = add64(v24, splat64(432u64 as u64));
	v27 = lda_u32(add64(v25, splat64(24u64 as u64)), v8);
	(v29, v30, v31, v32, v33) = (v8, 0u32, splat(v12 as u32), v13, splat(if v23 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v29);
			if v34 {
				v42 = clt_r(splat(v30 as u32), v27);
				v43 = and_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v48 = 64u32.wrapping_add(v30.wrapping_mul(16u32));
					v52 = lda_u32(add64(v25, splat64(((v48.wrapping_add(4u32) as u64)) as u64)), v43);
					v57 = lda_u64(add64(v24, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v30)) as u64)) as u64)), v43);
					v60 = lda_u32(add64(v25, splat64(((v48 as u64)) as u64)), v43);
					v62 = cne_r(and_r(v60, splat(16u32 as u32)), splat(0u32 as u32));
					v63 = v62;
					v64 = and_r(v43, v63);
					v65 = add64(a0, splat64(300u64 as u64));
					v66 = lda_u32(v65, v64);
					v68 = and_r(v62, ceq_r(v52, v66));
					v70 = and_r(v68, ne64(v57, splat64(0u64 as u64)));
					(v73, v74, v75, v76) = (v43, 0u32, v70, v31);
					'l7: loop {
						'b12: {
							v77 = any(&v73);
							if v77 {
								v91 = and_r(clt_r(splat(v74 as u32), v52), v75);
								v92 = and_r(v73, v91);
								v93 = any(&v92);
								if v93 {
									v100 = lda_u8(add64(v25, splat64(((v48.wrapping_add(8u32).wrapping_add(v74) as u64)) as u64)), v92);
									v101 = v100;
									v103 = lda_u64(add64(a0, splat64(280u64 as u64)), v92);
									v105 = (4u32.wrapping_mul(v74) as u64);
									v109 = bsl_r(v92, and_r((lo::<1, 2>(shr64(v103, (v105 as u32) % 64))), splat(15u32 as u32)), v76);
									v111 = bsl_r(v92, ceq_r(v101, v109), v75);
									v112 = bic_r(v92, v32);
									v113 = any(&v112);
									if v113 {
										v116 = v74.wrapping_add(1u32);
										(v73, v74, v75, v76) = (v112, v116, v111, v109);
										continue 'l7;
									} else {
										(v79, v80) = (v111, v109);
										break 'b12;
									}
								} else {
									(v79, v80) = (v75, v76);
									break 'b12;
								}
							} else {
								(v79, v80) = (v75, v76);
								break 'b12;
							}
						}
						'b19: {
							v81 = bic_r(v43, v32);
							v83 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
							v84 = and_r(v81, v83);
							v85 = bic_r(v81, v84);
							v86 = bic_r(v85, v32);
							v87 = any(&v86);
							if v87 {
								'b21: {
									v119 = i9a4c4e55725ac993(cx, fp.wrapping_add(4096), v86, a0, 0u32);
									v120 = lda_u32(v65, v86);
									v122 = cgt_r(v120, splat(1u32 as u32));
									v123 = and_r(v86, v122);
									v124 = any(&v123);
									if v124 {
										(v145, v146, v147) = (v123, 0u32, splat64(2611923443488327891u64 as u64));
										'l20: loop {
											'b28: {
												v148 = any(&v145);
												if v148 {
													v156 = lda_u32(v65, v145);
													v158 = clt_r(splat(v146 as u32), v156);
													v159 = and_r(v145, v158);
													v160 = any(&v159);
													if v160 {
														v163 = i9a4c4e55725ac993(cx, fp.wrapping_add(4096), v159, a0, v146);
														v165 = ia88dd10efad12d2e(cx, fp.wrapping_add(4096), v159, 0u64, 0u32, v147, v163);
														v166 = bsl_w(v159, v165, v147);
														v167 = bic_r(v159, v32);
														v168 = any(&v167);
														if v168 {
															v171 = v146.wrapping_add(1u32);
															(v145, v146, v147) = (v167, v171, v166);
															continue 'l20;
														} else {
															v150 = v166;
															break 'b28;
														}
													} else {
														v150 = v147;
														break 'b28;
													}
												} else {
													v150 = v147;
													break 'b28;
												}
											}
											v151 = bic_r(v123, v32);
											v152 = if271b9791f786c01(cx, fp.wrapping_add(4096), v151, 0u64, 0u32, v150, 24301u64);
											v154 = bsl_w(v151, v152, v119);
											v134 = v154;
											break 'b21;
										}
									} else {
										v134 = v119;
										break 'b21;
									}
								}
								v135 = lo::<1, 2>(v57);
								v137 = i9adbae628bffef8b(cx, fp.wrapping_add(4096), v86, 0u64, 0u32, v134);
								v138 = i59c4b76ea03583da(cx, fp.wrapping_add(4096), v86, v24, v135, v137);
								v140 = ceq_r(v138, splat(0u32 as u32));
								v141 = and_r(v86, v140);
								v142 = bsl_r(v141, splat(if false { u32::MAX } else { 0 }), v33);
								v143 = orr_r(v32, v141);
								(v127, v128) = (v143, v142);
								break 'b19;
							} else {
								(v127, v128) = (v32, v33);
								break 'b19;
							}
						}
						v129 = bic_r(v43, v127);
						v130 = any(&v129);
						if v130 {
							v174 = v30.wrapping_add(1u32);
							(v29, v30, v31, v32, v33) = (v129, v174, v80, v127, v128);
							continue 'l1;
						} else {
							(v36, v37) = (v127, v128);
							break 'b6;
						}
					}
				} else {
					(v36, v37) = (v32, v33);
					break 'b6;
				}
			} else {
				(v36, v37) = (v32, v33);
				break 'b6;
			}
		}
		v38 = bic_r(v8, v36);
		return bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
	}
}

/// `order_passes_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie74631bfda73070b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: u32;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(30208), v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ibe6d247a837ab50d(cx, fp.wrapping_add(30208), v4, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = iac6657bd4d719089(cx, fp.wrapping_add(30208), v4, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v4, v95);
			v97 = bic_r(v4, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 144);
				v101 = fla((fp as u64).wrapping_add(24576), 144);
				ia1bb2792c5311216(cx, fp.wrapping_add(30208), v97, v48, v62, v65);
				v103 = fla((fp as u64).wrapping_add(44544), 144);
				cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(44544), &v97, 144);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(24576), &v97, 144);
				v107 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(108u64)) as *const u8, iota(0), 144);
				v109 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v111 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v112 = ifb8ac3a607b61b54(cx, fp.wrapping_add(30208), v97, v48, v111);
				v113 = i572424a6c4b87f35(cx, fp.wrapping_add(30208), v97, v100);
				v114 = i6f1171dd19c5c5d6(cx, fp.wrapping_add(30208), v97, v100);
				v115 = (((fp as u64).wrapping_add(24576).wrapping_add(128u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
				v116 = (words1(v113)[first(&v97) & 15] as u32);
				v117 = (words1(v114)[first(&v97) & 15] as u32);
				v118 = (((fp as u64).wrapping_add(24576).wrapping_add(108u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
				id21f80dc782b972f(cx, fp.wrapping_add(30208), v97, v100, v112, v115, v112, v116, v117, v118, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_px_code`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7619e888419b6f8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v37: bool;
	let mut v35: bool;
	let mut v67: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v54: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v76: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v100: u32;
	'b3: {
		v2 = k;
		v22 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(((v22.wrapping_add(4u32.wrapping_mul(a3)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = i7896aaca1c2df671(cx, fp.wrapping_add(3072), v2, a0, v27, a4);
		v31 = (((a0.wrapping_add(((v28 as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (v31 == 6u32);
		if v32 {
			v37 = v32;
			break 'b3;
		} else {
			v35 = (v31 == 8u32);
			v37 = v35;
			break 'b3;
		}
	}
	'b6: {
		if v37 {
			v67 = 0u32;
			break 'b6;
		} else {
			v42 = a0.wrapping_add(((v28.wrapping_add(12u32) as u64)));
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			if ((((v43 & 255u32)) != 255u32)) {
				v67 = 0u32;
				break 'b6;
			} else {
				if ((v31 == 7u32)) {
					v67 = 0u32;
					break 'b6;
				} else {
					if ((v31 == 5u32)) {
						v67 = 0u32;
						break 'b6;
					} else {
						v54 = (((v42 as u64)) as *const u32).read_unaligned();
						if ((((v54.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v67 = 0u32;
							break 'b6;
						} else {
							v63 = (((a0.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v64 = i889e68b74ceac600(cx, fp.wrapping_add(3072), v2, a1, v63);
							if ((v64 == 4294967295u32)) {
								v67 = 0u32;
								break 'b6;
							} else {
								v76 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v64).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v76 == 4294967295u32)) {
									v67 = 0u32;
									break 'b6;
								} else {
									if ((v76.checked_div(8u32).unwrap_or(0) != a2)) {
										v67 = 0u32;
										break 'b6;
									} else {
										v85 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v91 = (((a1.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v76)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v91 != 0u32)))) {
											v67 = 0u32;
											break 'b6;
										} else {
											v96 = v76.checked_rem(8u32).unwrap_or(0);
											v97 = i4ade4f615a3f7d28(cx, fp.wrapping_add(3072), v2, a0, v28);
											v100 = ((v96 | v97.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v67 = v100;
											break 'b6;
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
	return v67;
}


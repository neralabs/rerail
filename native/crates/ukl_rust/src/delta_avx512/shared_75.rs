//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb74ba879dcca8e6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(38912), v5);
	v53 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v53 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = if762121b01fc084b(cx, fp.wrapping_add(38912), v5, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = id2ad57e00e046617(cx, fp.wrapping_add(38912), v5, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(19968), 216);
				v103 = fla((fp as u64).wrapping_add(26880), 216);
				ia79373be6656b8de(cx, fp.wrapping_add(38912), v99, v50, v64, v67, true);
				v105 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v99, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(58880), &v99, 216);
				v109 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v110 = v64.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = icf4e1a1928d3c175(cx, fp.wrapping_add(38912), v99, v50, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				ib2cf00c6ea2fdc93(cx, fp.wrapping_add(38912), v99, v112, v109);
				v115 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v99, 64);
				v118 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v120 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v121 = (((v110 as u64)) as *const u32).read_unaligned();
				v122 = icf4e1a1928d3c175(cx, fp.wrapping_add(38912), v99, v50, v121);
				v123 = i878d51aaa7f4b304(cx, fp.wrapping_add(38912), v99, v102, v109, v90);
				sta_u32_o(add64(v118, cat_w(add_r(v120, mul_r(splat(4u32 as u32), v123)), R([vdupq_n_u32(0); 1]))), v99, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb7b9a293100fd50(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `consolidate_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb924c9962142c87(cx: Cx) {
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
	i94097474f1c4d1ec(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebbbf6edc5d0af49(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(40u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = ie85f29fed64149d9(cx, fp.wrapping_add(1536), v0, v14, v15, v16, a2);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = ie85f29fed64149d9(cx, fp.wrapping_add(1536), v0, v18, v15, v19, a1);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = i9f378b0484a5d204(cx, fp.wrapping_add(0), v0, v7, a1, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `sk_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebdf4770a2620d0a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64) -> R<1> {
	let mut v8: R<1>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v71: u32;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v103: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v197: R<2>;
	let mut v206: R<1>;
	let mut v207: u64;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v212: bool;
	let mut v204: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v180: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v426: u64;
	let mut v431: R<1>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v277: R<1>;
	let mut v278: u64;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v283: bool;
	let mut v275: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v346: R<1>;
	let mut v347: u64;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v327: u64;
	let mut v351: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v259: u64;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v407: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v388: R<2>;
	let mut v392: u64;
	'b5: {
		v8 = k;
		v24 = fla((fp as u64).wrapping_add(1024), 24);
		stj_u64(v8, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(1024)).wrapping_add(j as u64 * 24)) as *mut u8);
		v26 = fla((fp as u64).wrapping_add(1032), 24);
		stj_u32(v8, a1, |j| (((fp as u64).wrapping_add(1032)).wrapping_add(j as u64 * 24)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(1036), 24);
		stj_u32(v8, a2, |j| (((fp as u64).wrapping_add(1036)).wrapping_add(j as u64 * 24)) as *mut u8);
		v30 = fla((fp as u64).wrapping_add(1040), 24);
		stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1040)).wrapping_add(j as u64 * 24)) as *mut u8);
		v32 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(5632), v8, v24);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(5632), v37, v24);
				v41 = v40;
				v42 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v37, v24);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(5632), v37, v24);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v37, v24);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<1, 2>(eor_r(v83, sub64(R([vdupq_n_u32(0); 2]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 2]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v37, v24);
			v105 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 1]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(splat64(v146 as u64), v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v157, v24);
										v162 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v157, v24);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v180 = v146.wrapping_add(1u64);
											(v145, v146, v147, v148) = (v176, v180, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v184 = ceq_r(v41, splat(1u32 as u32));
							v185 = and_r(v126, v184);
							v186 = bic_r(v126, v184);
							v187 = any(&v185);
							if v187 {
								v197 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v185, v24);
								(v206, v207, v208, v209, v210, v211) = (v185, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v212 = any(&v206);
										if v212 {
											v221 = lt64(splat64(v207 as u64), v104);
											v222 = v221;
											v223 = and_r(v206, v222);
											v224 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v226 = and_r(v221, v224);
											v227 = and_r(v206, v226);
											v228 = any(&v227);
											if v228 {
												'b62: {
													v231 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v227, v24);
													v233 = bsl_w(v227, add64(v208, v231), v208);
													v234 = (v207 > 0u64);
													if v234 {
														v238 = bsl_r(v227, eq64(v231, splat64(0u64 as u64)), splat(if v234 { u32::MAX } else { 0 }));
														v241 = v238;
														break 'b62;
													} else {
														v241 = splat(if v234 { u32::MAX } else { 0 });
														break 'b62;
													}
												}
												'b74: {
													v244 = orr_r(v241, ge64(v233, splat64(4096u64 as u64)));
													v245 = and_r(v227, v244);
													v246 = bsl_r(v245, splat(if false { u32::MAX } else { 0 }), v209);
													v247 = orr_r(v210, v245);
													v248 = bic_r(v227, v247);
													v249 = any(&v248);
													if v249 {
														v251 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v248, v24);
														v254 = bsl_w(v248, add64(v211, mul64(v251, v251)), v211);
														v257 = v254;
														break 'b74;
													} else {
														v257 = v211;
														break 'b74;
													}
												}
												if v249 {
													v259 = v207.wrapping_add(1u64);
													(v206, v207, v208, v209, v210, v211) = (v248, v259, v233, v246, v247, v257);
													continue 'l41;
												} else {
													(v214, v215, v216) = (v247, v246, v257);
													break 'b55;
												}
											} else {
												(v214, v215, v216) = (v210, v209, v211);
												break 'b55;
											}
										} else {
											(v214, v215, v216) = (v210, v209, v211);
											break 'b55;
										}
									}
									v217 = bic_r(v185, v214);
									v219 = bsl_w(v217, v104, v140);
									(v200, v201, v202, v203) = (v215, v214, v219, v216);
									break 'b42;
								}
							} else {
								(v200, v201, v202, v203) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v204 = any(&v186);
						if v204 {
							'b61: {
								v263 = ceq_r(v41, splat(2u32 as u32));
								v264 = and_r(v186, v263);
								v265 = bic_r(v186, v263);
								v266 = any(&v264);
								if v266 {
									(v277, v278, v279, v280, v281, v282) = (v264, 0u64, v200, v201, v202, v203);
									'l60: loop {
										'b71: {
											v283 = any(&v277);
											if v283 {
												v296 = lt64(splat64(v278 as u64), v104);
												v297 = v296;
												v298 = and_r(v277, v297);
												v299 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v301 = and_r(v296, v299);
												v302 = and_r(v277, v301);
												v303 = any(&v302);
												if v303 {
													v306 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v302, v24);
													v307 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v302, v24);
													v309 = ge64(v306, splat64(4294967296u64 as u64));
													v310 = and_r(v302, v309);
													v311 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), v279);
													v312 = orr_r(v280, v310);
													v313 = bic_r(v302, v312);
													v315 = lt64(splat64(0u64 as u64), v307);
													v316 = and_r(v313, v315);
													v320 = bsl_w(v316, add64(v281, splat64(1u64 as u64)), v281);
													v323 = bsl_w(v316, add64(v282, mul64(v307, v307)), v282);
													v324 = any(&v313);
													if v324 {
														v327 = v278.wrapping_add(1u64);
														(v277, v278, v279, v280, v281, v282) = (v313, v327, v311, v312, v320, v323);
														continue 'l60;
													} else {
														(v285, v286, v287, v288) = (v312, v311, v320, v323);
														break 'b71;
													}
												} else {
													(v285, v286, v287, v288) = (v280, v279, v281, v282);
													break 'b71;
												}
											} else {
												(v285, v286, v287, v288) = (v280, v279, v281, v282);
												break 'b71;
											}
										}
										v289 = bic_r(v264, v285);
										v291 = lt64(splat64(1024u64 as u64), v104);
										v292 = and_r(v289, v291);
										v293 = bsl_r(v292, splat(if false { u32::MAX } else { 0 }), v286);
										v294 = orr_r(v285, v292);
										(v271, v272, v273, v274) = (v293, v294, v287, v288);
										break 'b61;
									}
								} else {
									(v271, v272, v273, v274) = (v200, v201, v202, v203);
									break 'b61;
								}
							}
							v275 = any(&v265);
							if v275 {
								'b78: {
									v331 = ceq_r(v41, splat(3u32 as u32));
									v332 = and_r(v265, v331);
									v333 = bic_r(v265, v331);
									v334 = any(&v332);
									if v334 {
										(v346, v347, v348, v349, v350) = (v332, 0u64, splat64(0u64 as u64), v271, v272);
										'l77: loop {
											'b85: {
												v351 = any(&v346);
												if v351 {
													v358 = lt64(splat64(v347 as u64), v104);
													v359 = v358;
													v360 = and_r(v346, v359);
													v361 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v363 = and_r(v358, v361);
													v364 = and_r(v346, v363);
													v365 = any(&v364);
													if v365 {
														'b90: {
															v368 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v364, v24);
															v370 = bsl_w(v364, add64(v348, v368), v348);
															v371 = (v347 > 0u64);
															if v371 {
																v375 = bsl_r(v364, eq64(v368, splat64(0u64 as u64)), splat(if v371 { u32::MAX } else { 0 }));
																v378 = v375;
																break 'b90;
															} else {
																v378 = splat(if v371 { u32::MAX } else { 0 });
																break 'b90;
															}
														}
														'b93: {
															v381 = orr_r(v378, ge64(v370, splat64(8192u64 as u64)));
															v382 = and_r(v364, v381);
															v383 = bsl_r(v382, splat(if false { u32::MAX } else { 0 }), v349);
															v384 = orr_r(v350, v382);
															v385 = bic_r(v364, v384);
															v386 = any(&v385);
															if v386 {
																v388 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v385, v24);
																break 'b93;
															} else {
																break 'b93;
															}
														}
														if v386 {
															v392 = v347.wrapping_add(1u64);
															(v346, v347, v348, v349, v350) = (v385, v392, v370, v383, v384);
															continue 'l77;
														} else {
															(v353, v354) = (v384, v383);
															break 'b85;
														}
													} else {
														(v353, v354) = (v350, v349);
														break 'b85;
													}
												} else {
													(v353, v354) = (v350, v349);
													break 'b85;
												}
											}
											v355 = bic_r(v332, v353);
											v356 = any(&v355);
											if v356 {
												v395 = i93d39850c4802631(cx, fp.wrapping_add(5632), v355, v66, v67, v42);
												v397 = bsl_w(v355, v395, v273);
												v398 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(5632), v355, v42, v42);
												v400 = lt64(v103, v42);
												v401 = bic_r(v355, v400);
												v403 = lt64(v398, v103);
												v404 = bic_r(v401, v403);
												v407 = bsl_w(v355, bsl_w(v401, bsl_w(v404, v103, v398), v42), v274);
												(v339, v340, v341, v342) = (v354, v353, v397, v407);
												break 'b78;
											} else {
												(v339, v340, v341, v342) = (v354, v353, v273, v274);
												break 'b78;
											}
										}
									} else {
										(v339, v340, v341, v342) = (v271, v272, v273, v274);
										break 'b78;
									}
								}
								v343 = bsl_r(v333, splat(if false { u32::MAX } else { 0 }), v339);
								v344 = orr_r(v340, v333);
								(v190, v191, v192, v193) = (v344, v343, v341, v342);
								break 'b38;
							} else {
								(v190, v191, v192, v193) = (v272, v271, v273, v274);
								break 'b38;
							}
						} else {
							(v190, v191, v192, v193) = (v201, v200, v202, v203);
							break 'b38;
						}
					} else {
						(v190, v191, v192, v193) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v194 = bic_r(v110, v190);
				v195 = any(&v194);
				if v195 {
					v410 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v411 = ceq_r(v410, R([vdupq_n_u32(0); 1]));
					v412 = v411;
					v413 = bic_r(v194, v412);
					v414 = ld_u32(((fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
					v417 = orr_r(v411, cne_r(v414, a2));
					v418 = and_r(v194, v417);
					v419 = bsl_r(v418, splat(if false { u32::MAX } else { 0 }), v191);
					v420 = orr_r(v190, v418);
					v421 = bic_r(v194, v420);
					v422 = any(&v421);
					if v422 {
						(((a3 as u64)) as *mut u64).write_unaligned((l64(v42)[last(&v421)] as u64));
						v426 = a3.wrapping_add(8u64);
						(((v426 as u64)) as *mut u64).write_unaligned((l64(v192)[last(&v421)] as u64));
						(((a3.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned((l64(v193)[last(&v421)] as u64));
						v431 = bsl_r(v421, splat(if true { u32::MAX } else { 0 }), v419);
						v45 = v431;
						break 'b5;
					} else {
						v45 = v419;
						break 'b5;
					}
				} else {
					v45 = v191;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebf145cb4b7e0191(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v6: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = i02fd7ca20066cd41(cx, fp.wrapping_add(1536), v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `chains_finish`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebf3933477d2d448(cx: Cx) {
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
	i83a7647a9fba48a6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `member_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec040d928d7ae760(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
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
					v30 = iac621a96c7b7eb0d(cx, fp.wrapping_add(6144), v22, a0, a1, a3);
					v32 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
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
					v38 = i260139bd295d9842(cx, fp.wrapping_add(6144), v23, a0, a2, a3);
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
			v26 = ide320cdf9c9a97fa(cx, fp.wrapping_add(0), v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `merge_rowsout_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec422c5ed52e0e00(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v221: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v144: u64;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: u64;
	let mut v171: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v192: u32;
	let mut v197: u32;
	let mut v194: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v195: u32;
	let mut v214: R<2>;
	let mut v216: R<2>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(90112), v6);
	v59 = (fp as u64).wrapping_add(107008);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = if762121b01fc084b(cx, fp.wrapping_add(90112), v6, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = id2ad57e00e046617(cx, fp.wrapping_add(90112), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(16u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = (fp as u64).wrapping_add(19968);
					v109 = (fp as u64).wrapping_add(26880);
					i26cf2f84b2f47a66(cx, fp.wrapping_add(90112), v105, v56, v70, v73, false);
					v111 = (fp as u64).wrapping_add(110080);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					core::ptr::copy((v111 as u64) as *const u8, (v108 as u64) as *mut u8, 216);
					v115 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v117 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v118 = (fp as u64).wrapping_add(33792);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = icf4e1a1928d3c175(cx, fp.wrapping_add(90112), v105, v56, v120);
					v122 = (fp as u64).wrapping_add(35840);
					ib6f89b729b1e0310(cx, fp.wrapping_add(90112), v105, v121, v117);
					v124 = (fp as u64).wrapping_add(93184);
					core::ptr::copy((v124 as u64) as *const u8, (v118 as u64) as *mut u8, 64);
					v127 = (((v119 as u64)) as *const u32).read_unaligned();
					v128 = icf4e1a1928d3c175(cx, fp.wrapping_add(90112), v105, v56, v127);
					v129 = fla((fp as u64).wrapping_add(38144), 4);
					v221 = (fp as u64).wrapping_add(38144);
					v131 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v132 = icf4e1a1928d3c175(cx, fp.wrapping_add(90112), v105, v56, v131);
					v133 = (fp as u64).wrapping_add(90112);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v135 = (((v133 as u64)) as *const u64).read_unaligned();
					v137 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v138 = fla((fp as u64).wrapping_add(41472), 4);
					icfbbf9e5a8c5c5d4(cx, fp.wrapping_add(90112), v105, v132, v108, v137);
					v140 = fla((fp as u64).wrapping_add(116224), 4);
					cpyw((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(116224), &v105, 104);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v144 = (((v133 as u64)) as *const u64).read_unaligned();
					v146 = (((v144.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v148 = clt_r(v96, splat(v146 as u32));
					v149 = and_r(v105, v148);
					v150 = any(&v149);
					if v150 {
						i21e3db2be135dcbe(cx, fp.wrapping_add(90112), v149, v108, v118, v96);
						iaef8aeea51ebb284(cx, fp.wrapping_add(90112), v149, v108, v118, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v157 = fla((fp as u64).wrapping_add(44800), 216);
					ie910b696f65a9074(cx, fp.wrapping_add(90112), v105, v108);
					v159 = fla((fp as u64).wrapping_add(105984), 216);
					cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(105984), &v105, 216);
					v161 = ld_u32(((fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
					v162 = fla((fp as u64).wrapping_add(51712), 216);
					ie910b696f65a9074(cx, fp.wrapping_add(90112), v105, v108);
					cpyb((fp as u64).wrapping_add(51712), (fp as u64).wrapping_add(105984), &v105, 216);
					v166 = ld_u32(((fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v167 = add_r(v161, v166);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v169 = (((v133 as u64)) as *const u64).read_unaligned();
					v171 = (((v169.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v174 = clt_r(v96, mul_r(v167, splat(v171 as u32)));
					v175 = and_r(v105, v174);
					v176 = any(&v175);
					if v176 {
						v178 = fla((fp as u64).wrapping_add(58624), 480);
						i283d85b2855b3bcd(cx, fp.wrapping_add(90112), v175, v108, v128);
						v180 = fla((fp as u64).wrapping_add(127488), 480);
						cpyb((fp as u64).wrapping_add(58624), (fp as u64).wrapping_add(127488), &v175, 480);
						ied1b5b05752fa60f(cx, fp.wrapping_add(90112), v175, splat64(v128 as u64), v221, v178, v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b20: {
					v185 = i224c20f21a38bc26(cx, fp.wrapping_add(90112), v105, v115);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v187 = (((v133 as u64)) as *const u64).read_unaligned();
					v189 = (((v187.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v192 = v189.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v106 {
						if ((1u32 < v192)) {
							v194 = 1u32;
							'l21: loop {
								v195 = v194.wrapping_mul(2u32);
								if v106 {
									if ((v195 < v192)) {
										v194 = v195;
										continue 'l21;
									} else {
										v197 = v195;
										break 'b20;
									}
								} else {
									v197 = v195;
									break 'b20;
								}
							}
						} else {
							v197 = 1u32;
							break 'b20;
						}
					} else {
						v197 = 1u32;
						break 'b20;
					}
				}
				v200 = clt_r(v96, splat(v185.wrapping_mul(v197) as u32));
				v201 = and_r(v105, v200);
				v202 = any(&v201);
				if v202 {
					v214 = fla((fp as u64).wrapping_add(73984), 480);
					i283d85b2855b3bcd(cx, fp.wrapping_add(90112), v201, v108, v128);
					v216 = fla((fp as u64).wrapping_add(127488), 480);
					cpyb((fp as u64).wrapping_add(73984), (fp as u64).wrapping_add(127488), &v201, 480);
					i69aec58866d0d132(cx, fp.wrapping_add(90112), v201, splat64(v108 as u64), splat64(v128 as u64), v214, v96);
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

/// `ic_data`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec448a3eff235e95(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i235bd4e8db1c3139(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec638bb1dfd0aa44(cx: Cx) {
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
	i9dd8b26f007c76bc(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `i128_min`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec68bfd5ae54a94e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64) {
	let mut v0: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v41 = fla((fp as u64).wrapping_add(0), 4);
	v42 = (fp as u64).wrapping_add(0);
	v43 = a1.wrapping_sub(v42);
	v44 = add64(v41, splat64(v43 as u64));
	v5 = add64(v44, splat64(256u64 as u64));
	v6 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v7 = add64(a0, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v13 = lda_u64(v7, v11);
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v18 = lda_u64(a0, v16);
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v29 = lda_u64(v7, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((fp as u64).wrapping_add(4096), 16);
	stj_u64(v0, v27, |j| (((fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v0, v30, |j| (((fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(1024), 4);
	v38 = fla((fp as u64).wrapping_add(1536), 16);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(4096), &v0, 16);
	return ;
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec742e59b75f5cc1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v127: u64;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v122: R<1>;
	v1 = k;
	v24 = (l64(a0)[first(&v1) & 15] as u64);
	v26 = eq64(a0, splat64(v24 as u64));
	v27 = bic_r(v1, v26);
	v28 = any(&v27);
	if v28 {
		'b7: {
			v31 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v32 = v31;
			v33 = and_r(v1, v32);
			v34 = add64(a0, splat64(36u64 as u64));
			v35 = (a1 as u64);
			v36 = v35.wrapping_mul(4u64);
			v37 = add64(v34, splat64(v36 as u64));
			v38 = lda_u32(v37, v33);
			v41 = and_r(v31, cne_r(v38, splat(4294967295u32 as u32)));
			v42 = and_r(v1, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v47 = fla((fp as u64).wrapping_add(3328), 4);
					zrow((fp as u64).wrapping_add(3328), &v42, 36);
					{ let v = splat(3u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v50 = fla((fp as u64).wrapping_add(3456), 4);
					{ let v = splat(6u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v52 = fla((fp as u64).wrapping_add(3584), 4);
					{ let v = splat(6u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v54 = fla((fp as u64).wrapping_add(3712), 4);
					{ let v = splat(3u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v56 = fla((fp as u64).wrapping_add(3840), 4);
					{ let v = splat(3u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v58 = fla((fp as u64).wrapping_add(3968), 4);
					{ let v = splat(3u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v60 = fla((fp as u64).wrapping_add(4096), 4);
					{ let v = splat(2u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v62 = fla((fp as u64).wrapping_add(4224), 4);
					{ let v = splat(2u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v64 = fla((fp as u64).wrapping_add(4352), 4);
					{ let v = splat(6u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v127 = v36.wrapping_shl(5u64 as u32);
					v67 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v127 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
					v68 = add64(a0, splat64(72u64 as u64));
					v70 = add64(v68, splat64(v35.wrapping_mul(8u64) as u64));
					v71 = lda_u64(v70, v42);
					v72 = lda_u32(v37, v42);
					ic4f3c2be2243b9ca(cx, fp.wrapping_add(3072), v42, v71, v72, splat(0u32 as u32), a2);
					v74 = lda_u64(v70, v42);
					v75 = lda_u32(v37, v42);
					ic4f3c2be2243b9ca(cx, fp.wrapping_add(3072), v42, v74, v75, splat(1u32 as u32), a3);
					v78 = cgt_r(v67, splat(2u32 as u32));
					v79 = and_r(v42, v78);
					v80 = any(&v79);
					if v80 {
						v88 = lda_u64(v70, v79);
						v89 = lda_u32(v37, v79);
						ic4f3c2be2243b9ca(cx, fp.wrapping_add(3072), v79, v88, v89, splat(2u32 as u32), a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					v94 = cgt_r(v67, splat(3u32 as u32));
					v95 = and_r(v42, v94);
					v96 = any(&v95);
					if v96 {
						v98 = lda_u64(v70, v95);
						v99 = lda_u32(v37, v95);
						ic4f3c2be2243b9ca(cx, fp.wrapping_add(3072), v95, v98, v99, splat(3u32 as u32), a5);
						v101 = lda_u64(v70, v95);
						v102 = lda_u32(v37, v95);
						ic4f3c2be2243b9ca(cx, fp.wrapping_add(3072), v95, v101, v102, splat(4u32 as u32), a6);
						v104 = lda_u64(v70, v95);
						v105 = lda_u32(v37, v95);
						ic4f3c2be2243b9ca(cx, fp.wrapping_add(3072), v95, v104, v105, splat(5u32 as u32), a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v109 = lda_u64(v70, v42);
				v110 = lda_u32(v37, v42);
				v112 = lda_u32(add64(a0, splat64(148u64 as u64)), v42);
				v114 = lda_u64_o(add64(v109, splat64(600u64 as u64)), v42);
				sta_u32_o(add64(v109, add64(v114, cat_w(mul_r(splat(4u32 as u32), v110), R([vdupq_n_u32(0); 1])))), v42, v112);
				id87dac3ae7fb1ff1(cx, fp.wrapping_add(4608), v42, v109, v110, v112);
				v122 = lda_u32(v37, v42);
				sta_u32(v37, v42, add_r(v122, splat(1u32 as u32)));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v83 = add64(a0, splat64(v36 as u64));
		v84 = lda_u32(v83, v1);
		sta_u32(v83, v1, add_r(v84, splat(1u32 as u32)));
		return ;
	} else {
		if0df86184881d7c1(cx, fp.wrapping_add(0), v1, v24, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieca228bcf710578b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = if748fb97547ba4e9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i37c35e2594783700(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied1b0d6b6ba39404(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 15] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i4667f93b8adff843(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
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
				v49 = ifab3d4f53752bffc(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i87e2cd454c062a41(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied1b5b05752fa60f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v67 = fla((fp as u64).wrapping_add(0), 4);
		v68 = (fp as u64).wrapping_add(0);
		v69 = a1.wrapping_sub(v68);
		v70 = add64(v67, splat64(v69 as u64));
		v15 = fla((fp as u64).wrapping_add(3584), 480);
		cpy(at((fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v1, 480);
		v17 = fla((fp as u64).wrapping_add(3804), 480);
		v18 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
		v19 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(v18); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v20 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v69 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v69 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
		v22 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v69 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r))));
		v26 = add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 1])));
		v27 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
		v28 = cge_r(v19, v27);
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((fp as u64).wrapping_add(20224), 480);
			cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(3584), &v30, 480);
			v35 = i0d4daac7b98816d6(cx, fp.wrapping_add(36352), v30, a0, v33, v19);
			v39 = lda_u32_o(add64(a0, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v30);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = add64(v15, splat64(232u64 as u64));
			v50 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
			v51 = bsl_r(v46, { let w0 = words1(a3); let w1 = words1(v50); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v52 = add64(v15, splat64(56u64 as u64));
			v53 = cat_w(v19, R([vdupq_n_u32(0); 1]));
			v55 = add64(v52, mul64(v53, splat64(32u64 as u64)));
			v56 = add64(v15, splat64(16u64 as u64));
			v59 = lda_u32_o(add64(v56, mul64(v53, splat64(4u64 as u64))), v46);
			v60 = i1ada77ccc23b115f(cx, fp.wrapping_add(19968), v46, v49, v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	sta_u64_o(v26, v1, v64);
	return ;
}

/// `delta_group_scan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied252890742b825a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v32: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v13 = add_r(splat(v11 as u32), a3);
					v15 = clt_r(v13, splat(a2 as u32));
					v16 = and_r(v0, v15);
					v17 = bic_r(v0, v15);
					v19 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v13));
					v21 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
					v22 = ld_u32(base_on(&v16, 0u64.wrapping_add((a0 as u64))), ix_on(v16, v19), 1);
					v23 = bsl_r(v17, splat(0u32 as u32), v22);
					v24 = fla((fp as u64).wrapping_add(2560), 8);
					v25 = fla((fp as u64).wrapping_add(2816), 4);
					ic347739698bbe823(cx, fp.wrapping_add(3584), v0, v23, a3, a4, a5);
					v27 = fla((fp as u64).wrapping_add(6656), 8);
					cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(6656), &v0, 8);
					v30 = any(&v16);
					if v30 {
						v36 = ld_u32(((fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words1(v19); stj_u32(v16, add_r(v12, v36), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v41 = fla((fp as u64).wrapping_add(2564), 8);
				v42 = ld_u32(((fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v43 = add_r(v12, v42);
				v44 = any(&v0);
				if v44 {
					v46 = v11.wrapping_add(a4);
					if v44 {
						if ((v46 < a2)) {
							(v11, v12) = (v46, v43);
							continue 'l3;
						} else {
							v32 = v43;
							break 'b4;
						}
					} else {
						v32 = v43;
						break 'b4;
					}
				} else {
					v32 = v43;
					break 'b4;
				}
			}
		} else {
			v32 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v32;
}

/// `square_map_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied2c285c873a7729(cx: Cx) {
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
	i6ddf405f41d02ab9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied4c3711386f62f3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v67: bool;
	let mut v93: bool;
	let mut v69: u32;
	let mut v87: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v83: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v97: u32;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v111: bool;
	let mut v100: bool;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: i64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v103: bool;
	let mut v106: bool;
	let mut v162: u32;
	let mut v126: i64;
	let mut v143: u32;
	let mut v139: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u64;
	let mut v141: i64;
	let mut v158: bool;
	let mut v159: R<1>;
	let mut v135: i64;
	let mut v137: u64;
	let mut v149: u32;
	let mut v152: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = icf4e1a1928d3c175(cx, fp.wrapping_add(4096), v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v12, v22);
			'l3: loop {
				'b7: {
					v33 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v37 = (((v24.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v42 = (((v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64))) as u64)) as *const u64).read_unaligned();
					v45 = (((v24.wrapping_add(((v33 as u64))) as u64)) as *const u32).read_unaligned();
					v47 = (((v45 & 16u32)) != 0u32);
					if v47 {
						v57 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v58 = (v37 == v57);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v47;
						break 'b7;
					}
				}
				'b10: {
					if v61 {
						v63 = (v42 != 0u64);
						v66 = v63;
						break 'b10;
					} else {
						v66 = v61;
						break 'b10;
					}
				}
				'b13: {
					v67 = (0u32 < v37);
					if v67 {
						v93 = v66;
						break 'b13;
					} else {
						v93 = v67;
						break 'b13;
					}
				}
				'b17: {
					if v93 {
						v69 = 0u32;
						'l16: loop {
							v74 = (((v24.wrapping_add(((v33.wrapping_add(8u32).wrapping_add(v69) as u64))) as u64)) as *const u8).read_unaligned();
							v75 = (v74 as u32);
							v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v83 = (v75 == ((((v77.wrapping_shr(((4u32.wrapping_mul(v69) as u64)) as u32) as u32)) & 15u32)));
							v84 = bic_r(v8, v30);
							v85 = any(&v84);
							if v85 {
								v97 = v69.wrapping_add(1u32);
								if v85 {
									'b33: {
										v100 = (v97 < v37);
										if v100 {
											v103 = if any(&v84) { v83 } else { v100 };
											v106 = v103;
											break 'b33;
										} else {
											v106 = v100;
											break 'b33;
										}
									}
									if v106 {
										v69 = v97;
										continue 'l16;
									} else {
										v87 = v83;
										break 'b17;
									}
								} else {
									v87 = v83;
									break 'b17;
								}
							} else {
								v87 = v83;
								break 'b17;
							}
						}
					} else {
						v87 = v66;
						break 'b17;
					}
				}
				'b24: {
					v88 = bic_r(v8, v30);
					if ((!v87)) {
						(v113, v114) = (v30, v31);
						break 'b24;
					} else {
						v111 = any(&v88);
						if v111 {
							'b38: {
								v118 = ifb0ebf1c9554a379(cx, fp.wrapping_add(4096), v88, a0, 0u32);
								v119 = a0.wrapping_add(304u64);
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								if ((v120 > 1u32)) {
									'b45: {
										if v111 {
											v143 = (((v119 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v143)) {
												(v133, v134) = (2611923443488327891u64, 0u32);
												'l48: loop {
													v135 = ifb0ebf1c9554a379(cx, fp.wrapping_add(4096), v88, a0, v134);
													v137 = if2ef533121e3cbef(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, v133, ((v135 as u64)));
													if v111 {
														v149 = v134.wrapping_add(1u32);
														if v111 {
															v152 = (((v119 as u64)) as *const u32).read_unaligned();
															if ((v149 < v152)) {
																(v133, v134) = (v137, v149);
																continue 'l48;
															} else {
																v139 = v137;
																break 'b45;
															}
														} else {
															v139 = v137;
															break 'b45;
														}
													} else {
														v139 = v137;
														break 'b45;
													}
												}
											} else {
												v139 = 2611923443488327891u64;
												break 'b45;
											}
										} else {
											v139 = 2611923443488327891u64;
											break 'b45;
										}
									}
									v140 = if2ef533121e3cbef(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, v139, 24301u64);
									v141 = (v140 as i64);
									v126 = v141;
									break 'b38;
								} else {
									v126 = v118;
									break 'b38;
								}
							}
							v127 = (v42 as u32);
							v129 = i0a21ec77b25a2f12(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, ((v126 as u64)));
							v130 = i33826cc5bcf28977(cx, fp.wrapping_add(4096), v88, v23, v127, v129);
							if ((v130 == 0u32)) {
								v158 = if any(&v88) { false } else { v31 };
								v159 = orr_r(v30, v88);
								(v113, v114) = (v159, v158);
								break 'b24;
							} else {
								(v113, v114) = (v30, v31);
								break 'b24;
							}
						} else {
							(v113, v114) = (v30, v31);
							break 'b24;
						}
					}
				}
				v115 = bic_r(v8, v113);
				v116 = any(&v115);
				if v116 {
					v162 = v29.wrapping_add(1u32);
					if v116 {
						if ((v162 < v26)) {
							(v29, v30, v31) = (v162, v113, v114);
							continue 'l3;
						} else {
							(v49, v50) = (v113, v114);
							break 'b4;
						}
					} else {
						(v49, v50) = (v113, v114);
						break 'b4;
					}
				} else {
					(v49, v50) = (v113, v114);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v12, v22);
			break 'b4;
		}
	}
	v51 = bic_r(v8, v49);
	return (if any(&v51) { true } else { v50 });
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied5b564c62defbae(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v57, v63);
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
								v134 = a2.wrapping_add(((v78.wrapping_mul(v47) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = (fp as u64).wrapping_add(28672);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v139 = (((v134 as u64)) as *const u64).read_unaligned();
								v141 = icf4e1a1928d3c175(cx, fp.wrapping_add(35328), v108, v137, ((v139 as u32)));
								v143 = (((v141.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v144 = (v143 as u32);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v57, v85, v149);
						if v58 {
							v152 = v78.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v78 = v152;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `uglycl_op`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied8907f6e25c4a92(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v71: u32;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v13: bool;
	let mut v17: bool;
	let mut v21: bool;
	let mut v25: bool;
	let mut v29: bool;
	let mut v33: bool;
	let mut v37: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v49: bool;
	let mut v53: bool;
	let mut v57: bool;
	let mut v61: bool;
	let mut v65: bool;
	let mut v69: bool;
	let mut v89: u32;
	let mut v9: u32;
	let mut v93: u32;
	let mut v185: bool;
	let mut v199: bool;
	let mut v213: u32;
	let mut v102: u32;
	let mut v100: u32;
	let mut v113: u32;
	let mut v109: u32;
	let mut v126: u32;
	let mut v134: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v158: u32;
	let mut v166: u32;
	let mut v174: u32;
	let mut v182: u32;
	let mut v189: bool;
	let mut v192: bool;
	let mut v206: bool;
	let mut v204: bool;
	let mut v103: u32;
	let mut v114: u32;
	let mut v118: u32;
	let mut v127: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v167: u32;
	let mut v175: u32;
	let mut v183: u32;
	let mut v119: u32;
	let mut v196: u32;
	let mut v210: u32;
	let mut v197: u32;
	let mut v211: u32;
	'b62: {
		'b31: {
			'b30: {
				'b29: {
					'b28: {
						'b27: {
							'b26: {
								'b25: {
									'b24: {
										'b23: {
											'b22: {
												'b21: {
													'b20: {
														'b19: {
															'b18: {
																'b17: {
																	v0 = k;
																	v4 = R([vdupq_n_u32(0); 1]);
																	v5 = 0u32;
																	match a0 {
																		4u32 => {
																			v71 = a1.wrapping_add(a2);
																			(v11, v12) = (v4, v71);
																			break 'b17;
																		}
																		5u32 => {
																			(v11, v12) = (v0, v5);
																			break 'b17;
																		}
																		6u32 => {
																			(v15, v16) = (v0, v5);
																			break 'b18;
																		}
																		7u32 => {
																			(v19, v20) = (v0, v5);
																			break 'b19;
																		}
																		8u32 => {
																			(v23, v24) = (v0, v5);
																			break 'b20;
																		}
																		9u32 => {
																			(v27, v28) = (v0, v5);
																			break 'b21;
																		}
																		10u32 => {
																			(v31, v32) = (v0, v5);
																			break 'b22;
																		}
																		11u32 => {
																			(v35, v36) = (v0, v5);
																			break 'b23;
																		}
																		12u32 => {
																			(v39, v40) = (v0, v5);
																			break 'b24;
																		}
																		13u32 => {
																			(v43, v44) = (v0, v5);
																			break 'b25;
																		}
																		14u32 => {
																			(v47, v48) = (v0, v5);
																			break 'b26;
																		}
																		15u32 => {
																			(v51, v52) = (v0, v5);
																			break 'b27;
																		}
																		16u32 => {
																			(v55, v56) = (v0, v5);
																			break 'b28;
																		}
																		17u32 => {
																			(v59, v60) = (v0, v5);
																			break 'b29;
																		}
																		18u32 => {
																			(v63, v64) = (v0, v5);
																			break 'b30;
																		}
																		_ => {
																			(v67, v68) = (v0, v5);
																			break 'b31;
																		}
																	}
																}
																v13 = any(&v11);
																if v13 {
																	v89 = if any(&v11) { a1.wrapping_sub(a2) } else { v12 };
																	(v15, v16) = (v4, v89);
																	break 'b18;
																} else {
																	v9 = v12;
																	break 'b62;
																}
															}
															v17 = any(&v15);
															if v17 {
																v93 = if any(&v15) { a1.wrapping_mul(a2) } else { v16 };
																(v19, v20) = (v4, v93);
																break 'b19;
															} else {
																v9 = v16;
																break 'b62;
															}
														}
														v21 = any(&v19);
														if v21 {
															'b87: {
																if ((a2 == 0u32)) {
																	v102 = 0u32;
																	break 'b87;
																} else {
																	v100 = a1.checked_div(a2).unwrap_or(0);
																	v102 = v100;
																	break 'b87;
																}
															}
															v103 = if any(&v19) { v102 } else { v20 };
															(v23, v24) = (v4, v103);
															break 'b20;
														} else {
															v9 = v20;
															break 'b62;
														}
													}
													v25 = any(&v23);
													if v25 {
														'b88: {
															if ((a2 == 0u32)) {
																v113 = 0u32;
																break 'b88;
															} else {
																'b101: {
																	v109 = a1.checked_div(a2).unwrap_or(0);
																	if ((a1.checked_rem(a2).unwrap_or(0) != 0u32)) {
																		v118 = 1u32;
																		break 'b101;
																	} else {
																		v118 = 0u32;
																		break 'b101;
																	}
																}
																v119 = v109.wrapping_add(v118);
																v113 = v119;
																break 'b88;
															}
														}
														v114 = if any(&v23) { v113 } else { v24 };
														(v27, v28) = (v4, v114);
														break 'b21;
													} else {
														v9 = v24;
														break 'b62;
													}
												}
												v29 = any(&v27);
												if v29 {
													'b91: {
														if ((a1 < a2)) {
															v126 = a1;
															break 'b91;
														} else {
															v126 = a2;
															break 'b91;
														}
													}
													v127 = if any(&v27) { v126 } else { v28 };
													(v31, v32) = (v4, v127);
													break 'b22;
												} else {
													v9 = v28;
													break 'b62;
												}
											}
											v33 = any(&v31);
											if v33 {
												'b92: {
													if ((a1 > a2)) {
														v134 = a1;
														break 'b92;
													} else {
														v134 = a2;
														break 'b92;
													}
												}
												v135 = if any(&v31) { v134 } else { v32 };
												(v35, v36) = (v4, v135);
												break 'b23;
											} else {
												v9 = v32;
												break 'b62;
											}
										}
										v37 = any(&v35);
										if v37 {
											'b93: {
												if ((a1 < a2)) {
													v142 = 1u32;
													break 'b93;
												} else {
													v142 = 0u32;
													break 'b93;
												}
											}
											v143 = if any(&v35) { v142 } else { v36 };
											(v39, v40) = (v4, v143);
											break 'b24;
										} else {
											v9 = v36;
											break 'b62;
										}
									}
									v41 = any(&v39);
									if v41 {
										'b94: {
											if ((a1 <= a2)) {
												v150 = 1u32;
												break 'b94;
											} else {
												v150 = 0u32;
												break 'b94;
											}
										}
										v151 = if any(&v39) { v150 } else { v40 };
										(v43, v44) = (v4, v151);
										break 'b25;
									} else {
										v9 = v40;
										break 'b62;
									}
								}
								v45 = any(&v43);
								if v45 {
									'b95: {
										if ((a1 == a2)) {
											v158 = 1u32;
											break 'b95;
										} else {
											v158 = 0u32;
											break 'b95;
										}
									}
									v159 = if any(&v43) { v158 } else { v44 };
									(v47, v48) = (v4, v159);
									break 'b26;
								} else {
									v9 = v44;
									break 'b62;
								}
							}
							v49 = any(&v47);
							if v49 {
								'b96: {
									if ((a1 != a2)) {
										v166 = 1u32;
										break 'b96;
									} else {
										v166 = 0u32;
										break 'b96;
									}
								}
								v167 = if any(&v47) { v166 } else { v48 };
								(v51, v52) = (v4, v167);
								break 'b27;
							} else {
								v9 = v48;
								break 'b62;
							}
						}
						v53 = any(&v51);
						if v53 {
							'b97: {
								if ((a1 > a2)) {
									v174 = 1u32;
									break 'b97;
								} else {
									v174 = 0u32;
									break 'b97;
								}
							}
							v175 = if any(&v51) { v174 } else { v52 };
							(v55, v56) = (v4, v175);
							break 'b28;
						} else {
							v9 = v52;
							break 'b62;
						}
					}
					v57 = any(&v55);
					if v57 {
						'b98: {
							if ((a1 >= a2)) {
								v182 = 1u32;
								break 'b98;
							} else {
								v182 = 0u32;
								break 'b98;
							}
						}
						v183 = if any(&v55) { v182 } else { v56 };
						(v59, v60) = (v4, v183);
						break 'b29;
					} else {
						v9 = v56;
						break 'b62;
					}
				}
				v61 = any(&v59);
				if v61 {
					'b99: {
						v185 = (a1 != 0u32);
						if v185 {
							v189 = if any(&v59) { ((a2 != 0u32)) } else { v185 };
							v192 = v189;
							break 'b99;
						} else {
							v192 = v185;
							break 'b99;
						}
					}
					'b106: {
						if v192 {
							v196 = 1u32;
							break 'b106;
						} else {
							v196 = 0u32;
							break 'b106;
						}
					}
					v197 = if any(&v59) { v196 } else { v60 };
					(v63, v64) = (v4, v197);
					break 'b30;
				} else {
					v9 = v60;
					break 'b62;
				}
			}
			v65 = any(&v63);
			if v65 {
				'b100: {
					v199 = (a1 != 0u32);
					if v199 {
						v206 = v199;
						break 'b100;
					} else {
						v204 = if any(&v63) { ((a2 != 0u32)) } else { v199 };
						v206 = v204;
						break 'b100;
					}
				}
				'b107: {
					if v206 {
						v210 = 1u32;
						break 'b107;
					} else {
						v210 = 0u32;
						break 'b107;
					}
				}
				v211 = if any(&v63) { v210 } else { v64 };
				(v67, v68) = (v4, v211);
				break 'b31;
			} else {
				v9 = v64;
				break 'b62;
			}
		}
		v69 = any(&v67);
		if v69 {
			v213 = if any(&v67) { 0u32 } else { v68 };
			v9 = v213;
			break 'b62;
		} else {
			v9 = v68;
			break 'b62;
		}
	}
	return v9;
}

/// `one_chunk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedd23de515ab0417(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `wv_xown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee2f9a240ee0a993(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v16 = add_r(a2, splat(4u32 as u32));
		v19 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v16), 1);
		v20 = i1388bd71e9c74a47(cx, fp.wrapping_add(10240), v0, v13, v19);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add_r(a2, splat(12u32 as u32));
			v29 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v23, v26), 1);
			v33 = bsl_r(v23, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v21;
			break 'b3;
		}
	}
	'b6: {
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			v42 = i199fc06f841c2929(cx, fp.wrapping_add(10240), v38, v13, a0.wrapping_add(200u64), v20);
			v44 = bsl_r(v38, cne_r(v42, splat(4294967295u32 as u32)), v36);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v36;
			break 'b6;
		}
	}
	return v47;
}

/// `layer_serves`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee5ef26c938a1541(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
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
							v95 = i6706a8d0c988bf7b(cx, fp.wrapping_add(5632), v88, v92, and_r((lo::<1, 2>(a1)), splat(15u32 as u32)));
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
										v135 = ia753f02077f7267c(cx, fp.wrapping_add(5632), v131, a0, v119);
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

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee87e46bdc67ce59(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v5 = lda_u32_o(a0, v0);
	(v7, v8, v9) = (v0, v5, v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let a = l64(a0); let xs = words1(v8); let ys = words1(sub_r(v8, splat(1u32 as u32))); let b = bits(&v14); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}


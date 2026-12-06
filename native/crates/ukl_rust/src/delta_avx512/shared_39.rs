//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `anti_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ea61271012ab288(cx: Cx) {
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
	i1f3cb43dff601581(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ea7a69dc6a28978(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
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
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			ib1f9efbc795e6d07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f0d9ab8a864a620(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v116: R<1>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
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
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v109 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v110 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i730500f4f1d11f52(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v64, v67, true);
			v112 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v97, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v97, 216);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v117 = v64.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v118);
			v120 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v119, v116);
			v122 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v97, 64);
			v125 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v127 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
			v128 = (((v117 as u64)) as *const u32).read_unaligned();
			v129 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v128);
			v130 = i4428f36ccdfc8409(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v109, v116, v78);
			sta_u32(add64(v125, cat_w(add_r(v127, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 1]))), v97, v78);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc3a658ef4ff597(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<1>;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v161: u32;
	let mut v168: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v201: u32;
	let mut v189: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v212: u32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v197: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v223: u64;
	let mut v224: bool;
	let mut v233: u64;
	let mut v234: bool;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: R<1>;
	let mut v255: u32;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v269: u64;
	let mut v270: u32;
	let mut v277: u32;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v332: u64;
	let mut v333: R<2>;
	let mut v334: u64;
	let mut v295: u32;
	let mut v301: u64;
	let mut v306: R<1>;
	let mut v308: u32;
	let mut v314: u64;
	let mut v319: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v321: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v13, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v13, v107);
		v109 = bic_r(v13, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147) = (v125, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v148 = any(&v143);
						if v148 {
							v155 = splat(if ((v144 < v136)) { u32::MAX } else { 0 });
							v156 = and_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								'b25: {
									v161 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v168 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v161.wrapping_mul(v144).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v171 = splat(if ((v168.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
									v172 = and_r(v156, v171);
									v173 = bic_r(v156, v172);
									v174 = bic_r(v173, v124);
									v175 = any(&v174);
									if v175 {
										v178 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v131, v134, v144, v140);
										if v178 {
											v189 = bsl_r(v174, add_r(v145, splat(((v168 & 268435455u32)) as u32)), v145);
											(v181, v182, v183) = (v189, v146, v147);
											break 'b25;
										} else {
											v193 = bsl_r(v174, add_r(v146, splat(((v168 & 268435455u32)) as u32)), v146);
											v195 = bsl_r(v174, add_r(v147, splat(1u32 as u32)), v147);
											(v181, v182, v183) = (v145, v193, v195);
											break 'b25;
										}
									} else {
										(v181, v182, v183) = (v145, v146, v147);
										break 'b25;
									}
								}
								v184 = bic_r(v156, v124);
								v185 = any(&v184);
								if v185 {
									v197 = v144.wrapping_add(1u32);
									(v143, v144, v145, v146, v147) = (v184, v197, v181, v182, v183);
									continue 'l13;
								} else {
									(v150, v151, v152) = (v182, v181, v183);
									break 'b18;
								}
							} else {
								(v150, v151, v152) = (v146, v145, v147);
								break 'b18;
							}
						} else {
							(v150, v151, v152) = (v146, v145, v147);
							break 'b18;
						}
					}
					if v126 {
						'b30: {
							v201 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v201 != 0u32)) {
								v212 = 0u32;
								break 'b30;
							} else {
								v207 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v208 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v207);
								v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v212 = v210;
								break 'b30;
							}
						}
						v213 = v76.wrapping_add(28u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v214);
						v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v218 = 4u32.wrapping_mul(v139);
						v223 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v212 as u32), v150))), R([vdupq_n_u32(0); 1])))[first(&v125) & 15] as u64);
						v224 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v223);
						if ((!v224)) {
							return ;
						} else {
							if v126 {
								v233 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v217 as u32), v151))), R([vdupq_n_u32(0); 1])))[first(&v125) & 15] as u64);
								v234 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v233);
								if ((!v234)) {
									return ;
								} else {
									if v126 {
										v241 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v242 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v241);
										ibeec00e066b2d344(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v242, v136, v140, 1u32);
										v245 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v246 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v245);
										v247 = (((v213 as u64)) as *const u32).read_unaligned();
										v248 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v247);
										v250 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v251 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v250);
										(v254, v255, v256, v257) = (v125, 0u32, splat(v217 as u32), splat(v212 as u32));
										'l39: loop {
											'b44: {
												v258 = any(&v254);
												if v258 {
													v264 = splat(if ((v255 < v136)) { u32::MAX } else { 0 });
													v265 = and_r(v254, v264);
													v266 = any(&v265);
													if v266 {
														'b51: {
															v269 = v134.wrapping_add(324u64);
															v270 = (((v269 as u64)) as *const u32).read_unaligned();
															v277 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v270.wrapping_mul(v255).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v280 = splat(if ((v277.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
															v281 = and_r(v265, v280);
															v282 = bic_r(v265, v281);
															v283 = bic_r(v282, v124);
															v284 = any(&v283);
															if v284 {
																v287 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v283, v131, v134, v255, v140);
																if v287 {
																	v295 = (((v269 as u64)) as *const u32).read_unaligned();
																	v301 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v295.wrapping_mul(v255).wrapping_add(3u32))) as u64)));
																	(((v301 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(268435456u32 as u32), v256))[last(&v283)] as u32));
																	v306 = bsl_r(v283, add_r(v256, splat(((v277 & 268435455u32)) as u32)), v256);
																	(v290, v291) = (v306, v257);
																	break 'b51;
																} else {
																	v308 = (((v269 as u64)) as *const u32).read_unaligned();
																	v314 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v308.wrapping_mul(v255).wrapping_add(3u32))) as u64)));
																	(((v314 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(268435456u32 as u32), v257))[last(&v283)] as u32));
																	v319 = bsl_r(v283, add_r(v257, splat(((v277 & 268435455u32)) as u32)), v257);
																	(v290, v291) = (v256, v319);
																	break 'b51;
																}
															} else {
																(v290, v291) = (v256, v257);
																break 'b51;
															}
														}
														v292 = bic_r(v265, v124);
														v293 = any(&v292);
														if v293 {
															v321 = v255.wrapping_add(1u32);
															(v254, v255, v256, v257) = (v292, v321, v290, v291);
															continue 'l39;
														} else {
															(v260, v261) = (v291, v290);
															break 'b44;
														}
													} else {
														(v260, v261) = (v257, v256);
														break 'b44;
													}
												} else {
													(v260, v261) = (v257, v256);
													break 'b44;
												}
											}
											if v126 {
												(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v260)[last(&v125)] as u32));
												(((v246.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v261)[last(&v125)] as u32));
												(((v248.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												v332 = v251.wrapping_add(336u64);
												v333 = cat_w(v152, R([vdupq_n_u32(0); 1]));
												v334 = (((v332 as u64)) as *const u64).read_unaligned();
												(((v332 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v334 as u64), v333))[last(&v125)] as u64));
												return ;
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
}

/// `po_price_into`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc676cceffa3271(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	'b3: {
		v0 = k;
		v6 = fla((cx.fp as u64).wrapping_add(9728), 48);
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 15] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			ice8254c146ec99db(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, a0, a1, a2, a3);
			v19 = fla((cx.fp as u64).wrapping_add(26112), 48);
			cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(26112), &v0, 48);
			break 'b3;
		} else {
			i4af5d9e6f0a4bf9c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, v7, v11, a2, a3);
			v23 = fla((cx.fp as u64).wrapping_add(26112), 48);
			cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(26112), &v0, 48);
			break 'b3;
		}
	}
	cpy(l64(a4), at((cx.fp as u64).wrapping_add(9728), iota(0), 48), &v0, 48);
	return ;
}

/// `k0_is_shape`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fd3bdd4325e139a(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v19: i64;
	let mut v42: bool;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v40: bool;
	let mut v45: u64;
	let mut v50: u32;
	let mut v51: i64;
	let mut v52: i64;
	let mut v53: bool;
	'b3: {
		v2 = k;
		v18 = a0.wrapping_add(224u64);
		v19 = (((v18 as u64)) as *const i64).read_unaligned();
		if ((v19 == (0i64 as i64))) {
			v42 = false;
			break 'b3;
		} else {
			v24 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
			v25 = a0.wrapping_add(8u64);
			v26 = (((v25 as u64)) as *const u64).read_unaligned();
			v27 = a0.wrapping_add(40u64);
			v28 = (((v25 as u64)) as *const u64).read_unaligned();
			v29 = id89d31266a2c5596(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v26, v27, v28, a1);
			v34 = (((v24.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v29)) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v34 & 65535u32)) != 18u32)) {
				v42 = false;
				break 'b3;
			} else {
				v39 = ie63efecfe5f38b92(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1, 2u32);
				v40 = (v39 != 4294967295u32);
				if v40 {
					v45 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v50 = (((v45.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
					v51 = (v50 as i64);
					v52 = (((v18 as u64)) as *const i64).read_unaligned();
					v53 = (v51 == v52);
					v42 = v53;
					break 'b3;
				} else {
					v42 = v40;
					break 'b3;
				}
			}
		}
	}
	return v42;
}

/// `order_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fdd8cd3a5f5fac2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v38: bool;
	let mut v28: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: bool;
	'b3: {
		v1 = k;
		v11 = (cx.fp as u64).wrapping_add(12032);
		if39097b8ab2f928b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
		v13 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 144);
		v16 = (((v11.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v11.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v20);
		v23 = v21.wrapping_add(((v18 as u64)));
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((v24 >= v16)) {
			v38 = false;
			break 'b3;
		} else {
			v28 = 16u32.wrapping_mul(v24);
			(((v23 as u64)) as *mut u32).write_unaligned(v28);
			v32 = v21.wrapping_add(((v18.wrapping_add(4u32) as u64)));
			v33 = (((v32 as u64)) as *const u32).read_unaligned();
			(((v32 as u64)) as *mut u32).write_unaligned(((v33 ^ 1u32)));
			v36 = (v28 < v16);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i801344c7fc94bcda(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	v2 = k;
	v17 = add64(a2, splat64(32u64 as u64));
	v18 = lda_u32(v17, v2);
	v19 = add_r(v18, splat(1u32 as u32));
	v20 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v19); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v21 = lda_u32(v17, v2);
	v22 = add_r(v21, splat(1u32 as u32));
	v23 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v22); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v24 = ieb1893ef88594fe8(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a2, v20);
	v25 = ieb1893ef88594fe8(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a2, v20);
	v29 = lda_u32(add64(a0, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
	v31 = cne_r(v29, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = add64(a2, splat64(24u64 as u64));
		v37 = lda_u32(v36, v33);
		(v40, v41, v42) = (v33, splat(0u32 as u32), v37);
		'l3: loop {
			'b8: {
				v43 = any(&v40);
				if v43 {
					v63 = clt_r(v41, v42);
					v64 = and_r(v40, v63);
					v65 = any(&v64);
					if v65 {
						v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1))));
						v70 = lda_u64(a1, v64);
						v71 = lda_u32(v36, v64);
						v78 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v20, v71), v69))), R([vdupq_n_u32(0); 1]))), v64);
						v79 = lda_u64(a1, v64);
						v81 = lda_u32(add64(a1, splat64(20u64 as u64)), v64);
						v86 = lda_u64(add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v78)), R([vdupq_n_u32(0); 1]))), v64);
						v87 = lo::<1, 2>(v86);
						v88 = lda_u32(v17, v64);
						v92 = clt_r(and_r(v87, sub_r(v88, splat(1u32 as u32))), v23);
						v93 = and_r(v64, v92);
						v94 = bic_r(v64, v92);
						v96 = bsl_r(v93, add_r(v69, splat(1u32 as u32)), v41);
						v97 = bsl_r(v94, v69, v42);
						v98 = bic_r(v64, v32);
						(v40, v41, v42) = (v98, v96, v97);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add_r(v24, splat(32u32 as u32));
			v48 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v51 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 1]))), v33);
			v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))));
			sta_u32(add64(a0, cat_w(add_r(v55, mul_r(splat(4u32 as u32), v23)), R([vdupq_n_u32(0); 1]))), v33, v41);
			return ;
		}
	} else {
		return ;
	}
}

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i806bd95d15376642(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: i64;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v194: R<1>;
	let mut v198: R<1>;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v232: R<2>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v261: R<1>;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v305: bool;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v443: R<1>;
	let mut v444: u32;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v452: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v334: u32;
	let mut v338: R<2>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v466: bool;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v388: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v426: u32;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v1338: R<1>;
	let mut v1339: bool;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v1389: R<1>;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v1395: R<1>;
	let mut v1396: R<1>;
	let mut v480: bool;
	let mut v483: R<1>;
	let mut v1397: R<1>;
	let mut v1398: bool;
	let mut v505: R<1>;
	let mut v503: R<1>;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v1443: R<1>;
	let mut v1444: u32;
	let mut v1445: R<1>;
	let mut v1446: R<1>;
	let mut v1447: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v736: R<1>;
	let mut v1448: bool;
	let mut v512: bool;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<1>;
	let mut v740: R<2>;
	let mut v742: R<1>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v1457: R<1>;
	let mut v1458: R<1>;
	let mut v1459: bool;
	let mut v1450: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v518: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v514: R<1>;
	let mut v752: R<2>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v1463: R<1>;
	let mut v1465: R<1>;
	let mut v1466: R<1>;
	let mut v1467: R<1>;
	let mut v1468: R<1>;
	let mut v1469: R<1>;
	let mut v1470: bool;
	let mut v1453: R<1>;
	let mut v1454: bool;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v593: R<1>;
	let mut v594: u32;
	let mut v595: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: bool;
	let mut v1473: R<2>;
	let mut v1474: R<2>;
	let mut v1475: R<1>;
	let mut v1476: R<1>;
	let mut v1478: R<1>;
	let mut v1480: R<1>;
	let mut v1481: R<1>;
	let mut v1482: R<1>;
	let mut v1483: bool;
	let mut v1486: R<1>;
	let mut v1487: R<1>;
	let mut v1488: R<1>;
	let mut v1571: R<1>;
	let mut v1573: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v547: R<1>;
	let mut v596: bool;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v1492: R<2>;
	let mut v1493: R<1>;
	let mut v1495: R<1>;
	let mut v1496: R<1>;
	let mut v1497: R<1>;
	let mut v1498: R<1>;
	let mut v1499: R<1>;
	let mut v1500: R<1>;
	let mut v1506: R<1>;
	let mut v1507: R<1>;
	let mut v1510: R<1>;
	let mut v1511: R<1>;
	let mut v1512: R<1>;
	let mut v1513: R<1>;
	let mut v1489: R<1>;
	let mut v1490: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v548: bool;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v598: R<1>;
	let mut v785: R<1>;
	let mut v788: R<1>;
	let mut v781: R<1>;
	let mut v782: bool;
	let mut v1515: R<1>;
	let mut v1516: R<1>;
	let mut v1517: R<1>;
	let mut v1518: R<1>;
	let mut v1519: R<1>;
	let mut v1521: R<1>;
	let mut v1522: R<1>;
	let mut v1523: R<1>;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1526: bool;
	let mut v1562: u32;
	let mut v557: R<1>;
	let mut v615: u64;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v804: u32;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v1335: u32;
	let mut v1530: R<1>;
	let mut v1546: R<2>;
	let mut v1547: R<2>;
	let mut v1554: R<2>;
	let mut v1555: R<2>;
	let mut v567: R<1>;
	let mut v576: R<1>;
	let mut v569: R<2>;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v558: R<1>;
	let mut v559: u64;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v626: u32;
	let mut v629: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v810: bool;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v647: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v648: R<2>;
	let mut v649: R<1>;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v826: R<2>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v817: R<1>;
	let mut v818: bool;
	let mut v590: u32;
	let mut v658: R<1>;
	let mut v661: R<1>;
	let mut v662: u32;
	let mut v663: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: bool;
	let mut v664: bool;
	let mut v848: R<2>;
	let mut v849: R<1>;
	let mut v851: R<1>;
	let mut v854: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v666: bool;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v863: u32;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v670: R<1>;
	let mut v673: R<1>;
	let mut v886: R<1>;
	let mut v887: u32;
	let mut v888: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v889: bool;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v910: bool;
	let mut v891: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v965: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: bool;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v703: R<2>;
	let mut v914: R<1>;
	let mut v917: R<1>;
	let mut v892: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v984: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v990: bool;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: bool;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v726: R<1>;
	let mut v704: R<2>;
	let mut v709: R<1>;
	let mut v711: R<1>;
	let mut v713: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: bool;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: bool;
	let mut v998: R<1>;
	let mut v1028: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v727: R<2>;
	let mut v729: u32;
	let mut v926: R<2>;
	let mut v927: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: bool;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1018: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1010: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: bool;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v935: R<1>;
	let mut v938: R<1>;
	let mut v941: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1025: R<1>;
	let mut v1019: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1106: R<1>;
	let mut v1109: R<1>;
	let mut v1053: R<2>;
	let mut v1066: R<2>;
	let mut v1068: R<1>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1084: R<2>;
	let mut v1194: R<1>;
	let mut v1195: u32;
	let mut v1196: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v1026: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: bool;
	let mut v1197: bool;
	let mut v948: u32;
	let mut v1115: R<2>;
	let mut v1116: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: bool;
	let mut v1123: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: bool;
	let mut v1199: R<1>;
	let mut v1130: R<2>;
	let mut v1131: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: bool;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: bool;
	let mut v1221: R<2>;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v1225: R<1>;
	let mut v1229: R<2>;
	let mut v1232: R<1>;
	let mut v1233: R<1>;
	let mut v1234: bool;
	let mut v1209: R<1>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1143: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: bool;
	let mut v1176: R<1>;
	let mut v1179: R<1>;
	let mut v1237: R<2>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1245: R<1>;
	let mut v1250: R<2>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1253: bool;
	let mut v1256: R<1>;
	let mut v1257: R<1>;
	let mut v1153: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1167: R<1>;
	let mut v1170: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1296: R<1>;
	let mut v1297: R<1>;
	let mut v1298: R<1>;
	let mut v1299: R<1>;
	let mut v1300: R<1>;
	let mut v1301: R<1>;
	let mut v1302: bool;
	let mut v1258: R<1>;
	let mut v1260: R<1>;
	let mut v1263: R<1>;
	let mut v1264: R<1>;
	let mut v1267: R<1>;
	let mut v1279: R<2>;
	let mut v1280: R<2>;
	let mut v1287: R<2>;
	let mut v1288: R<2>;
	let mut v1293: R<1>;
	let mut v1294: bool;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1306: R<1>;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1312: bool;
	let mut v1332: u32;
	let mut v1315: R<1>;
	let mut v1318: R<1>;
	let mut v1319: bool;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v1326: R<1>;
	let mut v1329: R<1>;
	'b5: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v43 = 0i64;
		v59 = (l64(a0)[first(&v24) & 15] as u64);
		v61 = eq64(a0, splat64(v59 as u64));
		v62 = bic_r(v24, v61);
		v63 = (l64(a1)[first(&v24) & 15] as u64);
		v65 = eq64(a1, splat64(v63 as u64));
		v66 = bic_r(v24, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(a5)[first(&v24) & 15] as u64);
		v70 = eq64(a5, splat64(v68 as u64));
		v71 = bic_r(v24, v70);
		v72 = orr_r(v67, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i809844974eacd83e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v87, a2, splat(0u32 as u32));
				v89 = lda_u32(v86, v79);
				v90 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v89, a2, splat(1u32 as u32));
				v91 = lda_u32(v86, v79);
				v92 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v91, a2, splat(2u32 as u32));
				v93 = id6c955fad6661798(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 1]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 1]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
				v103 = fla((cx.fp as u64).wrapping_add(12544), 4);
				v104 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let i = words1(iota(0)); stj_u32(v79, v104, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v108, v109, v110, v111, v112, v113, v114, v115) = (v79, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v116 = any(&v108);
						if v116 {
							v154 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
							v156 = cne_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v108, v156);
							v158 = any(&v157);
							if v158 {
								v161 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v162 = add64(a0, splat64(180u64 as u64));
								v163 = lda_u32(v162, v157);
								v164 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v163, v161, splat(2u32 as u32));
								v165 = bsl_w(v157, v164, v109);
								v166 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v167 = lda_u32(v162, v157);
								v168 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v167, v166, splat(3u32 as u32));
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v173 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a0, v171, v172, splat(4u32 as u32));
								v174 = i96648e0ebe123a3c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
								v176 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
								v177 = and_r(v157, v176);
								v179 = bsl_r(v177, add_r(v112, splat(1u32 as u32)), v112);
								v180 = cgt_r(a3, splat(0u32 as u32));
								v183 = and_r(v180, ceq_r(v179, a3));
								v184 = and_r(v177, v183);
								v185 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v186 = bsl_r(v184, v185, v113);
								v187 = bsl_r(v184, v114, v115);
								v189 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
								v190 = bic_r(v157, v78);
								v191 = any(&v190);
								if v191 {
									v194 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v190, a0, v88, v90, v170, v165, v169);
									{ let i = words1(iota(0)); stj_u32(v190, v194, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v108, v109, v110, v111, v112, v113, v114, v115) = (v190, v165, v169, v170, v179, v186, v189, v187);
									continue 'l6;
								} else {
									(v118, v119, v120, v121) = (v179, v187, v189, v186);
									break 'b11;
								}
							} else {
								(v118, v119, v120, v121) = (v112, v115, v114, v113);
								break 'b11;
							}
						} else {
							(v118, v119, v120, v121) = (v112, v115, v114, v113);
							break 'b11;
						}
					}
					'b18: {
						v122 = ceq_r(v93, R([vdupq_n_u32(0); 1]));
						v125 = and_r(v122, ceq_r(a3, add_r(v118, splat(1u32 as u32))));
						v126 = ((-1i64 as i32) as i64);
						v127 = i8e52061ce7b80010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
						v130 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v130, v79, (lo::<1, 2>(v88)));
						v135 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v135, v79, (lo::<1, 2>(v90)));
						v140 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v141 = lo::<1, 2>(v92);
						sta_u32(v140, v79, v141);
						v145 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v146 = add64(a0, splat64(204u64 as u64));
						v147 = lda_u32(v146, v79);
						v149 = ceq_r(v147, splat(4294967295u32 as u32));
						v150 = and_r(v79, v149);
						v151 = bic_r(v79, v150);
						v152 = any(&v151);
						if v152 {
							'b19: {
								v198 = lda_u32(v146, v151);
								v199 = (words1(v198)[first(&v151) & 15] as u32);
								v200 = i76a222cd9d40d4e7(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v151, a0, v199, 0u32, v88);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v203, a0, v254, v200, splat(1u32 as u32));
									v257 = bsl_r(v203, (lo::<1, 2>(v255)), splat(4294967295u32 as u32));
									v260 = v257;
									break 'b19;
								} else {
									v260 = splat(4294967295u32 as u32);
									break 'b19;
								}
							}
							v261 = bsl_r(v151, v260, splat(4294967295u32 as u32));
							v207 = v261;
							break 'b18;
						} else {
							v207 = splat(4294967295u32 as u32);
							break 'b18;
						}
					}
					'b23: {
						sta_u32(v145, v79, v207);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, v119);
						v215 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
						v216 = v93;
						v217 = bic_r(v79, v216);
						v218 = v125;
						v219 = bic_r(v217, v218);
						sta_u32(v215, v79, bsl_r(v217, bsl_r(v219, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v225 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v226 = bic_r(v79, v218);
						sta_u32(v225, v79, add_r(v120, bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32))));
						v232 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v232, v79, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, v127);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, splat(0u32 as u32));
						{ let i = words1(iota(0)); stj_u32(v79, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v251 = and_r(v79, v218);
						v252 = any(&v251);
						if v252 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, v141);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, v127);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(0u32 as u32));
							(v300, v301, v302, v303, v304) = (v251, 0u32, splat(0u32 as u32), v78, splat(0u32 as u32));
							'l22: loop {
								'b30: {
									v305 = any(&v300);
									if v305 {
										v314 = clt_r(splat(v301 as u32), v127);
										v315 = and_r(v300, v314);
										v316 = any(&v315);
										if v316 {
											'b40: {
												v320 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v301 as i64)) as u64));
												v322 = ceq_r(v320, splat(4294967295u32 as u32));
												v323 = and_r(v315, v322);
												v324 = bsl_r(v323, splat(8u32 as u32), v302);
												v325 = orr_r(v303, v323);
												v326 = bic_r(v315, v325);
												v327 = any(&v326);
												if v327 {
													'b46: {
														v330 = cat_w(v320, R([vdupq_n_u32(0); 1]));
														v331 = fla((cx.fp as u64).wrapping_add(14080), 8);
														v332 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 1])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															v354 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v342, a1, a4, splat(v334 as u32), v353);
															v356 = cne_r(v354, splat(4294967295u32 as u32));
															v357 = and_r(v342, v356);
															v358 = bic_r(v342, v356);
															v359 = bsl_r(v357, splat(3u32 as u32), v332);
															v365 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v354, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v357);
															v366 = bsl_r(v357, v365, splat(0u32 as u32));
															v367 = any(&v358);
															if v367 {
																v388 = bsl_r(v358, splat(((65024u32 | v301.wrapping_shl(16u32 as u32))) as u32), v366);
																(v370, v371) = (v359, v388);
																break 'b46;
															} else {
																(v370, v371) = (v359, v366);
																break 'b46;
															}
														} else {
															(v370, v371) = (v332, splat(0u32 as u32));
															break 'b46;
														}
													}
													v373 = ceq_r(v370, splat(6u32 as u32));
													v374 = and_r(v343, v373);
													v375 = bic_r(v343, v373);
													v376 = bsl_r(v374, splat(6u32 as u32), v324);
													v377 = orr_r(v325, v374);
													v379 = ceq_r(v370, splat(0u32 as u32));
													v380 = and_r(v375, v379);
													v381 = bsl_r(v380, splat(8u32 as u32), v376);
													v382 = orr_r(v377, v380);
													v383 = bic_r(v326, v382);
													v384 = any(&v383);
													if v384 {
														v391 = ceq_r(v370, splat(4u32 as u32));
														v394 = orr_r(v391, ceq_r(v370, splat(5u32 as u32)));
														v395 = and_r(v383, v394);
														v398 = bsl_r(v395, orr_r(v304, splat(1u32.wrapping_shl(v301 as u32) as u32)), v304);
														sta_u32(v338, v383, v370);
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v383, v371);
														v410 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1])));
														v411 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v410, v383, (lo::<1, 2>(v411)));
														v418 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1])));
														v419 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v418, v383, (lo::<1, 2>(shr64(v419, (32u64 as u32) % 64))));
														(v347, v348, v349) = (v382, v381, v398);
														break 'b40;
													} else {
														(v347, v348, v349) = (v382, v381, v304);
														break 'b40;
													}
												} else {
													(v347, v348, v349) = (v325, v324, v304);
													break 'b40;
												}
											}
											v350 = bic_r(v315, v347);
											v351 = any(&v350);
											if v351 {
												v426 = v301.wrapping_add(1u32);
												(v300, v301, v302, v303, v304) = (v350, v426, v348, v347, v349);
												continue 'l22;
											} else {
												(v307, v308, v309) = (v347, v349, v348);
												break 'b30;
											}
										} else {
											(v307, v308, v309) = (v303, v304, v302);
											break 'b30;
										}
									} else {
										(v307, v308, v309) = (v303, v304, v302);
										break 'b30;
									}
								}
								v310 = bic_r(v251, v307);
								v311 = any(&v310);
								if v311 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v310, v308);
									v436 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v127))), splat(12u32 as u32));
									{ let i = words1(iota(0)); stj_u32(v310, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v438 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v293, v294, v295, v296) = (v307, v436, v309, v438);
									break 'b23;
								} else {
									(v293, v294, v295, v296) = (v307, splat(12u32 as u32), v309, splat(if true { u32::MAX } else { 0 }));
									break 'b23;
								}
							}
						} else {
							(v293, v294, v295, v296) = (v78, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b23;
						}
					}
					v297 = bic_r(v79, v293);
					v298 = any(&v297);
					if v298 {
						(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v297, 0u32, splat64(0u64 as u64), v294, v293, v295, splat(v37 as u32), splat(v37 as u32), v296);
						'l31: loop {
							'b43: {
								v452 = any(&v443);
								if v452 {
									v461 = clt_r(splat(v444 as u32), v120);
									v462 = and_r(v443, v461);
									v463 = any(&v462);
									if v463 {
										'b55: {
											v466 = (v444 == 0u32);
											if v466 {
												v470 = bsl_r(v462, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
												v473 = v470;
												break 'b55;
											} else {
												v473 = splat(if v466 { u32::MAX } else { 0 });
												break 'b55;
											}
										}
										'b63: {
											v474 = v473;
											v475 = and_r(v462, v474);
											v476 = bic_r(v462, v474);
											v477 = bsl_r(v475, v119, splat(4294967295u32 as u32));
											v478 = any(&v476);
											if v478 {
												'b66: {
													v480 = (v444 > 0u32);
													if v480 {
														v505 = splat(if v480 { u32::MAX } else { 0 });
														break 'b66;
													} else {
														v503 = bsl_r(v476, cne_r(v121, splat(4294967295u32 as u32)), splat(if v480 { u32::MAX } else { 0 }));
														v505 = v503;
														break 'b66;
													}
												}
												v506 = orr_r(v505, v125);
												(v508, v509, v510, v511) = (v476, 0u32, v477, splat(4294967295u32 as u32));
												'l70: loop {
													'b83: {
														v512 = any(&v508);
														if v512 {
															v518 = clt_r(splat(v509 as u32), v120);
															v522 = and_r(and_r(v518, ceq_r(v510, splat(4294967295u32 as u32))), v506);
															v523 = and_r(v508, v522);
															v524 = any(&v523);
															if v524 {
																'b99: {
																	v527 = cne_r(a7, splat(4294967295u32 as u32));
																	v528 = v527;
																	v529 = and_r(v523, v528);
																	v530 = bic_r(v523, v528);
																	v531 = any(&v529);
																	if v531 {
																		v536 = and_r(v527, splat(if ((v509 < 64u32)) { u32::MAX } else { 0 }));
																		v537 = and_r(v529, v536);
																		v538 = bic_r(v529, v536);
																		v543 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v509) as u32)), R([vdupq_n_u32(0); 1]))), v537);
																		v544 = any(&v538);
																		if v544 {
																			v550 = ia3bf056a2550a827(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v538, a0, v88, v90, splat(v509 as u32));
																			v551 = bsl_r(v538, v550, v543);
																			v547 = v551;
																			break 'b99;
																		} else {
																			v547 = v543;
																			break 'b99;
																		}
																	} else {
																		v547 = splat(v37 as u32);
																		break 'b99;
																	}
																}
																'b120: {
																	v548 = any(&v530);
																	if v548 {
																		'b126: {
																			if ((v509 == 0u32)) {
																				v567 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
																				v576 = v567;
																				break 'b126;
																			} else {
																				v569 = add64(a0, splat64(180u64 as u64));
																				v570 = lda_u32(v569, v530);
																				v571 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v570, v511, splat(2u32 as u32));
																				v572 = lda_u32(v569, v530);
																				v573 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v572, v511, splat(3u32 as u32));
																				v574 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if false { u32::MAX } else { 0 }), v571, v573);
																				v576 = v574;
																				break 'b126;
																			}
																		}
																		v577 = bsl_r(v530, v576, v547);
																		v557 = v577;
																		break 'b120;
																	} else {
																		v557 = v547;
																		break 'b120;
																	}
																}
																'b133: {
																	v558 = bsl_r(v523, v557, v511);
																	v559 = (v509 as u64);
																	v562 = eq64(and_r(shr64(v445, (v559 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v563 = v562;
																	v564 = and_r(v523, v563);
																	v565 = any(&v564);
																	if v565 {
																		v579 = id93b9c79a51c412e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v564, a0, a1, a4, v446, v88, v90, a5, a7, v509, v558, v93, v125, v92);
																		v580 = bsl_r(v564, v579, v562);
																		v583 = v580;
																		break 'b133;
																	} else {
																		v583 = v562;
																		break 'b133;
																	}
																}
																v584 = v583;
																v585 = and_r(v523, v584);
																v586 = bsl_r(v585, splat(v509 as u32), v510);
																v587 = bic_r(v523, v447);
																v588 = any(&v587);
																if v588 {
																	v590 = v509.wrapping_add(1u32);
																	(v508, v509, v510, v511) = (v587, v590, v586, v558);
																	continue 'l70;
																} else {
																	v514 = v586;
																	break 'b83;
																}
															} else {
																v514 = v510;
																break 'b83;
															}
														} else {
															v514 = v510;
															break 'b83;
														}
													}
													v515 = bic_r(v476, v447);
													v516 = cne_r(v514, splat(4294967295u32 as u32));
													(v593, v594, v595) = (v515, 0u32, v514);
													'l91: loop {
														'b112: {
															v596 = any(&v593);
															if v596 {
																v607 = clt_r(splat(v594 as u32), v120);
																v610 = and_r(v607, ceq_r(v595, splat(4294967295u32 as u32)));
																v611 = and_r(v593, v610);
																v612 = any(&v611);
																if v612 {
																	v615 = (v594 as u64);
																	v619 = eq64(and_r(shr64(v445, (v615 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v620 = and_r(v611, v619);
																	v621 = bsl_r(v620, splat(v594 as u32), v595);
																	v622 = bic_r(v611, v447);
																	v623 = any(&v622);
																	if v623 {
																		v626 = v594.wrapping_add(1u32);
																		(v593, v594, v595) = (v622, v626, v621);
																		continue 'l91;
																	} else {
																		v598 = v621;
																		break 'b112;
																	}
																} else {
																	v598 = v595;
																	break 'b112;
																}
															} else {
																v598 = v595;
																break 'b112;
															}
														}
														v600 = and_r(cne_r(v598, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
														v603 = and_r(v600, ceq_r(v516, R([vdupq_n_u32(0); 1])));
														v604 = and_r(v515, v603);
														v605 = any(&v604);
														if v605 {
															'b134: {
																v629 = cne_r(a7, splat(4294967295u32 as u32));
																v632 = and_r(v629, clt_r(v598, splat(64u32 as u32)));
																v633 = and_r(v604, v632);
																v634 = bic_r(v604, v632);
																v639 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v598)), R([vdupq_n_u32(0); 1]))), v633);
																v640 = any(&v634);
																if v640 {
																	v643 = ia3bf056a2550a827(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v634, a0, v88, v90, v598);
																	v644 = bsl_r(v634, v643, v639);
																	v647 = v644;
																	break 'b134;
																} else {
																	v647 = v639;
																	break 'b134;
																}
															}
															v648 = iba36c4142de88e44(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v604, a0, a5, a7, v598, v647);
															v649 = ne64(v648, v96);
															v651 = and_r(v649, ne64(v648, v99));
															v654 = and_r(v651, ne64(v648, v102));
															v655 = and_r(v604, v654);
															v656 = any(&v655);
															if v656 {
																v658 = bsl_r(v655, splat(4294967295u32 as u32), v598);
																(v661, v662, v663) = (v655, 0u32, v658);
																'l146: loop {
																	v664 = any(&v661);
																	if v664 {
																		'b162: {
																			v666 = (v662 < 64u32);
																			if v666 {
																				v670 = bsl_r(v661, ceq_r(v663, splat(4294967295u32 as u32)), splat(if v666 { u32::MAX } else { 0 }));
																				v673 = v670;
																				break 'b162;
																			} else {
																				v673 = splat(if v666 { u32::MAX } else { 0 });
																				break 'b162;
																			}
																		}
																		v674 = v673;
																		v675 = and_r(v661, v674);
																		v676 = any(&v675);
																		if v676 {
																			'b181: {
																				v681 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v662 as u32)), R([vdupq_n_u32(0); 1]))), v675);
																				v682 = v681;
																				v683 = clt_r(v682, v120);
																				v684 = v683;
																				v685 = and_r(v675, v684);
																				v686 = bic_r(v675, v684);
																				v687 = any(&v685);
																				if v687 {
																					'b187: {
																						v692 = and_r(v629, clt_r(v682, splat(64u32 as u32)));
																						v693 = and_r(v685, v692);
																						v694 = bic_r(v685, v692);
																						v699 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v682)), R([vdupq_n_u32(0); 1]))), v693);
																						v700 = any(&v694);
																						if v700 {
																							v722 = ia3bf056a2550a827(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v694, a0, v88, v90, v682);
																							v723 = bsl_r(v694, v722, v699);
																							v726 = v723;
																							break 'b187;
																						} else {
																							v726 = v699;
																							break 'b187;
																						}
																					}
																					v727 = iba36c4142de88e44(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v685, a0, a5, a7, v682, v726);
																					v703 = v727;
																					break 'b181;
																				} else {
																					v703 = splat64(v43 as u64);
																					break 'b181;
																				}
																			}
																			v704 = bsl_w(v686, v96, v703);
																			v709 = and_r(v683, eq64(and_r(shrv64(v445, and_r(lo::<1, 2>(cat_w(v681, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v711 = and_r(v709, ne64(v704, v96));
																			v713 = and_r(v711, ne64(v704, v99));
																			v716 = and_r(v713, ne64(v704, v102));
																			v717 = and_r(v675, v716);
																			v718 = bsl_r(v717, v682, v663);
																			v719 = bic_r(v675, v447);
																			v720 = any(&v719);
																			if v720 {
																				v729 = v662.wrapping_add(1u32);
																				(v661, v662, v663) = (v719, v729, v718);
																				continue 'l146;
																			} else {
																				v483 = v718;
																				break 'b63;
																			}
																		} else {
																			v483 = v663;
																			break 'b63;
																		}
																	} else {
																		v483 = v663;
																		break 'b63;
																	}
																}
															} else {
																v483 = v598;
																break 'b63;
															}
														} else {
															v483 = v598;
															break 'b63;
														}
													}
												}
											} else {
												v483 = v477;
												break 'b63;
											}
										}
										'b71: {
											v487 = bsl_w(v462, orr_r(v445, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v483, R([vdupq_n_u32(0); 1]))), splat(63)))), v445);
											v488 = cne_r(a7, splat(4294967295u32 as u32));
											v491 = and_r(v488, clt_r(v483, splat(64u32 as u32)));
											v492 = and_r(v462, v491);
											v493 = bic_r(v462, v491);
											v498 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v483)), R([vdupq_n_u32(0); 1]))), v492);
											v499 = any(&v493);
											if v499 {
												v732 = ia3bf056a2550a827(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
												v733 = bsl_r(v493, v732, v498);
												v736 = v733;
												break 'b71;
											} else {
												v736 = v498;
												break 'b71;
											}
										}
										'b84: {
											v737 = fla((cx.fp as u64).wrapping_add(14080), 8);
											v738 = add64(a0, splat64(180u64 as u64));
											v739 = lda_u32(v738, v462);
											v740 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v739, v736, splat(2u32 as u32));
											{ let i = words1(iota(0)); stj_u64(v462, v740, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v742 = lda_u32(v738, v462);
											v743 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v742, v736, splat(3u32 as u32));
											v744 = iba36c4142de88e44(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, a5, a7, v483, v736);
											v745 = ib08b8117edb3fdd8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, a5, a7, v483, v736);
											v746 = if6fc159dd49c13a6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, a5, a7, v483, v736);
											v748 = eq64(v744, v102);
											v749 = and_r(v462, v748);
											v750 = any(&v749);
											if v750 {
												v752 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words1(iota(0)); stj_u32(v749, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v754 = i69dc28d55f12da5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v749, a0, a1, a4, v446, v88, v90, a5, a7, v483, v736, v103, v752);
												v756 = cne_r(v754, splat(0u32 as u32));
												v757 = and_r(v749, v756);
												v758 = bsl_r(v757, v754, v448);
												v759 = orr_r(v447, v757);
												v760 = bic_r(v749, v759);
												v761 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(16 * r))));
												v762 = bsl_r(v760, v761, v446);
												(v765, v766, v767, v768) = (v760, v759, v762, v758);
												break 'b84;
											} else {
												(v765, v766, v767, v768) = (v34, v447, v446, v448);
												break 'b84;
											}
										}
										'b104: {
											v769 = bic_r(v462, v765);
											v770 = bic_r(v769, v766);
											v771 = any(&v770);
											if v771 {
												'b113: {
													if v466 {
														v785 = bsl_r(v770, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
														v788 = v785;
														break 'b113;
													} else {
														v788 = splat(if v466 { u32::MAX } else { 0 });
														break 'b113;
													}
												}
												v789 = ceq_r(v121, splat(4294967295u32 as u32));
												v790 = eq64(v744, v96);
												v792 = orr_r(v789, v790);
												v793 = bic_r(v770, v792);
												v794 = v788;
												v795 = bic_r(v793, v794);
												v797 = clt_r(v483, v119);
												v798 = bic_r(v795, v797);
												v801 = bsl_r(v793, bsl_r(v795, bsl_r(v798, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v803, v804, v805, v806, v807, v808, v809) = (v770, 0u32, v768, v766, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v450);
												'l125: loop {
													'b137: {
														v810 = any(&v803);
														if v810 {
															v821 = clt_r(splat(v804 as u32), v746);
															v822 = and_r(v803, v821);
															v823 = any(&v822);
															if v823 {
																'b149: {
																	v826 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v827 = i26e40f68b04ec694(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v822, a0, a1, v88, v90, a5, a7, v483, v736, splat(v804 as u32), v826);
																	v828 = ceq_r(v827, splat(0u32 as u32));
																	v831 = orr_r(v828, ceq_r(v827, splat(254u32 as u32)));
																	v832 = and_r(v822, v831);
																	v833 = bsl_r(v832, splat(8u32 as u32), v805);
																	v834 = orr_r(v806, v832);
																	v835 = bic_r(v822, v834);
																	v836 = any(&v835);
																	if v836 {
																		'b154: {
																			v839 = ceq_r(v827, splat(1u32 as u32));
																			v840 = v839;
																			v841 = and_r(v835, v840);
																			v842 = any(&v841);
																			if v842 {
																				v848 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v849 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v841, a1, a4, v767, v848);
																				v851 = bsl_r(v841, ceq_r(v849, splat(4294967295u32 as u32)), v839);
																				v854 = v851;
																				break 'b154;
																			} else {
																				v854 = v839;
																				break 'b154;
																			}
																		}
																		v855 = v854;
																		v856 = and_r(v835, v855);
																		v857 = bsl_r(v856, splat(if true { u32::MAX } else { 0 }), v807);
																		v859 = ceq_r(v827, splat(6u32 as u32));
																		v860 = and_r(v835, v859);
																		v861 = bsl_r(v860, splat(if true { u32::MAX } else { 0 }), v808);
																		(v845, v846) = (v857, v861);
																		break 'b149;
																	} else {
																		(v845, v846) = (v807, v808);
																		break 'b149;
																	}
																}
																if v836 {
																	v863 = v804.wrapping_add(1u32);
																	(v803, v804, v805, v806, v807, v808, v809) = (v835, v863, v833, v834, v845, v846, v827);
																	continue 'l125;
																} else {
																	(v812, v813, v814, v815, v816) = (v834, v833, v845, v846, v827);
																	break 'b137;
																}
															} else {
																(v812, v813, v814, v815, v816) = (v806, v805, v807, v808, v809);
																break 'b137;
															}
														} else {
															(v812, v813, v814, v815, v816) = (v806, v805, v807, v808, v809);
															break 'b137;
														}
													}
													v817 = bic_r(v770, v812);
													v818 = any(&v817);
													if v818 {
														'b157: {
															v866 = v790;
															v867 = bic_r(v817, v866);
															v868 = any(&v867);
															if v868 {
																v871 = ib6f9c133e7beed22(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v867, a1, v745, v746);
																v872 = bsl_r(v867, v871, splat(4294967295u32 as u32));
																v875 = v872;
																break 'b157;
															} else {
																v875 = splat(4294967295u32 as u32);
																break 'b157;
															}
														}
														'b164: {
															v876 = and_r(v817, v866);
															v877 = any(&v876);
															if v877 {
																(v886, v887, v888) = (v876, 0u32, splat(4294967295u32 as u32));
																'l163: loop {
																	'b175: {
																		v889 = any(&v886);
																		if v889 {
																			'b182: {
																				v910 = (v887 < 6u32);
																				if v910 {
																					v914 = bsl_r(v886, ceq_r(v888, splat(4294967295u32 as u32)), splat(if v910 { u32::MAX } else { 0 }));
																					v917 = v914;
																					break 'b182;
																				} else {
																					v917 = splat(if v910 { u32::MAX } else { 0 });
																					break 'b182;
																				}
																			}
																			v918 = v917;
																			v919 = and_r(v886, v918);
																			v920 = any(&v919);
																			if v920 {
																				'b205: {
																					v926 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v887))) as u64)) as u64));
																					v927 = lda_u32(v926, v919);
																					v929 = ne64(cat_w(v927, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																					v930 = v929;
																					v931 = and_r(v919, v930);
																					v932 = any(&v931);
																					if v932 {
																						v935 = lda_u32(v926, v931);
																						v938 = bsl_r(v931, eq64(cat_w(v935, R([vdupq_n_u32(0); 1])), v745), v929);
																						v941 = v938;
																						break 'b205;
																					} else {
																						v941 = v929;
																						break 'b205;
																					}
																				}
																				v942 = v941;
																				v943 = and_r(v919, v942);
																				v944 = bsl_r(v943, splat(v887 as u32), v888);
																				v945 = bic_r(v919, v812);
																				v946 = any(&v945);
																				if v946 {
																					v948 = v887.wrapping_add(1u32);
																					(v886, v887, v888) = (v945, v948, v944);
																					continue 'l163;
																				} else {
																					v891 = v944;
																					break 'b175;
																				}
																			} else {
																				v891 = v888;
																				break 'b175;
																			}
																		} else {
																			v891 = v888;
																			break 'b175;
																		}
																	}
																	v892 = bic_r(v876, v812);
																	v894 = ceq_r(v891, splat(4294967295u32 as u32));
																	v895 = and_r(v892, v894);
																	v896 = bsl_r(v895, splat(7u32 as u32), v813);
																	v897 = orr_r(v812, v895);
																	v898 = bic_r(v892, v765);
																	v899 = bic_r(v898, v897);
																	v901 = orr_r(v814, v815);
																	v902 = and_r(v899, v901);
																	v903 = bsl_r(v902, splat(5u32 as u32), v896);
																	v904 = orr_r(v897, v902);
																	v905 = bic_r(v899, v765);
																	v906 = bic_r(v905, v904);
																	v907 = bsl_r(v906, splat(5u32 as u32), v449);
																	v908 = bsl_r(v906, v891, v816);
																	(v881, v882, v883, v884) = (v903, v904, v907, v908);
																	break 'b164;
																}
															} else {
																(v881, v882, v883, v884) = (v813, v812, v449, v816);
																break 'b164;
															}
														}
														'b178: {
															if v868 {
																v952 = eq64(v744, v99);
																v953 = and_r(v867, v952);
																v954 = bic_r(v867, v952);
																v957 = and_r(ceq_r(v788, R([vdupq_n_u32(0); 1])), v814);
																v958 = and_r(v953, v957);
																v959 = bsl_r(v958, splat(4u32 as u32), v881);
																v960 = orr_r(v882, v958);
																v961 = bic_r(v953, v765);
																v962 = bic_r(v961, v960);
																v963 = bic_r(v962, v794);
																v965 = bsl_r(v962, bsl_r(v963, splat(4u32 as u32), splat(1u32 as u32)), v883);
																v967 = ceq_r(v875, splat(4294967295u32 as u32));
																v968 = bic_r(v962, v967);
																v970 = bsl_r(v962, bsl_r(v968, v875, splat(255u32 as u32)), v884);
																v971 = bsl_r(v962, splat(1u32 as u32), splat(0u32 as u32));
																v972 = any(&v954);
																if v972 {
																	'b194: {
																		v984 = and_r(v815, v122);
																		v987 = orr_r(v814, and_r(v984, ceq_r(v125, R([vdupq_n_u32(0); 1]))));
																		v988 = v987;
																		v989 = bic_r(v954, v988);
																		v990 = any(&v989);
																		if v990 {
																			'b201: {
																				v993 = v122;
																				v994 = and_r(v989, v993);
																				v995 = any(&v994);
																				if v995 {
																					'b206: {
																						v1012 = eq64(v745, v92);
																						v1013 = v1012;
																						v1014 = bic_r(v994, v1013);
																						v1015 = any(&v1014);
																						if v1015 {
																							v1021 = i26e5d6bb365bfb02(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1014, a0, a5, a7, v483, v745);
																							v1022 = bsl_r(v1014, v1021, v1012);
																							v1025 = v1022;
																							break 'b206;
																						} else {
																							v1025 = v1012;
																							break 'b206;
																						}
																					}
																					v1026 = bsl_r(v994, v1025, v122);
																					v1018 = v1026;
																					break 'b201;
																				} else {
																					v1018 = v122;
																					break 'b201;
																				}
																			}
																			v1019 = bsl_r(v989, v1018, v987);
																			v998 = v1019;
																			break 'b194;
																		} else {
																			v998 = v987;
																			break 'b194;
																		}
																	}
																	v1001 = orr_r(v788, and_r(v998, v451));
																	v1002 = bic_r(v954, v1001);
																	v1003 = v998;
																	v1004 = bic_r(v1002, v1003);
																	v1007 = bsl_r(v954, bsl_r(v1002, bsl_r(v1004, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v965);
																	v1008 = bic_r(v954, v967);
																	v1010 = bsl_r(v954, bsl_r(v1008, v875, splat(255u32 as u32)), v970);
																	(v975, v976, v977, v978, v979) = (v960, v1007, v1010, v971, v959);
																	break 'b178;
																} else {
																	(v975, v976, v977, v978, v979) = (v960, v965, v970, v971, v959);
																	break 'b178;
																}
															} else {
																(v975, v976, v977, v978, v979) = (v882, v883, v884, splat(0u32 as u32), v881);
																break 'b178;
															}
														}
														v980 = bic_r(v817, v765);
														v981 = bic_r(v980, v975);
														v982 = any(&v981);
														if v982 {
															'b204: {
																v1028 = ceq_r(v976, splat(1u32 as u32));
																v1031 = orr_r(v1028, ceq_r(v976, splat(2u32 as u32)));
																v1032 = and_r(v981, v1031);
																v1033 = any(&v1032);
																if v1033 {
																	'b207: {
																		v1037 = ceq_r(v875, splat(4294967295u32 as u32));
																		v1038 = bic_r(v1032, v1037);
																		v1039 = any(&v1038);
																		if v1039 {
																			v1095 = ceq_r(v875, splat(2u32 as u32));
																			v1096 = bic_r(v1038, v1095);
																			v1098 = ceq_r(v875, splat(3u32 as u32));
																			v1099 = bic_r(v1096, v1098);
																			v1101 = ceq_r(v875, splat(6u32 as u32));
																			v1102 = bic_r(v1099, v1101);
																			v1106 = bsl_r(v1038, bsl_r(v1096, bsl_r(v1099, bsl_r(v1102, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1109 = v1106;
																			break 'b207;
																		} else {
																			v1109 = splat(4294967295u32 as u32);
																			break 'b207;
																		}
																	}
																	'b217: {
																		v1111 = cne_r(v1109, splat(4294967295u32 as u32));
																		v1112 = and_r(v1032, v1111);
																		v1113 = any(&v1112);
																		if v1113 {
																			v1115 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1116 = i26e40f68b04ec694(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1112, a0, a1, v88, v90, a5, a7, v483, v736, v1109, v1115);
																			v1118 = ceq_r(v1116, splat(1u32 as u32));
																			v1119 = and_r(v1112, v1118);
																			v1120 = any(&v1119);
																			if v1120 {
																				v1130 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1131 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1119, a1, a4, v767, v1130);
																				v1133 = cne_r(v1131, splat(4294967295u32 as u32));
																				v1134 = and_r(v1119, v1133);
																				v1135 = any(&v1134);
																				if v1135 {
																					'b233: {
																						v1143 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1131, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1134);
																						v1145 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1143.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1146 = clt_r(v1145, splat(6u32 as u32));
																						v1147 = v1146;
																						v1148 = and_r(v1134, v1147);
																						v1149 = any(&v1148);
																						if v1149 {
																							v1153 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1143.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1155 = ceq_r(v1145, splat(2u32 as u32));
																							v1156 = bic_r(v1148, v1155);
																							v1158 = ceq_r(v1145, splat(3u32 as u32));
																							v1159 = bic_r(v1156, v1158);
																							v1161 = ceq_r(v1145, splat(6u32 as u32));
																							v1162 = bic_r(v1159, v1161);
																							v1167 = bsl_r(v1148, ceq_r(v1153, bsl_r(v1156, bsl_r(v1159, bsl_r(v1162, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1146);
																							v1170 = v1167;
																							break 'b233;
																						} else {
																							v1170 = v1146;
																							break 'b233;
																						}
																					}
																					v1171 = v1170;
																					v1172 = and_r(v1134, v1171);
																					v1173 = bsl_r(v1172, v1143, splat(4294967295u32 as u32));
																					v1123 = v1173;
																					break 'b217;
																				} else {
																					v1123 = splat(4294967295u32 as u32);
																					break 'b217;
																				}
																			} else {
																				v1123 = splat(4294967295u32 as u32);
																				break 'b217;
																			}
																		} else {
																			v1123 = splat(4294967295u32 as u32);
																			break 'b217;
																		}
																	}
																	'b229: {
																		v1125 = cne_r(v1123, splat(4294967295u32 as u32));
																		v1126 = and_r(v1032, v1125);
																		v1127 = bic_r(v1032, v1125);
																		v1128 = any(&v1126);
																		if v1128 {
																			v1176 = bsl_r(v1126, and_r(v1123, splat(255u32 as u32)), splat(255u32 as u32));
																			v1179 = v1176;
																			break 'b229;
																		} else {
																			v1179 = splat(255u32 as u32);
																			break 'b229;
																		}
																	}
																	v1184 = orr_r(ceq_r(and_r(v93, ceq_r(v875, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v788);
																	v1185 = and_r(v1127, v1184);
																	v1186 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	v1187 = bsl_r(v1185, v1186, splat(4294967295u32 as u32));
																	v1188 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	v1189 = bsl_r(v1185, v1188, v1179);
																	v1190 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1185, add_r(v1190, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1042, v1043) = (v1187, v1189);
																	break 'b204;
																} else {
																	(v1042, v1043) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b204;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v767)), R([vdupq_n_u32(0); 1]))), v981, v976);
															v1053 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1053, v981, (lo::<1, 2>(v745)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v981, v746);
															v1066 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1068 = orr_r(v977, R(core::array::from_fn(|r| vshlq_u32(v801.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1066, v981, orr_r(v1068, R(core::array::from_fn(|r| vshlq_u32(v978.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1076 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1077 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1076, v981, (lo::<1, 2>(v1077)));
															v1084 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1084, v981, (lo::<1, 2>(v743)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v981, v1042);
															(v1194, v1195, v1196) = (v981, 0u32, splat(0u32 as u32));
															'l208: loop {
																'b220: {
																	v1197 = any(&v1194);
																	if v1197 {
																		v1216 = clt_r(splat(v1195 as u32), v746);
																		v1217 = and_r(v1194, v1216);
																		v1218 = any(&v1217);
																		if v1218 {
																			'b232: {
																				v1221 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1222 = i26e40f68b04ec694(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1217, a0, a1, v88, v90, a5, a7, v483, v736, splat(v1195 as u32), v1221);
																				v1223 = add_r(v767, splat(8u32 as u32));
																				v1225 = add_r(v1223, splat(4u32.wrapping_mul(v1195) as u32));
																				v1229 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1225)), R([vdupq_n_u32(0); 1])));
																				sta_u32(v1229, v1217, splat(0u32 as u32));
																				v1232 = ceq_r(v1222, splat(1u32 as u32));
																				v1233 = and_r(v1217, v1232);
																				v1234 = any(&v1233);
																				if v1234 {
																					v1237 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																					v1238 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1233, a1, a4, v1225, v1237);
																					v1239 = cne_r(v1238, splat(4294967295u32 as u32));
																					v1242 = and_r(v1239, cge_r(v1238, v767));
																					v1243 = and_r(v1233, v1242);
																					v1244 = bic_r(v1233, v1242);
																					v1245 = bsl_r(v1243, splat(3u32 as u32), v1222);
																					v1250 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																					v1251 = lda_u32(v1250, v1243);
																					v1252 = bsl_r(v1243, v1251, splat(0u32 as u32));
																					v1253 = any(&v1244);
																					if v1253 {
																						v1296 = v1239;
																						v1297 = and_r(v1244, v1296);
																						v1298 = bic_r(v1244, v1296);
																						v1299 = bsl_r(v1297, splat(2u32 as u32), v1245);
																						v1300 = lda_u32(v1250, v1297);
																						v1301 = bsl_r(v1297, v1300, v1252);
																						v1302 = any(&v1298);
																						if v1302 {
																							'b240: {
																								v1306 = and_r(v93, cne_r(v875, splat(4294967295u32 as u32)));
																								v1309 = and_r(v1306, splat(if ((v1195 == 0u32)) { u32::MAX } else { 0 }));
																								v1310 = and_r(v1298, v1309);
																								v1311 = bic_r(v1298, v1309);
																								v1312 = any(&v1310);
																								if v1312 {
																									v1315 = bsl_r(v1310, splat(65535u32 as u32), v1301);
																									v1318 = v1315;
																									break 'b240;
																								} else {
																									v1318 = v1301;
																									break 'b240;
																								}
																							}
																							v1319 = any(&v1311);
																							if v1319 {
																								v1322 = ceq_r(v875, splat(4294967295u32 as u32));
																								v1323 = bic_r(v1311, v1322);
																								v1326 = orr_r(v1043, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1323, v875, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1329 = bsl_r(v1311, orr_r(v1326, splat(v1195.wrapping_shl(16u32 as u32) as u32)), v1318);
																								(v1256, v1257) = (v1299, v1329);
																								break 'b232;
																							} else {
																								(v1256, v1257) = (v1299, v1318);
																								break 'b232;
																							}
																						} else {
																							(v1256, v1257) = (v1299, v1301);
																							break 'b232;
																						}
																					} else {
																						(v1256, v1257) = (v1245, v1252);
																						break 'b232;
																					}
																				} else {
																					(v1256, v1257) = (v1222, splat(0u32 as u32));
																					break 'b232;
																				}
																			}
																			v1258 = ceq_r(v1256, splat(2u32 as u32));
																			v1260 = orr_r(v1258, ceq_r(v1256, splat(4u32 as u32)));
																			v1263 = orr_r(v1260, ceq_r(v1256, splat(5u32 as u32)));
																			v1264 = and_r(v1217, v1263);
																			v1267 = bsl_r(v1264, orr_r(v1196, splat(1u32.wrapping_shl(v1195 as u32) as u32)), v1196);
																			sta_u32(v1229, v1217, v1256);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1225, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1217, v1257);
																			v1279 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1225, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1280 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1279, v1217, (lo::<1, 2>(v1280)));
																			v1287 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1225, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1288 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1287, v1217, (lo::<1, 2>(shr64(v1288, (32u64 as u32) % 64))));
																			v1293 = bic_r(v1217, v975);
																			v1294 = any(&v1293);
																			if v1294 {
																				v1332 = v1195.wrapping_add(1u32);
																				(v1194, v1195, v1196) = (v1293, v1332, v1267);
																				continue 'l208;
																			} else {
																				v1199 = v1267;
																				break 'b220;
																			}
																		} else {
																			v1199 = v1196;
																			break 'b220;
																		}
																	} else {
																		v1199 = v1196;
																		break 'b220;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v981, v1199);
																v1209 = bsl_r(v981, add_r(v767, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v746))), v767);
																v1211 = ne64(v744, v96);
																v1212 = and_r(v981, v1211);
																v1213 = bsl_r(v1212, splat(if false { u32::MAX } else { 0 }), v451);
																(v775, v776, v777, v778, v779, v780) = (v975, v1209, v979, v976, v977, v1213);
																break 'b104;
															}
														} else {
															(v775, v776, v777, v778, v779, v780) = (v975, v767, v979, v976, v977, v451);
															break 'b104;
														}
													} else {
														(v775, v776, v777, v778, v779, v780) = (v812, v767, v813, v449, v816, v451);
														break 'b104;
													}
												}
											} else {
												(v775, v776, v777, v778, v779, v780) = (v766, v767, v768, v449, v450, v451);
												break 'b104;
											}
										}
										v781 = bic_r(v462, v775);
										v782 = any(&v781);
										if v782 {
											v1335 = v444.wrapping_add(1u32);
											(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v781, v1335, v487, v776, v775, v777, v778, v779, v780);
											continue 'l31;
										} else {
											(v454, v455, v456) = (v775, v776, v777);
											break 'b43;
										}
									} else {
										(v454, v455, v456) = (v447, v446, v448);
										break 'b43;
									}
								} else {
									(v454, v455, v456) = (v447, v446, v448);
									break 'b43;
								}
							}
							v457 = bic_r(v297, v454);
							v458 = any(&v457);
							if v458 {
								'b60: {
									v1338 = and_r(v457, v218);
									v1339 = any(&v1338);
									if v1339 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1338, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(0u32 as u32));
										v1389 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
										sta_u32(v232, v1338, v1389);
										v1391 = bsl_r(v1338, splat(0u32 as u32), v456);
										v1392 = orr_r(v454, v1338);
										(v1395, v1396) = (v1392, v1391);
										break 'b60;
									} else {
										(v1395, v1396) = (v454, v456);
										break 'b60;
									}
								}
								v1397 = bic_r(v457, v1395);
								v1398 = any(&v1397);
								if v1398 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1397, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, splat(4294967295u32 as u32));
									(v1443, v1444, v1445, v1446, v1447) = (v1397, 0u32, v1396, v1395, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1448 = any(&v1443);
											if v1448 {
												v1457 = clt_r(splat(v1444 as u32), v127);
												v1458 = and_r(v1443, v1457);
												v1459 = any(&v1458);
												if v1459 {
													'b96: {
														v1463 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1458, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1444 as i64)) as u64));
														v1465 = ceq_r(v1463, splat(4294967295u32 as u32));
														v1466 = and_r(v1458, v1465);
														v1467 = bsl_r(v1466, splat(8u32 as u32), v1445);
														v1468 = orr_r(v1446, v1466);
														v1469 = bic_r(v1458, v1468);
														v1470 = any(&v1469);
														if v1470 {
															'b105: {
																v1473 = cat_w(v1463, R([vdupq_n_u32(0); 1]));
																v1474 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1475 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1469, a0, v88, v1473, v1474);
																v1476 = add_r(v455, splat(8u32 as u32));
																v1478 = add_r(v1476, splat(4u32.wrapping_mul(v1444) as u32));
																v1480 = ceq_r(v1475, splat(1u32 as u32));
																v1481 = and_r(v1469, v1480);
																v1482 = bic_r(v1469, v1480);
																v1483 = any(&v1481);
																if v1483 {
																	v1492 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1493 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1481, a1, a4, v455, v1492);
																	v1495 = ceq_r(v1493, splat(4294967295u32 as u32));
																	v1496 = and_r(v1481, v1495);
																	v1497 = bsl_r(v1496, splat(6u32 as u32), v1467);
																	v1498 = orr_r(v1468, v1496);
																	v1499 = bic_r(v1481, v1498);
																	v1500 = bsl_r(v1499, splat(2u32 as u32), v1475);
																	v1506 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1493, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1499);
																	v1507 = bsl_r(v1499, v1506, splat(0u32 as u32));
																	(v1510, v1511, v1512, v1513) = (v1500, v1497, v1498, v1507);
																	break 'b105;
																} else {
																	(v1510, v1511, v1512, v1513) = (v1475, v1467, v1468, splat(0u32 as u32));
																	break 'b105;
																}
															}
															v1515 = ceq_r(v1510, splat(6u32 as u32));
															v1516 = and_r(v1482, v1515);
															v1517 = bic_r(v1482, v1515);
															v1518 = bsl_r(v1516, splat(6u32 as u32), v1511);
															v1519 = orr_r(v1512, v1516);
															v1521 = ceq_r(v1510, splat(0u32 as u32));
															v1522 = and_r(v1517, v1521);
															v1523 = bsl_r(v1522, splat(8u32 as u32), v1518);
															v1524 = orr_r(v1519, v1522);
															v1525 = bic_r(v1469, v1524);
															v1526 = any(&v1525);
															if v1526 {
																v1530 = bsl_r(v1525, orr_r(v1447, splat(1u32.wrapping_shl(v1444 as u32) as u32)), v1447);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1478)), R([vdupq_n_u32(0); 1]))), v1525, v1510);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1478, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1525, v1513);
																v1546 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1478, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1547 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1546, v1525, (lo::<1, 2>(v1547)));
																v1554 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1478, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1555 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1554, v1525, (lo::<1, 2>(shr64(v1555, (32u64 as u32) % 64))));
																(v1486, v1487, v1488) = (v1524, v1523, v1530);
																break 'b96;
															} else {
																(v1486, v1487, v1488) = (v1524, v1523, v1447);
																break 'b96;
															}
														} else {
															(v1486, v1487, v1488) = (v1468, v1467, v1447);
															break 'b96;
														}
													}
													v1489 = bic_r(v1458, v1486);
													v1490 = any(&v1489);
													if v1490 {
														v1562 = v1444.wrapping_add(1u32);
														(v1443, v1444, v1445, v1446, v1447) = (v1489, v1562, v1487, v1486, v1488);
														continue 'l69;
													} else {
														(v1450, v1451, v1452) = (v1486, v1488, v1487);
														break 'b80;
													}
												} else {
													(v1450, v1451, v1452) = (v1446, v1447, v1445);
													break 'b80;
												}
											} else {
												(v1450, v1451, v1452) = (v1446, v1447, v1445);
												break 'b80;
											}
										}
										v1453 = bic_r(v1397, v1450);
										v1454 = any(&v1453);
										if v1454 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1453, v1451);
											v1571 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
											sta_u32(v232, v1453, v1571);
											v1573 = bsl_r(v1453, splat(0u32 as u32), v1452);
											v84 = v1573;
											break 'b5;
										} else {
											v84 = v1452;
											break 'b5;
										}
									}
								} else {
									v84 = v1396;
									break 'b5;
								}
							} else {
								v84 = v456;
								break 'b5;
							}
						}
					} else {
						v84 = v295;
						break 'b5;
					}
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v82 = ida3dd61f49414cae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}


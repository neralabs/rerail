//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73d3b841a483b1c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 37376);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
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
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73e4ef422ad0dca8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v158: R<2>;
	let mut v162: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: R<1>;
	let mut v178: u32;
	let mut v182: R<1>;
	let mut v184: R<2>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 41472);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = ic83a5d3c3daa8ab0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, splat64(v118 as u64), splat64(v124 as u64), splat64(v121 as u64), v85, v125, 5u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				'b15: {
					v135 = fla(cx.fp as u64 + 20736, 48);
					v136 = v71.wrapping_add(24u64);
					v137 = (((v136 as u64)) as *const u32).read_unaligned();
					v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
					v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
					v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = fla(cx.fp as u64 + 22272, 48);
					v148 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v149 = bic_r(v131, v148);
					v151 = splat(if ((v141 == v141)) { u32::MAX } else { 0 });
					v152 = bic_r(v131, v151);
					v153 = orr_r(v149, v152);
					v154 = any(&v153);
					if v154 {
						i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, splat64(v138 as u64), splat64(v141 as u64), 8u32, v143, v145);
						v158 = fla(cx.fp as u64 + 27648, 48);
						cpyb((cx.fp as u64 + 22272), (cx.fp as u64 + 27648), &v131, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
						v162 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v162 as u64); 8], &v131, 48);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22272), &v131, 48);
				v167 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v167);
				v170 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v170);
				v172 = (((v122 as u64)) as *const u32).read_unaligned();
				v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v172);
				v174 = (((v136 as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v174);
				v176 = ic5a2bd446b1ac265(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, splat64(v57 as u64), splat64(v118 as u64), splat64(v168 as u64), splat64(v171 as u64), splat64(v173 as u64), splat64(v175 as u64), v135, splat64(v121 as u64), v85, v126, 5u32, splat64(0u64 as u64), splat(0u32 as u32));
				v178 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v178 as u32), v85), splat(3u32 as u32))));
				v184 = add64(splat64(v121 as u64), cat_w(v182, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v182); stj_u32(v131, orr_r(splat(1342177280u32 as u32), v176), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_xprobe`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i740bcdd3f2431a1e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v139: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	v2 = k;
	v8 = 0u32;
	v17 = false;
	v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v23, v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(if v17 { u32::MAX } else { 0 }), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v33 = any(&v23);
			if v33 {
				v61 = add_r(a1, splat(8u32 as u32));
				v64 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v23, v61), 1);
				v65 = bsl_r(v23, v64, v25);
				v66 = clt_r(v24, v65);
				v69 = and_r(v66, clt_r(v26, splat(2u32 as u32)));
				v70 = and_r(v23, v69);
				v71 = any(&v70);
				if v71 {
					'b9: {
						v78 = bsl_r(v70, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v24)))), v27);
						v79 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v70, v21, a2, v24);
						v80 = ceq_r(v79, splat(4294967295u32 as u32));
						v81 = v80;
						v82 = bic_r(v70, v81);
						v83 = any(&v82);
						if v83 {
							v88 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v82, v78), 1);
							v89 = ceq_r(v88, splat(2u32 as u32));
							v91 = orr_r(v89, ceq_r(v88, splat(4u32 as u32)));
							v94 = bsl_r(v82, orr_r(v91, ceq_r(v88, splat(5u32 as u32))), v28);
							v96 = bsl_r(v82, ceq_r(v94, R([vdupq_n_u32(0); 1])), v80);
							(v99, v100) = (v96, v94);
							break 'b9;
						} else {
							(v99, v100) = (v80, v28);
							break 'b9;
						}
					}
					'b14: {
						v101 = v99;
						v102 = and_r(v70, v101);
						v103 = bic_r(v70, v102);
						v104 = any(&v103);
						if v104 {
							'b15: {
								v107 = ceq_r(v26, splat(0u32 as u32));
								v108 = and_r(v103, v107);
								v109 = bic_r(v103, v107);
								v110 = any(&v108);
								if v110 {
									v119 = bsl_r(v108, v79, v29);
									v120 = i709d52a5e9231230(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v108, a0, v78);
									v121 = bsl_w(v108, v120, v30);
									(v124, v125) = (v119, v121);
									break 'b15;
								} else {
									(v124, v125) = (v29, v30);
									break 'b15;
								}
							}
							'b20: {
								v126 = any(&v109);
								if v126 {
									v128 = bsl_r(v109, v79, v31);
									v129 = i709d52a5e9231230(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v109, a0, v78);
									v130 = bsl_w(v109, v129, v32);
									(v133, v134) = (v128, v130);
									break 'b20;
								} else {
									(v133, v134) = (v31, v32);
									break 'b20;
								}
							}
							v136 = bsl_r(v103, add_r(v26, splat(1u32 as u32)), v26);
							(v113, v114, v115, v116, v117) = (v136, v124, v125, v133, v134);
							break 'b14;
						} else {
							(v113, v114, v115, v116, v117) = (v26, v29, v30, v31, v32);
							break 'b14;
						}
					}
					if v71 {
						v139 = bsl_r(v70, add_r(v24, splat(1u32 as u32)), v24);
						(v23, v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v70, v139, v65, v113, v78, v100, v114, v115, v116, v117);
						continue 'l1;
					} else {
						(v35, v36, v37, v38, v39) = (v113, v114, v116, v115, v117);
						break 'b6;
					}
				} else {
					(v35, v36, v37, v38, v39) = (v26, v29, v31, v30, v32);
					break 'b6;
				}
			} else {
				(v35, v36, v37, v38, v39) = (v26, v29, v31, v30, v32);
				break 'b6;
			}
		}
		v40 = fla(cx.fp as u64 + 10240, 352);
		v41 = fla(cx.fp as u64 + 21504, 352);
		i09b12fcc914a4d7b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v2, a0, a3);
		v43 = fla(cx.fp as u64 + 61440, 352);
		cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 61440), &v2, 352);
		cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 21504), &v2, 352);
		v46 = fla(cx.fp as u64 + 10540, 352);
		{ let i = words1(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64 + 10540)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v48 = fla(cx.fp as u64 + 10520, 352);
		v49 = cat_w(v36, R([vdupq_n_u32(0); 1]));
		{ let i = words1(iota(0)); stj_u64(v2, orr_r(v49, shl64(cat_w(v37, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 10520)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v54 = fla(cx.fp as u64 + 10504, 352);
		{ let i = words1(iota(0)); stj_u64(v2, v38, |j| (((cx.fp as u64 + 10504)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v56 = fla(cx.fp as u64 + 10512, 352);
		{ let i = words1(iota(0)); stj_u64(v2, v39, |j| (((cx.fp as u64 + 10512)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 32768, 352);
		cpyb((cx.fp as u64 + 32768), (cx.fp as u64 + 10240), &v2, 352);
		return ;
	}
}

/// `ix_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7419084ca3bb5d52(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v23: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = ic5f5391ea213971a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v51 = bsl_r(v27, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v27, v51, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i742ad923433ab0b3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v21 = fla(cx.fp as u64 + 4096, 32);
		v22 = add64(a0, splat64(68u64 as u64));
		v23 = lda_u32(v22, v2);
		v25 = clt_r(a1, v23);
		v26 = bic_r(v2, v25);
		v27 = lda_u32(v22, v26);
		v28 = add64(a0, splat64(80u64 as u64));
		v29 = lda_u32(v28, v26);
		v32 = clt_r(a1, add_r(v27, v29));
		v33 = bic_r(v26, v32);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v26, bsl_r(v33, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v37 = fla(cx.fp as u64 + 4100, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64 + 4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v39 = fla(cx.fp as u64 + 4104, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64 + 4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v41 = fla(cx.fp as u64 + 4108, 32);
		v42 = lda_u32(v22, v2);
		v44 = clt_r(a1, v42);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u32(v22, v45);
			v49 = lda_u32(v28, v45);
			v52 = clt_r(a1, add_r(v48, v49));
			v53 = and_r(v45, v52);
			v54 = bic_r(v45, v52);
			v55 = lda_u32(v22, v53);
			v56 = sub_r(a1, v55);
			v57 = lda_u32(v22, v54);
			v58 = sub_r(a1, v57);
			v59 = lda_u32(v28, v54);
			v62 = bsl_r(v45, bsl_r(v54, sub_r(v58, v59), v56), splat(0u32 as u32));
			v65 = v62;
			break 'b3;
		} else {
			v65 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v65, |j| (((cx.fp as u64 + 4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v67 = fla(cx.fp as u64 + 4112, 32);
		v68 = add64(a0, splat64(72u64 as u64));
		v69 = lda_u32(v68, v2);
		v71 = ceq_r(v69, splat(2u32 as u32));
		v72 = bic_r(v2, v71);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v72, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v76 = fla(cx.fp as u64 + 4116, 32);
		v77 = lda_u32(v68, v2);
		v79 = ceq_r(v77, splat(2u32 as u32));
		v80 = and_r(v2, v79);
		v81 = bic_r(v2, v79);
		v82 = any(&v80);
		if v82 {
			v85 = lda_u32(add64(a0, splat64(64u64 as u64)), v80);
			v86 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
			v87 = sub_r(v85, v86);
			v89 = clt_r(splat(4096u32 as u32), v87);
			v90 = bic_r(v80, v89);
			v91 = bsl_r(v90, v87, splat(4096u32 as u32));
			v94 = v91;
			break 'b6;
		} else {
			v94 = splat(v9 as u32);
			break 'b6;
		}
	}
	v96 = lda_u32(add64(a0, splat64(64u64 as u64)), v81);
	{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v81, v96, v94), |j| (((cx.fp as u64 + 4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v99 = fla(cx.fp as u64 + 4120, 32);
	v100 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
	v101 = R(core::array::from_fn(|r| vshlq_u32(v100.0[r], vdupq_n_s32(-7))));
	v103 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v105 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, add_r(v103, mul_r(add_r(mul_r(add_r(mul_r(a1, v105), v101), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64 + 4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v113 = fla(cx.fp as u64 + 4124, 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64 + 4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v115 = fla(cx.fp as u64 + 5120, 32);
	cpyb((cx.fp as u64 + 5120), (cx.fp as u64 + 4096), &v2, 32);
	return ;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i743d0a619a194e06(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	v1 = k;
	v10 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = i4fe43e6d8ebc1b10(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i0af69fe33fbb62a8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `ch_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i745ae8cff6b64abc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v15: i64;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v32: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v56: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v61: R<1>;
	let mut v65: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v112: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v15 = 0i64;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30, v31) = (v1, splat(12u32 as u32), splat(v8 as u32), v6, splat64(v15 as u64));
			'l3: loop {
				'b9: {
					v32 = any(&v27);
					if v32 {
						v38 = clt_r(v28, a2);
						v39 = and_r(v27, v38);
						v40 = any(&v39);
						if v40 {
							v48 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v28, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v39);
							(v51, v52, v53, v54, v55) = (v39, splat(0u32 as u32), v29, v30, v31);
							'l10: loop {
								'b15: {
									v56 = any(&v51);
									if v56 {
										v68 = clt_r(v52, v48);
										v69 = and_r(v51, v68);
										v70 = any(&v69);
										if v70 {
											'b20: {
												v73 = add_r(v28, splat(8u32 as u32));
												v75 = add_r(v73, mul_r(splat(4u32 as u32), v52));
												v77 = cge_r(v75, a2);
												v78 = and_r(v69, v77);
												v79 = bsl_r(v78, splat(4294967295u32 as u32), v53);
												v80 = orr_r(v54, v78);
												v81 = bic_r(v69, v80);
												v82 = any(&v81);
												if v82 {
													'b21: {
														v89 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v75)), R([vdupq_n_u32(0); 1]))), v81);
														v90 = ceq_r(v89, splat(1u32 as u32));
														v91 = v90;
														v92 = and_r(v81, v91);
														v93 = any(&v92);
														if v93 {
															v104 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v75, splat(2u32 as u32))));
															v107 = lda_u32(add64(a0, cat_w(v104, R([vdupq_n_u32(0); 1]))), v92);
															v108 = cat_w(v107, R([vdupq_n_u32(0); 1]));
															v112 = lda_u32(add64(a0, cat_w(add_r(v104, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
															v117 = bsl_w(v92, orr_r(v108, shl64(cat_w(v112, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v55);
															v119 = bsl_r(v92, eq64(v117, a3), v90);
															(v122, v123) = (v119, v117);
															break 'b21;
														} else {
															(v122, v123) = (v90, v55);
															break 'b21;
														}
													}
													v124 = v122;
													v125 = and_r(v81, v124);
													v126 = bsl_r(v125, v75, v79);
													v127 = orr_r(v80, v125);
													(v96, v97, v98) = (v127, v126, v123);
													break 'b20;
												} else {
													(v96, v97, v98) = (v80, v79, v55);
													break 'b20;
												}
											}
											v99 = bic_r(v69, v96);
											v100 = any(&v99);
											if v100 {
												v130 = bsl_r(v99, add_r(v52, splat(1u32 as u32)), v52);
												(v51, v52, v53, v54, v55) = (v99, v130, v97, v96, v98);
												continue 'l10;
											} else {
												(v58, v59, v60) = (v96, v97, v98);
												break 'b15;
											}
										} else {
											(v58, v59, v60) = (v54, v53, v55);
											break 'b15;
										}
									} else {
										(v58, v59, v60) = (v54, v53, v55);
										break 'b15;
									}
								}
								v61 = bic_r(v39, v58);
								v65 = bsl_r(v61, add_r(v28, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v48))), v28);
								(v27, v28, v29, v30, v31) = (v61, v65, v59, v58, v60);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v34 = bic_r(v1, v30);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v29);
				v25 = v35;
				break 'b4;
			}
		} else {
			v23 = ieb8e2c9212abc90c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2, a3);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7486fee4aa10c742(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i81773d5625caefbd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v0, 80);
	v10 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, a3);
	return v10;
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74bdb97ffe940ecb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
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
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: u64;
	let mut v168: u64;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: u64;
	let mut v183: R<2>;
	let mut v185: R<1>;
	v9 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 55296);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v9, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v9, v97);
		v99 = bic_r(v9, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 57856, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v99, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v99, 64);
					break 'b13;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 38400, 64);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v99, 64);
				v143 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(8u64 as u64)), v99);
				v148 = ceq_r(cne_r(v145, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v149 = and_r(v99, v148);
				v150 = any(&v149);
				if v150 {
					id4f405f34071d6e5(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v149, v111, v140);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				i8870bac221653edb(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v111, v117, v140, 0u64);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v99, 64);
				v157 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v159 = lda_u32(add64(v157, splat64(8u64 as u64)), v99);
				v162 = ceq_r(cne_r(v159, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v163 = and_r(v99, v162);
				v164 = any(&v163);
				if v164 {
					v166 = v77.wrapping_add(372u64);
					v168 = (((v140.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v166 as u64)) as *mut u32).write_unaligned(((v168 as u32)));
					break 'b19;
				} else {
					break 'b19;
				}
			}
			cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v99, 64);
			v174 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
			v176 = lda_u32(add64(v174, splat64(8u64 as u64)), v99);
			v178 = cne_r(v176, splat(0u32 as u32));
			v179 = and_r(v99, v178);
			v180 = any(&v179);
			if v180 {
				v182 = v77.wrapping_add(360u64);
				v183 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v185 = lda_u32(add64(v183, splat64(8u64 as u64)), v179);
				(((v182 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v185))[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_end_stated`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i750166aa705ecc8d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<2>;
	v0 = k;
	v6 = i653405bba6b6422f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v7 = i33b0f374eca0e536(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
	return add_r(v6, (lo::<1, 2>(v7)));
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i751304405eaf737c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v267: u32;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v202: R<1>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v243: R<1>;
	let mut v278: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v244: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v280: R<1>;
	let mut v246: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v294: u32;
	let mut v295: u32;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v307: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<2>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v262: R<1>;
	let mut v333: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v377: u32;
	let mut v341: u32;
	let mut v342: u32;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v365: R<2>;
	let mut v368: R<1>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v374: R<1>;
	v10 = k;
	v40 = 0u32;
	v59 = (l64(a3)[first(&v10)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v10, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 40448);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v10, v73);
		v75 = bic_r(v10, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				v140 = cne_r(v107, splat(0u32 as u32));
				v141 = and_r(v136, v140);
				v142 = orr_r(v135, v141);
				v143 = bic_r(v136, v142);
				v144 = any(&v143);
				if v144 {
					'b16: {
						v148 = lda_u32(add64(v88, splat64(0u64 as u64)), v143);
						v149 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v143, v65, v148);
						v151 = lda_u32(add64(v88, splat64(4u64 as u64)), v143);
						v152 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v143, v65, v151);
						v154 = lda_u32(add64(v94, splat64(12u64 as u64)), v143);
						v156 = lda_u32(add64(v94, splat64(8u64 as u64)), v143);
						v158 = lda_u32(add64(v152, splat64(320u64 as u64)), v143);
						v160 = ceq_r(v156, splat(4u32 as u32));
						v161 = and_r(v143, v160);
						v162 = any(&v161);
						if v162 {
							v166 = lda_u32(add64(v152, splat64(352u64 as u64)), v161);
							v167 = ceq_r(v166, splat(0u32 as u32));
							v168 = v167;
							v169 = bic_r(v161, v168);
							v171 = lda_u32(add64(v152, splat64(356u64 as u64)), v169);
							v174 = orr_r(v167, cne_r(v171, splat(0u32 as u32)));
							v175 = and_r(v161, v174);
							v176 = orr_r(v142, v175);
							v177 = bic_r(v161, v176);
							v178 = any(&v177);
							if v178 {
								v186 = lda_u32(add64(v152, splat64(364u64 as u64)), v177);
								v188 = lda_u32(add64(v152, splat64(368u64 as u64)), v177);
								(v191, v192, v193) = (v177, splat(0u32 as u32), splat(v40 as u32));
								'l17: loop {
									v194 = any(&v191);
									if v194 {
										v197 = clt_r(v192, v158);
										v198 = and_r(v191, v197);
										v199 = any(&v198);
										if v199 {
											'b33: {
												v202 = mul_r(splat(8u32 as u32), v192);
												v207 = add64(v152, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
												v208 = lda_u32(v207, v198);
												v214 = lda_u32(add64(v152, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v198);
												v215 = cne_r(v214, splat(0u32 as u32));
												v216 = ceq_r(v186, splat(1u32 as u32));
												v218 = and_r(v216, ceq_r(v208, splat(1u32 as u32)));
												v219 = v218;
												v220 = and_r(v198, v219);
												v226 = lda_u32(add64(v152, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v220);
												v229 = and_r(v218, ceq_r(v226, v188));
												v230 = and_r(v198, v229);
												v231 = bic_r(v198, v229);
												v232 = any(&v230);
												if v232 {
													v235 = v215;
													v236 = and_r(v230, v235);
													v237 = bic_r(v230, v235);
													v239 = bsl_r(v237, splat(5u32 as u32), bsl_r(v236, splat(2u32 as u32), v193));
													sta_u32(v207, v230, v239);
													v243 = v239;
													break 'b33;
												} else {
													v243 = v193;
													break 'b33;
												}
											}
											'b43: {
												v244 = any(&v231);
												if v244 {
													v246 = ceq_r(v186, splat(2u32 as u32));
													v250 = and_r(and_r(v246, ceq_r(v208, splat(3u32 as u32))), v215);
													v251 = and_r(v231, v250);
													v252 = any(&v251);
													if v252 {
														sta_u32(v207, v251, splat(6u32 as u32));
														break 'b43;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											}
											v255 = bic_r(v198, v176);
											v256 = any(&v255);
											if v256 {
												v262 = bsl_r(v255, add_r(v192, splat(1u32 as u32)), v192);
												(v191, v192, v193) = (v255, v262, v243);
												continue 'l17;
											} else {
												v181 = v176;
												break 'b16;
											}
										} else {
											v181 = v176;
											break 'b16;
										}
									} else {
										v181 = v176;
										break 'b16;
									}
								}
							} else {
								v181 = v176;
								break 'b16;
							}
						} else {
							v181 = v142;
							break 'b16;
						}
					}
					v182 = bic_r(v143, v181);
					v183 = any(&v182);
					if v183 {
						'b27: {
							if v183 {
								(v267, v268, v269) = (0u32, splat(v40 as u32), splat64(0u64 as u64));
								'l26: loop {
									(v275, v276, v277) = (v182, splat(0u32 as u32), splat(0u32 as u32));
									'l30: loop {
										'b40: {
											v278 = any(&v275);
											if v278 {
												v289 = clt_r(v276, v158);
												v290 = and_r(v275, v289);
												v291 = any(&v290);
												if v291 {
													v294 = (words1(v154)[first(&v290)] as u32);
													v295 = (words1(v156)[first(&v290)] as u32);
													v296 = i5432588f837b9258(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v290, v149, v152, v276, v294, v295);
													v298 = ceq_r(v296, splat(v267 as u32));
													v299 = and_r(v290, v298);
													v301 = bsl_r(v299, add_r(v277, splat(1u32 as u32)), v277);
													v302 = bic_r(v290, v181);
													v303 = any(&v302);
													if v303 {
														v307 = bsl_r(v302, add_r(v276, splat(1u32 as u32)), v276);
														(v275, v276, v277) = (v302, v307, v301);
														continue 'l30;
													} else {
														v280 = v301;
														break 'b40;
													}
												} else {
													v280 = v277;
													break 'b40;
												}
											} else {
												v280 = v277;
												break 'b40;
											}
										}
										'b51: {
											v282 = ceq_r(v280, splat(0u32 as u32));
											v283 = and_r(v182, v282);
											v284 = bic_r(v182, v283);
											v285 = bic_r(v284, v181);
											v286 = any(&v285);
											if v286 {
												v314 = lda_u32(add64(v88, splat64((((2u32.wrapping_add(v267) as u64)).wrapping_mul(4u64)) as u64)), v285);
												v315 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v285, v65, v314);
												v316 = (words1(v280)[first(&v285)] as u32);
												v317 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v285, v315, v316);
												v319 = ceq_r(v317, splat(4294967295u32 as u32));
												v320 = and_r(v285, v319);
												v321 = bic_r(v285, v319);
												v323 = bsl_r(v321, v317, bsl_r(v320, splat(268435455u32 as u32), v268));
												(v329, v330, v331, v332) = (v285, splat(0u32 as u32), v323, v269);
												'l50: loop {
													v333 = any(&v329);
													if v333 {
														v336 = clt_r(v330, v158);
														v337 = and_r(v329, v336);
														v338 = any(&v337);
														if v338 {
															'b64: {
																v341 = (words1(v154)[first(&v337)] as u32);
																v342 = (words1(v156)[first(&v337)] as u32);
																v343 = i5432588f837b9258(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v337, v149, v152, v330, v341, v342);
																v345 = cne_r(v343, splat(v267 as u32));
																v346 = and_r(v337, v345);
																v347 = bic_r(v337, v346);
																v348 = bic_r(v347, v181);
																v349 = any(&v348);
																if v349 {
																	sta_u32(add64(v152, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v330), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v348, v331);
																	v360 = cne_r(v331, splat(268435455u32 as u32));
																	v361 = and_r(v348, v360);
																	v363 = bsl_r(v361, add_r(v331, splat(1u32 as u32)), v331);
																	v365 = bsl_w(v361, add64(v332, splat64(1u64 as u64)), v332);
																	(v368, v369) = (v363, v365);
																	break 'b64;
																} else {
																	(v368, v369) = (v331, v332);
																	break 'b64;
																}
															}
															v370 = bic_r(v337, v181);
															v371 = any(&v370);
															if v371 {
																v374 = bsl_r(v370, add_r(v330, splat(1u32 as u32)), v330);
																(v329, v330, v331, v332) = (v370, v374, v368, v369);
																continue 'l50;
															} else {
																(v326, v327) = (v323, v369);
																break 'b51;
															}
														} else {
															(v326, v327) = (v323, v332);
															break 'b51;
														}
													} else {
														(v326, v327) = (v323, v332);
														break 'b51;
													}
												}
											} else {
												(v326, v327) = (v268, v269);
												break 'b51;
											}
										}
										if v183 {
											v377 = v267.wrapping_add(1u32);
											if v183 {
												if ((v377 < 8u32)) {
													(v267, v268, v269) = (v377, v326, v327);
													continue 'l26;
												} else {
													v271 = v327;
													break 'b27;
												}
											} else {
												v271 = v327;
												break 'b27;
											}
										} else {
											v271 = v327;
											break 'b27;
										}
									}
								}
							} else {
								v271 = splat64(0u64 as u64);
								break 'b27;
							}
						}
						if v183 {
							v385 = add64(v152, splat64(344u64 as u64));
							v386 = lda_u64(v385, v182);
							sta_u64(v385, v182, add64(v386, v271));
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
		} else {
			return ;
		}
	} else {
		i7e80bd46a7b11226(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75391c46a602dd91(cx: Cx) {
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
	i9d71db37403acf06(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i759b1cad992e3ca2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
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
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v162: R<2>;
	let mut v164: u64;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v176: u32;
	let mut v186: R<1>;
	let mut v190: R<1>;
	v10 = k;
	v40 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64 + 7936);
	v57 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64 + 50688);
	{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v56 as u64) as *mut u8, 176); }
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla(cx.fp as u64 + 26624, 4);
				{ let i = words1(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla(cx.fp as u64 + 19968, 200);
				v118 = fla(cx.fp as u64 + 26368, 4);
				v119 = ib4f76753762f3924(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, splat64(v56 as u64), v70, v73, v84, v117, v118);
				v120 = fla(cx.fp as u64 + 27136, 136);
				zrob((cx.fp as u64 + 27136), &v103, 136);
				zro(at((cx.fp as u64 + 27136), iota(0), 136), &v103, 32);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64 + 27136)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v124 = fla(cx.fp as u64 + 27168, 136);
				zro(at((cx.fp as u64 + 27168), iota(0), 136), &v103, 32);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64 + 27168)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v127 = fla(cx.fp as u64 + 27200, 136);
				zro(at((cx.fp as u64 + 27200), iota(0), 136), &v103, 64);
				{ let i = words1(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64 + 27200)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v130 = fla(cx.fp as u64 + 27264, 136);
				{ let i = words1(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 27264)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v132 = fla(cx.fp as u64 + 27268, 136);
				{ let i = words1(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 27268)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v134 = i4ea2e51008dc34c5(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v136);
				v138 = fla(cx.fp as u64 + 33792, 176);
				cpy(at((cx.fp as u64 + 33792), iota(0), 176), [(v56 as u64); 8], &v103, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v103, v138, splat(((v140 as u32)) as u32));
				v144 = (((v70.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v144);
				v147 = lda_u64(add64(v142, splat64(328u64 as u64)), v103);
				v148 = lo::<1, 2>(v147);
				if v104 {
					(v151, v152) = (splat(v40 as u32), 0u32);
					'l13: loop {
						v156 = bsl_r(v103, add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v148, splat(1u32 as u32)))), v151);
						v160 = add_r(v156, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(v152 as u32))));
						v162 = add64(splat64(v137 as u64), cat_w(v160, R([vdupq_n_u32(0); 1])));
						v164 = ((v152 as u64)).wrapping_mul(4u64);
						v166 = ld_u32(((cx.fp as u64 + 27136).wrapping_add((v164 as u64))) as *const u8, iota(0), 136);
						{ let i = words1(v160); stj_u32(v103, v166, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v176 = v152.wrapping_add(1u32);
							if v104 {
								if ((v176 < 8u32)) {
									(v151, v152) = (v156, v176);
									continue 'l13;
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					}
				} else {
					break 'b14;
				}
			}
			v170 = cne_r(v134, splat(4294967295u32 as u32));
			v171 = and_r(v103, v170);
			v172 = any(&v171);
			if v172 {
				v186 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v148, splat(1u32 as u32))));
				v190 = add_r(v186, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words1(v190); stj_u32(v171, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75c58a82623a249a(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v95: R<2>;
	let mut v99: u64;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v110: u64;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, false);
					v33 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v3, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v13, a1, a2, false);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v3, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v3, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, splat(v63 as u32));
			v65 = fla(cx.fp as u64 + 39424, 64);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v3, 64);
			v67 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v3);
			v71 = cne_r(v69, splat(0u32 as u32));
			v72 = bic_r(v3, v71);
			v73 = any(&v72);
			if v73 {
				'b14: {
					v75 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v77 = lda_u32(add64(v75, splat64(20u64 as u64)), v72);
					cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v72, 64);
					v79 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v81 = lda_u32(add64(v79, splat64(0u64 as u64)), v72);
					v83 = cgt_r(v77, v81);
					v84 = bic_r(v72, v83);
					v85 = bsl_r(v84, v81, v77);
					v86 = fla(cx.fp as u64 + 25088, 216);
					v87 = (l64(v24)[first(&v72)] as u64);
					v89 = eq64(v24, splat64(v87 as u64));
					v90 = bic_r(v72, v89);
					v91 = any(&v90);
					if v91 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v95 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v72, 216);
						break 'b14;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v87);
						v99 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v99 as u64); 8], &v72, 216);
						break 'b14;
					}
				}
				'b17: {
					v102 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v103 = fla(cx.fp as u64 + 32000, 216);
					if v91 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v106 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v72, 216);
						break 'b17;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v87);
						v110 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v110 as u64); 8], &v72, 216);
						break 'b17;
					}
				}
				v114 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v115 = add_r(v102, v114);
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v72, 64);
				v117 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v119 = lda_u32(add64(v117, splat64(4u64 as u64)), v72);
				v120 = mul_r(v115, v119);
				v122 = cgt_r(v85, v120);
				v123 = bic_r(v72, v122);
				v125 = bsl_r(v72, bsl_r(v123, v120, v85), splat(0u32 as u32));
				v30 = v125;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i8b0e4d11421f501f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `enc_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75ce769e2e922399(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v46: u64;
	let mut v47: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: R<1>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v91: u64;
	let mut v93: R<2>;
	let mut v95: u32;
	let mut v97: u32;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v143: u32;
	let mut v145: R<1>;
	'b5: {
		v2 = k;
		v33 = (l64(a1)[first(&v2)] as u64);
		v35 = eq64(a1, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = (l64(a3)[first(&v2)] as u64);
		v39 = eq64(a3, splat64(v37 as u64));
		v40 = bic_r(v2, v39);
		v41 = orr_r(v36, v40);
		v42 = any(&v41);
		if v42 {
			v46 = a0.wrapping_add(((a2.wrapping_add(0u32) as u64)));
			v47 = lda_u32(a3, v2);
			(((v46 as u64)) as *mut u32).write_unaligned((words1(v47)[last(&v2)] as u32));
			v51 = a0.wrapping_add(((a2.wrapping_add(4u32) as u64)));
			v53 = lda_u32(add64(a3, splat64(4u64 as u64)), v2);
			(((v51 as u64)) as *mut u32).write_unaligned((words1(v53)[last(&v2)] as u32));
			v57 = a0.wrapping_add(((a2.wrapping_add(8u32) as u64)));
			v59 = lda_u32(add64(a3, splat64(16u64 as u64)), v2);
			(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v2)] as u32));
			v63 = a0.wrapping_add(((a2.wrapping_add(12u32) as u64)));
			v65 = lda_u32(add64(a3, splat64(8u64 as u64)), v2);
			(((v63 as u64)) as *mut u32).write_unaligned((words1(v65)[last(&v2)] as u32));
			v67 = a2.wrapping_add(16u32);
			v69 = a0.wrapping_add(((v67 as u64)));
			v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v2);
			(((v69 as u64)) as *mut u32).write_unaligned((words1(v71)[last(&v2)] as u32));
			(((a0.wrapping_add(((v67.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v79 = a0.wrapping_add(((a2.wrapping_add(24u32) as u64)));
			v81 = lda_u64(add64(a3, splat64(24u64 as u64)), v2);
			(((v79 as u64)) as *mut i64).write_unaligned((l64(v81)[last(&v2)] as i64));
			v85 = a0.wrapping_add(((a2.wrapping_add(32u32) as u64)));
			v87 = lda_u64(add64(a3, splat64(32u64 as u64)), v2);
			(((v85 as u64)) as *mut i64).write_unaligned((l64(v87)[last(&v2)] as i64));
			v91 = a0.wrapping_add(((a2.wrapping_add(40u32) as u64)));
			v93 = lda_u64(add64(a3, splat64(40u64 as u64)), v2);
			(((v91 as u64)) as *mut i64).write_unaligned((l64(v93)[last(&v2)] as i64));
			v95 = a2.wrapping_add(48u32);
			i5340ab61083355c1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v95, 0u32, 0u32, 8u32);
			v97 = a2.wrapping_add(56u32);
			i5340ab61083355c1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v97, 0u32, 0u32, 8u32);
			v99 = lda_u32(a3, v2);
			v101 = ceq_r(v99, splat(0u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				v111 = lda_u64(add64(a3, splat64(48u64 as u64)), v103);
				v112 = lo::<1, 2>(v111);
				v114 = lda_u64(add64(a3, splat64(56u64 as u64)), v103);
				v115 = lo::<1, 2>(v114);
				v118 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a8, 1u32, mul_r(splat(8u32 as u32), add_r(v112, v115)), 8u32);
				v120 = ceq_r(v118, splat(4294967295u32 as u32));
				v121 = and_r(v103, v120);
				v122 = bsl_r(v121, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
				v123 = orr_r(v102, v121);
				v124 = bic_r(v103, v123);
				v125 = any(&v124);
				if v125 {
					ie980564791373f69(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v124, a0, v95, v118, v112, 8u32);
					v129 = (words1(v112)[first(&v124)] as u32);
					ib771c4a98e47dd8c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v124, a1, a2, v129, 0u32, a4, a5, a6, a7);
					v132 = ceq_r(v115, splat(0u32 as u32));
					v133 = and_r(v124, v132);
					v134 = bsl_r(v133, splat(if true { u32::MAX } else { 0 }), v122);
					v135 = orr_r(v123, v133);
					v136 = bic_r(v124, v135);
					v137 = any(&v136);
					if v137 {
						ie980564791373f69(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v136, a0, v97, add_r(v118, mul_r(splat(8u32 as u32), v112)), v115, 8u32);
						v143 = (words1(v115)[first(&v136)] as u32);
						ib771c4a98e47dd8c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v136, a1, a2, v143, 1u32, a4, a5, a6, a7);
						v145 = bsl_r(v136, splat(if true { u32::MAX } else { 0 }), v134);
						v108 = v145;
						break 'b5;
					} else {
						v108 = v134;
						break 'b5;
					}
				} else {
					v108 = v122;
					break 'b5;
				}
			} else {
				v108 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v106 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, a0, v33, a2, v37, a4, a5, a6, a7, a8);
			v108 = v106;
			break 'b5;
		}
	}
	return v108;
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75daf930dd4d3b48(cx: Cx) {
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
	i0b40dc27ef63546d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75eab1432b382111(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v42: R<1>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = i30e33aa9a44e4bff(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
			v26 = lda_u64(add64(a0, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lo::<1, 2>(v26);
			v30 = cat_w(and_r(v27, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v33 = lda_u32(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v2);
			v37 = lo::<1, 2>(add64(v30, mul64(sx64(v33), splat64((8i64 as i64) as u64))));
			v40 = add_r(v37, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
			v44 = v40;
			break 'b3;
		} else {
			v42 = i2831558e59a53263(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2, a3);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76114c349b010983(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v134 = ic69613501bbf492b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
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
										v163 = i037a70d0f5ded7e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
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

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i762a06a51c8727cf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v41: u64;
	let mut v47: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v0 = k;
		v13 = 8u32.wrapping_mul(a3);
		v19 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v21 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v19 as u32)));
		v27 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v33 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v35 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v33 as u32)));
		v41 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v47 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v53 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v55 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v53 as u32)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v58 = splat(if ((v21 == v21)) { u32::MAX } else { 0 });
		v59 = bic_r(v0, v58);
		v61 = splat(if ((v35 == v35)) { u32::MAX } else { 0 });
		v62 = bic_r(v0, v61);
		v63 = orr_r(v59, v62);
		v65 = splat(if ((v55 == v55)) { u32::MAX } else { 0 });
		v66 = bic_r(v0, v65);
		v67 = orr_r(v63, v66);
		v68 = any(&v67);
		if v68 {
			i4325a9add52c86d8(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, splat64(v21 as u64), splat64(v27 as u64), splat64(v35 as u64), splat64(v41 as u64), splat64(v47 as u64), splat64(v55 as u64), splat64(a2 as u64));
			v71 = fla(cx.fp as u64 + 24576, 168);
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 24576), &v0, 168);
			break 'b3;
		} else {
			i99ba3820a5badddd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, a2);
			v75 = fla(cx.fp as u64 + 24576, 168);
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 24576), &v0, 168);
			break 'b3;
		}
	}
	v78 = fla(cx.fp as u64 + 11776, 168);
	cpyb((cx.fp as u64 + 11776), (cx.fp as u64 + 6400), &v0, 168);
	return ;
}

/// `merge_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i766ffbee94df7b21(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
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
			v109 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			ibc866401c427deab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(8u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `one_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76703138887c29d8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v73: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v67: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v106: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v99: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v150: R<1>;
	let mut v156: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v169: R<2>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v175: bool;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v177: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: R<1>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v15 = false;
	v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a1 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v31 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v32 = v31.wrapping_sub(1u32);
	v34 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), a2));
	v37 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v3, v34), 1);
	v38 = add_r(a2, splat(1u32 as u32));
	v39 = i95d61f205409f8bd(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v20, v32);
	(v41, v42) = (v3, a2);
	'l1: loop {
		'b6: {
			v43 = any(&v41);
			if v43 {
				'b7: {
					v45 = cgt_r(v42, splat(0u32 as u32));
					v46 = v45;
					v47 = and_r(v41, v46);
					v48 = any(&v47);
					if v48 {
						v53 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), sub_r(v42, splat(1u32 as u32))));
						v56 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v47, v53), 1);
						v57 = i2f3eb3ef3d0468ee(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v47, a0, v39, v32, v56, v37);
						v58 = bsl_r(v47, v57, v45);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v45;
						break 'b7;
					}
				}
				v62 = v61;
				v63 = and_r(v41, v62);
				v64 = any(&v63);
				if v64 {
					v67 = bsl_r(v63, sub_r(v42, splat(1u32 as u32)), v42);
					(v41, v42) = (v63, v67);
					continue 'l1;
				} else {
					(v70, v71, v72) = (v3, v38, splat(v10 as u32));
					break 'b6;
				}
			} else {
				(v70, v71, v72) = (v3, v38, splat(v10 as u32));
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v73 = any(&v70);
				if v73 {
					'b15: {
						v76 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v77 = bsl_r(v70, splat(v76 as u32), v72);
						v78 = clt_r(v71, v77);
						v79 = v78;
						v80 = and_r(v70, v79);
						v81 = any(&v80);
						if v81 {
							v85 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v71));
							v88 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v80, v85), 1);
							v89 = i2f3eb3ef3d0468ee(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v80, a0, v39, v32, v88, v37);
							v90 = bsl_r(v80, v89, v78);
							v93 = v90;
							break 'b15;
						} else {
							v93 = v78;
							break 'b15;
						}
					}
					v94 = v93;
					v95 = and_r(v70, v94);
					v96 = any(&v95);
					if v96 {
						v99 = bsl_r(v95, add_r(v71, splat(1u32 as u32)), v71);
						(v70, v71, v72) = (v95, v99, v77);
						continue 'l6;
					} else {
						(v102, v103, v104, v105) = (v3, v42, splat(if v15 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v102, v103, v104, v105) = (v3, v42, splat(if v15 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v106 = any(&v102);
					if v106 {
						v114 = clt_r(v103, v71);
						v115 = and_r(v102, v114);
						v116 = any(&v115);
						if v116 {
							v119 = cne_r(v103, a2);
							v120 = v119;
							v121 = and_r(v115, v120);
							v123 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v103));
							v126 = ld_u32(base_on(&v121, 0u64.wrapping_add((v21 as u64))), ix_on(v121, v123), 1);
							v129 = and_r(v119, ceq_r(v126, splat(1u32 as u32)));
							v130 = and_r(v115, v129);
							v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v104);
							v132 = orr_r(v105, v130);
							v133 = bic_r(v115, v132);
							v134 = any(&v133);
							if v134 {
								v138 = bsl_r(v133, add_r(v103, splat(1u32 as u32)), v103);
								(v102, v103, v104, v105) = (v133, v138, v131, v132);
								continue 'l14;
							} else {
								(v108, v109) = (v132, v131);
								break 'b22;
							}
						} else {
							(v108, v109) = (v105, v104);
							break 'b22;
						}
					} else {
						(v108, v109) = (v105, v104);
						break 'b22;
					}
				}
				'b28: {
					v110 = bic_r(v3, v108);
					v111 = any(&v110);
					if v111 {
						v141 = fla(cx.fp as u64 + 10240, 352);
						v142 = fla(cx.fp as u64 + 21504, 352);
						icfed05923b676919(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v110, a0, v27, v29, v37, v39, v32);
						v144 = fla(cx.fp as u64 + 64000, 352);
						cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 64000), &v110, 352);
						cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 21504), &v110, 352);
						v147 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v110, v141);
						(v152, v153, v154, v155) = (v110, v147, v108, v109);
						'l27: loop {
							'b33: {
								v156 = any(&v152);
								if v156 {
									v164 = cne_r(v153, splat(4294967295u32 as u32));
									v165 = and_r(v152, v164);
									v166 = any(&v165);
									if v166 {
										v169 = i440d407ab6ad1878(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v165, a0, v27, v153, v32);
										(v172, v173, v174) = (v165, v42, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v175 = any(&v172);
												if v175 {
													v187 = clt_r(v173, v71);
													v190 = and_r(v187, ceq_r(v174, R([vdupq_n_u32(0); 1])));
													v191 = and_r(v172, v190);
													v192 = any(&v191);
													if v192 {
														'b44: {
															v195 = mul_r(splat(4u32 as u32), v173);
															v196 = add_r(splat(v25 as u32), v195);
															v199 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v191, v196), 1);
															v200 = cne_r(v199, splat(1u32 as u32));
															v201 = v200;
															v202 = and_r(v191, v201);
															v203 = any(&v202);
															if v203 {
																v206 = add_r(splat(v23 as u32), v195);
																v209 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v202, v206), 1);
																v210 = i8810edb9f276bf86(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v202, a0, v209, v32);
																v212 = bsl_r(v202, eq64(v210, v169), v200);
																v215 = v212;
																break 'b44;
															} else {
																v215 = v200;
																break 'b44;
															}
														}
														v216 = bsl_r(v191, v215, v174);
														v217 = bic_r(v191, v154);
														v218 = any(&v217);
														if v218 {
															v221 = bsl_r(v217, add_r(v173, splat(1u32 as u32)), v173);
															(v172, v173, v174) = (v217, v221, v216);
															continue 'l34;
														} else {
															v177 = v216;
															break 'b39;
														}
													} else {
														v177 = v174;
														break 'b39;
													}
												} else {
													v177 = v174;
													break 'b39;
												}
											}
											v178 = bic_r(v165, v154);
											v180 = ceq_r(v177, R([vdupq_n_u32(0); 1]));
											v181 = and_r(v178, v180);
											v182 = bsl_r(v181, splat(if false { u32::MAX } else { 0 }), v155);
											v183 = orr_r(v154, v181);
											v184 = bic_r(v165, v183);
											v185 = any(&v184);
											if v185 {
												v224 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v184, v141);
												v225 = bsl_r(v184, v224, v153);
												(v152, v153, v154, v155) = (v184, v225, v183, v182);
												continue 'l27;
											} else {
												(v158, v159) = (v183, v182);
												break 'b33;
											}
										}
									} else {
										(v158, v159) = (v154, v155);
										break 'b33;
									}
								} else {
									(v158, v159) = (v154, v155);
									break 'b33;
								}
							}
							v160 = bic_r(v110, v158);
							v161 = bsl_r(v160, splat(if true { u32::MAX } else { 0 }), v159);
							v150 = v161;
							break 'b28;
						}
					} else {
						v150 = v109;
						break 'b28;
					}
				}
				return v150;
			}
		}
	}
}

/// `clif_f16_start`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76b3a5fab0d84d22(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = i653405bba6b6422f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `refs_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76d1fd4d71a6ec52(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		iaf9e858e7a234414(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}


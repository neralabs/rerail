//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_xpasses_inner`, called.
pub(super) unsafe fn ie93fcd7eb3179d16(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v95: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v147: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v157: u32;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: R<4>;
	let mut v183: R<4>;
	let mut v186: u64;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v211: u32;
	let mut v212: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u32;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(83456), v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (fp as u64).wrapping_add(100352);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = i8cf16ad617cd3884(cx, fp.wrapping_add(83456), v5, a5, a3, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = i17089158143bacd6(cx, fp.wrapping_add(83456), v5, a5, a3, v61);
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
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				'b12: {
					v107 = (fp as u64).wrapping_add(19968);
					v108 = (fp as u64).wrapping_add(26624);
					i4eeece30cb59cf33(cx, fp.wrapping_add(83456), v104, v55, v69, v72, true);
					v110 = (fp as u64).wrapping_add(102912);
					core::ptr::copy((v110 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
					core::ptr::copy((v108 as u64) as *const u8, (v107 as u64) as *mut u8, 208);
					v114 = (((v108.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v115 = (fp as u64).wrapping_add(33280);
					v116 = v69.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = ifa2d98e645295ed8(cx, fp.wrapping_add(83456), v104, v55, v117);
					v119 = (fp as u64).wrapping_add(35328);
					i38ca121796d51ba9(cx, fp.wrapping_add(83456), v104, v118, v114);
					v121 = (fp as u64).wrapping_add(86528);
					core::ptr::copy((v121 as u64) as *const u8, (v119 as u64) as *mut u8, 64);
					core::ptr::copy((v119 as u64) as *const u8, (v115 as u64) as *mut u8, 64);
					v125 = (((v119.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v127 = (((v119.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v119.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v130 = (((v116 as u64)) as *const u32).read_unaligned();
					v131 = ifa2d98e645295ed8(cx, fp.wrapping_add(83456), v104, v55, v130);
					v132 = (fp as u64).wrapping_add(37632);
					v134 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v135 = ifa2d98e645295ed8(cx, fp.wrapping_add(83456), v104, v55, v134);
					v136 = (fp as u64).wrapping_add(83456);
					core::ptr::copy((v115 as u64) as *const u8, (v136 as u64) as *mut u8, 64);
					v138 = (((v136 as u64)) as *const u64).read_unaligned();
					v140 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v141 = (fp as u64).wrapping_add(40960);
					i1923748f0f2a6b7c(cx, fp.wrapping_add(83456), v104, v135, v107, v140);
					v143 = (fp as u64).wrapping_add(109056);
					core::ptr::copy((v143 as u64) as *const u8, (v141 as u64) as *mut u8, 104);
					core::ptr::copy((v141 as u64) as *const u8, (v132 as u64) as *mut u8, 104);
					v147 = (((v141.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v149 = (((v141.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v151 = (((v141.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					core::ptr::copy((v115 as u64) as *const u8, (v136 as u64) as *mut u8, 64);
					v153 = (((v136 as u64)) as *const u64).read_unaligned();
					v155 = (((v153.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v157 = (((v125.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((v157 < v155)) {
						v163 = v155;
						break 'b12;
					} else {
						v163 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v165 = clt_r(v95, splat(v163 as u32));
					v166 = and_r(v104, v165);
					v167 = bic_r(v104, v165);
					v168 = any(&v166);
					if v168 {
						core::ptr::copy((v115 as u64) as *const u8, (v136 as u64) as *mut u8, 64);
						v171 = (((v136 as u64)) as *const u64).read_unaligned();
						v172 = (fp as u64).wrapping_add(83480);
						v173 = (((v172 as u64)) as *const u32).read_unaligned();
						v174 = (fp as u64).wrapping_add(83500);
						v175 = (((v174 as u64)) as *const u32).read_unaligned();
						v176 = fla((fp as u64).wrapping_add(86016), 16);
						stj_u64(v166, splat64(v171 as u64), |j| (((fp as u64).wrapping_add(86016).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v166, splat(v173 as u32), |j| (((fp as u64).wrapping_add(86016).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v166, splat(v175 as u32), |j| (((fp as u64).wrapping_add(86016).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v183 = fla((fp as u64).wrapping_add(44544), 16);
						cpyb((fp as u64).wrapping_add(44544), (fp as u64).wrapping_add(86016), &v166, 16);
						core::ptr::copy((v115 as u64) as *const u8, (v136 as u64) as *mut u8, 64);
						v186 = (((v136 as u64)) as *const u64).read_unaligned();
						v188 = (((v186.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						i68452b936ce77268(cx, fp.wrapping_add(83456), v166, v183, splat64(v125 as u64), 24u32, splat64(v125 as u64), v127, splat(v129 as u32), splat(v188 as u32), v95);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v192 = any(&v167);
				if v192 {
					v194 = (fp as u64).wrapping_add(54016);
					i4ef486ffe7fa5027(cx, fp.wrapping_add(83456), v167, v107, v131);
					v196 = (fp as u64).wrapping_add(120320);
					core::ptr::copy((v196 as u64) as *const u8, (v194 as u64) as *mut u8, 472);
					v198 = (fp as u64).wrapping_add(45056);
					i662183628e1d9889(cx, fp.wrapping_add(83456), v167, v132, v194, v131);
					v200 = (fp as u64).wrapping_add(111104);
					core::ptr::copy((v200 as u64) as *const u8, (v198 as u64) as *mut u8, 280);
					v202 = (fp as u64).wrapping_add(69120);
					i6c0b6f07020ae547(cx, fp.wrapping_add(83456), v167, v107);
					v204 = (fp as u64).wrapping_add(98816);
					core::ptr::copy((v204 as u64) as *const u8, (v202 as u64) as *mut u8, 216);
					v206 = (((v202 as u64)) as *const u32).read_unaligned();
					v207 = (fp as u64).wrapping_add(76032);
					i6c0b6f07020ae547(cx, fp.wrapping_add(83456), v167, v107);
					core::ptr::copy((v204 as u64) as *const u8, (v207 as u64) as *mut u8, 216);
					v211 = (((v207.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v212 = v206.wrapping_add(v211);
					core::ptr::copy((v115 as u64) as *const u8, (v136 as u64) as *mut u8, 64);
					v214 = (((v136 as u64)) as *const u64).read_unaligned();
					v216 = (((v214.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v217 = v212.wrapping_mul(v216);
					ica67de4d87b331c7(cx, fp.wrapping_add(83456), v167, v198, v125, 32u32, v147, v149, v151, v217, sub_r(v95, splat(v163 as u32)));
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

/// `k0_own`, called.
pub(super) unsafe fn ie99b798900263f18(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v7 = (fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = i806ac9833b444803(cx, fp.wrapping_add(3072), v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(8u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `ic_lower_bound`, called.
pub(super) unsafe fn ie9b96098c3977fab(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = i102706658f4672bc(cx, fp.wrapping_add(2048), v17, a0, v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `chains_count_inner`, called.
pub(super) unsafe fn iea0e291a06d46cf7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u64;
	let mut v118: u64;
	let mut v121: u32;
	let mut v122: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(27136), v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i8cf16ad617cd3884(cx, fp.wrapping_add(27136), v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i17089158143bacd6(cx, fp.wrapping_add(27136), v5, a5, a3, v57);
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
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v107 = i97c246ae9919994e(cx, fp.wrapping_add(27136), v100, v76, 10u32, cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v91, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
				v109 = ceq_r(v107, R([vdupq_n_u32(0); 2]));
				v110 = and_r(v100, v109);
				v111 = orr_r(v99, v110);
				v112 = bic_r(v100, v111);
				v113 = any(&v112);
				if v113 {
					v116 = (fp as u64).wrapping_add(19968);
					ib35a4bc0b87e3f67(cx, fp.wrapping_add(27136), v112, v51, v68);
					v118 = (fp as u64).wrapping_add(41472);
					core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 208);
					v121 = (((v65.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v122 = ifa2d98e645295ed8(cx, fp.wrapping_add(27136), v112, v51, v121);
					i2799744bcda06f4f(cx, fp.wrapping_add(27136), v112, v116, v122, v91);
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

/// `ch_reaches`, called.
pub(super) unsafe fn iea37613909a7004a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: bool;
	let mut v19: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: bool;
	let mut v33: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v53: bool;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v54: bool;
	let mut v64: u32;
	let mut v65: bool;
	let mut v68: bool;
	let mut v58: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v171: bool;
	let mut v59: bool;
	let mut v82: u32;
	let mut v87: u32;
	let mut v91: u32;
	let mut v157: u32;
	let mut v93: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v176: bool;
	let mut v177: u32;
	let mut v95: u32;
	let mut v99: u32;
	let mut v100: bool;
	let mut v179: u32;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u32;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	let mut v194: u32;
	let mut v199: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v208: bool;
	let mut v213: u32;
	let mut v214: u32;
	let mut v122: u32;
	let mut v127: u32;
	let mut v131: u32;
	let mut v219: u32;
	let mut v104: bool;
	let mut v137: u32;
	let mut v149: u32;
	let mut v106: bool;
	let mut v145: u32;
	'b4: {
		v2 = k;
		v9 = 0u32;
		v15 = false;
		v17 = (0u32 < a1);
		if v17 {
			v19 = 0u32;
			'l3: loop {
				v24 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(v19)).wrapping_add(8u32) as u64)));
				v25 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v24 as u64)) as *mut u32).write_unaligned(((v25 & ((!4u32)))));
				v29 = any(&v2);
				if v29 {
					v33 = v19.wrapping_add(1u32);
					if v29 {
						if ((v33 < a1)) {
							v19 = v33;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'l4: loop {
		'b12: {
			if v17 {
				(v43, v44) = (0u32, false);
				'l11: loop {
					'b19: {
						v46 = 1200u32.wrapping_add(16u32.wrapping_mul(v43));
						v50 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						v51 = (v50 == 0u32);
						if v51 {
							v64 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v65 = (v64 > 0u32);
							v68 = v65;
							break 'b19;
						} else {
							v68 = v51;
							break 'b19;
						}
					}
					'b27: {
						if ((!v68)) {
							v58 = v44;
							break 'b27;
						} else {
							v74 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
							v75 = (((v74 as u64)) as *const u32).read_unaligned();
							if ((((v75 & 4u32)) != 0u32)) {
								v58 = v44;
								break 'b27;
							} else {
								v82 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
								v87 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v82)) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v87.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if v17 {
									v93 = 0u32;
									'l41: loop {
										'b49: {
											v95 = 1200u32.wrapping_add(16u32.wrapping_mul(v93));
											v99 = (((a0.wrapping_add(((v95.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v100 = (v99 == 0u32);
											if v100 {
												v112 = (((a0.wrapping_add(((v95.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v113 = (v112 > 0u32);
												v116 = v113;
												break 'b49;
											} else {
												v116 = v100;
												break 'b49;
											}
										}
										'b57: {
											if ((!v116)) {
												break 'b57;
											} else {
												'b66: {
													v122 = (((a0.wrapping_add(((v95 as u64))) as u64)) as *const u32).read_unaligned();
													v127 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v122)) as u64))) as u64)) as *const u32).read_unaligned();
													v131 = (((a0.wrapping_add(((v127.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v131 != a3)) {
														v137 = (((a0.wrapping_add(((v95.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((((v137 & 4u32)) == 0u32)) {
															break 'b57;
														} else {
															break 'b66;
														}
													} else {
														break 'b66;
													}
												}
												v106 = i6da7423319d81a2c(cx, fp.wrapping_add(3072), v2, a0, a2, v93, v91);
												if ((!v106)) {
													break 'b57;
												} else {
													v145 = (((v74 as u64)) as *const u32).read_unaligned();
													(((v74 as u64)) as *mut u32).write_unaligned(((v145 | 4u32)));
													v58 = true;
													break 'b27;
												}
											}
										}
										v104 = any(&v2);
										if v104 {
											v149 = v93.wrapping_add(1u32);
											if v104 {
												if ((v149 < a1)) {
													v93 = v149;
													continue 'l41;
												} else {
													v58 = v44;
													break 'b27;
												}
											} else {
												v58 = v44;
												break 'b27;
											}
										} else {
											v58 = v44;
											break 'b27;
										}
									}
								} else {
									v58 = v44;
									break 'b27;
								}
							}
						}
					}
					v59 = any(&v2);
					if v59 {
						v157 = v43.wrapping_add(1u32);
						if v59 {
							if ((v157 < a1)) {
								(v43, v44) = (v157, v58);
								continue 'l11;
							} else {
								v53 = v58;
								break 'b12;
							}
						} else {
							v53 = v58;
							break 'b12;
						}
					} else {
						v53 = v58;
						break 'b12;
					}
				}
			} else {
				v53 = false;
				break 'b12;
			}
		}
		'b22: {
			v54 = any(&v2);
			if v54 {
				if v53 {
					continue 'l4;
				} else {
					break 'b22;
				}
			} else {
				break 'b22;
			}
		}
		'b32: {
			if v54 {
				if v54 {
					if v17 {
						(v173, v174, v175, v176, v177) = (0u32, v9, v9, false, v9);
						'l42: loop {
							'b52: {
								v179 = 1200u32.wrapping_add(16u32.wrapping_mul(v173));
								v182 = a0.wrapping_add(((v179.wrapping_add(8u32) as u64)));
								v183 = (((v182 as u64)) as *const u32).read_unaligned();
								v184 = if any(&v2) { v183 } else { v174 };
								if ((((v184 & 4u32)) != 0u32)) {
									v194 = (((a0.wrapping_add(((v179 as u64))) as u64)) as *const u32).read_unaligned();
									v199 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v194)) as u64))) as u64)) as *const u32).read_unaligned();
									v203 = (((a0.wrapping_add(((v199.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v204 = if any(&v2) { v203 } else { v175 };
									if ((v204 == a4)) {
										v208 = if any(&v2) { true } else { v176 };
										(v211, v212) = (v204, v208);
										break 'b52;
									} else {
										(v211, v212) = (v204, v176);
										break 'b52;
									}
								} else {
									(v211, v212) = (v175, v176);
									break 'b52;
								}
							}
							v213 = (((v182 as u64)) as *const u32).read_unaligned();
							v214 = if any(&v2) { v213 } else { v177 };
							(((v182 as u64)) as *mut u32).write_unaligned(((v214 & ((!4u32)))));
							if v54 {
								v219 = v173.wrapping_add(1u32);
								if v54 {
									if ((v219 < a1)) {
										(v173, v174, v175, v176, v177) = (v219, v184, v211, v212, v214);
										continue 'l42;
									} else {
										v171 = v212;
										break 'b32;
									}
								} else {
									v171 = v212;
									break 'b32;
								}
							} else {
								v171 = v212;
								break 'b32;
							}
						}
					} else {
						v171 = false;
						break 'b32;
					}
				} else {
					v171 = false;
					break 'b32;
				}
			} else {
				v171 = v15;
				break 'b32;
			}
		}
		return v171;
	}
}

/// `sk_register`, called.
pub(super) unsafe fn iea485dc02731b334(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v36: u32;
	let mut v33: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = a0.wrapping_add(51536u64);
			v19 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), splat(v13 as u32)), splat(1u32 as u32));
			v23 = ld_u32(base_on(&v12, 0u64.wrapping_add((v16 as u64))), ix_on(v12, v19), 4);
			v25 = cgt_r(v23, splat(0u32 as u32));
			v26 = and_r(v12, v25);
			v28 = bsl_r(v26, splat(((v13 as u8)) as u32), v14);
			v29 = orr_r(v15, v26);
			v30 = bic_r(v12, v29);
			v31 = any(&v30);
			if v31 {
				v36 = v13.wrapping_sub(1u32);
				if v31 {
					if ((v36 > 0u32)) {
						(v12, v13, v14, v15) = (v30, v36, v28, v29);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v33 = bic_r(v1, v29);
		return bsl_r(v33, splat(0u8 as u32), v28);
	}
}

/// `sk_atomic_less`, called.
pub(super) unsafe fn iea677b004de8278e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) {
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v3: u32;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 2]);
	v3 = 0u32;
	v6 = (l64(a0)[first(&v0) & 7] as u64);
	v8 = eq64(a0, splat64(v6 as u64));
	v9 = bic_r(v0, v8);
	v10 = any(&v9);
	if v10 {
		v12 = lda_u32_o(a0, v0);
		(v16, v17, v18, v19) = (v0, v12, splat(v3 as u32), v2);
		'l3: loop {
			v20 = any(&v16);
			if v20 {
				v23 = cne_r(v17, splat(0u32 as u32));
				v24 = and_r(v16, v23);
				v25 = any(&v24);
				if v25 {
					v29 = { let a = l64(a0); let xs = words2(v17); let ys = words2(sub_r(v17, splat(1u32 as u32))); let b = bits(&v24); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v30 = bsl_r(v24, v29, v18);
					v32 = ceq_r(v30, v17);
					v33 = and_r(v24, v32);
					v34 = orr_r(v19, v33);
					v35 = bic_r(v24, v34);
					v36 = bsl_r(v35, v30, v17);
					(v16, v17, v18, v19) = (v35, v36, v30, v34);
					continue 'l3;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		ie0bd5f01578df87c(cx, fp.wrapping_add(0), v0, v6);
		return ;
	}
}

/// `intern_scan_items_inner`, called.
pub(super) unsafe fn iea86fd72dbf56ac2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v53, v59);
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
								v114 = (words2(v113)[first(&v53) & 7] != 0);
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
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_rules`, called.
pub(super) unsafe fn ieac4c9bba2be132c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v7: bool;
	let mut v12: u32;
	let mut v10: u32;
	let mut v17: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v6 = (((a1 as u64)) as *const u64).read_unaligned();
		v7 = (v6 == 18446744073709551615u64);
		if v7 {
			v12 = 4294967295u32;
			break 'b3;
		} else {
			v10 = (v6 as u32);
			v12 = v10;
			break 'b3;
		}
	}
	'b6: {
		if ((v12 == 4294967295u32)) {
			v17 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v7 {
					v22 = 4294967295u32;
					break 'b9;
				} else {
					v20 = (v6 as u32);
					v22 = v20;
					break 'b9;
				}
			}
			v23 = i3a1a38004e690f47(cx, fp.wrapping_add(8192), v0, a0, v22);
			v17 = v23;
			break 'b6;
		}
	}
	return v17;
}

/// `order_open_items_inner`, called.
pub(super) unsafe fn ieac94cd2a71f9a7b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i89deb1033217f26d(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_scan_items_inner`, called.
pub(super) unsafe fn ieadc210f1b1b52e5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v53, v59);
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
								v114 = (words2(v113)[first(&v53) & 7] != 0);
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
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `px_hash_row`, called.
pub(super) unsafe fn ieadce0a2032e163e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v38: R<2>;
	'b4: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v22 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
			(v28, v29) = (0u32, v22);
			'l3: loop {
				'b7: {
					v33 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v28 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v34 = and_r(v1, v33);
					v35 = any(&v34);
					if v35 {
						v40 = i336346870f4ace29(cx, fp.wrapping_add(2048), v34, a0, a1, splat(v28 as u32));
						v41 = v40;
						v45 = bsl_r(v34, mul_r(eor_r(v29, (lo::<2, 4>(v41))), splat(2246822519u32 as u32)), v29);
						v50 = bsl_r(v34, mul_r(eor_r(v45, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v29);
						v53 = v50;
						break 'b7;
					} else {
						v53 = v29;
						break 'b7;
					}
				}
				'b12: {
					v54 = any(&v1);
					if v54 {
						v56 = v28.wrapping_add(1u32);
						if v54 {
							if ((v56 < 16u32)) {
								(v28, v29) = (v56, v53);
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
				v38 = eor_r(v53, R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v26 = v38;
				break 'b4;
			}
		} else {
			v24 = i88ab218edafc4f2c(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `ow_same`, called.
pub(super) unsafe fn ieadeef9dc85ae32b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v22: R<2>;
	let mut v47: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), a4);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add64(a3, splat64((((v15 as u64)).wrapping_mul(4u64)) as u64));
					v34 = lda_u32(v33, v27);
					v35 = i4a7f40e7e22485ff(cx, fp.wrapping_add(9728), v27, a0, a1, v34);
					v36 = lda_u32(v33, v27);
					v37 = i4a7f40e7e22485ff(cx, fp.wrapping_add(9728), v27, a0, a2, v36);
					v39 = ne64(v35, v37);
					v40 = and_r(v27, v39);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v16);
					v42 = orr_r(v17, v40);
					v43 = bic_r(v27, v42);
					v44 = any(&v43);
					if v44 {
						v47 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v20, v21) = (v42, v41);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v2, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `order_seal`'s chunk of every lane.
pub(super) unsafe fn ieb3a479553a897b8(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i8abc149aa87022c5(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `anti_rows_header_items_inner`, called.
pub(super) unsafe fn ieb5f62959a35d4f6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v53, v59);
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
								v114 = (words2(v113)[first(&v53) & 7] != 0);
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
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `refs_header_items_inner`, called.
pub(super) unsafe fn ieb682d81dc2a6238(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v53, v59);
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
								v114 = (words2(v113)[first(&v53) & 7] != 0);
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
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_owner`, called.
pub(super) unsafe fn iebbc6ffb11bef5c4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `phase_pstarts`, called.
pub(super) unsafe fn iebcf41e192ba56ad(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 2])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ie63313069dd61626(cx, fp.wrapping_add(9728), v17, a0, a1, a2);
			v22 = ie63313069dd61626(cx, fp.wrapping_add(9728), v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	stg_u32_o((0u64.wrapping_add((v8 as u64))) as *mut u8, v12, 1, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `consolidate_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn iebd1d13b88755347(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i05fb486101fc70e5(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_digests`'s chunk of every lane.
pub(super) unsafe fn iec2233c854d55eb2(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i2de8a66788f0f064(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `house_probe_inner`, called.
pub(super) unsafe fn iec2b9694fc705d5b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v9: R<2>;
	let mut v42: u32;
	let mut v57: i64;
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
	let mut v89: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v115: R<2>;
	let mut v112: u32;
	let mut v113: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v128: R<2>;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v132: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v129: R<2>;
	let mut v156: u32;
	let mut v158: u32;
	let mut v160: u32;
	let mut v165: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v173: R<2>;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v174: u32;
	let mut v194: R<2>;
	let mut v197: u64;
	let mut v198: u32;
	let mut v204: u32;
	let mut v207: u32;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v235: R<4>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v250: R<4>;
	let mut v252: u32;
	let mut v253: R<4>;
	let mut v265: R<4>;
	let mut v255: R<2>;
	let mut v256: u32;
	let mut v257: R<2>;
	let mut v260: R<4>;
	let mut v262: R<4>;
	let mut v304: R<2>;
	let mut v306: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v269: u32;
	let mut v277: u32;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v278: u32;
	let mut v279: R<4>;
	let mut v283: u64;
	let mut v284: R<2>;
	let mut v320: u32;
	let mut v294: u32;
	v9 = k;
	v42 = 0u32;
	v57 = 0i64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(8704);
	v64 = (fp as u64).wrapping_add(14336);
	ie93a7da91bb09a58(cx, fp.wrapping_add(30208), v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i8cf16ad617cd3884(cx, fp.wrapping_add(30208), v9, a5, a3, a29);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i17089158143bacd6(cx, fp.wrapping_add(30208), v9, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v89 = a29.wrapping_sub(v73);
			v91 = ceq_r(a30, splat(0u32 as u32));
			v92 = and_r(v9, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v95 = a27.wrapping_add(0u64);
					v100 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v101 = (v89 >= v100);
					if v101 {
						v115 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v112 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v113 = (v112 != 0u32);
							if v113 {
								v128 = splat(if v113 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v124 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v126 = bsl_r(v92, splat(if ((v124 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
								v128 = v126;
								break 'b13;
							}
						}
						v129 = bsl_r(v92, v128, splat(if v101 { u32::MAX } else { 0 }));
						v115 = v129;
						break 'b8;
					}
				}
				v116 = v115;
				v117 = bic_r(v92, v116);
				v119 = (words2(bsl_r(v117, splat(0u32 as u32), splat(1u32 as u32)))[first(&v92) & 7] as u32);
				(((v95 as u64)) as *mut u32).write_unaligned(v119);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v106 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v107 = (v106 != 0u32);
		if v107 {
			return ;
		} else {
			'b16: {
				v132 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v80 as u64) as *const u8, (v132 as u64) as *mut u8, 144);
				v134 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v63 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
				v137 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v138 = ifa2d98e645295ed8(cx, fp.wrapping_add(36864), v9, v134, v137);
				v139 = (((v80 as u64)) as *const u64).read_unaligned();
				v141 = v138.wrapping_add(((v139 as u64)));
				v143 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = ifa2d98e645295ed8(cx, fp.wrapping_add(30208), v9, v63, v143);
				v146 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = ifa2d98e645295ed8(cx, fp.wrapping_add(30208), v9, v63, v146);
				v149 = (((v141.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v151 = (((v141.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v149 < v151)) {
					v156 = v149;
					break 'b16;
				} else {
					v156 = v151;
					break 'b16;
				}
			}
			'b19: {
				v158 = (((v147.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v160 = (((v147.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v158 < v160)) {
					v165 = v158;
					break 'b19;
				} else {
					v165 = v160;
					break 'b19;
				}
			}
			(v167, v168, v169, v170) = (v9, a30, splat(v42 as u32), splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v171 = any(&v167);
					if v171 {
						v177 = clt_r(v168, splat(v156 as u32));
						v178 = and_r(v167, v177);
						v179 = any(&v178);
						if v179 {
							v182 = (fp as u64).wrapping_add(21000);
							v183 = (((v182 as u64)) as *const u32).read_unaligned();
							v184 = ic7e6de34975c6b8c(cx, fp.wrapping_add(30208), v178, v63, v144, v147, splat(v165 as u32), v183, v168);
							v185 = v184;
							v186 = and_r(v178, v185);
							v187 = bic_r(v178, v185);
							v189 = bsl_r(v187, splat(0u32 as u32), bsl_r(v186, splat(1u32 as u32), v169));
							v191 = bsl_r(v178, add_r(v170, v189), v170);
							if v179 {
								v194 = add_r(v168, splat(a31 as u32));
								(v167, v168, v169, v170) = (v178, v194, v189, v191);
								continue 'l20;
							} else {
								v173 = v191;
								break 'b25;
							}
						} else {
							v173 = v170;
							break 'b25;
						}
					} else {
						v173 = v170;
						break 'b25;
					}
				}
				'b30: {
					v174 = i7ec69946a4ca6c08(cx, fp.wrapping_add(30208), v9, v173, a30, a31, a27);
					if v93 {
						v197 = a28.wrapping_add(0u64);
						v198 = i4d57d1b57f6def90(cx, fp.wrapping_add(30208), v92, v147, v174);
						(((v197 as u64)) as *mut u32).write_unaligned(v198);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v204 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v156)) {
					(v207, v208, v209, v210, v211) = (0u32, splat(v42 as u32), splat(0u32 as u32), splat64(v57 as u64), splat(v42 as u32));
					'l33: loop {
						'b36: {
							v212 = add_r(splat(v207 as u32), a30);
							v213 = clt_r(v212, splat(v156 as u32));
							v214 = v213;
							v215 = and_r(v9, v214);
							v216 = any(&v215);
							if v216 {
								v220 = (fp as u64).wrapping_add(21000);
								v221 = (((v220 as u64)) as *const u32).read_unaligned();
								v222 = ibd53ffa42554c017(cx, fp.wrapping_add(30208), v215, v63, v144, v147, v165, v221, v212);
								v223 = bsl_r(v215, v222, v213);
								v226 = v223;
								break 'b36;
							} else {
								v226 = v213;
								break 'b36;
							}
						}
						'b41: {
							v227 = v226;
							v228 = and_r(v9, v227);
							v229 = bic_r(v9, v227);
							v231 = bsl_r(v229, splat(0u32 as u32), bsl_r(v228, splat(1u32 as u32), v208));
							v232 = fla((fp as u64).wrapping_add(28416), 8);
							v233 = fla((fp as u64).wrapping_add(28672), 8);
							i49ba7e3903bffb0c(cx, fp.wrapping_add(30208), v9, v231, a30, a31, a27);
							v235 = fla((fp as u64).wrapping_add(33280), 8);
							cpyb((fp as u64).wrapping_add(28672), (fp as u64).wrapping_add(33280), &v9, 8);
							cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(28672), &v9, 8);
							v238 = cne_r(v231, splat(0u32 as u32));
							v241 = and_r(v238, splat(if ((v204 != 4294967295u32)) { u32::MAX } else { 0 }));
							v242 = and_r(v9, v241);
							v243 = any(&v242);
							if v243 {
								'b43: {
									v245 = add_r(splat(v204 as u32), v209);
									v246 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v247 = add_r(v245, v246);
									if v243 {
										(v252, v253) = (0u32, v210);
										'l42: loop {
											v255 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v212));
											v256 = 8u32.wrapping_mul(v252);
											v257 = add_r(v255, splat(v256 as u32));
											v260 = ld_u64((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v242, v257), 1);
											v262 = bsl_w(v242, v260, v253);
											id82914fd3703e0e1(cx, fp.wrapping_add(30208), v242, v147, v247, splat(v252 as u32), v262);
											if v243 {
												v269 = v252.wrapping_add(1u32);
												if v243 {
													if ((v269 < 4u32)) {
														(v252, v253) = (v269, v262);
														continue 'l42;
													} else {
														v265 = v262;
														break 'b43;
													}
												} else {
													v265 = v262;
													break 'b43;
												}
											} else {
												v265 = v262;
												break 'b43;
											}
										}
									} else {
										v265 = v210;
										break 'b43;
									}
								}
								'b54: {
									if v243 {
										v277 = 0u32;
										'l53: loop {
											v278 = 4u32.wrapping_add(v277);
											v279 = iafcbdbdc8238b822(cx, fp.wrapping_add(30208), v242, v141, v212, v277);
											id82914fd3703e0e1(cx, fp.wrapping_add(30208), v242, v147, v247, splat(v278 as u32), v279);
											if v243 {
												v294 = v277.wrapping_add(1u32);
												if v243 {
													if ((v294 < 3u32)) {
														v277 = v294;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v283 = (((v147.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v284 = mul_r(splat(4u32 as u32), v247);
								{ let i = words2(v284); stj_u32(v242, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v283 as u64)).wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i423c388627d5967e(cx, fp.wrapping_add(31744), v242, v147, v247, splat((1i64 as i32) as u32));
								v250 = v265;
								break 'b41;
							} else {
								v250 = v210;
								break 'b41;
							}
						}
						'b50: {
							if v216 {
								v304 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v212)), splat(32u32 as u32));
								v306 = add64(splat64(v144 as u64), cat_w(v304, R([vdupq_n_u32(0); 2])));
								v307 = and_r(v215, v241);
								v308 = bic_r(v215, v241);
								v310 = bsl_r(v308, splat(0u32 as u32), bsl_r(v307, splat(1u32 as u32), v211));
								{ let i = words2(v304); stj_u32(v215, v310, |j| ((0u64.wrapping_add((v144 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v314 = v310;
								break 'b50;
							} else {
								v314 = v211;
								break 'b50;
							}
						}
						v315 = fla((fp as u64).wrapping_add(28420), 8);
						v316 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v317 = add_r(v209, v316);
						v318 = any(&v9);
						if v318 {
							v320 = v207.wrapping_add(a31);
							if v318 {
								if ((v320 < v156)) {
									(v207, v208, v209, v210, v211) = (v320, v231, v317, v250, v314);
									continue 'l33;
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
}

/// `order_passes`'s chunk of every lane.
pub(super) unsafe fn iec8e843f0b9c2d27(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i4a85f6541380d5d2(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `intern_hash_items_inner`, called.
pub(super) unsafe fn ied00c857d3672ce8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i235f0ff2083e0f68(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_ranges`'s chunk of every lane.
pub(super) unsafe fn ied1cd92b6502ba09(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ica69b897c1665c18(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_count_items_inner`, called.
pub(super) unsafe fn ied38bca339fd0769(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words2(v118)[first(&v58) & 7] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = ifa2d98e645295ed8(cx, fp.wrapping_add(28672), v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words2(v152)[first(&v58) & 7] as u32);
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v58, v84, a3, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v58, a5, a3);
		return ;
	} else {
		return ;
	}
}


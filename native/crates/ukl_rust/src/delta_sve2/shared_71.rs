//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ukl_blocks`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iefbf7a8af0e5b56f(cx: &Cx, fp: *mut u8, k: R<2>) {
	let a0: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v0: R<2>;
	let mut v43: u64;
	v0 = k;
	v43 = (fp as u64).wrapping_add(10752);
	(((v43.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v43.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v43.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v43.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v43.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v43.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v43.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v43.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v43.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v43.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v43.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v43.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v43.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v43.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v43.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v43.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v43.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v43.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v43.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v43.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v43.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iefc7b6545b3c9c65(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v19: R<2>;
	let mut v32: i64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v45: u32;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, 0u32, v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(splat(v15 as u32), a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = (((a1.wrapping_add((((v15 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
					v33 = (v32 as u64);
					v37 = bsl_r(v25, mul_r(eor_r(v16, splat(((v33 as u32)) as u32)), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, splat(((v33.wrapping_shr(32u64 as u32) as u32)) as u32)), splat(3266489917u32 as u32)), v16);
					if v26 {
						v45 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v25, v45, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieff32122d14f320e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v11: R<2>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `wave_head_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieffbe6c2ded1476d(cx: Cx) {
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
	ic4cfe400523f72a5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if02a015896fbeb88(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v7 = ia7ecbba02fba3551(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `chains_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if069eebfdcfa9fb6(cx: Cx) {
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
	id1d6404861c22780(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if07fd8ca9897d41f(cx: Cx) {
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
	i791f795bfc1dcca3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_lower_fn`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if097c14d69d1e004(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: u64, a8: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v387: R<4>;
	let mut v388: u64;
	let mut v389: u64;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: u64;
	let mut v393: u64;
	let mut v394: R<4>;
	let mut v13: R<2>;
	let mut v19: u32;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v397: u64;
	let mut v46: R<4>;
	let mut v395: u64;
	let mut v47: R<4>;
	let mut v396: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v143: R<4>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v163: R<4>;
	let mut v170: R<4>;
	let mut v177: R<4>;
	let mut v183: R<4>;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v207: R<2>;
	let mut v208: u32;
	let mut v209: R<2>;
	let mut v213: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v380: R<2>;
	let mut v384: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v357: R<4>;
	let mut v358: R<4>;
	let mut v365: R<4>;
	let mut v366: R<4>;
	let mut v373: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v375: u32;
	'b3: {
		v3 = k;
		v387 = fla((fp as u64).wrapping_add(0), 4);
		v388 = (fp as u64).wrapping_add(0);
		v389 = a7.wrapping_sub(v388);
		v390 = add64(v387, splat64(v389 as u64));
		v391 = fla((fp as u64).wrapping_add(0), 4);
		v392 = (fp as u64).wrapping_add(0);
		v393 = a8.wrapping_sub(v392);
		v394 = add64(v391, splat64(v393 as u64));
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v36 = add64(a0, splat64(180u64 as u64));
		v37 = lda_u32(v36, v3);
		v38 = if4d246773a9775bb(cx, fp.wrapping_add(23552), v3, a0, v37, a6, splat(2u32 as u32));
		v39 = lda_u32(v36, v3);
		v40 = if4d246773a9775bb(cx, fp.wrapping_add(23552), v3, a0, v39, a6, splat(3u32 as u32));
		v41 = lda_u32(v36, v3);
		v42 = if4d246773a9775bb(cx, fp.wrapping_add(15872), v3, a0, v41, a6, splat(5u32 as u32));
		v43 = i21c60e8ca4dba203(cx, fp.wrapping_add(15872), v3, a0, a4, a5, v38, v40);
		v44 = fla((fp as u64).wrapping_add(10496), 4);
		v397 = (fp as u64).wrapping_add(10496);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v46 = fla((fp as u64).wrapping_add(9984), 4);
		v395 = (fp as u64).wrapping_add(9984);
		v47 = fla((fp as u64).wrapping_add(10240), 4);
		v396 = (fp as u64).wrapping_add(10240);
		v48 = if4e6c688b598a861(cx, fp.wrapping_add(15872), v3, a0, a1, a2, a3, a4, a5, a6, v43, v395, v396);
		v49 = v48;
		v50 = and_r(v3, v49);
		v51 = bic_r(v3, v49);
		v52 = any(&v50);
		if v52 {
			v54 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r))));
			v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r))));
			v56 = i5142e00d8cbf0eb1(cx, fp.wrapping_add(15872), v50, a1, v42, v43, v54, v55, v397);
			v59 = v56;
			break 'b3;
		} else {
			v59 = splat(v19 as u32);
			break 'b3;
		}
	}
	'b6: {
		v60 = bsl_r(v51, splat(4294967295u32 as u32), v59);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v3, v62);
		v64 = any(&v63);
		if v64 {
			v67 = ceq_r(v43, splat(0u32 as u32));
			v68 = bic_r(v63, v67);
			v71 = ib0e89cfb7bd64f32(cx, fp.wrapping_add(15872), v63, a1, v42, bsl_r(v68, sub_r(v43, splat(1u32 as u32)), splat(0u32 as u32)));
			v73 = ceq_r(v71, splat(4294967295u32 as u32));
			v74 = bic_r(v63, v73);
			v75 = bsl_r(v74, splat(11u32 as u32), splat(10u32 as u32));
			(v78, v79) = (v63, v75);
			break 'b6;
		} else {
			(v78, v79) = (v13, splat(v19 as u32));
			break 'b6;
		}
	}
	'b11: {
		v80 = bic_r(v3, v78);
		v81 = any(&v80);
		if v81 {
			'b12: {
				v83 = sub_r(v43, splat(1u32 as u32));
				v84 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
				v85 = i2927a0f6b4071967(cx, fp.wrapping_add(15872), v80, a1, v84);
				v86 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
				v92 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v86)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v80);
				v93 = and_r(v92, splat(255u32 as u32));
				v95 = cne_r(v60, splat(0u32 as u32));
				v96 = and_r(v80, v95);
				v97 = any(&v96);
				if v97 {
					v102 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
					v103 = add_r(splat(1u32 as u32), v60);
					v105 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v102));
					v110 = lda_u32_o(add64(a1, cat_w(add_r(v105, mul_r(splat(4u32 as u32), v103)), R([vdupq_n_u32(0); 2]))), v96);
					v113 = bsl_r(v96, and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v93);
					v116 = bsl_r(v96, and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32)), v83);
					v118 = bsl_r(v96, R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))))), splat(528u32 as u32));
					v120 = and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v123 = and_r(v85, clt_r(v120, splat(2u32 as u32)));
					v124 = bic_r(v96, v123);
					v127 = bsl_r(v96, bsl_r(v124, v120, sub_r(splat(1u32 as u32), v120)), v83);
					(v130, v131, v132, v133) = (v116, v113, v118, v127);
					break 'b12;
				} else {
					(v130, v131, v132, v133) = (v83, v93, splat(528u32 as u32), v83);
					break 'b12;
				}
			}
			sta_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v80, splat(9u32 as u32));
			v143 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v143, v80, (lo::<2, 4>(v42)));
			v150 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v151 = add_r(v130, splat(1u32 as u32));
			sta_u32_o(v150, v80, v151);
			sta_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v80, v131);
			v163 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v163, v80, (lo::<2, 4>(v38)));
			v170 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v170, v80, (lo::<2, 4>(v40)));
			v177 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v177, v80, splat(4294967295u32 as u32));
			v183 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v183, v80, splat(0u32 as u32));
			(v186, v187, v188, v189, v190, v191) = (v80, 0u32, splat(4294967295u32 as u32), v79, v78, splat(0u32 as u32));
			'l13: loop {
				'b18: {
					v192 = any(&v186);
					if v192 {
						v202 = cle_r(splat(v187 as u32), v130);
						v203 = and_r(v186, v202);
						v204 = any(&v203);
						if v204 {
							'b25: {
								v207 = add_r(a3, splat(8u32 as u32));
								v208 = 4u32.wrapping_mul(v187);
								v209 = add_r(v207, splat(v208 as u32));
								v213 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v209)), R([vdupq_n_u32(0); 2])));
								sta_u32(v213, v203, splat(0u32 as u32));
								v216 = ceq_r(splat(v187 as u32), v130);
								v217 = bic_r(v203, v216);
								v220 = bsl_r(v217, and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((v208 as u32) % 32) as i32))))), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v221 = fla((fp as u64).wrapping_add(14336), 8);
								stj_u64(v203, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(14336)).wrapping_add(j as u64 * 8)) as *mut u8);
								v224 = cne_r(v220, splat(15u32 as u32));
								v225 = and_r(v203, v224);
								v226 = any(&v225);
								if v226 {
									'b28: {
										v229 = bic_r(v225, v216);
										v230 = any(&v229);
										if v230 {
											'b31: {
												v241 = ceq_r(v220, splat(14u32 as u32));
												v242 = bic_r(v229, v241);
												v243 = any(&v242);
												if v243 {
													v255 = and_r(v85, clt_r(v220, splat(2u32 as u32)));
													v256 = bic_r(v242, v255);
													v259 = bsl_r(v242, bsl_r(v256, v220, sub_r(splat(1u32 as u32), v220)), v83);
													v262 = v259;
													break 'b31;
												} else {
													v262 = v83;
													break 'b31;
												}
											}
											v263 = bsl_r(v229, v262, v133);
											v246 = v263;
											break 'b28;
										} else {
											v246 = v133;
											break 'b28;
										}
									}
									'b37: {
										v247 = iee390a4f060c3516(cx, fp.wrapping_add(15872), v225, a0, a1, a4, a5, a6, v246);
										v249 = ceq_r(v247, splat(4294967295u32 as u32));
										v250 = bic_r(v225, v249);
										v251 = any(&v250);
										if v251 {
											v266 = i740693d7a5d5dda5(cx, fp.wrapping_add(15872), v250, a0, a4, cat_w(v247, R([vdupq_n_u32(0); 2])), v221);
											v267 = bsl_r(v250, v266, splat(0u32 as u32));
											v270 = v267;
											break 'b37;
										} else {
											v270 = splat(0u32 as u32);
											break 'b37;
										}
									}
									v271 = bsl_r(v225, v270, splat(7u32 as u32));
									v272 = and_r(v225, v249);
									stj_u64(v272, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(14336)).wrapping_add(j as u64 * 8)) as *mut u8);
									v233 = v271;
									break 'b25;
								} else {
									v233 = splat(7u32 as u32);
									break 'b25;
								}
							}
							'b36: {
								v235 = ceq_r(v233, splat(1u32 as u32));
								v236 = and_r(v203, v235);
								v237 = bic_r(v203, v235);
								v238 = any(&v236);
								if v238 {
									v275 = ld64n((fp as u64).wrapping_add(14336) as u64);
									v276 = i0978926a3f0b12c5(cx, fp.wrapping_add(15872), v236, a1, a2, v209, v275);
									v278 = cne_r(v276, splat(4294967295u32 as u32));
									v279 = and_r(v236, v278);
									v280 = bic_r(v236, v278);
									v281 = bsl_r(v279, splat(2u32 as u32), v233);
									v287 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v276, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v279);
									v288 = bsl_r(v279, v287, splat(0u32 as u32));
									v289 = any(&v280);
									if v289 {
										'b42: {
											v314 = and_r(v280, v216);
											v315 = bic_r(v280, v216);
											v316 = any(&v314);
											if v316 {
												v319 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
												v320 = bsl_r(v314, v319, v188);
												v321 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
												{ let v = add_r(v321, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v314, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v326 = bsl_r(v314, orr_r(orr_r(v320, splat(64768u32 as u32)), splat(0u32 as u32)), v288);
												(v329, v330) = (v326, v320);
												break 'b42;
											} else {
												(v329, v330) = (v288, v188);
												break 'b42;
											}
										}
										v331 = bsl_r(v315, splat(11u32 as u32), v189);
										v332 = orr_r(v190, v315);
										(v292, v293, v294, v295, v296) = (v281, v331, v332, v329, v330);
										break 'b36;
									} else {
										(v292, v293, v294, v295, v296) = (v281, v189, v190, v288, v188);
										break 'b36;
									}
								} else {
									(v292, v293, v294, v295, v296) = (v233, v189, v190, splat(0u32 as u32), v188);
									break 'b36;
								}
							}
							'b43: {
								v298 = ceq_r(v292, splat(6u32 as u32));
								v299 = and_r(v237, v298);
								v300 = bic_r(v237, v298);
								v302 = cne_r(splat(v187 as u32), v130);
								v303 = and_r(v299, v302);
								v304 = bsl_r(v303, splat(11u32 as u32), v293);
								v305 = orr_r(v294, v303);
								v307 = ceq_r(v292, splat(0u32 as u32));
								v308 = and_r(v300, v307);
								v309 = bsl_r(v308, splat(8u32 as u32), v304);
								v310 = orr_r(v305, v308);
								v311 = bic_r(v203, v310);
								v312 = any(&v311);
								if v312 {
									v334 = ceq_r(v292, splat(2u32 as u32));
									v336 = orr_r(v334, ceq_r(v292, splat(4u32 as u32)));
									v338 = orr_r(v336, ceq_r(v292, splat(5u32 as u32)));
									v341 = orr_r(v338, ceq_r(v292, splat(7u32 as u32)));
									v342 = and_r(v311, v341);
									v345 = bsl_r(v342, orr_r(v191, splat(1u32.wrapping_shl(v187 as u32) as u32)), v191);
									sta_u32(v213, v311, v292);
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v311, v295);
									v357 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v358 = ld64n((fp as u64).wrapping_add(14336) as u64);
									sta_u32(v357, v311, (lo::<2, 4>(v358)));
									v365 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v366 = ld64n((fp as u64).wrapping_add(14336) as u64);
									sta_u32(v365, v311, (lo::<2, 4>(shr64(v366, (32u64 as u32) % 64))));
									v373 = v345;
									break 'b43;
								} else {
									v373 = v191;
									break 'b43;
								}
							}
							if v312 {
								v375 = v187.wrapping_add(1u32);
								(v186, v187, v188, v189, v190, v191) = (v311, v375, v296, v309, v310, v373);
								continue 'l13;
							} else {
								(v194, v195, v196, v197) = (v310, v296, v373, v309);
								break 'b18;
							}
						} else {
							(v194, v195, v196, v197) = (v190, v188, v191, v189);
							break 'b18;
						}
					} else {
						(v194, v195, v196, v197) = (v190, v188, v191, v189);
						break 'b18;
					}
				}
				v198 = bic_r(v80, v194);
				v199 = any(&v198);
				if v199 {
					sta_u32(v177, v198, v195);
					sta_u32(v183, v198, v196);
					v380 = add_r(a3, splat(8u32 as u32));
					{ let v = add_r(v380, mul_r(splat(4u32 as u32), v151)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v393 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v198, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v393 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v384 = bsl_r(v198, splat(0u32 as u32), v197);
					v100 = v384;
					break 'b11;
				} else {
					v100 = v197;
					break 'b11;
				}
			}
		} else {
			v100 = v79;
			break 'b11;
		}
	}
	return v100;
}


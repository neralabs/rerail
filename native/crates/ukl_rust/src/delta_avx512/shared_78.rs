//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_retract_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcdebd5670282772(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = i69bb0c54529c180e(cx, fp.wrapping_add(10240), v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v54 = i69bb0c54529c180e(cx, fp.wrapping_add(10240), v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v77 = i69bb0c54529c180e(cx, fp.wrapping_add(10240), v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v100 = i69bb0c54529c180e(cx, fp.wrapping_add(10240), v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v123 = i69bb0c54529c180e(cx, fp.wrapping_add(10240), v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v146 = i69bb0c54529c180e(cx, fp.wrapping_add(10240), v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v169 = i69bb0c54529c180e(cx, fp.wrapping_add(10240), v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v192 = i69bb0c54529c180e(cx, fp.wrapping_add(10240), v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `src_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcf22538b26250a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool, a4: u64) {
	let mut v5: R<1>;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v64: u32;
	let mut v87: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v116: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: u32;
	let mut v113: u32;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v29 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v32 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v33 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v32);
	v34 = v33.wrapping_add(432u64);
	if a3 {
		'b7: {
			v37 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v38 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v37);
			v39 = v38.wrapping_add(344u64);
			v40 = (((a2 as u64)) as *const u32).read_unaligned();
			v42 = (((v38.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v38.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v64 = v42;
				break 'b7;
			} else {
				v64 = v44;
				break 'b7;
			}
		}
		v65 = fla((fp as u64).wrapping_add(19968), 216);
		v66 = add64(splat64(a4 as u64), v65);
		v67 = add64(v66, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(0u64), iota(0), 216), [(v29.wrapping_add(0u64) as u64); 16], &v5, 176);
		stj_u64(v5, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v34 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v40 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v64 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	} else {
		'b8: {
			v47 = (fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (((v47 as u64)) as *const u32).read_unaligned();
			v50 = (fp as u64).wrapping_add(13316);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = (fp as u64).wrapping_add(13320);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (((v47 as u64)) as *const u32).read_unaligned();
			v55 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v54);
			v56 = (((v47 as u64)) as *const u32).read_unaligned();
			v57 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v56);
			v59 = (((v57.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v59 == 810440018u32)) {
				v87 = 344u32;
				break 'b8;
			} else {
				v87 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v89 = v55.wrapping_add(((v87 as u64)));
			v90 = (((v47 as u64)) as *const u32).read_unaligned();
			v91 = (((v50 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v91)) {
				(v94, v95, v96) = (v90, 0u32, 0u32);
				'l11: loop {
					v97 = (fp as u64).wrapping_add(14592);
					v98 = (fp as u64).wrapping_add(35840);
					ia4a1aba8766a849a(cx, fp.wrapping_add(27136), v5, a0, v94, v97.wrapping_sub(v98));
					v101 = fla((fp as u64).wrapping_add(14592), 80);
					v102 = (l64(v101)[first(&v5) & 15] as u64);
					core::ptr::copy((v102 as u64) as *const u8, (v97 as u64) as *mut u8, 80);
					v105 = (((v97.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v107 = (((v97.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v109 = (((v97.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v110 = v107.wrapping_sub(v105);
					v111 = i5b7e25f3344996a1(cx, fp.wrapping_add(27136), v5, v97);
					v113 = v95.wrapping_add(v110.wrapping_add(v111));
					v114 = any(&v5);
					if v114 {
						v139 = v96.wrapping_add(1u32);
						if v114 {
							v142 = (((v50 as u64)) as *const u32).read_unaligned();
							if ((v139 < v142)) {
								(v94, v95, v96) = (v109, v113, v139);
								continue 'l11;
							} else {
								v116 = v113;
								break 'b12;
							}
						} else {
							v116 = v113;
							break 'b12;
						}
					} else {
						v116 = v113;
						break 'b12;
					}
				}
			} else {
				v116 = 0u32;
				break 'b12;
			}
		}
		v117 = fla((fp as u64).wrapping_add(19968), 216);
		v118 = add64(splat64(a4 as u64), v117);
		v119 = add64(v118, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(0u64), iota(0), 216), [(v29.wrapping_add(0u64) as u64); 16], &v5, 176);
		stj_u64(v5, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v34 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v89 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v49 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v51 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v53 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v116 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	}
}

/// `room_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd54463fed908eca(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v0: R<1>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: R<2>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: u64;
	let mut v70: u64;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: u32;
	v0 = k;
	v65 = fla((fp as u64).wrapping_add(0), 4);
	v66 = (fp as u64).wrapping_add(0);
	v67 = a2.wrapping_sub(v66);
	v68 = add64(v65, splat64(v67 as u64));
	v12 = (fp as u64).wrapping_add(2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (fp as u64).wrapping_add(2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (fp as u64).wrapping_add(2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (fp as u64).wrapping_add(2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = iba09214c03c34b5e(cx, fp.wrapping_add(3584), v0, a0, a1, 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, 0u32);
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(splat(v35 as u32), v31);
				v41 = and_r(v38, splat(if ((v35 < 9u32)) { u32::MAX } else { 0 }));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v47 = ((v35 as u64)).wrapping_mul(4u64);
					v70 = v47.wrapping_shl(5u64 as u32);
					v48 = add64(v68, splat64(v70 as u64));
					v49 = add_r(v21, splat(32u32 as u32));
					v50 = 4u32.wrapping_mul(v35);
					v51 = add_r(v49, splat(v50 as u32));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
					{ let v = add_r(v55, v54); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v62 = v35.wrapping_add(1u32);
						(v34, v35) = (v58, v62);
						continue 'l3;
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

/// `ch_kterm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd62c22f180f4e78(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>, a8: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v66: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	'b5: {
		v1 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v23 = cne_r(a4, splat(4294967295u32 as u32));
		v26 = and_r(v23, clt_r(a5, splat(64u32 as u32)));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v26);
		v33 = lda_u8_o(add64(a3, cat_w(add_r(add_r(a4, splat(256u32 as u32)), a5), R([vdupq_n_u32(0); 1]))), v27);
		v35 = bsl_r(v28, splat(255u32 as u32), v33);
		sta_u64(a8, v1, splat64((0i64 as i64) as u64));
		v38 = cne_r(v35, splat(255u32 as u32));
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v43 = cge_r(a7, v35);
			v44 = and_r(v39, v43);
			v45 = bic_r(v39, v44);
			v46 = any(&v45);
			if v46 {
				v58 = lda_u8_o(add64(a3, cat_w(add_r(add_r(a4, splat(320u32 as u32)), a5), R([vdupq_n_u32(0); 1]))), v45);
				v60 = add_r(v58, a7);
				v61 = add_r(a4, splat(512u32 as u32));
				v66 = lda_u64_o(add64(a3, cat_w(add_r(v61, mul_r(splat(8u32 as u32), v60)), R([vdupq_n_u32(0); 1]))), v45);
				sta_u64(a8, v45, v66);
				v72 = lda_u8_o(add64(a3, cat_w(add_r(add_r(a4, splat(384u32 as u32)), v60), R([vdupq_n_u32(0); 1]))), v45);
				v74 = bsl_r(v45, v72, splat(254u32 as u32));
				v75 = orr_r(v44, v45);
				(v49, v50) = (v75, v74);
				break 'b5;
			} else {
				(v49, v50) = (v44, splat(254u32 as u32));
				break 'b5;
			}
		} else {
			(v49, v50) = (v12, splat(v15 as u32));
			break 'b5;
		}
	}
	'b8: {
		v51 = bic_r(v1, v49);
		v52 = any(&v51);
		if v52 {
			v78 = if1fcfe414d18a761(cx, fp.wrapping_add(11776), v51, a0, a1, a2, a6, a7, a8);
			v80 = ceq_r(v78, splat(0u32 as u32));
			v81 = bic_r(v51, v80);
			v83 = bsl_r(v51, bsl_r(v81, v78, splat(254u32 as u32)), v50);
			v86 = v83;
			break 'b8;
		} else {
			v86 = v50;
			break 'b8;
		}
	}
	return v86;
}

/// `sk_group_emit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idda5f36261e4ca2e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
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
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v107: R<1>;
	let mut v135: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v149: bool;
	let mut v140: R<1>;
	let mut v141: u64;
	let mut v142: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v167: R<1>;
	let mut v158: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v162: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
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
	let mut v330: u64;
	let mut v331: u32;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v333: bool;
	let mut v202: u32;
	let mut v205: bool;
	let mut v338: bool;
	let mut v519: u64;
	let mut v523: u64;
	let mut v521: u64;
	let mut v209: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v232: u32;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v340: R<1>;
	let mut v219: u64;
	let mut v222: u64;
	let mut v224: i64;
	let mut v226: u64;
	let mut v229: u64;
	let mut v349: u64;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v359: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v341: u32;
	let mut v527: u32;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v238: u32;
	let mut v242: i64;
	let mut v243: u64;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v532: bool;
	let mut v248: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v291: R<1>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v534: R<1>;
	let mut v258: u32;
	let mut v262: u32;
	let mut v294: R<1>;
	let mut v327: R<1>;
	let mut v385: u64;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v535: u32;
	let mut v266: u64;
	let mut v274: u32;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v392: u32;
	let mut v555: R<1>;
	let mut v558: R<1>;
	let mut v561: R<1>;
	let mut v298: u64;
	let mut v301: u64;
	let mut v303: i64;
	let mut v305: u64;
	let mut v309: R<1>;
	let mut v311: i64;
	let mut v313: R<1>;
	let mut v390: u32;
	let mut v393: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v319: u32;
	let mut v398: u64;
	let mut v406: u32;
	let mut v407: R<1>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: u64;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v575: i64;
	let mut v577: u64;
	let mut v581: R<1>;
	let mut v571: u64;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v437: R<1>;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: u32;
	let mut v446: bool;
	let mut v438: R<1>;
	let mut v439: u64;
	let mut v586: u32;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v448: R<1>;
	let mut v490: R<1>;
	let mut v592: u64;
	let mut v601: i64;
	let mut v603: u64;
	let mut v606: u64;
	let mut v610: u32;
	let mut v459: R<1>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v616: u32;
	let mut v617: u64;
	let mut v613: u32;
	let mut v614: R<1>;
	let mut v463: R<2>;
	let mut v469: bool;
	let mut v495: R<1>;
	let mut v496: R<2>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<2>;
	let mut v501: R<1>;
	let mut v502: R<2>;
	let mut v504: R<1>;
	let mut v618: u32;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v471: R<1>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v622: u64;
	let mut v481: R<1>;
	let mut v472: R<1>;
	let mut v511: u32;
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
			v78 = i004c39b02555a206(cx, fp.wrapping_add(5120), v65, a1, v76, v77);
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
				v128 = shl64(sx64(v125), (1u64 as u32) % 64);
				v131 = eor_r(v128, sar64(v126, ((63i64 as i64) as u32) % 64));
				v134 = v131;
				break 'b30;
			} else {
				v134 = splat64(v24 as u64);
				break 'b30;
			}
		}
		'b34: {
			v135 = bsl_w(v116, splat64(0u64 as u64), v134);
			if v117 {
				(v146, v147, v148) = (v115, v135, splat(1u32 as u32));
				'l33: loop {
					v149 = any(&v146);
					if v149 {
						v152 = ge64(v147, splat64(128u64 as u64));
						v153 = and_r(v146, v152);
						v154 = any(&v153);
						if v154 {
							v158 = bsl_r(v153, add_r(v148, splat(1u32 as u32)), v148);
							if v154 {
								v162 = bsl_w(v153, shr64(v147, (7u64 as u32) % 64), v147);
								(v146, v147, v148) = (v153, v162, v158);
								continue 'l33;
							} else {
								v139 = v158;
								break 'b34;
							}
						} else {
							v139 = v148;
							break 'b34;
						}
					} else {
						v139 = v148;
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
			v141 = (fp as u64).wrapping_add(2816);
			v142 = (fp as u64).wrapping_add(8192);
			i2b706c2eb3b712eb(cx, fp.wrapping_add(5120), v9, v140, a3, a4, a5, v141.wrapping_sub(v142));
			if v48 {
				v167 = v113;
				break 'b41;
			} else {
				v167 = splat(if v48 { u32::MAX } else { 0 });
				break 'b41;
			}
		}
		'b46: {
			v168 = v167;
			v169 = and_r(v9, v168);
			v170 = any(&v169);
			if v170 {
				v172 = add_r(splat(a2 as u32), v111);
				v173 = fla((fp as u64).wrapping_add(2816), 8);
				v174 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v176 = i77423895955b3b19(cx, fp.wrapping_add(5120), v169, a1, add_r(v172, v174), v135);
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
								v226 = ((v224 as u64)).wrapping_shl(1u64 as u32);
								v229 = (v226 ^ ((v224.wrapping_shr((63i64 as i64) as u32) as u64)));
								if ((v229 >= 128u64)) {
									(v236, v237) = (1u32, v229);
									'l92: loop {
										v238 = v236.wrapping_add(1u32);
										if v182 {
											v248 = v237.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v248 >= 128u64)) {
													(v236, v237) = (v238, v248);
													continue 'l92;
												} else {
													v240 = v238;
													break 'b93;
												}
											} else {
												v240 = v238;
												break 'b93;
											}
										} else {
											v240 = v238;
											break 'b93;
										}
									}
								} else {
									v240 = 1u32;
									break 'b93;
								}
							}
							'b110: {
								v242 = (((v222.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v243 = (v242 as u64);
								if ((v243 >= 128u64)) {
									(v256, v257) = (1u32, v243);
									'l109: loop {
										v258 = v256.wrapping_add(1u32);
										if v182 {
											v266 = v257.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v266 >= 128u64)) {
													(v256, v257) = (v258, v266);
													continue 'l109;
												} else {
													v260 = v258;
													break 'b110;
												}
											} else {
												v260 = v258;
												break 'b110;
											}
										} else {
											v260 = v258;
											break 'b110;
										}
									}
								} else {
									v260 = 1u32;
									break 'b110;
								}
							}
							v262 = v218.wrapping_add(v240.wrapping_add(v260));
							if v182 {
								v274 = v217.wrapping_add(1u32);
								if v182 {
									if ((v274 < v194)) {
										(v217, v218) = (v274, v262);
										continue 'l74;
									} else {
										v232 = v262;
										break 'b75;
									}
								} else {
									v232 = v262;
									break 'b75;
								}
							} else {
								v232 = v262;
								break 'b75;
							}
						}
					} else {
						v232 = v204;
						break 'b75;
					}
				}
				'b94: {
					if v48 {
						v282 = ceq_r(a3, splat(0u32 as u32));
						v285 = v282;
						break 'b94;
					} else {
						v285 = splat(if v48 { u32::MAX } else { 0 });
						break 'b94;
					}
				}
				'b113: {
					v286 = v285;
					v287 = and_r(v9, v286);
					v288 = any(&v287);
					if v288 {
						v291 = i8df422117aa13bbc(cx, fp.wrapping_add(5120), v287, a1, add_r(splat(a2 as u32), v181), v195);
						if v288 {
							if v205 {
								(v296, v297) = (v291, 0u32);
								'l137: loop {
									v298 = a0.wrapping_add(1360u64);
									v301 = v298.wrapping_add((((v297 as u64)).wrapping_mul(16u64)));
									v303 = (((v301.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v305 = ((v303 as u64)).wrapping_shl(1u64 as u32);
									v309 = i77423895955b3b19(cx, fp.wrapping_add(5120), v287, a1, v296, splat64(((v305 ^ ((v303.wrapping_shr((63i64 as i64) as u32) as u64)))) as u64));
									v311 = (((v301.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v313 = i77423895955b3b19(cx, fp.wrapping_add(5120), v287, a1, v309, splat64(((v311 as u64)) as u64));
									if v288 {
										v319 = v297.wrapping_add(1u32);
										if v288 {
											if ((v319 < v194)) {
												(v296, v297) = (v313, v319);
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
				v294 = add_r(v181, splat(v232 as u32));
				v327 = v294;
				break 'b126;
			} else {
				if ((v37 == 2u32)) {
					v330 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v331 = (v330 as u32);
					(v335, v336, v337) = (v9, a3, splat(0u32 as u32));
					'l62: loop {
						'b78: {
							v338 = any(&v335);
							if v338 {
								v344 = clt_r(v336, splat(v331 as u32));
								v345 = and_r(v335, v344);
								v346 = any(&v345);
								if v346 {
									v349 = a0.wrapping_add(18768u64);
									v352 = add64(splat64(v349 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v354 = ld_u64((0u64.wrapping_add((v349 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v345, v336), 16);
									v355 = ne64(v354, splat64((-1i64 as i64) as u64));
									v356 = v355;
									v357 = and_r(v345, v356);
									v359 = ld_u64(base_on(&v357, 0u64.wrapping_add((v349 as u64)).wrapping_add(8u64)), ix_on(v357, v336), 16);
									v362 = and_r(v355, lt64s(splat64((0i64 as i64) as u64), v359));
									v363 = bic_r(v345, v362);
									v366 = bsl_r(v345, add_r(v337, bsl_r(v363, splat(0u32 as u32), splat(1u32 as u32))), v337);
									if v346 {
										v369 = add_r(v336, splat(a4 as u32));
										(v335, v336, v337) = (v345, v369, v366);
										continue 'l62;
									} else {
										v340 = v366;
										break 'b78;
									}
								} else {
									v340 = v337;
									break 'b78;
								}
							} else {
								v340 = v337;
								break 'b78;
							}
						}
						'b95: {
							v341 = i5c351b337da47a6e(cx, fp.wrapping_add(5120), v9, v340, a3, a4, a5);
							if v48 {
								v372 = ceq_r(a3, splat(0u32 as u32));
								v375 = v372;
								break 'b95;
							} else {
								v375 = splat(if v48 { u32::MAX } else { 0 });
								break 'b95;
							}
						}
						'b114: {
							v376 = v375;
							v377 = and_r(v9, v376);
							v378 = any(&v377);
							if v378 {
								v380 = add_r(splat(a2 as u32), v181);
								v382 = i8df422117aa13bbc(cx, fp.wrapping_add(5120), v377, a1, v380, ((v341 as u64)));
								break 'b114;
							} else {
								break 'b114;
							}
						}
						'b139: {
							v385 = (v341 as u64);
							if ((v385 >= 128u64)) {
								(v388, v389) = (1u32, v385);
								'l138: loop {
									v390 = v388.wrapping_add(1u32);
									if v182 {
										v398 = v389.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v398 >= 128u64)) {
												(v388, v389) = (v390, v398);
												continue 'l138;
											} else {
												v392 = v390;
												break 'b139;
											}
										} else {
											v392 = v390;
											break 'b139;
										}
									} else {
										v392 = v390;
										break 'b139;
									}
								}
							} else {
								v392 = 1u32;
								break 'b139;
							}
						}
						v393 = add_r(v181, splat(v392 as u32));
						if ((0u32 < v331)) {
							(v406, v407) = (0u32, v393);
							'l157: loop {
								'b170: {
									v408 = add_r(splat(v406 as u32), a3);
									v409 = clt_r(v408, splat(v331 as u32));
									v410 = v409;
									v411 = and_r(v9, v410);
									v412 = a0.wrapping_add(18768u64);
									v415 = add64(splat64(v412 as u64), mul64(cat_w(v408, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v416 = add64(v415, splat64(0u64 as u64));
									v417 = ld_u64(base_on(&v411, 0u64.wrapping_add((v412 as u64)).wrapping_add(0u64)), ix_on(v411, v408), 16);
									v419 = and_r(v409, ne64(v417, splat64((-1i64 as i64) as u64)));
									v420 = v419;
									v421 = and_r(v9, v420);
									v422 = add64(v415, splat64(8u64 as u64));
									v423 = ld_u64(base_on(&v421, 0u64.wrapping_add((v412 as u64)).wrapping_add(8u64)), ix_on(v421, v408), 16);
									v425 = and_r(v419, lt64s(splat64((0i64 as i64) as u64), v423));
									v426 = v425;
									v427 = and_r(v9, v426);
									v428 = bic_r(v9, v426);
									v429 = any(&v427);
									if v429 {
										v433 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v427, v408), 16);
										v434 = v433;
										(v443, v444, v445) = (v427, v434, splat(1u32 as u32));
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
											v449 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v427, v408), 16);
											v450 = v449;
											(v466, v467, v468) = (v427, v450, splat(1u32 as u32));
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
												v437 = v472;
												break 'b170;
											}
										}
									} else {
										v437 = splat(v25 as u32);
										break 'b170;
									}
								}
								'b184: {
									v438 = bsl_r(v428, splat(0u32 as u32), v437);
									v439 = (fp as u64).wrapping_add(3840);
									i2b706c2eb3b712eb(cx, fp.wrapping_add(5120), v9, v438, a3, a4, a5, v439.wrapping_sub(v142));
									if v48 {
										v490 = v425;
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
										v495 = add_r(splat(a2 as u32), v407);
										v496 = fla((fp as u64).wrapping_add(3840), 8);
										v497 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
										v498 = add_r(v495, v497);
										v499 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v492, v408), 16);
										v501 = i77423895955b3b19(cx, fp.wrapping_add(5120), v492, a1, v498, v499);
										v502 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v492, v408), 16);
										v504 = i77423895955b3b19(cx, fp.wrapping_add(5120), v492, a1, v501, v502);
										break 'b200;
									} else {
										break 'b200;
									}
								}
								v507 = fla((fp as u64).wrapping_add(3844), 8);
								v508 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
								v509 = add_r(v407, v508);
								if v182 {
									v511 = v406.wrapping_add(a4);
									if v182 {
										if ((v511 < v331)) {
											(v406, v407) = (v511, v509);
											continue 'l157;
										} else {
											v327 = v509;
											break 'b126;
										}
									} else {
										v327 = v509;
										break 'b126;
									}
								} else {
									v327 = v509;
									break 'b126;
								}
							}
						} else {
							v327 = v393;
							break 'b126;
						}
					}
				} else {
					'b71: {
						v333 = (v37 == 1u32);
						if v333 {
							v519 = a0.wrapping_add(2384u64);
							v523 = v519;
							break 'b71;
						} else {
							v521 = a0.wrapping_add(51536u64);
							v523 = v521;
							break 'b71;
						}
					}
					'b91: {
						if v333 {
							v527 = 4096u32;
							break 'b91;
						} else {
							v527 = 8192u32;
							break 'b91;
						}
					}
					(v529, v530, v531) = (v9, a3, splat(0u32 as u32));
					'l96: loop {
						'b117: {
							v532 = any(&v529);
							if v532 {
								v538 = clt_r(v530, splat(v527 as u32));
								v539 = and_r(v529, v538);
								v540 = any(&v539);
								if v540 {
									v546 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v523 as u64))) as *const u32, v530.0[r], v539.0[r]) }]);
									v548 = cne_r(v546, splat(0u32 as u32));
									v549 = bic_r(v539, v548);
									v552 = bsl_r(v539, add_r(v531, bsl_r(v549, splat(0u32 as u32), splat(1u32 as u32))), v531);
									if v540 {
										v555 = add_r(v530, splat(a4 as u32));
										(v529, v530, v531) = (v539, v555, v552);
										continue 'l96;
									} else {
										v534 = v552;
										break 'b117;
									}
								} else {
									v534 = v531;
									break 'b117;
								}
							} else {
								v534 = v531;
								break 'b117;
							}
						}
						'b140: {
							v535 = i5c351b337da47a6e(cx, fp.wrapping_add(5120), v9, v534, a3, a4, a5);
							if v48 {
								v558 = ceq_r(a3, splat(0u32 as u32));
								v561 = v558;
								break 'b140;
							} else {
								v561 = splat(if v48 { u32::MAX } else { 0 });
								break 'b140;
							}
						}
						'b160: {
							v562 = v561;
							v563 = and_r(v9, v562);
							v564 = any(&v563);
							if v564 {
								v566 = add_r(splat(a2 as u32), v181);
								v568 = i8df422117aa13bbc(cx, fp.wrapping_add(5120), v563, a1, v566, ((v535 as u64)));
								if v333 {
									v575 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v577 = ((v575 as u64)).wrapping_shl(1u64 as u32);
									v581 = i8df422117aa13bbc(cx, fp.wrapping_add(5120), v563, a1, v568, ((v577 ^ ((v575.wrapping_shr((63i64 as i64) as u32) as u64)))));
									break 'b160;
								} else {
									break 'b160;
								}
							} else {
								break 'b160;
							}
						}
						'b172: {
							v571 = (v535 as u64);
							if ((v571 >= 128u64)) {
								(v584, v585) = (1u32, v571);
								'l171: loop {
									v586 = v584.wrapping_add(1u32);
									if v182 {
										v592 = v585.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v592 >= 128u64)) {
												(v584, v585) = (v586, v592);
												continue 'l171;
											} else {
												v588 = v586;
												break 'b172;
											}
										} else {
											v588 = v586;
											break 'b172;
										}
									} else {
										v588 = v586;
										break 'b172;
									}
								}
							} else {
								v588 = 1u32;
								break 'b172;
							}
						}
						'b189: {
							if v333 {
								v601 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v603 = ((v601 as u64)).wrapping_shl(1u64 as u32);
								v606 = (v603 ^ ((v601.wrapping_shr((63i64 as i64) as u32) as u64)));
								if ((v606 >= 128u64)) {
									(v616, v617) = (1u32, v606);
									'l197: loop {
										v618 = v616.wrapping_add(1u32);
										if v182 {
											v622 = v617.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v622 >= 128u64)) {
													(v616, v617) = (v618, v622);
													continue 'l197;
												} else {
													v610 = v618;
													break 'b189;
												}
											} else {
												v610 = v618;
												break 'b189;
											}
										} else {
											v610 = v618;
											break 'b189;
										}
									}
								} else {
									v610 = 1u32;
									break 'b189;
								}
							} else {
								v610 = 0u32;
								break 'b189;
							}
						}
						v613 = (words1(add_r(v181, splat(v588.wrapping_add(v610) as u32)))[first(&v9) & 15] as u32);
						v614 = i5f12f3e144b9c1c5(cx, fp.wrapping_add(5120), v9, v523, v527, a1, a2, v613, a3, a4, a5);
						v327 = v614;
						break 'b126;
					}
				}
			}
		}
		return v327;
	}
}

/// `wv_xhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide1f289fd1fb8462(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v28: R<1>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v59: R<1>;
	let mut v62: u32;
	v1 = k;
	v21 = eor_r(splat(2654435769u32 as u32), a10);
	(v23, v24, v25) = (v1, 0u32, v21);
	'l1: loop {
		'b6: {
			v26 = any(&v23);
			if v26 {
				v33 = clt_r(splat(v24 as u32), a9);
				v34 = and_r(v23, v33);
				v35 = any(&v34);
				if v35 {
					v38 = (fp as u64).wrapping_add(20736);
					v39 = (fp as u64).wrapping_add(58368);
					ie01c505effd3bd5d(cx, fp.wrapping_add(30720), v34, a0, a1, a2, a3, a4, a5, a6, v38.wrapping_sub(v39));
					v42 = fla((fp as u64).wrapping_add(20736), 296);
					v43 = (l64(v42)[first(&v34) & 15] as u64);
					core::ptr::copy((v43 as u64) as *const u8, (v38 as u64) as *mut u8, 296);
					v49 = i69d69cfaa0f49fcc(cx, fp.wrapping_add(30720), v34, v38, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v24))) as u32)));
					v50 = v49;
					v54 = bsl_r(v34, mul_r(eor_r(v25, (lo::<1, 2>(v50))), splat(2246822519u32 as u32)), v25);
					v59 = bsl_r(v34, mul_r(eor_r(v54, (lo::<1, 2>(shr64(v50, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v25);
					if v35 {
						v62 = v24.wrapping_add(1u32);
						(v23, v24, v25) = (v34, v62, v59);
						continue 'l1;
					} else {
						v28 = v59;
						break 'b6;
					}
				} else {
					v28 = v25;
					break 'b6;
				}
			} else {
				v28 = v25;
				break 'b6;
			}
		}
		return eor_r(v28, R([{ let r = 0usize; vshlq_u32(v28.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
	}
}

/// `wv_holds_key`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide2ee5f741c13cc5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u32, a6: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v83: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v95: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v121: u32;
	let mut v122: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v123: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v125: R<1>;
	let mut v141: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v147: R<2>;
	let mut v158: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v155: u32;
	'b5: {
		v4 = k;
		v15 = 0u32;
		v20 = 0i64;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = ceq_r(a4, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = add_r(a2, splat(8u32 as u32));
				v34 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v28, v31), 1);
				v35 = sub_r(v34, splat(1u32 as u32));
				v36 = fla((fp as u64).wrapping_add(11264), 384);
				v37 = fla((fp as u64).wrapping_add(23552), 384);
				v38 = (fp as u64).wrapping_add(23552);
				v39 = (fp as u64).wrapping_add(55808);
				ica855d72ba1e090d(cx, fp.wrapping_add(37376), v28, a0, a4, v38.wrapping_sub(v39));
				cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23552), &v28, 384);
				v43 = fla((fp as u64).wrapping_add(11568), 384);
				v45 = clt_r(v35, splat(2u32 as u32));
				v46 = bic_r(v28, v45);
				stj_u32(v28, bsl_r(v46, splat(2u32 as u32), v35), |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 384)) as *mut u8);
				v49 = fla((fp as u64).wrapping_add(11544), 384);
				v50 = i8f83d4e606c4f511(cx, fp.wrapping_add(37376), v28, v24, a3, 0u32);
				v51 = cat_w(v50, R([vdupq_n_u32(0); 1]));
				v53 = cgt_r(v35, splat(1u32 as u32));
				v54 = and_r(v28, v53);
				v55 = bic_r(v28, v53);
				v56 = any(&v54);
				if v56 {
					v61 = i8f83d4e606c4f511(cx, fp.wrapping_add(37376), v54, v24, a3, 1u32);
					v64 = v61;
					break 'b6;
				} else {
					v64 = splat(v15 as u32);
					break 'b6;
				}
			}
			'b11: {
				stj_u64(v28, orr_r(v51, shl64(cat_w(bsl_r(v55, splat(0u32 as u32), v64), R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 384)) as *mut u8);
				v70 = fla((fp as u64).wrapping_add(11528), 384);
				v72 = cgt_r(v35, splat(0u32 as u32));
				v73 = and_r(v28, v72);
				v74 = bic_r(v28, v72);
				v75 = any(&v73);
				if v75 {
					if ((a6 == 4294967295u32)) {
						v85 = ied1a4bc7001a42d3(cx, fp.wrapping_add(49152), v73, a0, a1, a2, 0u32);
						v80 = v85;
						break 'b11;
					} else {
						v87 = ibf8ecc9fb06c85a3(cx, fp.wrapping_add(49152), v73, a0, v24, a3, a5, a6, 0u32);
						v80 = v87;
						break 'b11;
					}
				} else {
					v80 = splat64(v20 as u64);
					break 'b11;
				}
			}
			'b16: {
				stj_u64(v28, bsl_w(v74, splat64((0i64 as i64) as u64), v80), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 384)) as *mut u8);
				v83 = fla((fp as u64).wrapping_add(11536), 384);
				if v56 {
					if ((a6 == 4294967295u32)) {
						v97 = ied1a4bc7001a42d3(cx, fp.wrapping_add(49152), v54, a0, a1, a2, 1u32);
						v92 = v97;
						break 'b16;
					} else {
						v99 = ibf8ecc9fb06c85a3(cx, fp.wrapping_add(49152), v54, a0, v24, a3, a5, a6, 1u32);
						v92 = v99;
						break 'b16;
					}
				} else {
					v92 = splat64(v20 as u64);
					break 'b16;
				}
			}
			stj_u64(v28, bsl_w(v55, splat64((0i64 as i64) as u64), v92), |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 384)) as *mut u8);
			v95 = id8de6f534f9a2dfd(cx, fp.wrapping_add(37376), v28, v36);
			(v101, v102, v103, v104) = (v28, v95, v27, splat(if false { u32::MAX } else { 0 }));
			'l17: loop {
				'b22: {
					v105 = any(&v101);
					if v105 {
						v113 = cne_r(v102, splat(4294967295u32 as u32));
						v114 = and_r(v101, v113);
						v115 = any(&v114);
						if v115 {
							(v120, v121, v122) = (v114, 2u32, splat(if true { u32::MAX } else { 0 }));
							'l23: loop {
								'b28: {
									v123 = any(&v120);
									if v123 {
										v136 = and_r(clt_r(splat(v121 as u32), v35), v122);
										v137 = and_r(v120, v136);
										v138 = any(&v137);
										if v138 {
											'b33: {
												v141 = ide8d86897436bd34(cx, fp.wrapping_add(37376), v137, a0, v24, a3, a4, v102, splat(v121 as u32));
												if ((a6 == 4294967295u32)) {
													v145 = ied1a4bc7001a42d3(cx, fp.wrapping_add(49152), v137, a0, a1, a2, v121);
													v149 = v145;
													break 'b33;
												} else {
													v147 = ibf8ecc9fb06c85a3(cx, fp.wrapping_add(49152), v137, a0, v24, a3, a5, a6, v121);
													v149 = v147;
													break 'b33;
												}
											}
											v151 = bsl_r(v137, eq64(v141, v149), v122);
											v152 = bic_r(v137, v103);
											v153 = any(&v152);
											if v153 {
												v155 = v121.wrapping_add(1u32);
												(v120, v121, v122) = (v152, v155, v151);
												continue 'l23;
											} else {
												v125 = v151;
												break 'b28;
											}
										} else {
											v125 = v122;
											break 'b28;
										}
									} else {
										v125 = v122;
										break 'b28;
									}
								}
								v126 = bic_r(v114, v103);
								v127 = v125;
								v128 = and_r(v126, v127);
								v129 = bsl_r(v128, splat(if true { u32::MAX } else { 0 }), v104);
								v130 = orr_r(v103, v128);
								v131 = bic_r(v114, v130);
								v132 = any(&v131);
								if v132 {
									v158 = id8de6f534f9a2dfd(cx, fp.wrapping_add(37376), v131, v36);
									(v101, v102, v103, v104) = (v131, v158, v130, v129);
									continue 'l17;
								} else {
									(v107, v108) = (v130, v129);
									break 'b22;
								}
							}
						} else {
							(v107, v108) = (v103, v104);
							break 'b22;
						}
					} else {
						(v107, v108) = (v103, v104);
						break 'b22;
					}
				}
				v109 = bic_r(v28, v107);
				v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v108);
				v59 = v110;
				break 'b5;
			}
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v59;
}

/// `wv_grp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide5408ac4a26facc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v66: R<1>;
	let mut v43: R<1>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	'b3: {
		v4 = k;
		sta_u8(a4, v4, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
		sta_u8(a6, v4, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
		sta_u8(a8, v4, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
		v24 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(3584), v4, a0, a1);
		v30 = lda_u64_o(add64(a0, cat_w(add_r(v24, mul_r(splat(8u32 as u32), add_r(a2, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v4);
		sta_u64(a5, v4, v30);
		v32 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(3584), v4, a0, a1);
		v38 = lda_u64_o(add64(a0, cat_w(add_r(v32, mul_r(splat(8u32 as u32), add_r(a2, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v4);
		sta_u64(a7, v4, v38);
		if ((a3 == 6u32)) {
			v66 = splat(0u32 as u32);
			break 'b3;
		} else {
			'b6: {
				v43 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(3584), v4, a0, a1);
				v49 = lda_u64_o(add64(a0, cat_w(add_r(v43, mul_r(splat(8u32 as u32), add_r(a2, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v4);
				v51 = ne64(and_r(v49, splat64((2i64 as i64) as u64)), splat64((0i64 as i64) as u64));
				v52 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(3584), v4, a0, a1);
				v58 = lda_u64_o(add64(a0, cat_w(add_r(v52, mul_r(splat(8u32 as u32), add_r(a2, splat(8u32 as u32)))), R([vdupq_n_u32(0); 1]))), v4);
				v59 = lo::<1, 2>(v58);
				v61 = ceq_r(v59, splat(1u32 as u32));
				v62 = and_r(v4, v61);
				v63 = bic_r(v4, v61);
				v64 = any(&v62);
				if v64 {
					sta_u8(a4, v62, and_r(v51, splat(1)));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b11: {
				v71 = any(&v63);
				if v71 {
					'b12: {
						v74 = ceq_r(v59, splat(2u32 as u32));
						v75 = and_r(v63, v74);
						v76 = bic_r(v63, v74);
						v77 = any(&v75);
						if v77 {
							sta_u8(a8, v75, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)));
							break 'b12;
						} else {
							break 'b12;
						}
					}
					v93 = any(&v76);
					if v93 {
						v95 = v51;
						v96 = and_r(v76, v95);
						v97 = lda_u64(a5, v96);
						v98 = lda_u64(a7, v96);
						v102 = ceq_r(and_r(v51, eq64(v97, v98)), R([vdupq_n_u32(0); 1]));
						v103 = and_r(v76, v102);
						v104 = any(&v103);
						if v104 {
							sta_u8(a4, v103, and_r(v51, splat(1)));
							sta_u8(a6, v103, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)));
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v80 = cne_r(lda_u8(a4, v4), R([vdupq_n_u32(0); 1]));
			v81 = v80;
			v82 = bic_r(v4, v81);
			v83 = bsl_r(v82, splat(0u32 as u32), splat(1u32 as u32));
			v84 = cne_r(lda_u8(a6, v4), R([vdupq_n_u32(0); 1]));
			v85 = v84;
			v86 = bic_r(v4, v85);
			v88 = add_r(v83, bsl_r(v86, splat(0u32 as u32), splat(1u32 as u32)));
			v66 = v88;
			break 'b3;
		}
	}
	return v66;
}

/// `wave_gate_pick_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide838851cfd9cc56(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i836c76f5f770c44d(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide8d86897436bd34(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v88: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v89: u64;
	let mut v55: R<2>;
	let mut v90: u64;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = i3f6602d2dff3588b(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i5784cd38968006d9(cx, fp.wrapping_add(9216), v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((fp as u64).wrapping_add(7168), 4);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v88 = v41.wrapping_shl(5u64 as u32);
						v42 = add64(v39, splat64(v88 as u64));
						v44 = ia787b76ac43c9e6d(cx, fp.wrapping_add(9216), v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let v: R<2> = v44; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v31, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v31, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((fp as u64).wrapping_add(7168), 4);
			v89 = (fp as u64).wrapping_add(7168);
			v55 = fla((fp as u64).wrapping_add(8192), 4);
			v90 = (fp as u64).wrapping_add(8192);
			v56 = i5910586145b22127(cx, fp.wrapping_add(9216), v31, splat64(a0 as u64), v53, v89, v90);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v76 = i7a377461558249a5(cx, fp.wrapping_add(9216), v62, a0, v75);
				v77 = fla((fp as u64).wrapping_add(8320), 4);
				v78 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v82 = lda_u32_o(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `wv_find`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideb69b2c3d61b088(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i8944a1576d0a6d50(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = ifb463512acf86a42(cx, fp.wrapping_add(11776), v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idebee7cc5076ffb2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v20: u32;
	let mut v17: u32;
	'b3: {
		v2 = k;
		v9 = id89e9e371b648cf1(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 0u32, a3);
		v12 = (words1(ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64)))[first(&v2) & 15] != 0);
		if v12 {
			v20 = 1u32;
			break 'b3;
		} else {
			v17 = (words1((lo::<1, 2>(shr64(v9, (1u64 as u32) % 64))))[first(&v2) & 15] as u32);
			if ((v17 < 1u32)) {
				v20 = 1u32;
				break 'b3;
			} else {
				v20 = v17;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idec1aef5beceec7f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v14: u32;
	let mut v15: i64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: bool;
	'b4: {
		v1 = k;
		v7 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v7)) {
			(v10, v11) = (0u32, v7);
			'l3: loop {
				'b7: {
					v14 = v10.wrapping_add(v11.wrapping_sub(v10).wrapping_shr(1u32 as u32));
					v15 = i2c626f99e83ff0d4(cx, fp.wrapping_add(2048), v1, a0, v14);
					if ((v15 < a1)) {
						v22 = v14.wrapping_add(1u32);
						(v25, v26) = (v22, v11);
						break 'b7;
					} else {
						(v25, v26) = (v10, v14);
						break 'b7;
					}
				}
				v27 = any(&v1);
				if v27 {
					if ((v25 < v26)) {
						(v10, v11) = (v25, v26);
						continue 'l3;
					} else {
						v18 = v25;
						break 'b4;
					}
				} else {
					v18 = v25;
					break 'b4;
				}
			}
		} else {
			v18 = 0u32;
			break 'b4;
		}
	}
	return v18;
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idedc0b6b402c6cfb(cx: Cx) {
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
	i16a98432a2b86e33(cx, fp.wrapping_add(8192), v1, v64);
	return;
}


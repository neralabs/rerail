//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i833a3bdadefdb2eb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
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
			v33 = i658f86c8e68d155d(cx, fp.wrapping_add(10752), v11, a0, v32);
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
			v56 = i658f86c8e68d155d(cx, fp.wrapping_add(10752), v11, a0, v55);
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
			v79 = i658f86c8e68d155d(cx, fp.wrapping_add(10752), v11, a0, v78);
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
			v102 = i658f86c8e68d155d(cx, fp.wrapping_add(10752), v11, a0, v101);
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
			v125 = i658f86c8e68d155d(cx, fp.wrapping_add(10752), v11, a0, v124);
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
			v148 = i658f86c8e68d155d(cx, fp.wrapping_add(10752), v11, a0, v147);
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
			v171 = i658f86c8e68d155d(cx, fp.wrapping_add(10752), v11, a0, v170);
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
			v194 = i658f86c8e68d155d(cx, fp.wrapping_add(10752), v11, a0, v193);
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
			v217 = i658f86c8e68d155d(cx, fp.wrapping_add(10752), v11, a0, v216);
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

/// `sk_label_slot`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i833d5a0fe0c18d62(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v42: R<2>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = i54b83b1546fc88d9(cx, fp.wrapping_add(2560), v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<2, 4>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8352ca5f03c55503(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i8a47f6294bee93ed(cx, fp.wrapping_add(2048), v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `ungiven_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83a3b50f05a0d2af(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: u32;
	let mut v46: R<2>;
	let mut v50: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v57: u64;
	let mut v63: i32;
	let mut v64: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v101: R<2>;
	let mut v88: u32;
	let mut v103: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v127: u32;
	'b3: {
		v4 = k;
		v18 = i01a6dbff30e23fa9(cx, fp.wrapping_add(17920), v4, a0, a1, a2);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			v24 = fla((fp as u64).wrapping_add(14592), 80);
			id9d54fb3f9a63d3e(cx, fp.wrapping_add(17920), v21, a0, v18);
			v26 = fla((fp as u64).wrapping_add(26624), 80);
			cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v21, 80);
			v28 = i36a619d5bd3d99b0(cx, fp.wrapping_add(17920), v21, splat64(a0 as u64), splat(a1 as u32), v18, v24, a2);
			v29 = bsl_r(v21, v28, v19);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v19;
			break 'b3;
		}
	}
	'b8: {
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 2]));
		v35 = and_r(v4, v34);
		v36 = bic_r(v4, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v42 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v40 < v42)) {
					v50 = v40;
					break 'b9;
				} else {
					v50 = v42;
					break 'b9;
				}
			}
			'b14: {
				if v37 {
					if ((0u32 < v50)) {
						(v52, v53, v54, v55) = (v36, 0u32, splat(0u32 as u32), v35);
						'l15: loop {
							'b22: {
								v57 = (((base_on(&v52, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v63 = (((base_on(&v52, (a3.wrapping_add(((v57.wrapping_add(((4u32.wrapping_mul(v53) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v64 = (v63 > (0i64 as i32));
								if v64 {
									v76 = icac6b72cd54e3aa2(cx, fp.wrapping_add(8192), v52, a0, a1, a2, a3, v53, a4);
									v77 = bsl_r(v52, v76, splat(if v64 { u32::MAX } else { 0 }));
									v80 = v77;
									break 'b22;
								} else {
									v80 = splat(if v64 { u32::MAX } else { 0 });
									break 'b22;
								}
							}
							v81 = v80;
							v82 = and_r(v52, v81);
							v83 = bsl_r(v82, splat(0u32 as u32), v54);
							v84 = orr_r(v55, v82);
							v85 = bic_r(v52, v84);
							v86 = any(&v85);
							if v86 {
								v88 = v53.wrapping_add(1u32);
								if v86 {
									if ((v88 < v50)) {
										(v52, v53, v54, v55) = (v85, v88, v83, v84);
										continue 'l15;
									} else {
										(v66, v67) = (v84, v83);
										break 'b14;
									}
								} else {
									(v66, v67) = (v84, v83);
									break 'b14;
								}
							} else {
								(v66, v67) = (v84, v83);
								break 'b14;
							}
						}
					} else {
						(v66, v67) = (v35, splat(0u32 as u32));
						break 'b14;
					}
				} else {
					(v66, v67) = (v35, splat(0u32 as u32));
					break 'b14;
				}
			}
			v68 = bic_r(v36, v66);
			v69 = any(&v68);
			if v69 {
				'b25: {
					if ((a5 != 0u64)) {
						'b30: {
							if v69 {
								if ((0u32 < a4)) {
									v103 = 0u32;
									'l33: loop {
										v104 = i01a6dbff30e23fa9(cx, fp.wrapping_add(17920), v68, a0, a1, a2);
										v105 = fla((fp as u64).wrapping_add(14592), 80);
										id9d54fb3f9a63d3e(cx, fp.wrapping_add(17920), v68, a0, v104);
										v107 = fla((fp as u64).wrapping_add(26624), 80);
										cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v68, 80);
										v109 = i09973015d4c5aecc(cx, fp.wrapping_add(17920), v68, v105, a2, splat(v103 as u32));
										id97c77068fe33fd1(cx, fp.wrapping_add(8192), v68, a5, a6, v103, v109);
										if v69 {
											v127 = v103.wrapping_add(1u32);
											if v69 {
												if ((v127 < a4)) {
													v103 = v127;
													continue 'l33;
												} else {
													break 'b30;
												}
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									}
								} else {
									break 'b30;
								}
							} else {
								break 'b30;
							}
						}
						v113 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v114 = mul_r(splat(4u32 as u32), a6);
						stg_u32_o((0u64.wrapping_add((v113 as u64)).wrapping_add((a5 as u64))) as *mut u8, v114, 1, v68, splat((-1i64 as i32) as u32));
						ice2d2debfc5c7dff(cx, fp.wrapping_add(9728), v68, a5, a6, (-1i64 as i32));
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v101 = bsl_r(v68, splat(1u32 as u32), v67);
				v46 = v101;
				break 'b8;
			} else {
				v46 = v67;
				break 'b8;
			}
		} else {
			v46 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v46;
}

/// `probe_order`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83c0f35d3310b9e9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: i64;
	let mut v34: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v48: i64;
	let mut v51: i32;
	let mut v61: i64;
	let mut v64: i32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v93: i64;
	let mut v94: i64;
	let mut v95: bool;
	let mut v98: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v165: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v83: u32;
	let mut v87: u32;
	let mut v174: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v184: u64;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v102: bool;
	let mut v129: i64;
	let mut v130: i64;
	let mut v131: bool;
	let mut v134: bool;
	let mut v178: i64;
	let mut v181: u64;
	let mut v182: bool;
	let mut v187: i64;
	let mut v190: i32;
	let mut v194: u32;
	let mut v196: u32;
	let mut v338: bool;
	let mut v109: i64;
	let mut v110: i64;
	let mut v111: bool;
	let mut v114: bool;
	let mut v201: u32;
	let mut v209: u32;
	let mut v217: u32;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v118: u32;
	let mut v122: u32;
	let mut v213: u8;
	let mut v218: bool;
	let mut v349: R<2>;
	let mut v351: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v340: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v119: u32;
	let mut v120: bool;
	let mut v224: u64;
	let mut v225: u32;
	let mut v230: u32;
	let mut v231: i32;
	let mut v372: bool;
	let mut v138: bool;
	let mut v154: u32;
	let mut v157: u32;
	let mut v222: bool;
	let mut v248: u32;
	let mut v251: u32;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v145: i64;
	let mut v146: i64;
	let mut v147: bool;
	let mut v150: bool;
	let mut v158: u32;
	let mut v159: u32;
	let mut v237: u32;
	let mut v262: bool;
	let mut v260: u32;
	let mut v386: u32;
	let mut v387: u64;
	let mut v388: u32;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v268: u8;
	let mut v270: bool;
	let mut v273: bool;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v295: bool;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v257: u32;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u32;
	let mut v305: u32;
	let mut v306: i32;
	let mut v307: bool;
	let mut v310: bool;
	let mut v258: u32;
	let mut v277: bool;
	let mut v292: u32;
	let mut v283: u8;
	let mut v285: bool;
	let mut v288: bool;
	let mut v293: u32;
	let mut v314: bool;
	let mut v317: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v324: u32;
	let mut v325: i32;
	let mut v326: bool;
	let mut v329: bool;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v28 = a0.wrapping_add(184u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = (a1 as i64);
		v34 = (v30.wrapping_sub(((v29 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v35 = v34.wrapping_add(40u32);
		v39 = (((v29.wrapping_add(((v35.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = v34.wrapping_add(56u32);
		v44 = (((v29.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = a0.wrapping_add(340u64);
		v48 = (((v35 & ((!3u32)))) as i64);
		v51 = (((v29.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48.wrapping_add((((v51 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v44 != 0u32)) {
			'b6: {
				v61 = (((v40 & ((!7u32)))) as i64);
				v64 = (((v29.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
				v68 = (v61.wrapping_add((((v64 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v69 = (0u32 < v44);
				if v69 {
					v93 = (((v29.wrapping_add(((v68.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v94 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v6, a0, 0u32);
					v95 = (v93 < v94);
					v98 = v95;
					break 'b6;
				} else {
					v98 = v69;
					break 'b6;
				}
			}
			'b15: {
				if v98 {
					v83 = 0u32;
					'l14: loop {
						v84 = v83.wrapping_add(1u32);
						v85 = any(&v6);
						if v85 {
							'b36: {
								v102 = (v84 < v44);
								if v102 {
									v109 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v84)) as u64))) as u64)) as *const i64).read_unaligned();
									v110 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v6, a0, 0u32);
									v111 = (v109 < v110);
									v114 = v111;
									break 'b36;
								} else {
									v114 = v102;
									break 'b36;
								}
							}
							if v114 {
								v83 = v84;
								continue 'l14;
							} else {
								v87 = v84;
								break 'b15;
							}
						} else {
							v87 = v84;
							break 'b15;
						}
					}
				} else {
					v87 = 0u32;
					break 'b15;
				}
			}
			'b29: {
				v88 = (v87 < v44);
				if v88 {
					v129 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v87)) as u64))) as u64)) as *const i64).read_unaligned();
					v130 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v6, a0, 0u32);
					v131 = (v129 == v130);
					v134 = v131;
					break 'b29;
				} else {
					v134 = v88;
					break 'b29;
				}
			}
			'b49: {
				if v134 {
					v118 = v87;
					'l48: loop {
						v119 = v118.wrapping_add(1u32);
						v120 = any(&v6);
						if v120 {
							'b79: {
								v138 = (v119 < v44);
								if v138 {
									v145 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const i64).read_unaligned();
									v146 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v6, a0, 0u32);
									v147 = (v145 == v146);
									v150 = v147;
									break 'b79;
								} else {
									v150 = v138;
									break 'b79;
								}
							}
							if v150 {
								v118 = v119;
								continue 'l48;
							} else {
								v122 = v119;
								break 'b49;
							}
						} else {
							v122 = v119;
							break 'b49;
						}
					}
				} else {
					v122 = v87;
					break 'b49;
				}
			}
			'b70: {
				if ((v87 > 0u32)) {
					v154 = v87.wrapping_sub(1u32);
					v157 = v154;
					break 'b70;
				} else {
					v157 = 0u32;
					break 'b70;
				}
			}
			v158 = v157.wrapping_mul(64u32);
			v159 = v122.wrapping_mul(64u32);
			if ((v159 < v39)) {
				(v72, v73) = (v159, v158);
				break 'b5;
			} else {
				(v72, v73) = (v39, v158);
				break 'b5;
			}
		} else {
			(v72, v73) = (v39, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v75 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v76 = v34.wrapping_add(72u32);
		v80 = (((v29.wrapping_add(((v76.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v80 != 0u32)) {
			v165 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
			if ((v165 >= v75)) {
				'b25: {
					if ((0u32 < v75)) {
						(v176, v177) = (2685821657736338717u64, 0u32);
						'l24: loop {
							v178 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v6, a0, v177);
							v181 = ((v176 ^ ((v178 as u64)))).wrapping_mul(15485907386658061715u64);
							v182 = any(&v6);
							if v182 {
								v201 = v177.wrapping_add(1u32);
								if v182 {
									if ((v201 < v75)) {
										(v176, v177) = (v181, v201);
										continue 'l24;
									} else {
										v184 = v181;
										break 'b25;
									}
								} else {
									v184 = v181;
									break 'b25;
								}
							} else {
								v184 = v181;
								break 'b25;
							}
						}
					} else {
						v184 = 2685821657736338717u64;
						break 'b25;
					}
				}
				'b42: {
					v187 = (((v76 & ((!0u32)))) as i64);
					v190 = (((v29.wrapping_add(((v76 as u64))) as u64)) as *const i32).read_unaligned();
					v194 = (v187.wrapping_add((((v190 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v196 = (v184.wrapping_shr(56u64 as u32) as u32);
					if ((v73 < v72)) {
						v209 = v73;
						'l41: loop {
							'b63: {
								v213 = (((v29.wrapping_add(((v194.wrapping_add(v209) as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v213 as u32)) == v196)) {
									v224 = (((v28 as u64)) as *const u64).read_unaligned();
									v225 = (((v45 as u64)) as *const u32).read_unaligned();
									v230 = (((v224.wrapping_add(((v225.wrapping_add(4u32.wrapping_mul(v209)) as u64))) as u64)) as *const u32).read_unaligned();
									v231 = i9809506c3c37e0ec(cx, fp.wrapping_add(6144), v6, a0, v28, v230, v75);
									if ((v231 == (0i64 as i32))) {
										v217 = v209;
										break 'b42;
									} else {
										break 'b63;
									}
								} else {
									break 'b63;
								}
							}
							v222 = any(&v6);
							if v222 {
								v237 = v209.wrapping_add(1u32);
								if v222 {
									if ((v237 < v72)) {
										v209 = v237;
										continue 'l41;
									} else {
										v217 = v72;
										break 'b42;
									}
								} else {
									v217 = v72;
									break 'b42;
								}
							} else {
								v217 = v72;
								break 'b42;
							}
						}
					} else {
						v217 = v72;
						break 'b42;
					}
				}
				v218 = any(&v6);
				if v218 {
					'b75: {
						if ((v217 < v72)) {
							'b86: {
								v248 = v217.wrapping_add(1u32);
								if v218 {
									'b92: {
										v262 = (v248 < v72);
										if v262 {
											v268 = (((v29.wrapping_add(((v194.wrapping_add(v248) as u64))) as u64)) as *const u8).read_unaligned();
											v270 = (((v268 as u32)) == v196);
											v273 = v270;
											break 'b92;
										} else {
											v273 = v262;
											break 'b92;
										}
									}
									if v273 {
										v257 = v248;
										'l101: loop {
											v258 = v257.wrapping_add(1u32);
											if v218 {
												'b110: {
													v277 = (v258 < v72);
													if v277 {
														v283 = (((v29.wrapping_add(((v194.wrapping_add(v258) as u64))) as u64)) as *const u8).read_unaligned();
														v285 = (((v283 as u32)) == v196);
														v288 = v285;
														break 'b110;
													} else {
														v288 = v277;
														break 'b110;
													}
												}
												if v288 {
													v257 = v258;
													continue 'l101;
												} else {
													v260 = v258;
													break 'b86;
												}
											} else {
												v260 = v258;
												break 'b86;
											}
										}
									} else {
										v260 = v248;
										break 'b86;
									}
								} else {
									v260 = v248;
									break 'b86;
								}
							}
							if v218 {
								'b102: {
									v295 = (v260 > v248);
									if v295 {
										v298 = v260.wrapping_sub(1u32);
										v299 = (((v28 as u64)) as *const u64).read_unaligned();
										v300 = (((v45 as u64)) as *const u32).read_unaligned();
										v305 = (((v299.wrapping_add(((v300.wrapping_add(4u32.wrapping_mul(v298)) as u64))) as u64)) as *const u32).read_unaligned();
										v306 = i9809506c3c37e0ec(cx, fp.wrapping_add(6144), v6, a0, v28, v305, v75);
										v307 = (v306 != (0i64 as i32));
										v310 = v307;
										break 'b102;
									} else {
										v310 = v295;
										break 'b102;
									}
								}
								if v310 {
									v292 = v260;
									'l109: loop {
										v293 = v292.wrapping_sub(1u32);
										if v218 {
											'b117: {
												v314 = (v293 > v248);
												if v314 {
													v317 = v293.wrapping_sub(1u32);
													v318 = (((v28 as u64)) as *const u64).read_unaligned();
													v319 = (((v45 as u64)) as *const u32).read_unaligned();
													v324 = (((v318.wrapping_add(((v319.wrapping_add(4u32.wrapping_mul(v317)) as u64))) as u64)) as *const u32).read_unaligned();
													v325 = i9809506c3c37e0ec(cx, fp.wrapping_add(6144), v6, a0, v28, v324, v75);
													v326 = (v325 != (0i64 as i32));
													v329 = v326;
													break 'b117;
												} else {
													v329 = v314;
													break 'b117;
												}
											}
											if v329 {
												v292 = v293;
												continue 'l109;
											} else {
												v251 = v293;
												break 'b75;
											}
										} else {
											v251 = v293;
											break 'b75;
										}
									}
								} else {
									v251 = v260;
									break 'b75;
								}
							} else {
								v251 = v260;
								break 'b75;
							}
						} else {
							v251 = v217;
							break 'b75;
						}
					}
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v217);
					(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v251);
					(v172, v173) = (v12, v6);
					break 'b13;
				} else {
					(v172, v173) = (v6, v12);
					break 'b13;
				}
			} else {
				(v172, v173) = (v6, v12);
				break 'b13;
			}
		} else {
			(v172, v173) = (v6, v12);
			break 'b13;
		}
	}
	v174 = any(&v172);
	if v174 {
		(v335, v336, v337) = (v172, splat(v73 as u32), splat(v72 as u32));
		'l26: loop {
			'b45: {
				v338 = any(&v335);
				if v338 {
					v343 = clt_r(v336, v337);
					v344 = and_r(v335, v343);
					v345 = any(&v344);
					if v345 {
						v349 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v336, v337).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v351 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v352 = (((v28 as u64)) as *const u64).read_unaligned();
						v353 = (((v45 as u64)) as *const u32).read_unaligned();
						v355 = add_r(splat(v353 as u32), mul_r(splat(4u32 as u32), v349));
						v358 = ld_u32((0u64.wrapping_add((v352 as u64))) as *const u8, ix_on(v344, v355), 1);
						v359 = i23e05bdbdc9042b0(cx, fp.wrapping_add(6144), v344, splat64(a0 as u64), splat64(v28 as u64), v358, splat(v351 as u32));
						v361 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v359.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
						v362 = and_r(v344, v361);
						v363 = bic_r(v344, v361);
						v365 = bsl_r(v362, add_r(v349, splat(1u32 as u32)), v336);
						v366 = bsl_r(v363, v349, v337);
						v367 = bic_r(v344, v173);
						(v335, v336, v337) = (v367, v365, v366);
						continue 'l26;
					} else {
						break 'b45;
					}
				} else {
					break 'b45;
				}
			}
			v340 = bic_r(v172, v173);
			(v370, v371) = (v340, v336);
			'l56: loop {
				'b78: {
					v372 = any(&v370);
					if v372 {
						'b87: {
							v379 = clt_r(v371, splat(v39 as u32));
							v380 = v379;
							v381 = and_r(v370, v380);
							v382 = any(&v381);
							if v382 {
								v386 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
								v387 = (((v28 as u64)) as *const u64).read_unaligned();
								v388 = (((v45 as u64)) as *const u32).read_unaligned();
								v390 = add_r(splat(v388 as u32), mul_r(splat(4u32 as u32), v371));
								v393 = ld_u32((0u64.wrapping_add((v387 as u64))) as *const u8, ix_on(v381, v390), 1);
								v394 = i23e05bdbdc9042b0(cx, fp.wrapping_add(6144), v381, splat64(a0 as u64), splat64(v28 as u64), v393, splat(v386 as u32));
								v396 = bsl_r(v381, ceq_r(v394, splat((0i64 as i32) as u32)), v379);
								v399 = v396;
								break 'b87;
							} else {
								v399 = v379;
								break 'b87;
							}
						}
						v400 = v399;
						v401 = and_r(v370, v400);
						v402 = any(&v401);
						if v402 {
							v405 = bsl_r(v401, add_r(v371, splat(1u32 as u32)), v371);
							v406 = bic_r(v401, v173);
							(v370, v371) = (v406, v405);
							continue 'l56;
						} else {
							break 'b78;
						}
					} else {
						break 'b78;
					}
				}
				if any(&v340) { (((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v336)[last(&v340)] as u32)); }
				if any(&v340) { (((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v371)[last(&v340)] as u32)); }
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83db1e52153053ba(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>) {
	let mut v0: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v25 = fla((fp as u64).wrapping_add(9984), 288);
	cpy(at((fp as u64).wrapping_add(9984), iota(0), 288), l64(a0), &v0, 176);
	v27 = add64(v25, splat64(208u64 as u64));
	cpy(at((fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), l64(a5), &v0, 56);
	v29 = fla((fp as u64).wrapping_add(19456), 288);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(0u64), iota(0), 288), at((fp as u64).wrapping_add(9984).wrapping_add(0u64), iota(0), 288), &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(208u64), iota(0), 288), at((fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(19456).wrapping_add(176u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(19456).wrapping_add(184u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(19456).wrapping_add(192u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(19456).wrapping_add(200u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(19456).wrapping_add(264u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(19456).wrapping_add(268u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(19456).wrapping_add(272u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(19456).wrapping_add(276u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(19456).wrapping_add(280u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a11, |j| (((fp as u64).wrapping_add(19456).wrapping_add(284u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `wv_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83f14c1fa7ebc22e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `k0_walk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83f7d0503fc6b318(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v177: R<4>;
	let mut v679: u64;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v300: bool;
	let mut v676: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v327: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v387: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v420: R<4>;
	let mut v422: R<4>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v610: R<4>;
	let mut v611: R<4>;
	let mut v612: i64;
	let mut v614: R<4>;
	let mut v615: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v619: R<2>;
	let mut v620: u32;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v473: bool;
	let mut v629: u32;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v630: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v488: i64;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v593: R<4>;
	let mut v594: R<4>;
	let mut v595: i64;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v532: R<4>;
	let mut v533: R<4>;
	let mut v534: i64;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v646: R<4>;
	let mut v647: i64;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v541: R<2>;
	let mut v542: u32;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v663: u32;
	let mut v551: u32;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v568: R<4>;
	let mut v569: i64;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v585: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v53 = iaba7851cd7dcc571(cx, fp.wrapping_add(6144), v1, a0, a2);
		v54 = v53;
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = iee615632d29fb2bd(cx, fp.wrapping_add(6144), v55, a0, a1, a2, a3);
			(v61, v62) = (v55, v58);
			break 'b3;
		} else {
			(v61, v62) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b9: {
				v66 = ied7e667f6e9e49b2(cx, fp.wrapping_add(7168), v63, a0, a2);
				v69 = cne_r(and_r(v66, splat(65535u32 as u32)), splat(21u32 as u32));
				v70 = and_r(v63, v69);
				v71 = any(&v70);
				if v71 {
					sta_u32(a3, v70, a2);
					v77 = bsl_r(v70, splat(4u32 as u32), v62);
					v78 = orr_r(v61, v70);
					(v81, v82) = (v78, v77);
					break 'b9;
				} else {
					(v81, v82) = (v61, v62);
					break 'b9;
				}
			}
			v83 = bic_r(v63, v81);
			v84 = any(&v83);
			if v84 {
				v86 = add64(a0, splat64(8u64 as u64));
				v87 = lda_u64(v86, v83);
				v88 = add64(a0, splat64(40u64 as u64));
				v89 = lda_u64(v86, v83);
				v90 = i15e194bde77190cf(cx, fp.wrapping_add(7168), v83, v87, v88, v89, a2);
				(v93, v94, v95, v96) = (v83, v90, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v97 = any(&v93);
						if v97 {
							v107 = cne_r(v94, splat(4294967295u32 as u32));
							v108 = and_r(v93, v107);
							v109 = any(&v108);
							if v109 {
								v112 = ied7e667f6e9e49b2(cx, fp.wrapping_add(7168), v108, a0, v94);
								v117 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v112, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(26u32 as u32));
								v118 = and_r(v108, v117);
								v120 = ceq_r(v95, splat(0u32 as u32));
								v121 = bic_r(v118, v120);
								v123 = bsl_r(v118, bsl_r(v121, v96, v94), v96);
								v125 = bsl_r(v118, add_r(v95, splat(1u32 as u32)), v95);
								v126 = bic_r(v108, v81);
								v127 = any(&v126);
								if v127 {
									v130 = ib519818b281c9965(cx, fp.wrapping_add(6144), v126, a0, a2, v94);
									(v93, v94, v95, v96) = (v126, v130, v125, v123);
									continue 'l12;
								} else {
									(v99, v100) = (v125, v123);
									break 'b17;
								}
							} else {
								(v99, v100) = (v95, v96);
								break 'b17;
							}
						} else {
							(v99, v100) = (v95, v96);
							break 'b17;
						}
					}
					'b22: {
						v102 = cne_r(v99, splat(1u32 as u32));
						v103 = and_r(v83, v102);
						v104 = any(&v103);
						if v104 {
							sta_u32(a3, v103, a2);
							v134 = bsl_r(v103, splat(5u32 as u32), v82);
							v135 = orr_r(v81, v103);
							(v138, v139) = (v135, v134);
							break 'b22;
						} else {
							(v138, v139) = (v81, v82);
							break 'b22;
						}
					}
					v140 = bic_r(v83, v138);
					v141 = any(&v140);
					if v141 {
						'b27: {
							v143 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v140, a0, v100, 29u32);
							v145 = cne_r(v143, splat(4294967295u32 as u32));
							v146 = and_r(v140, v145);
							v147 = any(&v146);
							if v147 {
								sta_u32(a3, v146, v100);
								v151 = bsl_r(v146, splat(6u32 as u32), v139);
								v152 = orr_r(v138, v146);
								(v155, v156) = (v152, v151);
								break 'b27;
							} else {
								(v155, v156) = (v138, v139);
								break 'b27;
							}
						}
						v157 = bic_r(v140, v155);
						v158 = any(&v157);
						if v158 {
							'b32: {
								v160 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v157, a0, a2, 28u32);
								v162 = cne_r(v160, splat(4294967295u32 as u32));
								v163 = and_r(v157, v162);
								v164 = any(&v163);
								if v164 {
									sta_u32(a3, v163, a2);
									v168 = bsl_r(v163, splat(7u32 as u32), v156);
									v169 = orr_r(v155, v163);
									(v172, v173) = (v169, v168);
									break 'b32;
								} else {
									(v172, v173) = (v155, v156);
									break 'b32;
								}
							}
							v174 = bic_r(v157, v172);
							v175 = any(&v174);
							if v175 {
								v177 = fla((fp as u64).wrapping_add(1792), 4);
								v679 = (fp as u64).wrapping_add(1792);
								v178 = ia5278434cb3454dd(cx, fp.wrapping_add(6144), v174, a0, v100, v679, a3);
								v180 = cne_r(v178, splat(4294967295u32 as u32));
								v181 = and_r(v174, v180);
								v182 = bsl_r(v181, v178, v173);
								v183 = orr_r(v172, v181);
								v184 = bic_r(v174, v183);
								v185 = any(&v184);
								if v185 {
									'b39: {
										v188 = add64(a0, splat64(176u64 as u64));
										v189 = lda_u64(v188, v184);
										v190 = cat_w(a2, R([vdupq_n_u32(0); 2]));
										v191 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										i7ed5e3d39b22d63d(cx, fp.wrapping_add(6144), v184, a1, 0u32, v189, v190, v191, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v193 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v184, a0, v100, 30u32);
										v195 = cne_r(v193, splat(4294967295u32 as u32));
										v196 = and_r(v184, v195);
										v197 = any(&v196);
										if v197 {
											v200 = i0b1a90103d9f4ff3(cx, fp.wrapping_add(6144), v196, a0, a1, a2, splat((-1i64 as i32) as u32), v193, a3);
											v202 = cne_r(v200, splat(4294967295u32 as u32));
											v203 = and_r(v196, v202);
											v204 = bsl_r(v203, v200, v182);
											v205 = orr_r(v183, v203);
											(v208, v209) = (v205, v204);
											break 'b39;
										} else {
											(v208, v209) = (v183, v182);
											break 'b39;
										}
									}
									v210 = bic_r(v184, v208);
									v211 = any(&v210);
									if v211 {
										v213 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v210, a0, a2, 27u32);
										v215 = ceq_r(v213, splat(4294967295u32 as u32));
										v216 = and_r(v210, v215);
										v217 = bsl_r(v216, splat(4294967295u32 as u32), v209);
										v218 = orr_r(v208, v216);
										v219 = bic_r(v210, v218);
										v220 = any(&v219);
										if v220 {
											'b46: {
												v223 = ied7e667f6e9e49b2(cx, fp.wrapping_add(7168), v219, a0, v213);
												v226 = cne_r(and_r(v223, splat(65535u32 as u32)), splat(23u32 as u32));
												v227 = and_r(v219, v226);
												v228 = any(&v227);
												if v228 {
													sta_u32(a3, v227, v213);
													v232 = bsl_r(v227, splat(8u32 as u32), v217);
													v233 = orr_r(v218, v227);
													(v236, v237) = (v233, v232);
													break 'b46;
												} else {
													(v236, v237) = (v218, v217);
													break 'b46;
												}
											}
											v238 = bic_r(v219, v236);
											v239 = any(&v238);
											if v239 {
												v241 = lda_u64(v86, v238);
												v242 = lda_u64(v86, v238);
												v243 = i15e194bde77190cf(cx, fp.wrapping_add(7168), v238, v241, v88, v242, v213);
												(v246, v247, v248, v249, v250) = (v238, v243, v236, splat((0i64 as i32) as u32), v237);
												'l49: loop {
													'b54: {
														v251 = any(&v246);
														if v251 {
															v259 = cne_r(v247, splat(4294967295u32 as u32));
															v260 = and_r(v246, v259);
															v261 = any(&v260);
															if v261 {
																'b59: {
																	v264 = if985aa11d024d0cd(cx, fp.wrapping_add(6144), v260, a0, v247);
																	v266 = ceq_r(v264, R([vdupq_n_u32(0); 2]));
																	v267 = and_r(v260, v266);
																	v268 = bic_r(v260, v267);
																	v269 = bic_r(v268, v248);
																	v270 = any(&v269);
																	if v270 {
																		'b60: {
																			v273 = ied7e667f6e9e49b2(cx, fp.wrapping_add(7168), v269, a0, v247);
																			v274 = and_r(v273, splat(65535u32 as u32));
																			v276 = ceq_r(v274, splat(25u32 as u32));
																			v277 = and_r(v269, v276);
																			v278 = bic_r(v269, v276);
																			v279 = any(&v277);
																			if v279 {
																				v289 = lda_u64(add64(a0, splat64(184u64 as u64)), v277);
																				v290 = ic0ae5a8a069196b0(cx, fp.wrapping_add(6144), v277, a0, a1, a2, v249, v289, v247, a3);
																				v292 = cne_r(v290, splat(4294967295u32 as u32));
																				v293 = and_r(v277, v292);
																				v294 = bsl_r(v293, v290, v250);
																				v295 = orr_r(v248, v293);
																				(v298, v299) = (v294, v295);
																				break 'b60;
																			} else {
																				(v298, v299) = (v250, v248);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v300 = any(&v278);
																			if v300 {
																				'b70: {
																					v303 = ceq_r(v274, splat(26u32 as u32));
																					v304 = and_r(v278, v303);
																					v305 = bic_r(v278, v303);
																					v306 = any(&v304);
																					if v306 {
																						'b71: {
																							v318 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v304, a0, v247, 33u32);
																							v320 = ceq_r(v318, splat(4294967295u32 as u32));
																							v321 = and_r(v304, v320);
																							v322 = any(&v321);
																							if v322 {
																								sta_u32(a3, v321, v247);
																								v330 = bsl_r(v321, splat(9u32 as u32), v298);
																								v331 = orr_r(v299, v321);
																								(v334, v335) = (v331, v330);
																								break 'b71;
																							} else {
																								(v334, v335) = (v299, v298);
																								break 'b71;
																							}
																						}
																						v336 = bic_r(v304, v267);
																						v337 = bic_r(v336, v334);
																						v338 = any(&v337);
																						if v338 {
																							'b83: {
																								v340 = ied7e667f6e9e49b2(cx, fp.wrapping_add(7168), v337, a0, v318);
																								v343 = cne_r(and_r(v340, splat(65535u32 as u32)), splat(25u32 as u32));
																								v344 = and_r(v337, v343);
																								v345 = any(&v344);
																								if v345 {
																									sta_u32(a3, v344, v318);
																									v349 = bsl_r(v344, splat(10u32 as u32), v335);
																									v350 = orr_r(v334, v344);
																									(v353, v354) = (v350, v349);
																									break 'b83;
																								} else {
																									(v353, v354) = (v334, v335);
																									break 'b83;
																								}
																							}
																							v355 = bic_r(v337, v267);
																							v356 = bic_r(v355, v353);
																							v357 = any(&v356);
																							if v357 {
																								v360 = lda_u64(add64(a0, splat64(192u64 as u64)), v356);
																								v361 = ic0ae5a8a069196b0(cx, fp.wrapping_add(6144), v356, a0, a1, a2, v249, v360, v318, a3);
																								v363 = cne_r(v361, splat(4294967295u32 as u32));
																								v364 = and_r(v356, v363);
																								v365 = bsl_r(v364, v361, v354);
																								v366 = orr_r(v353, v364);
																								(v325, v326) = (v365, v366);
																								break 'b70;
																							} else {
																								(v325, v326) = (v354, v353);
																								break 'b70;
																							}
																						} else {
																							(v325, v326) = (v335, v334);
																							break 'b70;
																						}
																					} else {
																						(v325, v326) = (v298, v299);
																						break 'b70;
																					}
																				}
																				v327 = any(&v305);
																				if v327 {
																					'b82: {
																						v370 = ceq_r(v274, splat(27u32 as u32));
																						v371 = and_r(v305, v370);
																						v372 = bic_r(v305, v370);
																						v373 = any(&v371);
																						if v373 {
																							'b84: {
																								v376 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v371, a0, v247, 35u32);
																								v378 = ceq_r(v376, splat(4294967295u32 as u32));
																								v379 = and_r(v371, v378);
																								v380 = any(&v379);
																								if v380 {
																									sta_u32(a3, v379, v247);
																									v390 = bsl_r(v379, splat(11u32 as u32), v325);
																									v391 = orr_r(v326, v379);
																									(v394, v395) = (v391, v390);
																									break 'b84;
																								} else {
																									(v394, v395) = (v326, v325);
																									break 'b84;
																								}
																							}
																							v396 = bic_r(v371, v267);
																							v397 = bic_r(v396, v394);
																							v398 = any(&v397);
																							if v398 {
																								'b93: {
																									v400 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v397, a0, v247, 36u32);
																									v402 = ceq_r(v400, splat(4294967295u32 as u32));
																									v403 = bic_r(v397, v402);
																									v404 = any(&v403);
																									if v404 {
																										v407 = ied7e667f6e9e49b2(cx, fp.wrapping_add(7168), v403, a0, v400);
																										v409 = bsl_r(v403, and_r(v407, splat(65535u32 as u32)), splat(0u32 as u32));
																										v412 = v409;
																										break 'b93;
																									} else {
																										v412 = splat(0u32 as u32);
																										break 'b93;
																									}
																								}
																								'b96: {
																									v413 = ceq_r(v412, splat(31u32 as u32));
																									v415 = orr_r(v413, ceq_r(v412, splat(32u32 as u32)));
																									v416 = v415;
																									v417 = and_r(v397, v416);
																									v418 = any(&v417);
																									if v418 {
																										v420 = i3dc966733ac5d69b(cx, fp.wrapping_add(6144), v417, a0, v376);
																										v422 = lda_u64(add64(a0, splat64(216u64 as u64)), v417);
																										v424 = bsl_r(v417, eq64(v420, v422), v415);
																										v427 = v424;
																										break 'b96;
																									} else {
																										v427 = v415;
																										break 'b96;
																									}
																								}
																								'b101: {
																									v428 = v427;
																									v429 = and_r(v397, v428);
																									v430 = any(&v429);
																									if v430 {
																										'b102: {
																											v432 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v429, a0, v247, 34u32);
																											v434 = ceq_r(v432, splat(4294967295u32 as u32));
																											v435 = and_r(v429, v434);
																											v436 = any(&v435);
																											if v436 {
																												sta_u32(a3, v435, v247);
																												v448 = bsl_r(v435, splat(12u32 as u32), v395);
																												v449 = orr_r(v394, v435);
																												(v452, v453) = (v449, v448);
																												break 'b102;
																											} else {
																												(v452, v453) = (v394, v395);
																												break 'b102;
																											}
																										}
																										v454 = bic_r(v429, v267);
																										v455 = bic_r(v454, v452);
																										v456 = any(&v455);
																										if v456 {
																											'b114: {
																												v458 = v413;
																												v459 = and_r(v455, v458);
																												v460 = bic_r(v455, v458);
																												v461 = any(&v459);
																												if v461 {
																													'b117: {
																														v464 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v459, a0, v400, 39u32);
																														v466 = ceq_r(v464, splat(4294967295u32 as u32));
																														v467 = and_r(v459, v466);
																														v468 = any(&v467);
																														if v468 {
																															sta_u32(a3, v467, v400);
																															v476 = bsl_r(v467, splat(16u32 as u32), v453);
																															v477 = orr_r(v452, v467);
																															(v480, v481) = (v477, v476);
																															break 'b117;
																														} else {
																															(v480, v481) = (v452, v453);
																															break 'b117;
																														}
																													}
																													v482 = bic_r(v459, v267);
																													v483 = bic_r(v482, v480);
																													v484 = any(&v483);
																													if v484 {
																														v486 = lda_u64(v188, v483);
																														v487 = sx64(v249);
																														v488 = ((-1i64 as i32) as i64);
																														v490 = lda_u64(add64(a0, splat64(208u64 as u64)), v483);
																														v491 = i3dc966733ac5d69b(cx, fp.wrapping_add(6144), v483, a0, v464);
																														i7ed5e3d39b22d63d(cx, fp.wrapping_add(6144), v483, a1, 1u32, v486, v190, v487, splat64(v488 as u64), v490, v491);
																														v493 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v483, a0, v400, 30u32);
																														v495 = cne_r(v493, splat(4294967295u32 as u32));
																														v496 = and_r(v483, v495);
																														v497 = any(&v496);
																														if v497 {
																															v500 = i0b1a90103d9f4ff3(cx, fp.wrapping_add(6144), v496, a0, a1, a2, v249, v493, a3);
																															v502 = cne_r(v500, splat(4294967295u32 as u32));
																															v503 = and_r(v496, v502);
																															v504 = bsl_r(v503, v500, v481);
																															v505 = orr_r(v480, v503);
																															(v471, v472) = (v504, v505);
																															break 'b114;
																														} else {
																															(v471, v472) = (v481, v480);
																															break 'b114;
																														}
																													} else {
																														(v471, v472) = (v481, v480);
																														break 'b114;
																													}
																												} else {
																													(v471, v472) = (v453, v452);
																													break 'b114;
																												}
																											}
																											'b125: {
																												v473 = any(&v460);
																												if v473 {
																													'b130: {
																														v508 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v460, a0, v400, 35u32);
																														v510 = ceq_r(v508, splat(4294967295u32 as u32));
																														v511 = and_r(v460, v510);
																														v512 = any(&v511);
																														if v512 {
																															sta_u32(a3, v511, v400);
																															v522 = bsl_r(v511, splat(17u32 as u32), v471);
																															v523 = orr_r(v472, v511);
																															(v526, v527) = (v523, v522);
																															break 'b130;
																														} else {
																															(v526, v527) = (v472, v471);
																															break 'b130;
																														}
																													}
																													v528 = bic_r(v460, v267);
																													v529 = bic_r(v528, v526);
																													v530 = any(&v529);
																													if v530 {
																														v532 = lda_u64(v188, v529);
																														v533 = sx64(v249);
																														v534 = ((-1i64 as i32) as i64);
																														v536 = lda_u64(add64(a0, splat64(208u64 as u64)), v529);
																														v537 = i3dc966733ac5d69b(cx, fp.wrapping_add(6144), v529, a0, v508);
																														i7ed5e3d39b22d63d(cx, fp.wrapping_add(6144), v529, a1, 1u32, v532, v190, v533, splat64(v534 as u64), v536, v537);
																														if v530 {
																															(v541, v542, v543, v544) = (v529, 0u32, v527, v526);
																															'l141: loop {
																																'b148: {
																																	if ((v542 == 0u32)) {
																																		v551 = 34u32;
																																		break 'b148;
																																	} else {
																																		v551 = 36u32;
																																		break 'b148;
																																	}
																																}
																																'b153: {
																																	v552 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v541, a0, v400, v551);
																																	v554 = ceq_r(v552, splat(4294967295u32 as u32));
																																	v555 = and_r(v541, v554);
																																	v556 = any(&v555);
																																	if v556 {
																																		sta_u32(a3, v555, v400);
																																		v559 = bsl_r(v555, splat(18u32 as u32), v543);
																																		v560 = orr_r(v544, v555);
																																		(v563, v564) = (v560, v559);
																																		break 'b153;
																																	} else {
																																		(v563, v564) = (v544, v543);
																																		break 'b153;
																																	}
																																}
																																'b156: {
																																	v565 = bic_r(v541, v563);
																																	v566 = any(&v565);
																																	if v566 {
																																		v568 = lda_u64(v188, v565);
																																		v569 = (v542 as i64);
																																		i7ed5e3d39b22d63d(cx, fp.wrapping_add(6144), v565, a1, 2u32, v568, v190, v533, splat64(v534 as u64), splat64(v569 as u64), cat_w(v552, R([vdupq_n_u32(0); 2])));
																																		v572 = i0119087f5f6e1a22(cx, fp.wrapping_add(6144), v565, a0, a1, v552, a3);
																																		v574 = cne_r(v572, splat(4294967295u32 as u32));
																																		v575 = and_r(v565, v574);
																																		v576 = bsl_r(v575, v572, v564);
																																		v577 = orr_r(v563, v575);
																																		(v580, v581) = (v577, v576);
																																		break 'b156;
																																	} else {
																																		(v580, v581) = (v563, v564);
																																		break 'b156;
																																	}
																																}
																																v582 = bic_r(v541, v580);
																																v583 = any(&v582);
																																if v583 {
																																	v585 = v542.wrapping_add(1u32);
																																	if v583 {
																																		if ((v585 < 2u32)) {
																																			(v541, v542, v543, v544) = (v582, v585, v581, v580);
																																			continue 'l141;
																																		} else {
																																			(v515, v516) = (v580, v581);
																																			break 'b125;
																																		}
																																	} else {
																																		(v515, v516) = (v580, v581);
																																		break 'b125;
																																	}
																																} else {
																																	(v515, v516) = (v580, v581);
																																	break 'b125;
																																}
																															}
																														} else {
																															(v515, v516) = (v526, v527);
																															break 'b125;
																														}
																													} else {
																														(v515, v516) = (v526, v527);
																														break 'b125;
																													}
																												} else {
																													(v515, v516) = (v472, v471);
																													break 'b125;
																												}
																											}
																											v517 = bic_r(v455, v267);
																											v518 = bic_r(v517, v515);
																											v519 = any(&v518);
																											if v519 {
																												v593 = lda_u64(v188, v518);
																												v594 = sx64(v249);
																												v595 = ((-1i64 as i32) as i64);
																												i7ed5e3d39b22d63d(cx, fp.wrapping_add(6144), v518, a1, 2u32, v593, v190, v594, splat64(v595 as u64), splat64(v595 as u64), cat_w(v432, R([vdupq_n_u32(0); 2])));
																												v598 = i0119087f5f6e1a22(cx, fp.wrapping_add(6144), v518, a0, a1, v432, a3);
																												v600 = cne_r(v598, splat(4294967295u32 as u32));
																												v601 = and_r(v518, v600);
																												v602 = bsl_r(v601, v598, v516);
																												v603 = orr_r(v515, v601);
																												v604 = bic_r(v518, v603);
																												v606 = bsl_r(v604, add_r(v249, splat((1i64 as i32) as u32)), v249);
																												v607 = orr_r(v267, v604);
																												(v439, v440, v441, v442) = (v607, v603, v606, v602);
																												break 'b101;
																											} else {
																												(v439, v440, v441, v442) = (v267, v515, v249, v516);
																												break 'b101;
																											}
																										} else {
																											(v439, v440, v441, v442) = (v267, v452, v249, v453);
																											break 'b101;
																										}
																									} else {
																										(v439, v440, v441, v442) = (v267, v394, v249, v395);
																										break 'b101;
																									}
																								}
																								v443 = bic_r(v397, v439);
																								v444 = bic_r(v443, v440);
																								v445 = any(&v444);
																								if v445 {
																									v610 = lda_u64(v188, v444);
																									v611 = sx64(v441);
																									v612 = ((-1i64 as i32) as i64);
																									v614 = lda_u64(add64(a0, splat64(200u64 as u64)), v444);
																									v615 = i3dc966733ac5d69b(cx, fp.wrapping_add(6144), v444, a0, v376);
																									i7ed5e3d39b22d63d(cx, fp.wrapping_add(6144), v444, a1, 1u32, v610, v190, v611, splat64(v612 as u64), v614, v615);
																									if v445 {
																										(v619, v620, v621, v622) = (v444, 0u32, v442, v440);
																										'l111: loop {
																											'b120: {
																												if ((v620 == 0u32)) {
																													v629 = 34u32;
																													break 'b120;
																												} else {
																													v629 = 36u32;
																													break 'b120;
																												}
																											}
																											'b133: {
																												v630 = iad73871db4ce9e71(cx, fp.wrapping_add(6144), v619, a0, v247, v629);
																												v632 = ceq_r(v630, splat(4294967295u32 as u32));
																												v633 = and_r(v619, v632);
																												v634 = any(&v633);
																												if v634 {
																													sta_u32(a3, v633, v247);
																													v637 = bsl_r(v633, splat(12u32 as u32), v621);
																													v638 = orr_r(v622, v633);
																													(v641, v642) = (v638, v637);
																													break 'b133;
																												} else {
																													(v641, v642) = (v622, v621);
																													break 'b133;
																												}
																											}
																											'b140: {
																												v643 = bic_r(v619, v641);
																												v644 = any(&v643);
																												if v644 {
																													v646 = lda_u64(v188, v643);
																													v647 = (v620 as i64);
																													i7ed5e3d39b22d63d(cx, fp.wrapping_add(6144), v643, a1, 2u32, v646, v190, v611, splat64(v612 as u64), splat64(v647 as u64), cat_w(v630, R([vdupq_n_u32(0); 2])));
																													v650 = i0119087f5f6e1a22(cx, fp.wrapping_add(6144), v643, a0, a1, v630, a3);
																													v652 = cne_r(v650, splat(4294967295u32 as u32));
																													v653 = and_r(v643, v652);
																													v654 = bsl_r(v653, v650, v642);
																													v655 = orr_r(v641, v653);
																													(v658, v659) = (v655, v654);
																													break 'b140;
																												} else {
																													(v658, v659) = (v641, v642);
																													break 'b140;
																												}
																											}
																											v660 = bic_r(v619, v658);
																											v661 = any(&v660);
																											if v661 {
																												v663 = v620.wrapping_add(1u32);
																												if v661 {
																													if ((v663 < 2u32)) {
																														(v619, v620, v621, v622) = (v660, v663, v659, v658);
																														continue 'l111;
																													} else {
																														(v383, v384, v385, v386) = (v439, v659, v658, v441);
																														break 'b82;
																													}
																												} else {
																													(v383, v384, v385, v386) = (v439, v659, v658, v441);
																													break 'b82;
																												}
																											} else {
																												(v383, v384, v385, v386) = (v439, v659, v658, v441);
																												break 'b82;
																											}
																										}
																									} else {
																										(v383, v384, v385, v386) = (v439, v442, v440, v441);
																										break 'b82;
																									}
																								} else {
																									(v383, v384, v385, v386) = (v439, v442, v440, v441);
																									break 'b82;
																								}
																							} else {
																								(v383, v384, v385, v386) = (v267, v395, v394, v249);
																								break 'b82;
																							}
																						} else {
																							(v383, v384, v385, v386) = (v267, v325, v326, v249);
																							break 'b82;
																						}
																					}
																					v387 = any(&v372);
																					if v387 {
																						sta_u32(a3, v372, v247);
																						v672 = bsl_r(v372, splat(13u32 as u32), v384);
																						v673 = orr_r(v385, v372);
																						(v309, v310, v311, v312) = (v383, v673, v386, v672);
																						break 'b67;
																					} else {
																						(v309, v310, v311, v312) = (v383, v385, v386, v384);
																						break 'b67;
																					}
																				} else {
																					(v309, v310, v311, v312) = (v267, v326, v249, v325);
																					break 'b67;
																				}
																			} else {
																				(v309, v310, v311, v312) = (v267, v299, v249, v298);
																				break 'b67;
																			}
																		}
																		v313 = bic_r(v269, v309);
																		v314 = bic_r(v313, v310);
																		v316 = bsl_r(v314, add_r(v311, splat((1i64 as i32) as u32)), v311);
																		(v282, v283, v284) = (v310, v316, v312);
																		break 'b59;
																	} else {
																		(v282, v283, v284) = (v248, v249, v250);
																		break 'b59;
																	}
																}
																v285 = bic_r(v260, v282);
																v286 = any(&v285);
																if v286 {
																	v676 = ib519818b281c9965(cx, fp.wrapping_add(6144), v285, a0, v213, v247);
																	(v246, v247, v248, v249, v250) = (v285, v676, v282, v283, v284);
																	continue 'l49;
																} else {
																	(v253, v254) = (v282, v284);
																	break 'b54;
																}
															} else {
																(v253, v254) = (v248, v250);
																break 'b54;
															}
														} else {
															(v253, v254) = (v248, v250);
															break 'b54;
														}
													}
													v255 = bic_r(v238, v253);
													v256 = bsl_r(v255, splat(4294967295u32 as u32), v254);
													v74 = v256;
													break 'b8;
												}
											} else {
												v74 = v237;
												break 'b8;
											}
										} else {
											v74 = v217;
											break 'b8;
										}
									} else {
										v74 = v209;
										break 'b8;
									}
								} else {
									v74 = v182;
									break 'b8;
								}
							} else {
								v74 = v173;
								break 'b8;
							}
						} else {
							v74 = v156;
							break 'b8;
						}
					} else {
						v74 = v139;
						break 'b8;
					}
				}
			} else {
				v74 = v82;
				break 'b8;
			}
		} else {
			v74 = v62;
			break 'b8;
		}
	}
	return v74;
}

/// `runs_same`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i845ba5f24cb4cf29(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = iedd7398fd8dc28ae(cx, fp.wrapping_add(2048), v15, a0, a1, v16);
				v20 = iedd7398fd8dc28ae(cx, fp.wrapping_add(2048), v15, a0, a2, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `semi_change_clear_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84ec330c4872902b(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<2>;
	let mut v144: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v161: u32;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v175: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v8);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = v70.wrapping_add(60u64);
					v106 = (((v105 as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v102, v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v126 = clt_r(v93, splat(v124 as u32));
					v127 = and_r(v102, v126);
					v128 = any(&v127);
					if v128 {
						v130 = v67.wrapping_add(8u64);
						v131 = (((v130 as u64)) as *const u32).read_unaligned();
						v132 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v127, v53, v131);
						v133 = (((v130 as u64)) as *const u32).read_unaligned();
						v134 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v127, v53, v133);
						v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
						stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v144 = (((v105 as u64)) as *const u32).read_unaligned();
					if ((((v144.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v150 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v151 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v102, v53, v150);
						v153 = (((v151.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v154 = 320u32.wrapping_add(v153);
						v156 = (((v151.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v158 = v154.wrapping_sub(v156).checked_div(4u32).unwrap_or(0);
						v161 = v158;
						break 'b18;
					} else {
						v161 = 0u32;
						break 'b18;
					}
				}
				v163 = clt_r(v93, splat(v161 as u32));
				v164 = and_r(v102, v163);
				v165 = any(&v164);
				if v165 {
					v167 = v67.wrapping_add(16u64);
					v168 = (((v167 as u64)) as *const u32).read_unaligned();
					v169 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v164, v53, v168);
					v170 = (((v167 as u64)) as *const u32).read_unaligned();
					v171 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v164, v53, v170);
					v173 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v175 = add_r(splat(v173 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v169 as u64))) as *mut u8, v175, 1, v164, splat(0u32 as u32));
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

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84f7e6e3fc9e92ea(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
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
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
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
				v60 = i81472c7df5287549(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i85077ed13a90c395(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v53: bool;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v64: bool;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u32;
	let mut v62: bool;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v94: bool;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v92: bool;
	'b3: {
		v5 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(14336);
		i78eecf5362c5ce7c(cx, fp.wrapping_add(40448), v5, a0, a1, a2, false);
		v19 = (fp as u64).wrapping_add(60416);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v24 = (fp as u64).wrapping_add(21248);
		v25 = a1.wrapping_add(4u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		v27 = i658f86c8e68d155d(cx, fp.wrapping_add(40448), v5, a0, v26);
		v28 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(40448), v5, v27, v23);
		v30 = (fp as u64).wrapping_add(43520);
		core::ptr::copy((v30 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		core::ptr::copy((v28 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		v34 = (((v28.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v35 = (((v25 as u64)) as *const u32).read_unaligned();
		v36 = i658f86c8e68d155d(cx, fp.wrapping_add(40448), v5, a0, v35);
		v37 = (fp as u64).wrapping_add(40448);
		core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v53 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = v34.wrapping_add(24u64);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				if ((v50 >= v48)) {
					v64 = false;
					break 'b6;
				} else {
					v56 = 16u32.wrapping_mul(v50);
					(((v49 as u64)) as *mut u32).write_unaligned(v56);
					v58 = v34.wrapping_add(28u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					(((v58 as u64)) as *mut u32).write_unaligned(((v59 ^ 1u32)));
					v62 = (v56 < v48);
					v64 = v62;
					break 'b6;
				}
			}
			'b9: {
				v65 = (fp as u64).wrapping_add(26112);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(40448), v5, v16);
				v67 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 216);
				v69 = (((v65 as u64)) as *const u32).read_unaligned();
				v70 = (fp as u64).wrapping_add(33024);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(40448), v5, v16);
				core::ptr::copy((v67 as u64) as *const u8, (v70 as u64) as *mut u8, 216);
				v74 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v75 = v69.wrapping_add(v74);
				core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v77 = (((v37 as u64)) as *const u64).read_unaligned();
				v79 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v80 = v75.wrapping_mul(v79);
				v81 = v34.wrapping_add(32u64);
				v82 = (((v81 as u64)) as *const u32).read_unaligned();
				if ((v82 >= v80)) {
					v94 = false;
					break 'b9;
				} else {
					v86 = 16u32.wrapping_mul(v82);
					(((v81 as u64)) as *mut u32).write_unaligned(v86);
					v88 = v34.wrapping_add(36u64);
					v89 = (((v88 as u64)) as *const u32).read_unaligned();
					(((v88 as u64)) as *mut u32).write_unaligned(((v89 ^ 1u32)));
					v92 = (v86 < v80);
					v94 = v92;
					break 'b9;
				}
			}
			if v64 {
				v53 = v64;
				break 'b3;
			} else {
				v53 = v94;
				break 'b3;
			}
		}
	}
	return v53;
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i85171e9fe4fc5d55(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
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
		v14 = (fp as u64).wrapping_add(14336);
		i78eecf5362c5ce7c(cx, fp.wrapping_add(62464), v2, a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(82432);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v23 = (fp as u64).wrapping_add(21248);
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = i658f86c8e68d155d(cx, fp.wrapping_add(62464), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(62464), v2, v26, v22);
		v29 = (fp as u64).wrapping_add(65536);
		core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		core::ptr::copy((v27 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		v32 = (((v24 as u64)) as *const u32).read_unaligned();
		v33 = i658f86c8e68d155d(cx, fp.wrapping_add(62464), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(62464);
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
				v46 = (fp as u64).wrapping_add(25600);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(62464), v2, v13);
				v48 = (fp as u64).wrapping_add(78336);
				core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 216);
				v50 = (((v46 as u64)) as *const u32).read_unaligned();
				v51 = (fp as u64).wrapping_add(32512);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(62464), v2, v13);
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
				v69 = (fp as u64).wrapping_add(39424);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(62464), v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v72 = (((v69 as u64)) as *const u32).read_unaligned();
				v73 = (fp as u64).wrapping_add(46336);
				i13ad9bc55bbe4cce(cx, fp.wrapping_add(62464), v2, v13, v33);
				v75 = (fp as u64).wrapping_add(99840);
				core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 480);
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
			v86 = iec0140816193778f(cx, fp.wrapping_add(62464), v2, v20);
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

/// `kill_less`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i856302135ea75b30(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v0 = k;
		v55 = fla((fp as u64).wrapping_add(0), 4);
		v56 = (fp as u64).wrapping_add(0);
		v57 = a0.wrapping_sub(v56);
		v58 = add64(v55, splat64(v57 as u64));
		v7 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		v8 = add64(v58, splat64(256u64 as u64));
		v9 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v10 = mul_r(splat(4u32 as u32), a1);
		v14 = lda_u32_o(add64(v7, cat_w(add_r(v9, v10), R([vdupq_n_u32(0); 2]))), v0);
		v15 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		v16 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v17 = mul_r(splat(4u32 as u32), a2);
		v21 = lda_u32_o(add64(v15, cat_w(add_r(v16, v17), R([vdupq_n_u32(0); 2]))), v0);
		v23 = cne_r(v14, v21);
		v24 = and_r(v0, v23);
		v25 = clt_r(v14, v21);
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v30 = add64(v58, splat64(384u64 as u64));
			v31 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v35 = lda_u32_o(add64(v29, cat_w(add_r(v31, v10), R([vdupq_n_u32(0); 2]))), v26);
			v36 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v41 = lda_u32_o(add64(v36, cat_w(add_r(v37, v17), R([vdupq_n_u32(0); 2]))), v26);
			v43 = cne_r(v35, v41);
			v44 = and_r(v26, v43);
			v46 = bsl_r(v44, clt_r(v35, v41), v25);
			v47 = orr_r(v24, v44);
			v48 = bic_r(v26, v47);
			v50 = bsl_r(v48, clt_r(a1, a2), v46);
			v53 = v50;
			break 'b3;
		} else {
			v53 = v25;
			break 'b3;
		}
	}
	return v53;
}

/// `text_len`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8568322c0bf48e4d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v34: bool;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v7 = (fp as u64).wrapping_add(768);
		(((v7 as u64)) as *mut u32).write_unaligned(v6);
		v9 = (fp as u64).wrapping_add(1024);
		v10 = i940f0eb9746460fb(cx, fp.wrapping_add(2560), v0, a0, v7, v9);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (v10 != 4294967295u32);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v23 {
			(v13, v14) = (v10, 0u32);
			'l6: loop {
				v15 = v14.wrapping_add(v13);
				v16 = any(&v0);
				if v16 {
					'b12: {
						v27 = i940f0eb9746460fb(cx, fp.wrapping_add(2560), v0, a0, v7, v9);
						v28 = (v27 != 0u32);
						if v28 {
							v31 = (v27 != 4294967295u32);
							v34 = v31;
							break 'b12;
						} else {
							v34 = v28;
							break 'b12;
						}
					}
					if v34 {
						(v13, v14) = (v27, v15);
						continue 'l6;
					} else {
						v18 = v15;
						break 'b7;
					}
				} else {
					v18 = v15;
					break 'b7;
				}
			}
		} else {
			v18 = 0u32;
			break 'b7;
		}
	}
	return v18;
}

/// `runs_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i856d3acf541076e1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v19: u32;
	let mut v23: u32;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v23 = (if true { AtomicU32::from_ptr((v11.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v23 == a1.wrapping_add(1u32)));
}


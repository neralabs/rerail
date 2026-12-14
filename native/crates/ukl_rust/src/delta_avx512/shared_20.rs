//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `scan_gather`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42d48688c8722770(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: u32;
	let mut v105: u32;
	let mut v102: u32;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v130: u32;
	let mut v132: bool;
	let mut v134: bool;
	let mut v137: bool;
	let mut v140: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = ie031576412ab29dd(cx, fp.wrapping_add(5120), v43, a0, a1, a2, v40);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = v65;
					v67 = bic_r(v2, v66);
					v68 = bsl_r(v67, splat(0u32 as u32), splat(1u32 as u32));
					v69 = (fp as u64).wrapping_add(3584);
					v70 = (fp as u64).wrapping_add(8192);
					i2b706c2eb3b712eb(cx, fp.wrapping_add(5120), v2, v68, a6, a7, a8, v69.wrapping_sub(v70));
					v73 = and_r(v2, v66);
					v74 = fla((fp as u64).wrapping_add(3584), 8);
					v75 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v79 = and_r(v65, clt_r(add_r(splat(v39 as u32), v75), splat(a7 as u32)));
					v80 = and_r(v2, v79);
					v81 = any(&v80);
					if v81 {
						v83 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v84 = add_r(splat(v39 as u32), v83);
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v40, v84, v80); for r in 0..1 { scatter_u32((0u64.wrapping_add((a5 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v91 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v95 = and_r(v65, cge_r(add_r(splat(v39 as u32), v91), splat(a7 as u32)));
					v96 = bic_r(v2, v95);
					v98 = i8121e14c9dd2c269(cx, fp.wrapping_add(5120), v2, bsl_r(v96, splat(4294967295u32 as u32), v40), a6, a7, a8);
					if ((v98 != 4294967295u32)) {
						v105 = v98;
						break 'b22;
					} else {
						v102 = v38.wrapping_add(a7);
						if ((v102 < v34)) {
							v105 = v102;
							break 'b22;
						} else {
							v105 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v105);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v113 = (((v26 as u64)) as *const u32).read_unaligned();
					v115 = fla((fp as u64).wrapping_add(3588), 8);
					v116 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v119 = clt_r(add_r(splat(v39 as u32), v116), splat(a7 as u32));
					v120 = and_r(v2, v119);
					v121 = bic_r(v2, v119);
					v122 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v124 = bsl_r(v121, splat(a7 as u32), add_r(splat(v39 as u32), v122));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words1(v124)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v130 = (((v26 as u64)) as *const u32).read_unaligned();
				v132 = any(&v2);
				if v132 {
					'b35: {
						v134 = (v130 < a7);
						if v134 {
							v137 = (v113 < v34);
							v140 = v137;
							break 'b35;
						} else {
							v140 = v134;
							break 'b35;
						}
					}
					if v140 {
						(v38, v39) = (v113, v130);
						continue 'l12;
					} else {
						(v46, v47) = (v113, v130);
						break 'b13;
					}
				} else {
					(v46, v47) = (v113, v130);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `wv_xsame`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i430afeaa00853bc0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>, a12: u32, a13: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v59: R<1>;
	let mut v55: R<1>;
	let mut v60: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v62: R<1>;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v81: u32;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v63: R<1>;
	let mut v94: u32;
	'b4: {
		v3 = k;
		v23 = fla((fp as u64).wrapping_add(10496), 24);
		v24 = i07e1bedd5a75e8cf(cx, fp.wrapping_add(12800), v3, splat64(a1 as u64), splat64(a4 as u64), splat64(a6 as u64), a11, a12, a13, v23);
		v25 = ceq_r(v24, R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = bic_r(v3, v26);
		v28 = fla((fp as u64).wrapping_add(10512), 24);
		v29 = ld_u32(((fp as u64).wrapping_add(10512)) as *const u8, iota(0), 24);
		v31 = orr_r(v25, cne_r(v29, a10));
		v32 = v31;
		v33 = bic_r(v3, v32);
		v34 = fla((fp as u64).wrapping_add(10500), 24);
		v35 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 24);
		v38 = orr_r(v31, cne_r(v35, a9));
		v39 = and_r(v3, v38);
		v40 = bic_r(v3, v39);
		v41 = any(&v40);
		if v41 {
			v44 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v44 as u32), a11), splat(0u32 as u32))));
			v51 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v40, v48), 1);
			v52 = i8e6c54258fbdf2b2(cx, fp.wrapping_add(12800), v40, a1, v51, a12);
			(v57, v58, v59) = (v40, 0u32, splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v60 = any(&v57);
					if v60 {
						v67 = and_r(clt_r(splat(v58 as u32), a9), v59);
						v68 = and_r(v57, v67);
						v69 = any(&v68);
						if v69 {
							v72 = (fp as u64).wrapping_add(22272);
							v73 = (fp as u64).wrapping_add(59904);
							v74 = v72.wrapping_sub(v73);
							ie01c505effd3bd5d(cx, fp.wrapping_add(32256), v68, a0, a1, a2, a3, a4, a5, a6, v74);
							v76 = fla((fp as u64).wrapping_add(22272), 296);
							v77 = (l64(v76)[first(&v68) & 15] as u64);
							core::ptr::copy((v77 as u64) as *const u8, (v72 as u64) as *mut u8, 296);
							v81 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)));
							v83 = i69d69cfaa0f49fcc(cx, fp.wrapping_add(32256), v68, v72, a7, add_r(a8, splat(v81 as u32)));
							ie01c505effd3bd5d(cx, fp.wrapping_add(32256), v68, a0, a1, a2, a3, a4, a5, a6, v74);
							core::ptr::copy((v77 as u64) as *const u8, (v72 as u64) as *mut u8, 296);
							v87 = i69d69cfaa0f49fcc(cx, fp.wrapping_add(32256), v68, v72, a11, add_r(v52, splat(v81 as u32)));
							v89 = bsl_r(v68, eq64(v83, v87), v59);
							v90 = bic_r(v68, v39);
							v91 = any(&v90);
							if v91 {
								v94 = v58.wrapping_add(1u32);
								(v57, v58, v59) = (v90, v94, v89);
								continue 'l3;
							} else {
								v62 = v89;
								break 'b9;
							}
						} else {
							v62 = v59;
							break 'b9;
						}
					} else {
						v62 = v59;
						break 'b9;
					}
				}
				v63 = bsl_r(v40, v62, splat(if false { u32::MAX } else { 0 }));
				v55 = v63;
				break 'b4;
			}
		} else {
			v55 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v55;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4356ecfdc4708c04(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v38: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = iaab599d40b2e8248(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
		v19 = add_r(v17, splat(v18 as u32));
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v29 = sub_r(splat(v27 as u32), R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))) }]));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = iaab599d40b2e8248(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i435ce12c13e7e2c6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v26: R<1>;
	let mut v65: u32;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	(v14, v15, v16, v17, v18, v19, v20, v21) = (v0, splat(a1 as u32), 0u32, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), v5);
	'l1: loop {
		'b6: {
			v22 = any(&v14);
			if v22 {
				v29 = cne_r(v15, splat(4294967295u32 as u32));
				v32 = and_r(v29, splat(if ((v16 < 65u32)) { u32::MAX } else { 0 }));
				v33 = and_r(v14, v32);
				v34 = any(&v33);
				if v34 {
					v37 = fla((fp as u64).wrapping_add(9216), 80);
					v38 = (fp as u64).wrapping_add(9216);
					v39 = (fp as u64).wrapping_add(20992);
					i66d9b3ba0075fbd4(cx, fp.wrapping_add(12288), v33, a0, v15, v38.wrapping_sub(v39));
					v43 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v45 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v47 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v48 = bsl_r(v33, v43, v17);
					v49 = bsl_r(v33, v45, v18);
					v50 = bsl_r(v33, v47, v19);
					v52 = cge_r(a2, v48);
					v53 = and_r(v33, v52);
					v55 = clt_r(a2, v49);
					v56 = bic_r(v53, v55);
					v58 = bsl_r(v53, bsl_r(v56, splat(4294967295u32 as u32), v15), v20);
					v59 = orr_r(v21, v53);
					v60 = bic_r(v33, v59);
					v61 = bsl_r(v60, v50, v15);
					v62 = any(&v60);
					if v62 {
						v65 = v16.wrapping_add(1u32);
						(v14, v15, v16, v17, v18, v19, v20, v21) = (v60, v61, v65, v48, v49, v50, v58, v59);
						continue 'l1;
					} else {
						(v24, v25) = (v59, v58);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v0, v24);
		return bsl_r(v26, splat(4294967295u32 as u32), v25);
	}
}

/// `wv_gfind`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43634d3d31fc1b5f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32, a13: u32) -> u32 {
	let mut v1: R<1>;
	let mut v18: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: u32;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v32: u32;
	let mut v35: u32;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	'b4: {
		v1 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v22 = (((a7.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v23 = v22.wrapping_sub(1u32);
		v24 = ie07213c70bddf92b(cx, fp.wrapping_add(12288), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, a11);
		v25 = (v24 & v23);
		if ((0u32 <= v23)) {
			(v28, v29, v30, v31) = (v25, v18, 0u32, v20);
			'l3: loop {
				'b7: {
					v32 = i3c529e71e1a5b58d(cx, fp.wrapping_add(12288), v1, a7, v28, 0u32);
					v35 = (((a7.wrapping_add(((v32 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 == 0u32)) {
						v45 = orr_r(v29, v1);
						(v50, v51, v52) = (v45, v28, 4294967295u32);
						break 'b7;
					} else {
						v48 = i1d96107606ff19fe(cx, fp.wrapping_add(12288), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, a11, v35.wrapping_sub(1u32), a12, a13);
						if v48 {
							v56 = orr_r(v29, v1);
							(v50, v51, v52) = (v56, v28, v28);
							break 'b7;
						} else {
							v59 = (v28.wrapping_add(1u32) & v23);
							(v50, v51, v52) = (v29, v59, v31);
							break 'b7;
						}
					}
				}
				v53 = bic_r(v1, v50);
				v54 = any(&v53);
				if v54 {
					v61 = v30.wrapping_add(1u32);
					if v54 {
						if ((v61 <= v23)) {
							(v28, v29, v30, v31) = (v51, v50, v61, v52);
							continue 'l3;
						} else {
							(v38, v39) = (v50, v52);
							break 'b4;
						}
					} else {
						(v38, v39) = (v50, v52);
						break 'b4;
					}
				} else {
					(v38, v39) = (v50, v52);
					break 'b4;
				}
			}
		} else {
			(v38, v39) = (v18, v20);
			break 'b4;
		}
	}
	v40 = bic_r(v1, v38);
	return (if any(&v40) { 4294967295u32 } else { v39 });
}

/// `drop_parts_drop_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4369cd3d915328d2(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v48: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v126: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v123: R<1>;
	let mut v145: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v147: R<1>;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v148: u32;
	let mut v167: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v177: u32;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v195: R<1>;
	let mut v198: R<2>;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: u64;
	let mut v224: i64;
	let mut v225: i32;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: u32;
	v7 = k;
	v48 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(208384);
	i9698089b3dd3cd53(cx, fp.wrapping_add(191488), v7, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(8704), 176);
	v61 = (l64(v60)[first(&v7) & 15] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = iaa5f307f01ec3341(cx, fp.wrapping_add(191488), v7, a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = id1ba8af78dbc54b1(cx, fp.wrapping_add(191488), v7, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words1(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 15] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			v126 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v74 as u64) as *const u8, (v126 as u64) as *mut u8, 16);
			v129 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v130 = i69bb0c54529c180e(cx, fp.wrapping_add(191488), v7, v56, v129);
			v132 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v133 = i69bb0c54529c180e(cx, fp.wrapping_add(191488), v7, v56, v132);
			v134 = (((v126 as u64)) as *const u64).read_unaligned();
			v135 = (v134 as u32);
			v136 = fla((fp as u64).wrapping_add(22016), 5200);
			v137 = ia5e9bb07ac7d7000(cx, fp.wrapping_add(191488), v7, splat64(v56 as u64), v135, v136);
			v139 = (((v130.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v140 = (v139 as u32);
			(v142, v143, v144) = (v7, a30, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v145 = any(&v142);
					if v145 {
						v151 = clt_r(v143, splat(v140 as u32));
						v152 = and_r(v142, v151);
						v153 = any(&v152);
						if v153 {
							v157 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v143));
							v160 = ld_u64((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v152, v157), 1);
							v161 = (words1(v137)[first(&v152) & 15] as u32);
							v162 = i3a9225cf17f77b21(cx, fp.wrapping_add(191488), v152, v136, v161, v160, 0u64, splat(0u32 as u32), (0i64 as i32));
							v164 = bsl_r(v152, add_r(v144, v162), v144);
							if v153 {
								v167 = add_r(v143, splat(a31 as u32));
								(v142, v143, v144) = (v152, v167, v164);
								continue 'l14;
							} else {
								v147 = v164;
								break 'b19;
							}
						} else {
							v147 = v144;
							break 'b19;
						}
					} else {
						v147 = v144;
						break 'b19;
					}
				}
				'b24: {
					v148 = i5c351b337da47a6e(cx, fp.wrapping_add(191488), v7, v147, a30, a31, a27);
					if v87 {
						v170 = a28.wrapping_add(0u64);
						v171 = i79f59714e2938714(cx, fp.wrapping_add(191488), v86, v133, v148);
						(((v170 as u64)) as *mut u32).write_unaligned(v171);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v177 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v177 == 4294967295u32)) {
					return ;
				} else {
					if ((0u32 < v140)) {
						(v183, v184) = (0u32, splat(0u32 as u32));
						'l29: loop {
							'b32: {
								v185 = add_r(splat(v183 as u32), a30);
								v187 = clt_r(v185, splat(v140 as u32));
								v188 = and_r(v7, v187);
								v189 = bic_r(v7, v187);
								v190 = any(&v188);
								if v190 {
									v195 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v185));
									v198 = ld_u64((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v188, v195), 1);
									v199 = (words1(v137)[first(&v188) & 15] as u32);
									v200 = i3a9225cf17f77b21(cx, fp.wrapping_add(191488), v188, v136, v199, v198, 0u64, splat(0u32 as u32), (0i64 as i32));
									v203 = v200;
									break 'b32;
								} else {
									v203 = splat(v48 as u32);
									break 'b32;
								}
							}
							'b35: {
								v204 = bsl_r(v189, splat(0u32 as u32), v203);
								v205 = (fp as u64).wrapping_add(190464);
								v206 = (fp as u64).wrapping_add(194560);
								i2b706c2eb3b712eb(cx, fp.wrapping_add(191488), v7, v204, a30, a31, a27, v205.wrapping_sub(v206));
								v210 = cne_r(v204, splat(0u32 as u32));
								v211 = and_r(v7, v210);
								v212 = any(&v211);
								if v212 {
									v215 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v185));
									v218 = ld_u64((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v211, v215), 1);
									v219 = add_r(splat(v177 as u32), v184);
									v220 = fla((fp as u64).wrapping_add(190464), 8);
									v221 = ld_u32(((fp as u64).wrapping_add(190464)) as *const u8, iota(0), 8);
									v222 = add_r(v219, v221);
									v223 = (fp as u64).wrapping_add(21000);
									v224 = (((v223 as u64)) as *const i64).read_unaligned();
									v225 = (v224 as i32);
									v226 = (words1(v137)[first(&v211) & 15] as u32);
									v227 = i3a9225cf17f77b21(cx, fp.wrapping_add(191488), v211, v136, v226, v218, v133, v222, v225);
									break 'b35;
								} else {
									break 'b35;
								}
							}
							v230 = fla((fp as u64).wrapping_add(190468), 8);
							v231 = ld_u32(((fp as u64).wrapping_add(190468)) as *const u8, iota(0), 8);
							v232 = add_r(v184, v231);
							v233 = any(&v7);
							if v233 {
								v235 = v183.wrapping_add(a31);
								if v233 {
									if ((v235 < v140)) {
										(v183, v184) = (v235, v232);
										continue 'l29;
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
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43765ef4dd09bd00(cx: Cx) {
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
	i20277f37d4607639(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_reads_from`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4393426f9048ed9b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v33: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v51: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v53: u32;
	'b4: {
		v0 = k;
		v15 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v23 = a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18))));
					v27 = (((a0.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(((v23 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 == 2u32)) {
						if ((((v27 & 255u32)) == a2)) {
							'b14: {
								if ((a3 != 0u32)) {
									v51 = v18;
									break 'b14;
								} else {
									v49 = (v27.wrapping_shr(16u32 as u32) & 255u32);
									v51 = v49;
									break 'b14;
								}
							}
							v53 = (v19 | 1u32.wrapping_shl(v51 as u32));
							v44 = v53;
							break 'b9;
						} else {
							v44 = v19;
							break 'b9;
						}
					} else {
						v44 = v19;
						break 'b9;
					}
				}
				v45 = any(&v0);
				if v45 {
					v55 = v18.wrapping_add(1u32);
					if v45 {
						if ((v55 < v15)) {
							(v18, v19) = (v55, v44);
							continue 'l3;
						} else {
							v33 = v44;
							break 'b4;
						}
					} else {
						v33 = v44;
						break 'b4;
					}
				} else {
					v33 = v44;
					break 'b4;
				}
			}
		} else {
			v33 = 0u32;
			break 'b4;
		}
	}
	return v33;
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43c47242fa340221(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v20: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v46: bool;
	let mut v44: bool;
	let mut v53: u32;
	let mut v50: u32;
	let mut v56: bool;
	let mut v58: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v94: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v112: R<1>;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v108: u32;
	let mut v109: u32;
	let mut v86: u32;
	let mut v116: bool;
	let mut v124: u64;
	let mut v125: u32;
	let mut v90: u32;
	let mut v129: u32;
	let mut v134: u32;
	let mut v148: u32;
	let mut v153: u32;
	let mut v154: bool;
	let mut v161: bool;
	let mut v159: bool;
	let mut v214: u32;
	let mut v167: bool;
	let mut v165: bool;
	let mut v173: bool;
	let mut v171: bool;
	let mut v179: bool;
	let mut v177: bool;
	let mut v188: u32;
	let mut v202: u32;
	let mut v200: u32;
	let mut v205: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v29 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v37 = i09f775682f7a3f4e(cx, fp.wrapping_add(3584), v2, a0, v36, a4);
		v39 = a0.wrapping_add(((v37 as u64)));
		v40 = (((v39 as u64)) as *const u32).read_unaligned();
		v41 = (v40 == 6u32);
		if v41 {
			v46 = v41;
			break 'b3;
		} else {
			v44 = (v40 == 8u32);
			v46 = v44;
			break 'b3;
		}
	}
	'b6: {
		if ((!v46)) {
			v53 = 4294967295u32;
			break 'b6;
		} else {
			v50 = (((v39 as u64)) as *const u32).read_unaligned();
			if ((v50 == 8u32)) {
				v53 = 4294967294u32;
				break 'b6;
			} else {
				'b13: {
					v56 = i0c0c589ca0cfeff2(cx, fp.wrapping_add(3584), v2, a0, v37);
					if v56 {
						v58 = i9c7fb968a033af85(cx, fp.wrapping_add(3584), v2, a0, v36);
						if ((v58 != 0u32)) {
							v65 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v68 = ied2c04a3064960ed(cx, fp.wrapping_add(3584), v2, a1, v65.wrapping_sub(1u32).wrapping_add(0u32));
							if ((v68 == 4294967295u32)) {
								v53 = 4294967293u32;
								break 'b6;
							} else {
								v81 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v68).wrapping_add(4u32))) as u64)));
								v82 = (((v81 as u64)) as *const u32).read_unaligned();
								if ((v82 == 4294967295u32)) {
									v53 = 4294967293u32;
									break 'b6;
								} else {
									v86 = (((v81 as u64)) as *const u32).read_unaligned();
									if ((v86.checked_div(8u32).unwrap_or(0) == a5)) {
										v90 = v86.checked_rem(8u32).unwrap_or(0);
										v53 = v90;
										break 'b6;
									} else {
										v53 = 4294967295u32;
										break 'b6;
									}
								}
							}
						} else {
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b20: {
					v72 = i9c7fb968a033af85(cx, fp.wrapping_add(3584), v2, a0, v36);
					if ((v72 == 0u32)) {
						v94 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
						v99 = (((a0.wrapping_add(((v94.wrapping_add(4u32.wrapping_mul(v36)) as u64))) as u64)) as *const u32).read_unaligned();
						v103 = (((a0.wrapping_add(((v99.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v112, v113, v114, v115) = (v2, v103, v20, 4294967295u32);
						break 'b20;
					} else {
						v108 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v109 = ied2c04a3064960ed(cx, fp.wrapping_add(3584), v2, a1, v108);
						if ((v109 == 4294967295u32)) {
							(v112, v113, v114, v115) = (v10, v20, 4294967293u32, v109);
							break 'b20;
						} else {
							v124 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v109).wrapping_add(4u32))) as u64)));
							v125 = (((v124 as u64)) as *const u32).read_unaligned();
							if ((v125 == 4294967295u32)) {
								(v112, v113, v114, v115) = (v10, v20, 4294967293u32, v109);
								break 'b20;
							} else {
								v129 = (((v124 as u64)) as *const u32).read_unaligned();
								(v112, v113, v114, v115) = (v2, v129, v20, v109);
								break 'b20;
							}
						}
					}
				}
				v116 = any(&v112);
				if v116 {
					'b31: {
						if ((v113 == 4294967295u32)) {
							break 'b31;
						} else {
							if ((v113.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b31;
							} else {
								if v116 {
									'b40: {
										if ((v115 != 4294967295u32)) {
											v148 = (((a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v148 & 16777216u32)) != 0u32)) {
												'b45: {
													v153 = i9c7fb968a033af85(cx, fp.wrapping_add(5120), v112, a0, v36);
													v154 = (v153 == 0u32);
													if v154 {
														v161 = v154;
														break 'b45;
													} else {
														v159 = if any(&v112) { ((v153 == 5u32)) } else { v154 };
														v161 = v159;
														break 'b45;
													}
												}
												'b48: {
													if v161 {
														v167 = v161;
														break 'b48;
													} else {
														v165 = if any(&v112) { ((v153 == 6u32)) } else { v161 };
														v167 = v165;
														break 'b48;
													}
												}
												'b51: {
													if v167 {
														v173 = v167;
														break 'b51;
													} else {
														v171 = if any(&v112) { ((v153 == 10u32)) } else { v167 };
														v173 = v171;
														break 'b51;
													}
												}
												'b54: {
													if v173 {
														v179 = v173;
														break 'b54;
													} else {
														v177 = if any(&v112) { ((v153 == 11u32)) } else { v173 };
														v179 = v177;
														break 'b54;
													}
												}
												if ((!v179)) {
													'b59: {
														v188 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v115).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v188 == 4294967295u32)) {
															v202 = 4294967295u32;
															break 'b59;
														} else {
															v200 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v188).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v202 = v200;
															break 'b59;
														}
													}
													'b62: {
														if ((v202 == 4294967295u32)) {
															break 'b62;
														} else {
															if ((v202.checked_div(8u32).unwrap_or(0) != a5)) {
																break 'b62;
															} else {
																break 'b40;
															}
														}
													}
													v205 = if any(&v112) { 4294967292u32 } else { v114 };
													v53 = v205;
													break 'b6;
												} else {
													break 'b40;
												}
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									}
									if v116 {
										v214 = if any(&v112) { v113.checked_rem(8u32).unwrap_or(0) } else { v114 };
										v53 = v214;
										break 'b6;
									} else {
										v53 = v114;
										break 'b6;
									}
								} else {
									v53 = v114;
									break 'b6;
								}
							}
						}
					}
					v134 = if any(&v112) { 4294967295u32 } else { v114 };
					v53 = v134;
					break 'b6;
				} else {
					v53 = v114;
					break 'b6;
				}
			}
		}
	}
	return v53;
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43c4b341585a7cca(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: u64;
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
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v109: u64;
	let mut v113: R<1>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u64;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v166: u64;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v187: R<2>;
	let mut v188: u64;
	let mut v189: u64;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(82432);
	i9698089b3dd3cd53(cx, fp.wrapping_add(65536), v6, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7936), 176);
	v59 = (l64(v58)[first(&v6) & 15] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = iaa5f307f01ec3341(cx, fp.wrapping_add(65536), v6, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = id1ba8af78dbc54b1(cx, fp.wrapping_add(65536), v6, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v52) as u64)));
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
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(16u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v6, v102);
			v104 = bic_r(v6, v103);
			v105 = any(&v104);
			if v105 {
				'b12: {
					v107 = fla((fp as u64).wrapping_add(19968), 216);
					v108 = (fp as u64).wrapping_add(19968);
					v109 = (fp as u64).wrapping_add(85504);
					i8c83ba5cc216652d(cx, fp.wrapping_add(65536), v104, v54, v69, v72, true, v108.wrapping_sub(v109));
					v113 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v114 = v69.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = i69bb0c54529c180e(cx, fp.wrapping_add(65536), v104, v54, v115);
					v117 = fla((fp as u64).wrapping_add(33792), 64);
					v118 = (fp as u64).wrapping_add(33792);
					v119 = (fp as u64).wrapping_add(68608);
					i9544cc2ab58bbe17(cx, fp.wrapping_add(65536), v104, v116, v113, v118.wrapping_sub(v119));
					v123 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = (((v114 as u64)) as *const u32).read_unaligned();
					v125 = i69bb0c54529c180e(cx, fp.wrapping_add(65536), v104, v54, v124);
					v127 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v128 = i69bb0c54529c180e(cx, fp.wrapping_add(65536), v104, v54, v127);
					v129 = fla((fp as u64).wrapping_add(65536), 64);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v104, 64);
					v131 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
					v133 = lda_u32_o(add64(v131, splat64(4u64 as u64)), v104);
					v134 = fla((fp as u64).wrapping_add(38144), 104);
					v135 = (fp as u64).wrapping_add(38144);
					v136 = (fp as u64).wrapping_add(79360);
					i1ddf26122bc9f811(cx, fp.wrapping_add(65536), v104, splat64(v128 as u64), v107, v133, v135.wrapping_sub(v136));
					v140 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v142 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v143 = fla((fp as u64).wrapping_add(65536), 216);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(19968), &v104, 216);
					v145 = fla((fp as u64).wrapping_add(65720), 216);
					v146 = ld_u64(((fp as u64).wrapping_add(65720)) as *const u8, iota(0), 216);
					v148 = lda_u32_o(add64(v146, splat64(0u64 as u64)), v104);
					v151 = clt_r(v95, add_r(v148, splat(8u32 as u32)));
					v152 = and_r(v104, v151);
					v153 = any(&v152);
					if v153 {
						v156 = fla((fp as u64).wrapping_add(44800), 288);
						v157 = (fp as u64).wrapping_add(44800);
						v158 = (fp as u64).wrapping_add(90624);
						i07f09083e6f26ebf(cx, fp.wrapping_add(65536), v152, v107, splat64(v125 as u64), v157.wrapping_sub(v158));
						ic30d8fb8d47d2694(cx, fp.wrapping_add(65536), v152, splat64(v125 as u64), v134, v156, v95);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v164 = fla((fp as u64).wrapping_add(54016), 20);
				v165 = (fp as u64).wrapping_add(54016);
				v166 = (fp as u64).wrapping_add(75264);
				i295a5688b184c3af(cx, fp.wrapping_add(65536), v104, v107, v165.wrapping_sub(v166));
				v169 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 20);
				v170 = fla((fp as u64).wrapping_add(54784), 20);
				v171 = (fp as u64).wrapping_add(54784);
				i295a5688b184c3af(cx, fp.wrapping_add(65536), v104, v107, v171.wrapping_sub(v166));
				v175 = ld_u32(((fp as u64).wrapping_add(54784).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v176 = add_r(v169, v175);
				cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v104, 64);
				v178 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
				v180 = lda_u32_o(add64(v178, splat64(4u64 as u64)), v104);
				v183 = clt_r(v95, mul_r(v176, v180));
				v184 = and_r(v104, v183);
				v185 = any(&v184);
				if v185 {
					v187 = fla((fp as u64).wrapping_add(55552), 288);
					v188 = (fp as u64).wrapping_add(55552);
					v189 = (fp as u64).wrapping_add(90624);
					i04d4f0e12fefb54e(cx, fp.wrapping_add(65536), v184, v107, splat64(v125 as u64), v188.wrapping_sub(v189));
					v193 = lda_u32_o(add64(v123, splat64(36u64 as u64)), v184);
					v195 = cne_r(v193, splat(0u32 as u32));
					v196 = bic_r(v184, v195);
					ia4c570d82fbb60ec(cx, fp.wrapping_add(65536), v184, splat64(v125 as u64), v134, v187, bsl_r(v196, v140, v142), v95);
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

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43d74506232d8745(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as u64);
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v59: R<1>;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v128: u32;
	let mut v111: u64;
	let mut v116: u32;
	let mut v120: u32;
	v7 = k;
	v20 = (((a0 as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v28 = cne_r(a3, splat(0u32 as u32));
	v29 = and_r(v7, v28);
	v30 = bic_r(v7, v29);
	v31 = any(&v30);
	if v31 {
		if v31 {
			if ((0u32 < v20)) {
				v35 = 0u32;
				'l7: loop {
					'b10: {
						v42 = a1.wrapping_add((((v35.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v43 = v42.wrapping_add(360u64);
						v44 = (((v43 as u64)) as *const u32).read_unaligned();
						v45 = (v44 != 0u32);
						if v45 {
							v59 = splat(if v45 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v55 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v57 = bsl_r(v30, splat(if ((v55 != 0u32)) { u32::MAX } else { 0 }), splat(if v45 { u32::MAX } else { 0 }));
							v59 = v57;
							break 'b10;
						}
					}
					'b15: {
						v60 = v59;
						v61 = and_r(v30, v60);
						v62 = a2.wrapping_add(0u64);
						v63 = (((base_on(&v61, (v62 as u64)) as u64)) as *const u32).read_unaligned();
						v66 = and_r(v59, splat(if ((v63 == 0u32)) { u32::MAX } else { 0 }));
						v67 = and_r(v30, v66);
						v68 = any(&v67);
						if v68 {
							'b16: {
								v70 = a2.wrapping_add(4u64);
								v71 = v22.wrapping_shl(2u32 as u32);
								v72 = (((v43 as u64)) as *const u32).read_unaligned();
								if ((v72 != 0u32)) {
									v79 = 1u32;
									break 'b16;
								} else {
									v79 = 0u32;
									break 'b16;
								}
							}
							'b24: {
								v80 = (v71 | v79);
								v82 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v82 != 0u32)) {
									v87 = 2u32;
									break 'b24;
								} else {
									v87 = 0u32;
									break 'b24;
								}
							}
							(((v70 as u64)) as *mut u32).write_unaligned(((v80 | v87)));
							(((v62 as u64)) as *mut u32).write_unaligned(1u32);
							break 'b15;
						} else {
							break 'b15;
						}
					}
					'b23: {
						if v31 {
							if ((0u32 < v24)) {
								v92 = 0u32;
								'l25: loop {
									'b32: {
										v99 = (((a2.wrapping_add((((v26.wrapping_add(v35.wrapping_mul(v24)).wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v99 != 4294967295u32)) {
											v111 = a2.wrapping_add((((72u32.wrapping_add(v99) as u64)).wrapping_mul(4u64)));
											v116 = (((v42.wrapping_add((((60u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v111 as u64)) as *mut u32).write_unaligned(v116);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v31 {
										v120 = v92.wrapping_add(1u32);
										if v31 {
											if ((v120 < v24)) {
												v92 = v120;
												continue 'l25;
											} else {
												break 'b23;
											}
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					if v31 {
						v128 = v35.wrapping_add(1u32);
						if v31 {
							if ((v128 < v20)) {
								v35 = v128;
								continue 'l7;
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
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `item_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43f8d801c91d8487(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v19: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v20: R<2>;
	let mut v34: u32;
	v2 = k;
	v10 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
	v12 = lda_u32_o(add64(v10, splat64(0u64 as u64)), v2);
	(v14, v15, v16) = (v2, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v23 = clt_r(splat(v15 as u32), v12);
				v24 = and_r(v14, v23);
				v25 = any(&v24);
				if v25 {
					v28 = i6514df60bbd44411(cx, fp.wrapping_add(8704), v24, a0, a1, splat(v15 as u32));
					v30 = iba3b2a210bf2c6f2(cx, fp.wrapping_add(8704), v24, 0u64, 0u32, v16, v28);
					v31 = bsl_w(v24, v30, v16);
					if v25 {
						v34 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v24, v34, v31);
						continue 'l1;
					} else {
						v19 = v31;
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
		v20 = i0440b4cae300dcbd(cx, fp.wrapping_add(8704), v2, 0u64, 0u32, v19, 24301u64);
		return v20;
	}
}

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43ff3973d943a236(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v14: R<1>;
	let mut v48: R<1>;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: u64;
	let mut v104: u32;
	let mut v105: bool;
	let mut v119: R<1>;
	let mut v116: u32;
	let mut v117: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u32;
	let mut v133: R<1>;
	let mut v158: bool;
	let mut v164: bool;
	let mut v160: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v176: u32;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: u32;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: u64;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v240: u64;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v245: u64;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v249: u64;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: i64;
	let mut v256: R<1>;
	let mut v211: bool;
	let mut v197: u32;
	let mut v261: R<1>;
	let mut v262: u32;
	let mut v199: u32;
	let mut v263: R<2>;
	let mut v265: u64;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v271: R<1>;
	let mut v283: u32;
	let mut v275: u32;
	let mut v284: bool;
	let mut v290: bool;
	let mut v293: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v296: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v374: R<1>;
	let mut v383: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v308: u32;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v365: u32;
	let mut v375: R<2>;
	let mut v377: u64;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v384: R<1>;
	let mut v385: u64;
	let mut v437: bool;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: u64;
	let mut v323: u64;
	let mut v402: u32;
	let mut v396: u32;
	let mut v397: u64;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v400: u32;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v330: u32;
	let mut v334: R<1>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v339: u64;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v408: u64;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v416: u32;
	let mut v418: R<1>;
	let mut v419: u32;
	let mut v421: u32;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v347: R<2>;
	let mut v349: u64;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v427: u32;
	let mut v447: R<1>;
	let mut v448: u32;
	let mut v357: u32;
	let mut v451: u32;
	let mut v455: R<1>;
	let mut v457: R<2>;
	let mut v460: u64;
	let mut v461: u32;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v474: R<1>;
	let mut v470: u32;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v487: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v479: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(55296);
	i9698089b3dd3cd53(cx, fp.wrapping_add(38400), v14, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(8704), 176);
	v71 = (l64(v70)[first(&v14) & 15] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = iaa5f307f01ec3341(cx, fp.wrapping_add(38400), v14, a29);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = id1ba8af78dbc54b1(cx, fp.wrapping_add(38400), v14, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v93 = a29.wrapping_sub(v77);
			v95 = ceq_r(a30, splat(0u32 as u32));
			v96 = and_r(v14, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v99 = a27.wrapping_add(0u64);
					v104 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v105 = (v93 >= v104);
					if v105 {
						v119 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v116 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v117 = (v116 != 0u32);
							if v117 {
								v132 = splat(if v117 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v128 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v130 = bsl_r(v96, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
								v132 = v130;
								break 'b13;
							}
						}
						v133 = bsl_r(v96, v132, splat(if v105 { u32::MAX } else { 0 }));
						v119 = v133;
						break 'b8;
					}
				}
				v120 = v119;
				v121 = bic_r(v96, v120);
				v123 = (words1(bsl_r(v121, splat(0u32 as u32), splat(1u32 as u32)))[first(&v96) & 15] as u32);
				(((v99 as u64)) as *mut u32).write_unaligned(v123);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v110 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v111 = (v110 != 0u32);
		if v111 {
			return ;
		} else {
			v137 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = i69bb0c54529c180e(cx, fp.wrapping_add(38400), v14, v66, v137);
			v139 = (fp as u64).wrapping_add(38400);
			core::ptr::copy((v66 as u64) as *const u8, (v139 as u64) as *mut u8, 176);
			v141 = (((v84 as u64)) as *const u64).read_unaligned();
			v143 = i69bb0c54529c180e(cx, fp.wrapping_add(45056), v14, v139, ((v141 as u32)));
			v145 = (((v81.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v146 = i69bb0c54529c180e(cx, fp.wrapping_add(38400), v14, v66, v145);
			v148 = (((v143.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v149 = (v148 as u32);
			v154 = (((v138.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v149)) as u64))) as u64)) as *const u32).read_unaligned();
			(v156, v157) = (0u32, 4294967295u32);
			'l14: loop {
				'b19: {
					v158 = any(&v14);
					if v158 {
						v164 = ((v156 < v154));
						if v164 {
							'b24: {
								v167 = add_r(splat(v156 as u32), a30);
								v168 = clt_r(v167, splat(v154 as u32));
								v169 = v168;
								v170 = and_r(v14, v169);
								v171 = any(&v170);
								if v171 {
									v176 = 428u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
									v180 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v167), splat(0u32 as u32))));
									v183 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v170, v180), 1);
									v185 = bsl_r(v170, ceq_r(v183, splat(4294967295u32 as u32)), v168);
									v188 = v185;
									break 'b24;
								} else {
									v188 = v168;
									break 'b24;
								}
							}
							'b32: {
								v189 = v188;
								v190 = bic_r(v14, v189);
								v192 = i8121e14c9dd2c269(cx, fp.wrapping_add(38400), v14, bsl_r(v190, splat(4294967295u32 as u32), v167), a30, a31, a27);
								if ((v192 < v157)) {
									v197 = v192;
									break 'b32;
								} else {
									v197 = v157;
									break 'b32;
								}
							}
							if v158 {
								v199 = v156.wrapping_add(a31);
								(v156, v157) = (v199, v197);
								continue 'l14;
							} else {
								v160 = v197;
								break 'b19;
							}
						} else {
							v160 = v157;
							break 'b19;
						}
					} else {
						v160 = v157;
						break 'b19;
					}
				}
				'b27: {
					if ((v160 != 4294967295u32)) {
						v203 = cne_r(a30, splat(0u32 as u32));
						v204 = and_r(v14, v203);
						v205 = bic_r(v14, v204);
						v206 = any(&v205);
						if v206 {
							v213 = fla((fp as u64).wrapping_add(32256), 4);
							{ let p = ((fp as u64).wrapping_add(32256)) as *mut u32; let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v205.0[r], v.0[r], o)); } }
							v215 = fla((fp as u64).wrapping_add(22528), 296);
							v216 = fla((fp as u64).wrapping_add(32000), 4);
							v217 = (l64(v215)[first(&v205) & 15] as u64);
							v218 = (l64(v216)[first(&v205) & 15] as u64);
							v219 = ie972675f73d79159(cx, fp.wrapping_add(38400), v205, v66, v81, v84, v160, v217, v218);
							v220 = fla((fp as u64).wrapping_add(32768), 152);
							zrob((fp as u64).wrapping_add(32768), &v205, 152);
							zro(at((fp as u64).wrapping_add(32768), iota(0), 152), &v205, 36);
							stj_u32(v205, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(j as u64 * 152)) as *mut u8);
							v224 = fla((fp as u64).wrapping_add(32804), 152);
							zro(at((fp as u64).wrapping_add(32804), iota(0), 152), &v205, 36);
							stj_u32(v205, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32804)).wrapping_add(j as u64 * 152)) as *mut u8);
							v227 = fla((fp as u64).wrapping_add(32840), 152);
							zro(at((fp as u64).wrapping_add(32840), iota(0), 152), &v205, 72);
							stj_u64(v205, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(32840)).wrapping_add(j as u64 * 152)) as *mut u8);
							v230 = fla((fp as u64).wrapping_add(32912), 152);
							stj_u8(v205, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(32912)).wrapping_add(j as u64 * 152)) as *mut u8);
							v232 = fla((fp as u64).wrapping_add(32916), 152);
							stj_u32(v205, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(32916)).wrapping_add(j as u64 * 152)) as *mut u8);
							v234 = v138.wrapping_add(328u64);
							v235 = (l64(v220)[first(&v205) & 15] as u64);
							v236 = (l64(v213)[first(&v205) & 15] as u64);
							v237 = ie0c238b745f7c76d(cx, fp.wrapping_add(38400), v205, v217, v235, v219, v236);
							v238 = (words1(v237)[first(&v205) & 15] as u32);
							(((v234 as u64)) as *mut u32).write_unaligned(v238);
							v240 = v138.wrapping_add(320u64);
							v241 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)) as *const u32).add(16 * r)) }]);
							v242 = (((fp as u64).wrapping_add(32256).wrapping_add(first(&v205) as u64 * 4)) as *const u32).read_unaligned();
							(((v240 as u64)) as *mut u64).write_unaligned(((v242 as u64)));
							v245 = v138.wrapping_add(332u64);
							v246 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32000)) as *const u32).add(16 * r)) }]);
							v247 = (((fp as u64).wrapping_add(32000).wrapping_add(first(&v205) as u64 * 4)) as *const u32).read_unaligned();
							(((v245 as u64)) as *mut u32).write_unaligned(v247);
							v249 = v138.wrapping_add(344u64);
							v250 = fla((fp as u64).wrapping_add(22712), 296);
							v251 = ld_u64(((fp as u64).wrapping_add(22712)) as *const u8, iota(0), 296);
							v252 = (((fp as u64).wrapping_add(22712).wrapping_add(first(&v205) as u64 * 296)) as *const i64).read_unaligned();
							(((v249 as u64)) as *mut i64).write_unaligned(v252);
							(((v92.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v256 = orr_r(v204, v205);
							(v209, v210) = (v48, v256);
							break 'b27;
						} else {
							(v209, v210) = (v205, v204);
							break 'b27;
						}
					} else {
						(v209, v210) = (v14, v48);
						break 'b27;
					}
				}
				v211 = any(&v209);
				if v211 {
					'b38: {
						if v211 {
							(v261, v262) = (v209, 0u32);
							'l37: loop {
								v263 = fla((fp as u64).wrapping_add(22528), 36);
								v265 = ((v262 as u64)).wrapping_mul(4u64);
								stj_u32(v261, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v265 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
								v268 = bic_r(v261, v210);
								v269 = any(&v268);
								if v269 {
									v275 = v262.wrapping_add(1u32);
									if v269 {
										if ((v275 < 9u32)) {
											(v261, v262) = (v268, v275);
											continue 'l37;
										} else {
											break 'b38;
										}
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
						} else {
							break 'b38;
						}
					}
					v271 = bic_r(v209, v210);
					v283 = 0u32;
					'l41: loop {
						'b50: {
							v284 = any(&v271);
							if v284 {
								v290 = ((v283 < v154));
								if v290 {
									'b56: {
										v293 = add_r(splat(v283 as u32), a30);
										if v284 {
											v296 = 0u32;
											'l55: loop {
												'b67: {
													v298 = clt_r(v293, splat(v154 as u32));
													v299 = and_r(v271, v298);
													v300 = bic_r(v271, v298);
													v301 = any(&v299);
													if v301 {
														v308 = 428u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
														v312 = add_r(splat(v308 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v293), splat(v296 as u32))));
														v315 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v299, v312), 1);
														v318 = v315;
														break 'b67;
													} else {
														v318 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v319 = bsl_r(v300, splat(0u32 as u32), v318);
													v320 = fla((fp as u64).wrapping_add(24832), 8);
													v321 = fla((fp as u64).wrapping_add(25088), 8);
													v322 = (fp as u64).wrapping_add(25088);
													v323 = (fp as u64).wrapping_add(41472);
													i2b706c2eb3b712eb(cx, fp.wrapping_add(38400), v271, v319, a30, a31, a27, v322.wrapping_sub(v323));
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(25088), &v271, 8);
													if v301 {
														v330 = 428u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
														v334 = add_r(splat(v330 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v293), splat(v296 as u32))));
														v336 = add64(splat64(v138 as u64), cat_w(v334, R([vdupq_n_u32(0); 1])));
														v337 = fla((fp as u64).wrapping_add(22528), 36);
														v339 = ((v296 as u64)).wrapping_mul(4u64);
														v341 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v339 as u64))) as *const u8, iota(0), 36);
														v342 = ld_u32(((fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words1(v334); stj_u32(v299, add_r(v341, v342), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v347 = fla((fp as u64).wrapping_add(22528), 36);
												v349 = ((v296 as u64)).wrapping_mul(4u64);
												v350 = add64(v347, splat64(v349 as u64));
												v351 = fla((fp as u64).wrapping_add(24836), 8);
												v352 = ld_u32(((fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
												v353 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v349 as u64))) as *const u8, iota(0), 36);
												stj_u32(v271, add_r(v353, v352), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v349 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
												if v284 {
													v357 = v296.wrapping_add(1u32);
													if v284 {
														if ((v357 < 9u32)) {
															v296 = v357;
															continue 'l55;
														} else {
															break 'b56;
														}
													} else {
														break 'b56;
													}
												} else {
													break 'b56;
												}
											}
										} else {
											break 'b56;
										}
									}
									if v284 {
										v365 = v283.wrapping_add(a31);
										v283 = v365;
										continue 'l41;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						'b59: {
							v286 = and_r(v271, v95);
							v287 = any(&v286);
							if v287 {
								'b65: {
									if v287 {
										(v372, v373, v374) = (v286, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v375 = fla((fp as u64).wrapping_add(22528), 36);
												v377 = ((v373 as u64)).wrapping_mul(4u64);
												v378 = add64(v375, splat64(v377 as u64));
												v379 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
												v380 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v372) as u64 * 36)) as *const u32).read_unaligned();
												if ((v380 == 0u32)) {
													v402 = 0u32;
													break 'b74;
												} else {
													v396 = (((base_on(&v372, (v81.wrapping_add((((4u32.wrapping_add(v373) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v397 = i69bb0c54529c180e(cx, fp.wrapping_add(38400), v372, v66, v396);
													v398 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
													v399 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v372) as u64 * 36)) as *const u32).read_unaligned();
													v400 = i79f59714e2938714(cx, fp.wrapping_add(38400), v372, v397, v399);
													v402 = v400;
													break 'b74;
												}
											}
											if any(&v372) { (((a28.wrapping_add(v377) as u64)) as *mut u32).write_unaligned(v402); }
											v408 = v138.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v373)) as u64)));
											v410 = splat(if ((v402 == 4294967295u32)) { u32::MAX } else { 0 });
											v411 = bic_r(v372, v410);
											v412 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
											v413 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v411) as u64 * 36)) as *const u32).read_unaligned();
											v416 = (words1(bsl_r(v411, splat(v402.wrapping_add(v413) as u32), splat(4294967295u32 as u32)))[first(&v372) & 15] as u32);
											if any(&v372) { (((v408 as u64)) as *mut u32).write_unaligned(v416); }
											v418 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
											v419 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v411) as u64 * 36)) as *const u32).read_unaligned();
											v421 = (words1(bsl_r(v411, splat(v419 as u32), splat(0u32 as u32)))[first(&v372) & 15] as u32);
											v423 = bsl_r(v372, add_r(v374, splat(v421 as u32)), v374);
											v424 = bic_r(v372, v210);
											v425 = any(&v424);
											if v425 {
												v427 = v373.wrapping_add(1u32);
												if v425 {
													if ((v427 < 9u32)) {
														(v372, v373, v374) = (v424, v427, v423);
														continue 'l64;
													} else {
														v383 = v423;
														break 'b65;
													}
												} else {
													v383 = v423;
													break 'b65;
												}
											} else {
												v383 = v423;
												break 'b65;
											}
										}
									} else {
										v383 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v384 = bic_r(v286, v210);
								v385 = v138.wrapping_add(336u64);
								if any(&v384) { (((v385 as u64)) as *mut u64).write_unaligned((l64(cat_w(v383, R([vdupq_n_u32(0); 1])))[last(&v384)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v435, v436) = (v271, a30);
						'l66: loop {
							v437 = any(&v435);
							if v437 {
								v440 = clt_r(v436, splat(v154 as u32));
								v441 = and_r(v435, v440);
								v442 = any(&v441);
								if v442 {
									'b87: {
										if v442 {
											(v447, v448) = (v441, 0u32);
											'l86: loop {
												'b98: {
													v451 = 428u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
													v455 = add_r(splat(v451 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v436), splat(v448 as u32))));
													v457 = add64(splat64(v138 as u64), cat_w(v455, R([vdupq_n_u32(0); 1])));
													v460 = a28.wrapping_add((((v448 as u64)).wrapping_mul(4u64)));
													v461 = (((base_on(&v447, (v460 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v461 == 4294967295u32)) {
														v474 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v470 = (((base_on(&v447, (v460 as u64)) as u64)) as *const u32).read_unaligned();
														v471 = ld_u32(base_on(&v447, 0u64.wrapping_add((v138 as u64))), ix_on(v447, v455), 1);
														v472 = add_r(splat(v470 as u32), v471);
														v474 = v472;
														break 'b98;
													}
												}
												{ let i = words1(v455); stj_u32(v447, v474, |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v476 = bic_r(v447, v210);
												v477 = any(&v476);
												if v477 {
													v479 = v448.wrapping_add(1u32);
													if v477 {
														if ((v479 < 9u32)) {
															(v447, v448) = (v476, v479);
															continue 'l86;
														} else {
															break 'b87;
														}
													} else {
														break 'b87;
													}
												} else {
													break 'b87;
												}
											}
										} else {
											break 'b87;
										}
									}
									v464 = bic_r(v441, v210);
									v465 = any(&v464);
									if v465 {
										v487 = add_r(v436, splat(a31 as u32));
										(v435, v436) = (v464, v487);
										continue 'l66;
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
				} else {
					return ;
				}
			}
		}
	}
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44134e0142b4f957(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: i64, a2: i64) -> i64 {
	let mut v2: R<1>;
	let mut v16: i64;
	let mut v18: i64;
	let mut v22: i64;
	let mut v26: u64;
	let mut v29: i64;
	let mut v34: u64;
	let mut v38: i64;
	let mut v40: i64;
	let mut v42: i64;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = a1.wrapping_shr((18i64 as i64) as u32);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = (a1 & (262143i64 as i64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = (a1 as u64);
						v29 = (v26.wrapping_sub(((a2 as u64))) as i64);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = (a1.wrapping_shr((18i64 as i64) as u32) as u64);
							v38 = (v34.wrapping_sub(((a2.wrapping_shr((18i64 as i64) as u32) as u64))) as i64);
							v16 = v38;
							break 'b3;
						} else {
							v40 = (a1 & (262143i64 as i64));
							v42 = v40.wrapping_sub(((a2 & (262143i64 as i64))));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44531c6b34dfd703(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v13: R<1>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v111: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v124: u32;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v140: u32;
	let mut v148: u32;
	let mut v143: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v161: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u64;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v189: u32;
	let mut v193: u32;
	let mut v175: u32;
	let mut v201: u32;
	let mut v196: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v214: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: u64;
	let mut v236: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v242: u32;
	let mut v246: u32;
	let mut v228: u32;
	let mut v254: u32;
	let mut v249: u32;
	let mut v256: u32;
	let mut v257: u64;
	let mut v258: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v267: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u64;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: u32;
	let mut v299: u32;
	let mut v281: u32;
	let mut v307: u32;
	let mut v302: u32;
	let mut v309: u32;
	let mut v310: u64;
	let mut v311: u32;
	let mut v314: u64;
	let mut v315: u32;
	let mut v316: u64;
	let mut v320: u32;
	let mut v323: u64;
	let mut v324: u32;
	let mut v325: u64;
	let mut v326: u32;
	let mut v327: u64;
	let mut v329: u64;
	let mut v342: u64;
	let mut v343: u32;
	let mut v344: u64;
	let mut v346: u32;
	let mut v348: u32;
	let mut v352: u32;
	let mut v334: u32;
	let mut v360: u32;
	let mut v355: u32;
	let mut v362: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v369: u64;
	let mut v373: u32;
	let mut v376: u64;
	let mut v377: u32;
	let mut v378: u64;
	let mut v379: u32;
	let mut v380: u64;
	let mut v382: u64;
	let mut v395: u64;
	let mut v396: u32;
	let mut v397: u64;
	let mut v399: u32;
	let mut v401: u32;
	let mut v405: u32;
	let mut v387: u32;
	let mut v413: u32;
	let mut v408: u32;
	let mut v415: u32;
	let mut v416: u64;
	let mut v417: u32;
	let mut v420: u64;
	let mut v421: u32;
	let mut v422: u64;
	let mut v426: u32;
	let mut v429: u64;
	let mut v430: u32;
	let mut v431: u64;
	let mut v432: u32;
	let mut v433: u64;
	let mut v435: u64;
	let mut v448: u64;
	let mut v449: u32;
	let mut v450: u64;
	let mut v452: u32;
	let mut v454: u32;
	let mut v458: u32;
	let mut v440: u32;
	let mut v466: u32;
	let mut v461: u32;
	let mut v468: u32;
	let mut v469: u64;
	let mut v470: u32;
	let mut v473: u64;
	let mut v474: u32;
	let mut v475: u64;
	let mut v479: u32;
	let mut v482: u64;
	let mut v483: u32;
	let mut v484: u64;
	let mut v485: u32;
	let mut v486: u64;
	let mut v488: u64;
	let mut v501: u64;
	let mut v502: u32;
	let mut v503: u64;
	let mut v505: u32;
	let mut v507: u32;
	let mut v511: u32;
	let mut v493: u32;
	let mut v514: u32;
	let mut v516: u32;
	let mut v517: u64;
	let mut v518: u32;
	let mut v521: u64;
	let mut v522: u32;
	let mut v523: u64;
	let mut v527: u32;
	let mut v530: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v533: u32;
	let mut v534: u64;
	let mut v536: u64;
	let mut v541: u32;
	v13 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3 as u64)) as *const u32).read_unaligned();
	v68 = (fp as u64).wrapping_add(7936);
	v69 = (fp as u64).wrapping_add(37888);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20992), v13, v68.wrapping_sub(v69));
	v72 = fla((fp as u64).wrapping_add(7936), 176);
	v73 = (l64(v72)[first(&v13) & 15] as u64);
	core::ptr::copy((v73 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	v76 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v77 = iaa5f307f01ec3341(cx, fp.wrapping_add(20992), v13, a27);
	if ((v77 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v81 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20992), v13, v77);
			v85 = a1.wrapping_add((((v77.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v88 = a2.wrapping_add(((v77.wrapping_mul(v66) as u64)));
			v94 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v95 = a4.wrapping_add(v94);
			v96 = a5.wrapping_add(v94);
			v98 = (((v96.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v99 = (v98 != 0u32);
			if v99 {
				v106 = v99;
				break 'b5;
			} else {
				v103 = (((v96.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v104 = (v103 != 0u32);
				v106 = v104;
				break 'b5;
			}
		}
		if v106 {
			return ;
		} else {
			v111 = add_r(splat(a27.wrapping_sub(v81).wrapping_mul(16u32) as u32), a28);
			v116 = (((v95.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v118 = cge_r(v111, splat(v116 as u32));
			v119 = and_r(v13, v118);
			v120 = bic_r(v13, v119);
			v121 = any(&v120);
			if v121 {
				'b14: {
					v123 = v88.wrapping_add(16u64);
					v124 = (((v123 as u64)) as *const u32).read_unaligned();
					if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v130 = v85.wrapping_add(52u64);
							v131 = (((v130 as u64)) as *const u32).read_unaligned();
							v132 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v131);
							v134 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v136 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v140 = v134.wrapping_add(128u32.wrapping_mul(v136.wrapping_mul(8u32).wrapping_add(0u32)));
							if v121 {
								v148 = 0u32;
								'l15: loop {
									v150 = (((v85.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v151 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v150);
									v152 = 4u32.wrapping_mul(v148);
									v155 = v151.wrapping_add(((344u32.wrapping_add(v152) as u64)));
									v156 = (((v130 as u64)) as *const u32).read_unaligned();
									v157 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v156);
									v161 = (((v157.wrapping_add(((v140.wrapping_add(v152) as u64))) as u64)) as *const u32).read_unaligned();
									(((v155 as u64)) as *mut u32).write_unaligned(v161);
									if v121 {
										v175 = v148.wrapping_add(1u32);
										if v121 {
											if ((v175 < 32u32)) {
												v148 = v175;
												continue 'l15;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						}
						v164 = v85.wrapping_add(20u64);
						v165 = (((v164 as u64)) as *const u32).read_unaligned();
						v166 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v165);
						v167 = (((v164 as u64)) as *const u32).read_unaligned();
						v168 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v120, v76, v167);
						v170 = (((v168.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v120, v166, v170);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v143 = (((v123 as u64)) as *const u32).read_unaligned();
					if ((((v143.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v183 = v85.wrapping_add(52u64);
							v184 = (((v183 as u64)) as *const u32).read_unaligned();
							v185 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v184);
							v187 = (((v185.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v189 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v193 = v187.wrapping_add(128u32.wrapping_mul(v189.wrapping_mul(8u32).wrapping_add(1u32)));
							if v121 {
								v201 = 0u32;
								'l26: loop {
									v203 = (((v85.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v204 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v203);
									v205 = 4u32.wrapping_mul(v201);
									v208 = v204.wrapping_add(((344u32.wrapping_add(v205) as u64)));
									v209 = (((v183 as u64)) as *const u32).read_unaligned();
									v210 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v209);
									v214 = (((v210.wrapping_add(((v193.wrapping_add(v205) as u64))) as u64)) as *const u32).read_unaligned();
									(((v208 as u64)) as *mut u32).write_unaligned(v214);
									if v121 {
										v228 = v201.wrapping_add(1u32);
										if v121 {
											if ((v228 < 32u32)) {
												v201 = v228;
												continue 'l26;
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								}
							} else {
								break 'b27;
							}
						}
						v217 = v85.wrapping_add(24u64);
						v218 = (((v217 as u64)) as *const u32).read_unaligned();
						v219 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v218);
						v220 = (((v217 as u64)) as *const u32).read_unaligned();
						v221 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v120, v76, v220);
						v223 = (((v221.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v120, v219, v223);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v196 = (((v123 as u64)) as *const u32).read_unaligned();
					if ((((v196.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v236 = v85.wrapping_add(52u64);
							v237 = (((v236 as u64)) as *const u32).read_unaligned();
							v238 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v237);
							v240 = (((v238.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v242 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v246 = v240.wrapping_add(128u32.wrapping_mul(v242.wrapping_mul(8u32).wrapping_add(2u32)));
							if v121 {
								v254 = 0u32;
								'l39: loop {
									v256 = (((v85.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v257 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v256);
									v258 = 4u32.wrapping_mul(v254);
									v261 = v257.wrapping_add(((344u32.wrapping_add(v258) as u64)));
									v262 = (((v236 as u64)) as *const u32).read_unaligned();
									v263 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v262);
									v267 = (((v263.wrapping_add(((v246.wrapping_add(v258) as u64))) as u64)) as *const u32).read_unaligned();
									(((v261 as u64)) as *mut u32).write_unaligned(v267);
									if v121 {
										v281 = v254.wrapping_add(1u32);
										if v121 {
											if ((v281 < 32u32)) {
												v254 = v281;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v270 = v85.wrapping_add(28u64);
						v271 = (((v270 as u64)) as *const u32).read_unaligned();
						v272 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v271);
						v273 = (((v270 as u64)) as *const u32).read_unaligned();
						v274 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v120, v76, v273);
						v276 = (((v274.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v120, v272, v276);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v249 = (((v123 as u64)) as *const u32).read_unaligned();
					if ((((v249.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v289 = v85.wrapping_add(52u64);
							v290 = (((v289 as u64)) as *const u32).read_unaligned();
							v291 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v290);
							v293 = (((v291.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v295 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v299 = v293.wrapping_add(128u32.wrapping_mul(v295.wrapping_mul(8u32).wrapping_add(3u32)));
							if v121 {
								v307 = 0u32;
								'l52: loop {
									v309 = (((v85.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v310 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v309);
									v311 = 4u32.wrapping_mul(v307);
									v314 = v310.wrapping_add(((344u32.wrapping_add(v311) as u64)));
									v315 = (((v289 as u64)) as *const u32).read_unaligned();
									v316 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v315);
									v320 = (((v316.wrapping_add(((v299.wrapping_add(v311) as u64))) as u64)) as *const u32).read_unaligned();
									(((v314 as u64)) as *mut u32).write_unaligned(v320);
									if v121 {
										v334 = v307.wrapping_add(1u32);
										if v121 {
											if ((v334 < 32u32)) {
												v307 = v334;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v323 = v85.wrapping_add(32u64);
						v324 = (((v323 as u64)) as *const u32).read_unaligned();
						v325 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v324);
						v326 = (((v323 as u64)) as *const u32).read_unaligned();
						v327 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v120, v76, v326);
						v329 = (((v327.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v120, v325, v329);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v302 = (((v123 as u64)) as *const u32).read_unaligned();
					if ((((v302.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v342 = v85.wrapping_add(52u64);
							v343 = (((v342 as u64)) as *const u32).read_unaligned();
							v344 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v343);
							v346 = (((v344.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v348 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v352 = v346.wrapping_add(128u32.wrapping_mul(v348.wrapping_mul(8u32).wrapping_add(4u32)));
							if v121 {
								v360 = 0u32;
								'l65: loop {
									v362 = (((v85.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v363 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v362);
									v364 = 4u32.wrapping_mul(v360);
									v367 = v363.wrapping_add(((344u32.wrapping_add(v364) as u64)));
									v368 = (((v342 as u64)) as *const u32).read_unaligned();
									v369 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v368);
									v373 = (((v369.wrapping_add(((v352.wrapping_add(v364) as u64))) as u64)) as *const u32).read_unaligned();
									(((v367 as u64)) as *mut u32).write_unaligned(v373);
									if v121 {
										v387 = v360.wrapping_add(1u32);
										if v121 {
											if ((v387 < 32u32)) {
												v360 = v387;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v376 = v85.wrapping_add(36u64);
						v377 = (((v376 as u64)) as *const u32).read_unaligned();
						v378 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v377);
						v379 = (((v376 as u64)) as *const u32).read_unaligned();
						v380 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v120, v76, v379);
						v382 = (((v380.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v120, v378, v382);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v355 = (((v123 as u64)) as *const u32).read_unaligned();
					if ((((v355.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v395 = v85.wrapping_add(52u64);
							v396 = (((v395 as u64)) as *const u32).read_unaligned();
							v397 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v396);
							v399 = (((v397.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v401 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v405 = v399.wrapping_add(128u32.wrapping_mul(v401.wrapping_mul(8u32).wrapping_add(5u32)));
							if v121 {
								v413 = 0u32;
								'l78: loop {
									v415 = (((v85.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v416 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v415);
									v417 = 4u32.wrapping_mul(v413);
									v420 = v416.wrapping_add(((344u32.wrapping_add(v417) as u64)));
									v421 = (((v395 as u64)) as *const u32).read_unaligned();
									v422 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v421);
									v426 = (((v422.wrapping_add(((v405.wrapping_add(v417) as u64))) as u64)) as *const u32).read_unaligned();
									(((v420 as u64)) as *mut u32).write_unaligned(v426);
									if v121 {
										v440 = v413.wrapping_add(1u32);
										if v121 {
											if ((v440 < 32u32)) {
												v413 = v440;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v429 = v85.wrapping_add(40u64);
						v430 = (((v429 as u64)) as *const u32).read_unaligned();
						v431 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v430);
						v432 = (((v429 as u64)) as *const u32).read_unaligned();
						v433 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v120, v76, v432);
						v435 = (((v433.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v120, v431, v435);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v408 = (((v123 as u64)) as *const u32).read_unaligned();
					if ((((v408.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v448 = v85.wrapping_add(52u64);
							v449 = (((v448 as u64)) as *const u32).read_unaligned();
							v450 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v449);
							v452 = (((v450.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v454 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v458 = v452.wrapping_add(128u32.wrapping_mul(v454.wrapping_mul(8u32).wrapping_add(6u32)));
							if v121 {
								v466 = 0u32;
								'l91: loop {
									v468 = (((v85.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v469 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v468);
									v470 = 4u32.wrapping_mul(v466);
									v473 = v469.wrapping_add(((344u32.wrapping_add(v470) as u64)));
									v474 = (((v448 as u64)) as *const u32).read_unaligned();
									v475 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v474);
									v479 = (((v475.wrapping_add(((v458.wrapping_add(v470) as u64))) as u64)) as *const u32).read_unaligned();
									(((v473 as u64)) as *mut u32).write_unaligned(v479);
									if v121 {
										v493 = v466.wrapping_add(1u32);
										if v121 {
											if ((v493 < 32u32)) {
												v466 = v493;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v482 = v85.wrapping_add(44u64);
						v483 = (((v482 as u64)) as *const u32).read_unaligned();
						v484 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v483);
						v485 = (((v482 as u64)) as *const u32).read_unaligned();
						v486 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v120, v76, v485);
						v488 = (((v486.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v120, v484, v488);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v461 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v461.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v501 = v85.wrapping_add(52u64);
						v502 = (((v501 as u64)) as *const u32).read_unaligned();
						v503 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v502);
						v505 = (((v503.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v507 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v511 = v505.wrapping_add(128u32.wrapping_mul(v507.wrapping_mul(8u32).wrapping_add(7u32)));
						if v121 {
							v514 = 0u32;
							'l103: loop {
								v516 = (((v85.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v517 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v516);
								v518 = 4u32.wrapping_mul(v514);
								v521 = v517.wrapping_add(((344u32.wrapping_add(v518) as u64)));
								v522 = (((v501 as u64)) as *const u32).read_unaligned();
								v523 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v522);
								v527 = (((v523.wrapping_add(((v511.wrapping_add(v518) as u64))) as u64)) as *const u32).read_unaligned();
								(((v521 as u64)) as *mut u32).write_unaligned(v527);
								if v121 {
									v541 = v514.wrapping_add(1u32);
									if v121 {
										if ((v541 < 32u32)) {
											v514 = v541;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v530 = v85.wrapping_add(48u64);
					v531 = (((v530 as u64)) as *const u32).read_unaligned();
					v532 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v120, v68, v531);
					v533 = (((v530 as u64)) as *const u32).read_unaligned();
					v534 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v120, v76, v533);
					v536 = (((v534.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v120, v532, v536);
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


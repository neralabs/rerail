//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i964597a70e501e81(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v104: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v114: bool;
	let mut v116: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: u64;
	let mut v67: u32;
	let mut v72: u64;
	let mut v74: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v93: u32;
	let mut v97: u64;
	let mut v98: u32;
	let mut v101: u64;
	v2 = k;
	v19 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v22);
	v24 = (cx.fp as u64).wrapping_add(6912);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = (cx.fp as u64).wrapping_add(11520);
	ia2bd5e1a92c52486(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v26);
	v29 = (cx.fp as u64).wrapping_add(27648);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
	core::ptr::copy((v27 as u64) as *const u8, (v24 as u64) as *mut u8, 80);
	v32 = (cx.fp as u64).wrapping_add(7008);
	v33 = (cx.fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	(((v32 as u64)) as *mut u32).write_unaligned(v34);
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = v24.wrapping_add(80u64);
			v41 = v38.wrapping_add((((v37 as u64)).wrapping_mul(4u64)));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v104 = (((v19 as u64)) as *const u64).read_unaligned();
				v109 = (((v104.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v112 = v109;
				break 'b4;
			} else {
				v112 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			(((v41 as u64)) as *mut u32).write_unaligned(v112);
			v114 = any(&v2);
			if v114 {
				v116 = v37.wrapping_add(1u32);
				if v114 {
					if ((v116 < 4u32)) {
						v37 = v116;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v45 = (cx.fp as u64).wrapping_add(7016);
		v46 = (cx.fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(v47);
		v49 = (cx.fp as u64).wrapping_add(7048);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v24 as u64) as *const u8, (v51 as u64) as *mut u8, 104);
		v53 = (cx.fp as u64).wrapping_add(19552);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		v56 = if7764bef693611aa(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v23, v50, v54, v51.wrapping_add(80u64));
		(((v49 as u64)) as *mut u8).write_unaligned((((v56 != 4294967295u32)) as u8));
		v59 = (cx.fp as u64).wrapping_add(7020);
		v60 = (cx.fp as u64).wrapping_add(6960);
		v61 = (((v60 as u64)) as *const u32).read_unaligned();
		v62 = (cx.fp as u64).wrapping_add(6956);
		v63 = (((v62 as u64)) as *const u32).read_unaligned();
		(((v59 as u64)) as *mut u32).write_unaligned(v61.wrapping_sub(v63));
		v66 = (cx.fp as u64).wrapping_add(7024);
		v67 = (((v59 as u64)) as *const u32).read_unaligned();
		(((v66 as u64)) as *mut u32).write_unaligned(v67.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
		v72 = (cx.fp as u64).wrapping_add(7028);
		v74 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		(((v72 as u64)) as *mut u32).write_unaligned(384u32.wrapping_add(((v74 as u32))));
		v78 = (cx.fp as u64).wrapping_add(7032);
		v79 = (((v72 as u64)) as *const u32).read_unaligned();
		(((v78 as u64)) as *mut u32).write_unaligned(v79.wrapping_add(32u32));
		v82 = (cx.fp as u64).wrapping_add(7036);
		v83 = (((v78 as u64)) as *const u32).read_unaligned();
		v84 = (((v59 as u64)) as *const u32).read_unaligned();
		v86 = 4u32.wrapping_mul(v84).wrapping_add(7u32);
		(((v82 as u64)) as *mut u32).write_unaligned(v83.wrapping_add(((v86 & ((!7u32))))));
		v91 = (cx.fp as u64).wrapping_add(7040);
		v92 = (((v82 as u64)) as *const u32).read_unaligned();
		v93 = (((v66 as u64)) as *const u32).read_unaligned();
		(((v91 as u64)) as *mut u32).write_unaligned(v92.wrapping_add(8u32.wrapping_mul(v93)));
		v97 = (cx.fp as u64).wrapping_add(7044);
		v98 = (((v91 as u64)) as *const u32).read_unaligned();
		(((v97 as u64)) as *mut u32).write_unaligned(v98.wrapping_add(16u32));
		v101 = (cx.fp as u64).wrapping_add(14336);
		core::ptr::copy((v24 as u64) as *const u8, (v101 as u64) as *mut u8, 144);
		return ;
	}
}

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96a2c6295e972ee0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: bool;
	let mut v135: u64;
	let mut v136: bool;
	let mut v139: bool;
	let mut v142: u64;
	let mut v146: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v15, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v15, v103);
		v105 = bic_r(v15, v104);
		v106 = any(&v105);
		if v106 {
			v118 = cne_r(v86, splat(0u32 as u32));
			v119 = and_r(v105, v118);
			v120 = orr_r(v104, v119);
			v121 = bic_r(v105, v120);
			v122 = any(&v121);
			if v122 {
				'b15: {
					v126 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v121, v58, v126);
					v128 = (((v75 as u64)) as *const u64).read_unaligned();
					v129 = v127.wrapping_add(336u64);
					v130 = (((v129 as u64)) as *const u64).read_unaligned();
					v131 = (v130 == 0u64);
					if v131 {
						v135 = (((v127.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v136 = (v135 == v128);
						v139 = v136;
						break 'b15;
					} else {
						v139 = v131;
						break 'b15;
					}
				}
				'b18: {
					(((v127.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
					v142 = v127.wrapping_add(344u64);
					if v139 {
						v146 = 1u32;
						break 'b18;
					} else {
						v146 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					(((v142 as u64)) as *mut u64).write_unaligned(((v146 as u64)));
					if ((!v139)) {
						(((v127.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				(((v129 as u64)) as *mut u64).write_unaligned(1u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_label_slot`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96d60e46d3ad1276(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v42: R<1>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<1, 2>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64))), splat64(0u64 as u64));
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

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97146dbc3a816d5f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a3), splat(0u32 as u32))));
		v19 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v23, a0, v19, a4);
			v27 = add_r(v26, splat(4u32 as u32));
			v30 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v27), 1);
			v31 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v23, a1, v30);
			v32 = bsl_r(v23, v31, splat(4294967295u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97758d3906d56a2d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ib9ee9e1ae211e9f8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = if0dddf3ecac5cf62(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

/// `k0_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9785759650c89732(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v7 = (cx.fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (cx.fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (cx.fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (cx.fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = i59ed1681187bdc54(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(8u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `drop_parts_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9802f46bce955b8a(cx: Cx) {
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
	i2e9092a7fbe6f509(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `order_seal_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9804e08139e91339(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	'b3: {
		v0 = k;
		v7 = (cx.fp as u64).wrapping_add(7424);
		v8 = (cx.fp as u64).wrapping_add(12032);
		i964597a70e501e81(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v10 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 144);
		core::ptr::copy((v8 as u64) as *const u8, (v7 as u64) as *mut u8, 144);
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v14);
		v16 = (cx.fp as u64).wrapping_add(7560);
		v17 = ((((v16 as u64)) as *const u8).read_unaligned() != 0);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = 1u32;
			break 'b3;
		}
	}
	return v21;
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9817ca0c47834548(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v27: R<1>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v58: u32;
	let mut v53: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v16, v7);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v27, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v27, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v27, v26);
						break 'b4;
					}
				} else {
					(v45, v46) = (v27, v26);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v58 = if any(&v47) { ((v25.wrapping_add(1u32) & v22)) } else { v25 };
			if v48 {
				(v25, v26, v27) = (v58, v46, v45);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i981ce767e04151ca(cx: Cx, k: R<1>, a0: R<1>, a1: u32, a2: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<1, 2>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `cache_reindex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i982950b989a6362f(cx: Cx, k: R<1>, a0: u64) {
	let mut v6: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v138: u32;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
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
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v138 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v138 != 4294967295u32)) {
								ic3c9c5b1021de3fe(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					if v77 {
						v148 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v152 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
						v153 = v126.wrapping_add(32u32);
						v155 = 4u32.wrapping_mul(v148).wrapping_add(7u32);
						v158 = v153.wrapping_add(((v155 & ((!7u32)))));
						v160 = v158.wrapping_add(8u32.wrapping_mul(v152));
						if v77 {
							if ((v160 < v57)) {
								v126 = v160;
								continue 'l30;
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

/// `k0_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i984d9c23b66beba6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: u32;
	let mut v77: R<2>;
	let mut v79: u32;
	let mut v82: R<2>;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v92: R<1>;
	let mut v95: R<1>;
	v8 = k;
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = mul_r(splat(2u32 as u32), a3);
	v50 = add_r(splat(v46 as u32), mul_r(splat(4u32 as u32), add_r(v47, splat(0u32 as u32))));
	v53 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v8, v50), 1);
	sta_u32(a5, v8, v53);
	v55 = lda_u32(a5, v8);
	v56 = fla((cx.fp as u64).wrapping_add(7936), 168);
	i934faf4ddcae8973(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
	v58 = fla((cx.fp as u64).wrapping_add(25600), 168);
	cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(25600), &v8, 168);
	cpy(l64(a4), at((cx.fp as u64).wrapping_add(7936), iota(0), 168), &v8, 168);
	v61 = add64(a4, splat64(168u64 as u64));
	v62 = lda_u32(a5, v8);
	v66 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v62), splat(0u32 as u32))));
	v69 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v8, v66), 1);
	sta_u64(v61, v8, v69);
	v72 = add64(a4, splat64(176u64 as u64));
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v72, v8, splat64(((v74 as i64)) as u64));
	v77 = add64(a4, splat64(184u64 as u64));
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v77, v8, splat64(((v79 as i64)) as u64));
	v82 = add64(a4, splat64(192u64 as u64));
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v82, v8, splat64(((v84 as i64)) as u64));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v92 = add_r(splat(v89 as u32), mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32))));
	v95 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v8, v92), 1);
	return v95;
}

/// `consolidate_places_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i984fe435d6c7c669(cx: Cx) {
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
	iecf8c70b47e438a0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9878a2428fbc1c96(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v38: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16, a3, 1u32);
		v18 = (v17 as u32);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 < v23)) {
			v38 = v18;
			break 'b3;
		} else {
			v27 = v18.wrapping_sub(v23);
			v32 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v34 = v23.wrapping_add(v27.wrapping_mul(v32));
			v35 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, 0u32, a3);
			v36 = v34.wrapping_add(v35);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `merge_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98a04f9da2a2290c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v38: u32;
	let mut v49: i32;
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
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v107: R<1>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v121: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: u32;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: u32;
	let mut v189: bool;
	let mut v192: u32;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: u32;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: u32;
	v6 = k;
	v38 = 0u32;
	v49 = 0i32;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64).wrapping_add(8704);
	v56 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64).wrapping_add(57344);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a5, a3, a29);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v81 = a29.wrapping_sub(v65);
			v83 = ceq_r(a30, splat(0u32 as u32));
			v84 = and_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v87 = a27.wrapping_add(0u64);
					v92 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v93 = (v81 >= v92);
					if v93 {
						v107 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v104 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v105 = (v104 != 0u32);
							if v105 {
								v120 = splat(if v105 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v116 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v118 = bsl_r(v84, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
								v120 = v118;
								break 'b13;
							}
						}
						v121 = bsl_r(v84, v120, splat(if v93 { u32::MAX } else { 0 }));
						v107 = v121;
						break 'b8;
					}
				}
				v108 = v107;
				v109 = bic_r(v84, v108);
				v111 = (words1(bsl_r(v109, splat(0u32 as u32), splat(1u32 as u32)))[first(&v84) & 7] as u32);
				(((v87 as u64)) as *mut u32).write_unaligned(v111);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v98 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v99 = (v98 != 0u32);
		if v99 {
			return ;
		} else {
			v124 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v125 = fla((cx.fp as u64).wrapping_add(27648), 208);
			i1167b9d22677fc2c(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v55, v69, v72, false);
			v127 = fla((cx.fp as u64).wrapping_add(59904), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(59904), &v6, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v6, 208);
			v130 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v131 = v69.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v55, v132);
			v134 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v135 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v136 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v133, v135);
			v138 = fla((cx.fp as u64).wrapping_add(43520), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(43520), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v6, 64);
			v141 = (((v131 as u64)) as *const u32).read_unaligned();
			v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v55, v141);
			(v144, v145, v146, v147, v148, v149) = (0u32, splat(v49 as u32), splat(v38 as u32), 0u32, splat(v38 as u32), 0u32);
			'l14: loop {
				'b19: {
					v152 = add_r(splat(v81.wrapping_mul(64u32).wrapping_add(v144) as u32), a30);
					v154 = clt_r(add_r(splat(v144 as u32), a30), splat(64u32 as u32));
					v155 = v154;
					v156 = and_r(v6, v155);
					v157 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
					v160 = and_r(v154, clt_r(v152, v157));
					v161 = and_r(v6, v160);
					v162 = bic_r(v6, v160);
					v163 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 64);
					v164 = fla((cx.fp as u64).wrapping_add(34328), 64);
					v165 = ld_u32(((cx.fp as u64).wrapping_add(34328)) as *const u8, iota(0), 64);
					v170 = lda_u32(add64(v163, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v152)), R([vdupq_n_u32(0); 1]))), v161);
					v172 = bsl_r(v162, splat((0i64 as i32) as u32), bsl_r(v161, v170, v145));
					v174 = cne_r(v172, splat((0i64 as i32) as u32));
					v175 = and_r(v6, v174);
					v176 = bic_r(v6, v174);
					v178 = bsl_r(v176, splat(0u32 as u32), bsl_r(v175, splat(1u32 as u32), v146));
					v179 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v178, a30, a31, a27);
					v180 = v147.wrapping_add(v179);
					v182 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v172.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v183 = and_r(v6, v182);
					v184 = bic_r(v6, v182);
					v186 = bsl_r(v184, splat(0u32 as u32), bsl_r(v183, splat(1u32 as u32), v148));
					v187 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v186, a30, a31, a27);
					v188 = v149.wrapping_add(v187);
					v189 = any(&v6);
					if v189 {
						v192 = v144.wrapping_add(a31);
						if v189 {
							if ((v192 < 64u32)) {
								(v144, v145, v146, v147, v148, v149) = (v192, v172, v178, v180, v186, v188);
								continue 'l14;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v85 {
					v200 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 64);
					v201 = (((cx.fp as u64).wrapping_add(34304).wrapping_add(first(&v84) as u64 * 64)) as *const u64).read_unaligned();
					v202 = fla((cx.fp as u64).wrapping_add(34332), 64);
					v203 = ld_u32(((cx.fp as u64).wrapping_add(34332)) as *const u8, iota(0), 64);
					v204 = (((cx.fp as u64).wrapping_add(34332).wrapping_add(first(&v84) as u64 * 64)) as *const u32).read_unaligned();
					v205 = 4u32.wrapping_mul(v81);
					(((v201.wrapping_add(((v204.wrapping_add(v205) as u64))) as u64)) as *mut u32).write_unaligned(v180);
					v210 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 64);
					v211 = (((cx.fp as u64).wrapping_add(34304).wrapping_add(first(&v84) as u64 * 64)) as *const u64).read_unaligned();
					v212 = fla((cx.fp as u64).wrapping_add(34336), 64);
					v213 = ld_u32(((cx.fp as u64).wrapping_add(34336)) as *const u8, iota(0), 64);
					v214 = (((cx.fp as u64).wrapping_add(34336).wrapping_add(first(&v84) as u64 * 64)) as *const u32).read_unaligned();
					(((v211.wrapping_add(((v214.wrapping_add(v205) as u64))) as u64)) as *mut u32).write_unaligned(v188);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `delta_group_scan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98af71254c6699dc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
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
					v27 = fla((cx.fp as u64).wrapping_add(2560), 8);
					v28 = fla((cx.fp as u64).wrapping_add(2816), 8);
					ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, v26, a3, a4, a5);
					v30 = fla((cx.fp as u64).wrapping_add(6656), 8);
					cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(6656), &v0, 8);
					cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(2816), &v0, 8);
					v33 = any(&v18);
					if v33 {
						v39 = ld_u32(((cx.fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words1(v21); stj_u32(v18, add_r(v14, v39), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v44 = fla((cx.fp as u64).wrapping_add(2564), 8);
				v45 = ld_u32(((cx.fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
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

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98c87c4b15691b0f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v264: R<1>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v261: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v207: R<1>;
	let mut v293: R<1>;
	let mut v294: u64;
	let mut v295: u64;
	let mut v297: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u32;
	let mut v307: R<1>;
	let mut v308: u32;
	let mut v309: u64;
	let mut v311: u64;
	let mut v313: R<1>;
	let mut v315: u32;
	let mut v316: u32;
	let mut v323: R<1>;
	let mut v324: u32;
	let mut v328: u32;
	let mut v329: u64;
	let mut v331: u64;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v338: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: bool;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v340: R<1>;
	let mut v344: R<1>;
	let mut v342: R<1>;
	let mut v363: u64;
	let mut v364: u64;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v376: R<1>;
	let mut v377: u32;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v395: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v401: u32;
	let mut v402: u32;
	let mut v409: R<1>;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u64;
	let mut v416: u32;
	let mut v417: u32;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v230: u32;
	let mut v345: u32;
	let mut v421: u64;
	let mut v422: i64;
	let mut v423: i64;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<2>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v348: R<1>;
	let mut v352: R<1>;
	let mut v350: R<1>;
	let mut v427: i64;
	let mut v428: u64;
	let mut v429: i64;
	let mut v496: bool;
	let mut v811: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: u64;
	let mut v833: u64;
	let mut v834: u32;
	let mut v835: R<1>;
	let mut v839: R<1>;
	let mut v840: u32;
	let mut v841: u64;
	let mut v843: u64;
	let mut v845: u64;
	let mut v847: u64;
	let mut v849: u64;
	let mut v851: u64;
	let mut v853: u64;
	let mut v855: u64;
	let mut v857: u32;
	let mut v858: u32;
	let mut v859: bool;
	let mut v221: u32;
	let mut v353: u32;
	let mut v354: u32;
	let mut v355: u32;
	let mut v356: u32;
	let mut v357: bool;
	let mut v435: u64;
	let mut v438: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v445: u64;
	let mut v447: u64;
	let mut v450: u32;
	let mut v451: u32;
	let mut v458: R<1>;
	let mut v459: u32;
	let mut v460: u64;
	let mut v462: u64;
	let mut v464: u64;
	let mut v466: u64;
	let mut v468: u64;
	let mut v470: u64;
	let mut v472: u64;
	let mut v474: u32;
	let mut v769: R<1>;
	let mut v773: R<1>;
	let mut v778: u32;
	let mut v779: u32;
	let mut v780: u32;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v814: u32;
	let mut v866: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v868: bool;
	let mut v360: R<1>;
	let mut v498: R<2>;
	let mut v508: R<2>;
	let mut v500: u64;
	let mut v501: u64;
	let mut v502: u64;
	let mut v503: u64;
	let mut v506: R<2>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v876: R<1>;
	let mut v878: u32;
	let mut v882: R<1>;
	let mut v883: u32;
	let mut v891: u64;
	let mut v893: u32;
	let mut v894: bool;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v797: u32;
	let mut v798: u32;
	let mut v799: u32;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v805: R<1>;
	let mut v936: R<1>;
	let mut v898: R<1>;
	let mut v513: bool;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v939: u32;
	let mut v901: R<1>;
	let mut v903: R<1>;
	let mut v905: u64;
	let mut v906: u32;
	let mut v907: u64;
	let mut v908: u32;
	let mut v915: R<1>;
	let mut v916: u32;
	let mut v924: u64;
	let mut v926: u32;
	let mut v927: u32;
	let mut v928: bool;
	let mut v932: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v555: R<1>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<1>;
	let mut v650: u32;
	let mut v651: u32;
	let mut v658: R<1>;
	let mut v659: u32;
	let mut v663: u32;
	let mut v664: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v569: bool;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v677: u64;
	let mut v680: R<2>;
	let mut v681: R<1>;
	let mut v683: u32;
	let mut v684: u32;
	let mut v691: R<1>;
	let mut v692: u32;
	let mut v700: u64;
	let mut v703: u64;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v583: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v640: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v714: u32;
	let mut v715: u32;
	let mut v722: R<1>;
	let mut v723: u32;
	let mut v731: u64;
	let mut v733: R<2>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v591: u32;
	let mut v592: u32;
	let mut v599: R<1>;
	let mut v600: u32;
	let mut v601: u64;
	let mut v602: u32;
	let mut v603: u32;
	let mut v606: u64;
	let mut v609: u64;
	let mut v613: u32;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<2>;
	let mut v580: R<1>;
	let mut v643: u32;
	let mut v740: bool;
	let mut v741: u64;
	let mut v742: u64;
	let mut v617: R<2>;
	let mut v627: R<2>;
	let mut v619: u64;
	let mut v620: u64;
	let mut v621: u64;
	let mut v622: u64;
	let mut v625: R<2>;
	let mut v748: R<1>;
	let mut v749: u32;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v757: u32;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v764: R<1>;
	let mut v765: u32;
	let mut v766: R<1>;
	let mut v628: R<2>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v636: R<1>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (cx.fp as u64).wrapping_add(12544);
						i7c20a8a9ffc253d6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v85);
						v88 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 32);
						v90 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (cx.fp as u64).wrapping_add(57392);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i31134f17d1095b6f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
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
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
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
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v20);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (cx.fp as u64).wrapping_add(57384);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (cx.fp as u64).wrapping_add(57440);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (cx.fp as u64).wrapping_add(67840);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v51, v187);
								v190 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 88);
								v192 = (cx.fp as u64).wrapping_add(59904);
								id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v188, 4294967295u32);
								v194 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 248);
								v196 = (cx.fp as u64).wrapping_add(57856);
								ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v192);
								v198 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 64);
								v200 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v200 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v50, v175, v202, 0u32, v153, 0u32, v172, a2);
								if ((!v204)) {
									v213 = orr_r(v173, v9);
									v216 = v213;
									break 'b52;
								} else {
									v216 = v173;
									break 'b52;
								}
							}
							v217 = bic_r(v9, v216);
							v218 = any(&v217);
							if v218 {
								v221 = if any(&v217) { v172.wrapping_add(1u32) } else { v172 };
								if v218 {
									if ((v221 < v61)) {
										(v172, v173) = (v221, v216);
										continue 'l32;
									} else {
										v207 = v216;
										break 'b33;
									}
								} else {
									v207 = v216;
									break 'b33;
								}
							} else {
								v207 = v216;
								break 'b33;
							}
						}
					} else {
						v207 = v154;
						break 'b33;
					}
				}
				v208 = bic_r(v9, v207);
				v209 = any(&v208);
				if v209 {
					v230 = if any(&v208) { v153.wrapping_add(1u32) } else { v153 };
					if v209 {
						if ((v230 < v59)) {
							(v153, v154) = (v230, v207);
							continue 'l17;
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
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v261 = add_r(splat(v140 as u32), mul_r(v239, splat(136u32 as u32)));
						if ((v57 == 3u32)) {
							'b46: {
								v293 = add_r(splat(v55 as u32), v239);
								v294 = (cx.fp as u64).wrapping_add(13568);
								v295 = (cx.fp as u64).wrapping_add(57344);
								if any(&v238) { core::ptr::copy((v50 as u64) as *const u8, (v295 as u64) as *mut u8, 104); }
								v297 = (cx.fp as u64).wrapping_add(57384);
								v298 = (((base_on(&v238, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v299 = (cx.fp as u64).wrapping_add(57440);
								v300 = (((base_on(&v238, (v299 as u64)) as u64)) as *const u32).read_unaligned();
								v307 = bsl_r(v238, add_r(splat(v298 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v300 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v240);
								v308 = (words1(v307)[first(&v238) & 7] as u32);
								v309 = (cx.fp as u64).wrapping_add(17664);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v51, v308);
								v311 = (cx.fp as u64).wrapping_add(60928);
								if any(&v238) { core::ptr::copy((v311 as u64) as *const u8, (v309 as u64) as *mut u8, 88); }
								v313 = add_r(splat(v59 as u32), v293);
								if any(&v238) { core::ptr::copy((v50 as u64) as *const u8, (v295 as u64) as *mut u8, 104); }
								v315 = (((base_on(&v238, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v316 = (((base_on(&v238, (v299 as u64)) as u64)) as *const u32).read_unaligned();
								v323 = bsl_r(v238, add_r(splat(v315 as u32), mul_r(add_r(mul_r(add_r(mul_r(v313, splat(v316 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v241);
								v324 = (words1(v323)[first(&v238) & 7] as u32);
								v328 = (((base_on(&v238, (v51.wrapping_add(((v324.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v329 = (cx.fp as u64).wrapping_add(15616);
								i75ab5158d4d90df5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v309, v328);
								v331 = (cx.fp as u64).wrapping_add(80896);
								if any(&v238) { core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64); }
								if any(&v238) { core::ptr::copy((v329 as u64) as *const u8, (v294 as u64) as *mut u8, 64); }
								v334 = add_r(v261, splat(8u32 as u32));
								v335 = (((base_on(&v238, (v294 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v335 == 5u32)) {
									v340 = bsl_r(v238, splat(2u32 as u32), v242);
									v344 = v340;
									break 'b46;
								} else {
									v342 = bsl_r(v238, splat(0u32 as u32), v242);
									v344 = v342;
									break 'b46;
								}
							}
							'b67: {
								v345 = (((base_on(&v238, (v294 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v345 == 5u32)) {
									v348 = bsl_r(v238, v293, v243);
									v352 = v348;
									break 'b67;
								} else {
									v350 = bsl_r(v238, splat(0u32 as u32), v243);
									v352 = v350;
									break 'b67;
								}
							}
							v353 = (words1(v334)[first(&v238) & 7] as u32);
							v354 = (words1(v344)[first(&v238) & 7] as u32);
							v355 = (words1(v239)[first(&v238) & 7] as u32);
							v356 = (words1(v352)[first(&v238) & 7] as u32);
							v357 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a1, v50, v353, v294, v354, v355, v356, 0u32, a2);
							if ((!v357)) {
								v360 = orr_r(v244, v238);
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v360, v307, v323, v344, v352, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							} else {
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v307, v323, v344, v352, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							}
						} else {
							v338 = any(&v238);
							if v338 {
								'b59: {
									v363 = (cx.fp as u64).wrapping_add(13312);
									v364 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
									v366 = (cx.fp as u64).wrapping_add(57384);
									v367 = (((v366 as u64)) as *const u32).read_unaligned();
									v368 = (cx.fp as u64).wrapping_add(57440);
									v369 = (((v368 as u64)) as *const u32).read_unaligned();
									v376 = bsl_r(v238, add_r(splat(v367 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v369 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v245);
									v377 = (words1(v376)[first(&v238) & 7] as u32);
									v378 = (cx.fp as u64).wrapping_add(67840);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v51, v377);
									v380 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
									v382 = (cx.fp as u64).wrapping_add(59904);
									id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v378, 4294967295u32);
									v384 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
									v386 = (cx.fp as u64).wrapping_add(57856);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v382);
									v388 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
									v390 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
									v392 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v390 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
									core::ptr::copy((v392 as u64) as *const u8, (v363 as u64) as *mut u8, 64);
									v395 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v363 as u64) as *const u8, (v395 as u64) as *mut u8, 64);
									v397 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v363 as u64) as *const u8, (v397 as u64) as *mut u8, 64);
									v399 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
									v401 = (((v366 as u64)) as *const u32).read_unaligned();
									v402 = (((v368 as u64)) as *const u32).read_unaligned();
									v409 = bsl_r(v238, add_r(splat(v401 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v402 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v246);
									v410 = (words1(v409)[first(&v238) & 7] as u32);
									v411 = (cx.fp as u64).wrapping_add(25344);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v51, v410);
									v413 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v413 as u64) as *const u8, (v411 as u64) as *mut u8, 88);
									core::ptr::copy((v411 as u64) as *const u8, (v399 as u64) as *mut u8, 88);
									v416 = (words1(v239)[first(&v238) & 7] as u32);
									v417 = i03f37c1a4e82ebe8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v49, v59, v416);
									if ((v63 > 16u32)) {
										v421 = (cx.fp as u64).wrapping_add(22536);
										v422 = (((v421 as u64)) as *const i64).read_unaligned();
										v423 = (((v399 as u64)) as *const i64).read_unaligned();
										if ((v422 >= v423)) {
											v427 = (((v421 as u64)) as *const i64).read_unaligned();
											v428 = (v427 as u64);
											v429 = (((v399 as u64)) as *const i64).read_unaligned();
											if ((v428.wrapping_sub(((v429 as u64))) >= 262144u64)) {
												'b91: {
													v435 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v435 as u64) as *mut u8, 0, 12);
													(((v435 as u64)) as *mut u32).write_unaligned(1u32);
													v438 = (cx.fp as u64).wrapping_add(28932);
													(((v438 as u64)) as *mut u32).write_unaligned(3u32);
													v440 = (cx.fp as u64).wrapping_add(28936);
													(((v440 as u64)) as *mut u32).write_unaligned(4u32);
													v442 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v442 as u64) as *mut u8, 0, 12);
													(((v442 as u64)) as *mut u32).write_unaligned(3u32);
													v445 = (cx.fp as u64).wrapping_add(29444);
													(((v445 as u64)) as *mut u32).write_unaligned(4u32);
													v447 = (cx.fp as u64).wrapping_add(29448);
													(((v447 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
													v450 = (((v366 as u64)) as *const u32).read_unaligned();
													v451 = (((v368 as u64)) as *const u32).read_unaligned();
													v458 = bsl_r(v238, add_r(splat(v450 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v451 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v247);
													v459 = (words1(v458)[first(&v238) & 7] as u32);
													v460 = (cx.fp as u64).wrapping_add(40192);
													i8f346840d07683b7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a0, v416, 0u32, v63, v459);
													v462 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v462 as u64) as *const u8, (v460 as u64) as *mut u8, 88);
													v464 = (cx.fp as u64).wrapping_add(32256);
													id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v460, 4294967295u32);
													v466 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v466 as u64) as *const u8, (v464 as u64) as *mut u8, 248);
													v468 = (cx.fp as u64).wrapping_add(30208);
													ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v464);
													v470 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v470 as u64) as *const u8, (v468 as u64) as *mut u8, 64);
													v472 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v468 as u64) as *const u8, (v472 as u64) as *mut u8, 64);
													v474 = (((v472 as u64)) as *const u32).read_unaligned();
													if ((v474 == 0u32)) {
														v498 = bsl_w(v238, splat64(0u64 as u64), v248);
														v508 = v498;
														break 'b91;
													} else {
														v500 = (cx.fp as u64).wrapping_add(57392);
														v501 = (((v500 as u64)) as *const u64).read_unaligned();
														v502 = (cx.fp as u64).wrapping_add(57400);
														v503 = (((v502 as u64)) as *const u64).read_unaligned();
														v506 = bsl_w(v238, splat64(8u64.wrapping_mul(v501.wrapping_add(v503)) as u64), v248);
														v508 = v506;
														break 'b91;
													}
												}
												'b105: {
													v509 = bsl_w(v238, v508, v249);
													v510 = add64(v509, splat64(128u64 as u64));
													v511 = (v417 != 0u32);
													if v511 {
														v513 = i9c2169dd34b93450(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a0, v416, v63);
														v514 = bsl_r(v238, splat(if v513 { u32::MAX } else { 0 }), splat(if v511 { u32::MAX } else { 0 }));
														v517 = v514;
														break 'b105;
													} else {
														v517 = splat(if v511 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v338 {
														(v519, v520, v521, v522, v523, v524, v525) = (v238, splat(0u32 as u32), v250, v251, v252, v510, splat(3u32 as u32));
														'l112: loop {
															'b119: {
																v526 = cgt_r(v520, splat(0u32 as u32));
																v528 = and_r(v526, splat(if ((v417 == 0u32)) { u32::MAX } else { 0 }));
																v529 = ceq_r(v520, splat(1u32 as u32));
																v534 = orr_r(v528, and_r(and_r(v529, splat(if ((v417 != 2u32)) { u32::MAX } else { 0 })), v517));
																v535 = and_r(v519, v534);
																v536 = bic_r(v519, v535);
																v537 = bic_r(v536, v244);
																v538 = any(&v537);
																if v538 {
																	v550 = mul64(cat_w(v520, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v552 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v537, v520), 4);
																	(v563, v564, v565, v566, v567, v568) = (v537, v552, v521, v522, v523, splat64(0u64 as u64));
																	'l118: loop {
																		'b130: {
																			v569 = any(&v563);
																			if v569 {
																				v583 = ld_u32((0u64.wrapping_add((v442 as u64))) as *const u8, ix_on(v563, v520), 4);
																				v585 = clt_r(v564, v583);
																				v586 = and_r(v563, v585);
																				v587 = any(&v586);
																				if v587 {
																					'b140: {
																						core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
																						v591 = (((v366 as u64)) as *const u32).read_unaligned();
																						v592 = (((v368 as u64)) as *const u32).read_unaligned();
																						v599 = bsl_r(v586, add_r(splat(v591 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v592 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v564), splat(128u32 as u32))), v565);
																						v600 = (words1(v599)[first(&v586) & 7] as u32);
																						v601 = (cx.fp as u64).wrapping_add(54016);
																						v602 = (words1(v239)[first(&v586) & 7] as u32);
																						v603 = (words1(v564)[first(&v586) & 7] as u32);
																						i8f346840d07683b7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, a0, v602, v603, v63, v600);
																						core::ptr::copy((v462 as u64) as *const u8, (v601 as u64) as *mut u8, 88);
																						v606 = (cx.fp as u64).wrapping_add(46080);
																						id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, v601, 4294967295u32);
																						core::ptr::copy((v466 as u64) as *const u8, (v606 as u64) as *mut u8, 248);
																						v609 = (cx.fp as u64).wrapping_add(44032);
																						ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, v606);
																						core::ptr::copy((v470 as u64) as *const u8, (v609 as u64) as *mut u8, 64);
																						core::ptr::copy((v609 as u64) as *const u8, (v472 as u64) as *mut u8, 64);
																						v613 = (((v472 as u64)) as *const u32).read_unaligned();
																						if ((v613 == 0u32)) {
																							v617 = bsl_w(v586, splat64(0u64 as u64), v566);
																							v627 = v617;
																							break 'b140;
																						} else {
																							v619 = (cx.fp as u64).wrapping_add(57392);
																							v620 = (((v619 as u64)) as *const u64).read_unaligned();
																							v621 = (cx.fp as u64).wrapping_add(57400);
																							v622 = (((v621 as u64)) as *const u64).read_unaligned();
																							v625 = bsl_w(v586, splat64(8u64.wrapping_mul(v620.wrapping_add(v622)) as u64), v566);
																							v627 = v625;
																							break 'b140;
																						}
																					}
																					v628 = bsl_w(v586, v627, v567);
																					v631 = bsl_w(v586, add64(v568, add64(v628, splat64(128u64 as u64))), v568);
																					v632 = bic_r(v586, v244);
																					v633 = any(&v632);
																					if v633 {
																						v636 = bsl_r(v632, add_r(v564, splat(1u32 as u32)), v564);
																						(v563, v564, v565, v566, v567, v568) = (v632, v636, v599, v627, v628, v631);
																						continue 'l118;
																					} else {
																						(v571, v572, v573, v574) = (v631, v599, v627, v628);
																						break 'b130;
																					}
																				} else {
																					(v571, v572, v573, v574) = (v568, v565, v566, v567);
																					break 'b130;
																				}
																			} else {
																				(v571, v572, v573, v574) = (v568, v565, v566, v567);
																				break 'b130;
																			}
																		}
																		v575 = bic_r(v537, v244);
																		v577 = lt64(v571, v524);
																		v578 = and_r(v575, v577);
																		v579 = bsl_w(v578, v571, v524);
																		v580 = bsl_r(v578, v520, v525);
																		(v555, v556, v557, v558, v559) = (v572, v573, v574, v579, v580);
																		break 'b119;
																	}
																} else {
																	(v555, v556, v557, v558, v559) = (v521, v522, v523, v524, v525);
																	break 'b119;
																}
															}
															v560 = bic_r(v519, v244);
															v561 = any(&v560);
															if v561 {
																v640 = bsl_r(v560, add_r(v520, splat(1u32 as u32)), v520);
																if v561 {
																	v643 = (words1(v640)[first(&v560) & 7] as u32);
																	if ((v643 < 3u32)) {
																		(v519, v520, v521, v522, v523, v524, v525) = (v560, v640, v555, v556, v557, v558, v559);
																		continue 'l112;
																	} else {
																		(v540, v541, v542, v543) = (v559, v555, v556, v557);
																		break 'b113;
																	}
																} else {
																	(v540, v541, v542, v543) = (v559, v555, v556, v557);
																	break 'b113;
																}
															} else {
																(v540, v541, v542, v543) = (v559, v555, v556, v557);
																break 'b113;
															}
														}
													} else {
														(v540, v541, v542, v543) = (splat(3u32 as u32), v250, v251, v252);
														break 'b113;
													}
												}
												v544 = bic_r(v238, v244);
												v545 = any(&v544);
												if v545 {
													core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
													v650 = (((v366 as u64)) as *const u32).read_unaligned();
													v651 = (((v368 as u64)) as *const u32).read_unaligned();
													v658 = bsl_r(v544, add_r(splat(v650 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v651 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v253);
													v659 = (words1(v658)[first(&v544) & 7] as u32);
													v663 = (((v51.wrapping_add(((v659.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v664 = (v663 != 0u32);
													v665 = clt_r(v540, splat(3u32 as u32));
													v666 = ceq_r(v540, splat(1u32 as u32));
													v672 = and_r(v665, ceq_r(and_r(and_r(v666, splat(if ((v417 != 2u32)) { u32::MAX } else { 0 })), splat(if v664 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v673 = and_r(v544, v672);
													v674 = any(&v673);
													if v674 {
														'b133: {
															v677 = (cx.fp as u64).wrapping_add(43520);
															v680 = add64(splat64(v435 as u64), mul64(cat_w(v540, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v681 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v673, v540), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
															v683 = (((v366 as u64)) as *const u32).read_unaligned();
															v684 = (((v368 as u64)) as *const u32).read_unaligned();
															v691 = bsl_r(v673, add_r(splat(v683 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v684 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v681), splat(128u32 as u32))), v254);
															v692 = (words1(v691)[first(&v673) & 7] as u32);
															i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v51, v692);
															core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
															id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v378, 4294967295u32);
															core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
															ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v382);
															core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
															core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
															v700 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v390 as u64) as *const u8, (v700 as u64) as *mut u8, 64);
															core::ptr::copy((v700 as u64) as *const u8, (v677 as u64) as *mut u8, 64);
															v703 = (cx.fp as u64).wrapping_add(47616);
															v704 = v666;
															v705 = and_r(v673, v704);
															v706 = bic_r(v673, v704);
															v707 = bsl_w(v705, splat64(v677 as u64), v255);
															v708 = any(&v706);
															if v708 {
																v711 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v706, v540), 4);
																v712 = add_r(v711, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
																v714 = (((v366 as u64)) as *const u32).read_unaligned();
																v715 = (((v368 as u64)) as *const u32).read_unaligned();
																v722 = bsl_r(v706, add_r(splat(v714 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v715 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v712), splat(128u32 as u32))), v256);
																v723 = (words1(v722)[first(&v706) & 7] as u32);
																i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v51, v723);
																core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
																id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v378, 4294967295u32);
																core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
																ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v382);
																core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
																core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
																v731 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v390 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
																v733 = bsl_w(v706, splat64(v731 as u64), v707);
																(v736, v737) = (v733, v722);
																break 'b133;
															} else {
																(v736, v737) = (v707, v256);
																break 'b133;
															}
														}
														{ let f = l64(v736); core::ptr::copy(f[first(&v673) & 7] as *const u8, (v703 as u64) as *mut u8, 64); }
														v740 = (words1(cne_r(v540, splat(1u32 as u32)))[first(&v673) & 7] != 0);
														v741 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v673, v677, v703, v740);
														v742 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v673, v363, v363, false);
														if ((v741 < v742)) {
															core::ptr::copy((v677 as u64) as *const u8, (v395 as u64) as *mut u8, 64);
															core::ptr::copy((v703 as u64) as *const u8, (v397 as u64) as *mut u8, 64);
															v748 = bsl_r(v706, splat(18u32 as u32), bsl_r(v705, splat(0u32 as u32), v257));
															v749 = (words1(v748)[first(&v673) & 7] as u32);
															v750 = bsl_r(v673, splat(v749 as u32), splat(0u32 as u32));
															v752 = ceq_r(v540, splat(0u32 as u32));
															v753 = and_r(v673, v752);
															v754 = bic_r(v673, v752);
															v756 = bsl_r(v754, splat(1u32 as u32), bsl_r(v753, splat(0u32 as u32), v258));
															v757 = (words1(v756)[first(&v673) & 7] as u32);
															v758 = bsl_r(v673, splat(v757 as u32), splat(0u32 as u32));
															v759 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v673, v540), 4);
															v760 = bsl_r(v673, v759, splat(0u32 as u32));
															v761 = bsl_r(v705, splat(0u32 as u32), v259);
															v762 = ld_u32(base_on(&v706, 0u64.wrapping_add((v435 as u64))), ix_on(v706, v540), 4);
															v764 = bsl_r(v706, add_r(v762, splat(1u32 as u32)), v761);
															v765 = (words1(v764)[first(&v673) & 7] as u32);
															v766 = bsl_r(v673, splat(v765 as u32), splat(0u32 as u32));
															(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, v750, v758, v760, v766, v458, v508, v509, v541, v542, v543, v658, v691, v736, v737, v748, v756, v764);
															break 'b59;
														} else {
															(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v658, v691, v736, v737, v257, v258, v259);
															break 'b59;
														}
													} else {
														(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v658, v254, v255, v256, v257, v258, v259);
														break 'b59;
													}
												} else {
													(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v253, v254, v255, v256, v257, v258, v259);
													break 'b59;
												}
											} else {
												(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
												break 'b59;
											}
										} else {
											(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
											break 'b59;
										}
									} else {
										(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
										break 'b59;
									}
								}
								v496 = any(&v478);
								if v496 {
									v769 = add_r(v261, splat(0u32 as u32));
									{ let i = words1(v769); stj_u32(v478, v479, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v773 = add_r(v261, splat(4u32 as u32));
									{ let i = words1(v773); stj_u32(v478, v480, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v778 = (words1(add_r(v261, splat(8u32 as u32)))[first(&v478) & 7] as u32);
									v779 = (words1(v239)[first(&v478) & 7] as u32);
									v780 = (words1(v481)[first(&v478) & 7] as u32);
									v781 = i5c9d70eb2ab2fc5a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v478, a1, v50, v778, v395, 0u32, v779, v780, 0u32, a2);
									v783 = ceq_r(v781, R([vdupq_n_u32(0); 1]));
									v784 = and_r(v478, v783);
									v785 = orr_r(v244, v784);
									v786 = bic_r(v478, v785);
									v787 = any(&v786);
									if v787 {
										'b100: {
											v790 = cne_r(v479, splat(0u32 as u32));
											v791 = v790;
											v792 = and_r(v786, v791);
											v793 = any(&v792);
											if v793 {
												v797 = (words1(add_r(v261, splat(72u32 as u32)))[first(&v792) & 7] as u32);
												v798 = (words1(v239)[first(&v792) & 7] as u32);
												v799 = (words1(v482)[first(&v792) & 7] as u32);
												v800 = i5c9d70eb2ab2fc5a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v792, a1, v50, v797, v397, 0u32, v798, v799, 0u32, a2);
												v802 = bsl_r(v792, ceq_r(v800, R([vdupq_n_u32(0); 1])), v790);
												v805 = v802;
												break 'b100;
											} else {
												v805 = v790;
												break 'b100;
											}
										}
										v806 = v805;
										v807 = and_r(v786, v806);
										v808 = orr_r(v785, v807);
										(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v808, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
										break 'b49;
									} else {
										(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v785, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
										break 'b49;
									}
								} else {
									(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
									break 'b49;
								}
							} else {
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v240, v241, v242, v243, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							}
						}
					}
					v290 = bic_r(v238, v270);
					v291 = any(&v290);
					if v291 {
						v811 = bsl_r(v290, add_r(v239, splat(1u32 as u32)), v239);
						if v291 {
							v814 = (words1(v811)[first(&v290) & 7] as u32);
							if ((v814 < v59)) {
								(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v290, v811, v271, v272, v273, v274, v270, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289);
								continue 'l18;
							} else {
								v264 = v270;
								break 'b19;
							}
						} else {
							v264 = v270;
							break 'b19;
						}
					} else {
						v264 = v270;
						break 'b19;
					}
				}
			} else {
				v264 = v20;
				break 'b19;
			}
		}
		v265 = bic_r(v9, v264);
		v266 = any(&v265);
		if v266 {
			if v266 {
				if v73 {
					(v822, v823, v824, v825, v826, v827) = (v265, splat(0u32 as u32), splat(v19 as u32), v264, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v829 = add_r(splat(v150 as u32), mul_r(v823, splat(200u32 as u32)));
							v830 = add_r(v829, splat(8u32 as u32));
							v831 = (cx.fp as u64).wrapping_add(57344);
							if any(&v822) { core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104); }
							v833 = (cx.fp as u64).wrapping_add(57392);
							v834 = (((base_on(&v822, (v833 as u64)) as u64)) as *const u32).read_unaligned();
							v835 = mul_r(splat(2u32 as u32), v823);
							v839 = bsl_r(v822, add_r(splat(v834 as u32), mul_r(add_r(v835, splat(0u32 as u32)), splat(128u32 as u32))), v824);
							v840 = (words1(v839)[first(&v822) & 7] as u32);
							v841 = (cx.fp as u64).wrapping_add(67840);
							i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v840);
							v843 = (cx.fp as u64).wrapping_add(76288);
							if any(&v822) { core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88); }
							v845 = (cx.fp as u64).wrapping_add(59904);
							id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
							v847 = (cx.fp as u64).wrapping_add(88064);
							if any(&v822) { core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248); }
							v849 = (cx.fp as u64).wrapping_add(57856);
							ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
							v851 = (cx.fp as u64).wrapping_add(85504);
							if any(&v822) { core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64); }
							v853 = (cx.fp as u64).wrapping_add(70656);
							if any(&v822) { core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64); }
							v855 = (cx.fp as u64).wrapping_add(13312);
							if any(&v822) { core::ptr::copy((v853 as u64) as *const u8, (v855 as u64) as *mut u8, 64); }
							v857 = (words1(v830)[first(&v822) & 7] as u32);
							v858 = (words1(v823)[first(&v822) & 7] as u32);
							v859 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v857, v855, 1u32, v858, 0u32, 0u32, a2);
							if ((!v859)) {
								v866 = orr_r(v825, v822);
								(v870, v871, v872) = (v866, v826, v827);
								break 'b86;
							} else {
								v868 = any(&v822);
								if v868 {
									v876 = add_r(v829, splat(72u32 as u32));
									core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104);
									v878 = (((v833 as u64)) as *const u32).read_unaligned();
									v882 = bsl_r(v822, add_r(splat(v878 as u32), mul_r(add_r(v835, splat(1u32 as u32)), splat(128u32 as u32))), v826);
									v883 = (words1(v882)[first(&v822) & 7] as u32);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v883);
									core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88);
									id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
									core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
									core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
									core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64);
									v891 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v853 as u64) as *const u8, (v891 as u64) as *mut u8, 64);
									v893 = (words1(v876)[first(&v822) & 7] as u32);
									v894 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v893, v891, 1u32, v858, 1u32, 0u32, a2);
									if ((!v894)) {
										v898 = orr_r(v825, v822);
										(v870, v871, v872) = (v898, v882, v827);
										break 'b86;
									} else {
										if v868 {
											v901 = add_r(v829, splat(136u32 as u32));
											v903 = add_r(splat(v59.wrapping_add(v65) as u32), v823);
											core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104);
											v905 = (cx.fp as u64).wrapping_add(57384);
											v906 = (((v905 as u64)) as *const u32).read_unaligned();
											v907 = (cx.fp as u64).wrapping_add(57440);
											v908 = (((v907 as u64)) as *const u32).read_unaligned();
											v915 = bsl_r(v822, add_r(splat(v906 as u32), mul_r(add_r(mul_r(add_r(mul_r(v903, splat(v908 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v827);
											v916 = (words1(v915)[first(&v822) & 7] as u32);
											i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v916);
											core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88);
											id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
											core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248);
											ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
											core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
											core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64);
											v924 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v853 as u64) as *const u8, (v924 as u64) as *mut u8, 64);
											v926 = (words1(v901)[first(&v822) & 7] as u32);
											v927 = (words1(v903)[first(&v822) & 7] as u32);
											v928 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v926, v924, 0u32, v927, 0u32, 0u32, a2);
											if ((!v928)) {
												v932 = orr_r(v825, v822);
												(v870, v871, v872) = (v932, v882, v915);
												break 'b86;
											} else {
												(v870, v871, v872) = (v825, v882, v915);
												break 'b86;
											}
										} else {
											(v870, v871, v872) = (v825, v882, v827);
											break 'b86;
										}
									}
								} else {
									(v870, v871, v872) = (v825, v826, v827);
									break 'b86;
								}
							}
						}
						v873 = bic_r(v822, v870);
						v874 = any(&v873);
						if v874 {
							v936 = bsl_r(v873, add_r(v823, splat(1u32 as u32)), v823);
							if v874 {
								v939 = (words1(v936)[first(&v873) & 7] as u32);
								if ((v939 < v55)) {
									(v822, v823, v824, v825, v826, v827) = (v873, v936, v839, v870, v871, v872);
									continue 'l62;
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
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98d6d6b5fda5e2dc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v23: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v48: R<1>;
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
	let mut v74: R<1>;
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
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v135: R<2>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v149: bool;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v178: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v151: R<2>;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v174: R<1>;
	v8 = k;
	v12 = 0u32;
	v13 = R([vdupq_n_u32(0); 1]);
	v23 = false;
	v24 = i16518c53672f6c45(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v25 = add64(v24, splat64(432u64 as u64));
	v27 = lda_u32(add64(v25, splat64(24u64 as u64)), v8);
	(v29, v30, v31, v32, v33) = (v8, splat(0u32 as u32), splat(v12 as u32), v13, splat(if v23 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v29);
			if v34 {
				v42 = clt_r(v30, v27);
				v43 = and_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v48 = add_r(splat(64u32 as u32), mul_r(v30, splat(16u32 as u32)));
					v52 = lda_u32(add64(v25, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
					v57 = lda_u64(add64(v24, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v30)), R([vdupq_n_u32(0); 1]))), v43);
					v60 = lda_u32(add64(v25, cat_w(v48, R([vdupq_n_u32(0); 1]))), v43);
					v62 = cne_r(and_r(v60, splat(16u32 as u32)), splat(0u32 as u32));
					v63 = v62;
					v64 = and_r(v43, v63);
					v65 = add64(a0, splat64(300u64 as u64));
					v66 = lda_u32(v65, v64);
					v68 = and_r(v62, ceq_r(v52, v66));
					v70 = and_r(v68, ne64(v57, splat64(0u64 as u64)));
					(v73, v74, v75, v76) = (v43, splat(0u32 as u32), v70, v31);
					'l7: loop {
						'b12: {
							v77 = any(&v73);
							if v77 {
								v91 = and_r(clt_r(v74, v52), v75);
								v92 = and_r(v73, v91);
								v93 = any(&v92);
								if v93 {
									v100 = lda_u8(add64(v25, cat_w(add_r(add_r(v48, splat(8u32 as u32)), v74), R([vdupq_n_u32(0); 1]))), v92);
									v101 = v100;
									v103 = lda_u64(add64(a0, splat64(280u64 as u64)), v92);
									v109 = bsl_r(v92, and_r((lo::<1, 2>(shrv64(v103, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v74), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v76);
									v111 = bsl_r(v92, ceq_r(v101, v109), v75);
									v112 = bic_r(v92, v32);
									v113 = any(&v112);
									if v113 {
										v117 = bsl_r(v112, add_r(v74, splat(1u32 as u32)), v74);
										(v73, v74, v75, v76) = (v112, v117, v111, v109);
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
									v120 = ib4e2293d389bfbd9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, a0, 0u32);
									v121 = lda_u32(v65, v86);
									v123 = cgt_r(v121, splat(1u32 as u32));
									v124 = and_r(v86, v123);
									v125 = any(&v124);
									if v125 {
										(v146, v147, v148) = (v124, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
										'l20: loop {
											'b28: {
												v149 = any(&v146);
												if v149 {
													v157 = lda_u32(v65, v146);
													v159 = clt_r(v147, v157);
													v160 = and_r(v146, v159);
													v161 = any(&v160);
													if v161 {
														v164 = (words1(v147)[first(&v160) & 7] as u32);
														v165 = ib4e2293d389bfbd9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v160, a0, v164);
														v167 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v160, 0u64, 0u32, v148, v165);
														v168 = bsl_w(v160, v167, v148);
														v169 = bic_r(v160, v32);
														v170 = any(&v169);
														if v170 {
															v174 = bsl_r(v169, add_r(v147, splat(1u32 as u32)), v147);
															(v146, v147, v148) = (v169, v174, v168);
															continue 'l20;
														} else {
															v151 = v168;
															break 'b28;
														}
													} else {
														v151 = v148;
														break 'b28;
													}
												} else {
													v151 = v148;
													break 'b28;
												}
											}
											v152 = bic_r(v124, v32);
											v153 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v152, 0u64, 0u32, v151, 24301u64);
											v155 = bsl_w(v152, v153, v120);
											v135 = v155;
											break 'b21;
										}
									} else {
										v135 = v120;
										break 'b21;
									}
								}
								v136 = lo::<1, 2>(v57);
								v138 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, 0u64, 0u32, v135);
								v139 = ic05174aa85cc987e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, v24, v136, v138);
								v141 = ceq_r(v139, splat(0u32 as u32));
								v142 = and_r(v86, v141);
								v143 = bsl_r(v142, splat(if false { u32::MAX } else { 0 }), v33);
								v144 = orr_r(v32, v142);
								(v128, v129) = (v144, v143);
								break 'b19;
							} else {
								(v128, v129) = (v32, v33);
								break 'b19;
							}
						}
						v130 = bic_r(v43, v128);
						v131 = any(&v130);
						if v131 {
							v178 = bsl_r(v130, add_r(v30, splat(1u32 as u32)), v30);
							(v29, v30, v31, v32, v33) = (v130, v178, v80, v128, v129);
							continue 'l1;
						} else {
							(v36, v37) = (v128, v129);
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

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i992161e2b8aa0bb2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99296d28017a5fd9(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (cx.fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (cx.fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (cx.fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (cx.fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}


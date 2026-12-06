//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i869cc8ce80c739d5(cx: Cx) {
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
	ia2ca93983b9bdd51(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86ed16562d52500d(cx: Cx, k: R<1>, a0: u64) {
	let mut v5: R<1>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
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
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87072c3013ae9e4c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i9878a2428fbc1c96(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i007d8553d3591bda(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `k0_pass_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8714d89f7fb38186(cx: Cx) {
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
	i55e5cc055f975445(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_free_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8735009c19aee29e(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v14: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v40: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: bool;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		v12 = (v11 != 0u32);
		if v12 {
			v21 = (0u32 < a1);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v29 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 == 9u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v24;
			break 'b6;
		}
	}
	'b10: {
		if v33 {
			(v14, v15) = (0u32, v11);
			'l9: loop {
				v16 = v14.wrapping_add(1u32);
				v17 = any(&v1);
				if v17 {
					v40 = (((a0.wrapping_add(((v15.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v17 {
						'b17: {
							v43 = (v40 != 0u32);
							if v43 {
								v46 = (v16 < a1);
								v49 = v46;
								break 'b17;
							} else {
								v49 = v43;
								break 'b17;
							}
						}
						'b20: {
							if v49 {
								v54 = (((a0.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v55 = (v54 == 9u32);
								v58 = v55;
								break 'b20;
							} else {
								v58 = v49;
								break 'b20;
							}
						}
						if v58 {
							(v14, v15) = (v16, v40);
							continue 'l9;
						} else {
							v19 = v16;
							break 'b10;
						}
					} else {
						v19 = v16;
						break 'b10;
					}
				} else {
					v19 = v16;
					break 'b10;
				}
			}
		} else {
			v19 = 0u32;
			break 'b10;
		}
	}
	return v19;
}

/// `po_estimate`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i873877cd071ca9eb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v39: R<2>;
	let mut v48: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v158: R<1>;
	let mut v159: u32;
	let mut v160: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v161: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v152: u32;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v163: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v164: R<2>;
	let mut v113: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v202: u32;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	'b3: {
		v3 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v14 = 0u64;
		v21 = 0u32;
		v22 = ie637b2dd4a167023(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a2);
		sta_u32(a6, v3, splat(3u32 as u32));
		v25 = ceq_r(a4, splat(0u32 as u32));
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v26, a5, 65536u64);
			(v32, v33) = (v26, v29);
			break 'b3;
		} else {
			(v32, v33) = (v13, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b7: {
		v34 = bic_r(v3, v32);
		v35 = any(&v34);
		if v35 {
			(v41, v42, v43, v44, v45, v46, v47) = (v34, 0u32, splat64(v14 as u64), splat(v21 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v48 = any(&v41);
					if v48 {
						v54 = clt_r(splat(v42 as u32), v22);
						v57 = and_r(v54, splat(if ((v42 < 16u32)) { u32::MAX } else { 0 }));
						v58 = and_r(v41, v57);
						v59 = any(&v58);
						if v59 {
							'b19: {
								v65 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((v42 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v66 = and_r(v58, v65);
								v67 = bic_r(v58, v66);
								v68 = bic_r(v67, v32);
								v69 = any(&v68);
								if v69 {
									'b21: {
										v72 = fla((cx.fp as u64).wrapping_add(11776), 8);
										v73 = i0a2fe37c3276c51f(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v68, a0, a1, a2, v42, v72);
										v74 = fla((cx.fp as u64).wrapping_add(13056), 24);
										i4fd9625dbdfc410c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v68, a0, a3, v42, v74);
										v76 = ceq_r(v73, splat(4u32 as u32));
										v78 = orr_r(v76, ceq_r(v73, splat(5u32 as u32)));
										v79 = v78;
										v80 = and_r(v68, v79);
										v81 = any(&v80);
										if v81 {
											v92 = ld64n((cx.fp as u64).wrapping_add(11776) as u64);
											v93 = fla((cx.fp as u64).wrapping_add(12288), 8);
											v94 = ia3ccbb80b0747dc0(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v80, a0, a3, v42, v92, v93);
											v95 = bsl_r(v80, v94, v78);
											v98 = v95;
											break 'b21;
										} else {
											v98 = v78;
											break 'b21;
										}
									}
									'b31: {
										v99 = v98;
										v100 = and_r(v68, v99);
										v101 = bic_r(v68, v99);
										v102 = any(&v100);
										if v102 {
											v104 = fla((cx.fp as u64).wrapping_add(12288), 8);
											v105 = ld64n((cx.fp as u64).wrapping_add(12288) as u64);
											v106 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v100, v105, 65536u64);
											v107 = bsl_w(v100, v106, v43);
											v108 = bsl_r(v100, splat(1u32 as u32), v44);
											(v111, v112) = (v107, v108);
											break 'b31;
										} else {
											(v111, v112) = (v43, v44);
											break 'b31;
										}
									}
									'b39: {
										v113 = any(&v101);
										if v113 {
											'b42: {
												v115 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
												v117 = eq64(v115, splat64(0u64 as u64));
												v118 = and_r(v101, v117);
												v119 = bic_r(v101, v117);
												v120 = any(&v118);
												if v120 {
													v134 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v118, a5, 65536u64);
													v135 = bsl_w(v118, v134, v111);
													v136 = bsl_r(v118, splat(4u32 as u32), v112);
													(v139, v140) = (v135, v136);
													break 'b42;
												} else {
													(v139, v140) = (v111, v112);
													break 'b42;
												}
											}
											v141 = any(&v119);
											if v141 {
												v143 = fla((cx.fp as u64).wrapping_add(13072), 24);
												v144 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 24);
												v145 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v119, v144, 65536u64);
												v146 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
												v148 = bsl_w(v119, bsl_w(v119, { let w0 = l64(v145); let w1 = l64(v146); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v139);
												v149 = bsl_r(v119, splat(2u32 as u32), v140);
												(v123, v124) = (v148, v149);
												break 'b39;
											} else {
												(v123, v124) = (v139, v140);
												break 'b39;
											}
										} else {
											(v123, v124) = (v111, v112);
											break 'b39;
										}
									}
									v125 = ceq_r(v45, splat(4294967295u32 as u32));
									v128 = orr_r(v125, lt64(v123, v46));
									v129 = and_r(v68, v128);
									v130 = bsl_w(v129, v123, v46);
									v131 = bsl_r(v129, v124, v47);
									v132 = bsl_r(v129, splat(v42 as u32), v45);
									(v84, v85, v86, v87, v88) = (v123, v124, v132, v130, v131);
									break 'b19;
								} else {
									(v84, v85, v86, v87, v88) = (v43, v44, v45, v46, v47);
									break 'b19;
								}
							}
							v89 = bic_r(v58, v32);
							v90 = any(&v89);
							if v90 {
								v152 = v42.wrapping_add(1u32);
								(v41, v42, v43, v44, v45, v46, v47) = (v89, v152, v84, v85, v86, v87, v88);
								continue 'l6;
							} else {
								(v50, v51, v52) = (v87, v88, v86);
								break 'b12;
							}
						} else {
							(v50, v51, v52) = (v46, v47, v45);
							break 'b12;
						}
					} else {
						(v50, v51, v52) = (v46, v47, v45);
						break 'b12;
					}
				}
				if v35 {
					sta_u32(a6, v34, v51);
					(v158, v159, v160) = (v34, 0u32, v50);
					'l20: loop {
						'b30: {
							v161 = any(&v158);
							if v161 {
								v166 = clt_r(splat(v159 as u32), v22);
								v169 = and_r(v166, splat(if ((v159 < 16u32)) { u32::MAX } else { 0 }));
								v170 = and_r(v158, v169);
								v171 = any(&v170);
								if v171 {
									'b36: {
										v176 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((v159 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v179 = orr_r(v176, ceq_r(splat(v159 as u32), v52));
										v180 = and_r(v170, v179);
										v181 = bic_r(v170, v180);
										v182 = bic_r(v181, v32);
										v183 = any(&v182);
										if v183 {
											v186 = fla((cx.fp as u64).wrapping_add(11776), 24);
											i4fd9625dbdfc410c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v182, a0, a3, v159, v186);
											v188 = fla((cx.fp as u64).wrapping_add(11784), 24);
											v189 = ld_u64(((cx.fp as u64).wrapping_add(11784)) as *const u8, iota(0), 24);
											v191 = lt64(splat64(1u64 as u64), v189);
											v192 = bic_r(v182, v191);
											v193 = bsl_w(v192, splat64(1u64 as u64), v189);
											v195 = bsl_w(v182, bsl_w(v182, { let w0 = l64(v160); let w1 = l64(v193); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v160);
											v198 = v195;
											break 'b36;
										} else {
											v198 = v160;
											break 'b36;
										}
									}
									v199 = bic_r(v170, v32);
									v200 = any(&v199);
									if v200 {
										v202 = v159.wrapping_add(1u32);
										(v158, v159, v160) = (v199, v202, v198);
										continue 'l20;
									} else {
										v163 = v198;
										break 'b30;
									}
								} else {
									v163 = v160;
									break 'b30;
								}
							} else {
								v163 = v160;
								break 'b30;
							}
						}
						v164 = bsl_w(v34, v163, v33);
						v39 = v164;
						break 'b7;
					}
				} else {
					v39 = v33;
					break 'b7;
				}
			}
		} else {
			v39 = v33;
			break 'b7;
		}
	}
	return v39;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i885202a54104cc73(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `wv_proposed`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88abb58b939eb476(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v60: R<1>;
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
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v173: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v175: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v176: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: u64;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: u64;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v271: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	'b3: {
		v2 = k;
		v22 = 0u32;
		v24 = add64(a0, splat64(184u64 as u64));
		v25 = lda_u64(v24, v2);
		v26 = add64(a0, splat64(176u64 as u64));
		v27 = lda_u64(v26, v2);
		v31 = lda_u32(add64(v27, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v32 = i48f87df6c69c9240(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, v25, v31);
		v33 = lda_u64(v26, v2);
		v37 = lda_u32(add64(v33, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v39 = and_r(R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v40 = fla((cx.fp as u64).wrapping_add(11008), 288);
		v41 = lda_u64(v26, v2);
		v42 = lda_u64(v24, v2);
		v43 = add64(a0, splat64(192u64 as u64));
		v44 = lda_u64(v43, v2);
		v45 = add64(a0, splat64(200u64 as u64));
		v46 = lda_u32(v45, v2);
		v47 = add64(a0, splat64(208u64 as u64));
		v48 = lda_u64(v26, v2);
		v50 = cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]));
		v52 = lda_u32(add64(v48, v50), v2);
		v53 = fla((cx.fp as u64).wrapping_add(20224), 288);
		v54 = (l64(a0)[first(&v2) & 7] as u64);
		v56 = eq64(a0, splat64(v54 as u64));
		v57 = bic_r(v2, v56);
		v58 = (l64(v41)[first(&v2) & 7] as u64);
		v60 = eq64(v41, splat64(v58 as u64));
		v61 = bic_r(v2, v60);
		v62 = orr_r(v57, v61);
		v63 = (l64(v42)[first(&v2) & 7] as u64);
		v65 = eq64(v42, splat64(v63 as u64));
		v66 = bic_r(v2, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(v44)[first(&v2) & 7] as u64);
		v70 = eq64(v44, splat64(v68 as u64));
		v71 = bic_r(v2, v70);
		v72 = orr_r(v67, v71);
		v73 = (l64(v47)[first(&v2) & 7] as u64);
		v75 = eq64(v47, splat64(v73 as u64));
		v76 = bic_r(v2, v75);
		v77 = orr_r(v72, v76);
		v78 = any(&v77);
		if v78 {
			i94da69377466ab79(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, a0, v41, v42, v44, v46, v47, v52, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v81 = fla((cx.fp as u64).wrapping_add(83456), 288);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(83456), &v2, 288);
			break 'b3;
		} else {
			i9de53bf5a374eb70(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, v54, v58, v63, v68, v46, v73, v52, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v85 = fla((cx.fp as u64).wrapping_add(83456), 288);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(83456), &v2, 288);
			break 'b3;
		}
	}
	'b8: {
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(20224), &v2, 288);
		v89 = lda_u64(v43, v2);
		v90 = lda_u64(v43, v2);
		v91 = lda_u32(v45, v2);
		v93 = lda_u32(add64(v90, splat64(324u64 as u64)), v2);
		v100 = lda_u32(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v93, v91), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
		v102 = i7a13eec70b188d60(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, v40, v32, v39, v100);
		v104 = ceq_r(v102, splat(4294967295u32 as u32));
		v105 = and_r(v2, v104);
		v106 = bic_r(v2, v105);
		v107 = any(&v106);
		if v107 {
			v109 = ceq_r(v39, splat(4u32 as u32));
			v110 = lda_u64(v24, v106);
			v117 = lda_u32(add64(v110, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v32), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v106);
			v118 = ceq_r(v117, splat(4294967295u32 as u32));
			v120 = and_r(v109, v118);
			v121 = and_r(v106, v120);
			v122 = orr_r(v105, v121);
			v123 = bic_r(v106, v122);
			v124 = any(&v123);
			if v124 {
				'b13: {
					v129 = v109;
					v130 = and_r(v123, v129);
					v131 = bic_r(v123, v129);
					v132 = any(&v130);
					if v132 {
						v135 = v118;
						v136 = bic_r(v130, v135);
						v137 = any(&v136);
						if v137 {
							'b17: {
								v150 = fla((cx.fp as u64).wrapping_add(69888), 80);
								v151 = (l64(a0)[first(&v136) & 7] as u64);
								v153 = eq64(a0, splat64(v151 as u64));
								v154 = bic_r(v136, v153);
								v155 = any(&v154);
								if v155 {
									i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v136, a0, v117);
									v159 = fla((cx.fp as u64).wrapping_add(81920), 80);
									cpyb((cx.fp as u64).wrapping_add(69888), (cx.fp as u64).wrapping_add(81920), &v136, 80);
									break 'b17;
								} else {
									i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v136, v151, v117);
									v163 = fla((cx.fp as u64).wrapping_add(81920), 80);
									cpyb((cx.fp as u64).wrapping_add(69888), (cx.fp as u64).wrapping_add(81920), &v136, 80);
									break 'b17;
								}
							}
							v167 = ld_u32(((cx.fp as u64).wrapping_add(69888).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v168 = bsl_r(v136, v167, splat(0u32 as u32));
							v140 = v168;
							break 'b13;
						} else {
							v140 = splat(0u32 as u32);
							break 'b13;
						}
					} else {
						v140 = splat(v22 as u32);
						break 'b13;
					}
				}
				v141 = bsl_r(v131, splat(0u32 as u32), v140);
				v142 = fla((cx.fp as u64).wrapping_add(30464), 368);
				v143 = fla((cx.fp as u64).wrapping_add(42240), 368);
				id4784414766d1813(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v123, v40, a2, v32, v102);
				v145 = fla((cx.fp as u64).wrapping_add(98816), 368);
				cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(98816), &v123, 368);
				cpyb((cx.fp as u64).wrapping_add(30464), (cx.fp as u64).wrapping_add(42240), &v123, 368);
				v148 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v123, v142);
				(v170, v171, v172) = (v123, v148, splat(0u32 as u32));
				'l16: loop {
					'b22: {
						v173 = any(&v170);
						if v173 {
							v179 = cne_r(v171, splat(4294967295u32 as u32));
							v180 = and_r(v170, v179);
							v181 = any(&v180);
							if v181 {
								'b27: {
									v184 = and_r(v180, v129);
									v185 = any(&v184);
									if v185 {
										'b28: {
											v188 = cge_r(v171, v141);
											v189 = v188;
											v190 = bic_r(v184, v189);
											v191 = any(&v190);
											if v191 {
												v201 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v190, a0, v117, v171);
												v203 = bsl_r(v190, ceq_r(v201, R([vdupq_n_u32(0); 1])), v188);
												v206 = v203;
												break 'b28;
											} else {
												v206 = v188;
												break 'b28;
											}
										}
										v207 = bsl_r(v184, v206, v109);
										v194 = v207;
										break 'b27;
									} else {
										v194 = v109;
										break 'b27;
									}
								}
								'b33: {
									v195 = v194;
									v196 = and_r(v180, v195);
									v197 = bic_r(v180, v196);
									v198 = bic_r(v197, v122);
									v199 = any(&v198);
									if v199 {
										v209 = i7f76ddb2bc4ee97e(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v198, v40, a2, v32, v102, v171);
										v211 = ceq_r(v209, R([vdupq_n_u32(0); 1]));
										v212 = and_r(v198, v211);
										v213 = orr_r(v196, v212);
										v214 = bic_r(v198, v213);
										v215 = bic_r(v214, v122);
										v216 = any(&v215);
										if v216 {
											'b38: {
												v223 = lda_u64(v26, v215);
												v224 = lda_u64(v24, v215);
												v225 = lda_u64(v43, v215);
												v226 = lda_u32(v45, v215);
												v227 = lda_u64(v26, v215);
												v229 = lda_u32(add64(v227, v50), v215);
												v230 = fla((cx.fp as u64).wrapping_add(54272), 288);
												v231 = (l64(a0)[first(&v215) & 7] as u64);
												v233 = eq64(a0, splat64(v231 as u64));
												v234 = bic_r(v215, v233);
												v235 = (l64(v223)[first(&v215) & 7] as u64);
												v237 = eq64(v223, splat64(v235 as u64));
												v238 = bic_r(v215, v237);
												v239 = orr_r(v234, v238);
												v240 = (l64(v224)[first(&v215) & 7] as u64);
												v242 = eq64(v224, splat64(v240 as u64));
												v243 = bic_r(v215, v242);
												v244 = orr_r(v239, v243);
												v245 = (l64(v225)[first(&v215) & 7] as u64);
												v247 = eq64(v225, splat64(v245 as u64));
												v248 = bic_r(v215, v247);
												v249 = orr_r(v244, v248);
												v250 = (l64(v47)[first(&v215) & 7] as u64);
												v252 = eq64(v47, splat64(v250 as u64));
												v253 = bic_r(v215, v252);
												v254 = orr_r(v249, v253);
												v255 = any(&v254);
												if v255 {
													i94da69377466ab79(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v215, a0, v223, v224, v225, v226, v47, splat(4294967295u32 as u32), a2, v32, v102, v171, v229);
													v259 = fla((cx.fp as u64).wrapping_add(83456), 288);
													cpyb((cx.fp as u64).wrapping_add(54272), (cx.fp as u64).wrapping_add(83456), &v215, 288);
													break 'b38;
												} else {
													i9de53bf5a374eb70(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v215, v231, v235, v240, v245, v226, v250, splat(4294967295u32 as u32), a2, v32, v102, v171, v229);
													v263 = fla((cx.fp as u64).wrapping_add(83456), 288);
													cpyb((cx.fp as u64).wrapping_add(54272), (cx.fp as u64).wrapping_add(83456), &v215, 288);
													break 'b38;
												}
											}
											v267 = ic5696460d6c78fb1(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v215, v230, a1, false, a3, add_r(a4, v172));
											v269 = bsl_r(v215, add_r(v172, v267), v172);
											v219 = v269;
											break 'b33;
										} else {
											v219 = v172;
											break 'b33;
										}
									} else {
										v219 = v172;
										break 'b33;
									}
								}
								v220 = bic_r(v180, v122);
								v221 = any(&v220);
								if v221 {
									v271 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v220, v142);
									(v170, v171, v172) = (v220, v271, v219);
									continue 'l16;
								} else {
									v175 = v219;
									break 'b22;
								}
							} else {
								v175 = v172;
								break 'b22;
							}
						} else {
							v175 = v172;
							break 'b22;
						}
					}
					v176 = bsl_r(v123, v175, splat(0u32 as u32));
					v127 = v176;
					break 'b8;
				}
			} else {
				v127 = splat(0u32 as u32);
				break 'b8;
			}
		} else {
			v127 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v127;
}

/// `plan_lines_fold_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88f48b1ebff51cf9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v8: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v80: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v8, v56);
	v58 = bic_r(v8, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v80 = 0u32;
					'l13: loop {
						'b18: {
							v86 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v87 = a4.wrapping_add(v86);
							v88 = a5.wrapping_add(v86);
							v93 = (((v87.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v94 = (v93 != 0u32);
							if v94 {
								'b19: {
									v104 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v105 = (v104 != 0u32);
									if v105 {
										v119 = splat(if v105 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v121 = bsl_r(v58, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v94 { u32::MAX } else { 0 }));
								v108 = v121;
								break 'b18;
							} else {
								v108 = splat(if v94 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v109 = v108;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v126 = v87.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v109);
							if v111 {
								v137 = a1.wrapping_add((((v80.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v141 = (((v137.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v142 = (l64(v138)[first(&v110) & 7] as u64);
								v143 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v142, v141);
								v145 = (((v143.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v132, splat(0u32 as u32), splat(v148 as u32)))[first(&v58) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v87, a3, v150);
						if v59 {
							v153 = v80.wrapping_add(1u32);
							if v59 {
								if ((v153 < v46)) {
									v80 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88ffb1684254c1b2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b5: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a1, splat(1u32 as u32));
			v19 = and_r(v0, v18);
			v20 = bic_r(v0, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v28 = ceq_r(a1, splat(2u32 as u32));
					v29 = and_r(v20, v28);
					v30 = any(&v29);
					if v30 {
						v33 = add64(a0, splat64(8u64 as u64));
						v34 = lda_u64(v33, v29);
						v35 = add64(a0, splat64(40u64 as u64));
						v36 = lda_u64(v33, v29);
						v37 = i41de265baa496b53(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v29, v34, v35, v36, a2);
						v38 = bsl_r(v29, v37, a2);
						v39 = orr_r(v19, v29);
						(v42, v43) = (v39, v38);
						break 'b8;
					} else {
						(v42, v43) = (v19, a2);
						break 'b8;
					}
				}
				v44 = bic_r(v20, v42);
				v46 = ceq_r(a1, splat(3u32 as u32));
				v47 = and_r(v44, v46);
				v48 = bsl_r(v47, splat(0u32 as u32), v43);
				v49 = orr_r(v42, v47);
				v50 = bic_r(v44, v49);
				v51 = bsl_r(v50, splat(4294967295u32 as u32), v48);
				v25 = v51;
				break 'b5;
			} else {
				v25 = a2;
				break 'b5;
			}
		} else {
			v23 = idcf33fa68096ec6f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `sha_block`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89031add8351b9a2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v11: R<1>;
	let mut v89: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u64;
	let mut v157: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v217: u64;
	let mut v219: u64;
	let mut v221: u64;
	let mut v223: u64;
	let mut v225: u64;
	let mut v227: u64;
	let mut v229: u64;
	let mut v231: u64;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v249: u32;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v252: u32;
	let mut v255: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v277: R<2>;
	let mut v279: u64;
	let mut v285: u32;
	let mut v293: u32;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v309: u32;
	let mut v312: u64;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v328: u64;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: u64;
	let mut v344: R<2>;
	let mut v347: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v353: u64;
	let mut v355: R<1>;
	let mut v377: u32;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v363: R<1>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v412: u64;
	let mut v414: u32;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v464: u32;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	v11 = k;
	v89 = 0u32;
	v106 = (cx.fp as u64).wrapping_add(1280);
	core::ptr::write_bytes((v106 as u64) as *mut u8, 0, 256);
	(((v106 as u64)) as *mut u32).write_unaligned(1116352408u32);
	v109 = (cx.fp as u64).wrapping_add(1284);
	(((v109 as u64)) as *mut u32).write_unaligned(1899447441u32);
	v111 = (cx.fp as u64).wrapping_add(1288);
	(((v111 as u64)) as *mut u32).write_unaligned(3049323471u32);
	v113 = (cx.fp as u64).wrapping_add(1292);
	(((v113 as u64)) as *mut u32).write_unaligned(3921009573u32);
	v115 = (cx.fp as u64).wrapping_add(1296);
	(((v115 as u64)) as *mut u32).write_unaligned(961987163u32);
	v117 = (cx.fp as u64).wrapping_add(1300);
	(((v117 as u64)) as *mut u32).write_unaligned(1508970993u32);
	v119 = (cx.fp as u64).wrapping_add(1304);
	(((v119 as u64)) as *mut u32).write_unaligned(2453635748u32);
	v121 = (cx.fp as u64).wrapping_add(1308);
	(((v121 as u64)) as *mut u32).write_unaligned(2870763221u32);
	v123 = (cx.fp as u64).wrapping_add(1312);
	(((v123 as u64)) as *mut u32).write_unaligned(3624381080u32);
	v125 = (cx.fp as u64).wrapping_add(1316);
	(((v125 as u64)) as *mut u32).write_unaligned(310598401u32);
	v127 = (cx.fp as u64).wrapping_add(1320);
	(((v127 as u64)) as *mut u32).write_unaligned(607225278u32);
	v129 = (cx.fp as u64).wrapping_add(1324);
	(((v129 as u64)) as *mut u32).write_unaligned(1426881987u32);
	v131 = (cx.fp as u64).wrapping_add(1328);
	(((v131 as u64)) as *mut u32).write_unaligned(1925078388u32);
	v133 = (cx.fp as u64).wrapping_add(1332);
	(((v133 as u64)) as *mut u32).write_unaligned(2162078206u32);
	v135 = (cx.fp as u64).wrapping_add(1336);
	(((v135 as u64)) as *mut u32).write_unaligned(2614888103u32);
	v137 = (cx.fp as u64).wrapping_add(1340);
	(((v137 as u64)) as *mut u32).write_unaligned(3248222580u32);
	v139 = (cx.fp as u64).wrapping_add(1344);
	(((v139 as u64)) as *mut u32).write_unaligned(3835390401u32);
	v141 = (cx.fp as u64).wrapping_add(1348);
	(((v141 as u64)) as *mut u32).write_unaligned(4022224774u32);
	v143 = (cx.fp as u64).wrapping_add(1352);
	(((v143 as u64)) as *mut u32).write_unaligned(264347078u32);
	v145 = (cx.fp as u64).wrapping_add(1356);
	(((v145 as u64)) as *mut u32).write_unaligned(604807628u32);
	v147 = (cx.fp as u64).wrapping_add(1360);
	(((v147 as u64)) as *mut u32).write_unaligned(770255983u32);
	v149 = (cx.fp as u64).wrapping_add(1364);
	(((v149 as u64)) as *mut u32).write_unaligned(1249150122u32);
	v151 = (cx.fp as u64).wrapping_add(1368);
	(((v151 as u64)) as *mut u32).write_unaligned(1555081692u32);
	v153 = (cx.fp as u64).wrapping_add(1372);
	(((v153 as u64)) as *mut u32).write_unaligned(1996064986u32);
	v155 = (cx.fp as u64).wrapping_add(1376);
	(((v155 as u64)) as *mut u32).write_unaligned(2554220882u32);
	v157 = (cx.fp as u64).wrapping_add(1380);
	(((v157 as u64)) as *mut u32).write_unaligned(2821834349u32);
	v159 = (cx.fp as u64).wrapping_add(1384);
	(((v159 as u64)) as *mut u32).write_unaligned(2952996808u32);
	v161 = (cx.fp as u64).wrapping_add(1388);
	(((v161 as u64)) as *mut u32).write_unaligned(3210313671u32);
	v163 = (cx.fp as u64).wrapping_add(1392);
	(((v163 as u64)) as *mut u32).write_unaligned(3336571891u32);
	v165 = (cx.fp as u64).wrapping_add(1396);
	(((v165 as u64)) as *mut u32).write_unaligned(3584528711u32);
	v167 = (cx.fp as u64).wrapping_add(1400);
	(((v167 as u64)) as *mut u32).write_unaligned(113926993u32);
	v169 = (cx.fp as u64).wrapping_add(1404);
	(((v169 as u64)) as *mut u32).write_unaligned(338241895u32);
	v171 = (cx.fp as u64).wrapping_add(1408);
	(((v171 as u64)) as *mut u32).write_unaligned(666307205u32);
	v173 = (cx.fp as u64).wrapping_add(1412);
	(((v173 as u64)) as *mut u32).write_unaligned(773529912u32);
	v175 = (cx.fp as u64).wrapping_add(1416);
	(((v175 as u64)) as *mut u32).write_unaligned(1294757372u32);
	v177 = (cx.fp as u64).wrapping_add(1420);
	(((v177 as u64)) as *mut u32).write_unaligned(1396182291u32);
	v179 = (cx.fp as u64).wrapping_add(1424);
	(((v179 as u64)) as *mut u32).write_unaligned(1695183700u32);
	v181 = (cx.fp as u64).wrapping_add(1428);
	(((v181 as u64)) as *mut u32).write_unaligned(1986661051u32);
	v183 = (cx.fp as u64).wrapping_add(1432);
	(((v183 as u64)) as *mut u32).write_unaligned(2177026350u32);
	v185 = (cx.fp as u64).wrapping_add(1436);
	(((v185 as u64)) as *mut u32).write_unaligned(2456956037u32);
	v187 = (cx.fp as u64).wrapping_add(1440);
	(((v187 as u64)) as *mut u32).write_unaligned(2730485921u32);
	v189 = (cx.fp as u64).wrapping_add(1444);
	(((v189 as u64)) as *mut u32).write_unaligned(2820302411u32);
	v191 = (cx.fp as u64).wrapping_add(1448);
	(((v191 as u64)) as *mut u32).write_unaligned(3259730800u32);
	v193 = (cx.fp as u64).wrapping_add(1452);
	(((v193 as u64)) as *mut u32).write_unaligned(3345764771u32);
	v195 = (cx.fp as u64).wrapping_add(1456);
	(((v195 as u64)) as *mut u32).write_unaligned(3516065817u32);
	v197 = (cx.fp as u64).wrapping_add(1460);
	(((v197 as u64)) as *mut u32).write_unaligned(3600352804u32);
	v199 = (cx.fp as u64).wrapping_add(1464);
	(((v199 as u64)) as *mut u32).write_unaligned(4094571909u32);
	v201 = (cx.fp as u64).wrapping_add(1468);
	(((v201 as u64)) as *mut u32).write_unaligned(275423344u32);
	v203 = (cx.fp as u64).wrapping_add(1472);
	(((v203 as u64)) as *mut u32).write_unaligned(430227734u32);
	v205 = (cx.fp as u64).wrapping_add(1476);
	(((v205 as u64)) as *mut u32).write_unaligned(506948616u32);
	v207 = (cx.fp as u64).wrapping_add(1480);
	(((v207 as u64)) as *mut u32).write_unaligned(659060556u32);
	v209 = (cx.fp as u64).wrapping_add(1484);
	(((v209 as u64)) as *mut u32).write_unaligned(883997877u32);
	v211 = (cx.fp as u64).wrapping_add(1488);
	(((v211 as u64)) as *mut u32).write_unaligned(958139571u32);
	v213 = (cx.fp as u64).wrapping_add(1492);
	(((v213 as u64)) as *mut u32).write_unaligned(1322822218u32);
	v215 = (cx.fp as u64).wrapping_add(1496);
	(((v215 as u64)) as *mut u32).write_unaligned(1537002063u32);
	v217 = (cx.fp as u64).wrapping_add(1500);
	(((v217 as u64)) as *mut u32).write_unaligned(1747873779u32);
	v219 = (cx.fp as u64).wrapping_add(1504);
	(((v219 as u64)) as *mut u32).write_unaligned(1955562222u32);
	v221 = (cx.fp as u64).wrapping_add(1508);
	(((v221 as u64)) as *mut u32).write_unaligned(2024104815u32);
	v223 = (cx.fp as u64).wrapping_add(1512);
	(((v223 as u64)) as *mut u32).write_unaligned(2227730452u32);
	v225 = (cx.fp as u64).wrapping_add(1516);
	(((v225 as u64)) as *mut u32).write_unaligned(2361852424u32);
	v227 = (cx.fp as u64).wrapping_add(1520);
	(((v227 as u64)) as *mut u32).write_unaligned(2428436474u32);
	v229 = (cx.fp as u64).wrapping_add(1524);
	(((v229 as u64)) as *mut u32).write_unaligned(2756734187u32);
	v231 = (cx.fp as u64).wrapping_add(1528);
	(((v231 as u64)) as *mut u32).write_unaligned(3204031479u32);
	v233 = (cx.fp as u64).wrapping_add(1532);
	(((v233 as u64)) as *mut u32).write_unaligned(3329325298u32);
	(v236, v237) = (0u32, splat(v89 as u32));
	'l1: loop {
		'b5: {
			v238 = any(&v11);
			if v238 {
				(v249, v250, v251) = (0u32, v237, splat(0u32 as u32));
				'l4: loop {
					v252 = 64u32.wrapping_mul(a4);
					v255 = v252.wrapping_add(4u32.wrapping_mul(v236)).wrapping_add(v249);
					v257 = clt_r(splat(v255 as u32), a3);
					v258 = and_r(v11, v257);
					v259 = bic_r(v11, v257);
					v263 = lda_u8(add64(a1, cat_w(add_r(a2, splat(v255 as u32)), R([vdupq_n_u32(0); 1]))), v258);
					v265 = bsl_r(v258, v263, v250);
					v267 = ceq_r(splat(v255 as u32), a3);
					v268 = and_r(v259, v267);
					v269 = bic_r(v259, v267);
					v271 = bsl_r(v269, splat(0u32 as u32), bsl_r(v268, splat(128u32 as u32), v265));
					v273 = orr_r(R(core::array::from_fn(|r| vshlq_u32(v251.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))), v271);
					if v238 {
						v285 = v249.wrapping_add(1u32);
						if v238 {
							if ((v285 < 4u32)) {
								(v249, v250, v251) = (v285, v271, v273);
								continue 'l4;
							} else {
								(v275, v276) = (v273, v271);
								break 'b5;
							}
						} else {
							(v275, v276) = (v273, v271);
							break 'b5;
						}
					} else {
						(v275, v276) = (v273, v271);
						break 'b5;
					}
				}
			} else {
				(v275, v276) = (splat(0u32 as u32), v237);
				break 'b5;
			}
		}
		'b14: {
			v277 = fla((cx.fp as u64).wrapping_add(9472), 256);
			v279 = ((v236 as u64)).wrapping_mul(4u64);
			{ let i = words1(iota(0)); stj_u32(v11, v275, |j| (((cx.fp as u64).wrapping_add(9472).wrapping_add((v279 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			if v238 {
				v293 = v236.wrapping_add(1u32);
				if v238 {
					if ((v293 < 16u32)) {
						(v236, v237) = (v293, v276);
						continue 'l1;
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
		'b21: {
			v242 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(a3, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			v245 = ceq_r(splat(a4.wrapping_add(1u32) as u32), v242);
			v246 = and_r(v11, v245);
			v247 = any(&v246);
			if v247 {
				v301 = fla((cx.fp as u64).wrapping_add(9528), 256);
				{ let i = words1(iota(0)); stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((29u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64).wrapping_add(9528)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				v304 = fla((cx.fp as u64).wrapping_add(9532), 256);
				{ let i = words1(iota(0)); stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64).wrapping_add(9532)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				v309 = 16u32;
				break 'b21;
			} else {
				v309 = 16u32;
				break 'b21;
			}
		}
		'l21: loop {
			'b26: {
				v312 = ((v309.wrapping_sub(15u32) as u64)).wrapping_mul(4u64);
				v313 = add64(v277, splat64(v312 as u64));
				v314 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v315 = R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
				v317 = orr_r(v315, R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))))));
				v318 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v319 = R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32)))));
				v322 = eor_r(v317, orr_r(v319, R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32((((14u32 as u32) % 32) as i32)))))));
				v323 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v325 = eor_r(v322, R(core::array::from_fn(|r| vshlq_u32(v323.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))));
				v328 = ((v309.wrapping_sub(2u32) as u64)).wrapping_mul(4u64);
				v329 = add64(v277, splat64(v328 as u64));
				v330 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v331 = R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
				v333 = orr_r(v331, R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32((((15u32 as u32) % 32) as i32))))));
				v334 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v335 = R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32(-(((19u32 as u32) % 32) as i32)))));
				v338 = eor_r(v333, orr_r(v335, R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32((((13u32 as u32) % 32) as i32)))))));
				v339 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v341 = eor_r(v338, R(core::array::from_fn(|r| vshlq_u32(v339.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v343 = ((v309 as u64)).wrapping_mul(4u64);
				v344 = add64(v277, splat64(v343 as u64));
				v347 = ((v309.wrapping_sub(16u32) as u64)).wrapping_mul(4u64);
				v349 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v347 as u64))) as *const u8, iota(0), 256);
				v350 = add_r(v349, v325);
				v353 = ((v309.wrapping_sub(7u32) as u64)).wrapping_mul(4u64);
				v355 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v353 as u64))) as *const u8, iota(0), 256);
				{ let i = words1(iota(0)); stj_u32(v11, add_r(add_r(v350, v355), v341), |j| (((cx.fp as u64).wrapping_add(9472).wrapping_add((v343 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				if v238 {
					v377 = v309.wrapping_add(1u32);
					if v238 {
						if ((v377 < 64u32)) {
							v309 = v377;
							continue 'l21;
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				} else {
					break 'b26;
				}
			}
			v360 = add64(a0, splat64(0u64 as u64));
			v361 = lda_u32(v360, v11);
			v362 = add64(a0, splat64(4u64 as u64));
			v363 = lda_u32(v362, v11);
			v364 = add64(a0, splat64(8u64 as u64));
			v365 = lda_u32(v364, v11);
			v366 = add64(a0, splat64(12u64 as u64));
			v367 = lda_u32(v366, v11);
			v368 = add64(a0, splat64(16u64 as u64));
			v369 = lda_u32(v368, v11);
			v370 = add64(a0, splat64(20u64 as u64));
			v371 = lda_u32(v370, v11);
			v372 = add64(a0, splat64(24u64 as u64));
			v373 = lda_u32(v372, v11);
			v374 = add64(a0, splat64(28u64 as u64));
			v375 = lda_u32(v374, v11);
			(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v369, v371, v373, v375, 0u32, v361, v363, v365, v367);
			'l29: loop {
				'b34: {
					v394 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32)))));
					v396 = orr_r(v394, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((26u32 as u32) % 32) as i32))))));
					v397 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((11u32 as u32) % 32) as i32)))));
					v400 = eor_r(v396, orr_r(v397, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((21u32 as u32) % 32) as i32)))))));
					v401 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32)))));
					v404 = eor_r(v400, orr_r(v401, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((7u32 as u32) % 32) as i32)))))));
					v405 = and_r(v385, v386);
					v408 = eor_r(v405, and_r(mvn_r(v385), v387));
					v410 = add_r(add_r(v388, v404), v408);
					v412 = ((v389 as u64)).wrapping_mul(4u64);
					v414 = (((v106.wrapping_add(v412) as u64)) as *const u32).read_unaligned();
					v415 = add_r(v410, splat(v414 as u32));
					v417 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v412 as u64))) as *const u8, iota(0), 256);
					v418 = add_r(v415, v417);
					v419 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32)))));
					v421 = orr_r(v419, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((30u32 as u32) % 32) as i32))))));
					v422 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32)))));
					v425 = eor_r(v421, orr_r(v422, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((19u32 as u32) % 32) as i32)))))));
					v426 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((22u32 as u32) % 32) as i32)))));
					v429 = eor_r(v425, orr_r(v426, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32)))))));
					v430 = and_r(v390, v391);
					v432 = eor_r(v430, and_r(v390, v392));
					v434 = eor_r(v432, and_r(v391, v392));
					v435 = add_r(v393, v418);
					v437 = add_r(add_r(v418, v429), v434);
					if v238 {
						v464 = v389.wrapping_add(1u32);
						if v238 {
							if ((v464 < 64u32)) {
								(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v435, v385, v386, v387, v464, v437, v390, v391, v392);
								continue 'l29;
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					} else {
						break 'b34;
					}
				}
				v439 = lda_u32(v360, v11);
				sta_u32(v360, v11, add_r(v439, v437));
				v442 = lda_u32(v362, v11);
				sta_u32(v362, v11, add_r(v442, v390));
				v445 = lda_u32(v364, v11);
				sta_u32(v364, v11, add_r(v445, v391));
				v448 = lda_u32(v366, v11);
				sta_u32(v366, v11, add_r(v448, v392));
				v451 = lda_u32(v368, v11);
				sta_u32(v368, v11, add_r(v451, v435));
				v454 = lda_u32(v370, v11);
				sta_u32(v370, v11, add_r(v454, v385));
				v457 = lda_u32(v372, v11);
				sta_u32(v372, v11, add_r(v457, v386));
				v460 = lda_u32(v374, v11);
				sta_u32(v374, v11, add_r(v460, v387));
				return ;
			}
		}
	}
}

/// `sk_end_few`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i891f45586f44e4c3(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v8: R<1>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: i64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<1>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<1>;
	let mut v212: i64;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v215: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<1>;
	let mut v154: R<2>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v217: u64;
	let mut v167: u32;
	let mut v226: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u64;
	let mut v240: i64;
	let mut v242: i64;
	let mut v260: u32;
	let mut v252: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u8;
	let mut v268: u64;
	let mut v276: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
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
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<1, 2>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let i = words1(v151); stj_u32(v65, splat(((v155 as u32)) as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = i98d88542bbecc5f9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v65, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								i9b72ac0fac2942ea(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = i273c9b1917ef57ba(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				v212 = (a0 as i64);
				if v184 {
					v215 = 0u32;
					'l56: loop {
						v217 = ((v212 as u64)).wrapping_add(51536u64);
						(((v217.wrapping_add((((v215 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v226 = v215.wrapping_add(1u32);
							if v184 {
								if ((v226 < 8192u32)) {
									v215 = v226;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v234 = 0u32;
						'l79: loop {
							v235 = a0.wrapping_add(1360u64);
							v238 = v235.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
							v240 = (((v238.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v242 = (((v238.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							i78557ee43504d1cd(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v177, a0, v240, ((v242 as u64)));
							if v184 {
								v252 = v234.wrapping_add(1u32);
								if v184 {
									if ((v252 < v32)) {
										v234 = v252;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i2fe820fdedb20ba7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v177, a0, a1, a2);
				if v184 {
					v260 = 0u32;
					'l84: loop {
						v261 = (v212 as u64);
						v262 = v261.wrapping_add(80u64);
						v264 = v262.wrapping_add(((v260 as u64)));
						v265 = i9952799a5c96b14a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v177, v261, v260);
						(((v264 as u64)) as *mut u8).write_unaligned(v265);
						if v184 {
							v276 = v260.wrapping_add(1u32);
							if v184 {
								if ((v276 < 256u32)) {
									v260 = v276;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v268 = (v212 as u64);
			(((v268.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v268.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i897b60468cd4d75f(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v18: u32;
	let mut v14: u32;
	let mut v15: i64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: bool;
	'b4: {
		v1 = k;
		v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, v8);
			'l3: loop {
				'b7: {
					v14 = v11.wrapping_add(v12).checked_div(2u32).unwrap_or(0);
					v15 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v14);
					if ((v15 < a1)) {
						v22 = v14.wrapping_add(1u32);
						(v25, v26) = (v22, v12);
						break 'b7;
					} else {
						(v25, v26) = (v11, v14);
						break 'b7;
					}
				}
				v27 = any(&v1);
				if v27 {
					if ((v25 < v26)) {
						(v11, v12) = (v25, v26);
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

/// `order_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89ca806573fe47dd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v29: u32;
	let mut v26: u32;
	'b3: {
		v0 = k;
		v9 = (cx.fp as u64).wrapping_add(12032);
		ic8ce1de8a38a9c2d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v11 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 144);
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v20);
		if v18 {
			v29 = 0u32;
			break 'b3;
		} else {
			v26 = (((v21.wrapping_add(((v16 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v14)) {
				v29 = v14;
				break 'b3;
			} else {
				v29 = 0u32;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `chains_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a077eeb2d45fc30(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `cache_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a5401bbe219e282(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = iedd372769cb4301f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = ia49351f8149116f9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a5aae37110c8c52(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8acd465e10a4874f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v162: u32;
	let mut v169: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v202: u32;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v213: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v198: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: bool;
	let mut v234: u64;
	let mut v235: bool;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<1>;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v278: u32;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v333: u64;
	let mut v334: R<2>;
	let mut v335: u64;
	let mut v296: u32;
	let mut v302: u64;
	let mut v307: R<1>;
	let mut v309: u32;
	let mut v315: u64;
	let mut v320: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v322: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v131);
				v134 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v134);
				v137 = (((v135.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v139 = (((v132.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v140 = 4u32.wrapping_add(v139);
				v141 = (((v80 as u64)) as *const u32).read_unaligned();
				(v144, v145, v146, v147, v148) = (v126, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v149 = any(&v144);
						if v149 {
							v156 = splat(if ((v145 < v137)) { u32::MAX } else { 0 });
							v157 = and_r(v144, v156);
							v158 = any(&v157);
							if v158 {
								'b25: {
									v162 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v169 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v162.wrapping_mul(v145).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v172 = splat(if ((v169.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
									v173 = and_r(v157, v172);
									v174 = bic_r(v157, v173);
									v175 = bic_r(v174, v125);
									v176 = any(&v175);
									if v176 {
										v179 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v132, v135, v145, v141);
										if v179 {
											v190 = bsl_r(v175, add_r(v146, splat(((v169 & 268435455u32)) as u32)), v146);
											(v182, v183, v184) = (v190, v147, v148);
											break 'b25;
										} else {
											v194 = bsl_r(v175, add_r(v147, splat(((v169 & 268435455u32)) as u32)), v147);
											v196 = bsl_r(v175, add_r(v148, splat(1u32 as u32)), v148);
											(v182, v183, v184) = (v146, v194, v196);
											break 'b25;
										}
									} else {
										(v182, v183, v184) = (v146, v147, v148);
										break 'b25;
									}
								}
								v185 = bic_r(v157, v125);
								v186 = any(&v185);
								if v186 {
									v198 = v145.wrapping_add(1u32);
									(v144, v145, v146, v147, v148) = (v185, v198, v182, v183, v184);
									continue 'l13;
								} else {
									(v151, v152, v153) = (v183, v182, v184);
									break 'b18;
								}
							} else {
								(v151, v152, v153) = (v147, v146, v148);
								break 'b18;
							}
						} else {
							(v151, v152, v153) = (v147, v146, v148);
							break 'b18;
						}
					}
					if v127 {
						'b30: {
							v202 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v202 != 0u32)) {
								v213 = 0u32;
								break 'b30;
							} else {
								v208 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v209 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v208);
								v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v213 = v211;
								break 'b30;
							}
						}
						v214 = v77.wrapping_add(28u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v215);
						v218 = (((v216.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v219 = 4u32.wrapping_mul(v140);
						v224 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v213 as u32), v151))), R([vdupq_n_u32(0); 1])))[first(&v126) & 7] as u64);
						v225 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 4u32, v224);
						if ((!v225)) {
							return ;
						} else {
							if v127 {
								v234 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v218 as u32), v152))), R([vdupq_n_u32(0); 1])))[first(&v126) & 7] as u64);
								v235 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 7u32, v234);
								if ((!v235)) {
									return ;
								} else {
									if v127 {
										v242 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v243 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v242);
										i56169acd4ba64dbb(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v132, v135, v243, v137, v141, 2u32);
										v246 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v247 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v246);
										v248 = (((v214 as u64)) as *const u32).read_unaligned();
										v249 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v248);
										v251 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v252 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v251);
										(v255, v256, v257, v258) = (v126, 0u32, splat(v218 as u32), splat(v213 as u32));
										'l39: loop {
											'b44: {
												v259 = any(&v255);
												if v259 {
													v265 = splat(if ((v256 < v137)) { u32::MAX } else { 0 });
													v266 = and_r(v255, v265);
													v267 = any(&v266);
													if v267 {
														'b51: {
															v270 = v135.wrapping_add(324u64);
															v271 = (((v270 as u64)) as *const u32).read_unaligned();
															v278 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v271.wrapping_mul(v256).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v281 = splat(if ((v278.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
															v282 = and_r(v266, v281);
															v283 = bic_r(v266, v282);
															v284 = bic_r(v283, v125);
															v285 = any(&v284);
															if v285 {
																v288 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v284, v132, v135, v256, v141);
																if v288 {
																	v296 = (((v270 as u64)) as *const u32).read_unaligned();
																	v302 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v296.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v302 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v257))[last(&v284)] as u32));
																	v307 = bsl_r(v284, add_r(v257, splat(((v278 & 268435455u32)) as u32)), v257);
																	(v291, v292) = (v307, v258);
																	break 'b51;
																} else {
																	v309 = (((v270 as u64)) as *const u32).read_unaligned();
																	v315 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v309.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v315 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v258))[last(&v284)] as u32));
																	v320 = bsl_r(v284, add_r(v258, splat(((v278 & 268435455u32)) as u32)), v258);
																	(v291, v292) = (v257, v320);
																	break 'b51;
																}
															} else {
																(v291, v292) = (v257, v258);
																break 'b51;
															}
														}
														v293 = bic_r(v266, v125);
														v294 = any(&v293);
														if v294 {
															v322 = v256.wrapping_add(1u32);
															(v255, v256, v257, v258) = (v293, v322, v291, v292);
															continue 'l39;
														} else {
															(v261, v262) = (v292, v291);
															break 'b44;
														}
													} else {
														(v261, v262) = (v258, v257);
														break 'b44;
													}
												} else {
													(v261, v262) = (v258, v257);
													break 'b44;
												}
											}
											if v127 {
												(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v261)[last(&v126)] as u32));
												(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v262)[last(&v126)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												v333 = v252.wrapping_add(336u64);
												v334 = cat_w(v153, R([vdupq_n_u32(0); 1]));
												v335 = (((v333 as u64)) as *const u64).read_unaligned();
												(((v333 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v335 as u64), v334))[last(&v126)] as u64));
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

/// `delta_guard_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8aeac0358deca44e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: R<1>) {
	let mut v5: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: R<1>;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: bool;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: u64;
	let mut v131: u32;
	let mut v135: u32;
	let mut v137: i32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: u32;
	let mut v155: u32;
	let mut v163: u32;
	let mut v177: u32;
	let mut v185: u32;
	v5 = k;
	v48 = (((a1 as u64)) as *const u32).read_unaligned();
	v50 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = cne_r(a24, splat(0u32 as u32));
	v73 = and_r(v5, v72);
	v74 = bic_r(v5, v73);
	v75 = any(&v74);
	if v75 {
		v77 = (cx.fp as u64).wrapping_add(7680);
		v78 = (cx.fp as u64).wrapping_add(13312);
		ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, a0, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23);
		v80 = (cx.fp as u64).wrapping_add(38400);
		core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
		core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
		v83 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, v77, v48);
		v84 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v84 as u64) as *mut u8, 0, 32);
		(((v84 as u64)) as *mut u32).write_unaligned(v50);
		v87 = (cx.fp as u64).wrapping_add(19204);
		(((v87 as u64)) as *mut u32).write_unaligned(v52);
		v89 = (cx.fp as u64).wrapping_add(19208);
		(((v89 as u64)) as *mut u32).write_unaligned(v54);
		v91 = (cx.fp as u64).wrapping_add(19212);
		(((v91 as u64)) as *mut u32).write_unaligned(v56);
		v93 = (cx.fp as u64).wrapping_add(19216);
		(((v93 as u64)) as *mut u32).write_unaligned(v58);
		v95 = (cx.fp as u64).wrapping_add(19220);
		(((v95 as u64)) as *mut u32).write_unaligned(v60);
		v97 = (cx.fp as u64).wrapping_add(19224);
		(((v97 as u64)) as *mut u32).write_unaligned(v62);
		v99 = (cx.fp as u64).wrapping_add(19228);
		(((v99 as u64)) as *mut u32).write_unaligned(v64);
		(v103, v104, v105) = (v74, 0u32, splat(if true { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v106 = any(&v103);
				if v106 {
					'b9: {
						v115 = (v104 < v66);
						if v115 {
							v119 = bsl_r(v103, splat(if ((v104 < 8u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
							v122 = v119;
							break 'b9;
						} else {
							v122 = splat(if v115 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v123 = v122;
					v124 = and_r(v103, v123);
					v125 = any(&v124);
					if v125 {
						v127 = v83.wrapping_add(320u64);
						v131 = (((v84.wrapping_add((((v104 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v135 = (((v127.wrapping_add(((4u32.wrapping_mul(v131) as u64))) as u64)) as *const u32).read_unaligned();
						v137 = (((v135 != 0u32)) as i32);
						v143 = splat(if ((v137 == ((((((v68.wrapping_shr(v104 as u32) & 1u32)) != 0u32)) as i32)))) { u32::MAX } else { 0 });
						v144 = and_r(v124, v143);
						v145 = bsl_r(v144, splat(if false { u32::MAX } else { 0 }), v105);
						v146 = bic_r(v124, v73);
						v147 = any(&v146);
						if v147 {
							v150 = v104.wrapping_add(1u32);
							(v103, v104, v105) = (v146, v150, v145);
							continue 'l3;
						} else {
							v108 = v145;
							break 'b8;
						}
					} else {
						v108 = v105;
						break 'b8;
					}
				} else {
					v108 = v105;
					break 'b8;
				}
			}
			v109 = v108;
			v110 = and_r(v74, v109);
			v111 = orr_r(v73, v110);
			v112 = bic_r(v74, v111);
			v113 = any(&v112);
			if v113 {
				if v113 {
					if ((0u32 < v70)) {
						v155 = 0u32;
						'l20: loop {
							'b24: {
								if v113 {
									v163 = 0u32;
									'l23: loop {
										(((a2.wrapping_add((((v155.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))).wrapping_add(32u32).wrapping_add(v163) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v113 {
											v177 = v163.wrapping_add(1u32);
											if v113 {
												if ((v177 < 32u32)) {
													v163 = v177;
													continue 'l23;
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
								} else {
									break 'b24;
								}
							}
							if v113 {
								v185 = v155.wrapping_add(1u32);
								if v113 {
									if ((v185 < v70)) {
										v155 = v185;
										continue 'l20;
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
	} else {
		return ;
	}
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b0a9eb02717ac3f(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v114: R<1>;
	'b5: {
		v1 = k;
		v25 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = add64(a0, splat64(36u64 as u64));
		v29 = (a1 as u64);
		v30 = v29.wrapping_mul(4u64);
		v31 = add64(v28, splat64(v30 as u64));
		v32 = lda_u32(v31, v27);
		v35 = and_r(v25, cne_r(v32, splat(4294967295u32 as u32)));
		v36 = and_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = fla((cx.fp as u64).wrapping_add(3328), 36);
				zrob((cx.fp as u64).wrapping_add(3328), &v36, 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(3332), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3332)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v44 = fla((cx.fp as u64).wrapping_add(3336), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v46 = fla((cx.fp as u64).wrapping_add(3340), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3340)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v48 = fla((cx.fp as u64).wrapping_add(3344), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3344)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v50 = fla((cx.fp as u64).wrapping_add(3348), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3348)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v52 = fla((cx.fp as u64).wrapping_add(3352), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3352)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v54 = fla((cx.fp as u64).wrapping_add(3356), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3356)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v56 = fla((cx.fp as u64).wrapping_add(3360), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3360)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v59 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add((v30 as u64))) as *const u8, iota(0), 36);
				v60 = add64(a0, splat64(72u64 as u64));
				v62 = add64(v60, splat64(v29.wrapping_mul(8u64) as u64));
				v63 = lda_u64(v62, v36);
				v64 = lda_u32(v31, v36);
				id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v63, v64, splat(0u32 as u32), a2);
				v66 = lda_u64(v62, v36);
				v67 = lda_u32(v31, v36);
				id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v66, v67, splat(1u32 as u32), a3);
				v70 = cgt_r(v59, splat(2u32 as u32));
				v71 = and_r(v36, v70);
				v72 = any(&v71);
				if v72 {
					v80 = lda_u64(v62, v71);
					v81 = lda_u32(v31, v71);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, v80, v81, splat(2u32 as u32), a4);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v86 = cgt_r(v59, splat(3u32 as u32));
				v87 = and_r(v36, v86);
				v88 = any(&v87);
				if v88 {
					v90 = lda_u64(v62, v87);
					v91 = lda_u32(v31, v87);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v90, v91, splat(3u32 as u32), a5);
					v93 = lda_u64(v62, v87);
					v94 = lda_u32(v31, v87);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v93, v94, splat(4u32 as u32), a6);
					v96 = lda_u64(v62, v87);
					v97 = lda_u32(v31, v87);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v96, v97, splat(5u32 as u32), a7);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v101 = lda_u64(v62, v36);
			v102 = lda_u32(v31, v36);
			v104 = lda_u32(add64(a0, splat64(148u64 as u64)), v36);
			v106 = lda_u64(add64(v101, splat64(600u64 as u64)), v36);
			sta_u32(add64(v101, add64(v106, cat_w(mul_r(splat(4u32 as u32), v102), R([vdupq_n_u32(0); 1])))), v36, v104);
			i30440cc288236ee5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v36, v101, v102, v104);
			v114 = lda_u32(v31, v36);
			sta_u32(v31, v36, add_r(v114, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v75 = add64(a0, splat64(v30 as u64));
	v76 = lda_u32(v75, v1);
	sta_u32(v75, v1, add_r(v76, splat(1u32 as u32)));
	return ;
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b2c91273ebdf165(cx: Cx) {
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
	i026ce7019d2962c1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

